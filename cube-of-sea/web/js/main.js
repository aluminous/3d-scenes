// The page around the scene: the canvas, what hands do to it, and how finely to draw. The controls are the same in every
// scene: ../../../controls/web/panel.js, with what is in ../../wallpaper/scene.json.
// The scene itself is written in Rust, see ../core and src/lib.rs.

import init, { Sea } from '../sea/sea.js';
import { panel } from '../panel.js';
import { CUBES } from './cubes.js';
import { Pad } from './pad.js';
import { Motion } from './motion.js';
import { QUALITIES, pixels } from './size.js';

const $ = (id) => document.getElementById(id);
const canvas = $('scene');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), hi);

export const app = { sea: null, controls: null, paused: calm, scale: 1, fit: true, last: 0 };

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

/** Remembers the chosen cube: agreeing to share motion reloads the page. */
const memory = {
  get: () => { try { return sessionStorage.getItem('cube-of-sea-cube'); } catch { return null; } },
  set: (v) => { try { sessionStorage.setItem('cube-of-sea-cube', v); } catch { /* private window */ } },
};
/** And for the next visit, how to draw. */
const keep = {
  get(k, other) { try { return JSON.parse(localStorage.getItem(`cube-of-sea.${k}`)) ?? other; } catch { return other; } },
  set(k, v) { try { localStorage.setItem(`cube-of-sea.${k}`, JSON.stringify(v)); } catch { /* private window */ } },
};
const AUTO = 3; // the quality that suits the device

async function start() {
  const query = new URLSearchParams(location.search);
  app.chosen ??= [QUALITIES.indexOf(query.get('quality')), keep.get('quality', AUTO)].find((q) => q in QUALITIES || q === AUTO);
  app.quality = QUALITIES[app.chosen] ?? await pickQuality();
  const id = app.cube?.id ?? query.get('cube') ?? memory.get(), first = Math.max(0, CUBES.findIndex((c) => c.id === id));
  const bar = $('loading').querySelector('progress');
  const breathe = (done) => {
    bar.value = 1 - Math.exp(-done / 300); // how many steps there will be is not known
    return new Promise((r) => setTimeout(r));
  };
  const [about] = await Promise.all([app.controls ? null : fetch('scene.json').then((r) => r.json()), init()]);
  app.sea?.free(); // after a loss of the graphics device, or to draw it in another quality
  app.sea = null;
  app.sea = await Sea.open(canvas, QUALITIES.indexOf(app.quality), first, calm, breathe);
  if (about) setUp(about);
  // every cube comes with a sea of its own, but one that was there before with the one that it had
  app.controls.restore(['cube', 'quality', 'motion', 'still', ...(about ? ['waves'] : [])]);
  setPaused(app.paused);
  entered();
  $('loading').hidden = $('message').hidden = true;
  document.body.classList.add('ready');
  document.querySelector('.panel').inert = false;
  app.last = 0;
  requestAnimationFrame(tick);
}

// ---------------------------------------------------------------- the cubes

/** The page follows: the scene shows a cube for the first time, or another one than before. */
function entered() {
  const cube = (app.cube = CUBES[app.sea.cube()]);
  used.clear(); // another cube, another hint
  document.body.dataset.cube = cube.id;
  app.controls.say(cube.hint, 14000);
  canvas.setAttribute('aria-label', `${cube.about} W A S D drive the yacht, the left and right arrows turn the view, E and Q raise and lower it, plus and minus zoom, space pauses, 1 to 4 change the cube, H hides the controls.`);
  pace.times.length = pace.sum = 0;
  app.fit = true;
}
function choose(i) {
  memory.set(CUBES[i].id);
  app.sea.set_control('cube', i);
}

// ---------------------------------------------------------------- controls

const used = new Set(); // what has been tried out so far
function onUse(what) {
  used.add(what);
  if (used.size > 1) app.controls.quiet(1500); // the hint has done its work
  if (app.paused && what !== 'view') setPaused(false);
}

function setPaused(v) {
  app.paused = v;
  app.sea.set_control('still', +v);
}

