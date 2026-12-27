// What the visitor sees around the canvas and does with it. The city itself is in Rust.
const $ = id => document.getElementById(id);
const limit = (x, a, b) => Math.min(b, Math.max(a, x));
const canvas = $('view');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const small = Math.min(innerWidth, innerHeight) < 560;

const FIRST = 7;
const PLACES = {
  river: ['River', 'Laying out the river city'],
  harbour: ['Harbour', 'Building the harbour'],
  hills: ['Hills', 'Raising the hills'],
  islands: ['Islands', 'Linking the islands'],
  canals: ['Canals', 'Digging the canals'],
  mountains: ['Mountains', 'Raising the mountains'],
};
const NAMES = Object.keys(PLACES);
const LIGHTS = ['day', 'golden', 'night'];

// For tests: a script that runs before this one can set TABLETOP = {still: true, place, seed, mode, light, phone}.
// The page then does not move by itself.
const wanted = globalThis.TABLETOP ?? {};
const phone = wanted.phone ?? matchMedia('(pointer: coarse)').matches;
const state = { mode: wanted.mode ?? 0, light: wanted.light ?? 'day', views: [], busy: false, paused: false };
let city;

/* ───────── before there is a city ───────── */

function say(text, share) {
  $('stage').textContent = text;
  $('fill').style.width = `${Math.round(share * 100)}%`;
  $('bar').setAttribute('aria-valuenow', Math.round(share * 100));
}
/** Lets the browser draw what has been said. */
const breath = () => new Promise(r => requestAnimationFrame(() => setTimeout(r)));

function fail(text) {
  document.body.classList.remove('ready');
  $('stage').textContent = text;
  $('bar').hidden = true;
}
/** Place and number of a city from the link: #harbour-7. */
function linked() {
  const m = /^#([a-z]+)-(\d{1,6})$/.exec(location.hash);
  const place = m && (m[1] === 'city' ? 'river' : m[1]);
  return NAMES.includes(place) ? [place, +m[2]] : null;
}

/* ───────── size: fewer pixels where the graphics card is slow ───────── */

// `work`: how long the graphics card takes for a frame. A browser that saves power shows fewer frames than it could:
// that alone does not make the card slow.
const pace = { last: 0, frames: 0, slow: 0, fast: 0, scale: 1, work: 0, timed: false };

function size() {
  const most = phone ? 1.1e6 : 2.6e6, w = canvas.clientWidth || innerWidth, h = canvas.clientHeight || innerHeight;
  let k = Math.min(devicePixelRatio || 1, 2);
  k *= Math.min(1, Math.sqrt(most / (w * h * k * k))) * pace.scale;
  return [w, h].map(n => Math.max(2, Math.round(n * k)));
}
function resize() {
  const [w, h] = size();
  if (w === canvas.width && h === canvas.height) return;
  [canvas.width, canvas.height] = [w, h];
  city.resize(w, h);
}
function adapt(ms) {
  const p = pace;
  if (p.frames < 30 || ms > 400 || city.busy()) return;
  if (ms > 24 && p.work > 20) {
    p.slow++;
    p.fast = 0;
  } else if (p.work < 9) {
    p.fast++;
    p.slow = Math.max(0, p.slow - 1);
  } else p.slow = Math.max(0, p.slow - 0.5);
  if (p.slow > 28 && p.scale > 0.5) {
    p.scale = Math.max(0.5, p.scale * 0.86);
    p.slow = 0;
  } else if (p.fast > 400 && p.scale < 1) {
    p.scale = Math.min(1, p.scale * 1.08);
    p.fast = 0;
  }
}

function time() {
  if (pace.timed) return;
  pace.timed = true;
  const start = performance.now();
  city.settled().then(() => {
    pace.work = performance.now() - start;
    pace.timed = false;
  });
}

function frame(now) {
  if (city.lost()) return fail('The graphics driver stopped responding. Reload the page to rebuild the city.');
  const ms = now - pace.last;
  pace.last = now;
  if (!document.hidden) {
    try {
      resize();
      city.frame(Math.min(ms, 60) / 1000);
      time();
    } catch (e) {
      console.error(e);
      return fail('The city has stopped. Reload the page to rebuild it.');
    }
    pace.frames++;
    adapt(ms);
  }
  requestAnimationFrame(frame);
}

/* ───────── buttons and panels ───────── */

const press = (sel, on) => document.querySelectorAll(sel).forEach(b => b.setAttribute('aria-pressed', on(b)));

