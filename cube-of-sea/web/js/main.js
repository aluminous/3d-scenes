// The page around the scene: the canvas, the controls, and what they tell the scene.
// The scene itself is written in Rust, see ../core and src/lib.rs.

import init, { Sea } from '../sea/sea.js';
import { CUBES } from './cubes.js';
import { Pad } from './pad.js';
import { Motion } from './motion.js';

const $ = (id) => document.getElementById(id);
const canvas = $('scene');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), hi);

export const app = { sea: null, paused: calm, scale: 1, fit: true, last: 0 };

// ---------------------------------------------------------------- start

function fail(text) {
  $('loading').hidden = true;
  $('message').hidden = false;
  $('message').querySelector('p').textContent = text;
}

/** A first guess from the kind of device; the resolution then follows the real frame rate. */
async function pickQuality() {
  const adapter = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
  const { vendor = '', architecture = '', description = '' } = adapter?.info ?? {}, name = `${vendor} ${architecture} ${description}`;
  if (adapter?.info?.isFallbackAdapter || /swiftshader|llvmpipe|software|basic render/i.test(name)) return 'low';
  if (matchMedia('(pointer: coarse)').matches) return /apple/i.test(name) || (navigator.hardwareConcurrency || 4) >= 8 ? 'medium' : 'low';
  if (/intel/i.test(name) && !/arc|xe|12hp/i.test(name)) return 'medium'; // gen-12hp: Arc A cards
  return 'high';
}

const QUALITIES = ['low', 'medium', 'high'];
/** At most: in the picture, and in the water and the ground, which take the most work. */
const PIXELS = { high: [4.2e6, 2.8e6], medium: [2.8e6, 1.3e6], low: [1.7e6, 0.7e6] };

/** Remembers the chosen cube: agreeing to share motion reloads the page. */
const memory = {
  get: () => { try { return sessionStorage.getItem('cube-of-sea-cube'); } catch { return null; } },
  set: (v) => { try { sessionStorage.setItem('cube-of-sea-cube', v); } catch { /* private window */ } },
};

async function start() {
  const query = new URLSearchParams(location.search);
  const asked = query.get('quality');
  app.quality = QUALITIES.includes(asked) ? asked : await pickQuality();
  const id = app.cube?.id ?? query.get('cube') ?? memory.get(), first = Math.max(0, CUBES.findIndex((c) => c.id === id));
  const bar = $('loading').querySelector('progress');
  const breathe = (done) => {
    bar.value = 1 - Math.exp(-done / 300); // how many steps there will be is not known
    return new Promise((r) => setTimeout(r));
  };
  await init();
  const old = app.sea; // after a loss of the graphics device
  app.sea = await Sea.open(canvas, QUALITIES.indexOf(app.quality), first, calm, breathe);
  old?.free();
  if (!app.motion) setUp();
  setPaused(app.paused);
  entered();
  $('loading').hidden = $('message').hidden = true;
  document.body.classList.add('ready');
  app.last = 0;
  requestAnimationFrame(tick);
}

// ---------------------------------------------------------------- the cubes

/** The page follows: the scene shows a cube for the first time, or another one than before. */
function entered() {
  const cube = (app.cube = CUBES[app.sea.cube()]);
  used.clear(); // another cube, another hint
  document.body.dataset.cube = cube.id;
  document.body.classList.remove('known', 'told');
  $('hint').textContent = cube.hint;
  clearTimeout(app.telling);
  app.telling = setTimeout(() => document.body.classList.add('told'), 9000);
  canvas.setAttribute('aria-label', `${cube.about} W A S D drive the yacht, the left and right arrows turn the view, E and Q raise and lower it, plus and minus zoom, space pauses, 1 to 4 change the cube.`);
  showChoice(cube.id);
  showSea(app.sea.sea());
  pace.times.length = pace.sum = 0;
  layout();
}
function choose(i) {
  memory.set(CUBES[i].id);
  app.sea.choose(i);
  showChoice(CUBES[i].id, app.sea.is_late());
}
function showChoice(id, busy = false) {
  for (const i of document.querySelectorAll('#cubes input')) {
    const label = i.closest('label');
    i.checked = i.value === id;
    label.classList.toggle('on', i.checked);
    label.classList.toggle('busy', i.checked && busy);
  }
}

