// Castaway cove: the page around the scene. The scene itself is drawn by engine/cove_bg.wasm (Rust and wgpu);
// this file loads it, passes on what the visitor does and keeps the picture fluent.
import { panel } from './panel.js';
import { Sound } from './sound.js';

const ENGINE_BYTES = 1; // filled in by build-web.sh, for the loading bar
const $ = id => document.getElementById(id);
const stage = $('stage'), coarse = matchMedia('(pointer:coarse)'), still = matchMedia('(prefers-reduced-motion:reduce)');
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const keep = {
  get(k, other) { try { return JSON.parse(localStorage.getItem('cove-' + k)) ?? other; } catch { return other; } },
  set(k, v) { try { localStorage.setItem('cove-' + k, JSON.stringify(v)); } catch { /* private window */ } },
};

const PIXELS = [1.5e6, 2.4e6, 3.9e6]; // most pixels on screen, by quality: low, medium, high
const LEAST = 0.5; // smallest share of them to draw before scaling up

// what a cove that has to be made again needs besides its controls
// lit: whether the visitor has lit the fire or put it out; without either it burns from dusk to dawn
const state = { place: null, view: null, lit: null };
const AUTO = 3; // the quality that suits the device
let lib = null, cove = null, controls = null, tier = 1, guess = 1, chosen = AUTO, touching = false, scale = 1, slugs = [];
const sound = new Sound();

// The font may arrive late or never; nothing waits for it.
document.head.append(Object.assign(document.createElement('link'), {
  rel: 'stylesheet', href: 'https://fonts.googleapis.com/css2?family=Familjen+Grotesk:wght@500;600&display=swap',
}));

/* ---------- loading ---------- */

// The controls cannot be used behind the loading picture.
function usable(on) { const p = document.querySelector('.panel'); if (p) p.inert = !on; }

function say(share, text) { $('bar').value = share; if (text) $('step').textContent = text; }

function stop(head, text, retry) {
  $('veil').classList.remove('gone');
  $('head').textContent = head; $('step').textContent = text;
  $('bar').hidden = true; $('again').hidden = !retry;
  usable(false);
}

async function fetchEngine() {
  const module = import('./engine/cove.js');
  const r = await fetch('./engine/cove_bg.wasm');
  if (!r.ok) throw new Error(`The engine could not be fetched (${r.status}).`);
  const parts = []; let got = 0;
  for (const from = r.body.getReader(); ;) {
    const { done, value } = await from.read();
    if (done) break;
    parts.push(value); got += value.length;
    say(0.3 * Math.min(1, got / ENGINE_BYTES));
  }
  const m = await module;
  await m.default({ module_or_path: await new Blob(parts).arrayBuffer() });
  return m;
}

// A sensible quality for this device.
function suits(info) {
  const maker = (info?.vendor ?? '').toLowerCase(), kind = (info?.architecture ?? '').toLowerCase();
  if (coarse.matches && Math.min(screen.width, screen.height) < 700) return 0;
  if (/swiftshader|google|mesa/.test(maker + kind)) return 0;
  if (/intel/.test(maker)) return /^xe/.test(kind) ? 1 : 0;
  if (/nvidia/.test(maker)) return /kepler|maxwell/.test(kind) ? 1 : 2;
  if (/amd/.test(maker)) return /gcn/.test(kind) ? 1 : 2;
  if (/apple/.test(maker)) return coarse.matches ? 1 : 2;
  return 1;
}

function size() {
  size.density = devicePixelRatio;
  const box = stage.getBoundingClientRect(), w = Math.max(1, box.width), h = Math.max(1, box.height);
  let d = Math.min(devicePixelRatio || 1, 2);
  if (cove?.control('resolution')) d = devicePixelRatio || 1; // that share is one of what the screen really has
  else d *= Math.min(1, Math.sqrt(PIXELS[tier] / (w * h * d * d)));
  return [Math.max(2, Math.round(w * d)), Math.max(2, Math.round(h * d))];
}