function closePanels() {
  document.querySelectorAll('.pop').forEach(p => { p.hidden = true; });
  press('[data-pop]', () => false);
}
function setMode(mode) {
  state.mode = mode;
  press('[data-mode]', b => +b.dataset.mode === mode);
  document.body.dataset.look = mode;
  city.set_style(mode);
}
function setLight(light) {
  state.light = light;
  press('[data-light]', b => b.dataset.light === light);
  city.set_light(light);
}
/** Traffic, people, ships and clouds stand still; one can still look round. */
function setPaused(on) {
  state.paused = on;
  city.set_paused(on);
}
function setHidden(on) {
  document.body.classList.toggle('bare', on);
  if (!on) return;
  closePanels();
  $('show').focus();
}
/** Says what there is in this city, and offers its views. */
function describe() {
  const n = [...city.counts()].map(v => v.toLocaleString('en'));
  press('[data-place]', b => b.dataset.place === city.place);
  $('facts').textContent = `${PLACES[city.place][0]} ${city.seed}: ${n[0]} buildings, ${n[1]} trees, ${n[2]} vehicles, ${n[3]} people`;
  const list = city.views(), buttons = [];
  for (let i = 0; i < list.length; i += 2) {
    const b = document.createElement('button');
    b.type = 'button';
    b.id = `view-${list[i]}`;
    b.textContent = list[i + 1];
    b.onclick = () => {
      city.fly(list[i], 2.6);
      if (small) closePanels();
    };
    buttons.push(b);
  }
  $('views').replaceChildren(...buttons);
}
/** Another place, or a new city in the same one. */
async function go(place, seed, words = PLACES[place][1]) {
  closePanels();
  if (state.busy) return;
  if (place === city.place && seed === city.seed) return city.fly('overview', 2.2);
  state.busy = $('new').disabled = true;
  $('toast').textContent = words;
  $('toast').hidden = false;
  await breath();
  try {
    city.go(place, seed);
    describe();
    try {
      history.replaceState(null, '', `#${place === 'river' ? 'city' : place}-${seed}`);
    } catch { /* not allowed inside some other pages */ }
  } finally {
    state.busy = $('new').disabled = false;
    $('toast').hidden = true;
  }
}

function listen() {
  document.querySelectorAll('[data-mode]').forEach(b => { b.onclick = () => setMode(+b.dataset.mode); });
  document.querySelectorAll('[data-light]').forEach(b => { b.onclick = () => setLight(b.dataset.light); });
  document.querySelectorAll('[data-map]').forEach(b => {
    b.onclick = () => {
      city.set_map(+b.dataset.map);
      press('[data-map]', x => x === b);
    };
  });
  document.querySelectorAll('[data-pop]').forEach(b => {
    b.onclick = () => {
      const panel = $(b.dataset.pop), open = panel.hidden;
      closePanels();
      panel.hidden = !open;
      b.setAttribute('aria-pressed', open);
    };
  });
  $('blur').oninput = e => {
    city.set_blur(+e.target.value);
    $('blurOut').textContent = +e.target.value || 'off';
  };
  $('drift').checked = !calm;
  $('drift').onchange = e => city.set_drift(e.target.checked);
  $('places').replaceChildren(...NAMES.map((k, i) => {
    const b = document.createElement('button'), picture = document.createElement('span');
    b.type = 'button';
    b.id = `place-${k}`;
    b.dataset.place = k;
    picture.style.backgroundPositionX = `${i / (NAMES.length - 1) * 100}%`;
    b.append(picture, PLACES[k][0]);
    b.onclick = () => go(k, FIRST);
    return b;
  }));
  $('new').onclick = () => go(city.place, 1000 + Math.floor(Math.random() * 9000), 'Cutting out a new city');
  $('hide').onclick = () => setHidden(true);
  $('show').onclick = () => setHidden(false);
  addEventListener('hashchange', () => {
    const l = linked();
    if (l) go(...l);
  });
  addEventListener('keydown', e => {
    if (e.repeat || e.target.matches('input') || e.metaKey || e.ctrlKey || e.altKey) return;
    const k = e.key.toLowerCase();
    if (k === 'm') setMode(1 - state.mode);
    else if (k === 'l') setLight(LIGHTS[(LIGHTS.indexOf(state.light) + 1) % 3]);
    else if (NAMES[k - 1]) go(NAMES[k - 1], FIRST);
    else if (k === ' ' && !e.target.matches('button')) {
      setPaused(!state.paused);
      e.preventDefault();
    } else if (k === 'h') setHidden(!document.body.classList.contains('bare'));
    else if (k === 'escape') {
      closePanels();
      setHidden(false);
    }
  });
}

/* ───────── fingers, mouse and keys on the picture ───────── */

const fingers = new Map();
/** Middle, distance and angle of two fingers when they last moved. */
let pinch = null;
let moved = 0;

