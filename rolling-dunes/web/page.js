// What the visitor sees around the canvas and does with it. The scene itself is in Rust.
import init, {Dunes} from './web.js';

const $ = id => document.getElementById(id);
const canvas = $('c');
const calm = matchMedia('(prefers-reduced-motion:reduce)').matches;
const touchy = matchMedia('(pointer:coarse)').matches;
const small = Math.min(screen.width, screen.height) < 700;
const limit = (x, a, b) => Math.min(b, Math.max(a, x));

// For tests: a script that runs before this one can set window.__OPT = {manual: true, place, hour, dpr, fine, upscale, land}.
// The page then stands still and hands over the scene as window.__dunes.
const wanted = window.__OPT ?? {};
/** Steps of sharpness. It begins with 1, which most can draw. */
const STEPS = [.45, .53, .62, .72, .85, 1, 1.18, 1.4, 1.65, 2], FIRST = 5;
/**
 * How sharp the picture is: pixels of ours to one of the page, `dpr` of them at the first step. While there is time for it
 * (`hold`), it goes up to `most`, or to what the screen has.
 */
const effort = {
  dpr: wanted.dpr ?? (small ? 2 : 1.6), most: wanted.dpr ?? (small ? 3 : 2), step: FIRST,
  // frames since we tried a sharper picture, 0 if we do not, and how many of them came late
  tried: 0, late: 0,
  // so many good frames until we try again, and whether the last try was too much
  wait: 180, enough: false,
  // whether the land is drawn with fewer pixels, and GSR 2 makes a larger picture of them; how many times larger that is
  upscale: !!wanted.upscale, by: 1,
};
/** With that, the land gets so many times the pixels each way that it has without, and the picture at most so many of those. */
const SMALL = .8, LARGE = 2;

let dunes;
const cover = $('load');

/** Lets the browser draw what has been said. */
const breath = () => new Promise(r => requestAnimationFrame(() => setTimeout(r)));

/** Says what is wrong. The button starts the page again. */
function fail(text, again = false) {
  document.body.append(cover);
  cover.className = '';
  $('loadt').textContent = text;
  $('again').hidden = !again;
}

/** The canvas in pixels of the screen, if the browser tells. One more or less, and a sharp picture is blurred again. */
let exact;
try {
  new ResizeObserver(([e]) => {
    const [box] = e.devicePixelContentBoxSize;
    exact = [box.inlineSize, box.blockSize];
  }).observe(canvas, {box: 'device-pixel-content-box'});
} catch { /* then it is nearly right */ }

/** How many pixels to one of the page the screen can show. */
const sharpest = () => Math.min(devicePixelRatio || 1, effort.most);

function resize() {
  const own = devicePixelRatio || 1, land = Math.min(Math.min(own, effort.dpr)*STEPS[effort.step], sharpest());
  const d = effort.upscale ? Math.min(land*SMALL*LARGE, sharpest()) : land;
  const by = effort.upscale ? Math.max(1.05, d/(land*SMALL)) : 1;
  if (dunes && by !== effort.by) dunes.upscale(effort.by = by);
  let [w, h] = [canvas.clientWidth, canvas.clientHeight].map(n => Math.max(64, Math.round(n*d)));
  if (d === own && exact && Math.hypot(exact[0] - w, exact[1] - h) < 3) [w, h] = exact;
  if (w === canvas.width && h === canvas.height) return;
  [canvas.width, canvas.height] = [w, h];
  dunes?.resize(w, h);
}

/* ───────── what changes with time ───────── */

/** What the visitor asked for, and what is shown, which follows a little behind. */
const want = {hour: 17, wind: .5, dust: .25, photo: 1};
const is = {...want};
let place = 1, passes = false, telling;
/** The number of the endless flight. */
const FLIGHT = 9;

