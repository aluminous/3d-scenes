// What the visitor sees around the canvas and does with it. The city itself is in Rust.
import { panel } from './panel.js';

const $ = id => document.getElementById(id);
const limit = (x, a, b) => Math.min(b, Math.max(a, x));
const canvas = $('view');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const touchy = matchMedia('(pointer: coarse)').matches;

const FIRST = 7;
const PLACES = {
  river: ['River', 'Laying out the river city'],
  harbour: ['Harbour', 'Building the harbour'],
  hills: ['Hills', 'Raising the hills'],
  islands: ['Islands', 'Linking the islands'],
  canals: ['Canals', 'Digging the canals'],
  mountains: ['Mountains', 'Raising the mountains'],
};
const NAMES = Object.keys(PLACES);
/** The cities of a place that one can choose by name, as in core/src/wallpaper.rs. */
const SEEDS = [FIRST, 3, 11, 21, 42];

// For tests: a script that runs before this one can set TABLETOP = {still: true, place, seed, mode, light, phone}.
// The page then does not move by itself.
const wanted = globalThis.TABLETOP ?? {};
const phone = wanted.phone ?? touchy;
let city, controls;
/** Another city is being built. */
let busy = false;

/* ───────── before there is a city ───────── */

function say(text, share) {
  $('stage').textContent = text;
  $('fill').style.width = `${Math.round(share * 100)}%`;
  $('bar').setAttribute('aria-valuenow', Math.round(share * 100));
}
/** Lets the browser draw what has been said. */
const breath = () => new Promise(r => requestAnimationFrame(() => setTimeout(r)));

function fail(text) {
  document.body.classList.remove('ready');
  $('stage').textContent = text;
  $('bar').hidden = true;
}
/** Place and number of a city from the link: #harbour-7. */
function linked() {
  const m = /^#([a-z]+)-(\d{1,6})$/.exec(location.hash);
  const place = m && (m[1] === 'city' ? 'river' : m[1]);
  return NAMES.includes(place) ? [place, +m[2]] : null;
}

/* ───────── size: fewer pixels where the graphics card is slow ───────── */

// `work`: how long the graphics card takes for a frame. A browser that saves power shows fewer frames than it could:
// that alone does not make the card slow.
const pace = { frames: 0, slow: 0, fast: 0, scale: 1, work: 0, timed: false };

function size() {
  const most = phone ? 1.1e6 : 2.6e6, w = canvas.clientWidth || innerWidth, h = canvas.clientHeight || innerHeight;
  const chosen = city?.control('resolution');
  let k = Math.min(devicePixelRatio || 1, 2);
  // a share that somebody has chosen is one of what the screen really has
  if (chosen) k = (devicePixelRatio || 1) * chosen;
  else k *= Math.min(1, Math.sqrt(most / (w * h * k * k))) * pace.scale;
  return [w, h].map(n => Math.max(2, Math.round(n * k)));
}
function resize() {
  const [w, h] = size();
  if (w === canvas.width && h === canvas.height) return;
  [canvas.width, canvas.height] = [w, h];
  city.resize(w, h);
}
function adapt(ms) {
  const p = pace, rate = city.control('rate'), beat = 1000 / (rate || 60);
  if (p.frames < 30 || ms > 400 || city.busy()) return;
  if (ms > beat * 1.44 && p.work > beat * 1.2) {
    p.slow++;
    p.fast = 0;
  } else if (p.work < beat * 0.54) {
    p.fast++;
    p.slow = Math.max(0, p.slow - 1);
  } else p.slow = Math.max(0, p.slow - 0.5);
  if (p.slow > 28 && p.scale > 0.5) {
    p.scale = Math.max(0.5, p.scale * 0.86);
    p.slow = 0;
  } else if (p.fast > 400 && p.scale < 1) {
    p.scale = Math.min(1, p.scale * 1.08);
    p.fast = 0;
  }
}

function time() {
  if (pace.timed) return;
  pace.timed = true;
  const start = performance.now();
  city.settled().then(() => {
    pace.work = performance.now() - start;
    pace.timed = false;
  });
}

/** Frames since the speed was last written down, and when that was. */
const told = { frames: 0, time: 0 };
/** Writes the speed into the panel once a second: whoever tries the page on another device can read it off. */
function tell(now) {
  if (!told.time) [told.frames, told.time] = [0, now];
  else told.frames++;
  if (now - told.time < 1000) return;
  const rate = 1000 * told.frames / (now - told.time);
  [told.frames, told.time] = [0, now];
  controls.info('speed', `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${Math.round(pace.work)} ms of work each, ${canvas.width}\u00a0×\u00a0${canvas.height}\u00a0pixels`);
}

function frame(now) {
  if (city.lost()) return fail('The graphics driver stopped responding. Reload the page to rebuild the city.');
  const ms = document.hidden ? undefined : city.due(now);
  if (ms !== undefined) {
    try {
      resize();
      city.frame(Math.min(ms, 60) / 1000);
      controls.look(now);
      time();
    } catch (e) {
      console.error(e);
      return fail('The city has stopped. Reload the page to rebuild it.');
    }
    pace.frames++;
    adapt(ms);
    tell(now);
  }
  requestAnimationFrame(frame);
}
document.addEventListener('visibilitychange', () => {
  told.time = 0;
  city?.rest();
});

