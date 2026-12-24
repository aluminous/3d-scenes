// node tools/numbers.mjs <folder of the original's modules> <output folder> [part ...]
//
// Runs the WebGL original without drawing anything, and writes down what it works out: grounds, shapes, and how things
// move in a few scripted scenes. core/examples/numbers.rs does the same with the Rust core, and compare.py compares the two.
// A file "name.K.f32" holds rows of K numbers.

import fs from 'node:fs';
import path from 'node:path';

const [js, out, ...parts] = process.argv.slice(2);
const load = (name) => import(path.resolve(js, name));
const { rng, m4, v3 } = await import(path.resolve(js, 'math.js'));
let dice = rng(1);
Math.random = () => dice(); // the modules take a copy of this when they load
const shuffle = (seed) => { dice = rng(seed); };

const { finish } = await load('work.js');
const { bakeGround } = await load('terrain.js');
const { CUBES } = await load('cubes.js');
const { World } = await load('world.js');
const { QUALITY, longSpacing, shortSpacing } = await load('renderer.js');
const { buildYacht, bakeField } = await load('yacht.js');
const { Camera } = await load('camera.js');
const { Picker } = await load('pick.js');

fs.mkdirSync(out, { recursive: true });
const write = (name, width, list) => fs.writeFileSync(path.join(out, `${name}.${width}.f32`), Float32Array.from(list));
const wanted = (part) => !parts.length || parts.includes(part);
const model = (name, m) => {
  write(`${name}-position`, 3, m.position);
  write(`${name}-normal`, 3, m.normal);
  write(`${name}-paint`, m.paint.length * 3 === m.position.length ? 1 : 4, m.paint);
  if (m.rig) write(`${name}-rig`, 4, m.rig);
  write(`${name}-index`, 3, m.index);
};

const yacht = buildYacht(), field = bakeField(yacht);
if (wanted('yacht')) {
  model('yacht', yacht);
  write('field', 1, field.data);
  write('field-box', 3, [...field.dim, ...field.min, ...field.size]);
}

