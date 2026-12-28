'use strict';
const { SCENE, options, open, close, stop, run } = require('./page.js');

const USAGE = `node controls.js [WORD...] [--scene=DIR]

Works the page as a reader would, with its own loop running, and checks that
every button, gesture and key does what it says. Name some of these to run only
those: "touch" for everything on a phone, "mouse keys" for just the keyboard.

  mouse, touch, calm   the reader: at a desk, on a phone, or one who has asked
                       for less motion
  buttons   the drawing appears; Hold, drag, zoom, Light, Night, Flip-book
  pages     Next, Back and Fly
  keys      the whole keyboard
  rest      held still the page stops painting, whatever changes the picture
            wakes it, and fast screens are painted at a steady rate
  mishaps   the page never goes blank while it changes size, and
            draws on after losing the graphics card
  old       a browser without WebGPU: the page says what it needs

That the camera stops short of walls is for the tests in core/tests.`;

const READERS = {
  mouse: { size: '760x520x1', touch: false, calm: false },
  touch: { size: '390x700x1', touch: true, calm: false },
  calm: { size: '760x520x1', touch: false, calm: true },
};
const { flags, words } = options(USAGE, { scene: SCENE });

/* Where each control is: section and name. See ../wallpaper/scene.json */
const PLACES = { hold: ['Sheet', 'hold'], fly: ['Sheet', 'fly'], night: ['Drawing', 'night'], flip: ['Drawing', 'flip'], light: ['Drawing', 'light'] };

