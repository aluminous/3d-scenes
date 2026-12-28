// The page around the city: its controls, and the workers that build the city.
import init, { City, build, folk } from './web.js';
import { Sound } from './sound.js';
import { hands } from './hands.js';
import { panel } from './panel.js';

const $ = id => document.getElementById(id);
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const phone = matchMedia('(pointer: coarse)').matches;
const test = globalThis.__test || {};
const wait = ms => new Promise(done => setTimeout(done, ms));

const canvas = $('view');
/** @type {City} */
let city;

// ---------------------------------------------------------------- the city arrives in stretches

const asked = new Set();
const arrived = [];
let workers = [];
let met; // resolves when the people are there
const name = (far, i) => (far ? 'far ' : 'near ') + i;

function hire(module) {
  const people = Promise.withResolvers?.() ?? later();
  met = people.promise;
  let there = false;
  const meet = bytes => {
    if (!there) people.resolve(bytes());
    there = true;
  };
  try {
    for (let k = 0; k < 2; k++) {
      const worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
      worker.jobs = 0;
      worker.onmessage = ({ data }) => {
        worker.jobs--;
        if (data.folk) meet(() => data.bytes);
        else arrived.push(data);
      };
      // without workers, everything is built here
      worker.onerror = () => {
        workers = [];
        asked.clear();
        meet(folk);
      };
      worker.postMessage({ module });
      workers.push(worker);
    }
    send({ folk: true });
  } catch {
    workers = [];
    meet(folk);
  }
}

function later() {
  const it = {};
  it.promise = new Promise((resolve, reject) => Object.assign(it, { resolve, reject }));
  return it;
}

function send(job) {
  const free = workers.reduce((a, b) => (b.jobs < a.jobs ? b : a));
  free.jobs++;
  free.postMessage(job);
}

// Takes in what has arrived, a few stretches at most, and asks for what is missing. Returns how many are.
function stream(most) {
  while (arrived.length && most-- > 0) {
    const { far, i, bytes } = arrived.shift();
    asked.delete(name(far, i));
    city.add(far, i, bytes);
  }
  const missing = city.missing();
  for (let k = 0; k < missing.length && asked.size < 8; k += 2) {
    const [far, i] = [missing[k] === 1, missing[k + 1]];
    if (asked.has(name(far, i))) continue;
    if (!workers.length) {
      city.add(far, i, build(far, i));
      break;
    }
    asked.add(name(far, i));
    send({ far, i });
  }
  return missing.length / 2;
}

// ---------------------------------------------------------------- the picture

let frames = 0;
let drawn = '';

function size() {
  const dense = Math.min(devicePixelRatio || 1, 2);
  const width = Math.max(1, Math.round(innerWidth * dense));
  const height = Math.max(1, Math.round(innerHeight * dense));
  const now = [width, height].join();
  if (now === drawn) return;
  drawn = now;
  if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
  city.resize(width, height);
}

function loop(now) {
  if (city.lost()) {
    $('load').className = '';
    say('The graphics driver reset. Reload the page to carry on.');
    return;
  }
  requestAnimationFrame(loop);
  if (document.hidden) return;
  const ms = city.due(now);
  if (ms === undefined) return; // not every picture of the screen gets a frame
  size();
  stream(1);
  by_hand.look();
  city.frame(Math.min(0.05, ms / 1000));
  controls.look(now);
  if (sounding) listen();
  if (++frames % 12 === 0) report();
}

// ---------------------------------------------------------------- sound

let sound = null;
let sounding = false;

function listen() {
  const [rain, snow, wind, wet, speed, day] = city.heard();
  sound.update({ rain, snow, wind, wet }, speed, performance.now() / 1000, { day, place: city.heard_at() });
  const thunder = city.thunder();
  if (thunder) sound.thunder(thunder);
}

// ---------------------------------------------------------------- controls

let by_hand; // fingers, mouse, keys and game controllers
let controls; // the panel, once there is a city
let ready = false; // the city can be seen
const usually = [0.2, 0.45]; // the speeds in the air and on foot to go back to after a stop
const say = text => { $('say').textContent = text; };
const keep = { // what somebody chooses is kept for the next visit
  get(id, other) { try { return JSON.parse(localStorage.getItem('brutalist-city.' + id)) ?? other; } catch { return other; } },
  set(id, value) { try { localStorage.setItem('brutalist-city.' + id, JSON.stringify(value)); } catch { /* then it lasts until the page is closed */ } },
};

function report() {
  $('place').textContent = city.place;
  $('dist').textContent = (city.along / 1000).toFixed(1) + ' km';
}

// Somewhere else, behind a dark curtain that stays closed until all of the place is there
async function go(move) {
  const curtain = $('cut');
  curtain.className = 'on';
  await wait(calm ? 0 : 380);
  move();
  report();
  const start = performance.now();
  while (stream(9) && performance.now() - start < 4000) await wait(8);
  city.show_all();
  city.rest();
  curtain.className = '';
}

