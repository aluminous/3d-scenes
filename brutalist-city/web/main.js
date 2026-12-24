// The page around the city: its controls, its clock, and the workers that build the city.
import init, { City, build, folk } from './web.js';
import { Sound } from './webgl/audio.js';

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

let share = 1; // pixels drawn to each one of the screen, along an edge
let usual = 16; // milliseconds between frames
let since = 0; // milliseconds since that share was last changed
let patience = 15_000; // how long it has to run smoothly before more pixels are tried
let tried = false; // whether the last change was such a try
let before = 0;
let frames = 0;
let drawn = '';

function size() {
  const dense = Math.min(devicePixelRatio || 1, 2);
  const width = Math.max(1, Math.round(innerWidth * dense));
  const height = Math.max(1, Math.round(innerHeight * dense));
  // earlier frames fill the rest, so that it looks as sharp as if each one had been drawn
  const most = Math.min(1, Math.sqrt((phone ? 0.8e6 : 1.6e6) / (width * height))) * share;
  const now = [width, height, most].join();
  if (now === drawn) return;
  drawn = now;
  if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
  city.resize(width, height, most);
}

// Draws fewer pixels when it gets too slow. When there is time again it tries more, and after a try that failed it waits longer.
function adapt(ms) {
  if (ms >= 250) return;
  usual += (ms - usual) * 0.06;
  since += ms;
  if (since < 1800) return;
  if (usual > 25 && share > 0.5) {
    share = Math.max(0.5, share * 0.85);
    if (tried) patience *= 2;
    tried = false;
    since = 0;
    usual = 18;
  } else if (usual < 20.5 && share < 1 && since > patience) {
    share = Math.min(1, share / 0.85);
    tried = true;
    since = 0;
  }
}

function loop(now) {
  if (city.lost()) {
    $('load').className = '';
    say('The graphics driver reset. Reload the page to carry on.');
    return;
  }
  requestAnimationFrame(loop);
  const ms = before ? now - before : 16;
  if (ms < 9.5) return; // a screen that shows more than 100 pictures a second gets every second or third: it saves power
  before = now;
  if (document.hidden) return;
  adapt(ms);
  size();
  stream(1);
  city.frame(Math.min(0.05, ms / 1000));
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
let hand = null; // where the pointer holds the view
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
  const [walks, pace] = [city.on_foot, city.pace];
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

  const hold = at => {
    hand = at;
    city.held = !!at;
  };
  canvas.onpointerdown = e => {
    hold([e.clientX, e.clientY]);
    canvas.setPointerCapture(e.pointerId);
  };
  canvas.onpointerup = canvas.onpointercancel = () => hold(null);
  canvas.onpointermove = e => {
    if (!hand) return;
    const k = 2.4 / innerHeight;
    city.glance((e.clientX - hand[0]) * k, (e.clientY - hand[1]) * k);
    hold([e.clientX, e.clientY]);
  };
  canvas.addEventListener('wheel', e => {
    e.preventDefault();
    city.pace -= e.deltaY * (city.on_foot ? 0.001 : 0.02);
    paint();
  }, { passive: false });
  addEventListener('keydown', e => {
    wake();
    if (e.target.matches('input,button') && e.key !== 'h') return;
    const turn = { ArrowLeft: [0.12, 0], ArrowRight: [-0.12, 0], ArrowUp: [0, 0.1], ArrowDown: [0, -0.1] }[e.key];
    if (e.key === ' ') {
      e.preventDefault();
      play();
    } else if (e.key === 'h') document.body.classList.toggle('bare');
    else if (turn) city.glance(...turn);
    else if (stops[+e.key - 1]) go(() => city.visit(+e.key - 1));
  });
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
  for (let i = 0; i < 2; i++) {
    city.frame(0);
    await city.settled();
  }
  controls();
  if (!test.on) requestAnimationFrame(loop);
  $('load').className = 'gone';
  globalThis.__city = { city, stream, size };
  globalThis.__ready = true;
}

if (hot?.ready) hot.ready(start);
else start(hot?.data);
