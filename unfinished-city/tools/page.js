'use strict';
/* ---------------------------------------------------------------------------
   page.js : what the tools in this folder share
   Serves a copy of the scene, opens it in Chromium, stops its own loop, and
   paints and reads back one frame at a time.
--------------------------------------------------------------------------- */
const fs = require('fs');
const http = require('http');
const path = require('path');
const { chromium } = require('playwright');
const { PACK, FIRST, PORT, LISTEN } = require('./scene.js');

const SCENE = path.resolve(__dirname, '..');
const SHOTS = path.join(__dirname, 'shots');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.wasm': 'application/wasm' };
/* Chromium leaves WebGPU out where there is no graphics chip, unless told to do it in software */
const SOFTWARE = ['--enable-unsafe-webgpu', '--use-angle=swiftshader', '--use-vulkan=swiftshader', '--enable-features=Vulkan', '--ignore-gpu-blocklist', '--disable-gpu-watchdog'];

/* Reads --name=value and --name from the command line. A name that is not among
   the defaults prints the usage text and stops, so a slip cannot go unnoticed. */
function options(usage, defaults) {
  const flags = { ...defaults }, words = [];
  for (const arg of process.argv.slice(2)) {
    const [, name, value] = /^--([^=]+)(?:=(.*))?$/.exec(arg) || [];
    if (!name) words.push(arg);
    else if (name in defaults) flags[name] = value ?? true;
    else { console.log(usage); process.exit(name === 'help' ? 0 : 2); }
  }
  return { flags, words };
}
const list = (text) => String(text).split(',').filter(Boolean);

/* a folder on a port of its own, for this machine only */
function serve(root) {
  const server = http.createServer((request, response) => {
    const name = decodeURIComponent(request.url.split('?')[0]), file = path.join(root, name === '/' ? 'index.html' : name);
    fs.readFile(file.startsWith(root + path.sep) ? file : '', (error, data) => {
      response.writeHead(error ? 404 : 200, { 'content-type': TYPES[path.extname(file)] || 'application/octet-stream' });
      response.end(error ? '' : data);
    });
  });
  server.unref();
  return new Promise((done) => server.listen(0, '127.0.0.1', () => done(server)));
}

/* is it the version in Rust? */
const isPort = (scene) => fs.existsSync(path.join(scene, 'city_bg.wasm'));

/* every page gets a browser to itself: pages that share one have to take turns drawing */
const browsers = new Set();

/* Opens the scene in `scene`, either version, and waits until its city stands.
   `size` is width x height x pixel density, `calm` a reader who has asked for
   less motion, `first` a function to run in the page before anything else does.
   Leaves window.scene in the page: see scene.js. */
async function open({ scene = SCENE, size = '390x720x1', touch = false, calm = false, first, complain = console.error }) {
  const root = path.resolve(scene), [width, height, deviceScaleFactor = 1] = size.split('x').map(Number);
  if (!fs.existsSync(path.join(root, 'index.html'))) throw new Error(`there is no index.html in ${root}`);
  const port = isPort(root);
  if (fs.existsSync(path.join(root, 'build.sh'))) throw new Error(`build the page in ${root} first, with build.sh, and name its dist folder`);
  const launch = port ? { args: SOFTWARE, executablePath: process.env.WEBGPU_CHROMIUM || undefined } : {};
  const [server, browser] = await Promise.all([serve(root), chromium.launch(launch)]); browsers.add(browser);
  const page = await browser.newPage({
    viewport: { width, height }, deviceScaleFactor, hasTouch: touch, isMobile: touch, reducedMotion: calm ? 'reduce' : 'no-preference',
  });
  page.setDefaultTimeout(300000);
  page.on('pageerror', (e) => complain(`page error: ${e.stack || e}`));
  /* Chromium remarks on every picture that is read back, which is what these tools do, and on draws that turn out empty */
  page.on('console', (m) => { if (!/ReadPixels|instance count of 0/.test(m.text())) complain(`console ${m.type()}: ${m.text()}`); });
  const broken = new Promise((_, fail) => { page.once('pageerror', () => fail(new Error('the page broke before it could start'))); });
  broken.catch(() => {}); /* later on that is for `complain` alone */
  await page.route(/^https:/, (r) => r.fulfill({ contentType: 'text/css', body: '' })); /* the letters from elsewhere: nothing here waits for them */
  if (port) await page.addInitScript(LISTEN);
  if (first) await page.addInitScript(first);
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  const stands = () => window.city?.board || (typeof UC !== 'undefined' && UC.app && UC.app.S.phase !== 'wait') || !document.getElementById('note').hidden;
  await Promise.race([broken, page.waitForFunction(stands, null, { polling: 100 })]);
  const note = await page.evaluate(() => (document.getElementById('note').hidden ? '' : document.getElementById('note-text').textContent));
  if (note) throw new Error(`the page says: ${note}`);
  await page.evaluate(PACK); await page.evaluate(await page.evaluate(() => !!window.city?.board) ? PORT : FIRST); /* without WebGPU the port shows the first version */
  return page;
}

