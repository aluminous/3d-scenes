// The ice: the edge of a snowy shelf, an iceberg that shows a tenth of itself above the water, floes that drift and
// tip, and the penguins that live on them.

import { clamp, ease, mix, smooth, v3 } from './math.js';
import { HALF, GRAVITY } from './ocean.js';
import { noise, softMin } from './terrain.js';
import { Kind, SOLID } from './things.js';
import { Berg, Floe, TALL, berg, bergAt, chunk, collide, floe } from './floes.js';
import { JOINTS, Penguin, penguin } from './penguins.js';
import { intoWater, offYacht } from './reach.js';

/** How far a point is in front of the edge of the shelf; negative on it. */
export function offShelf(x, z) {
  const d = softMin(z + HALF, x + HALF, 1.4);
  // Broken along cracks: a zigzag of flat faces rather than curves
  const zig = (t) => Math.abs(((t % 2) + 2) % 2 - 1) - 0.5;
  const a = 0.9 * zig(x * 0.37 + 0.31 * z + 0.4) + 0.42 * zig(x * 0.93 - 0.71 * z + 0.2) + 0.16 * noise(x * 2.1, z * 2.1);
  return d - 1.75 - 0.75 * a - 0.4 * noise(x * 0.35 + 8, z * 0.35);
}

const bed = (x, z) => -4.7 + 0.36 * noise(x * 0.27 + 15, z * 0.27) + 0.12 * noise(x * 0.9, z * 0.9 + 33);
export function ground(x, z) {
  const d = offShelf(x, z);
  const snow = 0.66 + 0.11 * noise(x * 0.5 + 4, z * 0.5) + 0.05 * noise(x * 1.6, z * 1.6 + 9) - 0.10 * smooth(-0.5, 0, d);
  // Down the cliff, a foot of ice under the water, then a slope of frozen gravel
  const wall = d < 0.16 ? 0.5 - 5.2 * d : -0.33 - 0.55 * (d - 0.16) - 2.4 * Math.max(0, d - 0.42);
  const foot = -2.7 - 0.85 * (d - 1.1);
  return -softMin(-softMin(snow, Math.max(wall, foot), 0.07), -bed(x, z), 0.8);
}

const isIce = (x, z, h) => smooth(-2.75, -2.35, h + 0.5 * noise(x * 0.9 + 2, z * 0.9));
export function relief(x, z, h, slope) {
  const drift = h > 0.4 ? 0.012 * noise(x * 3.1 + 2 * noise(x, z), z * 1.3) : 0;
  return drift + (1 - isIce(x, z, h)) * (0.05 * Math.abs(noise(x * 4.3, z * 4.3)) + 0.025 * noise(x * 11, z * 11));
}
export function tint(x, z, { h, slope, open }) {
  const ice = isIce(x, z, h), steep = smooth(0.6, 1.6, slope), n = noise(x * 1.9, z * 1.9);
  const white = [0.90, 0.94, 0.97], blue = [0.42, 0.74, 0.86], gravel = [0.17, 0.165, 0.16];
  const deep = smooth(0.1, -0.5, h);
  const c = [0, 1, 2].map((k) => mix(gravel[k] * (1 + 0.8 * n) * mix(0.5, 1, open), mix(white[k], blue[k], Math.max(0.75 * steep, 0.8 * deep)), ice));
  return [...c, 1];
}

// ---------------------------------------------------------------- places to stand

const { PI, abs, hypot, max, min, sin, cos, random } = Math;
const UP = [0, 1, 0], STILL_ICE = [0, 0, 0];

/** The way off the shelf from a point. */
function off(x, z) {
  const e = 0.12;
  return v3.norm([offShelf(x + e, z) - offShelf(x - e, z), 0, offShelf(x, z + e) - offShelf(x, z - e)]);
}

