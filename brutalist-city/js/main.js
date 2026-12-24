import { L, camAt, place, placeName } from './path.js';
import { Builder } from './builder.js';
import { buildChunk, buildFar, FAR } from './city.js';
import { Renderer } from './renderer.js';
import { environment, WEATHER, mix } from './env.js';
import { Sound } from './audio.js';
import { Life } from './life.js';

const $ = id => document.getElementById(id), canvas = $('view'), still = matchMedia('(prefers-reduced-motion: reduce)').matches;
const coarse = matchMedia('(pointer: coarse)').matches, test = globalThis.__test || {};
const Q = { shadow: coarse ? 1024 : 2048, clouds: coarse ? 7 : 11, lamps: coarse ? 90 : 220, lampRange: coarse ? 260 : 420, rain: coarse ? .5 : 1, ahead: coarse ? 11 : 15, lazy: coarse ? 2 : 1, pre: !coarse, preserve: !!test.on, ...test.q };

const st = { d: 96, speed: still ? 0 : 12, target: still ? 0 : 12, time: 15.8, flow: !still, auto: true, kind: 'clear', w: { ...WEATHER.clear }, snowed: 0, yaw: 0, pitch: 0, idle: 9, flash: 0, flashDir: [0, .4, 1], next: 6, clock: 0, wclock: 0, night: 0, hold: 0, cut: 0, playing: !still, walk: false, pace: still ? 0 : 1.35, rest: 0, turn: 0 };
const life = new Life({ few: coarse ? .6 : 1 });
let R, snd = null, sndOn = false, scale = 1, patience = 15e3, tried = false;

