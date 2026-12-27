// Cube of sea: puts the simulation, the renderer and the controls together.

import { openGL } from './gl.js';
import { Renderer, QUALITY, longSpacing, shortSpacing } from './renderer.js';
import { CUBES } from './cubes.js';
import { bakeGround } from './terrain.js';
import { buildYacht, bakeField } from './yacht.js';
import { World } from './world.js';
import { inSlices } from './work.js';
import { Camera } from './camera.js';
import { Picker } from './pick.js';
import { Controls, Pad, seaName } from './controls.js';
import { Motion } from './motion.js';
import { clamp, m4, mix, smooth, v3 } from './math.js';

const $ = (id) => document.getElementById(id);
const canvas = $('scene');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;

export const app = { paused: calm, scale: 1, dirty: true, places: {}, fade: 0 };

// ---------------------------------------------------------------- start

function fail(text) {
  $('loading').hidden = true;
  $('message').hidden = false;
  $('message').querySelector('p').textContent = text;
}

/** A first guess from the kind of device; the resolution then follows the real frame rate. */
function pickQuality(gl) {
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const name = info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : '';
  if (/swiftshader|llvmpipe|software|basic render/i.test(name)) return 'low';
  if (matchMedia('(pointer: coarse)').matches) return /apple/i.test(name) || (navigator.hardwareConcurrency || 4) >= 8 ? 'medium' : 'low';
  if (/intel/i.test(name) && !/arc/i.test(name)) return 'medium';
  return 'high';
}

const breath = () => new Promise((r) => setTimeout(r));

async function start() {
  const gl = openGL(canvas);
  if (!gl) return fail('This scene needs WebGL 2 with floating-point textures, and this browser or device does not offer it. A recent Chrome, Edge, Firefox or Safari should.');
  const query = new URLSearchParams(location.search);
  const quality = query.get('quality') in QUALITY ? query.get('quality') : pickQuality(gl);
  const bar = $('loading').querySelector('progress');
  const progress = (v) => { bar.value = Math.max(bar.value, v); };

  const renderer = new Renderer(gl, QUALITY[quality]); // starts compiling in the background
  Object.assign(app, { gl, renderer, quality });
  await breath();
  const first = app.place ?? CUBES.find((c) => c.id === (query.get('cube') ?? memory.get())) ?? CUBES[0];
  app.hurry = first.id;
  const place = await prepare(first);
  progress(0.2);
  await breath();
  app.yacht ??= buildYacht();
  app.field ??= bakeField(app.yacht);
  progress(0.3);
  if (!(await renderer.load((v) => progress(0.3 + 0.7 * v)))) return;
  renderer.setBoat(app.yacht, app.field);
  for (const p of Object.values(app.places)) equip(p);

  if (!app.controls) setUp(place);
  enter(place);
  $('loading').hidden = true;
  document.body.classList.add('ready');
  app.last = 0;
  app.raf = requestAnimationFrame(tick);
  app.rest = (async () => { for (const c of CUBES) await prepare(c); })().catch(console.error); // the others follow while this one is running
}

// ---------------------------------------------------------------- the cubes

/** Remembers the chosen cube: agreeing to share motion reloads the page. */
const memory = {
  get: () => { try { return sessionStorage.getItem('cube-of-sea-cube'); } catch { return null; } },
  set: (v) => { try { sessionStorage.setItem('cube-of-sea-cube', v); } catch { /* private window */ } },
};

/** Works out a cube's ground and builds whatever lives there, once. Takes small slices of time unless somebody is waiting. */
function prepare(cube) {
  cube.ready ??= (async () => {
    const { renderer, quality } = app, q = renderer.q;
    const slice = () => (app.hurry === cube.id ? 40 : clamp(0.3 * (app.took || 16), 5, 40)); // a share of the time between frames
    const baked = await inSlices(bakeGround(q.terrain, cube), slice);
    const place = { ...cube, baked, life: null, kinds: [] };
    if (cube.fill) {
      place.life = await inSlices(cube.fill(place, quality), slice);
      place.kinds = place.life.kinds;
    }
    place.world = new World(place, { modes: q.modes, grid: longSpacing(q), gridB: shortSpacing(q) });
    app.places[cube.id] = place;
    if (app.controls) equip(place);
    return place;
  })();
  return cube.ready;
}