/* ───────── controls ───────── */

/** Says what there is in this city. */
function describe() {
  const n = [...city.counts()].map(v => v.toLocaleString('en'));
  $('facts').textContent = `${PLACES[city.place][0]} ${city.seed}: ${n[0]} buildings, ${n[1]} trees, ${n[2]} vehicles, ${n[3]} people`;
}
/** Another place, or another city in the same one. */
async function go(place, seed, words = 'Cutting out another city') {
  if (busy) return;
  if (place === city.place && seed === city.seed) return city.fly('overview', 2.2);
  busy = true;
  controls.say(words, 1e6);
  await breath();
  try {
    city.go(place, seed);
    describe();
    try {
      history.replaceState(null, '', `#${place === 'river' ? 'city' : place}-${seed}`);
    } catch { /* not allowed inside some other pages */ }
  } finally {
    busy = false;
    controls.quiet();
  }
}

/** The city as the controls see it. Which one it is, is the page's own: it also stands in the link. */
const face = {
  control: id => id === 'place' ? NAMES.indexOf(city.place) : id === 'city' ? SEEDS.indexOf(city.seed) : id === 'new' ? Number(!busy) : city.control(id),
  set_control(id, value) {
    if (id === 'place') go(NAMES[value], FIRST, PLACES[NAMES[value]][1]);
    else if (id === 'city') go(city.place, SEEDS[value]);
    else city.set_control(id, value);
  },
  act(id, luck) {
    if (id === 'new') go(city.place, 1000 + Math.floor(luck * 9000), 'Cutting out a new city');
  },
  choices: id => city.choices(id),
  news: () => city.news(),
};
const flip = id => face.set_control(id, face.control(id) ? 0 : 1);
const keep = { // what somebody chooses is kept for the next visit
  get(id, other) { try { return JSON.parse(localStorage.getItem(`tabletop.${id}`)) ?? other; } catch { return other; } },
  set(id, value) { try { localStorage.setItem(`tabletop.${id}`, JSON.stringify(value)); } catch { /* then it lasts until the page is closed */ } },
};

function listen(about) {
  // the pictures of the places are in the look of the city
  const changed = (id, value) => { if (id === 'look') document.body.dataset.look = value; };
  controls = panel({ about, scene: () => busy ? null : face, canvas, keep, changed });
  // the city has begun with these
  controls.restore(['place', 'city', 'view', 'light', 'look', 'drift']);
  addEventListener('hashchange', () => {
    const l = linked();
    if (l) go(...l);
  });
  addEventListener('keydown', e => {
    if (e.repeat || e.metaKey || e.ctrlKey || e.altKey) return;
    const n = /^Digit([1-6])$/.exec(e.code);
    if (n) face.set_control('place', n[1] - 1);
    else if (e.code === 'KeyM') flip('look');
    else if (e.code === 'KeyL') face.set_control('light', (face.control('light') + 1) % 3);
    else if (e.code === 'KeyH') controls.toggle();
    else if (e.code === 'KeyF') controls.fill();
    else if (e.code === 'Space' && !e.target.matches('button')) {
      flip('still');
      e.preventDefault();
    }
  });
}

/* ───────── fingers, mouse and keys on the picture ───────── */

const fingers = new Map();
/** Middle, distance and angle of two fingers when they last moved. */
let pinch = null;
let moved = 0;

