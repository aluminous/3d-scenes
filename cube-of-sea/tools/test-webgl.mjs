// node tools/test-webgl.mjs [folder] [part ...]
//
// Uses the WebGL original as people do and checks that it follows: ../webgl, or the folder given. The parts, which can also
// be named by their beginnings:
//   mouse-sand, mouse-reef, mouse-deep, mouse-ice   the yacht, the water, the view, the animals and the choice of a cube
//   touch-sand, touch-reef, touch-deep, touch-ice   the same with a finger, on a phone
//   race, switch, keys, lose, calm                  the page with its own clock: four quick choices, a look at every cube,
//                                                   the keyboard, loss of the graphics, a wish for less motion
//   fits                                            the layout in many sizes of the window. Loads the web font

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { hand, lit, notice, open, ready, run, say, serve, until } from './browser.mjs';

const [first, ...rest] = process.argv.slice(2), given = first && fs.existsSync(path.join(first, 'index.html'));
const site = await serve(given ? first : fileURLToPath(new URL('../webgl', import.meta.url)));

// ---------------------------------------------------------------- hands on

/** In the page: puts the yacht at anchor, stops the drawing, and finds things. slack: how far a hand may miss the yacht */
async function prepare(slack) {
  const { app } = await import('/js/main.js'), { m4 } = await import('/js/math.js');
  await app.start;
  const { renderer, world, camera, controls: { picker }, place: { life } } = app;
  Object.assign(window, { app, life });
  renderer.draw = renderer.keep = renderer.waves = renderer.updateFoam = () => {};
  world.route = null;
  world.boat.reset();
  go(3);
  const ray = (x, y) => {
    const { ro, rd } = camera.ray(x, y), back = m4.rigidInv(world.matrix());
    return { ro: m4.point(back, ro), rd: m4.dir(back, rd) };
  };
  window.under = (x, y) => picker.at(ray(x, y), slack);
  window.creature = (x, y) => {
    const found = life?.find?.(world, ray(x, y));
    return found && under(x, y)?.kind !== 'yacht' ? found : null;
  };
  // Where a creature shows that passes a test, as soon as enough of it does
  window.meet = (name, test, enough = 1) => {
    for (let i = 0; i < 40; i++) {
      const at = spot((x, y) => { const c = creature(x, y); return c && test(c); });
      if (at?.size >= enough) return at;
      go(0.5);
    }
    throw new Error(`the ${name} did not show for 20 seconds`);
  };
}

/** Takes everything in a cube in hand. */
async function handle(cube, touch) {
  const [w, h] = touch ? [390, 844] : [1280, 800];
  const page = await open(`${site}?quality=low&cube=${cube}`, { size: [w, h], touch, only: cube });
  const ask = (test, a) => page.evaluate(test, a), wait = (seconds) => ask((s) => go(s), seconds);
  const { down, move, up, tap, swipe } = await hand(page, touch);
  await ask(prepare, touch ? 0.2 : 0.05);

  await down(await ask(() => spot((x, y) => under(x, y)?.kind === 'yacht')));
  await wait(0.9);
  const high = await ask(() => app.world.boat.pos[1]);
  await up();
  await wait(2.5);
  const [low, upright] = await ask(() => [app.world.boat.pos[1], app.world.boat.R[4]]);
  say(high > 0.8 && low < 0.6 && upright > 0.9, 'the yacht is lifted to', high, 'and lands at', low, 'upright', upright);

  const water = () => ask(() => spot((x, y) => under(x, y)?.kind === 'water'));
  const felt = () => ask(() => app.world.fingers.size), { x, y } = await water();
  await down({ x, y });
  await wait(0.1);
  const during = await felt();
  await move({ x: x + 60, y: y + 10 });
  await wait(0.5);
  await up();
  await wait(0.2);
  const after = await felt();
  say(during === 1 && after === 0, 'the water feels', during, 'finger, then', after);

  const from = await ask(() => app.camera.az);
  await down({ x: w * 0.93, y: h * 0.62 });
  await move({ x: w * 0.93 - 120, y: h * 0.62 });
  await wait(0.2);
  await up();
  const turned = (await ask(() => app.camera.az)) - from;
  say(Math.abs(turned) > 0.05, 'dragging beside the block turns the view by', turned);
  await ask(() => { app.camera.home(); go(1.5); });

  const cursor = async (at, name) => {
    if (touch) return; // a finger has none
    await move(at);
    const shape = await page.getAttribute('#scene', 'data-cursor');
    say(shape === 'water', 'the cursor over the', name, 'is that of', shape);
  };
  await animals[cube]?.({ ask, wait, water, cursor, down, move, up, tap });

  // From here on the other cubes may be built
  await ask(async () => { for (const c of (await import('/js/cubes.js')).CUBES) if (!app.places[c.id]) c.ready = null; });
  const comes = async (id, how) => {
    await until(page, (id) => app.place.id === id, id);
    await wait(1);
    const [now, hint] = await ask(() => [app.place.id, document.getElementById('hint').textContent === app.place.hint]);
    say(now === id && hint, how, 'chooses', now, hint ? 'with its hint' : 'without its hint');
  };
  const other = cube === 'reef' ? 'ice' : 'reef', key = `${cubes.indexOf(cube) + 1}`;
  await swipe?.({ x: 360, y: 560 }); // Chromium would swallow a tap that follows at once if the page did not see to it
  await page[touch ? 'tap' : 'click'](`#cubes label:has([value=${other}])`);
  await comes(other, 'a tile');
  await page.keyboard.press(key);
  await comes(cube, `key ${key}`);
}

