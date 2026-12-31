// What the visitor sees around the canvas and does with it. The scene itself is in Rust.
import init, {Hill} from './web.js';
import {panel} from './panel.js';

const $ = id => document.getElementById(id);
const canvas = $('c');
const calm = matchMedia('(prefers-reduced-motion:reduce)').matches;
const touchy = matchMedia('(pointer:coarse)').matches;
const small = Math.min(screen.width, screen.height) < 700;
const limit = (x, a, b) => Math.min(b, Math.max(a, x));

// For tests: a script that runs before this one can set window.__OPT = {manual: true, place, hour, clouds, blades, samples, dpr}.
// The page then stands still and hands over the scene as window.__hill.
const wanted = window.__OPT ?? {};
/** How much work goes into a picture. */
const effort = {
  dpr: wanted.dpr ?? (small ? 1.5 : 1.6),
  scale: 1,
  blades: wanted.blades ?? (small ? .45 : .8),
  tiles: 120,
};

let hill;
/** What is on the screen to change it, once there is a hill. */
let controls;
const cover = $('load');

function say(text, done) {
  $('loadt').textContent = text;
  $('loadb').style.width = `${100*done}%`;
}

/** Lets the browser draw what has been said. */
const breath = () => new Promise(r => requestAnimationFrame(() => setTimeout(r)));

function fail(text) {
  document.body.append(cover);
  cover.className = 'failed';
  $('loadt').textContent = text;
}

function size() {
  const share = hill?.control('resolution'), dense = devicePixelRatio || 1;
  // a share that somebody has chosen is one of what the screen really has
  const d = share ? dense*share : Math.min(dense, effort.dpr)*effort.scale;
  return [canvas.clientWidth, canvas.clientHeight].map(n => Math.max(64, Math.round(n*d)));
}

function resize() {
  const [w, h] = size();
  if (w === canvas.width && h === canvas.height) return;
  [canvas.width, canvas.height] = [w, h];
  hill.resize(w, h);
}

/* ───────── each frame ───────── */

/** Milliseconds from one frame to the next, and how long the graphics card needs for one. */
const pace = {mean: 16, busy: 16, slow: 0, fast: 0, wait: 900, later: 3300, raised: 1e9, time: 0};
/** What `hold` has cut so far, the latest last: [what, as it was before]. */
const cuts = [];

function frame(now) {
  if (hill.lost()) {
    fail('The graphics driver stopped. Reload the page to start again.');
    return;
  }
  requestAnimationFrame(frame);
  if (document.hidden) {
    told.time = 0;
    hill.rest();
    return;
  }
  const raw = hill.due(now), begun = performance.now();
  if (raw === undefined) return; // not every picture of the screen gets a frame
  const dt = Math.min(raw/1000, .1);
  resize();
  turn(dt);
  hill.step(dt);
  hill.draw();
  controls.look(now);
  breathe();
  // a browser that saves power shows 30 frames a second, however quick we are
  if (pace.mean > 24) hill.settled().then(() => { pace.busy += (performance.now() - begun - pace.busy)*.06; });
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
  hill.settled().then(() => {
    const work = Math.round(performance.now() - begun);
    controls.info('speed', `${rate.toFixed(rate < 10 ? 1 : 0)} frames a second, ${work} ms of work each, ${canvas.width}\u00a0×\u00a0${canvas.height}\u00a0pixels`);
  });
}

/**
 * Holds the frame rate: paints fewer clouds, then draws fewer blades of grass, then fewer pixels, then still fewer blades.
 * When there is time again, it takes back one cut after the other, the latest first.
 */
function hold(raw, dt) {
  const p = pace, e = effort, beat = 1000/(hill.control('rate') || 60);
  const cut = (what, to) => { cuts.push([what, e[what]]); e[what] = to; };
  p.mean += (Math.min(raw, 400) - p.mean)*.06;
  p.time += dt;
  if (p.time < 2) return;
  p.raised++;
  if (p.mean > 1.44*beat && p.busy > 1.02*beat) {
    if (++p.slow > 45) {
      [p.slow, p.fast] = [0, -600];
      if (p.raised < 900) [p.wait, p.later] = [p.later, 2*p.later]; // that was one too many: the next try comes later and later
      if (e.tiles > 60) cut('tiles', 60);
      else if (e.blades > .55) cut('blades', e.blades*.75);
      else if (e.scale > .55 && !hill.control('resolution')) cut('scale', e.scale*.85);
      else if (e.blades > .25) cut('blades', e.blades*.7);
    }
  } else p.slow = Math.max(0, p.slow - 2);
  if (p.mean < 1.05*beat) {
    if (++p.fast > p.wait && cuts.length) {
      const [what, before] = cuts.pop();
      e[what] = before;
      [p.fast, p.wait, p.raised] = [0, 900, 0];
    }
  } else p.fast = Math.min(p.fast, 0);
  hill.effort(e.tiles, e.blades);
}

