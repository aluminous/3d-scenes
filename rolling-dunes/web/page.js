// What the visitor sees around the canvas and does with it. The scene itself is in Rust.
import init, {Dunes} from './web.js';

const $ = id => document.getElementById(id);
const canvas = $('c');
const calm = matchMedia('(prefers-reduced-motion:reduce)').matches;
const touchy = matchMedia('(pointer:coarse)').matches;
const small = Math.min(screen.width, screen.height) < 700;
const limit = (x, a, b) => Math.min(b, Math.max(a, x));

// For tests: a script that runs before this one can set window.__OPT = {manual: true, place, hour, dpr, fine}.
// The page then stands still and hands over the scene as window.__dunes.
const wanted = window.__OPT ?? {};
/** How sharp the picture is. */
const effort = {dpr: wanted.dpr ?? (small ? 2 : 1.6), scale: 1};

let dunes;
const cover = $('load');

/** Lets the browser draw what has been said. */
const breath = () => new Promise(r => requestAnimationFrame(() => setTimeout(r)));

function fail(text) {
  document.body.append(cover);
  cover.className = '';
  $('loadt').textContent = text;
}

function resize() {
  const d = Math.min(devicePixelRatio || 1, effort.dpr)*effort.scale;
  const [w, h] = [canvas.clientWidth, canvas.clientHeight].map(n => Math.max(64, Math.round(n*d)));
  if (w === canvas.width && h === canvas.height) return;
  [canvas.width, canvas.height] = [w, h];
  dunes?.resize(w, h);
}

/* ───────── what changes with time ───────── */

/** What the visitor asked for, and what is shown, which follows a little behind. Look: degrees to the right and up. */
const want = {hour: 17, wind: .5, dust: .25, photo: 1, right: 0, up: 0};
const is = {...want};
let place = 0, passes = false;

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
  for (const k of ['right', 'up']) is[k] += (want[k] - is[k])*(1 - Math.exp(-dt*9));
  for (const k of ['hour', 'wind', 'dust', 'photo']) dunes[k] = is[k];
  dunes.look(is.right, is.up);
}

/* ───────── each frame ───────── */

/** Milliseconds from one frame to the next, and how long the graphics card needs for one. */
const pace = {last: 0, mean: 16, busy: 16, slow: 0, fast: 0, time: 0};

function frame(now) {
  if (dunes.lost()) {
    fail('The graphics driver stopped. Reload the page to start again.');
    return;
  }
  requestAnimationFrame(frame);
  const raw = now - pace.last, begun = performance.now();
  pace.last = now;
  if (document.hidden) {
    told.time = 0;
    return;
  }
  const dt = Math.min(raw/1000, .1);
  resize();
  walk(dt);
  follow(dt);
  dunes.draw(dt);
  settle();
  // a browser that saves power shows 30 frames a second, however quick we are
  if (pace.mean > 24) dunes.settled().then(() => { pace.busy += (performance.now() - begun - pace.busy)*.06; });
  hold(raw, dt);
  tell(now, begun);
}

/** Frames since the speed was last written down, and when that was. */
const told = {frames: 0, time: 0};

/** Writes the speed into the panel once a second: whoever tries the page on another device can read it off. */
function tell(now, begun) {
  if (!told.time) [told.frames, told.time] = [0, now];
  else told.frames++;
  if (now - told.time < 1000) return;
  const rate = 1000*told.frames/(now - told.time);
  [told.frames, told.time] = [0, now];
  dunes.settled().then(() => {
    const work = Math.round(performance.now() - begun);
    $('speed').textContent = `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${work} ms each, ${canvas.width}\u00a0×\u00a0${canvas.height}`;
  });
}

/** Holds the frame rate: draws fewer pixels if it is too slow, and more again later. */
function hold(raw, dt) {
  const p = pace, e = effort;
  p.mean += (Math.min(raw, 400) - p.mean)*.06;
  p.time += dt;
  if (p.time < 2) return;
  if (p.mean > 24 && p.busy > 17) {
    if (++p.slow > 45) {
      [p.slow, p.fast] = [0, -600];
      if (e.scale > .45) e.scale *= .85;
    }
  } else p.slow = Math.max(0, p.slow - 2);
  if (p.mean < 17.5) {
    if (++p.fast > 900 && e.scale < 1) {
      p.fast = -2400;
      e.scale = Math.min(1, e.scale/.85);
    }
  } else p.fast = Math.min(p.fast, 0);
}

