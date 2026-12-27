/* ---------------------------------------------------------------------------
   page.js : the sheet on the board, as the reader meets it
   Lettering in the margins, buttons, gestures and keys, and how finely to draw.
   The city itself, the eye and the pencil are in Rust: see ../core and src/.
--------------------------------------------------------------------------- */
import init, { Board } from './city.js';

const $ = (id) => document.getElementById(id);
const root = document.documentElement, sheet = $('sheet'), page = $('page');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const touch = matchMedia('(pointer: coarse)').matches;
const clamp = (x, a, b) => Math.min(Math.max(x, a), b);
const { letter, rng } = UC;

let board = null, names = [];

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
/* an underline for pointing at a word, a ring for one that is switched on */
function marks(button) {
  const w = button.offsetWidth, h = button.offsetHeight, random = rng(w * 31 + h + button.id.length * 7);
  const wobble = (much) => (random() - 0.5) * much, at = (...xy) => xy.map((v) => v.toFixed(1)).join(' ');
  const half = (button.querySelector('.hand')?.getBoundingClientRect().width || w) / 2, cx = w / 2, cy = h / 2, n = 15;
  const ring = Array.from({ length: n + 1 }, (_, i) => {
    const a = -2.2 + i / n * 6.9, wider = 1 + i / n * 0.05;
    return [cx + Math.cos(a) * (half + 9) * wider + wobble(1.6), cy + Math.sin(a) * 13.5 * wider + wobble(1.4)];
  });
  const round = ring.map(([x, y], i) => {
    if (!i) return `M${at(x, y)}`;
    if (i === n) return `L${at(x, y)}`;
    return `Q${at(x, y, (x + ring[i + 1][0]) / 2, (y + ring[i + 1][1]) / 2)}`;
  }).join('');
  const under = `M${at(cx - half, cy + 10 + wobble(2))}Q${at(cx, cy + 10 + wobble(3), cx + half + 2, cy + 9.5 + wobble(2))}`;
  const mark = button.querySelector('.mark') || button.appendChild(document.createElementNS('http://www.w3.org/2000/svg', 'svg'));
  mark.setAttribute('class', 'mark'); mark.setAttribute('viewBox', `0 0 ${w} ${h}`); mark.setAttribute('aria-hidden', 'true');
  mark.innerHTML = `<path class="under" pathLength="1" d="${under}"/><path class="ring" pathLength="1" d="${round}"/>`;
}
function word(button, text) {
  let ink = button.querySelector('.ink');
  if (!ink) { ink = document.createElement('span'); ink.className = 'ink'; button.prepend(ink); }
  letter(ink, text, 10.2, { weight: 0.125, seed: text.length * 77 + text.charCodeAt(0) });
}
function say(text, draw = true) {
  $('name').querySelector('.sr').textContent = text;
  letter($('name').querySelector('.ink'), text, fit.name, { weight: 0.115, draw: draw && !calm, speed: 190, delay: 0.1 });
  squeeze();
}
/* where the name of the sheet and the tools share a line, the tools win */
function squeeze() {
  sheet.classList.remove('tight');
  if (fit.kind !== 'wide' && fit.kind !== 'low') return;
  const name = $('name').getBoundingClientRect(), tools = $('b-back').getBoundingClientRect();
  sheet.classList.toggle('tight', name.right + 14 > tools.left + 11);
}
function slip() {
  const list = touch
    ? [['Drag', 'Look around'], ['Pinch', 'Look closer'], ['Fly', 'Go where you look'], ['Light', 'Move the sun'], ['Back, next', 'Other sheets']]
    : [['Drag, < >', 'Look around'], ['Scroll', 'Look closer'], ['W A S D', 'Fly'], ['Q, E', 'Down, up'], ['Shift', 'Faster'], ['Space', 'Hold still'],
      ['1 - 9', 'Other sheets'], ['L', 'Move the light'], ['N', 'Night'], ['B', 'Flip-book'], ['F', 'Full screen'], ['H', 'Hide the lettering']];
  let widest = 0;
  $('slip-list').replaceChildren(...list.map(([key, what]) => {
    const row = document.createElement('li'), read = document.createElement('span'), a = document.createElement('b'), b = document.createElement('span');
    read.className = 'sr'; read.textContent = `${key.replace('< >', 'left and right arrows').replace(' - ', ' to ')}: ${what}`;
    letter(a, key, 9.4, { weight: 0.12 }); letter(b, what, 9.4, { weight: 0.12 });
    widest = Math.max(widest, +a.firstChild.getAttribute('width'));
    row.append(read, a, b);
    return row;
  }));
  $('slip-list').style.setProperty('--k', `${widest}px`);
}