async function raise(want) {
  $('head').textContent = 'Castaway cove'; $('bar').hidden = false; $('again').hidden = true;
  $('veil').classList.remove('gone'); usable(false);
  tier = want;
  const canvas = document.createElement('canvas');
  stage.replaceChildren(canvas);
  [canvas.width, canvas.height] = size();
  const c = await lib.Cove.start(canvas, tier, (share, what) => say(0.3 + 0.7 * share, what));
  c.calm(true);
  if (state.view >= 0 && state.view !== null) c.set_control('view', state.view);
  else if (state.place) c.stand(state.place);
  else { const v = slugs.indexOf(location.hash.slice(1)); if (v > 0) c.set_control('view', v); }
  c.calm(still.matches);
  c.lit = state.lit;
  cove = c; scale = c.scale;
  controls.restore(['view', 'hand', 'fire', 'sound', 'quality']);
  c.settle();
  resized = true;
  Object.assign(pace, { gpu: 0, gap: 16, n: 0, wait: performance.now() + 2500, ok: 0, bad: 0 });
  last = performance.now(); told = false; queue.clear();
  behind = 12; since = 0;
}

// Lift the loading picture once a few frames are drawn behind it: the very first ones are still rough.
let behind = 0, since = 0;
function unveil(now) {
  since ||= now;
  if (--behind > 0 && now - since < 700) return;
  behind = 0;
  usable(true); $('veil').classList.add('gone');
  hint();
}

function remember(c) { state.view = c.control('view'); state.place = [...c.place()]; state.lit = c.lit; }

async function restart(want) {
  const old = cove; cove = null;
  if (old) { remember(old); old.end(); }
  try { await raise(want); } catch (e) { broken(e); }
}

function broken(e, head = 'The scene could not start') {
  console.error(e); cove = null;
  stop(head, String(e?.message ?? e).split('\n')[0].slice(0, 240), true);
}

