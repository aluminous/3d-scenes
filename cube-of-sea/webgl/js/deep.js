// The deep: open water over an old lava ridge, far below. A humpback whale and a pod of dolphins pass through it.

import { clamp, ease, mix, smooth, v3 } from './math.js';
import { HALF, GRAVITY } from './ocean.js';
import { noise, fbm, softMin } from './terrain.js';
import { Kind, SWIMMER } from './things.js';
import { Swimmer, along, keepIn } from './swim.js';
import { intoWater, near, offYacht } from './reach.js';
import { whale, dolphin } from './whales.js';

const ridged = (x, z) => {
  let s = 0, a = 1;
  for (let i = 0; i < 4; i++) {
    const n = 1 - 2.2 * Math.abs(noise(x, z));
    s += a * n;
    x = x * 2.1 + 7.7; z = z * 2.1 - 3.1; a *= 0.48;
  }
  return s;
};

export function ground(x, z) {
  const d = softMin(z + HALF, x + HALF, 3.4) + 0.7 * noise(x * 0.4 + 3, z * 0.4 + 12);
  const mud = -8.95 + 0.34 * noise(x * 0.24 + 6, z * 0.24) + 0.10 * noise(x * 0.8, z * 0.8 + 21);
  const rock = -6.75 - 0.66 * d + 0.62 * ridged(x * 0.42 + 4, z * 0.42 + 1) + 0.9 * smooth(0.12, 0.5, noise(x * 0.33 + 50, z * 0.33 + 9));
  return -softMin(-mud, -rock, 0.4);
}
const bare = (x, z, slope) => smooth(0.35, 0.8, slope + 0.35 * noise(x * 1.7 + 11, z * 1.7));

export function relief(x, z, h, slope) {
  return bare(x, z, slope) * 0.07 * fbm(x * 3.1, z * 3.1, 3) + 0.012 * noise(x * 6, z * 6);
}
export function tint(x, z, { slope, open }) {
  const b = bare(x, z, slope), n = 1 + 0.5 * noise(x * 1.3 + 90, z * 1.3);
  return [0, 1, 2].map((k) => mix(0.4, 1, open) * n * mix([0.30, 0.28, 0.25][k], [0.125, 0.135, 0.15][k], b)).concat(1);
}

// ---------------------------------------------------------------- the whale

const { PI, sin, cos, hypot, random, atan2, abs, min, max } = Math;
const STATIONS = [0.05, 0.18, 0.32, 0.46, 0.60, 0.74, 0.90];

class Whale {
  constructor() {
    this.reset();
  }
  reset() {
    this.body = new Swimmer({ size: 4.4, pos: [-0.63, -3.7, 2.63], dir: [-0.972, 0, -0.233], radius: 2.1, beats: 0.62, swing: 0.055 });
    this.mode = 'cruise';
    this.age = 0; // of the mode
    this.breath = 9 + 4 * random(); // until it needs air
    this.blows = 0;
    this.urge = 26 + 14 * random(); // until it feels like leaping
    this.fins = 0;
    this.swing = 0.75; // how far its tail goes
    this.way = 1; // round the block, clockwise or not
    this.pace = 0.7;
    this.was = STATIONS.map(() => -1);
  }
  become(mode) {
    this.mode = mode;
    this.age = 0;
  }
  /** Somebody has touched it. */
  rouse() {
    if (this.mode !== 'fly' && this.mode !== 'charge') this.urge = 0;
  }

