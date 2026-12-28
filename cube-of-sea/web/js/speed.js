// index.html runs this instead of the scene if the address ends in #speed. It tells how long a frame takes on this
// device: it draws every cube as fast as it can.

import init, { Sea } from '../sea/sea.js';
import { QUALITIES, pixels } from './size.js';

const canvas = document.getElementById('scene'), w = innerWidth, h = innerHeight;
document.body.replaceChildren(canvas);
const panel = document.body.appendChild(document.createElement('section'));
panel.id = 'speed';
panel.innerHTML = `
  <style>
    #speed { position: absolute; inset: 0; margin: auto; width: min(25rem, calc(100% - 32px)); height: fit-content; max-height: calc(100% - 32px); overflow: auto; padding: 20px; border-radius: 20px; background: #04262f; font-size: 15px; }
    #speed h2 { margin: 0 0 10px; font-size: 22px; }
    #speed table { width: 100%; margin: 12px 0; border-collapse: collapse; font-variant-numeric: tabular-nums; }
    #speed th { padding: 6px 0; border-bottom: 1px solid #fff3; font-weight: 400; text-align: left; }
    #speed td { padding: 6px 0; border-bottom: 1px solid #fff3; text-align: right; }
    #speed button { padding: 10px 18px; border: 0; border-radius: 22px; background: var(--accent); color: #04262f; font: inherit; }
  </style>
  <h2>Milliseconds a frame</h2><p role="status">Filling the blocks</p>`;
const say = (text) => { panel.querySelector('p').textContent = text; };
const breath = () => new Promise((r) => setTimeout(r));

let device;
const ask = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (...how) { return (device = await ask.apply(this, how)); };

try {
  const asked = QUALITIES.indexOf(new URLSearchParams(location.search).get('quality')), quality = asked < 0 ? 1 : asked;
  const [about] = await Promise.all([fetch('scene.json').then((r) => r.json()), init()]);
  const names = about.settings.find((s) => s.id === 'cube').choices.slice(0, 4);
  const sea = await Sea.open(canvas, quality, 0, false, breath), size = pixels(w, h, QUALITIES[quality]);
  sea.resize(w, h, 28, 28, Math.min(40, h * 0.06), 26, ...size);

  const frame = () => { if (sea.update(1 / 60)) sea.draw(); }; // as if there were 60 of them a second
  const done = () => device.queue.onSubmittedWorkDone();
  const go = async (i) => {
    sea.set_control('cube', i);
    do {
      frame();
      sea.work(40);
      await done();
      await breath();
    } while (sea.is_late());
  };
  /** Lets a cube run for a while: the last one dissolves, and the yacht comes in. */
  const settle = async () => {
    const start = performance.now();
    for (let i = 0; i < 6 && performance.now() - start < 1500; i++) {
      for (let k = 0; k < 8; k++) frame();
      await done();
      await breath();
    }
  };
  /** The time for a frame, simulation included: the median of seven rounds. */
  const time = async () => {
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
  };

  for (const i of names.keys()) await go(i); // so that none is built while others are measured
  const rows = [];
  for (const [i, name] of names.entries()) {
    say(`Measuring: ${name}`);
    await go(i);
    await settle();
    rows.push([name, (await time()).toFixed(1)]);
  }

  const { vendor, architecture, description } = device.adapterInfo ?? {};
  const notes = [`${size[0]} × ${size[1]} pixels, with water at ${Math.round(100 * size[2])}%, ${QUALITIES[quality]} quality.`, [vendor, architecture, description].filter(Boolean).join(' ')];
  say('Less is better. A frame may take 16.7 at 60 frames a second.');
  const table = panel.appendChild(document.createElement('table'));
  for (const [name, ms] of rows) {
    const row = table.insertRow(), head = row.appendChild(document.createElement('th'));
    head.textContent = name;
    row.insertCell().textContent = ms;
  }
  panel.appendChild(document.createElement('p')).textContent = notes.join(' ');
  const copy = panel.appendChild(document.createElement('button'));
  copy.type = 'button';
  copy.textContent = 'Copy';
  copy.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText([...rows.map((r) => r.join('\t')), ...notes].join('\n'));
      copy.textContent = 'Copied';
    } catch { copy.textContent = 'Copying is not allowed here'; }
  });
} catch (e) {
  console.error(e);
  say(`This went wrong: ${e.message ?? e}`);
}
panel.dataset.done = '';