/** The shelf as a place for penguins, see penguins.js. Places on it are points of the block. */
class Shelf {
  constructor() {
    this.motion = STILL_ICE;
    this.spots = [];
    for (let x = -4.7; x < 4.75; x += 0.2) for (let z = -4.7; z < 4.75; z += 0.2) {
      const d = offShelf(x, z);
      if (d < -0.26 && d > -1.0) this.spots.push([x, z]);
    }
  }
  at([x, z]) {
    return { pos: [x, ground(x, z), z], up: UP };
  }
  room([x, z]) {
    return -offShelf(x, z) - 0.04;
  }
  out([x, z]) {
    return off(x, z);
  }
  place(x, z) {
    return [clamp(x, -4.8, 4.8), clamp(z, -4.8, 4.8)];
  }
  spot() {
    return this.spots[Math.floor(random() * this.spots.length)];
  }
  nearest(x, z) {
    let best = null, d = 1e9;
    for (const p of this.spots) {
      const l = hypot(p[0] - x, p[1] - z);
      if (l < d) [best, d] = [p, l];
    }
    return best;
  }
}

/** A floe as a place for penguins. Places on it are given in radii from its middle. */
class Raft {
  constructor(floe) {
    this.floe = floe;
  }
  get motion() {
    return this.floe.v;
  }
  at([u, v]) {
    const { R } = this.floe;
    return { pos: this.floe.top(u, v), up: [R[3], R[4], R[5]] };
  }
  room([u, v]) {
    return (0.84 - hypot(u, v)) * this.floe.r;
  }
  /** The nearest way off that ends in open water. */
  out([u, v]) {
    const { R, pos, r } = this.floe, a = Math.atan2(R[2] * u + R[8] * v, R[0] * u + R[6] * v + 1e-6);
    for (let i = 0; i < 16; i++) {
      const b = a + (i % 2 ? 1 : -1) * Math.ceil(i / 2) * 0.4, d = [cos(b), 0, sin(b)], x = pos[0] + d[0] * (r + 0.8), z = pos[2] + d[2] * (r + 0.8);
      if (max(abs(x), abs(z)) < 4.7 && hypot(x - BERG[0], z - BERG[1]) > 1.7 && offShelf(x, z) > 0.7) return d;
    }
    return [cos(a), 0, sin(a)];
  }
  place(x, z) {
    return this.floe.local(x, z);
  }
  spot() {
    const a = random() * 2 * PI, l = 0.58 * Math.sqrt(random());
    return [l * cos(a), l * sin(a)];
  }
}

// ---------------------------------------------------------------- everything on and in the water

const BERG = [2.95, -0.85];
//               x     z     radius  shape
const FLOES = [[-1.65, -1.35, 1.00, 0], [0.5, -2.35, 0.72, 1], [3.1, 3.2, 0.92, 0], [0.9, 3.9, 0.60, 1], [-2.3, 1.0, 0.56, 1], [4.3, 1.5, 0.46, 1], [4.35, -3.2, 0.40, 1]];
const MOST = 18; // lumps of ice

class Ice {
  constructor(models, few) {
    const ice = { rig: SOLID, skin: 3, gloss: [0.7, 0.22, 0.35] };
    this.kinds = [
      new Kind(models.berg, { ...ice, most: 1 }),
      ...models.floes.map((m) => new Kind(m, { ...ice, most: FLOES.length })),
      new Kind(models.chunk, { ...ice, most: MOST }),
      new Kind(models.penguin, { rig: SOLID, most: 18, gloss: [0.4, 0.34, 0], joints: JOINTS }),
    ];
    this.few = few;
    this.shelf = new Shelf();
    this.reset();
  }

