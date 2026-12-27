// The page around the city: its controls, its clock, and the workers that build the city.
import init, { City, build, folk } from './web.js';
import { Sound } from './webgl/audio.js';
import { hands, RATES, RESOLUTIONS } from './hands.js';

const $ = id => document.getElementById(id);
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const phone = matchMedia('(pointer: coarse)').matches;
const test = globalThis.__test || {};
const wait = ms => new Promise(done => setTimeout(done, ms));

let canvas = $('view');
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
  if (city.pace !== pace) paint(); // keys and sticks change it, too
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

let setting = false; // the hour is being dragged
let by_hand; // fingers, mouse, keys and game controllers
let pace; // the one that is shown
const usually = { air: 12, foot: 1.35 }; // the pace to go back to after a stop
let quiet = 0;
const say = text => { $('say').textContent = text; };

function clock(hour) {
  const minutes = Math.floor(hour * 12 + 0.02) * 5;
  return [Math.floor(minutes / 60), minutes % 60].map(v => String(v).padStart(2, '0')).join(':');
}

function report() {
  $('place').textContent = city.place;
  $('dist').textContent = (city.along / 1000).toFixed(1) + ' km';
  $('clock').textContent = clock(city.hour);
  if (!setting) $('time').value = city.hour;
  $('time').setAttribute('aria-valuetext', clock(city.hour));
}

function paint() {
  const weather = city.weather_changes ? 'auto' : String(city.weather);
  for (const b of document.querySelectorAll('#weather button')) b.setAttribute('aria-pressed', b.dataset.k === weather);
  const walks = city.on_foot;
  pace = city.pace;
  $('flow').setAttribute('aria-pressed', city.hour_runs);
  $('play').textContent = pace ? 'Stop' : walks ? 'Go' : 'Fly';
  $('walk').setAttribute('aria-pressed', walks);
  $('sound').setAttribute('aria-pressed', sounding);
  Object.assign($('speed'), { max: walks ? 3 : 60, step: walks ? 0.05 : 1, value: pace });
}

// Somewhere else, behind a dark curtain that stays closed until all of the place is there
async function go(move) {
  const curtain = $('cut');
  curtain.className = 'on';
  await wait(calm ? 0 : 380);
  move();
  paint();
  report();
  const start = performance.now();
  while (stream(9) && performance.now() - start < 4000) await wait(8);
  city.show_all();
  city.rest();
  curtain.className = '';
}

function play() {
  const way = city.on_foot ? 'foot' : 'air';
  if (city.pace) {
    usually[way] = city.pace;
    city.pace = 0;
  } else city.pace = usually[way];
  paint();
}

// How the picture is drawn. What somebody chooses is kept for the next visit.
const picture = { detail: 3, resolution: 0, rate: 60 };
const DETAILS = [[3, 'Auto'], [0, 'Low'], [1, 'Medium'], [2, 'High']];
const CHOICES = { detail: ['Detail', DETAILS], resolution: ['Resolution', RESOLUTIONS], rate: ['Frames a second', RATES] };
const SHELF = 'brutalist-city.picture';

function recall() {
  try {
    const kept = JSON.parse(localStorage.getItem(SHELF)) ?? {};
    for (const what in picture) if (CHOICES[what][1].some(([value]) => value === kept[what])) picture[what] = kept[what];
  } catch { /* nothing is kept here */ }
  if (picture.detail !== 3) city.set_detail(picture.detail);
  city.set_resolution(picture.resolution);
  city.set_rate(picture.rate);
}

function choose(what, value) {
  if (picture[what] === value) return;
  picture[what] = value;
  if (what === 'detail') go(() => city.set_detail(value)); // the street fills anew
  else city['set_' + what](value);
  try {
    localStorage.setItem(SHELF, JSON.stringify(picture));
  } catch { /* then it lasts until the page is closed */ }
}

function choices() {
  const box = $('choices');
  const row = ([what, [title, all]]) => `<div class="row" role="group" aria-label="${title}" data-what="${what}"><span>${title}</span>`
    + all.map(([value, text]) => `<button type="button" data-value="${value}">${text}</button>`).join('') + '</div>';
  const hint = phone ? 'Drag to look around, pinch to zoom. The left thumb goes up and down for the pace.'
    : 'Drag to look around, scroll to zoom. W and S for the pace, A and D to step aside, Shift to hurry, Space to stop.';
  box.innerHTML = Object.entries(CHOICES).map(row).join('') + `<p>${hint}</p>`;
  const show = () => {
    for (const b of box.querySelectorAll('button')) {
      b.setAttribute('aria-pressed', picture[b.parentElement.dataset.what] === +b.dataset.value);
    }
  };
  box.onclick = ({ target }) => {
    if (!target.dataset.value) return;
    choose(target.parentElement.dataset.what, +target.dataset.value);
    show();
  };
  show();
  $('picture').hidden = false;
  $('picture').onclick = () => {
    box.hidden = !box.hidden;
    $('picture').setAttribute('aria-expanded', !box.hidden);
  };
}