  /** Swims in rings round the middle, `ahead` of where it is now, at a height of y. */
  #round(y, ahead = 0.85) {
    const p = this.body.pos, a = atan2(p[2], p[0]) + ahead * this.way, r = 2.7;
    return keepIn(this.body, v3.norm(v3.sub([r * cos(a), y, r * sin(a)], p)), { wall: 4.95, reach: 1, look: 1.3, top: 9 });
  }
  /** Is there room to come up along the ring? */
  #clear(world) {
    const p = this.body.pos, a = atan2(p[2], p[0]);
    for (let i = 1; i <= 6; i++) if (offYacht(world, [2.7 * cos(a + i * 0.3 * this.way), 0, 2.7 * sin(a + i * 0.3 * this.way)]) < 0.95) return false;
    return true;
  }
  /** Looks for a way to leap from here: straight on and up, and down again on a clear stretch of water. */
  #aim(world) {
    const { pos, dir } = this.body, f = v3.norm([dir[0], 0, dir[2]]);
    const run = 1.75 + max(0, -pos[1] - 1.4) * 0.18, out = v3.mad([pos[0], 0, pos[2]], f, run);
    if (pos[1] > -3 || max(abs(out[0]), abs(out[2])) > 3.7 || offYacht(world, out) < 1.3) return null;
    let best = null;
    for (let i = 0; i < 20; i++) {
      const a = (i / 20) * 2 * PI, g = [cos(a), 0, sin(a)];
      let room = 9;
      for (const d of [-0.7, 0.8, 2.2, 3.4]) {
        const q = v3.mad(out, g, d);
        room = min(room, 4.35 - max(abs(q[0]), abs(q[2])), offYacht(world, q) - 1.25);
      }
      const score = min(room, 0.5) + 0.5 * abs(g[0] - g[2]) * Math.SQRT1_2 + 0.35 * v3.dot(g, f); // best seen from the side
      if (room > 0 && (!best || score > best.score)) best = { score, fall: g, f };
    }
    return best;
  }

  live(world, dt) {
    const { body } = this, { pos } = body;
    this.age += dt;
    this.breath -= dt;
    this.urge -= dt;
    let lift = 0, fins = 0.10 * sin(world.time * 0.5);
    const calm = (v, tau) => (this.pace = mix(this.pace, v, ease(dt, tau)));
    switch (this.mode) {
      case 'cruise': {
        const roused = this.urge < 0;
        if (roused && (this.leap = this.#aim(world))) this.become('charge');
        else if (this.urge < -14) this.urge = 30 + 30 * random(); // it never got the room
        else if (!roused && this.breath < 0 && this.#clear(world)) {
          this.blows = 0;
          this.become('rise');
        }
        body.swim(dt, this.#round(-4.3 + 0.9 * sin(world.time * 0.21)), calm(roused ? 1.5 : 0.72, 0.9));
        break;
      }
      case 'rise': {
        body.swim(dt, this.#round(0.62, 0.62), calm(1.05, 1.0), 1.9);
        if (pos[1] > 0.10) {
          this.blows++;
          this.become('arch');
        }
        break;
      }
      case 'arch': { // over the top, with a rounded back
        const last = this.blows >= 2;
        if (this.age < 0.4 && pos[1] > 0) this.#blow(world, this.age, dt);
        lift = last ? 0.15 * smooth(1.0, 2.6, this.age) : 0;
        body.swim(dt, this.#round(last ? -3.4 : -1.35, last ? 0.9 : 0.8), calm(last ? 1.25 : 0.95, 1.0), last ? 1.6 : 1.9);
        if (!last && pos[1] < -0.55) this.become('rise');
        if (last && pos[1] < -2.8) {
          this.breath = 20 + 12 * random();
          this.become('cruise');
        }
        break;
      }
      case 'charge': { // turns up and drives for the surface
        const { f } = this.leap, up = smooth(0, 0.35, this.age);
        body.swim(dt, v3.norm([f[0] * mix(1, 0.17, up), up, f[2] * mix(1, 0.17, up)]), calm(4.7, 0.62), 1.55, 0);
        fins = -0.5;
        if (pos[1] > 1.35) this.#launch();
        else if (this.age > 5) this.become('arch');
        break;
      }
      case 'fly':
        fins = 0.55;
        this.#fly(world, dt);
        break;
    }
    if (this.mode !== 'fly') for (const k of [0, 2]) pos[k] -= Math.sign(pos[k]) * max(abs(pos[k]) - 4.3, 0) * 3 * dt; // it cannot always turn in time
    body.lift = mix(body.lift, lift, ease(dt, 0.5));
    this.fins = mix(this.fins, fins, ease(dt, 0.35));
    this.swing = mix(this.swing, this.mode === 'fly' ? 0.3 : clamp(0.5 + 0.35 * this.pace, 0.5, 1.5), ease(dt, 0.35));
    this.#stir(world);
  }

  /** Lets go of the path and flies like a thrown stick. */
  #launch() {
    const { body, leap } = this, f = body.dir, bent = body.spine();
    this.at = body.at(0.42);
    this.f = f;
    this.u = body.back();
    this.v = [f[0] * 1.6 + leap.fall[0] * 0.75, 4.15, f[2] * 1.6 + leap.fall[2] * 0.75];
    this.topple = v3.mul(v3.cross([0, 1, 0], leap.fall), 0.92); // how it turns, radians a second, and rolls about its own length
    this.roll = 1.35 * (random() < 0.5 ? -1 : 1);
    this.sunk = 0;
    this.become('fly');
    this.bent = null;
    this.bent = this.spine(0).map((p, i) => v3.sub(bent[i], p)); // what is left of its bend while it straightens
  }
  #fly(world, dt) {
    const { at, v } = this, level = world.heightAt(at[0], at[2]);
    const wet = this.sunk > 0;
    v[1] -= (wet ? 0.6 : 5.2) * dt;
    if (wet) {
      const drag = 1 - 2.6 * dt;
      for (let k = 0; k < 3; k++) v[k] *= drag;
      // and turns away from the glass as it sinks
      const side = this.f[0] * at[2] - this.f[2] * at[0];
      this.topple = v3.mix(this.topple, [0, 1.1 * (Math.sign(side) || 1), 0], ease(dt, 0.4));
      this.roll *= 1 - 2.2 * dt;
    }
    for (let k = 0; k < 3; k++) at[k] += v[k] * dt;
    const spin = v3.mad(this.topple, this.f, this.roll), turn = (a) => v3.norm(v3.mad(a, v3.cross(spin, a), dt)), u = turn(this.u);
    this.f = turn(this.f);
    this.u = v3.norm(v3.mad(u, this.f, -v3.dot(u, this.f)));
    if (at[1] < level + 0.1 && v[1] < 0) this.sunk += dt;
    if (wet) for (const e of [0.42, -0.58]) for (const k of [0, 2]) {
      const q = at[k] + this.f[k] * e * this.body.size;
      at[k] -= Math.sign(q) * max(abs(q) - 4.3, 0) * 3 * dt; // neither its nose nor its tail goes through the glass
    }
    if (this.sunk > 1.1) {
      // Back to swimming, rolled over for a while yet
      const { body } = this, spine = this.spine(0), up = v3.norm(v3.sub([0, 1, 0], v3.mul(this.f, this.f[1]))), side = v3.cross(this.f, up);
      body.follow(spine, this.f);
      body.bank = atan2(v3.dot(this.u, side), v3.dot(this.u, up));
      this.pace = 0.8;
      this.urge = 45 + 45 * random();
      this.breath = max(this.breath, 12);
      this.blows = 2;
      this.way = this.f[2] * at[0] - this.f[0] * at[2] > 0 ? 1 : -1; // whichever way it now points
      this.become('arch');
    }
  }

  spine(ahead) {
    if (this.mode !== 'fly') return this.body.spine(ahead);
    const { size } = this.body, bend = 0.055 * size * (1 - min(this.sunk, 1));
    const c = v3.mad(this.at, this.v, ahead);
    const spine = [0, 1 / 3, 2 / 3, 1].map((s) => v3.mad(v3.mad(c, this.f, (0.42 - s) * size), this.u, bend * (2 * s - 0.84) ** 2));
    return this.bent ? spine.map((p, i) => v3.mad(p, this.bent[i], 1 - smooth(0, 0.6, this.age + ahead))) : spine;
  }

  /** Breath from the blowhole: for a moment a bushy cloud hangs over the water. */
  #blow(world, now, dt) {
    const { body } = this, p = body.at(0.13), d = body.dir, force = 1 - now / 0.4;
    for (let i = Math.floor(240 * dt + random()); i > 0; i--) {
      const a = random() * 2 * PI, v = (0.8 + 3.0 * random()) * (0.45 + 0.55 * force), o = (0.12 + 0.17 * v) * random(), wet = random() < 0.5;
      world.spray.add(p[0], p[1] + 0.2, p[2], d[0] * 0.8 + cos(a) * o, v * (wet ? 1.15 : 1), d[2] * 0.8 + sin(a) * o,
        wet ? 0.005 + 0.007 * random() : 0.05 + 0.10 * random(), wet ? 2 : 0.9 + 0.9 * random(), wet ? 0 : 1);
    }
  }

  /** What the surface makes of a big body that goes through it. */
  #stir(world) {
    const p = this.spine(0), { spray } = world, flying = this.mode === 'fly';
    STATIONS.forEach((s, i) => {
      const q = along(p, s), over = q[1] - world.heightAt(q[0], q[2]), was = this.was[i];
      this.was[i] = over;
      if (over < 0 === was < 0 || abs(over - was) > 1) return;
      const r = 0.42 * sin(PI * clamp(s * 0.9 + 0.08)) ** 0.8, t = v3.norm(v3.sub(along(p, s - 0.05), along(p, s + 0.05))), flat = hypot(t[0], t[2]);
      const speed = flying ? hypot(...this.v) : this.pace, hard = clamp((speed - 1.3) / 2.6), h = q[1] - over;
      if (over < 0 && flying) {
        // Comes down flat
        world.ocean.drop(q[0], q[2], 0.5, 0.15);
        spray.crown(q[0], h, q[2], 0.95, r * 1.1);
        for (let n = 0; n < 6; n++) spray.add(q[0], h + 0.1, q[2], random() * 1.6 - 0.8, 0.8 + 1.8 * random(), random() * 1.6 - 0.8, 0.12 + 0.18 * random(), 0.6 + 0.6 * random(), 1);
        world.splash(q[0], q[2], 0.62, 0.75);
      } else {
        // Every part of it goes through the same spot when it goes straight up
        world.ocean.drop(q[0], q[2], 0.34, ((over > 0 ? -0.05 : 0.05) - 0.10 * hard) * mix(0.12, 1, flat));
        spray.crown(q[0], h, q[2], 0.10 + 0.55 * hard, r);
        world.splash(q[0], q[2], 0.5, (0.3 + 0.4 * hard) * mix(0.15, 1, flat));
      }
    });
  }
}

