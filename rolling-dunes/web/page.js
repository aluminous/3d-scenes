// What the visitor sees around the canvas and does with it. The scene itself is in Rust.
import init, {Dunes} from './web.js';
import {hands, RATES, RESOLUTIONS} from './hands.js';

const $ = id => document.getElementById(id);
const canvas = $('c');
const calm = matchMedia('(prefers-reduced-motion:reduce)').matches;
const touchy = matchMedia('(pointer:coarse)').matches;
const small = Math.min(screen.width, screen.height) < 700;
const limit = (x, a, b) => Math.min(b, Math.max(a, x));

// For tests: a script that runs before this one can set window.__OPT = {manual: true, place, hour, dpr, fine, upscale, land, sand}.
// With `manual` the page stands still. It hands over the scene as window.__dunes.
const wanted = window.__OPT ?? {};
/** Nobody sees more pixels than this to one of the page. */
const SHARP = wanted.dpr ?? (small ? 3 : 2);

/** What is kept for the next visit. */
const keep = {
  get(k, other) { try { return JSON.parse(localStorage.getItem('dunes.' + k)) ?? other; } catch { return other; } },
  set(k, v) { try { localStorage.setItem('dunes.' + k, JSON.stringify(v)); } catch { /* then without */ } },
};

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

let size = '';
function resize() {
  const own = devicePixelRatio || 1;
  let [w, h] = [canvas.clientWidth, canvas.clientHeight].map(n => Math.max(1, Math.round(n*own)));
  if (exact && Math.hypot(exact[0] - w, exact[1] - h) < 3) [w, h] = exact;
  if (size === `${w} ${h} ${own}`) return;
  size = `${w} ${h} ${own}`;
  dunes.resize(w, h, Math.min(1, SHARP/own));
}

/* ───────── what changes with time ───────── */

/** What the visitor asked for, and what is shown, which follows a little behind. */
const want = {hour: 17, wind: .5, dust: .25, photo: 1};
const is = {...want};
let place = 1, passes = false, still = false, telling;
/** The number of the endless flight. */
const FLIGHT = 9;