/** Hands a cube's shapes to the graphics chip. */
function equip(place) {
  place.maps = app.renderer.ground(place.baked);
  for (const k of place.kinds) k.attach(app.gl);
  place.world.spray.attach(app.gl);
}

/** Shows a cube that is ready. */
function enter(place) {
  const { camera, controls, renderer } = app;
  controls.enter(place.world);
  app.place = place;
  app.world = place.world;
  document.body.dataset.cube = place.id;
  document.body.classList.toggle('known', used.size > 1);
  $('hint').textContent = place.hint;
  document.body.classList.remove('told');
  clearTimeout(app.telling);
  app.telling = setTimeout(() => document.body.classList.add('told'), 9000);
  canvas.setAttribute('aria-label', `${place.about} W A S D drive the yacht, the left and right arrows turn the view, E and Q raise and lower it, plus and minus zoom, space pauses, 1 to 4 change the cube.`);
  showChoice(place.id);
  camera.base = place.base;
  camera.peak = place.peak;
  renderer.enter(place);
  $('sea').value = 100 * (place.seaNow ?? place.sea);
  app.setSea(!place.seen);
  if (!place.seen) {
    // Let the sea run a little before anyone sees it, then bring the yacht in
    place.seen = true;
    for (let i = 0; i < 20; i++) place.world.advance(1 / 20);
    if (!calm) place.world.arrive();
  }
  pace.times.length = pace.sum = 0;
  layout();
  app.dirty = true;
  app.drawn = false; // while paused, move on by one step so that the new state shows
}

/** Changes over to another cube: the old picture dissolves while the new one swings into place. */
export async function choose(id) {
  const cube = CUBES.find((c) => c.id === id);
  memory.set(id);
  app.hurry = id;
  showChoice(id, !app.places[id]);
  const place = await prepare(cube);
  if (app.hurry !== id || app.place === place) return; // something else was chosen meanwhile
  draw(0);
  app.renderer.keep();
  app.fade = 1;
  used.clear(); // another cube, another hint
  enter(place);
  if (!calm) app.camera.sweep = -0.5;
}
function showChoice(id, busy = false) {
  for (const i of document.querySelectorAll('#cubes input')) {
    const label = i.closest('label');
    i.checked = i.value === id;
    label.classList.toggle('on', i.checked);
    label.classList.toggle('busy', i.checked && busy);
  }
}