const quality = process.env.QUALITY ?? 'medium', q = QUALITY[quality];
for (const cube of CUBES) {
  if (!wanted(cube.id)) continue;
  shuffle(5);
  const baked = finish(bakeGround(q.terrain, cube));
  write(`${cube.id}-ground`, 4, baked.data);
  if (baked.tint) write(`${cube.id}-tint`, 4, baked.tint);
  const place = { ...cube, baked, life: null, kinds: [] };
  if (cube.fill) {
    place.life = finish(cube.fill(place, quality));
    place.kinds = place.life.kinds;
    place.kinds.forEach((k, i) => model(`${cube.id}-kind${i}`, k.model));
  }
  const world = new World(place, { modes: q.modes, grid: longSpacing(q), gridB: shortSpacing(q) });
  const { boat } = world;

  // What is seen of the world at every frame of a scene
  let rows, copies;
  const frames = (n, each = () => {}) => {
    for (let i = 0; i < n; i++) {
      each(i);
      world.advance(1 / 60);
      rows.push(world.time, ...boat.pos, ...boat.v, ...boat.w, ...boat.R, boat.afloat, boat.throttle, boat.rudder, world.wash, ...world.lean, world.heightAt(0.3, -2), world.heightAt(-3, 3), world.spray.count, world.splashCount);
      world.splashCount = 0;
      if (i % 10 === 0 && world.life) {
        world.life.show(world, 0.004);
        place.kinds.forEach((k, j) => {
          for (let c = 0; c < k.count; c++) {
            const copy = k.data.slice(c * 20, c * 20 + 20);
            if (k.uniforms.uRig === 2) copy[3] %= 2 * Math.PI; // the port sends whole strokes of the tail no longer
            copies.push(j, ...copy);
          }
        });
      }
    }
  };
  const scene = (name, act) => {
    rows = [];
    copies = [];
    act();
    write(`${cube.id}-${name}`, 29, rows);
    if (world.life) write(`${cube.id}-${name}-copies`, 21, copies);
  };

  world.setSea(cube.sea, true);
  for (let i = 0; i < 20; i++) world.advance(1 / 20);
  scene('arrive', () => {
    world.arrive();
    frames(480);
  });

  // The camera under a few drags, and what lies under a grid of points on the screen
  const camera = new Camera(), picker = new Picker(world, field), views = [], picks = [];
  Object.assign(camera, { base: cube.base, peak: cube.peak ?? null });
  const look = (n, dx, dy) => {
    for (let i = 0; i < n; i++) {
      if (dx || dy) camera.turn(dx, dy);
      camera.held = !!(dx || dy);
      camera.update(1 / 60);
      const { proj, view, eye } = camera.matrices(), clip = m4.mul(proj, view);
      views.push(...eye, ...clip.filter((_, i) => i % 4 !== 2), camera.moving, ...camera.flat(0.6, -0.8), ...camera.screen(0.6, -0.8));
    }
    for (let y = 0.5; y < 24; y++)
      for (let x = 0.5; x < 24; x++) {
        const { ro, rd } = camera.ray((camera.w * x) / 24, (camera.h * y) / 24), back = m4.rigidInv(world.matrix());
        const ray = { ro: m4.point(back, ro), rd: m4.dir(back, rd) }, hit = picker.at(ray, 0.05);
        const at = hit ? hit.point ?? [hit.x, hit.y, hit.z] : [0, 0, 0], level = picker.level(ray, 0.2);
        picks.push(hit ? { yacht: 1, water: 2 }[hit.kind] : 0, ...at, ...level, world.life?.find(world, ray) ? 1 : 0);
      }
  };
  for (const [w, h, left, right, top, bottom] of [[1280, 800, 28, 28, 40, 26], [390, 844, 12, 12, 190, 260]]) {
    camera.home();
    camera.layout(w, h, { left, right, top, bottom });
    look(1, 0, 0);
    look(12, 6, 4);
    camera.scale(1.8);
    look(40, 0, 0);
    look(20, -20, 14);
    look(30, 0, 0);
    look(30, 0, -40);
    look(20, 0, 0);
  }
  write(`${cube.id}-views`, 20, views);
  write(`${cube.id}-picks`, 8, picks);

  const { tank, seaA, seaB } = world.ocean.pack(0.004);
  write(`${cube.id}-tank`, 2, Array.from(tank).filter((_, i) => i % 4 < 2));
  write(`${cube.id}-sea-a`, 4, seaA);
  write(`${cube.id}-sea-b`, 4, seaB);
  write(`${cube.id}-flow`, 4, world.flow);
  shuffle(6);
  world.reset();
  scene('play', () => {
    world.touch(1, -2, 1);
    frames(40, (i) => world.move(1, -2 + 0.08 * i, 1 + 0.6 * Math.sin(i / 6)));
    world.lift(1);
    world.setLean(0.7, -0.4);
    frames(80);
    world.setLean(0, 0);
    frames(20);
    world.grabBoat([...boat.pos]);
    world.dragBoat([0.5, 1.6, -1]);
    frames(60);
    world.dropBoat();
    frames(60);
    world.keys = { throttle: 1, rudder: 0.4 };
    frames(80);
    world.keys = { throttle: 0, rudder: 0 };
    world.setSea(0.8);
    world.shake(0.7);
    world.setPull(0.1, -0.05);
    frames(60);
    world.setPull(0, 0);
    world.wanted = { dir: [0.6, -0.8], power: 0.9 };
    frames(80);
    world.wanted = null;
    frames(240);
  });
  if (!world.life) continue;
  shuffle(7);
  world.reset();
  const found = [];
  const poke = (at) => { // from right above
    const it = world.life.find(world, { ro: [at[0], 8, at[2]], rd: v3.norm([0.001, -1, 0.0007]) });
    found.push(it ? 1 : 0);
    if (it) world.life.poke(world, it);
    frames(30);
  };
  scene('poke', () => {
    frames(10);
    for (const k of place.kinds)
      for (let c = 0; c < Math.min(k.count, 2); c++) {
        const d = k.data.subarray(c * 20), rig = k.uniforms.uRig;
        if (rig) poke(rig === 1 ? [d[3], d[7], d[11]] : [d[4], d[5], d[6]]);
      }
    for (let i = 0; i < 16; i++) poke([-3.6 + 2.4 * (i % 4), 0, -3.5 + 2.3 * Math.floor(i / 4)]);
    for (const [x, z] of [[2.2, 2.4], [-1, 3], [3.2, -1.5], [-2.9, 1.7]]) { // takes hold of a floe, if there is one
      world.touch(2, x, z);
      frames(50, (i) => world.move(2, x + 0.02 * i, z));
      world.lift(2);
      frames(20);
    }
  });
  write(`${cube.id}-found`, 1, found);
}