// ---------------------------------------------------------------- the dolphins

const LEAP = 4.6; // speed at which they leave the water

class Dolphin {
  constructor(i, n) {
    this.i = i;
    this.slot = [0.62 * cos(i * 2.4), 0.30 * sin(i * 1.9), 0.62 * sin(i * 2.4)].map((v) => v * (0.7 + 0.12 * i));
    const a = 0.5 * i;
    this.body = new Swimmer({ size: 0.90 + 0.05 * ((i * 2) % 4), pos: [2.6 * cos(a), -1.6 - 0.15 * i, 2.6 * sin(a)], dir: [-sin(a), 0, cos(a)], radius: 0.62, beats: 0.95, swing: 0.085 });
    this.pace = 1.6;
    this.rest = 2 + 2.2 * i; // until it may leap again
    this.mode = 'swim';
    this.v = [0, 0, 0];
  }

  /** The way that a leap from here would go, if there is room for it. */
  #aim(world, whale) {
    const { pos, dir } = this.body;
    if (pos[1] > -0.95 || pos[1] < -2.8 || abs(dir[1]) > 0.5) return null;
    // Work out the run-up and the flight
    const f = v3.norm([dir[0], 0, dir[2]]), dt = 0.02;
    let y = pos[1], v = this.pace, a = Math.asin(dir[1]), out = 0;
    while (y < 0) {
      v = mix(v, LEAP, ease(dt, 0.22));
      a = min(a + (v * dt) / 0.55, 0.876);
      y += v * sin(a) * dt;
      out += v * cos(a) * dt;
    }
    const far = out + (2 * v * v * sin(a) * cos(a)) / GRAVITY;
    for (let d = 0.2; d < far + 1; d += 0.35) {
      const q = v3.mad([pos[0], 0, pos[2]], f, d);
      if (max(abs(q[0]), abs(q[2])) > 4.5) return null;
      if (d > out - 0.4 && (offYacht(world, q) < 0.6 || near(whale, q) < 0.9)) return null;
    }
    return f;
  }

  live(world, dt, pod, whale) {
    const { body } = this, { pos } = body;
    this.rest -= dt * pod.play;
    if (this.mode === 'air') {
      this.v[1] -= GRAVITY * dt;
      body.dir = v3.norm(this.v);
      body.speed = v3.len(this.v);
      body.bank *= 1 - 2 * dt;
      body.move(v3.mul(this.v, dt));
      const h = world.heightAt(pos[0], pos[2]);
      if (pos[1] < h && this.v[1] < 0) {
        this.pace = body.speed;
        this.mode = 'swim';
        this.rest = 7 + 11 * random();
        world.ocean.drop(pos[0], pos[2], 0.17, 0.12);
        world.spray.crown(pos[0], h, pos[2], 0.24, 0.10, this.v[0] * 0.25, this.v[2] * 0.25);
        world.splash(pos[0], pos[2], 0.24, 0.6);
      }
      return;
    }
    if (this.mode === 'leap') {
      const f = this.leap;
      this.pace = mix(this.pace, LEAP, ease(dt, 0.22));
      body.swim(dt, v3.norm([f[0], 1.2, f[2]]), this.pace, 0.55, 0);
      const h = world.heightAt(pos[0], pos[2]);
      if (pos[1] > h) {
        this.v = v3.mul(body.dir, this.pace);
        this.mode = 'air';
        world.ocean.drop(pos[0], pos[2], 0.15, -0.08);
        world.spray.crown(pos[0], h, pos[2], 0.14, 0.09, this.v[0] * 0.3, this.v[2] * 0.3);
        world.splash(pos[0], pos[2], 0.2, 0.4);
      }
      return;
    }
    const goal = v3.add(pod.goal, this.slot), to = v3.sub(goal, pos), far = v3.len(to);
    let want = v3.mul(to, 1 / max(far, 0.4));
    want = v3.mad(want, body.dir, 0.55);
    for (const o of pod.all) {
      if (o === this) continue;
      const d = v3.sub(pos, o.body.pos), l = v3.len(d);
      if (l < 0.6) want = v3.mad(want, d, (0.6 - l) * 4 / max(l, 0.1));
    }
    for (const p of whale) { // gives the whale a wide berth
      const d = v3.sub(pos, p), l = v3.len(d);
      if (l < 1.5) want = v3.mad(want, d, ((1.5 - l) * 2.2) / max(l, 0.2));
    }
    if (pos[1] > -0.9) { // and the hull
      const y = world.boat.pos, gap = offYacht(world, pos);
      if (gap < 0.8) want = v3.mad(want, [pos[0] - y[0], -1.4, pos[2] - y[2]], (0.8 - gap) * 1.6);
    }
    want = keepIn(body, v3.norm(want), { wall: 4.7, reach: 1, look: 0.55, top: -0.16, bottom: world.ground });
    this.pace = mix(this.pace, clamp(0.9 + far * 0.9, 1.1, 3.1) + pod.haste, ease(dt, 0.4));
    body.swim(dt, want, this.pace);
    if (pos[1] > world.heightAt(pos[0], pos[2]) + 0.04) { // a wave has left it hanging
      this.v = v3.mul(body.dir, this.pace);
      this.mode = 'air';
    } else if (this.rest < 0) {
      this.leap = this.#aim(world, whale);
      if (this.leap) {
        this.mode = 'leap';
        // Others often follow
        for (const o of pod.all) if (o !== this && o.mode === 'swim' && random() < 0.4) o.rest = min(o.rest, 0.12 + 0.5 * random());
      } else this.rest = 0.12;
    }
  }
}

