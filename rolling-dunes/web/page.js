// What the visitor sees around the canvas and does with it. The scene itself is in Rust.
import init, {Dunes} from './web.js';
import {hands} from './hands.js';
import {panel} from './panel.js';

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
      dunes.draw(dt);
      if (dunes.tapped()) controls.tapped();
      controls.look(now);
      link();
    } catch (e) {
      // better a word than a black picture
      console.error(e);
      fail('Something went wrong, and the picture stopped.', true);
      return;
    }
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
    dunes.set_control('land', land);
    const own = day;
    controls.restore(['place']);
    // whoever sets the hour, as this has just done, fixes it
    if (own !== undefined) dunes.set_control('day', own);
    if (still) dunes.pause();
    resize();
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
  controls.info('speed', wrong ? `The graphics driver complains: ${wrong.slice(0, 300)}`
    : `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${drawn()}`);
}

/* ───────── what the visitor does ───────── */

/** Whether there is a scene that can hear of it. */
let here = false;
/** Whether everything stands still. */
let still = false;
/** Where we are, the number of the land there, and where the hour comes from: what a scene that has to be opened again starts with. */
let place, land = 0, day;
/** The numbers of the endless flight, and of the last place. */
const FLIGHT = 9, LAST = 10;

/** The controls, once it is known which there are. */
let controls;

// What fingers, mouse, keys and game controllers mean is the same for every scene (`controls`). Here is what else keys do.
const hand = hands({
  canvas,
  scene: () => here ? dunes : null,
  stick: $('stick'),
  digit: n => dunes.set_control('place', n - 1),
  used() {
    controls?.quiet(1600);
  },
  keys: {
    Digit0: () => dunes.set_control('place', FLIGHT), Numpad0: () => dunes.set_control('place', FLIGHT),
    Space() {
      still = dunes.pause();
      if (still) controls.say('Everything stands still. Space lets it go on.', 6000);
      else controls.quiet();
    },
    KeyH: () => controls.toggle(),
    KeyT: () => dunes.set_control('camera', dunes.control('camera') === 2 ? 0 : 2),
    KeyF: () => controls.fill(),
  },
});

// after a mouse has used a control the keys go back to walking, or Space would press it again
addEventListener('click', e => {
  if (e.pointerType !== 'touch' && (e.detail && e.target.closest?.('button') || e.target.type === 'range')) canvas.focus({preventScroll: true});
});

const advice = touchy
  ? 'Drag to look around, spread two fingers to come closer, push in the lower left to walk. Tap the picture to see it without the controls.'
  : 'Drag to look around, scroll to come closer. W A S D walk, E and Q go up and down. Click the picture, or press H, to see it without the controls.';

/** Something is another way now, whoever has done that. */
function changed(id, value) {
  if (id === 'day') day = value;
  if (id === 'place') {
    place = value;
    if (value === FLIGHT) {
      controls.say(touchy ? 'Tap twice to go on to the next flight. The left thumb sets the pace.'
        : 'Press “Endless flight” again to go on to the next flight. W and S set the pace.', 9000);
    }
  }
}

/** Keeps a link to the land in the address. */
let linked = '0 0';
function link() {
  const now = {land: dunes.control('land'), sand: dunes.control('sand')};
  if (linked === `${now.land} ${now.sand}`) return;
  linked = `${now.land} ${now.sand}`;
  land = now.land;
  try {
    const url = new URL(location.href);
    for (const [k, v] of Object.entries(now)) {
      if (v) url.searchParams.set(k, v);
      else url.searchParams.delete(k);
    }
    history.replaceState(null, '', url);
  } catch { /* then without */ }
}

/* ───────── start ───────── */

async function start() {
  const [card, about] = await Promise.all([navigator.gpu?.requestAdapter(), fetch('scene.json').then(r => r.json()), init()]);
  if (!card) {
    fail('This page needs WebGPU, which this browser or its graphics driver does not offer.');
    return;
  }
  await breath();
  controls = panel({about, scene: () => here ? dunes : null, canvas, keep, changed});
  place = limit(wanted.place ?? controls.first('place'), 0, LAST);
  dunes = await Dunes.open(canvas, wanted.fine ?? .5, place, calm);
  here = true;
  if (window.__OPT) window.__dunes = dunes;
  resize();
  hand.size();
  hand.lift(controls.up, controls.down);
  $('again').onclick = () => location.reload();
  controls.restore(['place']);
  const [number, much] = ['land', 'sand'].map(k => wanted[k] ?? +new URLSearchParams(location.search).get(k));
  if (number > 0 && number < 1e6) dunes.set_control('land', Math.floor(number));
  if (much > 0) dunes.set_control('sand', limit(Math.round(much), 0, 2));
  if (wanted.hour !== undefined) dunes.set_control('hour', wanted.hour);
  if (wanted.upscale !== undefined) dunes.set_control('gsr2', +!!wanted.upscale);
  controls.help(advice);
  if (wanted.manual) {
    cover.remove();
    return;
  }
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
