/* ---------------------------------------------------------------------------
   page.js : the sheet on the board, as the reader meets it
   Lettering in the margins, and how finely to draw. The city itself, the eye
   and the pencil are in Rust: see ../core and src/. What hands do and how the
   controls work is the same in every scene: ../../controls.
--------------------------------------------------------------------------- */
import { hands } from './hands.js';
import { panel } from './panel.js';
import { letter } from './lettering.js';
import init, { Board } from './city.js';

const $ = (id) => document.getElementById(id);
const root = document.documentElement, desk = $('board'), page = $('page');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const touch = matchMedia('(pointer: coarse)').matches;
const clamp = (x, a, b) => Math.min(Math.max(x, a), b);

let board = null, names = [], controls = null;

/* every sheet has an address of its own: #the-falls, #low-water */
const slug = (name) => name.toLowerCase().replace(/[^a-z0-9]+/g, '-');
const asked = () => names.findIndex((name) => `#${slug(name)}` === location.hash);
let own = ''; /* the address the page gave itself, which is no wish of the reader's */
function address() {
  own = `#${slug(names[board.sheet])}`;
  if (location.hash === own) return;
  try { location.replace(location.href.replace(/#.*/, '') + own); } catch (e) { /* the drawing does not need it */ }
}

/* ------------------------------- lettering ------------------------------- */
function say(text, draw = true) {
  $('name').querySelector('.sr').textContent = text;
  letter($('name').querySelector('.ink'), text, fit.name, { weight: 0.115, draw: draw && !calm, speed: 190, delay: 0.1 });
}

/* -------------------------------- the sheet ------------------------------ */
const MARGINS = { wide: [30, 56, 30, 30], mid: [22, 50, 22, 22], phone: [13, 44, 13, 13], low: [16, 34, 16, 14] }; /* left, top, right, bottom */
const fit = { kind: '', name: 11.5, w: 1, h: 1, unit: 1, margin: [0, 0, 0, 0], fresh: true };
function layout() {
  const w = desk.clientWidth, h = desk.clientHeight;
  if (!w || !h) return;
  const safe = getComputedStyle($('safe')), [sl, st, sr, sb] = ['Left', 'Top', 'Right', 'Bottom'].map((k) => parseFloat(safe[`padding${k}`]) || 0);
  const kind = h < 440 && w > 620 ? 'low' : w >= 1060 ? 'wide' : w >= 560 ? 'mid' : 'phone';
  const [l, t, r, b] = MARGINS[kind], [ml, mt, mr, mb] = [l + sl, t + st, r + sr, b + sb];
  const unit = Math.min(w, h) < 560 ? 0.82 : Math.max(1, Math.sqrt(Math.min(w / 1700, h / 1000)));
  Object.assign(fit, { w, h, unit, margin: [ml, mb, mr, mt] });
  for (const [k, v] of Object.entries({ ml, mt, mr, st })) desk.style.setProperty(`--${k}`, `${v}px`);
  if (kind !== fit.kind) {
    const first = !fit.kind;
    Object.assign(fit, { kind, name: { wide: 11.5, mid: 11.5, phone: 9.6, low: 9.6 }[kind] });
    const high = { wide: 17, mid: 15, phone: 12, low: 11 }[kind];
    letter($('title').querySelector('.ink'), 'The unfinished city', high, { weight: 0.085, twice: kind !== 'phone', seed: 3, draw: first && !calm, speed: 210 });
    say($('name').querySelector('.sr').textContent, first);
  }
  fit.fresh = true; /* loop() makes the canvas anew just before it draws: one that is resized and not drawn on goes blank */
}

/* how finely to draw: as finely as this machine can keep up with */
const pace = {
  scale: 1, spare: 1, most: 9, want: 21, times: [], stuck: 0, easy: 0, raised: 0,
  gave: null /* what was given up last, and how slow it was then */, stage: 0, hurry: false, chosen: false /* the reader has decided about the flip-book */,
};
const dense = () => Math.min(window.devicePixelRatio || 1, 2);
const least = () => clamp(Math.sqrt(3.4e5 / (fit.w * fit.h * dense() ** 2)), 0.3, 1);
function resize() {
  fit.fresh = false;
  const share = board.control('resolution'), d = share ? (window.devicePixelRatio || 1) * share : dense() * pace.scale;
  board.resize(fit.w * d, fit.h * d, d * fit.unit, ...fit.margin.map((m) => m / fit.unit), pace.spare);
}
function keepPace(ms) {
  if (board.control('resolution')) return; /* the reader has decided */
  const p = pace, floor = least() + 0.01;
  if (board.control('rate') === 30 && !board.boils) ms /= 2; /* as slow as was asked for */
  if (ms > 260) { /* badly stuck: drop straight to the least, but come back fast if it was only a hiccup */
    if (++p.stuck < 3) return;
    p.stuck = p.times.length = 0;
    if (p.scale > floor) { Object.assign(p, { scale: least(), spare: 2, gave: null, easy: 0, hurry: true }); resize(); } else if (!board.boils && !p.chosen) flip(true);
    return;
  }
  p.stuck = 0; p.times.push(ms);
  if (p.times.length < 36) return;
  const m = p.times.sort((a, b) => a - b)[18], want = board.boils ? 95 : p.want;
  p.times.length = 0;
  if (m > want) {
    p.easy = 0; p.hurry = false;
    if (p.gave && m > p.gave.m * 0.94) {
      /* what was given up bought no speed, so take it back: first the fineness, then the detail, then settle for this pace */
      if (++p.gave.n > 1) {
        Object.assign(p, { scale: p.gave.scale, spare: p.gave.spare, gave: null });
        if (++p.stage > 1) { p.stage = 0; p.want = m * 1.2; }
        return resize();
      }
    } else p.gave = { m, n: 0, scale: p.scale, spare: p.spare };
    if (!p.stage && p.scale > floor) {
      if (performance.now() - p.raised < 6000) p.most = p.scale * 0.94;
      p.scale = Math.max(least(), p.scale * clamp(Math.sqrt(want * 0.8 / m), 0.72, 0.93));
    } else if (p.spare < 2) p.spare = Math.min(2, p.spare + 0.35);
    else if (p.scale > floor) p.stage = 0;
    else if (m > 60 && !p.chosen) flip(true);
    resize();
  } else if (!board.boils) {
    p.gave = null;
    if (m < 20) { p.want = 21; p.stage = 0; }
    if (m >= 17.6 || ++p.easy < (p.hurry ? 1 : 6)) return;
    p.easy = 0;
    if (p.spare > 1) p.spare = Math.max(1, p.spare - (p.hurry ? 0.5 : 0.25));
    else if (p.scale < Math.min(1, p.most) - 0.01) { p.scale = Math.min(1, p.most, p.scale * (p.hurry ? 1.25 : 1.12)); p.raised = performance.now(); } else return;
    resize();
  }
}

/* -------------------------------- controls ------------------------------- */
const keep = {
  get(k, other) { try { return JSON.parse(localStorage.getItem(`unfinished-city.${k}`)) ?? other; } catch (e) { return other; } },
  set(k, v) { try { localStorage.setItem(`unfinished-city.${k}`, JSON.stringify(v)); } catch (e) { /* private window */ } },
};
function flip(on) { board.boils = on; pace.times.length = 0; }
/* the board as the controls see it, with what the page has to know as well */
const face = {
  control: (id) => board.control(id),
  set_control(id, v) {
    if (id === 'flip') { flip(!!v); pace.chosen = true; return; }
    board.set_control(id, v);
    if (id === 'resolution') fit.fresh = true;
    if (id === 'rate') pace.times.length = 0;
  },
  act: (id, luck) => board.act(id, luck),
  news: () => board.news(),
};
const other = (id) => () => face.set_control(id, +!board.control(id));
const hand = hands({
  canvas: page, scene: () => board, stick: $('stick'),
  keys: { Space: other('hold'), KeyN: other('night'), KeyB: other('flip'), KeyL: () => board.act('sun', 0), KeyH: () => controls.toggle(), KeyF: () => controls.fill() },
  digit: (n) => face.set_control('sheet', n - 1),
  used: () => { board.touch(); controls?.quiet(4000); },
  tap: () => controls?.tapped(),
});

/* the lettering, the paper and the address follow what lies on the board, whoever changed it */
const shown = { sheet: -1, name: '' };
function follow() {
  root.classList.toggle('night', board.night);
  desk.classList.toggle('bare', board.control('border') === 1);
  const name = names[board.control('sheet')] ?? 'Free flight';
  if (name !== shown.name) say(shown.name = name);
  if (board.sheet !== shown.sheet) { shown.sheet = board.sheet; address(); }
}
addEventListener('hashchange', () => { const i = asked(); if (board && location.hash !== own && i >= 0 && i !== board.next) board.turn_to(i); });

/* --------------------------------- a frame ------------------------------- */
let last = 0, leaf = -1;
function loop(now) {
  requestAnimationFrame(loop);
  if (!board || document.hidden) { last = now; board?.rest(); return; } /* there is no board while the graphics card is away */
  if (board.boils) { const k = Math.floor(now / 83.4); if (k === leaf) return; leaf = k; } /* a flip-book has twelve leaves a second */
  else if (!board.due(now)) return;
  const ms = Math.max(now - last, 0), time = new Date(); last = now; /* the first frame may date from while the city was being built */
  board.tell_time(time.getHours() + time.getMinutes() / 60 + 0.001); /* whole minutes, safe from rounding */
  hand.look(); board.play(Math.min(ms, 120) / 1000); follow(); controls.look(now);
  if (fit.fresh) resize();
  if (board.still()) { pace.times.length = 0; tell_speed(now, false); return; }
  keepPace(ms); board.draw(); tell_speed(now, true);
}
/* once a second, for whoever tries the page on another device */
const speed = { from: 0, frames: 0 };
function tell_speed(now, drew) {
  speed.frames += drew;
  if (now - speed.from < 1000) return;
  const rate = Math.round(speed.frames * 1000 / (now - speed.from));
  controls.info('speed', `${rate ? `${rate} drawings a second` : 'Resting: nothing moves'}, ${page.width}\u00a0×\u00a0${page.height}\u00a0pixels`);
  Object.assign(speed, { from: now, frames: 0 });
}

/* ------------------------------- beginnings ------------------------------ */
function tell(text) { $('note-text').textContent = text; $('note').hidden = false; $('name').hidden = true; if (controls) document.querySelector('.panel').hidden = true; }
const breath = () => new Promise((done) => { requestAnimationFrame(() => setTimeout(done, 0)); });

/* a browser may take the graphics card away, from a tab in the background for one: then the same sheet is drawn again, seen from the
   same place if the reader had flown somewhere */
let fell = -Infinity;
async function lost() {
  while (!board) await breath(); /* it was gone before the board was there */
  const { sheet, holds, flies } = board, { free } = JSON.parse(board.state()), often = performance.now() - fell < 60000;
  board.free(); board = null; fell = performance.now();
  try {
    if (often) throw new Error('the graphics card was lost twice within a minute');
    await open(sheet, (fresh) => { Object.assign(fresh, { holds, flies }); if (free) fresh.place(...free); });
  } catch (e) { console.error(e); tell('The graphics card let go of the page. Reload to draw it again.'); }
}
async function open(first, ready = () => {}) {
  const opened = await Board.open(page, first, calm, lost);
  ready(opened); board = opened;
  controls.restore(['sheet', 'hold', 'fly']); /* these it knows already */
  resize(); hand.size(); board.draw(); last = performance.now();
}

async function begin() {
  if (!(await navigator.gpu?.requestAdapter().catch(() => null))) return tell('This scene is drawn with WebGPU, which this browser or its graphics card does not offer. A current Chrome, Edge or Safari usually does.');
  layout(); new ResizeObserver(layout).observe(desk);
  pace.scale = clamp(Math.sqrt((touch ? 1.5e6 : 2.6e6) / (fit.w * fit.h * dense() ** 2)), least(), 1); pace.spare = touch ? 1.5 : 1;
  try {
    const [about] = await Promise.all([fetch('scene.json').then((r) => r.json()), init()]);
    names = Board.names(); await breath();
    controls = panel({ about, scene: () => board && face, canvas: page, keep });
    hand.lift(controls.up, controls.down);
    await open(Math.max(0, asked()));
  } catch (e) { console.error(e); return tell('Something went wrong while setting out the city. Reloading usually fixes it.'); }
  page.classList.add('on'); follow(); requestAnimationFrame(loop);
  controls.say(touch ? 'Drag to look around, spread two fingers to look closer. Push in the lower left to leave the sheet and fly. Tap the picture to see it without the controls.'
    : 'Drag to look around, scroll to look closer. W, A, S and D leave the sheet and fly. Click the picture, or press H, to see it without the controls.', 14000);
}
/* for looking at it from outside, as the tests do */
window.city = { get board() { return board; }, get names() { return names; }, pace, fit, resize, get controls() { return controls; } };
begin();