// ---------------------------------------------------------------- controls

const used = new Set(); // what has been tried out so far
function onUse(what) {
  used.add(what);
  if (used.size > 1) document.body.classList.add('known'); // the hint has done its work
  if (app.paused && what !== 'view') setPaused(false);
}

function setPaused(v) {
  app.paused = v;
  app.sea.pause(v);
  const b = $('pause');
  b.setAttribute('aria-label', v ? 'Play' : 'Pause');
  b.title = v ? 'Play (space)' : 'Pause (space)';
  b.classList.toggle('off', v);
}

const SEAS = [[0.05, 'Flat calm'], [0.22, 'Light breeze'], [0.42, 'Fresh breeze'], [0.62, 'Strong breeze'], [0.84, 'Near gale'], [2, 'Gale']];
function showSea(s) {
  const name = SEAS.find(([limit]) => s <= limit)[1];
  $('sea').value = 100 * s;
  $('sea').setAttribute('aria-valuetext', name);
  $('sea-name').textContent = name;
  $('sea').closest('.track').style.setProperty('--at', s);
}
/** The slider runs along a wave that builds from ripples to swell. */
function drawTrack(paths) {
  const at = [];
  for (let i = 0; i <= 200; i++) {
    const u = i / 200, turn = 2 * Math.PI * 7 * Math.log(1 + 3 * u);
    at.push(`${i} ${(21 - (1 + 11 * u ** 1.3) * (Math.cos(turn) + 0.22 * Math.cos(2 * turn))).toFixed(2)}`);
  }
  for (const p of paths) p.setAttribute('d', `M${at.join('L')}`);
}

function setUp() {
  document.querySelectorAll('#cubes input').forEach((input, i) => {
    const label = input.closest('label');
    input.addEventListener('change', () => choose(i));
    input.addEventListener('focus', () => label.classList.toggle('seen', input.matches(':focus-visible')));
    input.addEventListener('blur', () => label.classList.remove('seen'));
  });
  $('sea').addEventListener('input', () => {
    app.sea.set_sea($('sea').value / 100);
    showSea($('sea').value / 100);
    onUse('sea');
  });
  drawTrack($('sea').closest('.track').querySelectorAll('path'));
  app.tilt = new Pad($('tilt'), (x, y) => {
    app.sea.lean(x, y);
    if (x || y) onUse('tilt');
  });
  app.steer = new Pad($('steer'), (x, y) => {
    app.sea.steer(x, y);
    if (Math.hypot(x, y) > 0.08) onUse('steer');
  });
  $('pause').addEventListener('click', () => setPaused(!app.paused));
  $('reset').addEventListener('click', () => app.sea.reset());

  const phone = $('phone'), note = $('phone-note');
  const motion = (app.motion = new Motion((state) => {
    phone.hidden = state === 'hidden' || state === 'missing';
    phone.disabled = state === 'asking';
    phone.textContent = { again: 'Start phone motion', asking: 'One moment', on: 'Stop phone motion' }[state] || 'Tilt with your phone';
    note.textContent = { refused: 'Motion was not allowed. The Tilt pad does the same.', missing: 'This device or app does not share its motion. The Tilt pad does the same.', on: 'Tip the phone and the water follows.' }[state] || '';
    if (note.textContent) document.body.classList.add('known'); // one message at a time
    if (state === 'on') setTimeout(() => { if (motion.state === 'on') note.textContent = ''; }, 5000);
    layout();
  }, () => app.sea));
  phone.addEventListener('click', () => {
    if (motion.state === 'on') return motion.stop();
    motion.start();
    onUse('phone');
  });
  motion.prepare();
  pointers();
  keyboard();
  new ResizeObserver(layout).observe(canvas);
}