/** The scene as the controls see it, with what is the page's own. */
const face = {
  control: (id) => (id === 'quality' ? app.chosen : id === 'motion' ? shared[app.motion.state] : app.sea.control(id)),
  set_control(id, v) {
    if (id === 'cube') choose(v);
    else if (id === 'still') setPaused(v > 0);
    else if (id === 'motion') share(v > 0);
    else if (id === 'quality') {
      app.chosen = v;
      again();
    } else {
      app.sea.set_control(id, v);
      if (id === 'waves') onUse('sea');
      if (id === 'resolution') app.fit = true;
      if (id === 'rate') pace.times.length = pace.sum = 0;
    }
  },
  act: (id, luck) => app.sea.act(id, luck),
  news: () => app.sea.news(),
};
/** Whether the phone tells how it moves, by how far that has got. Where it is not said here there is nothing to choose. */
const shared = { offered: 0, again: 0, refused: 0, asking: 1, on: 1 };
function share(on) {
  if (!on) return app.motion.stop();
  if (app.motion.state === 'asking') return;
  app.motion.start();
  onUse('phone');
}
/** In another quality everything is made anew. */
async function again() {
  const { sea } = app;
  if (!sea) return;
  app.sea = null;
  document.body.classList.remove('ready');
  document.querySelector('.panel').inert = true;
  $('loading').hidden = false;
  sea.free();
  Object.assign(app, { scale: 1 });
  Object.assign(pace, { at: 0, good: 0, first: null });
  await start().catch(broken);
}

function setUp(about) {
  app.tilt = new Pad($('tilt'), (x, y) => {
    app.sea?.lean(x, y);
    if (x || y) onUse('tilt');
  });
  app.steer = new Pad($('steer'), (x, y) => {
    app.sea?.steer(x, y);
    if (Math.hypot(x, y) > 0.08) onUse('steer');
  });
  const motion = (app.motion = new Motion((state) => {
    const text = { refused: 'Motion was not allowed. The Tilt pad does the same.', missing: 'This device or app does not share its motion. The Tilt pad does the same.', on: 'Tip the phone and the water follows.' }[state];
    if (text) app.controls.say(text, 6000);
  }, () => app.sea));
  const pads = $('pads');
  pads.hidden = false;
  app.controls = panel({ about, scene: () => app.sea && face, canvas, keep, own: { pads } });
  motion.prepare();
  pointers();
  keyboard();
  new ResizeObserver(() => { app.fit = true; }).observe(canvas);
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
    if (!app.sea) return;
    const [x, y] = at(e), tool = e.shiftKey ? 'lean' : e.button || e.ctrlKey || e.metaKey ? 'look' : e.pointerType;
    canvas.focus({ preventScroll: true, focusVisible: false });
    canvas.setPointerCapture(e.pointerId);
    const grip = app.sea.press(e.pointerId, x, y, tool);
    down.set(e.pointerId, { x, y, since: performance.now() });
    canvas.dataset.cursor = grip === 'water' ? 'water' : 'held';
    onUse(grip);
  });
  canvas.addEventListener('pointermove', (e) => {
    if (!app.sea) return;
    if (down.has(e.pointerId)) app.sea.drag(e.pointerId, ...at(e));
    else if (e.pointerType === 'mouse' && !e.buttons) canvas.dataset.cursor = app.sea.under(...at(e));
  });
  const up = (e) => {
    const from = down.get(e.pointerId), [x, y] = at(e);
    down.delete(e.pointerId);
    if (!from || !app.sea) return;
    const tap = e.type === 'pointerup' && performance.now() - from.since < 500 && Math.hypot(x - from.x, y - from.y) < 10;
    if (app.sea.release(e.pointerId, tap)) onUse('creature');
    canvas.dataset.cursor = 'view';
    if (tap) app.controls.tapped();
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault();
    const d = e.deltaMode ? e.deltaY * 30 : e.deltaY;
    app.sea?.zoom(Math.exp(-clamp(d, -120, 120) * (e.ctrlKey ? 0.01 : 0.0016)));
  }, { passive: false });
}