/* -------------------------------- the sheet ------------------------------ */
const MARGINS = { wide: [30, 30, 30, 66], mid: [22, 50, 22, 56], phone: [13, 44, 13, 92], low: [16, 14, 16, 46] }; /* left, top, right, bottom */
const fit = { kind: '', name: 11.5, w: 1, h: 1, unit: 1, margin: [0, 0, 0, 0], fresh: true };
function layout() {
  const w = sheet.clientWidth, h = sheet.clientHeight;
  if (!w || !h) return;
  const safe = getComputedStyle($('safe')), [sl, st, sr, sb] = ['Left', 'Top', 'Right', 'Bottom'].map((k) => parseFloat(safe[`padding${k}`]) || 0);
  const kind = h < 440 && w > 620 ? 'low' : w >= 1060 ? 'wide' : w >= 560 ? 'mid' : 'phone';
  const [l, t, r, b] = MARGINS[kind], [ml, mt, mr, mb] = [l + sl, t + st, r + sr, b + sb];
  const unit = Math.min(w, h) < 560 ? 0.82 : Math.max(1, Math.sqrt(Math.min(w / 1700, h / 1000)));
  Object.assign(fit, { w, h, unit, margin: [ml, mb, mr, mt] });
  for (const [k, v] of Object.entries({ ml, mt, mr, mb, st, sb })) sheet.style.setProperty(`--${k}`, `${v}px`);
  if (kind === fit.kind) squeeze();
  else {
    const first = !fit.kind;
    Object.assign(fit, { kind, name: { wide: 11.5, mid: 11.5, phone: 9.6, low: 11 }[kind] });
    for (const k in MARGINS) sheet.classList.toggle(k, k === kind);
    const high = { wide: 17, mid: 15, phone: 12, low: 12 }[kind];
    letter($('title').querySelector('.ink'), 'The unfinished city', high, { weight: 0.085, twice: kind !== 'phone', seed: 3, draw: first && !calm, speed: 210 });
    say($('name').querySelector('.sr').textContent, first);
    for (const button of $('tools').querySelectorAll('button')) {
      word(button, (kind === 'phone' && button.dataset.short) || button.dataset.word);
      marks(button);
    }
    slip();
  }
  fit.fresh = true; /* loop() makes the canvas anew just before it draws: one that is resized and not drawn on goes blank */
}