function follow(dt) {
  if (passes) {
    want.hour = (want.hour + dt*.2) % 24;
    $('hour').value = want.hour;
    write();
  }
  // the short way round the clock
  const way = ((want.hour - is.hour + 36) % 24) - 12;
  is.hour = (is.hour + way*(1 - Math.exp(-dt*3)) + 24) % 24;
  for (const k of ['wind', 'dust', 'photo']) is[k] += (want[k] - is[k])*(1 - Math.exp(-dt*2));
  for (const k of ['hour', 'wind', 'dust', 'photo']) dunes[k] = is[k];
}

/* ───────── each frame ───────── */

/** Milliseconds from one frame to the next, and how long the graphics card needs for one. */
const pace = {last: 0, mean: 16, busy: 16, slow: 0, fast: 0, time: 0};

function frame(now) {
  if (dunes.lost()) {
    reopen();
    return;
  }
  const raw = now - pace.last, begun = performance.now();
  pace.last = now;
  if (document.hidden) {
    told.time = 0;
    requestAnimationFrame(frame);
    return;
  }
  const dt = limit(raw/1000, 0, .1);
  try {
    resize();
    walk(dt);
    follow(dt);
    dunes.draw(dt);
    watch();
  } catch (e) {
    // better a word than a black picture
    console.error(e);
    fail('Something went wrong, and the picture stopped.', true);
    return;
  }
  requestAnimationFrame(frame);
  // a browser that saves power shows 30 frames a second, however quick we are
  if (pace.mean > 24) dunes.settled().then(() => { pace.busy += (performance.now() - begun - pace.busy)*.06; });
  // while a land is made every picture is late
  if (growing()) [pace.mean, pace.time, pace.slow, pace.fast] = [16, 0, 0, 0];
  else hold(raw, dt);
  tell(now);
}

// out of sight no frames are asked for: that gap says nothing about how quick we are
document.addEventListener('visibilitychange', () => { [pace.last, told.time] = [performance.now(), 0]; });

/** How often the graphics device was lost soon after it had come, and when it last came. */
const losses = {soon: 0, came: 0};

/** The browser has taken the graphics device away, as phones do at times. Asks for another one and goes on. */
async function reopen() {
  try {
    losses.soon = performance.now() - losses.came < 20000 ? losses.soon + 1 : 1;
    if (losses.soon > 3) throw new Error('lost again and again');
    const old = dunes;
    // takes every call and does nothing
    dunes = new Proxy({}, {get: () => () => {}, set: () => true});
    old.free();
    const next = await Dunes.open(canvas, wanted.fine ?? .5, place);
    dunes = next;
    if (land) dunes.make(land);
    dunes.film(moves);
    effort.by = 1;
    follow(0);
    losses.came = pace.last = performance.now();
    requestAnimationFrame(frame);
  } catch (e) {
    console.error(e);
    fail('The graphics driver stopped.', true);
  }
}

/** How many pixels there are, and of how many the land is made. */
function drawn() {
  const size = by => [canvas.width, canvas.height].map(n => Math.round(n/by)).join('\u00a0×\u00a0');
  return effort.by > 1 ? `${size(1)} from ${size(effort.by)}` : size(1);
}

/** Frames since the speed was last written down, and when that was. */
const told = {frames: 0, time: 0};

/** Writes the speed into the panel once a second: whoever tries the page on another device can read it off. */
function tell(now) {
  if (!told.time) [told.frames, told.time] = [0, now];
  else told.frames++;
  if (now - told.time < 1000) return;
  const rate = 1000*told.frames/(now - told.time);
  [told.frames, told.time] = [0, now];
  const wrong = dunes.wrong();
  $('speed').textContent = wrong ? `The graphics driver complains: ${wrong.slice(0, 300)}`
    : `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${drawn()}${effort.enough ? ', sharper was too slow' : ''}`;
}