const used = new Set(); // what has been tried out so far
function setUp({ world }) {
  const camera = (app.camera = new Camera());
  const picker = new Picker(world, app.field);

  const onUse = (what) => {
    used.add(what);
    if (used.size > 1) document.body.classList.add('known'); // the hint has done its work
    if (app.paused && what !== 'view') setPaused(false);
  };
  const controls = (app.controls = new Controls({ canvas, world, camera, picker, onUse, onPause: () => setPaused(!app.paused), onCube: (i) => choose(CUBES[i].id) }));
  for (const i of document.querySelectorAll('#cubes input')) {
    const label = i.closest('label');
    i.addEventListener('change', () => choose(i.value));
    i.addEventListener('focus', () => label.classList.toggle('seen', i.matches(':focus-visible')));
    i.addEventListener('blur', () => label.classList.remove('seen'));
  }

  const sea = $('sea');
  const setSea = (app.setSea = (now) => {
    const s = (app.place.seaNow = sea.value / 100);
    app.world.setSea(s, now);
    sea.setAttribute('aria-valuetext', seaName(s));
    $('sea-name').textContent = seaName(s);
    sea.closest('.track').style.setProperty('--at', s);
  });
  sea.addEventListener('input', () => {
    setSea(false);
    onUse('sea');
  });
  drawTrack(sea.closest('.track').querySelectorAll('path'));

  app.tilt = new Pad($('tilt'), (x, y) => {
    app.world.setLean(...camera.flat(x, y));
    if (x || y) onUse('tilt');
  });
  app.steer = new Pad($('steer'), (x, y) => {
    const power = Math.hypot(x, y);
    app.world.wanted = power > 0.08 ? { dir: camera.flat(x / power, y / power), power } : null;
    if (app.world.wanted) onUse('steer');
  });

  $('pause').addEventListener('click', () => setPaused(!app.paused));
  $('reset').addEventListener('click', () => {
    camera.home();
    app.world.reset();
    app.dirty = true;
    app.drawn = false; // while paused, move on by one step so that the new state shows
  });

  const phone = $('phone'), note = $('phone-note');
  const motion = (app.motion = new Motion((state) => {
    phone.hidden = state === 'hidden' || state === 'missing';
    phone.disabled = state === 'asking';
    phone.textContent = { again: 'Start phone motion', asking: 'One moment', on: 'Stop phone motion' }[state] || 'Tilt with your phone';
    note.textContent = { refused: 'Motion was not allowed. The Tilt pad does the same.', missing: 'This device or app does not share its motion. The Tilt pad does the same.', on: 'Tip the phone and the water follows.' }[state] || '';
    if (note.textContent) document.body.classList.add('known'); // one message at a time
    if (state === 'on') setTimeout(() => { if (motion.state === 'on') note.textContent = ''; }, 5000);
    layout();
  }));
  phone.addEventListener('click', () => {
    if (motion.state === 'on') {
      motion.stop();
      for (const p of Object.values(app.places)) p.world.setPull(0, 0);
    } else {
      motion.start();
      onUse('phone');
    }
  });
  motion.prepare();

  new ResizeObserver(layout).observe(canvas);
  setPaused(app.paused);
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

function setPaused(v) {
  app.paused = v;
  const b = $('pause');
  b.setAttribute('aria-label', v ? 'Play' : 'Pause');
  b.title = v ? 'Play (space)' : 'Pause (space)';
  b.classList.toggle('off', v);
  app.dirty = true;
}

// ---------------------------------------------------------------- size

function layout() {
  const { camera } = app;
  if (!camera) return;
  const w = canvas.clientWidth, h = canvas.clientHeight;
  if (!w || !h) return;
  const wide = w / h > 1.12, sideways = h <= 480 && w / h >= 1.5; // as in style.css
  const head = $('head').getBoundingClientRect(), dock = $('dock').getBoundingClientRect();
  camera.layout(w, h, sideways ? { left: 136, right: 136, top: 32, bottom: 14 } : wide
    ? { left: 28, right: 28, top: 40, bottom: 26 }
    : { left: 12, right: 12, top: Math.min(head.bottom + 4, h * 0.24), bottom: Math.min(h - dock.top + 6, h * 0.34) });
  app.fit = app.dirty = true;
}

/**
 * Sizes the drawing buffer: sharp where the device can keep up, softer where it cannot.
 * A new size wipes the canvas, so this only ever happens right before drawing.
 */
function fit() {
  app.fit = false;
  const w = canvas.clientWidth, h = canvas.clientHeight;
  const most = { high: 2.8e6, medium: 1.7e6, low: 0.9e6 }[app.quality];
  const dpr = Math.min(devicePixelRatio || 1, 2, Math.sqrt(most / (w * h)));
  const s = Math.max(dpr * app.scale, 0.3);
  const cw = Math.max(2, Math.round(w * s)), ch = Math.max(2, Math.round(h * s));
  if (canvas.width !== cw || canvas.height !== ch) {
    canvas.width = cw;
    canvas.height = ch;
  }
  app.renderer.resize(cw, ch);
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
  app.fit = app.dirty = true;
}

// ---------------------------------------------------------------- every frame

/** What the renderer needs to know about this moment. */
function moment() {
  const { world, camera, place } = app;
  const { boat, ocean } = world;
  const { sea, wind } = ocean;
  const ahead = world.left; // the picture is for now, not for the last whole step
  const fromBoat = boat.matrix(ahead);
  const look = app.look || place.look;
  const drift = 0.09 * sea;
  return {
    ahead, time: (world.time + ahead) % 1000, look, sun: v3.norm(look.sunDir), ...camera.matrices(), ground: world.floor, blockToWorld: world.matrix(ahead),
    toBoat: m4.invert(fromBoat), fromBoat, boatOn: true,
    // The rougher the sea, the sharper its crests and the more of them break
    chop: mix(0.72, 1, sea), fine: mix(0.42, 1, sea), breakAt: mix(0.5, 0.68, sea), ripple: 2 * smooth(0, 0.3, sea),
    hullFoam: clamp(boat.afloat) * (0.16 + 0.35 * sea + 1.5 * clamp((Math.abs(boat.speed) - 0.5) / 1.6)), wash: world.wash,
    drift: [Math.cos(wind) * drift, Math.sin(wind) * drift], splashes: world.splashes, splashCount: world.splashCount, spray: world.spray,
  };
}

/** Works out the surface as it is now, and moves the foam on by span seconds. */
export function flow(span) {
  const { world, renderer } = app;
  const f = moment();
  renderer.waves(world.ocean, f.ahead, f.time, f.chop, f.fine);
  if (!span) return;
  renderer.flow.upload(world.flow);
  renderer.updateFoam(f, span);
  world.splashCount = 0;
}
/** Draws a frame; span is how long the simulation ran since the last one. */
export function draw(span, moved = span > 0) {
  if (app.fit) fit();
  if (moved) flow(span);
  const f = moment();
  app.world.life?.show(app.world, f.ahead);
  f.fade = smooth(0, 1, app.fade);
  app.renderer.draw(f);
}

function tick(now) {
  app.raf = requestAnimationFrame(tick);
  const ms = (app.took = app.last ? now - app.last : 16);
  app.last = now;
  const dt = Math.min(ms / 1000, 0.1);
  const { world, camera, controls, motion } = app;
  controls.update(dt);
  camera.update(dt);
  if (app.fade) {
    app.fade = Math.max(0, app.fade - dt / 0.8);
    app.dirty = true;
  }
  if (motion.state === 'on') {
    world.setPull(...camera.flat(...motion.pull));
    if (motion.jolt > 0.15 && !app.paused) world.shake(motion.jolt);
    motion.jolt = 0;
  }
  // Paused, the same moment is drawn again if the view changes, or moved on once if the scene did
  const run = !app.paused || !app.drawn;
  const span = run ? world.advance(app.paused ? 1 / 60 : dt) : 0;
  if (run || camera.moving || app.dirty) {
    draw(span, run);
    app.drawn = true;
    app.dirty = false;
  }
  showPads();
  if (!app.paused && app.hurry === app.place.id && ms < 1000) keepPace(ms); // fewer pixels do not build a cube any faster
}

const dial = $('heading');
function showPads() {
  const { world, camera, tilt, steer, motion } = app;
  if (!tilt.busy) {
    const [x, z] = motion.state === 'on' ? [world.pull[0] / 2.25, world.pull[1] / 2.25] : world.lean.map((v) => v / 0.183);
    tilt.show(...camera.screen(x, z));
  }
  if (!steer.busy) steer.show(0, 0);
  const f = world.boat.forward;
  const [x, y] = camera.screen(f[0], f[2]);
  dial.setAttribute('transform', `rotate(${((Math.atan2(y, x) * 180) / Math.PI).toFixed(1)})`);
}

canvas.addEventListener('webglcontextlost', (e) => {
  e.preventDefault();
  if (app.renderer) app.renderer.gone = true;
  cancelAnimationFrame(app.raf);
  document.body.classList.remove('ready');
  fail('The graphics driver has let go of the scene. It should be back in a moment. If not, reload the page.');
});
canvas.addEventListener('webglcontextrestored', () => {
  $('message').hidden = true;
  app.drawn = false;
  app.fade = 0;
  start().catch(broken);
});

function broken(e) {
  console.error(e);
  fail('The scene could not start on this device. The browser console has the details.');
}
app.start = start().catch(broken);
