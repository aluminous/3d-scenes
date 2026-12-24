'use strict';
const { SCENE, options, open, close, stop, run } = require('./page.js');

const USAGE = `node controls.js [WORD...] [--scene=DIR]

Works the page as a reader would, with its own loop running, and checks that
every button, gesture and key does what it says. Name some of these to run only
those: "touch" for everything on a phone, "mouse keys" for just the keyboard.

  mouse, touch, calm   the reader: at a desk, on a phone, or one who has asked
                       for less motion
  buttons   the drawing appears; Hold, drag, zoom, Light, Night, Flip-book, Keys
  pages     Next, Back and Fly
  keys      the whole keyboard
  flight    flown at walls and at the ground, the camera stops short
  rest      held still the page stops painting, whatever changes the picture
            wakes it, and fast screens are painted at a steady rate`;

const READERS = {
  mouse: { size: '760x520x1', touch: false, calm: false },
  touch: { size: '390x700x1', touch: true, calm: false },
  calm: { size: '760x520x1', touch: false, calm: true },
};
const { flags, words } = options(USAGE, { scene: SCENE });

/* ------------------------------ a pair of hands ---------------------------- */
function hands(page, reader, ok) {
  const wait = (ms) => page.waitForTimeout(ms);
  const state = () => page.evaluate(() => {
    const { S } = UC.app, on = (id) => document.getElementById(id);
    return {
      sheet: S.i, next: S.next, phase: S.phase, draw: S.draw, world: S.world, hold: S.hold, night: S.night, flip: S.flip, bare: S.bare,
      fly: S.fly, free: S.free, me: S.me && [S.me.x, S.me.y, S.me.z], yaw: S.look.ty, zoom: S.tz, sun: S.sun[0], turning: !!S.turn,
      slip: !on('slip').hidden, name: document.querySelector('#name .sr').textContent,
      pressed: [...document.querySelectorAll('[aria-pressed=true]')].map((e) => e.id.slice(2)),
    };
  });
  /* Waits for something to become true, for as long as the slowest machine could need.
     `hurry` jumps to the end of a sheet drawing itself. */
  const until = async (test, { hurry = true } = {}) => {
    const end = Date.now() + 120000;
    for (;;) {
      if (hurry) await page.evaluate(() => { const { S } = UC.app; if (S.phase === 'in' && S.clock < 6) S.clock = 6; });
      const s = await state(); if (test(s) || Date.now() > end) return s;
      await wait(120);
    }
  };
  const drawn = () => until((s) => s.phase === 'on');
  const tap = async (name) => { await page[reader.touch ? 'tap' : 'click'](`#b-${name}`); return state(); };
  const key = async (code) => { await page.keyboard.press(code); await wait(60); return state(); };
  /* keeps a key down until something has become true */
  const keep = async (code, test) => { await page.keyboard.down(code); const s = await until(test); await page.keyboard.up(code); return s; };
  /* each finger is a list of places it passes through */
  const fingers = async (...paths) => {
    const session = await page.context().newCDPSession(page), send = (type, touchPoints) => session.send('Input.dispatchTouchEvent', { type, touchPoints });
    for (let i = 0; i < paths[0].length; i++) await send(i ? 'touchMove' : 'touchStart', paths.map((p, id) => ({ x: p[i][0], y: p[i][1], id })));
    await send('touchEnd', []);
  };
  return { page, reader, ok, wait, state, until, drawn, tap, key, keep, fingers };
}
const apart = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