function pointers() {
  const down = new Map(); // id: where and when it came down
  const at = (e) => {
    const r = canvas.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top];
  };
  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  canvas.addEventListener('touchstart', (e) => e.preventDefault(), { passive: false }); // else a tap right after a swipe goes missing
  canvas.addEventListener('pointerdown', (e) => {
    const [x, y] = at(e), tool = e.shiftKey ? 'lean' : e.button || e.ctrlKey || e.metaKey ? 'look' : e.pointerType;
    canvas.setPointerCapture(e.pointerId);
    const grip = app.sea.press(e.pointerId, x, y, tool);
    down.set(e.pointerId, { x, y, since: performance.now() });
    canvas.dataset.cursor = grip === 'water' ? 'water' : 'held';
    onUse(grip);
  });
  canvas.addEventListener('pointermove', (e) => {
    if (down.has(e.pointerId)) app.sea.drag(e.pointerId, ...at(e));
    else if (e.pointerType === 'mouse' && !e.buttons) canvas.dataset.cursor = app.sea.under(...at(e));
  });
  const up = (e) => {
    const from = down.get(e.pointerId), [x, y] = at(e);
    if (!from) return;
    down.delete(e.pointerId);
    const tap = e.type === 'pointerup' && performance.now() - from.since < 500 && Math.hypot(x - from.x, y - from.y) < 10;
    if (app.sea.release(e.pointerId, tap)) onUse('creature');
    canvas.dataset.cursor = 'view';
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault();
    const d = e.deltaMode ? e.deltaY * 30 : e.deltaY;
    app.sea.zoom(Math.exp(-clamp(d, -120, 120) * (e.ctrlKey ? 0.01 : 0.0016)));
  }, { passive: false });
}

const keys = new Set(); // that are down, by what they do
function keyboard() {
  const drive = { KeyW: 'up', ArrowUp: 'up', KeyS: 'down', ArrowDown: 'down', KeyA: 'left', KeyD: 'right' };
  const view = { ArrowLeft: 'turnLeft', ArrowRight: 'turnRight', KeyE: 'raise', KeyQ: 'lower' };
  addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const { tagName } = e.target; // some of them have the keyboard for themselves
    if (/^input$/i.test(tagName) && (e.key.startsWith('Arrow') || e.key === ' ')) return;
    if (/^button$/i.test(tagName) && e.key === ' ') return;
    const k = drive[e.code] || view[e.code];
    if (k) {
      keys.add(k);
      if (drive[e.code]) onUse('steer');
    } else if (e.key === ' ') {
      if (!e.repeat) setPaused(!app.paused);
    } else if (e.key === '+' || e.key === '=') app.sea.zoom(1.15);
    else if (e.key === '-') app.sea.zoom(1 / 1.15);
    else if (/^Digit[1-4]$/.test(e.code)) choose(e.code[5] - 1);
    else return;
    e.preventDefault();
  });
  addEventListener('keyup', (e) => {
    if (e.key === 'Meta') keys.clear(); // a Mac does not tell which keys go up while Command is down
    keys.delete(drive[e.code] || view[e.code]);
  });
  addEventListener('blur', () => keys.clear());
}

// ---------------------------------------------------------------- size

/** The canvas or the controls over it changed their size. */
function layout() {
  app.fit = true;
}

