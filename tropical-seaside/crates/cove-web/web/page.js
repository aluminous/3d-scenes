// Castaway cove: the page around the scene. The scene itself is drawn by engine/cove_bg.wasm (Rust and wgpu);
// this file loads it, passes on what the visitor does and keeps the picture fluent.
import { Sound } from './sound.js';

const ENGINE_BYTES = 1; // filled in by build-web.sh, for the loading bar
const $ = id => document.getElementById(id);
const stage = $('stage'), coarse = matchMedia('(pointer:coarse)'), still = matchMedia('(prefers-reduced-motion:reduce)');
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const keep = {
  get(k) { try { return localStorage.getItem('cove-' + k); } catch { return null; } },
  set(k, v) { try { localStorage.setItem('cove-' + k, v); } catch { /* private window */ } },
};

const PIXELS = [1.5e6, 2.4e6, 3.9e6]; // most pixels on screen, by quality: low, medium, high
const LEAST = 0.5; // smallest share of them to draw before scaling up

// lit: whether the visitor has lit the fire or put it out; without either it burns from dusk to dawn
const state = { hour: 9.4, wind: 5, swell: 0.7, cloud: 0.38, touch: false, place: null, lit: null };
let lib = null, cove = null, tier = 1, scale = 1, running = false, slugs = [];
const sound = new Sound();

// The font may arrive late or never; nothing waits for it.
document.head.append(Object.assign(document.createElement('link'), {
  rel: 'stylesheet', href: 'https://fonts.googleapis.com/css2?family=Familjen+Grotesk:wght@500;600&display=swap',
}));

/* ---------- loading ---------- */

function say(share, text) { $('bar').value = share; if (text) $('step').textContent = text; }

