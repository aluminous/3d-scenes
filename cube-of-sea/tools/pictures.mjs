// node tools/pictures.mjs <folder of the original> <output folder> [name ...]
//
// Draws the pictures listed in pictures.txt with the WebGL original, in a headless browser that renders in software.
// core/examples/pictures.rs draws the same ones with the port, and compare-pictures.py compares them.
// With FRAMES=5 in the environment it draws each of them five more times, and tells the median of the times that takes.
// Needs Playwright with Chromium.

import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright');
const [root, out, ...names] = process.argv.slice(2);
const list = fs.readFileSync(new URL('pictures.txt', import.meta.url), 'utf8').split('\n').filter((l) => l && l[0] !== '#').map((l) => {
  const [name, cube, quality, ...rest] = l.split(/\s+/), [w, h, , az, el, zoom] = rest.map(Number);
  return { name, cube, quality, w, h, scene: rest[2], az, el, zoom, frames: Number(process.env.FRAMES ?? 0) };
}).filter((p) => !names.length || names.some((n) => p.name.startsWith(n)));
fs.mkdirSync(out, { recursive: true });

const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css' };
const server = http.createServer((ask, answer) => {
  const file = path.join(root, new URL(ask.url, 'http://x').pathname.replace(/\/$/, '/index.html'));
  fs.readFile(file, (error, data) => {
    answer.writeHead(error ? 404 : 200, { 'content-type': types[path.extname(file)] ?? 'application/octet-stream' });
    answer.end(data);
  });
});
await new Promise((r) => server.listen(0, r));
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });

/** Before the page loads: random numbers that can be chosen, no frames of its own, and none of the other cubes. */
const before = async (id) => {
  let a = 1;
  window.shuffle = (seed) => { a = seed; };
  Math.random = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  window.requestAnimationFrame = () => 0;
  const { CUBES } = await import('/js/cubes.js');
  for (const c of CUBES) if (c.id !== id) c.ready = new Promise(() => {});
};

const draw = async (p) => {
  const { app, draw, flow } = await import('/js/main.js');
  await app.start;
  const { World } = await import('/js/world.js');
  const { longSpacing, shortSpacing } = await import('/js/renderer.js');
  const { place, renderer, camera } = app, q = renderer.q;
  window.shuffle(9);
  const world = app.world = place.world = new World(place, { modes: q.modes, grid: longSpacing(q), gridB: shortSpacing(q) });
  world.spray.attach(app.gl);
  world.reset();
  renderer.enter(place);
  const canvas = document.getElementById('scene');
  [canvas.width, canvas.height] = [p.w, p.h];
  renderer.resize(p.w, p.h);
  camera.home();
  camera.layout(p.w, p.h, { left: 28, right: 28, top: 40, bottom: 26 });
  Object.assign(camera, { az: p.az, el: p.el, zoom: p.zoom });
  app.fit = false;

  const { boat } = world;
  const play = (n) => { for (let i = 0; i < n; i++) flow(world.advance(1 / 60)); };
  world.setSea(p.scene === 'storm' ? 1 : place.sea, true);
  for (let i = 0; i < 20; i++) world.advance(1 / 20);
  if (p.scene === 'arrive') world.arrive();
  if (p.scene === 'lean') world.setLean(0.8, -0.5);
  if (p.scene === 'lift') {
    world.grabBoat([...boat.pos]);
    world.dragBoat([boat.pos[0], boat.pos[1] + 1.5, boat.pos[2]]);
    play(50);
    world.dropBoat();
  }
  play({ rest: 60, arrive: 110, storm: 100, lift: 22, lean: 60 }[p.scene]);
  draw(0);
  const picture = canvas.toDataURL(), times = [];
  for (let i = 0; i < p.frames; i++) {
    const start = performance.now();
    draw(0);
    app.gl.readPixels(0, 0, 1, 1, app.gl.RGBA, app.gl.UNSIGNED_BYTE, new Uint8Array(4)); // waits until it is done
    times.push(performance.now() - start);
  }
  return { picture, time: times.sort((a, b) => a - b)[p.frames >> 1] };
};

for (const group of Object.values(Object.groupBy(list, (p) => `${p.cube} ${p.quality}`))) {
  const { cube, quality } = group[0];
  const page = await browser.newPage();
  page.on('pageerror', (e) => console.log(String(e.stack ?? e)));
  await page.route(/^https:/, (r) => r.abort());
  await page.addInitScript(before, cube);
  await page.goto(`http://localhost:${server.address().port}/?quality=${quality}&cube=${cube}`);
  for (const p of group) {
    const start = Date.now(), { picture, time } = await page.evaluate(draw, p);
    fs.writeFileSync(path.join(out, `${p.name}.png`), Buffer.from(picture.split(',')[1], 'base64'));
    console.log(p.name, p.frames ? `${time.toFixed(0)} ms a frame` : `${((Date.now() - start) / 1000).toFixed(1)} s`);
  }
  await page.close();
}
await browser.close();
server.close();