/* how finely to draw: as finely as this machine can keep up with */
const pace = {
  scale: 1, spare: 1, most: 9, want: 21, times: [], stuck: 0, easy: 0, raised: 0,
  gave: null /* what was given up last, and how slow it was then */, stage: 0, hurry: false, chosen: false /* the reader chose the flip-book */,
};
const dense = () => Math.min(window.devicePixelRatio || 1, 2);
const least = () => clamp(Math.sqrt(3.4e5 / (fit.w * fit.h * dense() ** 2)), 0.3, 1);
function resize() {
  fit.fresh = false;
  const d = dense() * pace.scale;
  board.resize(fit.w * d, fit.h * d, d * fit.unit, ...fit.margin.map((m) => m / fit.unit), pace.spare);
}
function keepPace(ms) {
  const p = pace, floor = least() + 0.01;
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
const press = (id, on) => { const b = $(id), text = String(on); if (b.getAttribute('aria-pressed') !== text) b.setAttribute('aria-pressed', text); };
const keys = (on) => { $('slip').hidden = !on; $('b-keys').setAttribute('aria-expanded', on); };
function flip(on) { board.boils = on; pace.times.length = 0; }
function night() { board.night = !board.night; root.classList.toggle('night', board.night); }
function whole() { (document.fullscreenElement ? document.exitFullscreen() : root.requestFullscreen?.())?.catch(() => {}); }
function bare() { const on = sheet.classList.toggle('bare'); board.set_border(!on); keys(false); }
function loosen() { if (board.loosen()) say('Free flight'); }
function fly() { if (!board.flies) { loosen(); board.holds = false; } board.flies = !board.flies; }
const TOOLS = {
  back: () => board.turn_to(board.next + names.length - 1), next: () => board.turn_to(board.next + 1),
  hold: () => { board.holds = !board.holds; }, fly, light: () => board.move_sun(), night,
  flip: () => { flip(!board.boils); pace.chosen = true; }, keys: () => keys($('slip').hidden),
};
const KEYS = { Space: 'hold', KeyL: 'light', KeyN: 'night', KeyB: 'flip', KeyK: 'keys' };
const FLY = ['KeyW', 'KeyA', 'KeyS', 'KeyD', 'KeyQ', 'KeyE', 'ArrowUp', 'ArrowDown'], held = new Set();
const STEER = [...FLY, 'ArrowLeft', 'ArrowRight', 'ShiftLeft', 'ShiftRight'];
const TURN = 1.3; /* page heights a second by which the arrows turn the view, as in the app */

/* the buttons and the name follow what lies on the board, whoever changed it */
const shown = { sheet: -1, next: -1 };
function follow() {
  press('b-hold', board.holds); press('b-fly', board.flies); press('b-night', board.night); press('b-flip', board.boils);
  const { sheet, next } = board, arrived = shown.sheet !== sheet;
  /* on arrival too, for whoever took off while the last sheet was being rubbed out */
  if (shown.next !== next || (arrived && $('name').querySelector('.sr').textContent !== names[next])) say(names[next]);
  Object.assign(shown, { sheet, next });
  if (arrived) address();
}

function hands() {
  const live = (does) => (e) => { if (board) does(e); }; /* there is no board while the graphics card is away */
  for (const [name, does] of Object.entries(TOOLS)) $(`b-${name}`).onclick = live(() => { does(); follow(); });
  const at = new Map(); let gap = 0;
  page.addEventListener('pointerdown', (e) => {
    if (e.button > 0) return;
    at.set(e.pointerId, [e.clientX, e.clientY]); gap = 0;
    page.setPointerCapture(e.pointerId); page.classList.add('held'); keys(false);
  });
  page.addEventListener('pointermove', live((e) => {
    const p = at.get(e.pointerId);
    if (!p) return;
    const dx = e.clientX - p[0], dy = e.clientY - p[1];
    [p[0], p[1]] = [e.clientX, e.clientY]; board.touch();
    if (at.size === 1) board.look(dx / fit.h, dy / fit.h);
    else if (at.size === 2) {
      const [a, b] = [...at.values()], wide = Math.max(Math.hypot(a[0] - b[0], a[1] - b[1]), 1);
      if (gap) board.zoom(gap / wide);
      gap = wide;
    }
  }));
  const up = (e) => { at.delete(e.pointerId); gap = 0; if (!at.size) page.classList.remove('held'); };
  page.addEventListener('pointerup', up); page.addEventListener('pointercancel', up);
  sheet.addEventListener('wheel', live((e) => {
    if ($('slip').contains(e.target)) return;
    e.preventDefault(); board.zoom(Math.exp(clamp(e.deltaY * (e.deltaMode ? 30 : 1), -120, 120) * 0.0016));
  }), { passive: false });
  addEventListener('keydown', live((e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    board.touch();
    if (STEER.includes(e.code)) {
      if (e.code[0] === 'A') e.preventDefault();
      held.add(e.code); if (FLY.includes(e.code)) loosen();
      return follow();
    }
    if (e.repeat || (e.code === 'Space' && e.target instanceof HTMLButtonElement)) return;
    const digit = /^(?:Digit|Numpad)([1-9])$/.exec(e.code);
    if (digit && digit[1] <= names.length) { board.turn_to(digit[1] - 1); follow(); }
    else if (e.code === 'KeyH') bare();
    else if (e.code === 'KeyF') whole();
    else if (e.code === 'Escape') { if (sheet.classList.contains('bare')) bare(); keys(false); }
    else if (KEYS[e.code] || e.key === '?') { e.preventDefault(); TOOLS[KEYS[e.code] || 'keys'](); follow(); }
  }));
  addEventListener('keyup', (e) => held.delete(e.code)); addEventListener('blur', () => held.clear());
  addEventListener('hashchange', live(() => { const i = asked(); if (location.hash !== own && i >= 0 && i !== board.next) { board.turn_to(i); follow(); } }));
}

/* --------------------------------- a frame ------------------------------- */
let last = 0, leaf = -1;
function step(seconds) {
  const on = (...keys) => +keys.some((key) => held.has(key)), left = on('ArrowLeft') - on('ArrowRight');
  if (left) board.look(left * TURN * seconds, 0); /* as a drag would, which takes the picture along: to the right to look left */
  board.step(seconds, on('KeyW', 'ArrowUp') - on('KeyS', 'ArrowDown'), on('KeyD') - on('KeyA'), on('KeyE') - on('KeyQ'), held.has('ShiftLeft') || held.has('ShiftRight'));
  follow();
}
function loop(now) {
  requestAnimationFrame(loop);
  if (!board || document.hidden) { last = now; return; } /* there is no board while the graphics card is away */
  if (board.boils) { const k = Math.floor(now / 83.4); if (k === leaf) return; leaf = k; } /* a flip-book has twelve leaves a second */
  if (touch && now - last < 10.5) return; /* sixty a second is plenty in the hand, and keeps it cool */
  const ms = Math.max(now - last, 0), time = new Date(); last = now; /* the first frame may date from while the city was being built */
  board.tell_time(time.getHours() + time.getMinutes() / 60 + 0.001); /* whole minutes, safe from rounding */
  step(Math.min(ms, 120) / 1000);
  if (fit.fresh) resize();
  if (board.still()) { pace.times.length = 0; return; }
  keepPace(ms); board.draw();
}

/* ------------------------------- beginnings ------------------------------ */
function tell(text) { $('note-text').textContent = text; $('note').hidden = false; $('tools').hidden = $('name').hidden = $('slip').hidden = true; }
const breath = () => new Promise((done) => { requestAnimationFrame(() => setTimeout(done, 0)); });
const script = (src) => new Promise((done, fail) => { document.head.append(Object.assign(document.createElement('script'), { src, onload: done, onerror: fail })); });

/* a browser may take the graphics card away, from a tab in the background for one: then the same sheet is drawn again, seen from the
   same place if the reader had flown somewhere */
let fell = -Infinity;
async function lost() {
  while (!board) await breath(); /* it was gone before the board was there */
  const { sheet, night, boils, holds, flies } = board, { free } = JSON.parse(board.state()), often = performance.now() - fell < 60000;
  board.free(); board = null; fell = performance.now();
  try {
    if (often) throw new Error('the graphics card was lost twice within a minute');
    await open(sheet, (fresh) => { Object.assign(fresh, { night, boils, holds, flies }); if (free) fresh.place(...free); });
  } catch (e) { console.error(e); tell('The graphics card let go of the page. Reload to draw it again.'); }
}
async function open(first, ready = () => {}) {
  const opened = await Board.open(page, first, calm, lost);
  ready(opened); board = opened; resize(); board.draw(); last = performance.now();
}

async function begin() {
  if (!(await navigator.gpu?.requestAdapter().catch(() => null))) { /* an older browser gets the first version, which looks the same */
    for (const name of ['materials', 'builder', 'shaders', 'landmarks', 'city', 'engine', 'traffic', 'sheets', 'app']) await script(`js/${name}.js`);
    return;
  }
  layout(); new ResizeObserver(layout).observe(sheet);
  pace.scale = clamp(Math.sqrt((touch ? 1.5e6 : 2.6e6) / (fit.w * fit.h * dense() ** 2)), least(), 1); pace.spare = touch ? 1.5 : 1;
  try {
    await init(); names = Board.names(); await breath();
    await open(Math.max(0, asked()));
  } catch (e) { console.error(e); return tell('Something went wrong while setting out the city. Reloading usually fixes it.'); }
  page.classList.add('on'); hands(); follow(); requestAnimationFrame(loop);
}
/* for looking at it from outside, as the tests do */
window.city = { get board() { return board; }, get names() { return names; }, pace, fit, resize, step };
begin();
