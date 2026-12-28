// Takes pictures of a page at the places in a list, so that they can be compared with one another.
//
//     node tools/shots.mjs PAGE LIST DIR
//     node tools/shots.mjs PAGE LIST time
//
// PAGE is the folder that web/build.sh has filled. native/src/shots.rs takes the same pictures without a browser. With `time`,
// it measures how long a frame takes instead. Needs Playwright.
import { createServer } from 'node:http';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { extname } from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const [root, list, dir] = process.argv.slice(2);
if (dir !== 'time') await mkdir(dir, { recursive: true });

const text = await readFile(list, 'utf8');
const shots = text.split('\n').map(l => l.trim()).filter(l => l && !l.startsWith('#')).map(l => {
  const [name, , , , , ticks, size] = l.split(/\s+/);
  return { line: l, name, ticks: +ticks, size: size.split('x').map(Number) };
});

const types = { '.js': 'text/javascript', '.html': 'text/html', '.wasm': 'application/wasm', '.css': 'text/css', '.json': 'application/json' };
const server = createServer(async (request, answer) => {
  const path = decodeURIComponent(request.url.split('?')[0]);
  const file = path === '/' ? 'index.html' : path.slice(1);
  try {
    const bytes = await readFile(`${root}/${file}`);
    answer.writeHead(200, { 'content-type': types[extname(file)] || 'text/plain' }).end(bytes);
  } catch {
    answer.writeHead(404).end();
  }
}).listen(0);

// WebGPU without a graphics card: with Chromium's own software driver, or with the one that VK_DRIVER_FILES names
const software = ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--use-angle=swiftshader',
  '--enable-features=Vulkan', '--use-vulkan=swiftshader', ...process.env.VK_DRIVER_FILES ? [] : ['--use-webgpu-adapter=swiftshader']];
const browser = await chromium.launch({ args: software });
const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
page.on('pageerror', e => console.log(e.message));
page.on('console', m => m.type() === 'error' && !m.text().includes('ERR_FAILED') && console.log(m.text().slice(0, 600)));
await page.route(/googleapis|gstatic/, r => r.abort());
await page.addInitScript(() => { globalThis.__test = { on: true }; });
await page.goto(`http://localhost:${server.address().port}/`);
await page.waitForFunction(() => globalThis.__ready, null, { timeout: 100000 });

for (const shot of shots) {
  const start = performance.now();
  await page.setViewportSize({ width: shot.size[0], height: shot.size[1] });
  await page.evaluate(setUp, shot);
  if (dir === 'time') {
    const times = await page.evaluate(measure);
    console.log(shot.name.padEnd(10), `${times[3].toFixed(0).padStart(6)} ms, ${times[0].toFixed(0)} to ${times[5].toFixed(0)}`);
    continue;
  }
  const url = await page.evaluate(take, shot.ticks);
  await writeFile(`${dir}/${shot.name}.png`, Buffer.from(url.split(',')[1], 'base64'));
  console.log(`${shot.name} after ${((performance.now() - start) / 1000).toFixed(1)} s`);
}
await browser.close();
server.close();

// the scene knows by itself what to do with a line of the list
async function setUp({ line, size: [width, height] }) {
  const { city, stream } = __city;
  Object.assign(document.getElementById('view'), { width, height });
  city.pose(line);
  while (stream(9)) await new Promise(r => setTimeout(r, 10));
  city.show_all();
}

async function take(ticks) {
  const { city } = __city;
  let url;
  for (let i = 0; i < ticks; i++) {
    city.frame(1 / 30);
    url = document.getElementById('view').toDataURL('image/png'); // it is gone after a while
    await city.settled();
  }
  return url;
}

// milliseconds that six frames take from beginning to end, in order of their size
async function measure() {
  const { city } = __city, times = [];
  for (let i = 0; i < 8; i++) {
    const start = performance.now();
    city.frame(1 / 30);
    await city.settled();
    if (i > 1) times.push(performance.now() - start);
  }
  return times.sort((a, b) => a - b);
}