// ---------------------------------------------------------------- the city arrives in chunks
const have = new Set(), want = new Map(), done = []; let worker = null, wid = 0, local = null;
try { worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' }); worker.onmessage = e => done.push(e.data); worker.onerror = () => { worker = null; want.clear(); }; } catch { worker = null; }
// people take a second or so to model. That happens out of the way, and the street waits for them only a little
const crowd = new Promise(ok => {
  const here = async () => { const { figure, item, WHO, HAVES } = await import('./body.js'), d = []; for (const [f, levels] of [...WHO.map((_, i) => [q => figure(i, q), 4]), ...HAVES.map(n => [q => item(n, q), 3])]) { d.push(Array.from({ length: levels }, (_, q) => f(q))); await new Promise(r => setTimeout(r)); } ok(d); };
  try { const w = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' }); w.onmessage = e => { ok(e.data.folk); w.terminate(); }; w.onerror = here; w.postMessage({ folk: 1 }); } catch { here(); }
});
const keyOf = (far, i) => (far ? 'f' : 'c') + i;
function stream(limit) {
  const c = Math.floor(st.d / L), list = [];
  for (let k = 0; k <= Q.ahead; k++) { list.push([0, c + k]); if (k && k <= 2) list.push([0, c - k]); }
  const f = Math.floor(st.d / FAR); for (let k = -1; k <= 7; k++) list.push([1, f + k]);
  const keep = new Set(list.map(([a, i]) => keyOf(a, i))); keep.add(keyOf(0, c - 3));
  for (const k of have) if (!keep.has(k)) { R.drop(k); have.delete(k); }
  while (done.length && limit-- > 0) { const r = done.shift(), k = keyOf(r.far, r.i); want.delete(k); if (keep.has(k) && !have.has(k)) { R.add(k, r.i * (r.far ? FAR : L), r); have.add(k); } }
  for (const [a, i] of list) {
    const k = keyOf(a, i); if (have.has(k) || want.has(k)) continue;
    if (worker) { if (want.size > 24) break; want.set(k, 1); worker.postMessage({ id: ++wid, far: a, i }); }
    else { local ||= new Builder(120000); const r = a ? buildFar(local, i) : buildChunk(local, i); R.add(k, i * (a ? FAR : L), r); have.add(k); break; }
  }
  return list.filter(([a, i]) => have.has(keyOf(a, i))).length / list.length;
}

// ---------------------------------------------------------------- weather and time
const ORDER = ['clear', 'haze', 'clear', 'overcast', 'rain', 'haze', 'clear', 'snow', 'clear', 'fog', 'clear', 'storm', 'haze'];
let step = 0;
function setWeather(k, hard) { st.kind = k; if (hard) { Object.assign(st.w, WEATHER[k]); st.snowed = WEATHER[k].snow; } paint(); }
function weather(dt) {
  if (st.auto && (st.wclock += dt) > 75) { st.wclock = 0; step = (step + 1) % ORDER.length; setWeather(ORDER[step]); }
  const t = WEATHER[st.kind], a = 1 - Math.exp(-dt / 5); for (const k in t) if (typeof t[k] === 'number') st.w[k] += (t[k] - st.w[k]) * a;
  st.snowed += (t.snow - st.snowed) * (1 - Math.exp(-dt / 9));
  // lightning: soft edged, well apart, and off for people who ask for less motion
  st.flash *= Math.exp(-dt * 5.5);
  if (st.w.storm > .5 && !still && (st.next -= dt) < 0) { const r = Math.random(); st.next = 5 + Math.random() * 11; st.strike = .28; st.power = .5 + r; const a = (Math.random() - .5) * 1.8; st.flashDir = [Math.sin(a) * .9, .32, Math.cos(a) * .9]; if (snd && sndOn) snd.thunder(.4 + r * .6); }
  if (st.strike > 0) { st.strike -= dt; st.flash = Math.max(st.flash, Math.sin(Math.min(1, (.28 - st.strike) / .1) * 1.57) * st.power * .55); }
}

// ---------------------------------------------------------------- camera
let last = null;
function camera(dt) {
  if (test.free) return { ...test.free, vel: [0, 0, 0] };
  if (st.walk) return { cam: last || [0, 2, st.d], fwd: [0, 0, 1], up: [0, 1, 0], vel: [0, 0, 0] }; // stroll() says the rest
  const p = camAt(st.d), a = camAt(st.d + 34), b = camAt(st.d + 80), dir = [mix(a.x, b.x, .4) - p.x, 0, mix(a.z, b.z, .4) - p.z], h = Math.atan2(dir[0], dir[2]);
  st.idle += dt; if (st.idle > 3.5 && !drag) { const k = Math.exp(-dt * .8); st.yaw *= k; st.pitch *= k; }
  const slope = Math.atan2(a.y - p.y, 34) * .55, yaw = h + p.yaw * .55 + st.yaw, pit = Math.max(-1.35, Math.min(1.4, slope + p.pitch + st.pitch));
  const roll = Math.max(-.07, Math.min(.07, (camAt(st.d + 24).heading - camAt(st.d - 6).heading) * .32)), t = st.clock;
  return aim([p.x + Math.sin(t * .37) * .12, p.y + Math.sin(t * .51) * .1, p.z], yaw, pit, roll, dt);
}
function aim(cam, yaw, pit, roll, dt) {
  const fwd = [Math.sin(yaw) * Math.cos(pit), Math.sin(pit), Math.cos(yaw) * Math.cos(pit)], rt = [-Math.cos(yaw), 0, Math.sin(yaw)], up0 = [-Math.sin(pit) * Math.sin(yaw), Math.cos(pit), -Math.sin(pit) * Math.cos(yaw)], up = up0.map((v, i) => v * Math.cos(roll) - rt[i] * Math.sin(roll));
  const vel = last && dt > 0 ? cam.map((v, i) => (v - last[i]) / dt) : [0, 0, 0]; last = cam;
  return { cam, fwd, up, vel: vel.some(v => Math.abs(v) > 200) ? [0, 0, 0] : vel };
}
// On foot: eyes 1.64 m above the pavement, a hint of the step in them, looking along the street and a little towards the road
function stroll(dt) {
  const m = life.me, [x, y, z, h] = life.spot(), k = still ? 0 : Math.min(1, m.v / 1.2), a = m.ph * 6.2831853;
  st.turn += (Math.atan2(m.mo, Math.max(.6, m.mz)) * .35 - st.turn) * (1 - Math.exp(-dt * 1.4)); st.idle += dt; if (st.idle > 5 && !drag) { const q = Math.exp(-dt * .6); st.yaw *= q; st.pitch *= q; }
  const yaw = h + st.turn - m.side * .15 + st.yaw, pit = Math.max(-1.35, Math.min(1.4, -.03 + st.pitch)), s = Math.sin(a) * .006 * k;
  return aim([x + Math.cos(yaw) * s, y + 1.64 + Math.cos(a * 2) * .010 * k, z - Math.sin(yaw) * s], yaw, pit, 0, dt);
}
// down to the pavement, or up into the air again
function land(on, side) { st.walk = on; if (on) life.join(st.d, side || (camAt(st.d).off > 0 ? 1 : -1), st.pace); else { life.leave(); st.speed = st.target; } st.turn = 0; last = null; }

// ---------------------------------------------------------------- loop
let prev = 0, ema = 16, calm = 0;
function size() {
  const r = Math.min(devicePixelRatio || 1, 2), w = Math.max(1, Math.round(innerWidth * r)), h = Math.max(1, Math.round(innerHeight * r)); if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
  const cap = Math.min(1, Math.sqrt((coarse ? 1.1e6 : 2.3e6) / (w * h))) * scale; R.resize(Math.round(w * cap), Math.round(h * cap));
}
function tick(dt) {
  st.clock += dt; const foot = st.walk && !test.free;
  if (foot) life.me.v0 = st.pace; else { st.speed += (st.target - st.speed) * (1 - Math.exp(-dt * 1.4)); if (Math.abs(st.speed) < .01 && !st.target) st.speed = 0; st.d += st.speed * dt; }
  // nights go by faster than days
  if (st.flow && !scrub) { st.time = (st.time + dt * 24 / 420 * (1 + 1.6 * st.night)) % 24; }
  weather(dt); stream(1);
  const E = environment(st.time, st.w), c = camera(dt); st.night = E.night; const tall = innerHeight > innerWidth, fov = tall ? 1.28 : .98;
  const bz = Math.floor(st.d / 900) * 900 + 620, bp = camAt(bz), birds = [bp.x, bp.y + 34, bz];
  E.hour = st.time; life.update(c.cam, st.clock, dt, st.w, E, R.meshes.values(), foot ? () => Object.assign(c, stroll(dt)).cam : null); if (foot) { st.d = life.me.z; st.speed = life.me.v; }
  R.render({ ...c, movers: life.data, nmove: life.n, beams: life.beams, nbeam: life.nb, fov, env: E, w: st.w, snowed: st.snowed, time: st.clock, dt, flash: st.flash, flashDir: st.flashDir, birds, gain: 1 });
  if (snd && sndOn) snd.update(st.w, st.speed, st.clock, { day: 1 - E.night, place: place(Math.floor(st.d / L)) });
}
function loop(now) {
  requestAnimationFrame(loop); const raw = prev ? now - prev : 16; prev = now; if (document.hidden) return;
  // fewer pixels when it gets too slow. After a while without trouble it tries more again, and waits longer after a try that failed
  if (raw < 250) { ema += (raw - ema) * .06; calm += raw; if (calm > 1800) {
    if (ema > 25 && scale > .5) { scale = Math.max(.5, scale * .85); if (tried) patience *= 2; tried = false; calm = 0; ema = 18; } else if (ema < 20.5 && scale < 1 && calm > patience) { scale = Math.min(1, scale / .85); tried = true; calm = 0; } } }
  size(); tick(Math.min(.05, raw / 1000)); if (R.frame % 12 === 0) hud();
}

// ---------------------------------------------------------------- interface
const VIEWS = { // moods after the reference pictures, as places and hours in the city
  hall: { d: 262, time: 11.5, kind: 'clear' }, street: { d: 38, time: 10.6, kind: 'clear', walk: true, side: -1 }, blossom: { d: 2905, time: 10.5, kind: 'clear' }, canal: { d: 4290, time: 13, kind: 'clear' }, pale: { d: 735, time: 10.4, kind: 'overcast' }, blue: { d: 1775, time: 18.55, kind: 'clear' }, ember: { d: 1845, time: 18.62, kind: 'haze' }, storm: { d: 2690, time: 15.6, kind: 'storm' }, ...test.views,
};
let scrub = false, drag = null, quiet = 0;
const hhmm = t => { const m = Math.floor(t * 12 + .02) * 5; return String(Math.floor(m / 60)).padStart(2, '0') + ':' + String(m % 60).padStart(2, '0'); };
function hud() {
  $('place').textContent = placeName(Math.floor(st.d / L)); $('dist').textContent = (st.d / 1000).toFixed(1) + ' km'; $('clock').textContent = hhmm(st.time); if (!scrub) $('time').value = st.time; $('time').setAttribute('aria-valuetext', hhmm(st.time));
}
function paint() {
  for (const b of document.querySelectorAll('#weather button')) b.setAttribute('aria-pressed', b.dataset.k === 'auto' ? st.auto : !st.auto && b.dataset.k === st.kind);
  $('flow').setAttribute('aria-pressed', st.flow); $('play').textContent = st.walk ? st.pace ? 'Stop' : 'Go' : st.target ? 'Stop' : 'Fly'; $('walk').setAttribute('aria-pressed', st.walk); const s = $('speed'); s.max = st.walk ? 3 : 60; s.step = st.walk ? .05 : 1; s.value = st.walk ? st.pace : st.target; $('sound').setAttribute('aria-pressed', sndOn);
}
// somewhere else, behind a dark curtain that stays closed until all of the place is there
function go(v) {
  const curtain = $('cut'); curtain.className = 'on';
  setTimeout(() => {
    if (v.d != null) { st.d = v.d; st.time = v.time; st.auto = false; st.flow = false; setWeather(v.kind, true); }
    land(!!v.walk, v.side); st.yaw = st.pitch = 0; st.next = 1.2; paint(); hud();
    const t0 = performance.now(), open = () => {
      if (stream(9) < 1 && performance.now() - t0 < 4000) { setTimeout(open, 8); return; }
      for (const m of R.meshes.values()) m.fade = 1;
      R.reset = 1; curtain.className = '';
    };
    open();
  }, still ? 0 : 380);
}
function wake() { document.body.classList.remove('quiet'); clearTimeout(quiet); quiet = setTimeout(() => { if (!document.activeElement?.matches?.('#panel :focus-visible') && !scrub) document.body.classList.add('quiet'); }, 4500); }
function ui() {
  $('weather').innerHTML = [['auto', 'Changing'], ...Object.entries(WEATHER).map(([k, v]) => [k, v.name])].map(([k, n]) => `<button type="button" data-k="${k}">${n}</button>`).join('');
  $('weather').onclick = e => { const k = e.target.dataset.k; if (!k) return; if (k === 'auto') { st.auto = true; st.wclock = 60; } else { st.auto = false; setWeather(k); } paint(); };
  $('time').oninput = e => { scrub = true; st.time = +e.target.value % 24; hud(); }; $('time').onchange = () => { scrub = false; st.flow = false; paint(); };
  $('flow').onclick = () => { st.flow = !st.flow; paint(); }; $('speed').oninput = e => { if (st.walk) st.pace = +e.target.value; else st.target = +e.target.value; paint(); };
  const play = () => { if (st.walk) { if (st.pace) { st.rest = st.pace; st.pace = 0; } else st.pace = st.rest || 1.35; } else if (st.target) { st.hold = st.target; st.target = 0; } else st.target = st.hold || 12; paint(); }; $('walk').onclick = () => go({ walk: !st.walk }); $('play').onclick = play;
  $('sound').onclick = () => { try { snd ||= new Sound(); sndOn = !sndOn; snd.on(sndOn); } catch { sndOn = false; } paint(); };
  $('views').onclick = e => { const v = VIEWS[e.target.dataset.v]; if (v) go(v); };
  canvas.onpointerdown = e => { drag = [e.clientX, e.clientY]; canvas.setPointerCapture(e.pointerId); }; canvas.onpointerup = canvas.onpointercancel = () => { drag = null; };
  canvas.onpointermove = e => { if (!drag) return; const k = 2.4 / innerHeight; st.yaw += (e.clientX - drag[0]) * k; st.pitch += (e.clientY - drag[1]) * k; st.pitch = Math.max(-1.2, Math.min(1.3, st.pitch)); st.idle = 0; drag = [e.clientX, e.clientY]; };
  canvas.addEventListener('wheel', e => { e.preventDefault(); if (st.walk) st.pace = Math.max(0, Math.min(3, st.pace - e.deltaY * .001)); else st.target = Math.max(0, Math.min(60, st.target - e.deltaY * .02)); paint(); }, { passive: false });
  addEventListener('keydown', e => { wake(); if (e.target.matches('input,button') && e.key !== 'h') return; if (e.key === ' ') { e.preventDefault(); play(); } else if (e.key === 'h') document.body.classList.toggle('bare'); else { const v = Object.values(VIEWS)[+e.key - 1]; if (v) go(v); const a = { ArrowLeft: [.12, 0], ArrowRight: [-.12, 0], ArrowUp: [0, .1], ArrowDown: [0, -.1] }[e.key]; if (a) { st.yaw += a[0]; st.pitch += a[1]; st.idle = 0; } } });
  for (const n of ['pointermove', 'pointerdown']) addEventListener(n, () => { document.body.classList.remove('bare'); wake(); }); $('hide').onclick = () => { document.body.classList.add('bare'); document.activeElement.blur(); };
  paint(); hud(); wake();
}

async function start(saved) {
  if (saved && saved.d) Object.assign(st, saved, { w: { ...WEATHER[saved.kind || 'clear'] } });
  const bar = $('bar'), say = t => { $('say').textContent = t; };
  try { R = new Renderer(canvas, Q); await R.init(p => { bar.style.width = p * 45 + '%'; }); }
  catch (e) { console.error(e); say('This needs a browser with WebGL 2 and hardware graphics turned on.'); return; }
  let met = false; crowd.then(d => { R.people(d); met = true; });
  say('Pouring concrete'); size(); let p = 0; while (p < 1) { p = stream(3); bar.style.width = 45 + p * 55 + '%'; await new Promise(r => setTimeout(r, 8)); } for (let i = 0; i < 160 && !met; i++) await new Promise(r => setTimeout(r, 25));
  for (const m of R.meshes.values()) m.fade = 1; ui();
  canvas.addEventListener('webglcontextlost', e => { e.preventDefault(); $('load').className = ''; say('The graphics driver reset. Reload the page to carry on.'); });
  globalThis.__city = { st, R, tick, stream, setWeather, size, Q, camAt, life, land };
  if (!test.on) requestAnimationFrame(loop); $('load').className = 'gone'; globalThis.__ready = true;
}
const hot = globalThis.claude?.hot, save = () => ({ d: st.d, time: st.time, kind: st.kind, auto: st.auto, flow: st.flow });
hot?.snapshot?.(save); if (hot?.ready) hot.ready(start); else start(hot?.data);