const close = async (page) => { const browser = page.context().browser(); browsers.delete(browser); await browser.close(); };

/* Stops the page's own loop. From here on it paints only when asked to, at full
   size and with a fixed amount of detail, however fast this machine is. */
async function stop(page, detail = 1.5) {
  await page.evaluate((detail) => new Promise((done) => {
    const real = window.requestAnimationFrame.bind(window); window.requestAnimationFrame = () => 0;
    real(() => { scene.fine(1, detail); done(); }); /* after a frame that was already on its way */
  }), detail);
}

/* What stands hidden is judged from earlier frames, so paint a few first. */
const settle = (page, frames = 4) => page.evaluate(async (n) => { while (n--) { scene.paint(); await scene.answered(); } }, frames);

/* Paints one frame and reads it back, bottom row first. */
async function paint(page) {
  const picture = await page.evaluate(() => ({ ...scene.picture(), error: scene.fault() }));
  return { ...picture, data: Buffer.from(picture.data, 'base64') };
}

/* How far apart two pictures are, in grey levels out of 255. `faint` and `clear`
   are the share of pixels, in percent, that are more than 8 and 32 levels off. */
function difference(a, b) {
  if (a.width !== b.width || a.height !== b.height) throw new Error(`the pictures differ in size: ${a.width} x ${a.height} and ${b.width} x ${b.height}`);
  const n = a.width * a.height, data = Buffer.alloc(n * 4, 255); let sum = 0, faint = 0, clear = 0, most = 0;
  for (let i = 0; i < n * 4; i += 4) {
    const d = Math.abs(a.data[i] - b.data[i]);
    sum += d; if (d > 8) faint++; if (d > 32) clear++; if (d > most) most = d;
    data[i] = data[i + 1] = data[i + 2] = 255 - Math.min(255, d * 4);
  }
  return { mean: sum / n, faint: 100 * faint / n, clear: 100 * clear / n, most, picture: { width: a.width, height: a.height, data } };
}

/* writes a picture to shots/ as a PNG, with a page to do the encoding */
async function save(page, name, { width, height, data }) {
  const url = await page.evaluate(([w, h, text]) => {
    const canvas = Object.assign(document.createElement('canvas'), { width: w, height: h }), pen = canvas.getContext('2d');
    const image = pen.createImageData(w, h), bytes = atob(text);
    for (let y = 0; y < h; y++) for (let i = 0; i < w * 4; i++) image.data[(h - 1 - y) * w * 4 + i] = bytes.charCodeAt(y * w * 4 + i);
    pen.putImageData(image, 0, 0); return canvas.toDataURL('image/png');
  }, [width, height, data.toString('base64')]);
  fs.mkdirSync(SHOTS, { recursive: true });
  fs.writeFileSync(path.join(SHOTS, `${name}.png`), Buffer.from(url.split(',')[1], 'base64'));
}

/* runs a tool, closes its browsers whatever happens, and leaves 1 behind if it found a fault */
async function run(tool) {
  try { process.exitCode = (await tool()) ? 0 : 1; } catch (e) { console.error(e.message); process.exitCode = 1; }
  await Promise.all([...browsers].map((browser) => browser.close()));
}

module.exports = { SCENE, isPort, options, list, open, close, stop, settle, paint, difference, save, run };
