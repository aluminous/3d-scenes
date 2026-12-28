// index.html runs this instead of the scene if the address ends in #speed. It tells how long a frame takes on this
// device: both versions of the scene draw every cube as fast as they can, first in the same number of pixels.

import { CUBES } from './cubes.js';
import { QUALITIES, pixels } from './size.js';

// The original comes with its own page: that stands here while it is measured
const own = [...document.querySelectorAll('link[rel=stylesheet]')].filter((e) => /^(style|panel)\.css$/.test(e.getAttribute('href')));
const theirs = new DOMParser().parseFromString(await (await fetch('webgl/index.html')).text(), 'text/html');
theirs.querySelectorAll('script').forEach((e) => e.remove());
document.body.replaceChildren(...theirs.body.childNodes);
await new Promise((onload, onerror) => document.head.append(Object.assign(document.createElement('link'), { rel: 'stylesheet', href: 'webgl/style.css', onload, onerror })));
own.forEach((e) => e.remove());

const panel = document.body.appendChild(document.createElement('section'));
panel.className = 'plate';
panel.innerHTML = `
  <style>
    #speed { position: absolute; inset: 0; margin: auto; width: min(25rem, calc(100% - 32px)); height: fit-content; max-height: calc(100% - 32px); overflow: auto; padding: 20px; border-radius: 20px; background: #04262f; font-size: 15px; }
    #speed h2 { margin: 0 0 10px; font-size: 22px; }
    #speed table { width: 100%; margin: 12px 0; border-collapse: collapse; font-variant-numeric: tabular-nums; }
    #speed :is(th, td) { padding: 6px 0 6px 10px; border-bottom: 1px solid var(--line); font-weight: 400; text-align: right; vertical-align: bottom; }
    #speed :is(th, td):first-child { padding-left: 0; text-align: left; }
    #speed button { padding: 10px 18px; border-radius: 22px; background: var(--buoy); color: #04262f; }
  </style>
  <h2>Milliseconds a frame</h2><p role="status"></p>`;
panel.id = 'speed';
const say = (text) => { panel.querySelector('p').textContent = text; };
const names = [...document.querySelectorAll('#cubes span')].map((s) => s.textContent);
const breath = () => new Promise((r) => setTimeout(r));

// Both versions ask for their next frame as ever, but get it when it is due here, and see 60 of them a second
let next, now = 0, device;
window.requestAnimationFrame = (f) => { next = f; return 1; };
const frame = () => next((now += 1000 / 60));
if (window.GPUAdapter) {
  const ask = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (...how) { return (device = await ask.apply(this, how)); };
}

/** The time for a frame, simulation included: the median of seven rounds. done: waits until the graphics chip is idle */
async function time(done) {
  const round = async (frames) => {
    await breath();
    const start = performance.now();
    for (let i = 0; i < frames; i++) frame();
    await done();
    return (performance.now() - start) / frames;
  };
  const few = Math.min(Math.max(Math.round(150 / await round(1)), 1), 10), times = [];
  for (let i = 0; i < 7; i++) times.push(await round(few));
  return times.sort((a, b) => a - b)[3];
}
/** Lets a cube run for a while: the last one dissolves, and the yacht comes in. */
async function settle(done) {
  const start = performance.now();
  for (let i = 0; i < 6 && performance.now() - start < 1500; i++) {
    for (let k = 0; k < 8; k++) frame();
    await done();
    await breath();
  }
}

async function original() {
  const { app, choose } = await import('../webgl/js/main.js');
  await app.start;
  await app.rest;
  app.paused = false;
  const { gl, quality } = app, times = [];
  const done = () => gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
  for (const [i, { id }] of CUBES.entries()) {
    say(`Measuring the WebGL version: ${names[i]}`);
    await choose(id);
    await settle(done);
    times.push(await time(done));
  }
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  return { quality, times, size: [gl.drawingBufferWidth, gl.drawingBufferHeight], chip: info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : '' };
}

/** size: that of the original. quality: as well */
async function port(size, quality) {
  if (!navigator.gpu) throw new Error('this browser does not have it.');
  const old = document.getElementById('scene'), canvas = old.cloneNode();
  old.replaceWith(canvas);
  const { default: init, Sea } = await import('../sea/sea.js');
  await init();
  const sea = await Sea.open(canvas, QUALITIES.indexOf(quality), 0, false, breath), times = [], usual = [];
  const w = canvas.clientWidth, h = canvas.clientHeight, shown = pixels(w, h, quality);
  const resize = (...how) => sea.resize(w, h, 28, 28, Math.min(40, h * 0.06), 26, ...how);
  const done = () => device.queue.onSubmittedWorkDone();
  next = () => {
    if (sea.update(1 / 60)) sea.draw();
  };
  const go = async (i) => {
    sea.set_control('cube', i);
    do {
      frame();
      sea.work(40);
      await done();
      await breath();
    } while (sea.is_late());
  };
  resize(...shown);
  for (const i of CUBES.keys()) await go(i); // so that none is built while others are measured
  for (const i of CUBES.keys()) {
    say(`Measuring the WebGPU version: ${names[i]}`);
    await go(i);
    resize(...shown);
    await settle(done);
    usual.push(await time(done));
    resize(...size, 1);
    times.push(await time(done));
  }
  return { quality, times, usual, size: shown.slice(0, 2), share: shown[2] };
}

try {
  const a = await original();
  let b, why;
  try {
    b = await port(a.size, a.quality);
  } catch (e) { why = e.message ?? e; }
  const ms = (v) => (v === undefined ? '–' : v.toFixed(1));
  const rows = [['', 'WebGL', 'WebGPU', 'WebGPU as shown'], ...names.map((name, i) => [name, ms(a.times[i]), ms(b?.times[i]), ms(b?.usual[i])])];
  const about = [`${a.size.join(' × ')} pixels, ${a.quality} quality.`];
  about.push(b ? `As shown: ${b.size.join(' × ')}, with water at ${Math.round(100 * b.share)}%, ${b.quality} quality.` : `WebGPU does not work here: ${why}`);
  about.push(a.chip);
  say('Less is better. A frame may take 16.7 at 60 frames a second.');
  const table = panel.appendChild(document.createElement('table'));
  for (const [i, row] of rows.entries()) {
    for (const [k, text] of row.entries()) {
      const cell = document.createElement(i && k ? 'td' : 'th');
      cell.textContent = text;
      (k ? table.rows[i] : table.insertRow()).append(cell);
    }
  }
  panel.appendChild(document.createElement('p')).textContent = about.join(' ');
  const copy = panel.appendChild(document.createElement('button'));
  copy.type = 'button';
  copy.textContent = 'Copy';
  copy.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText([...rows.map((r) => r.join('\t')), ...about].join('\n'));
      copy.textContent = 'Copied';
    } catch { copy.textContent = 'Copying is not allowed here'; }
  });
} catch (e) {
  console.error(e);
  say(`This went wrong: ${e.message ?? e}`);
}
panel.dataset.done = '';