async function begin(before) {
  if (Array.isArray(before?.place)) state.place = before.place;
  if (typeof before?.lit === 'boolean') state.lit = before.lit;
  if (before?.touch) hold(true);
  if (!navigator.gpu) return stop('This browser cannot draw the scene', isSecureContext
    ? 'It needs WebGPU, which this browser does not offer. A current version of Chrome, Edge or Safari draws it on most computers and phones.'
    : 'It needs WebGPU, which browsers offer only to pages opened over https or from this computer itself.', false);
  try {
    const engine = fetchEngine();
    engine.catch(() => {}); // told below, once it is waited for
    const adapter = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
    if (!adapter) return stop('No graphics card available', `WebGPU is here, but it found no graphics card to use. Hardware acceleration may be switched off in the browser's settings.`, true);
    lib = await engine;
    const names = lib.views();
    slugs = names.map(n => n.toLowerCase().replace(/'/g, '').replace(/[^a-z]+/g, '-'));
    const about = await (await fetch('scene.json')).json();
    controls = panel({ about, scene: () => cove && !behind ? face : null, canvas: stage, keep, changed });
    controls.up.onpointerdown = () => { lift = 1; };
    controls.down.onpointerdown = () => { lift = -1; };
    for (const b of [controls.up, controls.down]) for (const k of ['pointerup', 'pointercancel', 'pointerleave']) b.addEventListener(k, () => { lift = 0; });
    guess = suits(adapter.info);
    chosen = [before?.quality, keep.get('quality', AUTO)].find(q => [0, 1, 2, AUTO].includes(q)) ?? AUTO;
    await raise(chosen === AUTO ? guess : chosen);
    for (const [k, v] of Object.entries(before?.set ?? {})) if (Number.isFinite(v)) cove.set_control(k, v);
    requestAnimationFrame(turn);
  } catch (e) { broken(e); }
}
$('again').onclick = () => location.reload();

/* ---------- the frame loop ---------- */

let last = 0, told = false;
const pace = { gpu: 0, gap: 16, done: 0, n: 0, wait: 0, ok: 0, bad: 0 }, queue = new Set();
let resized = false;
const edges = new ResizeObserver(() => { clearTimeout(edges.t); edges.t = setTimeout(() => { resized = true; }, 140); });
edges.observe(stage);

function turn(now) {
  requestAnimationFrame(turn);
  if (!cove || !cove.due(now)) return; // not every picture of the screen gets a frame
  // never more than two unfinished frames: a longer queue only makes the scene answer later
  if (queue.size > 1 && now - last < 4000) return;
  const gap = now - last, dt = Math.min(0.1, gap / 1000); last = now;
  try {
    if (resized || size.density !== devicePixelRatio) { resized = false; cove.resize(...size(), scale); pace.wait = now + 1500; }
    move(dt);
    const asked = performance.now(), mine = cove;
    if (!cove.frame(dt)) return;
    if (behind) unveil(now);
    controls.look(now); tell(now);
    if (dropped) { cove.point(-1, -1, false); dropped = false; }
    const ticket = {}; queue.add(ticket);
    cove.after(() => {
      queue.delete(ticket);
      if (mine !== cove) return;
      const t = performance.now(), ms = Math.min(t - asked, t - pace.done);
      pace.done = t; pace.gpu += (ms - pace.gpu) * (pace.gpu ? 0.06 : 1);
    });
    pace.gap += (Math.min(gap, 250) - pace.gap) * 0.06;
    if (++pace.n % 12 === 0) { watch(); if (!cove) return; sound.update(cove.place(), { wind: cove.control('wind'), swell: cove.control('swell') }, cove.burning); }
    if (pace.n % 40 === 0) judge(now);
  } catch (e) {
    broken(e, 'The scene has stopped');
  }
}

// The speed, once a second: whoever tries the page on another device can read it off.
const told_speed = { frames: 0, time: 0 };
function tell(now) {
  const t = told_speed;
  if (!t.time) { t.frames = 0; t.time = now; } else t.frames++;
  if (now - t.time < 1000) return;
  const rate = 1000 * t.frames / (now - t.time), [w, h] = [stage.firstChild.width, stage.firstChild.height].map(n => Math.round(n * scale));
  t.frames = 0; t.time = now;
  controls.info('speed', `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${Math.round(pace.gpu)} ms of work each, ${w}\u00a0×\u00a0${h}\u00a0pixels`);
}

// Draw fewer pixels when the graphics card falls behind, more when it has time to spare.
function judge(now) {
  if (now < pace.wait || cove.control('resolution')) return;
  const beat = 1000 / (cove.control('rate') || 60);
  const step = s => Math.round(clamp(s, LEAST, 1) * 20) / 20;
  if (pace.gap > 1.23 * beat && pace.gpu > 0.84 * beat) {
    const s = step(scale * Math.max(0.75, Math.sqrt(0.75 * beat / pace.gpu)));
    if (s < scale) { pace.ok = now + 45000; rescale(s, now); }
    else if (pace.gap > 2.7 * beat && tier > 0 && ++pace.bad === 4) controls.say('Drawing is slow on this device. Less detail, under Performance, asks less of it.', 12000);
  } else {
    pace.bad = 0;
    const top = tier ? 1 : 0.85;
    if (pace.gpu < 0.51 * beat && scale < top && now > pace.ok) {
      const s = Math.min(top, step(scale * Math.min(1.2, Math.sqrt(0.66 * beat / pace.gpu))));
      if (s > scale) rescale(s, now);
    }
  }
}
function rescale(s, now) { scale = s; cove.resize(...size(), scale); pace.gpu = 0; pace.gap = 16; pace.wait = now + 1500; }

// Look after things the engine changes by itself, and after trouble.
function watch() {
  const t = cove.trouble();
  if (!t || told && !t.startsWith('lost:')) return;
  told = true;
  if (t.startsWith('lost:')) {
    cove = null;
    stop('The graphics card let go', 'The browser or the driver stopped drawing this page. Starting again usually helps; a lower quality asks less of it.', true);
    keep.set('quality', Math.max(0, tier - 1));
  } else {
    controls.say(`The graphics driver reported a problem: ${t.split('\n')[0].slice(0, 140)}`, 12000);
  }
}

/* ---------- looking, touching, walking ---------- */

const held = new Map(), keys = new Set(), thumb = { x: 0, y: 0, id: null, from: null };
let dropped = false, lift = 0;

const drawing = () => [...held.values()].some(h => h.hand);
function at(e) { const b = stage.getBoundingClientRect(); return [(e.clientX - b.left) / b.width, (e.clientY - b.top) / b.height]; }
// dragging across the short side of the screen turns by a bit more than what is in view along it
function drag(dx, dy) { const k = 1.25 * (cove.place()[5] || 1) / Math.min(stage.clientWidth, stage.clientHeight); cove.look(-dx * k, dy * k); }

stage.addEventListener('pointerdown', e => {
  if (!cove) return;
  stage.focus({ preventScroll: true });
  try { stage.setPointerCapture(e.pointerId); } catch { /* already gone */ }
  controls.quiet(1600);
  if (e.pointerType === 'touch') {
    // two fingers at once are a pinch, also where the stick would be
    const other = held.get(thumb.id), [x, y] = at(e);
    if (other && other.far < 7 && e.timeStamp - other.t < 150) letGo();
    else if (thumb.id === null && !touching && !held.size && x < 0.42 && y > 0.3) { thumb.id = e.pointerId; thumb.from = [e.clientX, e.clientY]; }
  }
  const first = !drawing();
  const hand = touching !== (e.button === 2) && first;
  held.set(e.pointerId, { x: e.clientX, y: e.clientY, far: 0, t: e.timeStamp, hand });
  if (hand) cove.point(...at(e), true); else if (first && e.pointerType !== 'mouse') cove.point(-1, -1, false);
  stage.classList.toggle('drag', !hand);
});
stage.addEventListener('pointermove', e => {
  if (!cove) return;
  const h = held.get(e.pointerId);
  if (!h) { if (e.pointerType === 'mouse') cove.point(...at(e), false); return; }
  const dx = e.clientX - h.x, dy = e.clientY - h.y;
  if (e.pointerId === thumb.id) { if (h.far > 3) push(e); }
  else if (h.hand) cove.point(...at(e), true);
  else {
    const others = [...held].filter(([id, o]) => o !== h && !o.hand && id !== thumb.id).map(([, o]) => o);
    if (others.length) {
      // two fingers: spread to look closer
      const o = others[0], was = Math.hypot(h.x - o.x, h.y - o.y), is = Math.hypot(e.clientX - o.x, e.clientY - o.y);
      if (was > 20 && is > 20) cove.zoom(Math.log(is / was));
      drag(dx / 2, dy / 2);
    } else if (h.far > 3) drag(dx, dy);
    if (h.far > 3 && !drawing()) cove.point(-1, -1, false);
  }
  h.x = e.clientX; h.y = e.clientY; h.far += Math.hypot(dx, dy);
});
function release(e) {
  const h = held.get(e.pointerId);
  if (!h) return;
  held.delete(e.pointerId);
  if (e.pointerId === thumb.id) letGo();
  if (!held.size) stage.classList.remove('drag');
  if (!cove) return;
  if (e.type === 'pointerup' && h.far < 7 && e.timeStamp - h.t < 500) {
    cove.point(...at(e), false); cove.tap(); dropped = e.pointerType !== 'mouse';
    controls.tapped();
  } else if (e.pointerType === 'mouse' && e.type === 'pointerup') cove.point(...at(e), false);
  else cove.point(-1, -1, false);
}
stage.addEventListener('pointerup', release);
stage.addEventListener('pointercancel', release);
stage.addEventListener('pointerleave', e => { if (cove && e.pointerType === 'mouse' && !held.has(e.pointerId)) cove.point(-1, -1, false); });
stage.addEventListener('contextmenu', e => e.preventDefault());
stage.addEventListener('wheel', e => { e.preventDefault(); cove?.zoom(clamp(-e.deltaY * (e.deltaMode ? 0.03 : 0.0011), -0.2, 0.2)); }, { passive: false });

// A finger in the lower left holds a stick to walk with, as in the other scenes.
const knob = $('stick').firstElementChild, REACH = 52;
function push(e) {
  const x = (e.clientX - thumb.from[0]) / REACH, y = (e.clientY - thumb.from[1]) / REACH, n = Math.max(1, Math.hypot(x, y));
  thumb.x = x / n; thumb.y = y / n;
  $('stick').hidden = false;
  $('stick').style.left = `${thumb.from[0]}px`; $('stick').style.top = `${thumb.from[1]}px`;
  knob.style.transform = `translate(${thumb.x * REACH}px,${thumb.y * REACH}px)`;
}
function letGo() { thumb.id = null; thumb.x = thumb.y = 0; $('stick').hidden = true; }

function move(dt) {
  const on = (...k) => k.some(c => keys.has(c)) ? 1 : 0;
  const right = on('KeyD') - on('KeyA') + thumb.x, ahead = on('KeyW', 'ArrowUp') - on('KeyS', 'ArrowDown') - thumb.y;
  cove.walk(right, ahead, on('ShiftLeft', 'ShiftRight') === 1 || Math.hypot(thumb.x, thumb.y) > 0.97);
  const spin = on('ArrowRight') - on('ArrowLeft'), nod = on('PageUp') - on('PageDown'), up = clamp(on('KeyE') - on('KeyQ') + lift, -1, 1);
  cove.rise(up);
  if (spin || nod) cove.look(spin * dt * 1.3, nod * dt * 0.8);
}

const flip = id => face.set_control(id, face.control(id) ? 0 : 1);
const DOES = {
  Space: () => flip('passes'), KeyT: () => { flip('hand'); hint(true); }, KeyM: () => flip('sound'),
  KeyH: () => controls.toggle(), KeyF: () => controls.fill(),
  Equal: () => cove.zoom(0.18), Minus: () => cove.zoom(-0.18),
};
const WALK = /^(Key[WASDEQ]|Arrow\w+|Shift\w+|Page\w+)$/;
// The keys mean the same in every scene, see controls/src/hands.rs. Space lets the day pass, unless a button has the focus.
addEventListener('keydown', e => {
  if (!cove || behind) return;
  if (e.ctrlKey || e.metaKey || e.altKey || e.target.matches?.('select') || e.target.matches?.('input') && /^(Arrow|Page|Home|End)/.test(e.code)) return;
  if (WALK.test(e.code)) { keys.add(e.code); if (!e.code.startsWith('Shift')) e.preventDefault(); return; }
  if (e.code === 'Space') { if (e.target.matches?.('button')) return; e.preventDefault(); }
  if (e.repeat) return;
  const n = /^Digit([1-6])$/.exec(e.code);
  if (n) face.set_control('view', n[1] - 1); else DOES[e.code]?.();
});
addEventListener('keyup', e => keys.delete(e.code));
addEventListener('blur', () => { keys.clear(); letGo(); });
document.addEventListener('visibilitychange', () => { sound.hush(document.hidden); last = performance.now(); told_speed.time = 0; cove?.rest(); });

/* ---------- controls ---------- */

// The cove as the controls see it, with what is the page's own.
const face = {
  control: id => id === 'hand' ? +touching : id === 'sound' ? +sound.on : id === 'quality' ? chosen : cove.control(id),
  set_control(id, v) {
    if (id === 'hand') { hold(v > 0); hint(true); }
    else if (id === 'sound') { if (v !== +sound.on) sound.toggle().catch(() => controls.say('There is no sound here.', 5000)); }
    else if (id === 'quality') {
      chosen = v;
      const want = v === AUTO ? guess : v;
      if (want !== tier) restart(want);
    } else {
      cove.set_control(id, v);
      // the whole sky may be painted at once then: no measure of how fast frames are
      if (id === 'hour' || id === 'clouds') pace.wait = performance.now() + 1500;
      else if (id === 'resolution') { scale = v || Math.min(scale, tier ? 1 : 0.85); resized = true; }
    }
  },
  act() {},
  news: () => cove.news(),
};
// Links go to the view that one is at.
function changed(id, v) {
  if (id !== 'view' || !(v >= 0)) return;
  try { history.replaceState(null, '', '#' + slugs[v]); } catch { /* not allowed in this frame */ }
}
addEventListener('hashchange', () => { const i = slugs.indexOf(location.hash.slice(1)); if (i >= 0 && cove) cove.set_control('view', i); });

/** For the "i". `now`: at once, too, as a finger does something else from now on. */
function hint(now) {
  const finger = coarse.matches;
  const text = touching
    ? finger ? 'Drag one finger through the water or the sand; a second finger looks around.' : 'Drag through the water or the sand. The right button looks around.'
    : finger ? 'Drag to look, push in the lower left to walk. Tap the water, the sand or the camp fire; that also puts the controls aside.' : 'Drag to look, W A S D to walk, E and Q to fly up and down. Click the water, the sand or the camp fire; that also puts the controls aside.';
  controls.help(text);
  if (now) controls.say(text, 6000);
}
function hold(on) { touching = on; stage.classList.toggle('touch', on); }

/* ---------- start, keeping what was set when the page is republished ---------- */

const hot = globalThis.claude?.hot;
hot?.snapshot?.(() => {
  if (cove) remember(cove);
  const set = cove && Object.fromEntries(['hour', 'wind', 'swell', 'clouds'].map(k => [k, cove.control(k)]));
  return { ...state, set, touch: touching, quality: chosen };
});
if (hot?.ready) hot.ready(begin); else begin(hot?.data ?? {});