/** Sizes the picture. Where the device cannot keep up the water gets softer first, and the rest only after that. */
function fit() {
  const w = canvas.clientWidth, h = canvas.clientHeight;
  if (!w || !h) return;
  app.fit = false;
  app.ratio = devicePixelRatio;
  const wide = w / h > 1.12, sideways = h <= 480 && w / h >= 1.5; // as in style.css
  const head = $('head').getBoundingClientRect(), dock = $('dock').getBoundingClientRect();
  const free = sideways ? [136, 136, 32, 14] : wide ? [28, 28, 40, 26] : [12, 12, Math.min(head.bottom + 4, h * 0.24), Math.min(h - dock.top + 6, h * 0.34)];
  const [all, water] = PIXELS[app.quality].map((n) => Math.min(devicePixelRatio || 1, 3, Math.sqrt(n / (w * h))));
  const sharp = Math.max(all * Math.min(1, 1.6 * app.scale), 0.3), share = Math.min(1, Math.max(water * app.scale, 0.3) / sharp);
  app.sea.resize(w, h, ...free, ...[w, h].map((v) => Math.max(2, Math.round(v * sharp))), share);
}

/** Watches the time between frames and moves the resolution up or down a notch. */
const LEVELS = [1, 0.86, 0.74, 0.63, 0.54, 0.46, 0.38];
const pace = { times: [], sum: 0, at: 0, good: 0, patience: 4, goal: 16.7, first: null };
function keepPace(ms) {
  pace.times.push(ms);
  pace.sum += ms;
  if (pace.times.length < 3 || (pace.times.length < 30 && pace.sum < 900)) return;
  const mid = pace.times.sort((a, b) => a - b)[pace.times.length >> 1];
  if (mid < pace.goal * 0.8) pace.goal = Math.max(mid, 16.7);
  pace.good = mid < pace.goal * 1.06 ? pace.good + pace.sum / 1000 : 0;
  pace.times.length = pace.sum = 0;
  let at = pace.at;
  if (mid > pace.goal * 1.29) {
    pace.first ??= { mid, at };
    if (at >= 4 && mid < 45 && mid > pace.first.mid * 0.85) {
      // Far fewer pixels made no difference, so something else sets the pace, such as a power-saving mode
      pace.goal = mid;
      at = pace.first.at;
    } else at += mid > 60 ? 3 : mid > 34 ? 2 : 1;
  } else {
    pace.first = null;
    if (pace.good > pace.patience) at--;
  }
  at = clamp(at, 0, LEVELS.length - 1);
  if (at === pace.at) return;
  if (at > pace.at) pace.patience = Math.min(pace.patience * 2, 120); // that was too much: wait longer before trying again
  pace.at = at;
  pace.good = 0;
  app.scale = LEVELS[at];
  app.fit = true;
}

// ---------------------------------------------------------------- every frame

const on = (k) => (keys.has(k) ? 1 : 0);
function tick(now) {
  const { sea } = app;
  const ms = app.last ? now - app.last : 16;
  app.last = now;
  if (app.fit || app.ratio !== devicePixelRatio) fit(); // the window may have moved to another screen
  sea.keys(on('up') - 0.7 * on('down'), on('right') - on('left'), on('turnRight') - on('turnLeft'), on('raise') - on('lower'));
  if (sea.is_lost()) return lost();
  if (sea.update(Math.min(ms / 1000, 0.1))) sea.draw();
  requestAnimationFrame(tick);
  if (CUBES[sea.cube()] !== app.cube) entered();
  sea.work(sea.is_late() ? 40 : clamp(0.3 * ms, 5, 40)); // the other cubes follow while this one is running
  showDials();
  if (!app.paused && !sea.is_late() && ms < 1000) keepPace(ms); // fewer pixels do not build a cube any faster
}

const dial = $('heading');
function showDials() {
  const [right, near, course] = app.sea.dials();
  if (!app.tilt.busy) app.tilt.show(right, near);
  if (!app.steer.busy) app.steer.show(0, 0);
  dial.setAttribute('transform', `rotate(${((course * 180) / Math.PI).toFixed(1)})`);
}

function lost() {
  document.body.classList.remove('ready');
  fail('The graphics driver has let go of the scene. It should be back in a moment. If not, reload the page.');
  setTimeout(() => start().catch(broken), 1500);
}
function broken(e) {
  console.error(e);
  fail('The scene could not start on this device. The browser console has the details.');
}
app.start = start(); // if that fails, index.html turns to the original