/** What lives in the deep, as world.js and main.js want it. */
class Deep {
  constructor(models, few) {
    this.kinds = [
      new Kind(models.whale, { rig: SWIMMER, most: 1, skin: 1, gloss: [0.7, 0.3, 0], wave: [2.2, 0] }),
      new Kind(models.dolphin, { rig: SWIMMER, most: 6, gloss: [0.7, 0.24, 0], wave: [2.6, 0] }),
    ];
    this.few = few;
    this.reset();
  }
  reset() {
    this.whale = new Whale();
    const n = this.few ? 4 : 5;
    this.pod = { all: Array.from({ length: n }, (_, i) => new Dolphin(i, n)), goal: [2, -1.4, 2], haste: 0, play: 1 };
    this.bones = [];
    this.called = false;
  }

  feel(world, dt) {
    // The yacht is no match for a whale's back
    const { boat } = world;
    for (const q of this.bones) {
      if (q[1] < -0.9) continue;
      const gap = offYacht(world, q) - 0.42;
      if (gap > 0) continue;
      const away = v3.norm([boat.pos[0] - q[0], 0, boat.pos[2] - q[2]]);
      for (const k of [0, 2]) boat.v[k] += away[k] * min(-gap, 0.5) * 30 * dt;
    }
  }
  press(ocean) {
    if (this.whale.mode === 'fly') return;
    for (const q of this.bones) {
      const s = smooth(-1.1, -0.25, q[1]) * smooth(0.5, 0.1, q[1]) * this.whale.pace;
      if (s > 0.01) ocean.push(q[0], q[2], 0.42, -GRAVITY * 0.07 * s * 2 * PI * 0.42 * 0.42);
    }
  }