function wake() {
  document.body.classList.remove('quiet');
  clearTimeout(quiet);
  quiet = setTimeout(() => {
    const busy = document.activeElement?.matches?.('#panel :focus-visible') || setting;
    if (!busy) document.body.classList.add('quiet');
  }, 4500);
}

function controls() {
  const stops = City.stops();
  const kinds = [['auto', 'Changing'], ...City.weathers().map((w, i) => [i, w])];
  $('weather').innerHTML = kinds.map(([k, w]) => `<button type="button" data-k="${k}">${w}</button>`).join('');
  $('weather').onclick = ({ target: { dataset: { k } } }) => {
    if (!k) return;
    if (k === 'auto') city.let_weather_change();
    else city.weather = +k;
    paint();
  };
  $('time').oninput = e => {
    setting = true;
    city.hour_runs = false;
    city.hour = +e.target.value;
    report();
  };
  $('time').onchange = () => {
    setting = false;
    paint();
  };
  $('flow').onclick = () => {
    city.hour_runs = !city.hour_runs;
    paint();
  };
  $('speed').oninput = e => {
    city.pace = +e.target.value;
    paint();
  };
  $('play').onclick = play;
  $('walk').onclick = () => go(() => city.walk(!city.on_foot));
  $('views').onclick = e => {
    const stop = stops.indexOf(e.target.dataset.v);
    if (stop >= 0) go(() => city.visit(stop));
  };
  choices();
  $('sound').onclick = () => {
    try {
      sound ||= new Sound();
      sounding = !sounding;
      sound.on(sounding);
    } catch {
      sounding = false;
    }
    paint();
  };
  $('hide').onclick = () => {
    document.body.classList.add('bare');
    document.activeElement.blur();
  };

  const digit = n => { if (stops[n - 1]) go(() => city.visit(n - 1)); };
  const keys = {
    Space: play,
    KeyH: () => document.body.classList.toggle('bare'),
    KeyM: () => $('sound').click(),
    KeyF: () => {
      const going = document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen?.();
      going?.catch(() => {}); // not every frame that a page is in allows it
    },
  };
  by_hand = hands({ canvas, scene: () => city, keys, digit, stick: $('stick') });
  by_hand.size();
  canvas.setAttribute('aria-label', 'A flight or a stroll through a brutalist city. Drag to look around, scroll to zoom, '
    + 'W and S for the pace, A and D to step aside.');
  addEventListener('keydown', wake);
  document.addEventListener('visibilitychange', () => city.rest());
  for (const event of ['pointermove', 'pointerdown']) {
    addEventListener(event, () => {
      document.body.classList.remove('bare');
      wake();
    });
  }
  paint();
  report();
  wake();
}

// ---------------------------------------------------------------- the beginning

// When a new version of the page takes over while it is open, it goes on from the same place. This is what both versions of
// the page keep for that, the one in webgl/ too.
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

const bar = part => { $('bar').style.width = part * 100 + '%'; };

async function open() {
  if (!navigator.gpu) throw new Error('no WebGPU');
  const url = new URL('./web_bg.wasm', import.meta.url);
  const compile = async () => WebAssembly.compile(await (await fetch(url)).arrayBuffer());
  const module = await WebAssembly.compileStreaming(fetch(url)).catch(compile);
  await init({ module_or_path: module });
  bar(0.15);
  hire(module);
  city = await City.open(canvas, phone, calm);
  recall();
  size();
  await city.settled();
  bar(0.45);
}

async function start(saved) {
  try {
    await open();
    if (saved?.d) resume(saved);
  } catch (e) {
    // the page as it was before, for browsers without WebGPU. A canvas can only be used in one way, so that needs another one
    console.warn(e);
    for (const worker of workers) worker.terminate();
    canvas.replaceWith(canvas = canvas.cloneNode());
    await import('./webgl/main.js');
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
  controls();
  if (!test.on) requestAnimationFrame(loop);
  $('load').className = 'gone';
  globalThis.__city = { city, stream, size };
  globalThis.__ready = true;
}

if (hot?.ready) hot.ready(start);
else start(hot?.data);