/** Holds the frame rate: draws fewer pixels if it is too slow, and tries more of them while it is quick. */
function hold(raw, dt) {
  const p = pace, e = effort;
  p.mean += (Math.min(raw, 400) - p.mean)*.06;
  p.time += dt;
  if (p.time < 2) return;
  if (e.tried) {
    // a new size makes the first few frames slow by itself
    if (++e.tried > 15 && raw > 20) e.late++;
    if (e.late > 10) {
      // too much. Not again for a while, and longer each time
      Object.assign(e, {step: e.step - 1, tried: 0, enough: true, wait: Math.max(1200, e.wait*3)});
      [p.slow, p.fast, p.mean] = [0, 0, 16];
    } else if (e.tried > 200) Object.assign(e, {tried: 0, wait: 180});
    return;
  }
  // more pixels than usual are only for those who do not miss a frame
  if (e.step > FIRST ? p.mean > 19 : p.mean > 24 && p.busy > 17) {
    if (++p.slow > 45) {
      [p.slow, p.fast] = [0, 0];
      Object.assign(e, {step: Math.max(0, e.step - 1), enough: true, wait: Math.max(1200, e.wait)});
    }
  } else p.slow = Math.max(0, p.slow - 2);
  if (p.mean < 17.5) {
    const more = Math.min(devicePixelRatio || 1, e.dpr)*STEPS[e.step] < sharpest();
    if (++p.fast > e.wait && more && e.step < STEPS.length - 1) {
      p.fast = 0;
      Object.assign(e, {step: e.step + 1, tried: 1, late: 0, enough: false});
    }
  } else p.fast = Math.max(0, p.fast - 5);
}

/* ───────── what the visitor does ───────── */

/** The fingers on the canvas, or the mouse, by their ids: where each is, from 0 to 1 from the upper left. */
const fingers = new Map();
/** While two fingers or the right mouse button move us: their middle, and how far apart they are. */
let grip;
/** One finger of two that is still there for a moment does not turn the view. */
let still = 0;
/** Keys that are down, by what they do, and whether they were turning the view. */
const held = {};
let turning = false;

const spot = e => [e.clientX/canvas.clientWidth, e.clientY/canvas.clientHeight];

/** From one point to another, in parts of the longer side of the canvas. */
function way(a, b) {
  const longer = Math.max(canvas.clientWidth, canvas.clientHeight);
  return [(b[0] - a[0])*canvas.clientWidth/longer, (b[1] - a[1])*canvas.clientHeight/longer];
}

function pair() {
  const [a, b = a] = fingers.values();
  return {middle: [(a[0] + b[0])/2, (a[1] + b[1])/2], apart: Math.max(Math.hypot(...way(a, b)), .03)};
}

/** Two fingers take hold of the ground, or let go of it. */
function regrip(on) {
  grip = on ? pair() : undefined;
  if (grip) dunes.grab(...grip.middle);
}

function walk(dt) {
  const both = (a, b) => (held[a] ?? 0) - (held[b] ?? 0);
  const go = [both('ahead', 'back'), both('right', 'left'), both('up', 'down')];
  if (go.some(v => v)) dunes.walk(...go, dt*(held.fast ? 3 : 1));
  const [x, y] = [both('turnLeft', 'turnRight'), both('lookUp', 'lookDown')];
  if (x || y) dunes.turn(x*dt*.6, y*dt*.6);
  else if (turning) dunes.let_go(!calm);
  turning = !!(x || y);
}

function clock(hour) {
  const m = Math.round(hour*60) % 1440;
  return `${Math.floor(m/60)}:${String(m % 60).padStart(2, '0')}`;
}

function write() {
  $('hourt').textContent = clock(want.hour);
  for (const k of ['wind', 'dust']) $(k + 't').textContent = `${Math.round(want[k]*100)}%`;
}

/** What the camera does by itself, as `Dunes.film` counts it. */
let moves = 0;

function film(to) {
  dunes.film(moves = to);
  [...$('camera').children].forEach((b, i) => b.setAttribute('aria-pressed', i === to));
}

/** A finger may have stopped the film, or a tour has gone on. */
function watch() {
  if (moves && !dunes.filming()) film(0);
  if (dunes.place() !== place) arrive(dunes.place());
}

/** The number of the land. 0 is the one that the scene came with. */
let land = 0;
let grows = false;