/* ---------------------------------- checks --------------------------------- */
const CHECKS = {
  async buttons({ page, reader: { touch, calm }, ok, wait, state, until, drawn, tap, fingers }) {
    let s = await state(), was;
    ok(calm ? 'the sheet is there at once' : 'the sheet starts to draw itself', s.phase === (calm ? 'on' : 'in'));
    s = await until((s) => s.phase === 'on', { hurry: false }); ok('and is finished', s.phase === 'on' && s.draw === 9);
    if (calm) ok('it starts out held', s.hold && s.pressed.includes('hold'));
    if (s.flip) await tap('flip'); /* a slow machine may have turned it on by itself */

    s = await tap('hold'); ok('Hold', s.hold === !calm && s.pressed.includes('hold') === !calm);
    was = s.world;
    if (calm) { s = await until((s) => s.world > was); ok('time runs', s.world > was); }
    else { await wait(1500); s = await state(); ok('time stands still', s.world === was); }
    await tap('hold');

    was = (await state()).yaw;
    if (touch) await fingers([[200, 300], [150, 290], [100, 280]]);
    else { await page.mouse.move(400, 250); await page.mouse.down(); await page.mouse.move(300, 230, { steps: 4 }); await page.mouse.up(); }
    s = await state(); ok('dragging looks round', Math.abs(s.yaw - was) > 0.05, `${(s.yaw - was).toFixed(2)} radians`);
    was = s.zoom;
    if (touch) await fingers([[180, 300], [150, 300], [110, 300]], [[220, 300], [250, 300], [290, 300]]); else await page.mouse.wheel(0, -300);
    await wait(200); s = await state(); ok(touch ? 'pinching looks closer' : 'scrolling looks closer', s.zoom < was * 0.95, `${was.toFixed(2)} to ${s.zoom.toFixed(2)}`);

    was = s.sun; await tap('light'); s = await until((s) => !s.turning && s.sun !== was); ok('Light moves the sun', Math.abs(s.sun - was - 0.95) < 1e-6);
    s = await tap('night'); ok('Night', s.night && await page.evaluate(() => getComputedStyle(document.body).backgroundColor === 'rgb(21, 22, 27)')); await drawn();
    s = await tap('night'); ok('and day again', !s.night); await drawn();
    was = (await state()).flip; s = await tap('flip'); ok('Flip-book', s.flip !== was && s.pressed.includes('flip') === s.flip);
    await wait(500); if (s.flip) await tap('flip'); await wait(9000); ok('it stays off once the reader has said so', !(await state()).flip);

    s = await tap('keys'); ok('Keys opens', s.slip);
    const box = await page.evaluate(() => {
      const r = document.getElementById('slip').getBoundingClientRect(); return [r.left, r.top, innerWidth - r.right, innerHeight - r.bottom].map(Math.round);
    });
    ok('and fits the page', Math.min(...box) >= 0, `margins ${box.join(', ')}`);
    s = await tap('keys'); ok('and closes', !s.slip);

    const { scrolls, small } = await page.evaluate(() => {
      const e = document.documentElement, side = (b) => { const r = b.getBoundingClientRect(); return Math.round(Math.min(r.width, r.height)); };
      const small = [...document.querySelectorAll('#tools button')].filter((b) => side(b) < 44).map((b) => b.id);
      return { small, scrolls: e.scrollWidth > innerWidth || e.scrollHeight > innerHeight };
    });
    ok('the page does not scroll', !scrolls);
    ok('every button is at least 44 pixels each way', !small.length, small.join(' '));
  },

  async pages({ reader: { calm }, ok, until, drawn, tap }) {
    const first = (await drawn()).name;
    let s = await tap('next'); ok('Next lets go of the sheet', calm ? s.sheet === 1 : s.phase === 'out' && s.next === 1);
    s = await until((s) => s.sheet === 1 && s.phase === 'on'); ok('and brings another', s.sheet === 1 && s.name !== first, s.name);
    await tap('back'); s = await until((s) => s.sheet === 0 && s.phase === 'on'); ok('Back', s.sheet === 0 && s.name === first, s.name);
    s = await tap('fly'); ok('Fly leaves the sheet', s.fly && s.free && s.name === 'Free flight');
    const from = s.me; s = await until((s) => apart(s.me, from) > 4); ok('and moves', apart(s.me, from) > 4, `${apart(s.me, from).toFixed(0)} m`);
    s = await tap('fly'); ok('Fly again stops', !s.fly);
  },

  async keys({ page, ok, state, until, drawn, key, keep }) {
    await drawn(); await page.evaluate(() => document.activeElement.blur());
    let s, was;
    await key('ArrowRight'); s = await until((s) => s.phase === 'on' && s.sheet === 1); ok('right arrow', s.sheet === 1);
    await key('ArrowLeft'); s = await until((s) => s.phase === 'on' && s.sheet === 0); ok('left arrow', s.sheet === 0);
    was = s.hold; s = await key('Space'); ok('space holds', s.hold === !was); s = await key('Space'); ok('and lets go', s.hold === was);
    s = await key('KeyN'); ok('N, night', s.night); await key('KeyN');
    was = (await state()).flip; s = await key('KeyF'); ok('F, flip-book', s.flip === !was); if (s.flip) await key('KeyF');
    was = s.sun; await key('KeyL'); s = await until((s) => !s.turning && s.sun !== was); ok('L, light', s.sun !== was);
    s = await key('KeyH');
    const hidden = () => getComputedStyle(document.getElementById('tools')).visibility === 'hidden';
    ok('H hides the lettering', s.bare && await page.waitForFunction(hidden, null, { timeout: 30000 }).then(() => true, () => false));
    s = await key('Escape'); ok('Escape brings it back', !s.bare);
    s = await key('Shift+Slash'); ok('? opens the list of keys', s.slip); s = await key('Escape'); ok('Escape closes it', !s.slip);
    await drawn(); s = await key('KeyW'); const from = s.me; ok('W lets go of the sheet', s.free && !!from);
    s = await keep('KeyW', (s) => apart(s.me, from) > 4); ok('and flies', apart(s.me, from) > 4, `${apart(s.me, from).toFixed(0)} m`);
    was = s.me[1]; s = await keep('KeyE', (s) => s.me[1] > was + 2); ok('E rises', s.me[1] > was + 2, `${(s.me[1] - was).toFixed(0)} m`);
    await page.keyboard.press('Tab'); ok('Tab lands on something', await page.evaluate(() => document.activeElement !== document.body));
    was = (await state()).hold; await page.focus('#b-night'); s = await key('Space'); ok('space on a button presses that button', s.night && s.hold === was);
  },

  async flight({ page, ok }) {
    await stop(page, 2);
    const flights = [ /* name, metres along the canyon, across it, height, yaw from the canyon's own, pitch, fast */
      ['at the right wall', 2900, 0, 420, -1.5, 0, false], ['at the left wall, fast', 2900, 0, 420, 1.5, 0, true], ['down at the river', 3000, 0, 300, 0, -1, false],
      ['down at the river, fast', 3000, 0, 400, 0, -1.2, true], ['along the canyon', 800, 0, 360, 0, 0, false], ['at a tower from above', 1240, 0.2, 1400, 0.4, -0.5, true],
    ];
    for (const [name, ...from] of flights) {
      const [near, speed] = await page.evaluate(async ([z, across, y, yaw, pitch, fast]) => {
        const { S, E, city, step, paint } = UC.app, gl = E.gl, bearing = Math.atan2(city.gx(z + 260) - city.gx(z), 260);
        E.resize(210, 150, 0.5); if (!S.free) document.getElementById('b-fly').click();
        S.keys.clear(); if (fast) S.keys.add('ShiftLeft'); if (E.pk) E.pk.d = 1e4; /* forget what lay ahead last time */
        const me = { x: city.gx(z) + across * city.gw(z), y, z, yaw: bearing + yaw, pitch, fov: 1.05 };
        Object.assign(S, { phase: 'on', draw: 9, fly: true, vel: [0, 0, 0], me });
        const n = E.mw * E.mh, a = new Uint8Array(n * 4), depths = new Float32Array(n);
        const nearest = () => { /* leaving out the closest 2% of the page, for the odd railing */
          gl.bindFramebuffer(gl.FRAMEBUFFER, E.f.mist); gl.readPixels(0, 0, E.mw, E.mh, gl.RGBA, gl.UNSIGNED_BYTE, a); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
          for (let i = 0; i < n; i++) depths[i] = 2 ** ((a[i * 4 + 2] + a[i * 4 + 3] / 255) / 255 * 16);
          return depths.sort()[Math.floor(n * 0.02)];
        };
        let near = 1e9; for (let i = 0; i < 260; i++) { step(1 / 20); paint(); await new Promise((f) => setTimeout(f, 0)); if (i > 4) near = Math.min(near, nearest()); }
        return [near, Math.hypot(...S.vel)];
      }, from);
      ok(`flown ${name}`, near > 2.5, `never nearer than ${near.toFixed(1)} m, ${speed.toFixed(1)} m/s after 13 s`);
    }
  },

  async rest({ page, ok, wait }) {
    /* its clock is ours: see CLOCK */
    await page.evaluate(() => {
      const { S, E, Q, fit } = UC.app, frame = E.frame.bind(E); let painted = 0, now = performance.now();
      Q.scale = Q.cap = 0.3; E.lod = 2; E.resize(fit.w * 0.2, fit.h * 0.2, 0.2 * fit.unit);
      E.frame = (...a) => { painted++; frame(...a); }; window.ours = true;
      window.pass = (frames, ms = 16.67) => { const was = painted; while (frames--) { now += ms; for (const f of window.due.splice(0)) f(now); } return painted - was; };
    });
    await wait(700);
    await page.evaluate(() => { const { S, E } = UC.app; S.phase = 'on'; S.draw = 9; S.flip = E.boil = false; E.rule = 1.1; });
    const pass = (frames, ms) => page.evaluate(([n, ms]) => window.pass(n, ms), [frames, ms]);
    const click = (name) => page.evaluate((id) => document.getElementById(id).click(), `b-${name}`);
    const wakes = async (what, change, frames = 6) => {
      await change(); const n = await pass(frames); await page.evaluate(() => { const { S } = UC.app; if (S.phase === 'in') S.clock = 6.3; });
      await pass(200); const after = await pass(5); ok(`${what} wakes it, then it rests again`, n > 0 && !after, `${n} of ${frames} frames, then ${after}`);
    };
    let n = await pass(12); ok('running, it paints every frame', n === 12);
    await click('hold'); n = await pass(40); ok('held, it stops after a few', n >= 5 && n < 14, `${n} of 40`);
    n = await pass(20); ok('and stays stopped', !n);
    await wakes('looking round', () => page.evaluate(() => { UC.app.S.look.ty += 0.1; }));
    await wakes('looking closer', () => page.evaluate(() => { UC.app.S.tz *= 0.8; }));
    await wakes('Light', () => click('light'), 4);
    await wakes('Night', () => click('night'), 4);
    await wakes('hiding the lettering', () => page.keyboard.press('KeyH'));
    await wakes('a new page size', () => page.evaluate(() => { const { E, fit } = UC.app; E.resize(fit.w * 0.25, fit.h * 0.25, 0.25 * fit.unit); }));
    await wakes('Flip-book', () => click('flip'), 20);
    await click('flip'); await click('hold'); n = await pass(10); ok('let go, it runs again', n === 10);
    for (const [rate, want] of [[60, 60], [90, 90], [120, 60], [144, 72]]) {
      n = await pass(rate, 1000 / rate); ok(`a second on a ${rate} Hz phone`, Math.abs(n - want) <= 1, `${n} frames`);
    }
  },
};
/* frames wait here until `rest` calls them, at times of its own choosing */
const CLOCK = () => {
  const real = window.requestAnimationFrame.bind(window); window.due = []; window.ours = false;
  window.requestAnimationFrame = (f) => (window.ours ? window.due.push(f) : real(f));
};