/* ───────── what the visitor does ───────── */

/** Where the finger went down and is, what it does there ('?' until a frame has shown whether there is sand), and its id. */
let finger;
const held = {};

function walk(dt) {
  want.right = limit(want.right + ((held.right ?? 0) - (held.left ?? 0))*dt*25, -40, 40);
  want.up = limit(want.up + ((held.up ?? 0) - (held.down ?? 0))*dt*18, -25, 25);
}

function settle() {
  if (finger?.does !== '?' || !finger.shown++) return;
  finger.does = dunes.struck() ? 'draw' : 'look';
  if (finger.does === 'look') {
    dunes.lift();
    canvas.classList.add('look');
  }
}

function clock(hour) {
  const m = Math.round(hour*60) % 1440;
  return `${Math.floor(m/60)}:${String(m % 60).padStart(2, '0')}`;
}

function write() {
  $('hourt').textContent = clock(want.hour);
  for (const k of ['wind', 'dust']) $(k + 't').textContent = `${Math.round(want[k]*100)}%`;
}

function go(to) {
  place = to;
  dunes.lift();
  dunes.go(to);
  [want.right, want.up, is.right, is.up] = [0, 0, 0, 0];
  if (!passes) {
    want.hour = is.hour = Dunes.hours()[to];
    $('hour').value = want.hour;
  }
  mark();
  write();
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
  const hint = () => { $('hint').style.opacity = 0; };
  setTimeout(hint, 14000);

  const spot = e => [e.clientX/canvas.clientWidth, e.clientY/canvas.clientHeight];
  canvas.addEventListener('pointerdown', e => {
    if (finger) {
      // a second finger: both look round
      if (finger.does !== 'look') dunes.lift();
      finger.does = 'look';
      return;
    }
    canvas.setPointerCapture(e.pointerId);
    finger = {id: e.pointerId, at: spot(e), does: e.button ? 'look' : '?', shown: 0};
    if (!e.button) dunes.touch(...finger.at);
    hint();
    if (touchy) document.body.classList.remove('bare');
  });
  canvas.addEventListener('pointermove', e => {
    if (finger?.id !== e.pointerId) return;
    const now = spot(e);
    if (finger.does === 'look') {
      // the point under the finger goes along
      const longer = Math.max(canvas.clientWidth, canvas.clientHeight), degrees = Dunes.view(place);
      want.right = limit(want.right - (now[0] - finger.at[0])*canvas.clientWidth/longer*degrees, -40, 40);
      want.up = limit(want.up + (now[1] - finger.at[1])*canvas.clientHeight/longer*degrees, -25, 25);
    } else if (finger.does === 'draw') dunes.touch(...now);
    if (finger.does !== '?') finger.at = now;
  });
  const up = e => {
    if (finger?.id !== e.pointerId) return;
    finger = undefined;
    dunes.lift();
    canvas.classList.remove('look');
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('contextmenu', e => e.preventDefault());
  canvas.addEventListener('dblclick', () => document.body.classList.remove('bare'));

  const keys = {KeyW: 'up', KeyS: 'down', KeyA: 'left', KeyD: 'right', ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right'};
  addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.code === 'KeyH') document.body.classList.toggle('bare');
    else if (e.target.tagName === 'INPUT') return;
    else if (keys[e.code]) {
      held[keys[e.code]] = 1;
      e.preventDefault();
    } else if (/^Digit[1-8]$/.test(e.code)) go(e.code[5] - 1);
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
  $('photo').onclick = () => look(1);
  $('true').onclick = () => look(0);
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
  place = limit(wanted.place ?? 0, 0, Dunes.places().length - 1);
  want.hour = is.hour = wanted.hour ?? Dunes.hours()[place];
  dunes = await Dunes.open(canvas, wanted.fine ?? .5, place);
  wire();
  $('hour').value = want.hour;
  mark();
  write();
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