/* ------------------------------ a pair of hands ---------------------------- */
function hands(page, reader, ok) {
  const wait = (ms) => page.waitForTimeout(ms);
  const state = () => page.evaluate(async () => {
    /* what is written on the page follows the board with the next picture, and here one takes a while */
    await new Promise((f) => { requestAnimationFrame(() => requestAnimationFrame(f)); });
    const pressed = [...document.querySelectorAll('.toggle')].filter((e) => e.querySelector('button:last-child').matches('[aria-pressed=true]')).map((e) => e.dataset.id);
    return { ...scene.state(), bare: document.body.classList.contains('aside'), name: document.querySelector('#name .sr').textContent, pressed };
  });
  /* Waits for something to become true, for as long as the slowest machine could need.
     `hurry` jumps to the end of a sheet drawing itself. */
  const until = async (test, { hurry = true } = {}) => {
    const end = Date.now() + 120000;
    for (;;) {
      if (hurry) await page.evaluate(() => scene.hurry());
      const s = await state(); if (test(s) || Date.now() > end) return s;
      await wait(120);
    }
  };
  const drawn = () => until((s) => s.phase === 'on');
  const poke = (what) => page[reader.touch ? 'tap' : 'click'](what);
  const tap = async (name) => {
    if (await page.isVisible('.back')) await poke('.back');
    const [section, id] = PLACES[name] ?? ['Sheet', 'sheet'], tab = page.locator('.tabs button', { hasText: section });
    if (await tab.getAttribute('aria-expanded') !== 'true') await poke(`.tabs button:text-is("${section}")`);
    const { next } = await state(), step = { next: 1, back: -1 }[name];
    if (step) await poke(`[data-id=sheet] button:nth-child(${(next + step + 9) % 9 + 1})`);
    else await poke(name === 'light' ? '[data-id=light] button' : `[data-id=${id}] button[aria-pressed=false]`);
    await wait(250); return state(); /* the controls look at the board ten times a second */
  };
  const key = async (code) => { await page.keyboard.press(code); await wait(60); return state(); };
  /* keeps a key down until something has become true */
  const keep = async (code, test) => { await page.keyboard.down(code); const s = await until(test); await page.keyboard.up(code); return s; };
  /* each finger is a list of places it passes through */
  const fingers = async (...paths) => {
    const session = await page.context().newCDPSession(page), send = (type, touchPoints) => session.send('Input.dispatchTouchEvent', { type, touchPoints });
    for (let i = 0; i < paths[0].length; i++) await send(i ? 'touchMove' : 'touchStart', paths.map((p, id) => ({ x: p[i][0], y: p[i][1], id })));
    await send('touchEnd', []);
  };
  return { page, poke, reader, ok, wait, state, until, drawn, tap, key, keep, fingers };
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
    else { await page.mouse.move(640, 150); await page.mouse.down(); await page.mouse.move(540, 130, { steps: 4 }); await page.mouse.up(); }
    s = await state(); ok('dragging looks round', Math.abs(s.yaw - was) > 0.05, `${(s.yaw - was).toFixed(2)} radians`);
    was = s.zoom;
    if (touch) await fingers([[180, 300], [150, 300], [110, 300]], [[220, 300], [250, 300], [290, 300]]); else await page.mouse.wheel(0, -300);
    await wait(200); s = await state(); ok(touch ? 'pinching looks closer' : 'scrolling looks closer', s.zoom < was * 0.95, `${was.toFixed(2)} to ${s.zoom.toFixed(2)}`);

    was = s.sun; await tap('light'); s = await until((s) => !s.turning && s.sun !== was); ok('Light moves the sun', Math.abs(s.sun - was - 0.95) < 1e-6);
    s = await tap('night'); await drawn(); ok('Night', s.night && await page.evaluate(() => getComputedStyle(document.body).backgroundColor === 'rgb(21, 22, 27)')); await drawn();
    s = await tap('night'); ok('and day again', !s.night); await drawn();
    was = (await state()).flip; s = await tap('flip'); ok('Flip-book', s.flip !== was && s.pressed.includes('flip') === s.flip);
    await wait(500); if (s.flip) await tap('flip'); await wait(9000); ok('it stays off once the reader has said so', !(await state()).flip);

    const box = await page.evaluate(() => {
      const r = document.querySelector('.panel').getBoundingClientRect(); return [r.left, r.top, innerWidth - r.right, innerHeight - r.bottom].map(Math.round);
    });
    ok('the controls fit the page', Math.min(...box) >= 0, `margins ${box.join(', ')}`);

    const { scrolls, small } = await page.evaluate(() => {
      const e = document.documentElement, side = (b) => { const r = b.getBoundingClientRect(); return Math.round(Math.min(r.width, r.height)); };
      const small = [...document.querySelectorAll('.panel button')].filter((b) => side(b) && side(b) < 44).map((b) => b.id || b.textContent);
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

  async keys({ page, poke, ok, state, until, drawn, key, keep }) {
    await drawn(); await page.evaluate(() => document.activeElement.blur());
    let s, was;
    await key('Digit2'); s = await until((s) => s.phase === 'on' && s.sheet === 1); ok('2, the second sheet', s.sheet === 1);
    await key('Digit1'); s = await until((s) => s.phase === 'on' && s.sheet === 0); ok('1, the first', s.sheet === 0);
    was = s.yaw; s = await keep('ArrowRight', (s) => s.yaw < was - 0.1); ok('right arrow looks to the right', s.yaw < was - 0.1 && !s.free);
    was = s.yaw; s = await keep('ArrowLeft', (s) => s.yaw > was + 0.1); ok('left arrow to the left', s.yaw > was + 0.1 && !s.free);
    was = s.hold; s = await key('Space'); ok('space holds', s.hold === !was); s = await key('Space'); ok('and lets go', s.hold === was);
    s = await key('KeyN'); ok('N, night', s.night); await key('KeyN');
    was = (await state()).flip; s = await key('KeyB'); ok('B, flip-book', s.flip === !was); if (s.flip) await key('KeyB');
    const full = (on) => page.waitForFunction((on) => !!document.fullscreenElement === on, on, { timeout: 30000 }).then(() => true, () => false);
    await key('KeyF'); ok('F fills the screen', await full(true)); await key('KeyF'); ok('and gives it back', await full(false));
    was = s.sun; await key('KeyL'); s = await until((s) => !s.turning && s.sun !== was); ok('L, light', s.sun !== was);
    s = await key('KeyH');
    const gone = await page.waitForFunction(() => !document.querySelector('.bar').offsetHeight, null, { timeout: 30000 }).then(() => true, () => false);
    ok('H hides the controls', s.bare && gone, `${s.bare ? '' : 'not '}put aside, ${gone ? '' : 'not '}gone`);
    s = await key('KeyH'); ok('and brings them back', !s.bare); s = await key('Escape'); ok('Escape hides them, too', s.bare);
    await page.click('.back');
    await drawn(); s = await keep('KeyW', (s) => s.free); const from = s.me; ok('W lets go of the sheet', s.free && !!from);
    s = await keep('KeyW', (s) => apart(s.me, from) > 4); ok('and flies', apart(s.me, from) > 4, `${apart(s.me, from).toFixed(0)} m`);
    was = s.me[1]; s = await keep('KeyE', (s) => s.me[1] > was + 2); ok('E rises', s.me[1] > was + 2, `${(s.me[1] - was).toFixed(0)} m`);
    if (!s.hold) await key('Space'); was = await state(); s = await keep('KeyE', (s) => s.me[1] > was.me[1] + 2);
    ok('also while time stands still', s.hold && s.world === was.world && s.me[1] > was.me[1] + 2); await key('Space');
    await page.keyboard.press('Tab');
    if (await page.evaluate(() => document.activeElement === document.body)) await page.keyboard.press('Tab'); /* past the end it starts over */
    ok('Tab lands on something', await page.evaluate(() => document.activeElement !== document.body));
    was = (await state()).hold; await poke('.tabs button:text-is("Drawing")');
    await page.focus('[data-id=night] button[aria-pressed=false]'); s = await key('Space'); ok('space on a button presses that button', s.night && s.hold === was);
  },

  async mishaps({ page, ok, state, until, drawn, tap, wait }) {
    await drawn();
    /* looks at the canvas after every frame of the page's own */
    await page.evaluate(() => {
      const canvas = document.querySelector('canvas'), pen = new OffscreenCanvas(9, 9).getContext('2d', { willReadFrequently: true }); window.frames_ = { all: 0, blank: 0, sizes: new Set() };
      const look = () => {
        pen.clearRect(0, 0, 9, 9); pen.drawImage(canvas, 0, 0, 9, 9); frames_.all++; frames_.sizes.add(canvas.width);
        if (pen.getImageData(4, 4, 1, 1).data[0] < 20) frames_.blank++;
        if (!frames_.enough) requestAnimationFrame(look);
      };
      requestAnimationFrame(look);
    });
    for (const [width, height] of [[700, 520], [640, 500], [560, 480], [600, 560], [760, 520]]) { await page.setViewportSize({ width, height }); await wait(500); }
    const { all, blank, sizes } = await page.evaluate(() => { frames_.enough = true; return { ...frames_, sizes: frames_.sizes.size }; });
    ok('changing size it is never blank', !blank && sizes > 3, `${blank} of ${all} frames, ${sizes} sizes`);
    await tap('next'); await tap('night'); await until((s) => s.sheet === s.next); await tap('fly'); await wait(900); const was = await state();
    const lose = () => page.evaluate(() => { const { board } = window.city; window.device.destroy(); return new Promise((done) => { const wait = () => (window.city.board && window.city.board !== board) || !document.getElementById('note').hidden ? done(document.getElementById('note').hidden) : setTimeout(wait, 50); wait(); }); });
    const back = await lose(), now = await page.evaluate(() => { const { board } = window.city, { sheet, night, flies } = board; return { sheet, night, flies, ...JSON.parse(board.state()) }; });
    ok('it draws on after losing the graphics card', back && now.sheet === was.sheet && now.night, `sheet ${was.sheet}, then ${now.sheet}`);
    const far = now.free ? apart(now.free, was.me) : Infinity; ok('from where it had flown to', now.flies && far < 400, `${far.toFixed(0)} m on`);
    ok('and says so when it happens again at once', !(await lose()));
  },

  async old({ page, ok }) {
    const [note, panel, name] = await page.evaluate(() => [document.getElementById('note'), document.querySelector('.panel'), document.getElementById('name')].map((e) => (e?.offsetHeight ? e.textContent : '')));
    ok('it says what it needs', /WebGPU/.test(note), note); ok('and nothing else stands in the way', !panel && !name);
  },

  async rest({ page, ok, wait }) {
    /* its clock is ours: see CLOCK */
    await page.evaluate(() => { window.ours = true; scene.fine(0.2, 2); });
    await page.waitForFunction(() => window.due.length, null, { polling: 100 }); await wait(300); /* the frame that was already on its way is done */
    await page.evaluate(() => {
      let now = performance.now(); scene.pose(0, 14, { hold: false });
      window.pass = (frames, ms = 16.67) => { const was = scene.painted(); while (frames--) { now += ms; for (const f of window.due.splice(0)) f(now); } return scene.painted() - was; };
    });
    const pass = (frames, ms) => page.evaluate(([n, ms]) => window.pass(n, ms), [frames, ms]);
    /* the controls stand still with our clock, so ask the board which way a switch goes */
    const click = (name) => page.evaluate((name) => {
      const on = scene.state()[name], buttons = document.querySelectorAll(`[data-id=${name}] button`);
      return buttons[on ? 0 : buttons.length - 1].click();
    }, name);
    const wakes = async (what, change, frames = 6) => {
      await change(); const n = await pass(frames); await page.evaluate(() => scene.hurry());
      await pass(200); const after = await pass(5); ok(`${what} wakes it, then it rests again`, n > 0 && !after, `${n} of ${frames} frames, then ${after}`);
    };
    let n = await pass(12); ok('running, it paints every frame', n === 12);
    await click('hold'); n = await pass(40); ok('held, it stops after a few', n >= 5 && n < 14, `${n} of 40`);
    n = await pass(20); ok('and stays stopped', !n);
    await wakes('looking round', () => page.evaluate(() => scene.look(0.1)));
    await wakes('looking closer', () => page.evaluate(() => scene.zoom(0.8)));
    await wakes('Light', () => click('light'), 4);
    await wakes('Night', () => click('night'), 4);
    await wakes('leaving out the border', () => page.evaluate(() => document.querySelector('[data-id=border] button[aria-pressed=false]').click()));
    await wakes('a new page size', () => page.evaluate(() => scene.fine(0.25, 2)));
    await wakes('Flip-book', () => click('flip'), 20);
    await click('flip'); await click('hold'); n = await pass(10); ok('let go, it runs again', n === 10);
    for (const [rate, want] of [[60, 60], [90, 90], [120, 60], [144, 72]]) {
      await pass(rate, 1000 / rate); /* it first has to find out how fast the screen is */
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
const RUNS = ['touch rest', 'mouse keys', 'mouse buttons', 'touch buttons', 'calm buttons', 'calm keys', 'mouse pages', 'touch pages', 'calm pages', 'mouse mishaps', 'mouse old'];
const chosen = RUNS.filter((name) => words.every((w) => name.split(' ').includes(w)));
if (!chosen.length) { console.log(USAGE); process.exit(2); }

run(async () => {
  let faults = 0;
  const one = async (name) => {
    const [who, what] = name.split(' '), reader = READERS[who], lines = []; let bad = 0;
    const ok = (text, good, seen = '') => { if (!good) bad++; lines.push(`  ${good ? 'ok  ' : 'FAIL'} ${text}${seen ? ` (${seen})` : ''}`); };
    try {
      const page = await open({ ...reader, scene: flags.scene, old: what === 'old', first: what === 'rest' && CLOCK, complain: (text) => { if (!/lost twice/.test(text)) ok(text, false); } }); /* mishaps loses the card twice */
      /* the least work the page can do, so that software rendering keeps up */
      if (what !== 'old') await page.evaluate(() => scene.fine(0.3, 2));
      await CHECKS[what](hands(page, reader, ok));
      await close(page);
    } catch (e) { ok(`stopped short: ${e.message.split('\n')[0]}`, false); }
    faults += bad; console.log(`${name}: ${bad ? `${bad} FAULTS` : 'all fine'}\n${lines.join('\n')}`);
  };
  const queue = [...chosen]; /* three at a time */
  await Promise.all([1, 2, 3].map(async () => { while (queue.length) await one(queue.shift()); }));
  console.log(`\n${chosen.length} runs: ${faults ? `${faults} faults` : 'all fine'}`);
  return !faults;
});
