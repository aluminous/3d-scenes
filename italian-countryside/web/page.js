// What the visitor sees around the canvas and does with it. The scene itself is in Rust.
import init, {Country, files, tier_of} from './web.js';
import {hands} from './hands.js';
import {panel} from './panel.js';
import {Air} from './sound.js';

const $ = id => document.getElementById(id);
const canvas = $('c');
const calm = matchMedia('(prefers-reduced-motion:reduce)').matches;
const touchy = matchMedia('(pointer:coarse)').matches;
const small = Math.min(screen.width, screen.height) < 700;
const limit = (x, a, b) => Math.min(b, Math.max(a, x));

// For tests: a script that runs before this one can set window.__OPT = {manual: true, place, hour, wind, tier, dpr}.
// With `manual` the page stands still. It hands over the scene as window.__country.
const wanted = window.__OPT ?? {};
/** Nobody sees more pixels than this to one of the page. */
const SHARP = wanted.dpr ?? 2;

/** What is kept for the next visit. */
const keep = {
  get(k, other) { try { return JSON.parse(localStorage.getItem('strada.' + k)) ?? other; } catch { return other; } },
  set(k, v) { try { localStorage.setItem('strada.' + k, JSON.stringify(v)); } catch { /* then without */ } },
};

let country;
const cover = $('load');

/** Lets the browser draw what has been said. */
const breath = () => new Promise(r => requestAnimationFrame(() => setTimeout(r)));

function say(share, text) {
  $('loadt').textContent = text;
  $('loadb').style.width = `${100*share}%`;
}

/** Says what is wrong. The button starts the page again. */
function fail(text, again = false) {
  document.body.append(cover);
  cover.className = 'failed';
  $('loadt').textContent = text;
  $('again').hidden = !again;
}

/** Takes the cover away. */
function uncover() {
  cover.className = 'done';
  setTimeout(() => cover.className === 'done' && cover.remove(), 1700);
}

/* ───────── pictures ───────── */

let order = [];
/** Pictures on their way, and those that are being unpacked: a few ahead of the one that is asked for, as each takes 4 to 16 MB. */
const coming = new Map(), ready = new Map();
const AHEAD = small ? 4 : 9;
let missing = 0;

const load = file => fetch(`assets/${file}`).then(r => {
  if (!r.ok) throw new Error(`${file}: ${r.status}`);
  return r.blob();
});
const unpack = async file => {
  const blob = await (coming.get(file) ?? load(file)).catch(() => load(file)); // a second try, as phones lose their way at times
  coming.delete(file);
  return createImageBitmap(blob, {premultiplyAlpha: 'none', colorSpaceConversion: 'none'});
};

function picture(file) {
  const i = order.indexOf(file);
  for (const next of order.slice(i, i + AHEAD)) if (!ready.has(next)) {
    const got = unpack(next);
    got.catch(() => {}); // it is reported when it is its turn
    ready.set(next, got);
  }
  const got = ready.get(file);
  ready.delete(file);
  return got.catch(e => {
    missing++;
    console.error(e);
    throw e;
  });
}

/* ───────── size ───────── */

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
  country.resize(w, h, Math.min(1, SHARP/own));
}

/* ───────── each frame ───────── */