/** Where in the picture, from 0 to 1 from the upper left. */
function spot(x, y) {
  const r = canvas.getBoundingClientRect();
  return [(x - r.left) / r.width, (y - r.top) / r.height];
}
function ping(x, y) {
  const p = $('ping');
  p.style.left = `${x}px`;
  p.style.top = `${y}px`;
  p.classList.remove('go');
  void p.offsetWidth;
  p.classList.add('go');
}
function twoFingers() {
  const [a, b] = [...fingers.values()], dx = b[0] - a[0], dy = b[1] - a[1], high = canvas.clientHeight;
  const next = { x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2, far: Math.max(1, Math.hypot(dx, dy)), turn: Math.atan2(dy, dx) };
  if (pinch) {
    const turn = next.turn - pinch.turn;
    city.zoom(limit(pinch.far / next.far, 0.8, 1.25), ...spot(next.x, next.y));
    city.orbit(Math.atan2(Math.sin(turn), Math.cos(turn)), 0);
    city.pan((next.x - pinch.x) / high, (next.y - pinch.y) / high);
  }
  pinch = next;
}
function touch() {
  canvas.addEventListener('pointerdown', e => {
    canvas.setPointerCapture(e.pointerId);
    fingers.set(e.pointerId, [e.clientX, e.clientY]);
    [moved, pinch] = [0, null];
    city.hold(true);
    closePanels();
  });
  canvas.addEventListener('pointermove', e => {
    const p = fingers.get(e.pointerId);
    if (!p) return;
    const dx = e.clientX - p[0], dy = e.clientY - p[1];
    moved += Math.abs(dx) + Math.abs(dy);
    [p[0], p[1]] = [e.clientX, e.clientY];
    if (fingers.size > 1) twoFingers();
    else if (moved > 5) {
      if (e.buttons & 2 || e.shiftKey || e.ctrlKey) city.pan(dx / canvas.clientHeight, dy / canvas.clientHeight);
      else city.orbit(-dx * 0.0045, dy * 0.0036);
    }
  });
  const up = e => {
    if (fingers.delete(e.pointerId) && e.type === 'pointerup' && moved < 6 && !fingers.size) {
      if (city.pick(...spot(e.clientX, e.clientY))) ping(e.clientX, e.clientY);
    }
    pinch = null;
    city.hold(fingers.size > 0);
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('contextmenu', e => e.preventDefault());
  canvas.addEventListener('dblclick', e => city.visit(...spot(e.clientX, e.clientY)));
  canvas.addEventListener('wheel', e => {
    e.preventDefault();
    city.zoom(Math.exp(limit(e.deltaY, -120, 120) * (e.ctrlKey ? 0.008 : 0.0014)), ...spot(e.clientX, e.clientY));
  }, { passive: false });

  // ahead, right, turn, back, up, fast
  const ways = {
    w: [1, 0, 0, 0, 0, 0], arrowup: [1, 0, 0, 0, 0, 0], s: [-1, 0, 0, 0, 0, 0], arrowdown: [-1, 0, 0, 0, 0, 0],
    d: [0, 1, 0, 0, 0, 0], a: [0, -1, 0, 0, 0, 0], arrowright: [0, 0, 1, 0, 0, 0], arrowleft: [0, 0, -1, 0, 0, 0],
    '-': [0, 0, 0, 1, 0, 0], '+': [0, 0, 0, -1, 0, 0], '=': [0, 0, 0, -1, 0, 0],
    e: [0, 0, 0, 0, 1, 0], q: [0, 0, 0, 0, -1, 0], shift: [0, 0, 0, 0, 0, 1],
  };
  // by key, not by what it types: that may differ when it is let go
  const held = new Map();
  const steer = () => city.steer(...[0, 1, 2, 3, 4, 5].map(i => limit([...held.values()].reduce((sum, way) => sum + way[i], 0), -1, 1)));
  addEventListener('keydown', e => {
    const way = ways[e.key.toLowerCase()];
    if (!way || e.metaKey || e.ctrlKey || e.altKey || e.target.closest?.('input, .pop')) return;
    held.set(e.code, way);
    steer();
    e.preventDefault();
  });
  addEventListener('keyup', e => {
    if (held.delete(e.code)) steer();
  });
  addEventListener('blur', () => {
    held.clear();
    steer();
  });
}

/* ───────── begin ───────── */

/** The original does with WebGL 2: it takes over wherever this version cannot begin. */
const instead = () => location.replace(`original.html${location.hash}`);

async function begin() {
  if (!navigator.gpu || !await navigator.gpu.requestAdapter()) return instead();
  say('Unpacking the city', 0.03);
  const { default: init, Table } = await import('./web.js');
  await init();
  [canvas.width, canvas.height] = size();
  const table = await Table.open(canvas);
  say('Laying out streets and raising buildings', 0.15);
  await breath();
  const [place, seed] = wanted.place ? [wanted.place, wanted.seed ?? FIRST] : linked() ?? ['river', wanted.seed ?? FIRST];
  city = table.build(place, seed, state.light, state.mode, phone, calm);
  document.body.dataset.look = state.mode;
  press('[data-mode]', b => +b.dataset.mode === state.mode);
  press('[data-light]', b => b.dataset.light === state.light);
  listen();
  describe();
  say('Shaping the clouds', 0.5);
  for (let share = 0; share < 1;) {
    share = city.load();
    say('Shaping the clouds', 0.5 + share * 0.45);
    await city.settled();
    await breath();
  }
  touch();
  city.frame(0.016);
  await city.settled();
  if (city.lost() || city.refused()) return instead();
  say('Ready', 1);
  document.body.classList.add('ready');
  globalThis.tabletop = city;
  if (!wanted.still) {
    requestAnimationFrame(t => {
      pace.last = t;
      frame(t);
    });
  }
}
const dock = $('dock');
new ResizeObserver(() => document.documentElement.style.setProperty('--dock', `${dock.offsetHeight}px`)).observe(dock);
begin().catch(e => {
  console.error(e);
  instead();
});
