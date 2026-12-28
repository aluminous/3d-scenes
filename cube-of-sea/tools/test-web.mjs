// node tools/test-web.mjs [part ...]
//
// Uses the port's page as people do and checks that it follows: ../web/dist, which web/build.sh makes. The parts, which can
// also be named by their beginnings:
//   mouse, touch, keys   the yacht, the water, the view, the controls and the choice of a cube
//   switch               a look at every cube
//   lose                 loss of the graphics
//   calm                 a wish for less motion
//   fallback             the WebGL original, in a browser that knows no WebGPU, or where it does not work
//   motion               leaning the block with a phone
// With PICTURES=<folder> in the environment it also saves pictures of the page, one of the end of each part and some more.

import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { hand, lit, notice, open, ready, run, say, serve, until } from './browser.mjs';

const site = await serve(fileURLToPath(new URL('../web/dist', import.meta.url)));
const far = (a, b) => Math.hypot(a.x - b.x, a.y - b.y);
const keep = async (page, name) => {
  if (process.env.PICTURES) await page.screenshot({ path: path.join(process.env.PICTURES, `${name}.png`) });
};

/** In the page: stops the drawing, which paint() does, and the work on the other cubes, which build() does. */
async function prepare() {
  const { app } = await import('/js/main.js');
  await app.start;
  const { draw, work } = app.sea;
  Object.assign(window, {
    app,
    mute: () => { app.sea.draw = app.sea.work = () => {}; },
    paint: () => draw.call(app.sea),
    build: async () => { while (work.call(app.sea, 50)) await new Promise((r) => setTimeout(r)); },
  });
  mute();
  go(3);
}

/** Opens the page with a cube. Returns what the tests do with it. */
async function enter(cube, { touch = false, calm } = {}) {
  const [w, h] = touch ? [390, 844] : [1280, 800];
  const page = await open(`${site}?quality=low&cube=${cube}`, { gpu: 'webgpu', size: [w, h], touch, calm });
  const ask = (test, a) => page.evaluate(test, a), wait = (seconds) => ask((s) => go(s), seconds);
  await ask(prepare);
  return {
    page, ask, wait, w, h, ...(await hand(page, touch)),
    cube: () => ask(() => app.cube.id),
    paused: () => ask(() => app.paused),
    /** Opens a section of the controls, and finds a button or whatever else there is in one of them. */
    tab: (name) => page.locator('.tabs button', { hasText: name })[touch ? 'tap' : 'click'](),
    control: (id, what = 'button') => page.locator(`[data-id=${id}] ${what}`),
    word: async () => { await ask(() => go(0.2)); return ask(() => { const e = document.querySelector('.word'); return e.hidden ? '' : e.textContent; }); },
    cursor: () => page.getAttribute('#scene', 'data-cursor'),
    /** How the block leans, and which way the yacht points on the screen. */
    dials: () => ask(() => { const [right, near, course] = app.sea.dials(); return { right, near, course }; }),
    /** Where the mouse can take hold of the yacht or the water. */
    async find(name) {
      const at = await ask((name) => spot((x, y) => app.sea.under(x, y) === name), name);
      if (!at) throw new Error(`the ${name} is not on the screen`);
      return at;
    },
    /** Does something for some seconds. Returns what was measured before, at the end, and some time after. */
    async hold(measure, seconds, start, end) {
      const before = await measure();
      await start();
      await wait(seconds);
      const during = await measure();
      await end();
      await wait(2.5);
      return [before, during, await measure()];
    },
    /** Draws the next frame. Returns the mean colour of the picture. */
    async picture(name) {
      const colour = await ask(() => { go(1 / 60); return look(paint); });
      await keep(page, name);
      return colour;
    },
  };
}