function frame(now) {
  if (country.lost()) {
    reopen();
    return;
  }
  const [is, should] = country.tiers();
  if (is !== should) {
    reopen(true);
    return;
  }
  const ms = document.hidden ? undefined : country.due(now);
  // the screen may show more pictures than are asked for
  if (ms !== undefined) {
    const dt = limit(ms/1000, 0, .1);
    try {
      resize();
      hand.look();
      country.draw(dt);
      if (country.tapped()) controls.tapped();
      controls.look(now);
      air.follow(country.sounds(), dt, still);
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
  for (let i = 0; i < 4; i++) {
    begun = performance.now();
    country.draw(1/60);
    await country.settled();
  }
  country.begin(performance.now() - begun);
}

// out of sight no frames are asked for: that gap says nothing about how quick we are
document.addEventListener('visibilitychange', () => {
  told.time = 0;
  country?.rest();
  air.hush(document.hidden);
});

/** How often the graphics device was lost soon after it had come, and when it last came. */
const losses = {soon: 0, came: 0};

/** Opens the scene again where it was: the browser has taken the graphics device away, as phones do at times, or somebody has chosen
 *  another detail, for which the pictures have to be loaded anew. */
async function reopen(asked = false) {
  try {
    if (!asked) losses.soon = performance.now() - losses.came < 20000 ? losses.soon + 1 : 1;
    if (losses.soon > 3) throw new Error('lost again and again');
    const old = country, at = old.stands(), [, tier] = old.tiers();
    say(0, asked ? 'Setting out again' : 'The graphics driver took a rest');
    cover.className = '';
    document.body.append(cover);
    await breath();
    // takes every call and does nothing
    [country, here] = [new Proxy({}, {get: () => () => {}, set: () => true}), false];
    old.end();
    await enter(tier);
    controls.restore(['place', 'ride']);
    if (at[6] >= 0) country.set_control('place', at[6]);
    country.stand(at);
    if (still) country.pause();
    await begin();
    losses.came = performance.now();
    requestAnimationFrame(t => {
      frame(t);
      uncover();
    });
  } catch (e) {
    console.error(e);
    fail('The graphics driver stopped.', true);
  }
}

/** How many pixels there are, and of how many the land is made. */
function drawn() {
  const [w, h, wide, high] = country.drawn();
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
  const wrong = country.wrong();
  controls.info('speed', wrong ? `The graphics driver complains: ${wrong.slice(0, 300)}`
    : `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${drawn()}, detail ${['low', 'medium', 'high'][country.tiers()[0]]}`);
}

/* ───────── what the visitor does ───────── */

/** Whether there is a scene that can hear of it. */
let here = false;
/** Whether everything stands still. */
let still = false;
const air = new Air();

/** The scene as the controls see it: with the sound, which is the page's own. */
const face = {
  control: id => id === 'sound' ? Number(air.on) : country.control(id),
  set_control(id, value) {
    if (id !== 'sound') country.set_control(id, value);
    else if (!!value !== air.on) air.toggle();
  },
  act() {},
  news: () => undefined,
};
const flip = id => face.set_control(id, face.control(id) ? 0 : 1);
const place = n => country.set_control('place', n - 1);
const LAST = 11; // the waterfall

/** The controls, once it is known which there are. */
let controls;

// What fingers, mouse, keys and game controllers mean is the same for every scene (`controls`). Here is what else keys do.
const hand = hands({
  canvas,
  scene: () => here ? country : null,
  stick: $('stick'),
  digit: place,
  used() {
    controls?.quiet(1600);
  },
  keys: {
    Space() {
      still = country.pause();
      if (still) controls.say('Everything stands still. Space lets it go on.', 6000);
      else controls.quiet();
    },
    Digit0: () => place(LAST),
    Numpad0: () => place(LAST),
    KeyH: () => controls.toggle(),
    KeyT: () => flip('ride'),
    KeyF: () => controls.fill(),
    KeyM: () => flip('sound'),
  },
});

// after a mouse has used a control the keys go back to walking, or Space would press it again
addEventListener('click', e => {
  if (e.pointerType !== 'touch' && (e.detail && e.target.closest?.('button') || e.target.type === 'range')) canvas.focus({preventScroll: true});
});

const advice = touchy
  ? 'Drag to look around, spread two fingers to come closer, push in the lower left to walk. Tap the picture to see it without the controls.'
  : 'Drag to look around, scroll to come closer. W A S D walk, Shift hurries, E and Q go up and down. T gets on the bicycle and off it. Click the picture, or press H, to see it without the controls.';

/** Something is another way now, whoever has done that. */
function changed(id, value) {
  if (id === 'ride' && value) controls.say(touchy ? 'By bicycle to the waterfall. Drag to look around; walking gets you off.' : 'By bicycle to the waterfall. Drag to look around, Shift goes faster; T or walking gets you off.', 7000);
}

/* ───────── start ───────── */

let suits = 0;

/** Opens the scene and gives it a size. */
async function enter(tier, share = 1) {
  size = '';
  missing = 0;
  for (const f of order) if (!coming.has(f)) coming.set(f, load(f));
  for (const c of coming.values()) c.catch(() => {});
  const own = devicePixelRatio || 1, k = Math.min(own, SHARP);
  [canvas.width, canvas.height] = [canvas.clientWidth, canvas.clientHeight].map(n => Math.max(1, Math.round(n*k)));
  country = await Country.open(canvas, tier, suits, calm, picture, (part, text) => say(part*share, text));
  here = true;
  if (window.__OPT) window.__country = country;
  hand.size();
  resize();
  if (missing) controls.say('Some pictures could not be loaded. Loading the page again may help.', 12000);
}

async function start() {
  const [card, about] = await Promise.all([navigator.gpu?.requestAdapter({powerPreference: 'high-performance'}), fetch('scene.json').then(r => r.json()), init()]);
  if (!card) {
    fail('This page needs WebGPU, which this browser or its graphics driver does not offer.');
    return;
  }
  order = files();
  const {vendor = '', architecture = '', device = '', description = ''} = card.info ?? {};
  suits = tier_of([vendor, architecture, device, description].join(' '), small);
  await breath();
  controls = panel({about, scene: () => here ? face : null, canvas, keep, changed});
  const kept = wanted.tier ?? keep.get('quality', 3);
  await enter(kept > 2 ? suits : kept);
  hand.lift(controls.up, controls.down);
  $('again').onclick = () => location.reload();
  controls.restore(['place', 'ride', 'sound']);
  if (wanted.tier !== undefined) country.set_control('quality', wanted.tier);
  const place = limit(wanted.place ?? 0, 0, 8);
  if (place) {
    country.set_control('place', place);
  }
  for (const id of ['hour', 'wind']) if (wanted[id] !== undefined) country.set_control(id, wanted[id]);
  controls.help(advice);
  if (wanted.manual) {
    cover.remove();
    return;
  }
  say(1, 'There it is');
  await begin();
  requestAnimationFrame(t => {
    frame(t);
    uncover();
  });
}

start().catch(e => {
  console.error(e);
  fail(`The scene could not start: ${String(e.message ?? e).slice(0, 160)}`);
});
