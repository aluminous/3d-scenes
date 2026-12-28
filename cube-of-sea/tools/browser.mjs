// What the tools share that open a page of the scene: a server, a headless Chromium that draws in software, dice and a
// clock for the page, a hand to use it with, and the lines that a test prints. Needs Playwright with Chromium.

import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright'); // import would not look for it in NODE_PATH

// ---------------------------------------------------------------- pages

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml' };

/** Serves a folder to this machine for as long as the program runs. Returns its address. */
export async function serve(folder) {
  if (!fs.existsSync(path.join(folder, 'index.html'))) throw new Error(`There is no page in ${path.resolve(folder)}`);
  const server = http.createServer((ask, answer) => {
    const file = path.join(folder, new URL(ask.url, 'http://x').pathname.replace(/\/$/, '/index.html'));
    fs.readFile(file, (error, data) => {
      answer.writeHead(error ? 404 : 200, { 'content-type': TYPES[path.extname(file)] ?? 'application/octet-stream' });
      answer.end(data);
    });
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  server.unref();
  return `http://127.0.0.1:${server.address().port}/`;
}

const SOFTWARE = ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'];
const SWITCHES = {
  webgl: SOFTWARE,
  webgpu: [
    ...SOFTWARE, '--enable-unsafe-webgpu', '--enable-features=Vulkan',
    '--use-vulkan=swiftshader', '--use-webgpu-adapter=swiftshader',
  ],
  old: [...SOFTWARE, '--disable-features=WebGPU', '--disable-blink-features=WebGPU'], // a browser that knows no WebGPU
};
const browsers = {}; // that are running, by their switches
process.on('SIGTERM', () => process.exit(143)); // else Playwright only closes them, and a test goes on without

// What is no fault: blocked files, slow reading of pictures, and that the graphics are gone when a test takes them away
const NOISE = /ERR_FAILED|GPU stall|GL_CLOSE_PATH|external Instance reference/;

/**
 * Opens a page, and tells of everything that goes wrong in it.
 *   gpu: which of the SWITCHES; size: of the window; touch: on a phone; calm: for somebody who wants less motion
 *   live: with its own clock, see `before`; only: the one cube that the original gets ready; block: what not to load
 *   spoil: 'device' for a browser that has WebGPU but gives no device, 'shader' for one that turns down a shader
 */
export async function open(url, how = {}) {
  const { gpu = 'webgl', size = [1280, 800], touch = false, calm = false, live, only, spoil, block = /^https:/ } = how;
  const browser = (browsers[gpu] ??= await chromium.launch({ args: SWITCHES[gpu] }));
  const page = await browser.newPage({
    viewport: { width: size[0], height: size[1] },
    hasTouch: touch,
    isMobile: touch,
    permissions: touch ? ['accelerometer', 'gyroscope', 'magnetometer'] : [], // or the page is told no when it asks
    reducedMotion: calm ? 'reduce' : 'no-preference',
  });
  page.on('pageerror', (e) => say(false, e.stack ?? e));
  page.on('console', (m) => {
    if (NOISE.test(m.text())) return;
    if (m.type() === 'error') say(false, m.text());
    if (m.type() === 'warning') console.log('    ', m.text());
  });
  await page.route(block, (r) => r.abort());
  await page.addInitScript(before, { live, only, spoil });
  await page.goto(url);
  return page;
}

/** Closes the browsers. */
export async function stop() {
  for (const [name, browser] of Object.entries(browsers)) {
    delete browsers[name];
    await browser.close();
  }
}

/** In the page, before its own scripts run. */
async function before({ live, only, spoil }) {
  // Dice that fall the same way every time
  let a = 1;
  window.shuffle = (seed) => { a = seed; };
  Math.random = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };

  // Time stands still until go() moves it on by some seconds
  if (!live) {
    let tick, now = 0;
    window.requestAnimationFrame = (f) => { tick = f; return 0; };
    window.go = (seconds) => { for (let i = 0; i < seconds * 60; i++) tick(now += 1000 / 60); };
  }

  // The middle of all places on the canvas where a test holds and nothing lies on top, and how many of them there are
  window.spot = (test) => {
    const canvas = document.getElementById('scene'), all = [];
    for (let y = 6; y < innerHeight; y += 6) {
      for (let x = 6; x < innerWidth; x += 6) if (document.elementFromPoint(x, y) === canvas && test(x, y)) all.push({ x, y });
    }
    if (!all.length) return null;
    const middle = (k) => all.reduce((sum, p) => sum + p[k], 0) / all.length, mx = middle('x'), my = middle('y');
    const off = (p) => Math.hypot(p.x - mx, p.y - my);
    return { ...all.reduce((p, q) => (off(q) < off(p) ? q : p)), size: all.length };
  };

  // Draws, and returns the mean colour of the picture
  window.look = (draw) => {
    const [w, h] = [42, 50], small = new OffscreenCanvas(w, h).getContext('2d'), sum = [0, 0, 0];
    draw();
    small.drawImage(document.getElementById('scene'), 0, 0, w, h);
    small.getImageData(0, 0, w, h).data.forEach((v, i) => { if (i % 4 < 3) sum[i % 4] += v / (w * h); });
    return sum.map(Math.round);
  };

  // The graphics device of the port, to wait for
  if (window.GPUAdapter) {
    const ask = GPUAdapter.prototype.requestDevice;
    GPUAdapter.prototype.requestDevice = async function (...what) {
      if (spoil === 'device') throw new DOMException('There is no device', 'OperationError');
      return (window.device = await ask.apply(this, what));
    };
  }
  if (spoil === 'shader') {
    const make = GPUDevice.prototype.createShaderModule;
    GPUDevice.prototype.createShaderModule = function (what) { return make.call(this, { ...what, code: `${what.code} nonsense` }); };
  }

  if (only) {
    const { CUBES } = await import('/js/cubes.js');
    for (const c of CUBES) if (c.id !== only) c.ready = new Promise(() => {});
  }
}

// ---------------------------------------------------------------- tests

let part = '', checks = 0, failed = 0;

/** The line for one check. */
export function say(ok, ...words) {
  checks++;
  if (!ok) failed++;
  console.log(ok ? 'PASS' : 'FAIL', part && part.padEnd(10), ...words.map((w) => `${typeof w === 'number' ? +w.toFixed(2) : w}`));
}

/** Runs those parts whose names begin with one that was asked for, or all. The exit code is 1 if anything fails. */
export async function run(parts, asked) {
  const names = Object.keys(parts), strange = asked.filter((a) => !names.some((n) => n.startsWith(a)));
  if (strange.length) throw new Error(`There is no part ${strange.join(', ')}. The parts are ${names.join(', ')}.`);
  for (part of names.filter((n) => !asked.length || asked.some((a) => n.startsWith(a)))) {
    const late = new Promise((_, fail) => { setTimeout(fail, 300e3, new Error('This takes longer than five minutes')).unref(); });
    await Promise.race([parts[part](), late]).catch((e) => say(false, e.stack));
    await stop();
  }
  console.log(`${checks - failed} of ${checks} checks passed`);
  process.exitCode = failed ? 1 : 0;
}

/** Waits until a test holds in the page. Returns whether it did within a minute. */
export async function until(page, test, arg) {
  try {
    await page.waitForFunction(test, arg, { polling: 100, timeout: 60e3 }); // by itself it would wait for frames of the page
    return true;
  } catch (e) {
    if (e.name === 'TimeoutError') return false;
    throw e;
  }
}

/** Waits until the scene is there. */
export const ready = (page) =>
  until(page, () => document.body.classList.contains('ready') && document.getElementById('message').hidden);

/** What stands where the scene should be, if it is not there. */
export const notice = (page) => page.evaluate(() => {
  const { hidden, textContent } = document.getElementById('message');
  return !hidden && !document.body.classList.contains('ready') && textContent.trim();
});

/** Whether a picture shows something, by its mean colour. */
export const lit = (colour) => colour.every((v) => v > 20);

/** A hand on the mouse, or on the screen: down, move, up, tap at { x, y }. A second place is that of a second finger. */
export async function hand(page, touch) {
  const { mouse, touchscreen } = page;
  if (!touch) {
    return {
      down: async ({ x, y }) => { await mouse.move(x, y); await mouse.down(); },
      move: ({ x, y }) => mouse.move(x, y),
      up: () => mouse.up(),
      tap: ({ x, y }) => mouse.click(x, y),
    };
  }
  const session = await page.context().newCDPSession(page);
  const tell = (type, places) => {
    const touchPoints = places.map(({ x, y }, id) => ({ x, y, id }));
    return session.send('Input.dispatchTouchEvent', { type, touchPoints });
  };
  const down = (...places) => tell('touchStart', places), move = (...places) => tell('touchMove', places), up = () => tell('touchEnd', []);
  return {
    down, move, up,
    tap: ({ x, y }) => touchscreen.tap(x, y),
    swipe: async ({ x, y }) => {
      await down({ x, y });
      for (let i = 1; i <= 8; i++) await move({ x: x - 20 * i, y });
      await up();
    },
  };
}