/* ----------------------------------- runs ---------------------------------- */
const RUNS = ['touch rest', 'mouse keys', 'mouse buttons', 'touch buttons', 'calm buttons', 'calm keys', 'mouse flight', 'mouse pages', 'touch pages', 'calm pages'];
const chosen = RUNS.filter((name) => words.every((w) => name.split(' ').includes(w)));
if (!chosen.length) { console.log(USAGE); process.exit(2); }

run(async () => {
  let faults = 0;
  const one = async (name) => {
    const [who, what] = name.split(' '), reader = READERS[who], lines = []; let bad = 0;
    const ok = (text, good, seen = '') => { if (!good) bad++; lines.push(`  ${good ? 'ok  ' : 'FAIL'} ${text}${seen ? ` (${seen})` : ''}`); };
    try {
      const page = await open({ ...reader, scene: flags.scene, first: what === 'rest' ? CLOCK : undefined, complain: (text) => ok(text, false) });
      /* the least work the page can do, so that software rendering keeps up */
      await page.evaluate(() => { const { E, Q, fit } = UC.app; Q.scale = Q.cap = 0.3; E.lod = 2; E.resize(fit.w * 0.4, fit.h * 0.4, 0.4 * fit.unit); });
      await CHECKS[what](hands(page, reader, ok));
      ok('no WebGL errors', !(await page.evaluate(() => UC.app.E.gl.getError())));
      await close(page);
    } catch (e) { ok(`stopped short: ${e.message.split('\n')[0]}`, false); }
    faults += bad; console.log(`${name}: ${bad ? `${bad} FAULTS` : 'all fine'}\n${lines.join('\n')}`);
  };
  const queue = [...chosen]; /* three at a time */
  await Promise.all([1, 2, 3].map(async () => { while (queue.length) await one(queue.shift()); }));
  console.log(`\n${faults ? `${faults} faults` : 'all fine'} in ${chosen.length} of ${RUNS.length} runs`);
  return !faults;
});