  live(world, dt) {
    const { pod, whale } = this, n = Math.ceil(dt * 60 - 1e-6);
    for (let i = 0; i < n; i++) {
      whale.live(world, dt / n);
      const p = whale.spine(0);
      this.bones = [0.06, 0.2, 0.35, 0.5, 0.65, 0.8, 0.95].map((s) => along(p, s));
      this.#lead(world, dt / n);
      for (const d of pod.all) d.live(world, dt / n, pod, this.bones);
    }
  }
  /** Where the pod is heading: along its rounds, to a finger in the water, or to the bow of the yacht when it makes way. */
  #lead(world, dt) {
    const { pod } = this, t = world.time, { boat } = world;
    let goal = [3.5 * sin(t * 0.26 + 0.6), -1.55 + 0.5 * sin(t * 0.37), 3.5 * cos(t * 0.33)], haste = 0;
    const finger = world.fingers.values().next().value;
    if (finger) {
      goal = [finger.x, -0.95, finger.z];
      haste = 0.5;
      if (!this.called) for (const d of pod.all) d.rest = min(d.rest, 0.5 + 1.2 * random());
    } else if (boat.speed > 0.8 && !boat.grab) {
      const b = boat.toBlock([2.1, -0.75, 0]);
      goal = v3.mad(b, boat.v, 0.4);
      haste = 0.4;
    }
    this.called = !!finger;
    for (const k of [0, 2]) goal[k] = clamp(goal[k], -3.9, 3.9);
    pod.goal = v3.mix(pod.goal, goal, ease(dt, 0.6));
    pod.haste = haste;
    pod.play = haste || sin(t * 0.23 + 0.4) > -0.1 ? 1.5 : 0.3; // now they play, now they only swim
  }

  /** Hands this moment's poses to the graphics chip. */
  show(world, ahead) {
    const [big, small] = this.kinds, { whale, pod } = this, b = whale.body;
    big.count = 1;
    const flying = whale.mode === 'fly';
    big.swimmer(0, whale.spine(ahead), flying ? whale.u : b.back(), b.size, b.stroke, b.size * b.swing * whale.swing, whale.fins);
    small.count = pod.all.length;
    pod.all.forEach(({ body, mode, v }, i) => {
      const gone = mode === 'air' ? [0, 1 / 3, 2 / 3, 1].map((s) => v3.mad(body.at(s), body.dir, body.speed * ahead)) : body.spine(ahead);
      small.swimmer(i, gone, body.back(), body.size, body.stroke, body.size * body.swing * clamp(0.35 + 0.25 * body.speed, 0.4, 1.15), 0.12 * sin(world.time * 1.3 + i));
    });
  }

  /** What a ray meets: a whale, or nothing. */
  find(world, ray) {
    const r = intoWater(ray);
    for (const q of this.bones ?? []) for (const { ro, rd } of r ? [r, ray] : [ray]) {
      const t = v3.dot(v3.sub(q, ro), rd);
      if (t > 0 && v3.len(v3.sub(v3.mad(ro, rd, t), q)) < 0.5) return this.whale;
    }
    return null;
  }
  poke(world, thing) {
    thing.rouse();
  }
}

/** Builds everything, with a pause now and then, see work.js. */
export function* fill(place, quality) {
  const fine = quality === 'low' ? 1.35 : 1;
  return new Deep({ whale: yield* whale(0.0078 * fine), dolphin: yield* dolphin(0.0110 * fine) }, quality === 'low');
}