/* ───────── the wind can be heard ───────── */

let air;

function sound() {
  if (!air) {
    const context = new AudioContext(), rate = context.sampleRate;
    const noise = context.createBuffer(1, rate*4, rate), data = noise.getChannelData(0);
    let b = 0;
    for (let i = 0; i < data.length; i++) data[i] = 9*(b = (b + .03*(Math.random()*2 - 1))/1.03);
    const main = new GainNode(context, {gain: 0});
    main.connect(context.destination);
    const source = (type, frequency, Q, gain) => {
      const from = new AudioBufferSourceNode(context, {buffer: noise, loop: true, playbackRate: .9 + Math.random()*.2});
      const filter = new BiquadFilterNode(context, {type, frequency, Q}), volume = new GainNode(context, {gain});
      from.connect(filter).connect(volume).connect(main);
      from.start();
      return {filter, volume};
    };
    air = {context, main, on: false, low: source('lowpass', 320, .4, .5), high: source('bandpass', 2600, .6, .25)};
  }
  air.on = !air.on;
  air.context.resume();
  air.main.gain.setTargetAtTime(air.on ? .55 : 0, air.context.currentTime, .4);
}

function breathe() {
  if (!air?.on) return;
  const now = air.context.currentTime, gust = hill.gust(), wind = hill.moves ? hill.control('wind') : 0;
  air.low.volume.gain.setTargetAtTime(.12 + .35*wind + .6*gust, now, .3);
  air.high.volume.gain.setTargetAtTime(.10*wind + .9*gust, now, .25);
  air.low.filter.frequency.setTargetAtTime(220 + 500*gust, now, .3);
}

/* ───────── what the visitor does ───────── */

/** The hill as the controls see it: with the sound of the wind, which is the page's own. */
const face = {
  control: id => id === 'sound' ? Number(air?.on ?? false) : hill.control(id),
  set_control(id, value) {
    if (id !== 'sound') hill.set_control(id, value);
    else if (value !== face.control(id)) sound();
  },
  act() {},
  news: () => hill.news(),
};
const flip = id => face.set_control(id, face.control(id) ? 0 : 1);
const keep = { // what somebody chooses is kept for the next visit
  get(id, other) { try { return JSON.parse(localStorage.getItem(`windy-hill.${id}`)) ?? other; } catch { return other; } },
  set(id, value) { try { localStorage.setItem(`windy-hill.${id}`, JSON.stringify(value)); } catch { /* then it lasts until the page is closed */ } },
};

/** What the keys that are held down do. */
let held = {};
/** How fast they turn the view just now, in heights of the canvas per second. */
let turning = 0;

/** Keys turn the view evenly, and set out and stop softly: the same as in `controls/src/hands.rs`. */
function turn(dt) {
  const want = (held.lookRight ?? 0) - (held.lookLeft ?? 0);
  turning += (want - turning)*(1 - Math.exp(-dt*12));
  if (Math.abs(turning) < .001) turning = 0;
  if (!turning) return;
  hill.tour = false;
  hill.drag(-turning*1.3*dt, 0);
}