function follow(dt) {
  if (passes && !still) {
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

function frame(now) {
  if (dunes.lost()) {
    reopen();
    return;
  }
  const ms = document.hidden ? undefined : dunes.due(now);
  // the screen may show more pictures than are asked for
  if (ms !== undefined) {
    const dt = limit(ms/1000, 0, .1);
    try {
      resize();
      hand.look();
      follow(dt);
      dunes.draw(dt);
      watch();
    } catch (e) {
      // better a word than a black picture
      console.error(e);
      fail('Something went wrong, and the picture stopped.', true);
      return;
    }
    growing();
    tell(now);
  }
  requestAnimationFrame(frame);
}

/** Some drivers get their shaders ready only when these are first used. After that a picture tells how quick the graphics card is. */
async function begin() {
  let begun;
  for (let i = 0; i < 3; i++) {
    begun = performance.now();
    dunes.draw(0);
    await dunes.settled();
  }
  dunes.begin(performance.now() - begun);
}

// out of sight no frames are asked for: that gap says nothing about how quick we are
document.addEventListener('visibilitychange', () => {
  told.time = 0;
  dunes?.rest();
});

/** How often the graphics device was lost soon after it had come, and when it last came. */
const losses = {soon: 0, came: 0};

/** The browser has taken the graphics device away, as phones do at times. Asks for another one and goes on. */
async function reopen() {
  try {
    losses.soon = performance.now() - losses.came < 20000 ? losses.soon + 1 : 1;
    if (losses.soon > 3) throw new Error('lost again and again');
    const old = dunes;
    // takes every call and does nothing
    [dunes, here] = [new Proxy({}, {get: () => () => {}, set: () => true}), false];
    old.free();
    const next = await Dunes.open(canvas, wanted.fine ?? .5, place, calm);
    [dunes, here, size] = [next, true, ''];
    if (window.__OPT) window.__dunes = dunes;
    hand.size();
    if (land || sand) dunes.make(land, sand);
    dunes.film(moves);
    dunes.upscale(picture.gsr);
    dunes.set_resolution(picture.resolution);
    dunes.set_rate(picture.rate);
    if (still) dunes.pause();
    resize();
    follow(0);
    await begin();
    losses.came = performance.now();
    requestAnimationFrame(frame);
  } catch (e) {
    console.error(e);
    fail('The graphics driver stopped.', true);
  }
}

/** How many pixels there are, and of how many the land is made. */
function drawn() {
  const [w, h, wide, high] = dunes.drawn();
  return `${wide}\u00a0×\u00a0${high}` + (w < wide ? ` from ${w}\u00a0×\u00a0${h}` : '');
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
    : `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${drawn()}`;
}

/* ───────── what the visitor does ───────── */

let greeted = false;
/** Whether there is a scene that can hear of it. */
let here = false;

// What fingers, mouse, keys and game controllers mean is the same for every scene (`controls`). Here is what else keys do.
const hand = hands({
  canvas,
  scene: () => here ? dunes : null,
  stick: $('stick'),
  digit: n => go(n - 1),
  used() {
    if (greeted) return;
    greeted = true;
    clearTimeout(telling);
    telling = setTimeout(quiet, 1600);
  },
  keys: {
    Digit0: () => go(9), Numpad0: () => go(9),
    Space() {
      still = dunes.pause();
      if (still) advise('Everything stands still. Space lets it go on.', 6000);
      else quiet();
    },
    KeyH: () => document.body.classList.toggle('bare'),
    KeyT: () => film(moves === 2 ? 0 : 2),
    KeyF: () => $('full').click(),
  },
});

// after a mouse has used a control the keys go back to walking, or Space would press it again
addEventListener('click', e => {
  if (e.pointerType !== 'touch' && (e.detail && e.target.closest?.('button') || e.target.type === 'range')) canvas.focus({preventScroll: true});
});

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

/** A hand may have stopped the film or brought the controls back, or a tour has gone on. */
function watch() {
  if (dunes.tapped()) document.body.classList.remove('bare');
  if (moves && !dunes.filming()) film(0);
  if (dunes.place() !== place) arrive(dunes.place());
}

/** The number of the land, 0 is the one that the scene came with; and how much sand lies there: 0 hides all ground, 1 and 2 less. */
let land = 0;
let sand = 0;
let grows = false;

/** Lets the wind make a land out of a number. The same number gives the same land again. */
function make(number, much) {
  [land, sand] = [number, much];
  dunes.make(land, sand);
  $('first').hidden = !land;
  [...$('sand').children].forEach((b, i) => { b.setAttribute('aria-pressed', i === sand); });
  // a link to it
  try {
    const url = new URL(location.href);
    for (const [k, v] of Object.entries({land, sand})) {
      if (v) url.searchParams.set(k, v);
      else url.searchParams.delete(k);
    }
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
  $('making').textContent = `The wind ${land ? `shapes land ${land}` : 'blows the ground bare'}: ${Math.floor(share*100)}\u00a0%`;
  return grows = true;
}

/** Says something under the picture for a while, in milliseconds. */
function advise(text, long) {
  $('hint').textContent = text;
  $('hint').style.opacity = 1;
  clearTimeout(telling);
  telling = setTimeout(quiet, long);
}
const quiet = () => { $('hint').style.opacity = 0; };

function arrive(to) {
  if (to !== place && !passes) {
    want.hour = is.hour = Dunes.hours()[to];
    $('hour').value = want.hour;
  }
  if (to !== place && to === FLIGHT) {
    advise(touchy ? 'Tap twice to go on to the next flight. The left thumb sets the pace.'
      : 'Press “Endless flight” again to go on to the next flight. W and S set the pace.', 9000);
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
    ? 'Drag to look around, and spread two fingers to come closer. Push in the lower left to walk. Tap twice on the sand to go there.'
    : 'Drag to look around, scroll to come closer. W A S D walk, E and Q go up and down. Click twice on the sand to go there.', 14000);
  hand.size();
  hand.lift($('up'), $('down'));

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
    $('lift').hidden = !(touchy && hidden);
    $('toggle').setAttribute('aria-expanded', !hidden);
  };
  $('toggle').onclick = () => fold(!$('panel').hidden);
  $('again').onclick = () => location.reload();
  fold(innerWidth <= 760 || innerHeight <= 480);
  const root = document.documentElement;
  $('full').hidden = !root.requestFullscreen;
  // not every frame that a page is in allows it
  $('full').onclick = () => (document.fullscreenElement ? document.exitFullscreen() : root.requestFullscreen?.())?.catch(() => {});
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
  $('anew').onclick = () => make(1 + Math.floor(Math.random()*9999), sand);
  $('first').onclick = () => make(0, sand);
  [...$('sand').children].forEach((b, i) => { b.onclick = () => make(land, i); });
  $('photo').onclick = () => look(1);
  $('true').onclick = () => look(0);
  const upscale = on => {
    dunes.upscale(picture.gsr = on);
    keep.set('gsr', on);
    $('gsr').setAttribute('aria-pressed', on);
    $('plain').setAttribute('aria-pressed', !on);
  };
  $('plain').onclick = () => upscale(false);
  $('gsr').onclick = () => upscale(true);
  upscale(picture.gsr);
  choice('resolution', RESOLUTIONS, share => dunes.set_resolution(share));
  choice('rate', RATES, fps => dunes.set_rate(fps));
}

/** How the picture is drawn: whether the land is drawn with fewer pixels, and GSR 2 makes a larger picture of them. */
const picture = {gsr: !!(wanted.upscale ?? keep.get('gsr', false)), resolution: keep.get('resolution', 0), rate: keep.get('rate', 60)};

/** Fills a row of the panel with buttons, one of them pressed. */
function choice(id, list, use) {
  if (!list.some(([value]) => value === picture[id])) picture[id] = list[id === 'rate' ? 1 : 0][0];
  const buttons = list.map(([value, name]) => {
    const b = document.createElement('button');
    b.textContent = name;
    b.onclick = () => {
      keep.set(id, picture[id] = value);
      buttons.forEach(o => o.setAttribute('aria-pressed', o === b));
      use(value);
    };
    b.setAttribute('aria-pressed', value === picture[id]);
    return b;
  });
  $(id).replaceChildren(...buttons);
  use(picture[id]);
}

/* ───────── start ───────── */

async function start() {
  const [card] = await Promise.all([navigator.gpu?.requestAdapter(), init()]);
  if (!card) {
    fail('This page needs WebGPU, which this browser or its graphics driver does not offer.');
    return;
  }
  await breath();
  place = limit(wanted.place ?? 1, 0, Dunes.places().length - 1);
  want.hour = is.hour = wanted.hour ?? Dunes.hours()[place];
  dunes = await Dunes.open(canvas, wanted.fine ?? .5, place, calm);
  here = true;
  if (window.__OPT) window.__dunes = dunes;
  resize();
  wire();
  $('hour').value = want.hour;
  mark();
  write();
  const [number, much] = ['land', 'sand'].map(k => wanted[k] ?? +new URLSearchParams(location.search).get(k));
  if (number > 0 && number < 1e6 || much > 0) make(limit(Math.floor(number) || 0, 0, 1e6), limit(Math.round(much) || 0, 0, 2));
  if (wanted.manual) {
    cover.remove();
    follow(1);
    return;
  }
  follow(0);
  await begin();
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
