// Clicks through the web page: the controls, the keys, the mouse and fingers, and says what does not do what it should.
// For a page that web/build.sh has built:
//
//   node tools/page.mjs FOLDER [FOLDER_FOR_PICTURES]
//
// SIZE chooses the window, as in 480x300. VK_DRIVER_FILES may name a faster software driver.
import {createReadStream, existsSync, mkdirSync} from 'node:fs';
import {createServer} from 'node:http';
import {createRequire} from 'node:module';
import {extname, join} from 'node:path';

const {chromium} = createRequire(import.meta.url)('playwright');
const [folder, pictures] = process.argv.slice(2);
const [width, height] = (process.env.SIZE || '480x300').split('x').map(Number);
const dpr = .6; // pixels for each of the window's, as nobody looks closely
if (pictures) mkdirSync(pictures, {recursive: true});

const types = {'.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css', '.json': 'application/json'};
const server = createServer((request, answer) => {
  const file = join(folder, request.url.split(/[?#]/)[0].replace(/^\/$/, '/index.html'));
  if (!existsSync(file)) return answer.writeHead(404).end();
  answer.writeHead(200, {'content-type': types[extname(file)] || 'application/octet-stream'});
  createReadStream(file).pipe(answer);
});
await new Promise(r => server.listen(0, r));
const address = `http://localhost:${server.address().port}/`;

// WebGPU without a graphics card, and without the watchdog that ends slow drivers
const software = ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--use-angle=swiftshader',
  '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--disable-gpu-watchdog',
  ...process.env.VK_DRIVER_FILES ? [] : ['--use-webgpu-adapter=swiftshader']];

let wrong = 0;
let fails;
/** Something is wrong already. */
const failed = new Promise(r => { fails = r; });
const start = Date.now();
function check(name, good, note = '') {
  if (!good) {
    wrong++;
    setTimeout(fails, 1000); // there may be more to say
  }
  console.log(`${((Date.now() - start)/1000).toFixed(0).padStart(5)} s  ${good ? 'ok   ' : 'WRONG'} ${name}${note && `: ${note}`}`);
}

const browser = await chromium.launch({args: software});
/** A page with the scene in it. `opt`: what page.js reads from window.__OPT. `expected`: errors that belong to the test. */
async function visit(opt, {size = {width, height}, before, expected = /^$/} = {}) {
  const page = await browser.newPage({viewport: size, hasTouch: true});
  page.on('pageerror', e => check('no errors', false, String(e.stack || e).slice(0, 600)));
  const said = new Set(); // one mistake is told of with every frame
  page.on('console', m => {
    const text = m.text().slice(0, 1200);
    if (!['error', 'warning'].includes(m.type()) || /fonts\.g|ERR_|Failed to load/.test(text) || expected.test(text) || said.has(text)) return;
    said.add(text);
    check('no errors', false, text);
  });
  await page.addInitScript(o => { window.__OPT = o; }, {quality: 0, rough: true, dpr, ...opt});
  if (before) await page.addInitScript(before);
  await page.goto(address);
  return page;
}
/** Whether the scene has come, or the page has said why not. */
const loaded = () => window.__pool && !document.getElementById('load') || document.getElementById('again')?.hidden === false;

/** Ends it all. */
async function end() {
  await browser.close();
  server.close();
  console.log(wrong ? `${wrong} wrong` : 'all fine');
  process.exit(wrong ? 1 : 0);
}

const page = await visit({manual: true});
await Promise.race([failed, page.waitForFunction(loaded, null, {timeout: 600000}).catch(() => {})]);
const about = () => page.evaluate(() => __pool.about());
check('the scene is there', await page.evaluate(() => !!window.__step), await page.evaluate(() => window.__pool?.about() ?? document.getElementById('loadt').textContent));
if (wrong) await end();

/* ───────── what helps ───────── */

/** Lets seconds pass, in steps. Only what is looked at is drawn: that takes long without a graphics card. */
const pass = (seconds, step = .1, seen = false) => page.evaluate(async ([n, step, seen]) => {
  for (let i = 0; i < n; i++) {
    __step(step, seen);
    await __pool.settled();
  }
}, [Math.ceil(seconds/step - 1e-6), step, seen]);
/** Lets time pass until one is where one wanted to go, and some more. Returns what the page has said meanwhile. */
const arrive = () => page.evaluate(async () => {
  let word = '';
  for (let i = 0; i < 900; i++) {
    __step(.1, false);
    await __pool.settled();
    const e = document.querySelector('.word');
    if (!e.hidden) word = e.textContent;
    if (__pool.control('elsewhere') === 1) break;
  }
  await new Promise(r => setTimeout(r, 400)); // the controls look around every now and then
  __step(.1, false);
  return word;
});
let number = 0;
/** The picture as it is: brightness, how much neighbours differ, and a small copy to compare with others. */
async function look(name) {
  await pass(1.2, .6, true); // the light meter follows only while pictures are drawn
  if (pictures) await page.screenshot({timeout: 300000, path: join(pictures, `${String(++number).padStart(2, '0')}_${name}.png`)});
  // in a small window the controls cover most of it
  const png = await page.screenshot({timeout: 300000, style: 'body > :not(canvas) {visibility: hidden !important}'});
  return page.evaluate(async bytes => {
    const image = await createImageBitmap(new Blob([new Uint8Array(bytes)], {type: 'image/png'}));
    const c = new OffscreenCanvas(image.width, image.height).getContext('2d', {willReadFrequently: true});
    c.drawImage(image, 0, 0);
    const [w, h] = [image.width, image.height], d = c.getImageData(0, 0, w, h).data;
    const grey = Array.from({length: w*h}, (_, i) => (d[i*4] + d[i*4 + 1] + d[i*4 + 2])/3);
    let sum = 0, edges = 0;
    for (let i = 0; i < grey.length; i++) {
      sum += grey[i];
      if (i % w) edges += Math.abs(grey[i] - grey[i - 1]);
    }
    return {mean: sum/grey.length, edges: edges/grey.length, grey: grey.filter((_, i) => i % 7 === 0)};
  }, [...png]);
}
const differ = (a, b) => a.grey.reduce((s, v, i) => s + Math.abs(v - b.grey[i]), 0)/a.grey.length;
const button = (id, name) => `[data-id=${id}] button:text-is("${name}")`;
const pressed = (id, name) => page.getAttribute(button(id, name), 'aria-pressed').then(v => v === 'true');
const open = async name => {
  const tab = page.locator(`.tabs button:text-is("${name}")`);
  if (!await page.isVisible('.bar')) await page.click('.back');
  if (await tab.getAttribute('aria-expanded') !== 'true') await tab.click();
};
/** Uses a control, and lets one frame tell the page about it. */
const press = async (id, name) => {
  await page.click(button(id, name));
  await pass(.02, .02, id === 'resolution'); // what is drawn gets its size when it is drawn
};
const slide = async (id, v) => {
  await page.locator(`[data-id=${id}] input`).fill(String(v));
  await pass(.02, .02);
};
const reads = id => page.innerText(`[data-id=${id}] output`);
/** Level, x, z, and which way one looks, to the right and up. */
const stand = () => page.evaluate(() => __pool.stand());
const show = v => v.map(n => n.toFixed(2)).join(' ');
/** How far one has come, ahead and to the right, and how far one has turned. */
const between = (a, b) => {
  const [x, z] = [b[1] - a[1], b[2] - a[2]], [sin, cos] = [Math.sin(a[3]), Math.cos(a[3])], round = 2*Math.PI;
  return {ahead: x*sin - z*cos, right: x*cos + z*sin, turn: ((b[3] - a[3])%round + 1.5*round)%round - round/2, up: b[4] - a[4]};
};
const told = d => Object.entries(d).map(([k, v]) => `${k} ${v.toFixed(2)}`).join(', ');

/* ───────── the picture, and what is shown ───────── */

const first = await look('first');
check('there is a picture', first.edges > 1 && first.mean > 30, `brightness ${first.mean.toFixed(0)}, edges ${first.edges.toFixed(1)}`);
let a = await stand();
await pass(7, .5);
let b = await stand();
check('they stroll by themselves', Math.hypot(b[1] - a[1], b[2] - a[2]) > 1 || Math.abs(b[3] - a[3]) > .05, `${show(a)} to ${show(b)}`);

/* ───────── keys ───────── */

await open('Place');
await press('hall', 'Great basin');
const word = await arrive();
check('a hall to go to', /Basin/.test(await about()) && await pressed('hall', 'Great basin') && /on the way/i.test(word), `${await about()}, “${word}”`);
await look('basin');
await press('show', 'Walk yourself');
check('walking oneself', await pressed('show', 'Walk yourself') && /lets the visitor go on alone/.test(await page.innerText('.word')), await page.innerText('.word'));
await page.focus('#c');
const hold = async (key, seconds = .6) => {
  const a = await stand();
  await page.keyboard.down(key);
  await pass(seconds, .1);
  await page.keyboard.up(key);
  await pass(.3, .1);
  return between(a, await stand());
};
for (const [key, name, good] of [
  ['ArrowRight', 'turns', d => d.turn > .2 && Math.abs(d.ahead) < .1], ['ArrowLeft', 'turns the other way', d => d.turn < -.2],
  ['s', 'back', d => d.ahead < -1], ['w', 'ahead', d => d.ahead > 1], ['ArrowDown', 'back, too', d => d.ahead < -1],
  ['ArrowUp', 'ahead, too', d => d.ahead > 1], ['a', 'to the left', d => d.right < -1], ['d', 'to the right', d => d.right > 1],
]) {
  const d = await hold(key);
  check(`key ${key}: ${name}`, good(d), told(d));
}
await page.keyboard.press('Space');
await pass(3); // light still comes to where one could walk now
await look('pause');
const quiet = await look('paused');
await pass(2, .5);
const later = await look('still paused');
const moved = await hold('ArrowRight', .3);
check('Space: all stands still, but one can look around', differ(quiet, later) < .3 && moved.turn > .1, `differs by ${differ(quiet, later).toFixed(2)}, ${told(moved)}`);
check('and the page says so', /Space lets it go on/.test(await page.innerText('.word')));
await page.keyboard.press('Space');
await pass(1, .5);
const awake = await look('goes on');
const wavy = differ(awake, await look('water'));
check('Space again: the water moves', wavy > .3, `differs by ${wavy.toFixed(2)}`);
await page.keyboard.press('t');
await pass(.02, .02);
check('key t: they stroll again', await pressed('show', 'Stroll'));
await page.keyboard.press('h');
check('key h puts the controls aside', !await page.isVisible('.bar') && await page.isVisible('.back'));
await page.keyboard.press('h');
check('and brings them back', await page.isVisible('.bar'));
await page.keyboard.press('Escape');
check('Escape puts them aside, too', !await page.isVisible('.bar'));

/* ───────── mouse ───────── */

const middle = [width/2, height*.45];
a = await stand();
await page.mouse.move(...middle);
await page.mouse.down();
await page.mouse.move(middle[0] - 30, middle[1] + 10);
await pass(.1, .1);
await page.mouse.move(middle[0] - 60, middle[1] + 20);
await pass(.1, .1);
await page.waitForTimeout(150); // or it would throw the view
await page.mouse.up();
await pass(.2, .1);
b = between(a, await stand());
await open('Place');
check('dragging turns the view, and one walks oneself from then on', b.turn > .1 && b.up > .02 && Math.abs(b.ahead) < 2 && await pressed('show', 'Walk yourself'), told(b));
await page.keyboard.press('Escape');
const plain = await look('plain');
await page.mouse.move(...middle);
await page.mouse.wheel(0, -300);
await pass(.6, .2);
check('the wheel brings things nearer', differ(plain, await look('nearer')) > 3);
await page.mouse.wheel(0, 300);
await pass(.6, .2);
// down at the floor or the water, so that there is a place not far away
a = await stand();
await page.mouse.dblclick(width/2, height*.75);
await pass(4, .25);
b = between(a, await stand());
check('a double click goes there', b.ahead > 2, told(b));

/* ───────── fingers ───────── */

const hand = await page.context().newCDPSession(page);
const touch = (type, points) => hand.send('Input.dispatchTouchEvent', {type, touchPoints: points.map(([x, y], id) => ({x, y, id}))});
/** One finger goes from one place to another and stays there for a while. */
async function push(from, to, seconds) {
  const a = await stand();
  await touch('touchStart', [from]);
  await pass(.1, .1);
  for (let i = 1; i <= 4; i++) await touch('touchMove', [[0, 1].map(k => from[k] + (to[k] - from[k])*i/4)]);
  await pass(seconds, .1);
  const thumb = await page.isVisible('#stick');
  await page.waitForTimeout(150); // or it would throw the view
  await touch('touchEnd', []);
  await pass(.2, .1);
  return {thumb, ...between(a, await stand())};
}
await pass(1, .5);
let {thumb, ...d} = await push([width*.7, height*.4], [width*.7 - 60, height*.4], .3);
check('a finger turns the view', !thumb && d.turn > .1 && Math.abs(d.ahead) < 1.5, told(d));
({thumb, ...d} = await push([width*.15, height*.8], [width*.15, height*.8 + 40], .8));
check('in the lower left it walks', thumb && d.ahead < -.5 && Math.abs(d.turn) < .05, told(d));
check('and lets go', !await page.isVisible('#stick'));

/* ───────── the other controls ───────── */

await open('Place');
check('no time for pictures while nobody shows any', !await page.isVisible('[data-id=every]'));
await press('show', 'Pictures');
await arrive();
check('pictures', await pressed('show', 'Pictures') && await page.isVisible('[data-id=every]'), await about());
await look('a picture');
await slide('every', 15);
a = await stand();
await pass(8, 1);
b = await stand();
check('a picture stands still', Math.hypot(a[1] - b[1], a[2] - b[2]) < 1.5, `${show(a)} to ${show(b)}, ${await reads('every')}`);
// the next one waits for its light, too
await page.evaluate(async ([x, z]) => {
  for (let i = 0; i < 300; i++) {
    __step(.5, false);
    await __pool.settled();
    const s = __pool.stand();
    if (Math.hypot(s[1] - x, s[2] - z) > 20) break;
  }
}, [a[1], a[2]]);
b = await stand();
const another = await look('another picture');
check('and gives way to another', Math.hypot(a[1] - b[1], a[2] - b[2]) > 20 && another.edges > 1, await about());

await open('Mood');
for (const [id, words] of [['waves', ['Still', 'Gentle', 'Lively']], ['haze', ['Clear', 'Damp', 'Steamy']]]) {
  const said = [];
  for (const v of [0, .4, 1]) {
    await slide(id, v);
    said.push(await reads(id));
  }
  check(`${id}`, said.join() === words.join(), said.join(', '));
  await slide(id, .4);
}
await press('light', 'Dark');
await arrive();
check('dark rooms', await pressed('light', 'Dark') && /Dim|Dark|Glow/.test(await about()), await about());
await look('dark');
await press('light', 'All');

await open('Place');
await press('show', 'Stroll');
a = await stand();
await press('trip', 'One level down');
const riding = await about();
await pass(1.5, .25);
await look('a slide');
await arrive();
b = await stand();
check('a slide leads one level down', /slide/.test(riding) && b[0] === a[0] + 1, `${riding}, then ${await about()}`);
await look('below');
await page.keyboard.press('Digit3');
await arrive();
check('key 3: the third hall', /Rotunda/.test(await about()) && await pressed('hall', 'Rotunda'), await about());
await look('rotunda');
a = await stand();
await press('trip', 'Another place');
await arrive();
b = await stand();
check('another place', Math.hypot(a[1] - b[1], a[2] - b[2]) > 20 && a[0] === b[0], await about());

await open('Performance');
const drawn = () => page.evaluate(() => [...__pool.drawn()]);
const whole = await drawn();
await press('resolution', '50 %');
const half = await drawn();
check('half as many pixels along an edge', Math.abs(half[0] - width/2) < 2 && Math.abs(half[1] - height/2) < 2, `${whole.join('x')}, then ${half.join('x')}`);
await press('resolution', 'Dynamic');
await press('rate', '30');
check('frames a second', await pressed('rate', '30'));
await page.click('.ask');
check('what one can do here is told', /strolls through the maze/.test(await page.innerText('.help')));
await page.keyboard.press('Escape');

/* ───────── a narrow window ───────── */

await page.setViewportSize({width: 320, height: 568});
await pass(.4, .2);
for (const name of ['Place', 'Mood', 'Performance']) {
  await open(name);
  await page.waitForTimeout(100);
  const out = await page.evaluate(() => [...document.querySelectorAll('.panel button, .panel input, .panel label, .panel output, h1')]
    .filter(e => e.checkVisibility() && !e.closest('.strip'))
    .filter(e => { const r = e.getBoundingClientRect(); return r.left < -1 || r.right > innerWidth + 1; })
    .map(e => e.textContent || e.tagName));
  check(`${name} fits into a narrow window`, !out.length, out.join(', '));
}
const tall = await look('narrow');
check('and there is a picture in it', tall.edges > .5);
await page.close();

/* ───────── when things go wrong ───────── */

const without = await visit({}, {before: () => Object.defineProperty(navigator, 'gpu', {value: undefined})});
await without.waitForFunction(() => /WebGPU/.test(document.getElementById('loadt').textContent), null, {timeout: 20000}).catch(() => {});
check('a browser without WebGPU is told so', /needs WebGPU/.test(await without.innerText('#loadt')), await without.innerText('#loadt'));
await without.close();

// Phones take the graphics device away at times.
const taken = await visit({}, {
  size: {width: 240, height: 160},
  expected: /lost|destroyed/i,
  before: () => {
    const ask = GPUAdapter.prototype.requestDevice;
    window.devices = [];
    GPUAdapter.prototype.requestDevice = async function(...all) {
      const device = await ask.apply(this, all);
      window.devices.push(device);
      return device;
    };
  },
});
const runs = n => taken.waitForFunction(n => window.devices?.length === n && window.__pool?.stand().length === 5 && window.__pool.drawn().length === 2
  && !document.querySelector('#load:not(.done)'), n, {timeout: 300000}).then(() => true, () => false);
check('a page by itself', await runs(1));
a = await taken.evaluate(() => [...__pool.stand()]);
await taken.evaluate(() => window.devices[0].destroy());
check('a lost device is opened again', await runs(2));
b = await taken.evaluate(() => [...__pool.stand()]);
check('at the same place', a[0] === b[0] && Math.hypot(a[1] - b[1], a[2] - b[2]) < 30, `${show(a)} to ${show(b)}`);

await end();