function wire(about) {
  const places = about.settings[0].choices.length - about.settings[0].wallpaper_only.length;
  controls = panel({about, scene: () => face, canvas, keep});
  // the rest is as the hill has it: every place has an hour of its own
  controls.restore(['place', 'tour', 'hour', 'sound']);
  const hint = () => controls.quiet(1600);
  /** Where each finger is, in heights of the canvas, how fast it goes, and when it last moved. */
  const fingers = new Map();
  let pinch = 0;
  /** The touch that may become a tap. */
  let first;
  const at = e => [e.clientX/canvas.clientHeight, e.clientY/canvas.clientHeight];
  const point = e => fingers.size > 1 ? hill.unpoint() : hill.point(e.clientX/canvas.clientWidth, e.clientY/canvas.clientHeight);
  canvas.addEventListener('pointerdown', e => {
    canvas.setPointerCapture(e.pointerId);
    fingers.set(e.pointerId, {at: at(e), pace: [0, 0], time: e.timeStamp});
    first = fingers.size === 1 ? e : null;
    canvas.classList.add('drag');
    hill.tour = false;
    hint();
    point(e);
  });
  canvas.addEventListener('pointermove', e => {
    const finger = fingers.get(e.pointerId);
    point(e);
    if (!finger) return;
    const now = at(e), way = now.map((x, i) => x - finger.at[i]), dt = Math.max(e.timeStamp - finger.time, 1)/1000;
    const k = 1 - Math.exp(-dt*30);
    finger.pace = finger.pace.map((v, i) => v + (way[i]/dt - v)*k);
    [finger.at, finger.time] = [now, e.timeStamp];
    if (fingers.size === 2) {
      const [a, b] = [...fingers.values()].map(f => f.at), d = Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (pinch) hill.zoom(d/pinch);
      pinch = d;
      for (const f of fingers.values()) f.pace = [0, 0];
      return;
    }
    hill.drag(...way);
  });
  const up = e => {
    // a flick sends a gust the same way
    const finger = fingers.get(e.pointerId);
    if (finger && fingers.size === 1 && e.type === 'pointerup' && e.timeStamp - finger.time < 60) {
      const [right, down] = finger.pace, pace = Math.hypot(right, down);
      if (pace > 1) hill.blow(right, -down, limit(pace*.35, .4, 1));
    }
    const tapped = e.type === 'pointerup' && first?.pointerId === e.pointerId && e.timeStamp - first.timeStamp < 400
      && Math.hypot(e.clientX - first.clientX, e.clientY - first.clientY) < 9;
    if (tapped) controls.tapped();
    fingers.delete(e.pointerId);
    pinch = 0;
    if (!fingers.size) canvas.classList.remove('drag');
    if (e.pointerType !== 'mouse') hill.unpoint();
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('pointerleave', () => hill.unpoint());
  canvas.addEventListener('wheel', e => {
    e.preventDefault();
    hill.tour = false;
    hill.zoom(Math.exp(-e.deltaY*.0012));
  }, {passive: false});

  const keys = {
    KeyW: 'ahead', KeyS: 'back', KeyA: 'left', KeyD: 'right',
    ArrowUp: 'ahead', ArrowDown: 'back', ArrowLeft: 'lookLeft', ArrowRight: 'lookRight',
    KeyE: 'up', KeyQ: 'down',
    ShiftLeft: 'run', ShiftRight: 'run',
  };
  const way = (to, from) => (held[to] ?? 0) - (held[from] ?? 0);
  const walk = () => hill.walk(way('ahead', 'back'), way('right', 'left'), way('up', 'down'), !!held.run);
  const letGo = () => {
    held = {};
    walk();
  };
  addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    // arrows move a slider
    if (e.target.tagName === 'INPUT' && e.code.startsWith('Arrow')) return;
    if (e.code === 'KeyH' && !e.repeat) controls.toggle();
    else if (e.code === 'KeyF' && !e.repeat) controls.fill();
    else if (e.code === 'KeyT' && !e.repeat) flip('tour');
    else if (e.code === 'KeyM' && !e.repeat) flip('sound');
    else if (keys[e.code]) {
      held[keys[e.code]] = 1;
      walk();
      if (e.code.startsWith('Arrow')) e.preventDefault();
    } else if (/^Digit[1-9]$/.test(e.code) && e.code[5] <= places) face.set_control('place', e.code[5] - 1);
    else if (e.code === 'Space' && e.target.tagName !== 'BUTTON') {
      e.preventDefault();
      if (!e.repeat) flip('still');
    }
  });
  addEventListener('keyup', e => {
    // macOS does not tell when keys pressed along with this one are let go
    if (e.key === 'Meta') letGo();
    if (!keys[e.code]) return;
    held[keys[e.code]] = 0;
    walk();
  });
  addEventListener('blur', letGo);

  for (const [b, to] of [[controls.up, 'up'], [controls.down, 'down']]) {
    const hold = on => () => {
      held[to] = on;
      walk();
    };
    b.addEventListener('pointerdown', hold(1));
    for (const end of ['pointerup', 'pointercancel', 'pointerleave']) b.addEventListener(end, hold(0));
  }
  controls.help(touchy ? 'Drag to look, pinch to zoom. Touch the grass to part it, or the water to stir it. Flick for a gust.'
    : 'Drag to look, scroll to zoom, W A S D to walk, Shift to run, E and Q to fly up and down. The pointer stirs grass and water. H hides the controls.');
}

/* ───────── start ───────── */

async function start() {
  const [card, about] = await Promise.all([navigator.gpu?.requestAdapter(), fetch('scene.json').then(r => r.json()), init()]);
  if (!card) {
    fail('This page needs WebGPU, which this browser or its graphics driver does not offer.');
    return;
  }
  say('Raising the hill', .04);
  await breath();
  [canvas.width, canvas.height] = size();
  const clouds = wanted.clouds ?? (small ? 4096 : 6144);
  hill = await Hill.open(canvas, clouds, wanted.samples ?? 4, wanted.place ?? 0, wanted.hour);
  hill.sways = !calm;
  hill.effort(effort.tiles, effort.blades);
  for (let done = 0; done < 1;) {
    done = hill.prepare();
    await hill.settled();
    say('Painting the clouds', .2 + .8*done);
  }
  if (wanted.manual) {
    cover.remove();
    window.__hill = hill;
    return;
  }
  wire(about);
  // until somebody does something, it goes on to the next place from time to time
  hill.tour = !calm;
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