  reset() {
    this.berg = new Berg(BERG, 1.24);
    this.floes = FLOES.map(([x, z, r, kind], i) => new Floe({ r, kind, at: [x, z], yaw: i * 1.7 }));
    this.lumps = [];
    for (const [x, z, r] of [[-0.6, -3.0, 0.17], [1.5, -3.1, 0.11], [-3.0, -0.3, 0.13], [4.2, 0.6, 0.15], [2.2, 4.2, 0.12], [-1.4, 2.6, 0.14], [-0.9, -0.2, 0.09]]) this.#lump(r, [x, z]);
    this.rafts = this.floes.filter((f) => f.r > 0.5).map((f) => new Raft(f));
    const { shelf, rafts } = this, birds = [];
    const on = (ice, p) => birds.push(new Penguin(ice, p));
    // A few together on either side of the shelf, and some on the floes
    const some = this.few ? 2 : 1;
    [[-3.9, 0.6], [-4.15, 0.3], [-3.95, -0.1], [-4.4, 0.55], [-0.9, -4.05], [-0.5, -4.2], [-0.75, -4.5], [2.3, -4.15], [2.6, -4.4], [-3.75, 2.9], [-3.6, -3.3], [-3.1, -3.4], [-3.3, -3.75]].forEach(([x, z], i) => { if (i % 3 || some === 1) on(shelf, shelf.nearest(x, z)); });
    on(rafts[0], [0.25, 0.2]);
    on(rafts[0], [-0.2, 0.35]);
    on(rafts[0], [0.05, -0.3]);
    on(rafts[2], [0.1, -0.2]);
    on(rafts[2], [-0.35, 0.15]);
    this.all = birds;
    this.time = 0;
    birds.forEach((b, i) => { if (i % 4 === 3 || i === 6) b.wait = 0.6 * i; }); // these go first
  }
  #lump(r, at, y = null, v = STILL_ICE) {
    const f = new Floe({ r, tall: r * 1.7, at, yaw: random() * 6, kind: -1 });
    if (y !== null) {
      f.pos[1] = y;
      f.v = v;
      f.w = [6 * random() - 3, 6 * random() - 3, 6 * random() - 3];
      f.under = 0;
    }
    f.age = 0;
    this.lumps.push(f);
    if (this.lumps.length > MOST) this.lumps.shift();
    return f;
  }

  press(ocean) {
    for (const f of this.floes) f.weigh(ocean);
  }

  live(world, dt) {
    const bodies = [...this.floes, ...this.lumps], n = Math.ceil(dt * 90 - 1e-6), h = dt / n;
    this.time += dt;
    for (let i = 0; i < n; i++) {
      this.berg.step(world, h);
      for (const f of bodies) f.step(world, h);
      for (const g of world.fingers.values()) if (g.held) this.#push(g, h);
      collide(world, bodies, (x, z) => offShelf(x, z), this.berg);
    }
    // Lumps melt away once there are many of them
    this.lumps = this.lumps.filter((f) => {
      f.age += dt;
      if (this.lumps.length > 9 && f.age > 40) f.shrink(0.004 * dt);
      return f.r > 0.03;
    });
    const m = Math.ceil(dt * 60 - 1e-6);
    for (let i = 0; i < m; i++) for (const p of this.all) p.live(world, dt / m, this);
  }

  // ------------------------------------------------ for the penguins

  /** Where the birds in the water are off to: two loose groups. */
  goal(bird) {
    const t = this.time * 0.4 + (this.all.indexOf(bird) % 2) * 2.6;
    return [2.5 * sin(t) - 0.2, -1.35 + 0.55 * sin(t * 1.37), 2.6 * cos(t * 0.83) + 0.9];
  }
  /** Bends a way through the water round the iceberg, the shelf, the floes and the yacht. */
  clear(p, want, world) {
    const w = [...want], dx = p[0] - this.berg.pos[0], dz = p[2] - this.berg.pos[2], d = hypot(dx, dz) || 1;
    const gap = d - mix(1.5, 0.5, smooth(-1.4, -3.3, p[1]));
    if (gap < 0.6) for (const [k, s] of [[0, dx], [2, dz]]) w[k] += (s / d) * (0.6 - gap) * 3.2;
    const wall = offShelf(p[0], p[2]) - 0.1 - 0.35 * max(0, -p[1] - 0.6);
    if (wall < 0.6) {
      const o = off(p[0], p[2]);
      for (const k of [0, 2]) w[k] += o[k] * (0.6 - wall) * 3;
    }
    if (p[1] > -0.75) {
      for (const f of this.floes) if (hypot(p[0] - f.pos[0], p[2] - f.pos[2]) < f.r + 0.25) w[1] -= (p[1] + 0.75) * 5;
      if (offYacht(world, p) < 0.4) w[1] -= (p[1] + 0.75) * 5;
    }
    return v3.norm(w);
  }
  /** The floe that a falling bird comes down on, if there is one. */
  under(p, size) {
    for (const ice of this.rafts) {
      const at = ice.place(p[0], p[2]);
      if (ice.room(at) > 0.08 && p[1] < ice.at(at).pos[1] + 0.15 * size) return { ice, p: at };
    }
    return null;
  }
  /** A place to climb out for a bird in the water, with clear water in front of it. */
  perch(bird) {
    for (let i = 0; i < 12; i++) {
      const raft = random() < 0.45 && this.rafts[Math.floor(random() * this.rafts.length)];
      let ice = this.shelf, p, into;
      if (raft) {
        if (raft.floe.tilt > 0.15 || this.all.filter((o) => o.ice === raft && !o.wet).length > 3.2 * raft.floe.r) continue;
        ice = raft;
        p = [0, 0];
        into = v3.norm([raft.floe.pos[0] - bird.pos[0], 0, raft.floe.pos[2] - bird.pos[2]]);
      } else {
        const [x, z] = this.shelf.spot(), o = off(x, z);
        p = [x + o[0] * (-offShelf(x, z) - 0.32), z + o[2] * (-offShelf(x, z) - 0.32)];
        into = v3.mul(o, -1);
      }
      const at = ice.at(p).pos, dip = v3.mad([at[0], 0, at[2]], into, -2.2), out = v3.mad([at[0], 0, at[2]], into, -1.1);
      if (max(abs(dip[0]), abs(dip[2])) > 4.4 || max(abs(at[0]), abs(at[2])) > 4.6 || offShelf(dip[0], dip[2]) < 0.45) continue;
      const free = (q, room) => hypot(q[0] - this.berg.pos[0], q[2] - this.berg.pos[2]) > 1.5 + room && offYachtFlat(this.world, q) > room + 0.2 && this.floes.every((f) => (raft && f === raft.floe) || hypot(q[0] - f.pos[0], q[2] - f.pos[2]) > f.r + room);
      if (!free(out, 0.12) || !free(dip, 0)) continue;
      return { ice, p, from: into };
    }
    return null;
  }

  // ------------------------------------------------ for people

  /** Takes hold of a floe at a point of the water. Returns null if there is none. */
  catch(world, x, z) {
    for (const f of [...this.floes, ...this.lumps]) {
      const at = f.local(x, z);
      if (hypot(...at) * f.r < f.r * 0.95 + (f.r < 0.3 ? 0.1 : 0)) return { floe: f, at: at.map((v) => clamp(v, -0.85, 0.85)), age: 0 };
    }
    return null;
  }
  /** A finger on a floe weighs it down and pulls it along. */
  #push(finger, dt) {
    const { floe: f, at } = finger.held, p = f.top(...at);
    finger.held.age += dt;
    const m = f.mass, a = (k, to) => clamp((to - p[k]) * 42 - f.v[k] * 9, -16, 16) * m;
    f.press(at, [a(0, finger.tx), -0.34 * GRAVITY * m * smooth(0, 0.25, finger.held.age), a(2, finger.tz)], dt);
  }

  /** What a ray meets: a penguin, or a wall of ice that a piece can break off. */
  find(world, ray) {
    const bent = intoWater(ray);
    let best = null, near = 1e9;
    for (const b of this.all) {
      const { ro, rd } = b.wet && bent ? bent : ray, t = v3.dot(v3.sub(b.pos, ro), rd), far = v3.len(v3.sub(b.pos, ray.ro));
      if (t > 0 && far < near && v3.len(v3.sub(v3.mad(ro, rd, t), b.pos)) < b.size * 0.5) [best, near] = [{ bird: b }, far];
    }
    if (best) return best;
    // Straight on until it runs into the berg or the cliff
    const { ro, rd } = ray, c = this.berg.pos;
    let t = rd[1] < 0 ? max(0, (1.7 - ro[1]) / rd[1]) : 0;
    for (const k of [0, 2]) if (rd[k]) t = max(t, (-4.9 * Math.sign(rd[k]) - ro[k]) / rd[k]); // where it enters the block
    for (let i = 0; i < 200; i++, t += 0.07) {
      const p = v3.mad(ro, rd, t);
      if (p[1] < 0.06) return null;
      if (max(abs(p[0]), abs(p[2])) > 4.9) continue;
      const x = p[0] - c[0], y = p[1] - c[1], z = p[2] - c[2];
      if (hypot(x, z) < 1.8 && bergAt(x, y, z) < 0) return { wall: p, out: v3.norm([x, 0, z]) };
      if (p[1] < 0.8 && ground(p[0], p[2]) > p[1]) return offShelf(p[0], p[2]) > -0.30 ? { wall: p, out: off(p[0], p[2]) } : null;
    }
    return null;
  }
  poke(world, { bird, wall, out }) {
    const p = bird ? bird.pos : wall;
    for (const b of this.all) if (hypot(b.pos[0] - p[0], b.pos[2] - p[2]) < (bird ? 1.1 : 1.5)) b.scare(b === bird ? 0 : 0.15 + 0.5 * random());
    if (!wall) return;
    // A piece comes away, with some crumbs
    for (let i = 0; i < 4; i++) {
      const r = i ? 0.05 + 0.05 * random() : 0.16 + 0.08 * random(), at = v3.mad(wall, out, r + 0.12);
      const v = [out[0] * (0.5 + random() * 0.5) + (i ? random() - 0.5 : 0), 0.4 * random(), out[2] * (0.5 + random() * 0.5) + (i ? random() - 0.5 : 0)];
      this.#lump(r, [at[0], at[2]], max(at[1], 0.35) + (i ? 0.2 * random() : 0), v);
    }
    for (let i = 0; i < 14; i++) world.spray.add(wall[0], wall[1], wall[2], out[0] * random() + random() - 0.5, 0.6 * random(), out[2] * random() + random() - 0.5, 0.05 + 0.06 * random(), 0.6 + 0.5 * random(), 1);
  }

  // ------------------------------------------------ drawing

  show(world, ahead) {
    this.world = world;
    const [big, ...rest] = this.kinds, birds = rest.pop(), lumps = rest.pop();
    big.count = 1;
    big.solid(0, this.berg.R, v3.mad(this.berg.pos, this.berg.v, ahead), 1, 0, 0, 0, 0, [1, 0, 0, 0]);
    for (const k of [...rest, lumps]) k.count = 0;
    for (const f of [...this.floes, ...this.lumps]) {
      const k = f.kind < 0 ? lumps : rest[f.kind];
      k.solid(k.count++, f.R, v3.mad(f.pos, f.v, ahead), f.r, 0, 0, 0, 0, [f.r, f.home[0], 0, 0]);
    }
    birds.count = this.all.length;
    this.all.forEach((b, i) => b.show(birds, i, ahead));
  }
}
const offYachtFlat = (world, q) => (world ? offYacht(world, q) : 9);

/** Builds everything, with a pause now and then, see work.js. */
export function* fill(place, quality) {
  const f = quality === 'low' ? 1.35 : 1;
  return new Ice({
    berg: yield* berg(0.062 * f), floes: [yield* floe(3, TALL[0], 0.05 * f), yield* floe(8, TALL[1], 0.05 * f)], chunk: yield* chunk(5), penguin: yield* penguin(0.018 * f),
  }, quality === 'low');
}
