// What the visitor sees around the canvas and does with it. The scene itself is in Rust.
import init, {Pool} from './web.js';
import {hands} from './hands.js';
import {keeper, panel} from './panel.js';

const $ = id => document.getElementById(id);
const canvas = $('c');
const touchy = matchMedia('(pointer:coarse)').matches;
const small = Math.min(screen.width, screen.height) < 700;
const limit = (x, a, b) => Math.min(b, Math.max(a, x));

// For tests: a script that runs before this one can set window.__OPT = {manual: true, quality, rough, at, dpr}.
// With `manual` the page stands still but for what window.__step(seconds, seen) lets happen; if it is not `seen`, nothing is
// drawn. It hands over the scene as window.__pool.
const wanted = window.__OPT ?? {};
/** Nobody sees more pixels than this to one of the page. */
const SHARP = wanted.dpr ?? (small ? 3 : 2);
/** What is kept for the next visit. */
const keep = keeper('poolrooms.');

let pool;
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
  pool.resize(w, h, Math.min(1, SHARP/own));
}

/* ───────── each frame ───────── */

/** Lets `seconds` pass, and draws a picture if somebody sees it. */
function step(seconds, now, seen = true) {
  resize();
  hand.look();
  if (seen) pool.draw(seconds);
  else pool.pass(seconds);
  if (pool.tapped()) controls.tapped();
  controls.look(now);
  stand = pool.stand();
}

function frame(now) {
  if (pool.lost()) {
    reopen();
    return;
  }
  const ms = document.hidden ? undefined : pool.due(now);
  // the screen may show more pictures than are asked for
  if (ms !== undefined) {
    try {
      step(limit(ms/1000, 0, .1), now);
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

/** Works on the light of the place where one is, in parts that let the browser breathe. `told(share)` hears how far it is. */
async function load(told = () => {}) {
  let rays = 1e6;
  for (let done = 0; done < 1;) {
    const begun = performance.now();
    done = pool.load(rays);
    await pool.settled();
    told(done);
    const ms = performance.now() - begun;
    rays = limit(rays*limit(60/ms, .5, 2), 2e5, 6e7);
    if (pool.lost()) throw new Error('the graphics device was lost');
  }
}

/** Some drivers get their shaders ready only when these are first used. After that a picture tells how quick the graphics card is. */
async function begin() {
  let begun;
  for (let i = 0; i < 3; i++) {
    begun = performance.now();
    pool.draw(0);
    await pool.settled();
  }
  pool.begin(performance.now() - begun);
}

// out of sight no frames are asked for: that gap says nothing about how quick we are
document.addEventListener('visibilitychange', () => {
  told.time = 0;
  pool?.rest();
});

/** How often the graphics device was lost soon after it had come, and when it last came. */
const losses = {soon: 0, came: 0};

/** The browser has taken the graphics device away, as phones do at times. Asks for another one and goes on. */
async function reopen() {
  try {
    losses.soon = performance.now() - losses.came < 20000 ? losses.soon + 1 : 1;
    if (losses.soon > 3) throw new Error('lost again and again');
    const old = pool;
    // takes every call and does nothing
    [pool, here] = [new Proxy({}, {get: () => () => {}, set: () => true}), false];
    old.free();
    await open(stand);
    if (still) pool.pause();
    await load();
    await begin();
    losses.came = performance.now();
    requestAnimationFrame(frame);
  } catch (e) {
    console.error(e);
    fail('The graphics driver stopped.', true);
  }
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
  controls.info('speed', pool.wrong() ? 'The graphics driver complains, see the console'
    : `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${pool.drawn().join('\u00a0×\u00a0')}`);
}

/* ───────── what the visitor does ───────── */

/** Whether there is a scene that can hear of it. */
let here = false;
/** Whether everything stands still. */
let still = false;
/** Where one is, for a scene that has to be opened again. */
let stand = [];

/** The controls, once it is known which there are. */
let controls;

// What fingers, mouse, keys and game controllers mean is the same for every scene (`controls`). Here is what else keys do.
const hand = hands({
  canvas,
  scene: () => here ? pool : null,
  stick: $('stick'),
  digit: n => pool.set_control('hall', n - 1),
  used() {
    controls?.quiet(1600);
  },
  keys: {
    Digit0: () => pool.act('elsewhere', 0), Numpad0: () => pool.act('elsewhere', 0),
    Space() {
      still = pool.pause();
      if (still) controls.say('Everything stands still. Space lets it go on.', 6000);
      else controls.quiet();
    },
    KeyH: () => controls.toggle(),
    KeyT: () => pool.set_control('show', pool.control('show') === 0 ? 2 : 0),
    KeyF: () => controls.fill(),
  },
});

// after a mouse has used a control the keys go back to walking, or Space would press it again
addEventListener('click', e => {
  if (e.pointerType !== 'touch' && (e.detail && e.target.closest?.('button') || e.target.type === 'range')) canvas.focus({preventScroll: true});
});

const story = 'The visitor strolls through the maze by themselves until you take over.';
const advice = touchy
  ? 'Drag to look around, push in the lower left to walk, tap a place twice to go there. Tap the picture to see it without the controls.'
  : 'Drag to look around, W A S D walk, a double click goes to a place, T lets the visitor stroll again. Click the picture, or press H, to see it without the controls.';

/** Something is another way now, whoever has done that. */
function changed(id, value) {
  if (id === 'show' && value === 2) {
    controls.say(touchy ? 'You walk now. “Stroll” lets the visitor go on alone.' : 'You walk now. T lets the visitor go on alone.', 5000);
  }
}

/* ───────── start ───────── */

/** Opens the scene and tells it how everything stands. `at`: where one was. */
async function open(at = []) {
  const {vendor = '', architecture = ''} = (await navigator.gpu.requestAdapter())?.info ?? {};
  const next = await Pool.open(canvas, `${vendor} ${architecture}`, small, wanted.quality ?? -1, !!wanted.rough, at);
  [pool, here, size] = [next, true, ''];
  if (window.__OPT) window.__pool = pool;
  resize();
  hand.size();
  controls.restore(['hall']); // that would send them off to one
}

async function start() {
  const [card, about] = await Promise.all([navigator.gpu?.requestAdapter(), fetch('scene.json').then(r => r.json()), init()]);
  if (!card) {
    fail('This page needs WebGPU, which this browser or its graphics driver does not offer.');
    return;
  }
  await breath();
  controls = panel({about, scene: () => here ? pool : null, canvas, keep, changed});
  $('again').onclick = () => location.reload();
  await open(wanted.at);
  await load(share => cover.style.setProperty('--full', share));
  hand.lift(controls.up, controls.down);
  controls.help(story, advice);
  if (wanted.manual) {
    window.__step = (seconds, seen) => step(seconds, performance.now(), seen);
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