function stop(head, text, retry) {
  $('veil').classList.remove('gone');
  $('head').textContent = head; $('step').textContent = text;
  $('bar').hidden = true; $('again').hidden = !retry;
  $('ui').inert = true;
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

// A sensible quality for this device, unless one was chosen here before.
function choose(info) {
  const saved = keep.get('tier');
  if (['0', '1', '2'].includes(saved)) return +saved;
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
  d *= Math.min(1, Math.sqrt(PIXELS[tier] / (w * h * d * d)));
  return [Math.max(2, Math.round(w * d)), Math.max(2, Math.round(h * d))];
}

async function raise(want) {
  $('head').textContent = 'Castaway cove'; $('bar').hidden = false; $('again').hidden = true; $('slow').hidden = true;
  $('veil').classList.remove('gone'); $('ui').inert = true;
  tier = want; $('tier').value = tier;
  const canvas = document.createElement('canvas');
  stage.replaceChildren(canvas);
  [canvas.width, canvas.height] = size();
  const c = await lib.Cove.start(canvas, tier, (share, what) => say(0.3 + 0.7 * share, what));
  c.calm(true);
  if (state.place) c.stand(state.place);
  else { const v = slugs.indexOf(location.hash.slice(1)); if (v > 0) c.go(v); mark(Math.max(0, v)); }
  c.calm(still.matches);
  c.lit = state.lit;
  cove = c; scale = c.scale;
  apply(true);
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
  $('ui').inert = false; $('veil').classList.add('gone');
  hint();
}

async function restart(want) {
  const old = cove; cove = null;
  if (old) { state.place = [...old.place()]; state.lit = old.lit; old.end(); }
  try { await raise(want); } catch (e) { broken(e); }
}

function broken(e, head = 'The scene could not start') {
  console.error(e); cove = null;
  stop(head, String(e?.message ?? e).split('\n')[0].slice(0, 240), true);
}

async function begin(before) {
  for (const k of ['hour', 'wind', 'swell', 'cloud']) if (Number.isFinite(before?.[k])) state[k] = before[k];
  if (Array.isArray(before?.place)) state.place = before.place;
  if (typeof before?.lit === 'boolean') state.lit = before.lit;
  if (before?.touch) hold(true);
  show();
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
    $('views').replaceChildren(...names.map((n, i) => {
      const b = document.createElement('button');
      b.type = 'button'; b.textContent = n; b.onclick = () => view(i);
      return b;
    }));
    await raise(Number.isInteger(before?.tier) ? clamp(before.tier, 0, 2) : choose(adapter.info));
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
  // fast screens get every second refresh: 60 even frames a second beat 120 uneven ones
  if (!cove || now - last < 10.5) return;
  // never more than two unfinished frames: a longer queue only makes the scene answer later
  if (queue.size > 1 && now - last < 4000) return;
  const gap = now - last, dt = Math.min(0.1, gap / 1000); last = now;
  try {
    if (resized || size.density !== devicePixelRatio) { resized = false; cove.resize(...size(), scale); pace.wait = now + 1500; }
    if (running) { state.hour = (state.hour + dt * 0.09) % 24; apply(false); }
    move(dt);
    const asked = performance.now(), mine = cove;
    if (!cove.frame(dt)) return;
    if (behind) unveil(now);
    if (dropped) { cove.point(-1, -1, false); dropped = false; }
    const ticket = {}; queue.add(ticket);
    cove.after(() => {
      queue.delete(ticket);
      if (mine !== cove) return;
      const t = performance.now(), ms = Math.min(t - asked, t - pace.done);
      pace.done = t; pace.gpu += (ms - pace.gpu) * (pace.gpu ? 0.06 : 1);
    });
    pace.gap += (Math.min(gap, 250) - pace.gap) * 0.06;
    if (++pace.n % 12 === 0) { watch(); if (!cove) return; sound.update(cove.place(), state, cove.burning); }
    if (pace.n % 40 === 0) judge(now);
  } catch (e) {
    broken(e, 'The scene has stopped');
  }
}

// Say something is wrong, and offer a lower quality where there is one.
function warn(text) { $('slow-say').textContent = text; $('lighter').hidden = tier === 0; $('slow').hidden = false; }

// Draw fewer pixels when the graphics card falls behind, more when it has time to spare.
function judge(now) {
  if (now < pace.wait) return;
  const step = s => Math.round(clamp(s, LEAST, 1) * 20) / 20;
  if (pace.gap > 20.5 && pace.gpu > 14) {
    const s = step(scale * Math.max(0.75, Math.sqrt(12.5 / pace.gpu)));
    if (s < scale) { pace.ok = now + 45000; rescale(s, now); }
    else if (pace.gap > 45 && tier > 0 && ++pace.bad === 4) warn('Drawing is slow on this device.');
  } else {
    pace.bad = 0;
    const top = tier ? 1 : 0.85;
    if (pace.gpu < 8.5 && scale < top && now > pace.ok) {
      const s = Math.min(top, step(scale * Math.min(1.2, Math.sqrt(11 / pace.gpu))));
      if (s > scale) rescale(s, now);
    }
  }
}
function rescale(s, now) { scale = s; cove.resize(...size(), scale); pace.gpu = 0; pace.gap = 16; pace.wait = now + 1500; }

// Look after things the engine changes by itself, and after trouble.
function watch() {
  const text = cove.burning ? 'Put out the fire' : 'Light the fire';
  if ($('fire').textContent !== text) $('fire').textContent = text;
  const t = cove.trouble();
  if (!t || told && !t.startsWith('lost:')) return;
  told = true;
  if (t.startsWith('lost:')) {
    cove = null;
    stop('The graphics card let go', 'The browser or the driver stopped drawing this page. Starting again usually helps; a lower quality asks less of it.', true);
    keep.set('tier', Math.max(0, tier - 1));
  } else {
    warn(`The graphics driver reported a problem: ${t.split('\n')[0].slice(0, 140)}`);
  }
}

/* ---------- looking, touching, walking ---------- */

const held = new Map(), keys = new Set(), thumb = { x: 0, y: 0, id: null };
let dropped = false;

const drawing = () => [...held.values()].some(h => h.hand);
function at(e) { const b = stage.getBoundingClientRect(); return [(e.clientX - b.left) / b.width, (e.clientY - b.top) / b.height]; }
// dragging across the short side of the screen turns by a bit more than what is in view along it
function drag(dx, dy) { const k = 1.25 * (cove.place()[5] || 1) / Math.min(stage.clientWidth, stage.clientHeight); cove.look(-dx * k, dy * k); }

stage.addEventListener('pointerdown', e => {
  if (!cove) return;
  stage.focus({ preventScroll: true });
  try { stage.setPointerCapture(e.pointerId); } catch { /* already gone */ }
  const first = !drawing();
  const hand = state.touch !== (e.button === 2) && first;
  held.set(e.pointerId, { x: e.clientX, y: e.clientY, far: 0, t: e.timeStamp, hand });
  if (hand) cove.point(...at(e), true); else if (first && e.pointerType !== 'mouse') cove.point(-1, -1, false);
  stage.classList.toggle('drag', !hand);
});
stage.addEventListener('pointermove', e => {
  if (!cove) return;
  const h = held.get(e.pointerId);
  if (!h) { if (e.pointerType === 'mouse') cove.point(...at(e), false); return; }
  const dx = e.clientX - h.x, dy = e.clientY - h.y;
  if (h.hand) cove.point(...at(e), true);
  else {
    const others = [...held.values()].filter(o => o !== h && !o.hand);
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
  if (!held.size) stage.classList.remove('drag');
  if (!cove) return;
  if (e.type === 'pointerup' && h.far < 7 && e.timeStamp - h.t < 500) {
    cove.point(...at(e), false); cove.tap(); dropped = e.pointerType !== 'mouse';
    $('hint').classList.add('gone');
  } else if (e.pointerType === 'mouse' && e.type === 'pointerup') cove.point(...at(e), false);
  else cove.point(-1, -1, false);
}
stage.addEventListener('pointerup', release);
stage.addEventListener('pointercancel', release);
stage.addEventListener('pointerleave', e => { if (cove && e.pointerType === 'mouse' && !held.has(e.pointerId)) cove.point(-1, -1, false); });
stage.addEventListener('contextmenu', e => e.preventDefault());
stage.addEventListener('wheel', e => { e.preventDefault(); cove?.zoom(clamp(-e.deltaY * (e.deltaMode ? 0.03 : 0.0011), -0.2, 0.2)); }, { passive: false });

const knob = $('stick').firstElementChild;
function push(e) {
  const b = $('stick').getBoundingClientRect();
  let x = (e.clientX - b.left - b.width / 2) / 40, y = (e.clientY - b.top - b.height / 2) / 40;
  const n = Math.max(1, Math.hypot(x, y)); thumb.x = x / n; thumb.y = y / n;
  knob.style.transform = `translate(${thumb.x * 33}px,${thumb.y * 33}px)`;
}
function letGo() { thumb.id = null; thumb.x = thumb.y = 0; knob.style.transform = ''; }
$('stick').addEventListener('pointerdown', e => { thumb.id = e.pointerId; $('stick').setPointerCapture(e.pointerId); push(e); });
$('stick').addEventListener('pointermove', e => { if (e.pointerId === thumb.id) push(e); });
for (const k of ['pointerup', 'pointercancel']) $('stick').addEventListener(k, e => { if (e.pointerId === thumb.id) letGo(); });

function move(dt) {
  const on = (...k) => k.some(c => keys.has(c)) ? 1 : 0;
  const right = on('KeyD') - on('KeyA') + thumb.x, ahead = on('KeyW', 'ArrowUp') - on('KeyS', 'ArrowDown') - thumb.y;
  cove.walk(right, ahead, on('ShiftLeft', 'ShiftRight') === 1 || Math.hypot(thumb.x, thumb.y) > 0.97);
  const spin = on('ArrowRight') - on('ArrowLeft'), nod = on('PageUp') - on('PageDown'), up = on('KeyE') - on('KeyQ');
  cove.rise(up);
  if (spin || nod) cove.look(spin * dt * 1.3, nod * dt * 0.8);
  if (right || ahead || up) mark(-1);
}

const DOES = {
  Space: () => $('run').click(), KeyT: () => hold(!state.touch), KeyH: () => bare(!document.body.classList.contains('bare')),
  KeyF: () => $('full').click(), KeyM: () => $('sound').click(),
  Equal: () => cove?.zoom(0.18), Minus: () => cove?.zoom(-0.18),
};
const WALK = /^(Key[WASDEQ]|Arrow\w+|Shift\w+|Page\w+)$/;
// The keys mean the same in every scene, see controls/src/hands.rs. Space is the button beside the hour, unless a button has the focus.
addEventListener('keydown', e => {
  if (e.key === 'Escape' && !$('weather').hidden) { more(false); $('more').focus(); return; }
  if (e.ctrlKey || e.metaKey || e.altKey || e.target.matches?.('select') || e.target.matches?.('input') && /^(Arrow|Page|Home|End)/.test(e.code)) return;
  if (WALK.test(e.code)) { keys.add(e.code); if (!e.code.startsWith('Shift')) e.preventDefault(); return; }
  if (e.code === 'Space') { if (e.target.matches?.('button')) return; e.preventDefault(); }
  if (e.repeat) return;
  const n = /^Digit([1-6])$/.exec(e.code);
  if (n && cove) view(n[1] - 1); else DOES[e.code]?.();
});
addEventListener('keyup', e => keys.delete(e.code));
addEventListener('blur', () => { keys.clear(); letGo(); });
document.addEventListener('visibilitychange', () => { sound.hush(document.hidden); last = performance.now(); });

/* ---------- controls ---------- */

function clock(h) { const m = Math.floor(h * 60 + 0.01) % 1440; return `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`; }
function show() {
  const text = { hour: clock(state.hour), wind: `${state.wind} m/s`, swell: `${state.swell.toFixed(2)} m`, cloud: `${Math.round(state.cloud * 100)}%` };
  for (const k in text) if ($(k + '-o').value !== text[k]) { $(k).value = state[k]; $(k + '-o').value = text[k]; $(k).setAttribute('aria-valuetext', text[k]); }
}
// `jump`: the change is too big for the sky to follow bit by bit
function apply(jump) {
  show();
  cove?.set(state.hour, state.wind, state.swell, state.cloud);
  // the whole sky is painted at once then: no measure of how fast frames are
  if (jump) { cove?.settle(); pace.wait = performance.now() + 1500; }
}
$('hour').oninput = e => {
  const d = Math.abs(e.target.value - state.hour);
  state.hour = +e.target.value; apply(Math.min(d, 24 - d) > 1.2);
};
for (const k of ['wind', 'swell', 'cloud']) $(k).oninput = e => {
  const d = Math.abs(e.target.value - state[k]);
  state[k] = +e.target.value; apply(k === 'cloud' && d > 0.3);
};
$('run').onclick = () => {
  running = !running;
  $('run').setAttribute('aria-pressed', running);
  $('run').querySelector('path').setAttribute('d', running ? 'M7 5.5h3.4v13H7zM13.6 5.5H17v13h-3.4z' : 'M8 5.5v13l10.5-6.5z');
};
$('fire').onclick = () => { if (cove) { cove.lit = !cove.burning; watch(); } };
$('tier').onchange = e => { keep.set('tier', e.target.value); restart(+e.target.value); };
$('lighter').onclick = () => { keep.set('tier', Math.max(0, tier - 1)); restart(Math.max(0, tier - 1)); };

function mark(i) { if (mark.now !== i) { mark.now = i; [...$('views').children].forEach((b, k) => b.setAttribute('aria-pressed', k === i)); } }
function view(i) {
  cove?.go(i); mark(i);
  $('views').children[i]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  try { history.replaceState(null, '', '#' + slugs[i]); } catch { /* not allowed in this frame */ }
}
addEventListener('hashchange', () => { const i = slugs.indexOf(location.hash.slice(1)); if (i >= 0 && cove) { cove.go(i); mark(i); } });

function hint() {
  const finger = coarse.matches;
  $('hint').textContent = state.touch
    ? finger ? 'Drag one finger through the water or the sand; a second finger looks around.' : 'Drag through the water or the sand. The right button looks around.'
    : finger ? 'Drag to look and use the stick to walk. Tap the water, the sand or the camp fire.' : 'Drag to look, W A S D to walk, E and Q to fly up and down. Click the water, the sand or the camp fire.';
  $('hint').classList.remove('gone');
  clearTimeout(hint.t); hint.t = setTimeout(() => $('hint').classList.add('gone'), 7000);
}
function hold(on) {
  state.touch = on;
  $('look').setAttribute('aria-pressed', !on); $('touch').setAttribute('aria-pressed', on);
  stage.classList.toggle('touch', on);
}
$('look').onclick = () => { hold(false); hint(); };
$('touch').onclick = () => { hold(true); hint(); };

function more(on) { $('weather').hidden = !on; $('more').setAttribute('aria-expanded', on); }
$('more').onclick = () => more($('weather').hidden);

function bare(on) { document.body.classList.toggle('bare', on); $('show').hidden = !on; }
$('hide').onclick = () => { bare(true); $('show').focus({ focusVisible: false }); };
$('show').onclick = () => { bare(false); $('hide').focus({ focusVisible: false }); };

if (!document.fullscreenEnabled) $('full').hidden = true;
$('full').onclick = async () => {
  try { await (document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen()); }
  catch { $('full').hidden = true; }
};
$('sound').onclick = async () => {
  try { $('sound').setAttribute('aria-pressed', await sound.toggle()); }
  catch { $('sound').hidden = true; }
};

/* ---------- start, keeping what was set when the page is republished ---------- */

const hot = globalThis.claude?.hot;
hot?.snapshot?.(() => ({ hour: state.hour, wind: state.wind, swell: state.swell, cloud: state.cloud, touch: state.touch, tier, place: cove ? [...cove.place()] : state.place, lit: cove ? cove.lit : state.lit }));
if (hot?.ready) hot.ready(begin); else begin(hot?.data ?? {});
