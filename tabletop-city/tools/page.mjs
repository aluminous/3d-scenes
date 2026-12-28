// Clicks through the web page: the controls, the keys, the mouse and two fingers, and says what does not do what it
// should. For a page that web/build.sh has built:
//
//   node tools/page.mjs FOLDER [FOLDER_FOR_PICTURES]
//
// PLACE and SIZE choose the first city and the window. VK_DRIVER_FILES may name a faster software driver.
import { createReadStream, existsSync, mkdirSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { extname, join } from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const [folder, pictures] = process.argv.slice(2);
const [width, height] = (process.env.SIZE || '560x360').split('x').map(Number);
if (pictures) mkdirSync(pictures, { recursive: true });

const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.webp': 'image/webp',
  '.css': 'text/css', '.json': 'application/json' };
const server = createServer((request, answer) => {
  const file = join(folder, request.url.split(/[?#]/)[0].replace(/^\/$/, '/index.html'));
  if (!existsSync(file)) return answer.writeHead(404).end();
  answer.writeHead(200, { 'content-type': types[extname(file)] || 'application/octet-stream' });
  createReadStream(file).pipe(answer);
});
await new Promise(r => server.listen(0, r));
const address = `http://localhost:${server.address().port}/`;

// WebGPU without a graphics card, and without the watchdog that ends slow drivers
const software = ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--use-angle=swiftshader',
  '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--disable-gpu-watchdog',
  ...process.env.VK_DRIVER_FILES ? [] : ['--use-webgpu-adapter=swiftshader']];

let wrong = 0;
const start = Date.now();
function check(name, good, note = '') {
  if (!good) wrong++;
  console.log(`${((Date.now() - start) / 1000).toFixed(0).padStart(5)} s  ${good ? 'ok   ' : 'WRONG'} ${name}${note && `: ${note}`}`);
}

const browser = await chromium.launch({ args: software });
const page = await browser.newPage({ viewport: { width, height }, hasTouch: true });
page.on('pageerror', e => check('no errors', false, String(e.stack || e).slice(0, 600)));
page.on('console', m => m.type() === 'error' && check('no errors', false, m.text().slice(0, 600)));
await page.addInitScript(o => { globalThis.TABLETOP = o; }, { still: true, phone: true, place: process.env.PLACE || 'mountains' });
await page.goto(address);
await page.waitForFunction(() => document.body.classList.contains('ready') || document.getElementById('bar')?.hidden, null, { timeout: 900000 });
check('the city is there', await page.evaluate(() => !!globalThis.tabletop), await page.textContent('#facts') || await page.textContent('#stage'));

/** Lets seconds pass, in steps. */
const pass = (seconds, step = 0.25) => page.evaluate(async ([n, step]) => {
  for (let i = 0; i < n; i++) {
    tabletop.frame(step);
    await tabletop.settled();
  }
}, [Math.ceil(seconds / step), step]);
/** Lets time pass until the clouds for a new light are there and the light has changed. */
async function dawn() {
  await page.evaluate(async () => {
    for (let i = 0; i < 200; i++) {
      tabletop.frame(0.05);
      await tabletop.settled();
      if (!tabletop.busy()) break;
    }
  });
  await pass(2.5, 0.5);
}
let number = 0;
/** The picture as it is: brightness, how much neighbours differ, and a small copy to compare with others. */
async function look(name) {
  await pass(0.02, 0.02);
  if (pictures) await page.screenshot({ timeout: 300000, path: join(pictures, `${String(++number).padStart(2, '0')}_${name}.png`) });
  // in a small window the controls cover most of it
  const png = await page.screenshot({ timeout: 300000, style: 'body > :not(canvas) { visibility: hidden !important }' });
  return page.evaluate(async bytes => {
    const image = await createImageBitmap(new Blob([new Uint8Array(bytes)], { type: 'image/png' }));
    const c = new OffscreenCanvas(image.width, image.height).getContext('2d', { willReadFrequently: true });
    c.drawImage(image, 0, 0);
    const [w, h] = [image.width, image.height], d = c.getImageData(0, 0, w, h).data;
    const grey = Array.from({ length: w * h }, (_, i) => (d[i * 4] + d[i * 4 + 1] + d[i * 4 + 2]) / 3);
    let sum = 0, edges = 0;
    for (let i = 0; i < grey.length; i++) {
      sum += grey[i];
      if (i % w) edges += Math.abs(grey[i] - grey[i - 1]);
    }
    return { mean: sum / grey.length, edges: edges / grey.length, grey: grey.filter((_, i) => i % 7 === 0) };
  }, [...png]);
}
const differ = (a, b) => a.grey.reduce((s, v, i) => s + Math.abs(v - b.grey[i]), 0) / a.grey.length;
const button = (id, name) => `[data-id=${id}] button:text-is("${name}")`;
const pressed = (id, name) => page.getAttribute(button(id, name), 'aria-pressed').then(v => v === 'true');
/** The page asks the city a few times a second how it stands. */
const told = () => page.waitForTimeout(350);
const open = async name => {
  const tab = page.locator(`.tabs button:text-is("${name}")`);
  if (!await page.isVisible('.bar')) await page.click('.back');
  if (await tab.getAttribute('aria-expanded') !== 'true') await tab.click();
};
const press = async (id, name) => {
  await page.click(button(id, name));
  await told();
};
const pose = () => page.evaluate(() => [...tabletop.pose()]);
const show = v => v.map(n => n.toFixed(2)).join(' ');
const facts = () => page.textContent('#facts');
const near = (a, b, by) => Math.abs(a - b) <= by;

await pass(3);
const first = await look('paper');
check('there is a picture', first.edges > 1 && first.mean > 60, `brightness ${first.mean.toFixed(0)}, edges ${first.edges.toFixed(1)}`);

/* the two looks */
await open('Look');
await press('look', 'Realistic');
await pass(3);
const real = await look('realistic');
check('realistic look', await pressed('look', 'Realistic') && !await pressed('look', 'Paper') && differ(first, real) > 15, `differs by ${differ(first, real).toFixed(0)}`);

/* light */
await open('Light');
await press('light', 'Night');
await dawn();
const night = await look('night');
check('night', await pressed('light', 'Night') && night.mean < real.mean * 0.6, `brightness ${night.mean.toFixed(0)}`);
await press('light', 'Golden hour');
await dawn();
const golden = await look('golden');
check('golden hour', await pressed('light', 'Golden hour') && golden.mean > night.mean * 1.3, `brightness ${golden.mean.toFixed(0)}`);
await press('light', 'Day');
await dawn();
const day = await look('day');
check('day again', await pressed('light', 'Day') && Math.abs(day.mean - real.mean) < 8, `brightness ${day.mean.toFixed(0)}`);

/* maps */
await open('Look');
check('one section at a time', await page.isVisible('[data-id=map]') && !await page.isVisible('[data-id=light]'));
let before = day;
for (const name of ['Colour', 'Relief', 'Reflectivity', 'Finished']) {
  await press('map', name);
  const now = await look(name);
  check(`map ${name}`, await pressed('map', name) && differ(before, now) > 6, `differs by ${differ(before, now).toFixed(0)}`);
  before = now;
}

/* the lens */
const slide = async (id, v) => {
  await page.locator(`[data-id=${id}] input`).fill(String(v));
  await told();
};
const reads = id => page.innerText(`[data-id=${id}] output`);
await slide('miniature', 0);
const sharp = await look('sharp');
const off = await reads('miniature');
await slide('miniature', 1);
const soft = await look('soft');
check('blur', /^0\s%$/.test(off) && /^100\s%$/.test(await reads('miniature')) && soft.edges < sharp.edges * 0.8, `edges ${sharp.edges.toFixed(1)} and ${soft.edges.toFixed(1)}`);
await slide('miniature', 0.4);
await open('Place');
let p = await pose();
await press('drift', 'Off');
await pass(12, 1);
check('stands still without drift', near((await pose())[3], p[3], 1e-9));
await press('drift', 'On');
await pass(12, 1);
check('drifts', !near((await pose())[3], p[3], 1e-3), `${show(p)} to ${show(await pose())}`);
await press('drift', 'Off');

/* views */
const views = await page.locator('[data-id=view] button').allInnerTexts();
check('views are offered', views.length > 4, views.join(', '));
let last = await pose();
for (const name of views.filter((_, i) => i % 3 === 1)) {
  await press('view', name);
  await pass(3);
  await look(name);
  const now = await pose();
  check(name, await pressed('view', name) && Math.hypot(now[0] - last[0], now[2] - last[2]) > 1 || !near(now[5], last[5], 1), show(now));
  last = now;
}
await page.keyboard.press('Escape');
check('escape puts the controls aside', !await page.isVisible('.bar') && await page.isVisible('.back'));

/* mouse */
const middle = [width / 2, height * 0.45];
const drag = async (to, options) => {
  await page.mouse.move(...middle);
  await page.mouse.down(options);
  await page.mouse.move(middle[0] + to[0] / 2, middle[1] + to[1] / 2);
  await page.mouse.move(middle[0] + to[0], middle[1] + to[1]);
  await page.mouse.up(options);
  await pass(0.5);
};
await page.evaluate(() => tabletop.fly('overview', 0.5));
await pass(1);
p = await pose();
await drag([60, 30]);
let q = await pose();
check('dragging turns the city', near(q[3], p[3] - 60 * 0.0045, 0.01) && near(q[4], Math.max(0.13, p[4] + 30 * 0.0036), 0.01), `${show(p)} to ${show(q)}`);
await drag([60, 0], { button: 'right' });
let r = await pose();
check('the right button moves it', Math.hypot(r[0] - q[0], r[2] - q[2]) > 20 && near(r[3], q[3], 1e-6), `${show(q)} to ${show(r)}`);
await page.mouse.move(...middle);
await page.mouse.wheel(0, -100);
await page.waitForTimeout(100);
q = await pose();
check('the wheel comes nearer', near(q[5], r[5] * Math.exp(-0.14), 1), `${show(r)} to ${show(q)}`);
await page.mouse.wheel(0, 100);
await page.waitForTimeout(100);
check('and goes back', near((await pose())[5], r[5], 1));
await page.mouse.click(...middle);
check('a click picks what is sharp', await page.evaluate(() => document.getElementById('ping').classList.contains('go')));
q = await pose();
await page.mouse.dblclick(...middle);
await pass(2);
r = await pose();
check('a double click flies there', r[5] < q[5] * 0.5, `${show(q)} to ${show(r)}`);

/* fingers */
await page.evaluate(() => tabletop.fly('overview', 0.5));
await pass(1);
const hand = await page.context().newCDPSession(page);
const touch = (type, points) => hand.send('Input.dispatchTouchEvent', { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
q = await pose();
await touch('touchStart', [[width / 2 - 40, middle[1]]]);
await touch('touchStart', [[width / 2 - 40, middle[1]], [width / 2 + 40, middle[1]]]);
for (let i = 1; i <= 8; i++) await touch('touchMove', [[width / 2 - 40 - i * 5, middle[1]], [width / 2 + 40 + i * 5, middle[1]]]);
await touch('touchEnd', []);
r = await pose();
check('two fingers apart come nearer', near(r[5] / q[5], 0.5, 0.1), `${show(q)} to ${show(r)}`);

/* keys */
await page.focus('#view');
const hold = async (key, seconds = 0.5) => {
  const a = await pose();
  await page.keyboard.down(key);
  await pass(seconds, 0.1);
  await page.keyboard.up(key);
  const b = await pose();
  return [a, b, b.map((v, i) => v - a[i])];
};
for (const [key, name, good] of [
  ['w', 'ahead', (d, a) => -d[0] * Math.sin(a[3]) - d[2] * Math.cos(a[3]) > 5],
  ['ArrowDown', 'back', (d, a) => d[0] * Math.sin(a[3]) + d[2] * Math.cos(a[3]) > 5],
  ['d', 'to the right', (d, a) => d[0] * Math.cos(a[3]) - d[2] * Math.sin(a[3]) > 5],
  ['a', 'to the left', (d, a) => -d[0] * Math.cos(a[3]) + d[2] * Math.sin(a[3]) > 5],
  ['ArrowRight', 'turns', d => d[3] > 0.1], ['ArrowLeft', 'turns the other way', d => d[3] < -0.1],
  ['e', 'up', (d, a) => (a[5] + d[5]) * Math.sin(a[4] + d[4]) > a[5] * Math.sin(a[4]) + 5],
  ['q', 'down', (d, a) => (a[5] + d[5]) * Math.sin(a[4] + d[4]) < a[5] * Math.sin(a[4]) - 5],
  ['+', 'nearer', d => d[5] < -10], ['-', 'further away', d => d[5] > 10],
]) {
  const [a, , d] = await hold(key);
  check(`key ${key}: ${name}`, good(d, a), show(d));
}
await page.keyboard.press('m');
await told();
check('key m: the other look', await pressed('look', 'Paper'));
await pass(3);
await page.keyboard.press('l');
await told();
check('key l: the next light', await pressed('light', 'Golden hour'));
await dawn();
await page.keyboard.press('h');
check('key h: the controls are back', await page.isVisible('.bar'));
await page.keyboard.press('h');
check('and gone', !await page.isVisible('.bar'));

/* other cities */
const settled = text => page.waitForFunction(t => document.getElementById('facts').textContent !== t, text, { timeout: 600000 });
let text = await facts();
await open('Place');
await page.click(button('another', 'New city'));
await settled(text);
check('a new city', /^Mountains \d{4}: /.test(await facts()) || !!process.env.PLACE, await facts());
check('its link', /^#mountains-\d{4}$/.test(new URL(page.url()).hash) || !!process.env.PLACE, page.url());
await pass(3);
await look('new');
text = await facts();
await page.click(button('place', 'Islands'));
await settled(text);
await told();
check('another place', (await facts()).startsWith('Islands 7: ') && await pressed('place', 'Islands') && await pressed('city', 'First'), await facts());
await dawn();
await pass(4, 0.5);
await look('islands');
text = await facts();
await page.evaluate(() => { location.hash = '#mountains-3'; });
await settled(text);
check('a link', (await facts()).startsWith('Mountains 3: '), await facts());
await pass(4, 0.5);
check('the browser accepts everything', await page.evaluate(() => !tabletop.refused() && !tabletop.lost()));

/* size of the window */
await page.setViewportSize({ width: 300, height: 560 });
await page.waitForTimeout(300);
await page.screenshot({ timeout: 300000, ...pictures ? { path: join(pictures, 'upright.png') } : {} });
check('nothing sticks out of a narrow window', await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
await page.close();

/* browsers that cannot run it */
async function original(name, script) {
  const other = await browser.newPage({ viewport: { width, height } });
  // only the address counts
  await other.route('**/original.html', way => way.fulfill({ contentType: 'text/html', body: '' }));
  await other.addInitScript(script);
  await other.goto(`${address}#islands-7`);
  await other.waitForURL(/original\.html#islands-7$/, { timeout: 600000 }).catch(() => {});
  check(`${name} there is the original`, /original\.html#islands-7$/.test(other.url()), other.url());
  await other.close();
}
await original('without WebGPU', () => { Object.defineProperty(navigator, 'gpu', { value: undefined }); });
await original('without a graphics device', () => { GPUAdapter.prototype.requestDevice = () => Promise.reject(Error('none')); });
await original('where a shader is refused', () => {
  const make = GPUDevice.prototype.createShaderModule;
  let number = 0;
  GPUDevice.prototype.createShaderModule = function (d) {
    return make.call(this, ++number === 10 ? { ...d, code: `${d.code} what is this` } : d);
  };
});
await browser.close();
server.close();
console.log(wrong ? `${wrong} things are wrong` : 'all is well');
process.exit(wrong ? 1 : 0);
