// Clicks through the web page: the controls, the keys, the mouse and two fingers, and says what does not do what it should.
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
const page = await browser.newPage({viewport: {width, height}, hasTouch: true});
page.on('pageerror', e => check('no errors', false, String(e.stack || e).slice(0, 600)));
const said = new Set(); // one mistake is told of with every frame
page.on('console', m => {
  const text = m.text().slice(0, 1200);
  if (!['error', 'warning'].includes(m.type()) || /fonts\.g|ERR_|Failed to load/.test(text) || said.has(text)) return;
  said.add(text);
  check('no errors', false, text);
});
await page.addInitScript(o => { window.__OPT = o; }, {manual: true, quality: +(process.env.QUALITY ?? 0), dpr: 1});
await page.goto(address);
const loaded = () => window.__pool && !document.getElementById('load') || document.getElementById('again')?.hidden === false;
await Promise.race([failed, page.waitForFunction(loaded, null, {timeout: 600000}).catch(() => {})]);
check('the scene is there', await page.evaluate(() => !!window.__pool && !document.getElementById('load')), await page.evaluate(() => window.__pool?.about() ?? document.getElementById('loadt').textContent));

/** Lets seconds pass, in steps. */
const pass = (seconds, step = .1) => page.evaluate(async ([n, step]) => {
  for (let i = 0; i < n; i++) {
    __pool.draw(step);
    await __pool.settled();
  }
}, [Math.ceil(seconds/step), step]);
let number = 0;
/** The picture as it is: brightness, how much neighbours differ, and a small copy to compare with others. */
async function look(name) {
  await pass(.02, .02);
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

/** Ends it all. */
async function end() {
  await browser.close();
  server.close();
  console.log(wrong ? `${wrong} wrong` : 'all fine');
  process.exit(wrong ? 1 : 0);
}
if (wrong) await end();

await pass(3);
const first = await look('first');
check('there is a picture', first.edges > 1 && first.mean > 30, `brightness ${first.mean.toFixed(0)}, edges ${first.edges.toFixed(1)}`);

await end();