const animals = {
  async reef({ ask, wait, cursor, tap }) {
    const turtle = await ask(() => meet('turtle', (c) => c.turtle, 7));
    await cursor(turtle, 'turtle');
    await tap(turtle);
    await wait(1 / 30);
    const fear = await ask(() => life.turtle.fear);
    say(fear > 1, 'tapping the turtle gives it a fright of', fear);

    await tap(await ask(() => meet('first school', (c) => life.schools[0].fish.includes(c.fish))));
    await wait(0.2);
    const mean = await ask(() => life.schools[0].fish.reduce((sum, { fear }, _, { length }) => sum + fear / length, 0));
    say(mean > 0.25, 'tapping a school gives its fish a fright of', mean);
  },

  async deep({ ask, wait, water, cursor, down, move, up, tap }) {
    const whale = await ask(() => meet('whale', () => true, 21));
    await cursor(whale, 'whale');
    await tap(whale);
    const modes = await ask(() => {
      const seen = new Set([life.whale.mode]);
      for (let i = 0; i < 90 && !seen.has('fly'); i++) {
        go(0.2);
        seen.add(life.whale.mode);
      }
      return [...seen];
    });
    say(modes.includes('charge') || modes.includes('fly'), 'tapping the whale takes it from', modes.join(' to '));

    const { x, y } = await water(), gap = () => ask(() => {
      const [{ x, z }] = app.world.fingers.values();
      return Math.min(...life.pod.all.map(({ body: { pos } }) => Math.hypot(pos[0] - x, pos[1], pos[2] - z)));
    });
    await down({ x, y });
    await wait(0.05);
    const far = await gap(), gaps = [];
    for (let i = 0; i < 24; i++) {
      await move({ x: x + 30 * Math.cos(i), y: y + 15 * Math.sin(i) });
      await wait(0.3);
      gaps.push(await gap());
    }
    await up();
    const near = Math.min(...gaps), mean = gaps.slice(12).reduce((sum, gap) => sum + gap / 12, 0);
    const stay = mean < 2.2; // on their rounds they only pass by
    say(near < 1.3 && stay, 'stirring the water brings the dolphins from', far, 'to', near, 'and keeps them at', mean);
  },

  async ice({ ask, wait, cursor, down, up, tap }) {
    const bird = await ask(() => meet('penguins', ({ bird }) => bird && ['stand', 'walk'].includes(bird.mode)));
    const running = () => ask(() => life.all.filter((b) => b.fear !== undefined || b.haste > 1).length), calm = await running();
    await cursor(bird, 'penguin');
    await tap(bird);
    await wait(1 / 30);
    const scared = await running();
    say(scared > calm, 'tapping a penguin sets', scared - calm, 'running');

    // The floe of whose edge the most can be pressed
    const [edge, i] = await ask(() => life.floes.map((floe, i) => [spot((x, y) => {
      const hit = under(x, y);
      if (hit?.kind !== 'water') return false;
      const [u, v] = floe.local(hit.x, hit.z), l = Math.hypot(u, v);
      return l > 0.55 && l < 0.85 && u > 0.3 && !creature(x, y);
    }), i]).reduce((a, b) => (b[0]?.size > (a[0]?.size ?? 0) ? b : a)));
    const level = await ask((i) => life.floes[i].tilt, i);
    await down(edge);
    const [tilt, held] = await ask((i) => {
      let most = 0;
      for (let k = 0; k < 12; k++) {
        go(0.1);
        most = Math.max(most, life.floes[i].tilt);
      }
      return [most, [...app.world.fingers.values()].some((f) => f.held)];
    }, i);
    await up();
    say(held && tilt > level + 0.08, 'pressing a floe tips it from', level, 'to', tilt);

    const wall = await ask(() => meet('iceberg', (c) => c.wall)), lumps = () => ask(() => life.lumps.length), few = await lumps();
    await tap(wall);
    await wait(0.5);
    const many = await lumps();
    say(many > few, 'tapping the iceberg makes', few, 'lumps', many);
  },
};