const keys = new Set(); // that are down, by what they do
function keyboard() {
  const drive = { KeyW: 'up', ArrowUp: 'up', KeyS: 'down', ArrowDown: 'down', KeyA: 'left', KeyD: 'right' };
  const view = { ArrowLeft: 'turnLeft', ArrowRight: 'turnRight', KeyE: 'raise', KeyQ: 'lower' };
  addEventListener('keydown', (e) => {
    if (!app.sea || e.ctrlKey || e.metaKey || e.altKey) return;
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
    else if (e.code === 'KeyH') app.controls.toggle();
    else if (e.code === 'KeyF') app.controls.fill();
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

/** How much of the lower edge the controls cover. The block moves out of their way, and back once they are put aside. */
function covered(ms) {
  const h = canvas.clientHeight, top = document.querySelector('.panel').getBoundingClientRect().top;
  const want = app.controls.aside ? 26 : Math.min(h - top + 10, h * 0.6);
  const now = app.low ?? want, next = calm || Math.abs(want - now) < 0.5 ? want : now + (want - now) * (1 - Math.exp(-ms / 90));
  if (next === app.low) return;
  app.low = next;
  app.fit = true;
}

function fit() {
  const w = canvas.clientWidth, h = canvas.clientHeight;
  if (!w || !h) return;
  app.fit = false;
  app.ratio = devicePixelRatio;
  const wide = w / h > 1.12;
  const free = wide ? [28, 28, Math.min(40, h * 0.06), app.low] : [12, 12, Math.min(64, h * 0.1), app.low];
  app.size = pixels(w, h, app.quality, app.scale, app.sea.control('resolution'));
  app.sea.resize(w, h, ...free, ...app.size);
}

/** Watches the time between frames and moves the resolution up or down a notch. */
const LEVELS = [1, 0.86, 0.74, 0.63, 0.54, 0.46, 0.38];
const pace = { times: [], sum: 0, at: 0, good: 0, patience: 4, goal: 16.7, first: null };
function keepPace(ms) {
  if (app.sea.control('resolution')) return; // somebody has decided
  if (app.sea.control('rate') === 30) ms /= 2; // as slow as was asked for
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
  if (!sea) return; // it is being made anew, and starts this again
  if (!sea.is_lost() && !sea.due(now)) return void requestAnimationFrame(tick);
  const ms = app.last ? now - app.last : 16;
  app.last = now;
  covered(ms);
  if (app.fit || app.ratio !== devicePixelRatio) fit(); // the window may have moved to another screen
  sea.keys(on('up') - 0.7 * on('down'), on('right') - on('left'), on('turnRight') - on('turnLeft'), on('raise') - on('lower'));
  if (sea.is_lost()) return lost();
  const news = sea.update(Math.min(ms / 1000, 0.1));
  if (news) sea.draw();
  requestAnimationFrame(tick);
  if (CUBES[sea.cube()] !== app.cube) entered();
  sea.work(sea.is_late() ? 40 : clamp(0.3 * ms, 5, 40)); // the other cubes follow while this one is running
  showDials();
  app.controls.look(now);
  tell(now, news);
  if (!app.paused && !sea.is_late() && ms < 1000) keepPace(ms); // fewer pixels do not build a cube any faster
}

/** The speed, once a second, for whoever tries the page on another device. */
const speed = { from: 0, frames: 0 };
function tell(now, drew) {
  speed.frames += drew;
  if (now - speed.from < 1000) return;
  const rate = Math.round((speed.frames * 1000) / (now - speed.from)), [w, h] = app.size;
  app.controls.info('speed', `${rate ? `${rate} frames a second` : 'Resting: nothing moves'}, ${w}\u00a0×\u00a0${h}\u00a0pixels`);
  Object.assign(speed, { from: now, frames: 0 });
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
  document.querySelector('.panel').inert = true;
  fail('The graphics driver has let go of the scene. It should be back in a moment. If not, reload the page.');
  setTimeout(() => start().catch(broken), 1500);
}
function broken(e) {
  console.error(e);
  fail('The scene could not start on this device. The browser console has the details.');
}
app.start = start(); // if that fails, index.html turns to the original