/** Lets the wind make a land out of a number. The same number gives the same land again. */
function make(number) {
  land = number;
  dunes.make(land);
  $('first').hidden = !land;
  // a link to it
  try {
    const url = new URL(location.href);
    if (land) url.searchParams.set('land', land);
    else url.searchParams.delete('land');
    history.replaceState(null, '', url);
  } catch { /* then without */ }
}

/** Says how much of a land is made, as long as we wait for it. */
function growing() {
  const share = dunes.making();
  if (share === undefined) {
    if (grows) $('making').hidden = true;
    return grows = false;
  }
  if (!grows) {
    $('hint').style.opacity = 0;
    $('making').hidden = false;
  }
  $('making').textContent = `The wind shapes land ${land}: ${Math.floor(share*100)}\u00a0%`;
  return grows = true;
}

/** Says something under the picture for a while, in milliseconds. */
function advise(text, long) {
  $('hint').textContent = text;
  $('hint').style.opacity = 1;
  clearTimeout(telling);
  telling = setTimeout(() => { $('hint').style.opacity = 0; }, long);
}

function arrive(to) {
  if (to !== place && !passes) {
    want.hour = is.hour = Dunes.hours()[to];
    $('hour').value = want.hour;
  }
  if (to !== place) {
    Object.assign(effort, {wait: Math.min(effort.wait, 600), enough: false});
    if (to === FLIGHT) advise('Press “Endless flight” again to go on to the next flight.', 9000);
  }
  place = to;
  mark();
  write();
}

/** Goes to a place, or back to where one stands there at first, or on to the next flight. */
function go(to) {
  arrive(to);
  dunes.go(to, !calm);
}

function mark() {
  const views = $('views');
  [...views.children].forEach((b, i) => {
    b.setAttribute('aria-pressed', i === place);
    if (i === place && views.scrollWidth > views.clientWidth) {
      views.scrollTo({left: b.offsetLeft - (views.clientWidth - b.offsetWidth)/2, behavior: calm ? 'auto' : 'smooth'});
    }
  });
}