// ---------------------------------------------------------------- with its own clock

/** Opens the page and lets it run. */
async function watch(calm) {
  const page = await open(`${site}?quality=low`, { size: [420, 500], live: true, calm });
  await page.evaluate(async () => {
    const { app, draw } = await import('/js/main.js');
    await app.start;
    Object.assign(window, { app, draw, frames: 0 });
    const { renderer } = app, paint = renderer.draw;
    renderer.draw = function (now) { paint.call(this, now); frames++; };
  });
  return page;
}
const shows = (page, id) => until(page, (id) => app.place.id === id && !app.fade, id);
const colour = (page) => page.evaluate(() => look(() => draw(0)));

const live = {
  async race() {
    const page = await watch(); // the other cubes are still being built
    for (const key of '2343') {
      await page.keyboard.press(key);
      await page.waitForTimeout(60);
    }
    await shows(page, 'deep');
    await page.waitForTimeout(1500);
    const id = await page.evaluate(() => app.place.id), tile = await page.inputValue('#cubes :checked');
    const busy = await page.locator('.busy').count(), wins = id === 'deep' && tile === 'deep' && !busy;
    say(wins, 'the last of four quick choices wins:', id, 'with the tile', tile, 'and', busy, 'busy');
  },

  async switch() {
    const page = await watch();
    const built = await page.evaluate(async () => { await app.rest; return Object.keys(app.places).length; });
    say(built === 4, built, 'cubes are ready');
    for (const id of ['reef', 'deep', 'ice', 'sand', 'deep', 'reef']) {
      const before = await page.evaluate(() => frames);
      await page.keyboard.press(`${cubes.indexOf(id) + 1}`);
      const there = await shows(page, id), c = await colour(page);
      const [drawn, error] = await page.evaluate((before) => [frames - before, app.gl.getError()], before);
      say(there && drawn > 0 && !error && lit(c), id, 'comes in', drawn, 'frames, mean colour', c, 'error', error);
    }
  },

  async keys() {
    const page = await watch(), ask = (test, a) => page.evaluate(test, a);
    await page.keyboard.press('3');
    await shows(page, 'deep');
    /** Holds a key until a test holds, which is told what was before. */
    const hold = async (key, value, test) => {
      const before = await ask(value);
      await page.keyboard.down(key);
      const ok = await until(page, test, before);
      await page.keyboard.up(key);
      return [ok, 'from', before, 'to', await ask(value)];
    };
    await ask(() => app.world.reset()); // while it arrives, the yacht speeds up by itself
    const [drives, ...speeds] = await hold('w', () => app.world.boat.speed, (was) => app.world.boat.speed > was + 1);
    say(drives, 'W speeds the yacht up', ...speeds);
    const [turns, ...angles] = await hold('ArrowRight', () => app.camera.az, (was) => Math.abs(app.camera.az - was) > 0.2);
    say(turns, 'arrow right turns the view', ...angles);
    await page.keyboard.press('+');
    say(await until(page, () => app.camera.zoom > 1.1), 'plus zooms to', await ask(() => app.camera.zoom));

    await page.keyboard.press(' ');
    const stopped = await ask(() => app.world.time);
    await page.waitForTimeout(1000);
    say(await ask((then) => app.paused && app.world.time - then < 0.2, stopped), 'space pauses');
    await page.keyboard.press('4');
    const there = await shows(page, 'ice'), c = await colour(page);
    say(there && lit(c) && (await ask(() => app.paused)), 'another cube shows and stays paused, mean colour', c);
    const time = await ask(() => app.world.time);
    await page.keyboard.press(' ');
    say(await until(page, (then) => app.world.time > then, time), 'space goes on');

    await page.focus('#cubes :checked');
    await page.keyboard.press('ArrowLeft');
    const back = await shows(page, 'deep'), ring = await page.$('#cubes .seen');
    say(back && ring, 'an arrow key on the tiles chooses the one before,', ring ? 'with' : 'without', 'a ring around it');
  },

  async lose() {
    const page = await watch();
    await page.evaluate(() => app.rest);
    await page.keyboard.press('4');
    await shows(page, 'ice');
    const before = await colour(page);
    await page.evaluate(() => {
      window.graphics = app.gl.getExtension('WEBGL_lose_context');
      graphics.loseContext();
    });
    await page.waitForTimeout(700);
    const said = await notice(page);
    say(said, 'without its graphics it says:', said);
    await page.evaluate(() => graphics.restoreContext());
    const back = await ready(page);
    await page.waitForTimeout(2500);
    const id = await page.evaluate(() => app.place.id), after = await colour(page);
    const same = after.every((v, i) => Math.abs(v - before[i]) < 25);
    say(back && id === 'ice' && same, id, 'is back, mean colour', before, 'and now', after);
    await page.keyboard.press('2');
    const there = await shows(page, 'reef'), c = await colour(page), error = await page.evaluate(() => app.gl.getError());
    say(there && !error && lit(c), 'then comes the reef, mean colour', c, 'error', error);
  },

  async calm() {
    const page = await watch(true), paused = () => page.evaluate(() => app.paused);
    say(await paused(), 'it starts paused');
    await page.evaluate(() => app.rest);
    for (const [key, id] of [['2', 'reef'], ['4', 'ice']]) {
      await page.keyboard.press(key);
      const there = await shows(page, id);
      await page.waitForTimeout(400);
      const c = await colour(page);
      say(there && lit(c) && (await paused()), id, 'shows and stays paused, mean colour', c);
    }
  },
};