/** Where in the picture, from 0 to 1 from the upper left. */
function spot(x, y) {
  const r = canvas.getBoundingClientRect();
  return [(x - r.left) / r.width, (y - r.top) / r.height];
}
function ping(x, y) {
  const p = $('ping');
  p.style.left = `${x}px`;
  p.style.top = `${y}px`;
  p.classList.remove('go');
  void p.offsetWidth;
  p.classList.add('go');
}
function twoFingers() {
  const [a, b] = [...fingers.values()], dx = b[0] - a[0], dy = b[1] - a[1], high = canvas.clientHeight;
  const next = { x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2, far: Math.max(1, Math.hypot(dx, dy)), turn: Math.atan2(dy, dx) };
  if (pinch) {
    const turn = next.turn - pinch.turn;
    city.zoom(limit(pinch.far / next.far, 0.8, 1.25), ...spot(next.x, next.y));
    city.orbit(Math.atan2(Math.sin(turn), Math.cos(turn)), 0);
    city.pan((next.x - pinch.x) / high, (next.y - pinch.y) / high);
  }
  pinch = next;
}
function touch() {
  canvas.addEventListener('pointerdown', e => {
    canvas.setPointerCapture(e.pointerId);
    fingers.set(e.pointerId, [e.clientX, e.clientY]);
    [moved, pinch] = [0, null];
    city.hold(true);
    controls.quiet(1600);
  });
  canvas.addEventListener('pointermove', e => {
    const p = fingers.get(e.pointerId);
    if (!p) return;
    const dx = e.clientX - p[0], dy = e.clientY - p[1];
    moved += Math.abs(dx) + Math.abs(dy);
    [p[0], p[1]] = [e.clientX, e.clientY];
    if (fingers.size > 1) twoFingers();
    else if (moved > 5) {
      if (e.buttons & 2 || e.shiftKey || e.ctrlKey) city.pan(dx / canvas.clientHeight, dy / canvas.clientHeight);
      else city.orbit(-dx * 0.0045, dy * 0.0036);
    }
  });
  const up = e => {
    if (fingers.delete(e.pointerId) && e.type === 'pointerup' && moved < 6 && !fingers.size) {
      if (city.pick(...spot(e.clientX, e.clientY))) ping(e.clientX, e.clientY);
      controls.tapped();
    }
    pinch = null;
    city.hold(fingers.size > 0);
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('contextmenu', e => e.preventDefault());
  canvas.addEventListener('dblclick', e => city.visit(...spot(e.clientX, e.clientY)));
  canvas.addEventListener('wheel', e => {
    e.preventDefault();
    city.zoom(Math.exp(limit(e.deltaY, -120, 120) * (e.ctrlKey ? 0.008 : 0.0014)), ...spot(e.clientX, e.clientY));
  }, { passive: false });

  // ahead, right, turn, back, up, fast
  const ways = {
    w: [1, 0, 0, 0, 0, 0], arrowup: [1, 0, 0, 0, 0, 0], s: [-1, 0, 0, 0, 0, 0], arrowdown: [-1, 0, 0, 0, 0, 0],
    d: [0, 1, 0, 0, 0, 0], a: [0, -1, 0, 0, 0, 0], arrowright: [0, 0, 1, 0, 0, 0], arrowleft: [0, 0, -1, 0, 0, 0],
    '-': [0, 0, 0, 1, 0, 0], '+': [0, 0, 0, -1, 0, 0], '=': [0, 0, 0, -1, 0, 0],
    e: [0, 0, 0, 0, 1, 0], q: [0, 0, 0, 0, -1, 0], shift: [0, 0, 0, 0, 0, 1],
  };
  // by key, not by what it types: that may differ when it is let go
  const held = new Map();
  const steer = () => city.steer(...[0, 1, 2, 3, 4, 5].map(i => limit([...held.values()].reduce((sum, way) => sum + way[i], 0), -1, 1)));
  addEventListener('keydown', e => {
    const way = ways[e.key.toLowerCase()];
    if (!way || e.metaKey || e.ctrlKey || e.altKey || e.target.matches?.('input') && e.code.startsWith('Arrow')) return;
    held.set(e.code, way);
    steer();
    e.preventDefault();
  });
  addEventListener('keyup', e => {
    if (held.delete(e.code)) steer();
  });
  addEventListener('blur', () => {
    held.clear();
    steer();
  });
  // on a phone, two buttons lift and lower for as long as they are held
  for (const [button, way] of [[controls.up, ways.e], [controls.down, ways.q]]) {
    button.addEventListener('pointerdown', () => {
      held.set(button, way);
      steer();
    });
    for (const end of ['pointerup', 'pointercancel', 'pointerleave']) button.addEventListener(end, () => { if (held.delete(button)) steer(); });
  }
}

/* ───────── begin ───────── */

async function begin() {
  if (!await navigator.gpu?.requestAdapter()) {
    return fail('This city is drawn with WebGPU, which this browser or its graphics card does not offer. A current Chrome, Edge or Safari usually does.');
  }
  say('Unpacking the city', 0.03);
  const [{ default: init, Table }, about] = await Promise.all([import('./web.js'), fetch('scene.json').then(r => r.json())]);
  await init();
  [canvas.width, canvas.height] = size();
  const table = await Table.open(canvas);
  say('Laying out streets and raising buildings', 0.15);
  await breath();
  const [place, seed] = wanted.place ? [wanted.place, wanted.seed ?? FIRST] : linked() ?? ['river', wanted.seed ?? FIRST];
  const look = wanted.mode ?? 0;
  city = table.build(place, seed, wanted.light ?? 'day', look, phone, calm);
  document.body.dataset.look = look;
  describe();
  say('Shaping the clouds', 0.5);
  for (let share = 0; share < 1;) {
    share = city.load();
    say('Shaping the clouds', 0.5 + share * 0.45);
    await city.settled();
    await breath();
  }
  listen(about);
  touch();
  city.frame(0.016);
  await city.settled();
  if (city.lost() || city.refused()) throw new Error('the graphics driver turned something down');
  say('Ready', 1);
  document.body.classList.add('ready');
  globalThis.tabletop = city;
  if (wanted.still) {
    setInterval(() => controls.look(performance.now()), 150);
    return;
  }
  controls.say(touchy ? 'Drag to turn the city, pinch to come closer, move it with two fingers. Tap to see it sharp there and without the controls, twice to fly in.'
    : 'Drag to turn the city, scroll to come closer, drag with the right button to move it. Click to see it sharp there and without the controls, twice to fly in.', 14000);
  requestAnimationFrame(frame);
}
begin().catch(e => {
  console.error(e);
  fail('The city could not be built on this device. The browser console has the details.');
});