function wire() {
  Dunes.places().forEach((name, i) => {
    const b = document.createElement('button');
    b.textContent = name;
    b.id = `view${i}`;
    b.onclick = () => go(i);
    $('views').append(b);
  });
  advise(touchy
    ? 'Drag to look around. Move two fingers to fly over the sand, and spread them to come closer.'
    : 'Drag to look around, scroll to come closer. W A S D walk, Q and E go down and up.', 14000);
  const hint = () => { $('hint').style.opacity = 0; };

  /** Where and when the first finger came down: if it is gone again soon, that was a tap. */
  let tap;
  canvas.addEventListener('pointerdown', e => {
    canvas.setPointerCapture(e.pointerId);
    fingers.set(e.pointerId, spot(e));
    tap = fingers.size === 1 && {at: spot(e), time: e.timeStamp};
    regrip(fingers.size > 1 || e.button === 2 || e.shiftKey);
    if (grip) hint();
    canvas.classList.add('held');
  });
  canvas.addEventListener('pointermove', e => {
    const before = fingers.get(e.pointerId);
    if (!before) return;
    const now = spot(e);
    fingers.set(e.pointerId, now);
    if (grip) {
      const {middle, apart} = grip;
      grip = pair();
      dunes.pull(...way(middle, grip.middle));
      dunes.close_in(grip.apart/apart);
    } else if (e.timeStamp > still) dunes.turn(...way(before, now));
  });
  const up = e => {
    if (!fingers.delete(e.pointerId)) return;
    if (fingers.size) {
      regrip(fingers.size > 1);
      still = e.timeStamp + 200;
      return;
    }
    grip = undefined;
    dunes.let_go(!calm);
    canvas.classList.remove('held');
    if (tap && e.timeStamp - tap.time < 300 && Math.hypot(...way(tap.at, spot(e))) < .015) document.body.classList.remove('bare');
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('contextmenu', e => e.preventDefault());
  canvas.addEventListener('wheel', e => {
    e.preventDefault();
    // lines, or pixels; two fingers that spread on a touchpad come as small steps with Ctrl
    const step = e.deltaY*(e.deltaMode ? 30 : 1)*(e.ctrlKey ? 6 : 1);
    dunes.grab(...spot(e));
    dunes.close_in(Math.exp(-limit(step, -240, 240)*.0016));
    dunes.let_go(false);
    hint();
  }, {passive: false});

  const keys = {
    KeyW: 'ahead', KeyS: 'back', KeyA: 'left', KeyD: 'right', KeyE: 'up', KeyQ: 'down', ShiftLeft: 'fast', ShiftRight: 'fast',
    ArrowUp: 'lookUp', ArrowDown: 'lookDown', ArrowLeft: 'turnLeft', ArrowRight: 'turnRight',
  };
  addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.code === 'KeyH') document.body.classList.toggle('bare');
    else if (e.target.tagName === 'INPUT') return;
    else if (keys[e.code]) {
      held[keys[e.code]] = 1;
      if (e.code.startsWith('Arrow')) e.preventDefault();
    } else if (/^Digit[0-9]$/.test(e.code)) go((+e.code[5] + 9) % 10);
  });
  addEventListener('keyup', e => { if (keys[e.code]) held[keys[e.code]] = 0; });
  addEventListener('blur', () => { for (const k in held) held[k] = 0; });

  const pass = on => {
    passes = on;
    $('day').setAttribute('aria-pressed', on);
  };
  $('day').onclick = () => pass(!passes);
  $('hide').onclick = () => {
    document.body.classList.add('bare');
    canvas.focus();
  };
  const fold = hidden => {
    $('panel').hidden = hidden;
    $('toggle').setAttribute('aria-expanded', !hidden);
  };
  $('toggle').onclick = () => fold(!$('panel').hidden);
  $('again').onclick = () => location.reload();
  if (innerWidth <= 760 || innerHeight <= 480) fold(true);
  $('hour').oninput = e => {
    pass(false);
    want.hour = +e.target.value;
    write();
  };
  for (const k of ['wind', 'dust']) $(k).oninput = e => {
    want[k] = +e.target.value;
    write();
  };
  const look = photo => {
    want.photo = photo;
    $('photo').setAttribute('aria-pressed', !!photo);
    $('true').setAttribute('aria-pressed', !photo);
  };
  [...$('camera').children].forEach((b, i) => { b.onclick = () => film(i); });
  $('anew').onclick = () => make(1 + Math.floor(Math.random()*9999));
  $('first').onclick = () => make(0);
  $('photo').onclick = () => look(1);
  $('true').onclick = () => look(0);
  const upscale = on => {
    // what was too slow before may not be so now
    Object.assign(effort, {upscale: on, wait: 180, enough: false});
    $('gsr').setAttribute('aria-pressed', on);
    $('plain').setAttribute('aria-pressed', !on);
  };
  $('plain').onclick = () => upscale(false);
  $('gsr').onclick = () => upscale(true);
  upscale(effort.upscale);
}

/* ───────── start ───────── */

async function start() {
  const [card] = await Promise.all([navigator.gpu?.requestAdapter(), init()]);
  if (!card) {
    fail('This page needs WebGPU, which this browser or its graphics driver does not offer.');
    return;
  }
  await breath();
  resize();
  place = limit(wanted.place ?? 1, 0, Dunes.places().length - 1);
  want.hour = is.hour = wanted.hour ?? Dunes.hours()[place];
  dunes = await Dunes.open(canvas, wanted.fine ?? .5, place);
  resize();
  wire();
  $('hour').value = want.hour;
  mark();
  write();
  const number = wanted.land ?? +new URLSearchParams(location.search).get('land');
  if (number > 0 && number < 1e6) make(Math.floor(number));
  if (wanted.manual) {
    cover.remove();
    follow(1);
    window.__dunes = dunes;
    return;
  }
  pace.last = performance.now();
  requestAnimationFrame(t => {
    frame(t);
    cover.className = 'done';
    setTimeout(() => cover.className === 'done' && cover.remove(), 1600);
  });
}

start().catch(e => {
  console.error(e);
  fail(`The scene could not start: ${String(e.message ?? e).slice(0, 160)}`);
});