// ---------------------------------------------------------------- layout

const SIZES = `320x568 320x480 360x560 360x640 360x740 375x667 390x560 390x660 390x844 412x700 412x915 430x932 480x800 520x800
  559x900 560x700 600x860 700x500 700x800 768x1024 820x600 900x700 1024x640 1280x800 1920x1080 568x320 640x360 667x375 740x360
  780x330 844x390 844x300 844x290 932x430 1000x470`.split(/\s+/);

/** In the page: what overlaps, leaves the window or runs out of its place, with this hint and this name for the sea. */
function faults([hint, sea]) {
  const $ = (id) => document.getElementById(id), all = (what) => [...document.querySelectorAll(what)], out = new Set();
  const box = (el) => el.getBoundingClientRect(), text = (el) => {
    const range = document.createRange();
    range.selectNodeContents(el);
    return range.getBoundingClientRect();
  };
  const seen = (el) => getComputedStyle(el).clipPath === 'none'; // the rest is there for screen readers
  $('hint').textContent = hint;
  $('sea-name').textContent = sea;
  const things = Object.entries({
    title: all('h1').filter(seen).map(text), hint: [text($('hint'))], tile: all('#cubes label').map(box),
    button: all('#tools button').map(box), panel: all('.plate').map(box), phone: [box($('phone'))],
  });
  things.forEach(([name, boxes], i) => {
    for (const a of boxes) {
      if (a.left < 0 || a.top < 0 || a.right > innerWidth || a.bottom > innerHeight) out.add(`${name} leaves the window`);
      for (const [other, others] of things.slice(i + 1)) for (const b of others) {
        const x = Math.min(a.right, b.right) - Math.max(a.left, b.left);
        const y = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
        if (x > 1 && y > 1) out.add(`${name} and ${other} overlap by ${x.toFixed()}x${y.toFixed()}`);
      }
    }
  });
  const beyond = text($('sea-name')).right - box($('weather')).right;
  if (beyond > -1) out.add(`${sea} leaves its panel by ${beyond.toFixed()}`);
  for (const label of all('#cubes label')) for (const name of [...label.querySelectorAll('span')].filter(seen)) {
    if (text(name).width > box(label).width + 4) out.add(`${name.textContent} is wider than its tile`);
  }
  return [...out];
}

async function fits() {
  const page = await open(site, { block: /main\.js/ }); // only the page around the scene
  const fonts = await page.evaluate(async () => {
    const found = ['', 'italic '].map((style) => document.fonts.load(`${style}16px "Libre Caslon Text"`).catch(() => []));
    return (await Promise.all(found)).filter((faces) => faces.length).length;
  });
  say(fonts === 2, 'the web font is there in', fonts, 'of 2 styles'); // others are wider or narrower
  const hints = await page.evaluate(async () => {
    const $ = (id) => document.getElementById(id);
    document.body.classList.add('ready');
    $('loading').hidden = true;
    for (const el of [$('phone'), $('share').parentElement]) el.hidden = false; // they are there on some devices only
    return (await import('/js/cubes.js')).CUBES.map((c) => c.hint);
  });
  let layouts = 0, bad = 0;
  for (const size of SIZES) {
    const [width, height] = size.split('x').map(Number);
    await page.setViewportSize({ width, height });
    for (const hint of hints) for (const sea of ['Fresh breeze', 'Strong breeze']) {
      const found = await page.evaluate(faults, [hint, sea]);
      layouts++;
      if (!found.length) continue;
      bad++;
      console.log('    ', size, `"${hint.slice(0, 20)}..."`, sea, found.join(', '));
    }
  }
  say(!bad, bad, 'of', layouts, 'layouts have a fault');
}

const cubes = ['sand', 'reef', 'deep', 'ice']; // in the order of the keys 1 to 4
await run({
  ...Object.fromEntries(cubes.map((cube) => [`mouse-${cube}`, () => handle(cube, false)])),
  ...Object.fromEntries(cubes.map((cube) => [`touch-${cube}`, () => handle(cube, true)])),
  ...live, fits,
}, given ? rest : process.argv.slice(2));