/** The city as the controls see it: with sound, which is the page's own, and a curtain before whatever takes a while. */
const face = {
  control: id => (id === 'sound' ? Number(sounding) : city.control(id)),
  set_control(id, value) {
    if (id === 'sound') return listen_or_not(value > 0.5);
    const far = id === 'place' || ['way', 'quality'].includes(id) && city.control(id) !== value;
    if (far && ready) go(() => city.set_control(id, value));
    else city.set_control(id, value);
  },
  act() {},
  news: () => city.news(),
};

function listen_or_not(on) {
  if (on === sounding) return;
  try {
    sound ||= new Sound();
    sounding = on;
    sound.on(on);
  } catch {
    sounding = false;
    controls.say('Sound is not available here', 6000);
  }
}

function play() {
  const way = city.control('way'), speed = city.control('travel');
  if (speed) usually[way] = speed;
  city.set_control('travel', speed ? 0 : usually[way]);
}

function furnish(about) {
  controls = panel({ about, scene: () => face, canvas, keep });
  // the rest is as the city has it: with less motion, nothing moves by itself
  controls.restore(['place', 'way', 'travel', 'hour', 'passes', 'weather', 'sound']);
}

function take_hands(about) {
  const digit = n => { if (n <= about.live[0].choices.length) face.set_control('place', n - 1); };
  const keys = {
    Space: play,
    KeyH: () => controls.toggle(),
    KeyM: () => face.set_control('sound', sounding ? 0 : 1),
    KeyF: () => controls.fill(),
  };
  by_hand = hands({
    canvas, scene: () => city, keys, digit, stick: $('stick'), used: () => controls.quiet(1600), tap: () => controls.tapped(),
  });
  by_hand.size();
  canvas.setAttribute('aria-label', 'A flight or a stroll through a brutalist city. Drag to look around, scroll to zoom, '
    + 'W and S for the pace, A and D to step aside.');
  document.addEventListener('visibilitychange', () => city.rest());
  controls.say(phone ? 'Drag to look around, pinch to zoom. The left thumb goes up and down for the pace.'
    : 'Drag to look around, scroll to zoom. W and S for the pace, A and D to step aside, Shift to hurry, Space to stop. H hides the controls.', 9000);
  report();
}

// ---------------------------------------------------------------- the beginning

// When a new version of the page takes over while it is open, it goes on from the same place. This is what
// the page keeps for that.
const hot = globalThis.claude?.hot;
const kinds = ['clear', 'haze', 'overcast', 'rain', 'storm', 'fog', 'snow'];
const save = () => (
  { d: city.along, time: city.hour, kind: kinds[city.weather], auto: city.weather_changes, flow: city.hour_runs }
);

function resume({ d, time, kind, auto, flow }) {
  city.along = d;
  city.hour = time;
  city.hour_runs = flow;
  city.jump_to_weather(Math.max(0, kinds.indexOf(kind)), auto);
}

/** Instead of the city. */
function refuse(why) {
  say(why);
  $('track').hidden = true;
}

const bar = part => { $('bar').style.width = part * 100 + '%'; };

async function open() {
  const url = new URL('./web_bg.wasm', import.meta.url);
  const compile = async () => WebAssembly.compile(await (await fetch(url)).arrayBuffer());
  const about = await (await fetch(new URL('./scene.json', import.meta.url))).json();
  const module = await WebAssembly.compileStreaming(fetch(url)).catch(compile);
  await init({ module_or_path: module });
  bar(0.15);
  hire(module);
  city = await City.open(canvas, phone, calm);
  size();
  await city.settled();
  furnish(about); // before the street fills: how much there is of it depends on the detail
  bar(0.45);
  return about;
}

async function start(saved) {
  if (!await navigator.gpu?.requestAdapter()) {
    refuse('This city is drawn with WebGPU, which this browser or its graphics card does not offer. A current Chrome, Edge or Safari usually does.');
    return;
  }
  let about;
  try {
    about = await open();
    if (saved?.d) resume(saved);
  } catch (e) {
    console.error(e);
    for (const worker of workers) worker.terminate();
    refuse('The city could not be built on this device. The browser console has the details.');
    return;
  }
  hot?.snapshot?.(save);
  say('Pouring concrete');
  let here = false;
  met.then(bytes => {
    city.add_folk(bytes);
    here = true;
  });
  const all = stream(0);
  for (let left = all; left > 0; left = stream(3)) {
    bar(0.45 + 0.55 * (1 - left / all));
    await wait(8);
  }
  for (let i = 0; i < 160 && !here; i++) await wait(25);
  city.show_all();
  // some drivers get their shaders ready only when they are first used, which takes seconds
  let began = 0;
  for (let i = 0; i < 3; i++) {
    began = performance.now();
    city.frame(0);
    await city.settled();
  }
  city.begin(performance.now() - began);
  ready = true;
  take_hands(about);
  if (!test.on) requestAnimationFrame(loop);
  $('load').className = 'gone';
  globalThis.__city = { city, stream, size, face };
  globalThis.__ready = true;
}

if (hot?.ready) hot.ready(start);
else start(hot?.data);