const parts = {
  async mouse() {
    const { page, ask, wait, w, h, down, move, up, paused, cursor, dials, find, hold, picture, tab, control, word } = await enter('deep');
    const yacht = () => find('yacht'), drag = async (x, y, dx, dy) => {
      await down({ x, y });
      await move({ x: x + dx, y: y + dy });
    };
    const hint = await word();
    await page.keyboard.press('h');
    await wait(6); // until the yacht has arrived
    say(hint && !(await page.isVisible('.bar')), 'H puts the controls aside; the hint was:', hint);
    for (const name of ['yacht', 'water']) {
      await move(await find(name));
      const shape = await cursor();
      say(shape === name, 'the cursor over the', name, 'is that of', shape);
    }
    const [at, high, back] = await hold(yacht, 0.9, async () => down(await yacht()), up);
    const lands = Math.abs(back.y - at.y) < 25;
    say(at.y - high.y > 35 && lands, 'the yacht is lifted from', at.y, 'to', high.y, 'and is back at', back.y);

    const { x, y } = await find('water');
    await drag(x, y, 80, 10);
    await wait(0.5);
    const stirred = await picture('mouse-stir');
    await up();
    await page.waitForTimeout(1600);
    say(!(await word()) && lit(stirred), 'the hint goes after two things tried, mean colour', stirred);

    const [before, turned] = await hold(dials, 0.4, () => drag(w * 0.93, h * 0.62, -120, 0), up);
    const by = turned.course - before.course;
    say(Math.abs(by) > 0.2, 'dragging beside the block turns the view by', by);

    await page.keyboard.down('Shift');
    const [, lean, flat] = await hold(dials, 1, () => drag(x, y, 100, -40), up);
    await page.keyboard.up('Shift');
    const leans = lean.right > 0.3 && lean.near < -0.1 && Math.abs(flat.right) < 0.05;
    say(leans, 'dragging with shift leans the block by', lean.right, lean.near, 'and back to', flat.right);

    await page.mouse.move(w / 2, h / 2);
    const sizes = [];
    for (const turn of [-400, 900]) {
      await page.mouse.wheel(0, turn);
      await wait(1);
      sizes.push((await yacht()).size);
    }
    say(sizes[0] > sizes[1] * 1.3, 'the wheel zooms: the yacht covers', sizes[0], 'places, then', sizes[1]);

    await page.keyboard.press('h');
    await tab('Sea');
    await wait(1);
    const pull = async (pad, to) => {
      const { x, y, width, height } = await page.locator(pad).boundingBox();
      await drag(x + width / 2, y + height / 2, width * to, 0);
    };
    const [, tilted, level] = await hold(dials, 1, () => pull('#tilt', 0.4), up);
    const tilts = tilted.right > 0.6 && Math.abs(level.right) < 0.05;
    say(tilts, 'the tilt pad leans the block by', tilted.right, 'and back to', level.right);
    await ask(() => app.sea.act('reset', 0));
    await wait(3);
    const [from, to] = await hold(yacht, 5, () => pull('#steer', -0.4), up);
    say(far(from, to) > 40, 'the steering pad drives the yacht over', far(from, to), 'pixels');

    await control('waves', 'input').focus();
    await page.keyboard.press('End');
    const sea = await ask(() => app.sea.sea()), name = await control('waves', 'output').textContent();
    say(sea === 1 && name === 'Gale', 'the slider makes the sea', sea, 'and calls it', name);
    await tab('Cube');
    await control('again').click();
    const [off, on] = [0, 1].map((i) => control('still').nth(i));
    await on.click();
    await wait(0.2);
    const stands = await paused(), pressed = await on.getAttribute('aria-pressed');
    await off.click();
    say(stands && pressed === 'true' && !(await paused()), 'the switch pauses and goes on');
    await down({ x: w * 0.93, y: h * 0.3 });
    await up();
    say(!(await page.isVisible('.bar')), 'a click on the picture puts the controls aside');
    await page.click('.back');
    say(await control('still').first().isVisible(), 'and the way back leads to where one was');
    const colour = await picture('mouse');
    say(lit(colour), 'the mean colour at the end is', colour);
  },

  async touch() {
    const { page, ask, wait, down, move, up, swipe, cube, cursor, find, hold, picture, control } = await enter('ice', { touch: true });
    const yacht = () => find('yacht');
    await ask(() => app.controls.toggle()); // our seconds are short: what is held for one counts as a tap, which does the same
    await wait(6);
    const [at, high, back] = await hold(yacht, 0.9, async () => down(await yacht()), up);
    const lands = Math.abs(back.y - at.y) < 15;
    say(at.y - high.y > 15 && lands, 'the yacht is lifted from', at.y, 'to', high.y, 'and is back at', back.y);

    const [small, large] = await hold(yacht, 0.6, async () => {
      const left = { x: 120, y: 330 }, right = { x: 270, y: 330 };
      await down(left);
      await down(left, right);
      for (let i = 0; i < 6; i++) {
        left.x -= 12;
        right.x += 12;
        await move(left, right);
        await wait(0.05);
      }
    }, up);
    say(large.size > small.size * 1.5, 'two fingers zoom: the yacht covers', small.size, 'places, then', large.size);

    await ask(() => app.sea.act('reset', 0));
    await wait(2);
    await down(await ask(() => spot((x, y) => {
      const grip = app.sea.press(9, x, y, 'touch'); // under() is for the mouse, and a finger reaches further
      app.sea.release(9, false);
      return grip === 'water';
    })));
    const grip = await cursor();
    await up();
    await wait(0.3);
    say(grip === 'water', 'a finger on the water holds', grip);
    await ask(() => app.controls.toggle());
    await wait(1);
    await swipe({ x: 360, y: 110 });
    await control('cube').nth(1).tap(); // at once, which Chromium would swallow if the page did not see to it
    await ask(() => build());
    await wait(2);
    const id = await cube(), colour = await picture('touch');
    say(id === 'reef' && lit(colour), 'a button chooses right after a swipe', id, 'mean colour', colour);
  },

  async keys() {
    const { page, ask, wait, cube, paused, dials, find, hold, picture, tab, control, word } = await enter('sand'), { keyboard } = page;
    const yacht = () => find('yacht'), press = (key) => [() => keyboard.down(key), () => keyboard.up(key)];
    await wait(7);
    const [from, to] = await hold(yacht, 3, ...press('w'));
    say(far(from, to) > 40, 'W drives the yacht over', far(from, to), 'pixels');
    await ask(() => app.sea.act('reset', 0));
    await wait(2);
    const [before, turned] = await hold(dials, 1, ...press('ArrowRight')), by = turned.course - before.course;
    say(Math.abs(by) > 0.3, 'arrow right turns the view by', by);
    const small = await yacht();
    for (let i = 0; i < 4; i++) await keyboard.press('+');
    await wait(1);
    const large = await yacht();
    say(large.size > small.size * 1.3, 'plus zooms: the yacht covers', small.size, 'places, then', large.size);

    await keyboard.press(' ');
    say(await paused(), 'space pauses');
    for (let i = 0; i < 4; i++) await keyboard.down(' '); // as a key repeats itself while it is held
    await keyboard.up(' ');
    say(!(await paused()), 'space goes on, once however long it is held');

    await keyboard.press('3');
    await wait(0.5);
    const still = await cube(), chosen = await control('cube', '[aria-pressed=true]').innerText(), news = await word();
    say(still === 'sand' && chosen === 'Deep sea' && news, 'the cube is still', still, 'while', chosen, 'is chosen, and it says:', news);
    await ask(() => {
      delete app.sea.work; // the page does it, between two frames
      while (app.sea.is_late()) go(1 / 60);
      go(0.1);
    });
    say((await cube()) === 'deep' && (await word()) !== news, 'then comes', await cube());

    await ask(() => build());
    await control('cube').nth(3).focus();
    await keyboard.press('Enter');
    await wait(0.1);
    say((await cube()) === 'ice', 'Enter on a button chooses', await cube());
    await control('still').nth(1).focus();
    await keyboard.press('ArrowLeft');
    await wait(0.1);
    say((await cube()) === 'ice', 'an arrow key on a button leaves it at', await cube());
    await keyboard.press(' ');
    say(await paused(), 'space on the switch pauses, once');
    await ask(() => document.activeElement.blur());
    await keyboard.press(' ');
    await tab('Sea');
    await page.focus('#tilt');
    const [, lean, flat] = await hold(dials, 1, ...press('ArrowRight')), leans = lean.right > 0.6 && Math.abs(flat.right) < 0.05;
    say(leans, 'an arrow key on the tilt pad leans the block by', lean.right, 'and back to', flat.right);
    const colour = await picture('keys');
    say(lit(colour), 'the mean colour at the end is', colour);
  },

  async switch() {
    const { page, ask, wait, picture } = await enter('sand');
    await ask(() => build());
    for (const [key, id] of [['2', 'reef'], ['3', 'deep'], ['4', 'ice'], ['1', 'sand'], ['4', 'ice']]) {
      await page.keyboard.press(key);
      const first = await picture(`switch-${id}-first`);
      await wait(4);
      const later = await picture(`switch-${id}`);
      const [now, marked, sea] = await ask(() => [app.cube.id, document.body.dataset.cube, app.sea.sea()]);
      const right = now === id && marked === id && lit(first) && lit(later);
      say(right, `key ${key} shows`, now, 'at sea', sea, 'mean colour', first, 'then', later);
    }
  },

  async lose() {
    const { page, ask, wait, cube, picture } = await enter('sand');
    const browser = await page.context().browser().newBrowserCDPSession();
    await browser.send('Browser.crashGpuProcess');
    await until(page, () => app.sea.is_lost());
    await wait(1 / 60);
    const said = await notice(page);
    say(said, 'without its graphics it says:', said);
    const back = await ready(page);
    await ask(() => mute());
    await wait(1);
    const id = await cube(), colour = await picture('lose');
    say(back && id === 'sand' && lit(colour), id, 'is back, mean colour', colour);
  },

  async calm() {
    const { page, ask, wait, cube, paused, picture } = await enter('sand', { calm: true });
    say(await paused(), 'it starts paused');
    await page.keyboard.press('2');
    await ask(() => build());
    await wait(1);
    const id = await cube(), colour = await picture('calm');
    say((await paused()) && id === 'reef' && lit(colour), id, 'shows and stays paused, mean colour', colour);
  },

  async fallback() {
    const cases = { 'without WebGPU': { gpu: 'old' }, 'without a device': { gpu: 'webgpu', spoil: 'device' }, 'with a shader turned down': { gpu: 'webgpu', spoil: 'shader' } };
    for (const [name, how] of Object.entries(cases)) {
      const page = await open(`${site}?quality=low`, how), there = await ready(page);
      const [webgl, colour] = await page.evaluate(async () => {
        const { app, draw } = await import('/webgl/js/main.js');
        go(0.1);
        return [document.getElementById('scene').getContext('webgl2') === app.gl, look(() => draw(0))];
      });
      await keep(page, 'fallback');
      say(there && webgl && lit(colour), name, 'the WebGL original runs, mean colour', colour);
      await page.close();
    }
  },

  async motion() {
    const { ask, wait, dials, picture, tab, control, word } = await enter('sand', { touch: true });
    const state = () => ask(() => app.motion.state);
    const feel = (right, up, out, times) => ask(async ([x, y, z, times]) => {
      const accelerationIncludingGravity = { x: -9.81 * x, y: -9.81 * y, z: -9.81 * z };
      for (let i = 0; i < times; i++) {
        dispatchEvent(new DeviceMotionEvent('devicemotion', { accelerationIncludingGravity, interval: 16 }));
        go(1 / 60);
        await new Promise((r) => setTimeout(r, 16)); // the page looks at the real time between two of them
      }
    }, [right, up, out, times]);
    await wait(7);
    await tab('Sea');
    await wait(0.2);
    say(await control('motion').last().isVisible(), 'it offers:', await control('motion', '.name').innerText());
    await control('motion').last().tap();
    await feel(0, -0.8, -0.6, 90);
    for (let i = 0; i < 100 && (await state()) !== 'on'; i++) await new Promise((r) => setTimeout(r, 100));
    say((await state()) === 'on', 'after a tap it says:', await word());
    const before = await dials();
    await feel(0.35, -0.75, -0.56, 60);
    const tipped = await dials(), colour = await picture('motion'), leans = tipped.right > before.right + 0.3 && lit(colour);
    say(leans, 'tipping the phone to the right leans the block from', before.right, 'to', tipped.right, 'mean colour', colour);
    await control('motion').first().tap();
    await wait(1);
    const flat = await dials();
    say(Math.abs(flat.right) < 0.05 && (await state()) === 'offered', 'another tap stops that and it leans', flat.right);
  },
};

await run(parts, process.argv.slice(2));
