// Everything that moves, advanced together in fixed steps: the lean of the block, the water,
// the yacht, fingers in the water, and the spray they throw up.
//
// Block space turns with the block. Gravity is worked out in block space, so when the block
// leans the water simply runs to the low side and the yacht goes with it.

import { Ocean, HALF, GRAVITY } from './ocean.js';
import { Boat, SCALE } from './boat.js';
import { Spray } from './spray.js';
import { clamp, ease, mix, smooth, m3, m4, quat, v3 } from './math.js';

export const STEP = 1 / 120;
export const MAX_LEAN = (10.5 * Math.PI) / 180;
const COARSE = 32;
const MAX_SPLASHES = 12;

const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/** A whole number that is n on average. */
const some = (n) => Math.floor(n + Math.random());

/** The attitude of a block that leans by these angles towards x and z: a turn about up x lean. */
function turned(x, z) {
  const a = Math.hypot(x, z);
  return m3.fromQuat(a > 1e-6 ? quat.axis([z / a, 0, -x / a], a) : [0, 0, 0, 1]);
}

export class World {
  /** place: { ground(x, z), base, depth, home, life }, where life is whatever lives or floats there; options for the ocean */
  constructor(place, options) {
    this.ocean = new Ocean({ ...options, depth: place.depth, dt: STEP });
    this.ground = place.ground;
    this.floor = place.base - 1.3; // of the room, below the block
    this.pivot = [0, (place.base + 0.1) / 2, 0]; // the block turns about its middle
    this.from = place.from ?? [-3.3, 3.6, 0.72, 1.1, -0.95]; // where the yacht comes in: position, heading, speed
    this.life = place.life;
    this.boat = new Boat(place);
    this.spray = new Spray();
    this.time = 0;
    this.left = 0;
    this.count = 0;

    this.lean = [0, 0]; // how far the block leans towards x and z, radians
    this.leanSpeed = [0, 0];
    this.leanWant = [0, 0];
    this.pull = [0, 0]; // extra sideways pull from a tilted or shaken phone
    this.gravity = [0, -GRAVITY, 0];

    this.fingers = new Map();
    this.wanted = null; // where the yacht should head: { dir: [x, z], power }
    this.keys = { throttle: 0, rudder: 0 };
    this.route = null; // the opening run to the anchorage

    this.flow = new Float32Array(COARSE * COARSE * 4);
    this.splashes = new Float32Array(MAX_SPLASHES * 4);
    this.splashCount = 0;
    this.wash = 0;
    this.seaWant = this.ocean.sea;
    this.#pose();
    this.#settle();
  }

  // ---------------------------------------------------------------- things that people do

  setSea(s, now = false) {
    this.seaWant = s;
    if (now) this.ocean.setSea(s);
  }

  /** Leans the block. x, z: direction in the horizontal plane, length 0..1 */
  setLean(x, z) {
    const l = Math.hypot(x, z);
    const f = l > 1 ? MAX_LEAN / l : MAX_LEAN;
    this.leanWant = [x * f, z * f];
  }

  /** A sideways pull on everything, in units of gravity. */
  setPull(x, z) {
    this.pull = [x * GRAVITY, z * GRAVITY];
  }

  /** A sharp shake throws up water in a few places at once. */
  shake(power) {
    const { random } = Math;
    for (let i = 0; i < 2; i++) {
      const x = (random() - 0.5) * 8.6, z = (random() - 0.35) * 7;
      const h = this.heightAt(x, z);
      if (h - this.ground(x, z) < 0.4) continue;
      this.ocean.drop(x, z, 0.3, 0.12 * power);
      this.spray.crown(x, h, z, 0.45 * power * random(), 0.2);
      this.splash(x, z, 0.3, 0.5 * power);
    }
  }

  touch(id, x, z) {
    const held = this.life?.catch?.(this, x, z); // something that floats is under the finger
    if (held) return void this.fingers.set(id, { x, z, tx: x, tz: z, vx: 0, vz: 0, held });
    const h = this.heightAt(x, z);
    const shallow = clamp((h - this.ground(x, z)) / 0.5);
    this.ocean.drop(x, z, 0.24, 0.24 * shallow);
    this.spray.crown(x, h, z, 0.28 * shallow, 0.14);
    this.splash(x, z, 0.24, 0.5 * shallow);
    this.fingers.set(id, { x, z, tx: x, tz: z, vx: 0, vz: 0 });
  }
  move(id, x, z) {
    const f = this.fingers.get(id);
    if (!f) return;
    f.tx = clamp(x, -HALF, HALF);
    f.tz = clamp(z, -HALF, HALF);
  }
  lift(id) {
    this.fingers.delete(id);
  }

  grabBoat(point) {
    const { boat } = this;
    this.route = null;
    boat.grab = { at: m3.tmul(boat.R, v3.sub(point, boat.pos)), to: point };
  }
  dragBoat(point) {
    const { grab } = this.boat;
    if (grab) grab.to = [clamp(point[0], 0.7 - HALF, HALF - 0.7), clamp(point[1], -0.6, 4), clamp(point[2], 0.7 - HALF, HALF - 0.7)];
  }
  dropBoat() {
    this.boat.grab = null;
  }

  reset() {
    this.ocean.calm();
    this.fingers.clear();
    this.spray.count = 0;
    this.leanWant = [0, 0];
    this.pull = [0, 0];
    this.wanted = null;
    this.route = null;
    this.boat.reset();
    this.life?.reset?.();
    this.#settle();
  }
  #settle() {
    this.ocean.begin();
    this.boat.press(this.ocean);
    this.life?.press?.(this.ocean);
    this.ocean.settle();
  }

  /** The yacht motors in from the open side and drops anchor. */
  arrive() {
    const [x, z, yaw, vx, vz] = this.from;
    this.boat.reset(x, z, yaw);
    this.boat.v = [vx, 0, vz];
    this.ocean.calm();
    this.#settle();
    this.route = { until: this.time + 6 };
  }

  // ---------------------------------------------------------------- queries

  /** Height of the water at a point, from the coarse grid. */
  heightAt(x, z) {
    const { flow } = this;
    const u = clamp(((x + HALF) / (2 * HALF)) * COARSE - 0.5, 0, COARSE - 1.001);
    const v = clamp(((z + HALF) / (2 * HALF)) * COARSE - 0.5, 0, COARSE - 1.001);
    const i = Math.floor(u), j = Math.floor(v), a = u - i, b = v - j;
    const o = (j * COARSE + i) * 4 + 3;
    return mix(mix(flow[o], flow[o + 4], a), mix(flow[o + COARSE * 4], flow[o + COARSE * 4 + 4], a), b);
  }

  /** Block space to world space, `ahead` seconds after the last step. */
  matrix(ahead = 0) {
    const R = ahead ? turned(this.lean[0] + this.leanSpeed[0] * ahead, this.lean[1] + this.leanSpeed[1] * ahead) : this.R;
    return m4.rigid(R, v3.sub(this.pivot, m3.mul(R, this.pivot)));
  }

  splash(x, z, radius, strength) {
    if (this.splashCount === MAX_SPLASHES) {
      // Keep the strongest
      let low = 0;
      for (let i = 1; i < MAX_SPLASHES; i++) if (this.splashes[i * 4 + 3] < this.splashes[low * 4 + 3]) low = i;
      if (this.splashes[low * 4 + 3] < strength) this.splashes.set([x, z, radius, strength], low * 4);
      return;
    }
    this.splashes.set([x, z, radius, strength], this.splashCount++ * 4);
  }

  // ---------------------------------------------------------------- time

  /** Moves on by dt seconds, in whole steps; `left` is what remains. Returns how much time was really simulated. */
  advance(dt) {
    this.left += Math.min(dt, 0.1);
    let n = Math.floor(this.left / STEP);
    this.left -= n * STEP;
    n = Math.min(n, 8); // on a slow machine time runs slower rather than stalling
    if (!n) return 0;
    const span = n * STEP;
    if (Math.abs(this.seaWant - this.ocean.sea) > 1e-3) this.ocean.setSea(mix(this.ocean.sea, this.seaWant, ease(span, 0.5)));
    for (let i = 0; i < n; i++) this.#step();
    this.ocean.coarse(COARSE, this.flow);
    this.#scatter(span);
    this.life?.live(this, span);
    this.time += span;
    return span;
  }

  #pose() {
    this.R = turned(...this.lean);
    const g = m3.tmul(this.R, [0, -GRAVITY, 0]);
    g[0] += this.pull[0];
    g[2] += this.pull[1];
    this.gravity = g;
    this.ocean.body = [g[0], g[2]];
  }

  #step() {
    const { ocean, boat } = this;
    for (let k = 0; k < 2; k++) {
      const w = 6.5; // a heavy block on a damped spring
      this.leanSpeed[k] += (w * w * (this.leanWant[k] - this.lean[k]) - 2 * w * this.leanSpeed[k]) * STEP;
      this.lean[k] += this.leanSpeed[k] * STEP;
    }
    this.#pose();
    this.#steer();
    const still = Math.hypot(ocean.body[0], ocean.body[1]) < 0.25;
    boat.weather.wind = [Math.cos(ocean.wind), Math.sin(ocean.wind)];
    boat.weather.sea = ocean.sea;
    boat.feel(ocean, STEP, this.gravity, still);
    this.life?.feel?.(this, STEP);
    ocean.begin();
    boat.press(ocean);
    this.life?.press?.(ocean);
    for (const f of this.fingers.values()) {
      if (f.held) continue;
      const k = ease(STEP, 0.035);
      const x = f.x, z = f.z;
      f.x = mix(x, f.tx, k);
      f.z = mix(z, f.tz, k);
      const s = ease(STEP, 0.05);
      f.vx = mix(f.vx, (f.x - x) / STEP, s);
      f.vz = mix(f.vz, (f.z - z) / STEP, s);
      const speed = Math.hypot(f.vx, f.vz);
      const depth = (0.16 + 0.5 * smooth(0, 6, speed)) * clamp((this.heightAt(f.x, f.z) - this.ground(f.x, f.z)) / 0.6);
      ocean.push(f.x, f.z, 0.24, GRAVITY * depth * 2 * Math.PI * 0.24 * 0.24);
    }
    ocean.step();
    if (++this.count % 2) ocean.tame();
  }

  #steer() {
    const { boat, keys } = this;
    let dir = null, power = 0;
    boat.twist = 0;
    if (boat.grab) {
      boat.throttle = 0;
      return;
    }
    if (keys.throttle || keys.rudder) {
      this.route = null;
      boat.throttle = keys.throttle || 0.12;
      boat.rudder = keys.rudder;
      boat.twist = keys.rudder * (keys.throttle ? 0.35 : 0.9);
      return;
    }
    if (this.wanted) {
      this.route = null;
      dir = this.wanted.dir;
      power = this.wanted.power;
    } else if (this.route) {
      const to = [boat.home[0] - boat.pos[0], boat.home[1] - boat.pos[2]];
      const far = Math.hypot(to[0], to[1]);
      dir = [to[0] / far, to[1] / far];
      if (this.time > this.route.until || (far < 1.3 && boat.speed < 0.15)) this.route = null;
      else if (far > 0.9 + boat.speed * 0.95) power = 0.8;
      else {
        // Astern, to take the way off
        boat.throttle = -0.55 * clamp(boat.speed);
        boat.rudder = 0;
        return;
      }
    }
    if (!dir || power < 0.02) {
      boat.throttle = 0;
      boat.rudder = 0;
      return;
    }
    const f = boat.forward;
    const error = Math.atan2(-f[2] * dir[0] + f[0] * dir[1], f[0] * dir[0] + f[2] * dir[1]);
    boat.rudder = clamp(error * 1.5 + boat.w[1] * 0.55, -1, 1);
    boat.twist = clamp(error * 1.3 + boat.w[1] * 0.7, -1, 1) * smooth(0.15, 0.8, Math.abs(error)) * Math.min(1, power * 2);
    boat.throttle = power * mix(1, 0.12, smooth(0.5, 1.3, Math.abs(error)));
  }

  /** Spray, foam and ripples from whatever happened during the last steps. */
  #scatter(dt) {
    const { boat, spray, ocean } = this;
    const { random } = Math;

    // The hull hitting the water
    let hits = 0;
    for (const e of boat.events) {
      const power = clamp(e.hit / 1.3);
      this.splash(e.x, e.z, 0.26 + 0.24 * power, 0.35 + power);
      if (hits++ < 8) spray.crown(e.x, e.y, e.z, power * 0.65, 0.2, e.vx, e.vz);
    }
    boat.events.length = 0;

    // Bow wave
    const speed = boat.speed;
    const f = boat.forward;
    const fast = smooth(1.1, 2.3, speed) * clamp(boat.afloat);
    if (fast > 0) {
      for (const side of [-1, 1]) {
        for (let i = some(fast * 90 * dt); i > 0; i--) {
          const at = boat.toBlock([1.22 - random() * 0.35, 0.03, side * (0.10 + 0.16 * random())]);
          const o = side * (0.5 + 0.8 * random()) * (0.5 + 0.5 * fast);
          spray.add(at[0], Math.max(at[1], this.heightAt(at[0], at[2])), at[2], f[0] * speed * 0.55 + boat.R[6] * o, 0.35 + 1.1 * random() ** 1.5 * fast, f[2] * speed * 0.55 + boat.R[8] * o, 0.005 + 0.010 * random() ** 2, 3);
        }
        const at = boat.toBlock([1.0, 0, side * 0.36]);
        this.splash(at[0], at[2], 0.16, fast * dt * 2.6);
      }
    }
    // Water running off a hull that has just been lifted out
    this.wet = boat.afloat > 0.05 ? 1 : (this.wet ?? 0) * Math.exp(-dt / 0.7);
    if (boat.afloat < 0.05) for (let i = some(this.wet * dt * 150); i > 0; i--) {
      const x = -1.3 + 2.4 * random();
      const at = boat.toBlock([x, -0.12, (random() - 0.5) * 0.4]);
      spray.add(at[0], at[1], at[2], boat.v[0], boat.v[1] * 0.5, boat.v[2], 0.007 + 0.008 * random(), 3);
    }
    // The propellers
    const bite = clamp(boat.patches[1].under / 0.1);
    this.wash = Math.abs(boat.throttle) * bite;
    if (this.wash > 0.3 && random() < this.wash * dt * 34) {
      const at = boat.toBlock([-1.62, 0.02, (random() - 0.5) * 0.5]);
      spray.add(at[0], at[1], at[2], -f[0] * 0.8 * random(), 0.4 + 0.9 * random(), -f[2] * 0.8 * random(), 0.005 + 0.008 * random(), 3);
    }

    // Fingers
    for (const g of this.fingers.values()) {
      const v = Math.hypot(g.vx, g.vz);
      const s = smooth(1, 7, v);
      if (s <= 0) continue;
      this.splash(g.x, g.z, 0.2, s * dt * 11);
      const h = this.heightAt(g.x, g.z);
      for (let i = some(s * 260 * dt); i > 0; i--) {
        const side = random() < 0.5 ? -1 : 1, o = (0.3 + 0.9 * random()) * (0.4 + s);
        const nx = -g.vz / v, nz = g.vx / v;
        spray.add(g.x + nx * side * 0.14, h + 0.03, g.z + nz * side * 0.14, g.vx * 0.3 + nx * side * o, (0.8 + 2.0 * random() ** 1.5) * (0.4 + 0.8 * s), g.vz * 0.3 + nz * side * o, 0.007 + 0.014 * random() ** 2, 3);
      }
    }

    // A slosh that runs up the glass throws water over the rim
    for (let k = 0; k < COARSE; k++)
      for (const [nx, nz] of SIDES) {
        const i = nx ? (nx > 0 ? COARSE - 1 : 0) : k, j = nz ? (nz > 0 ? COARSE - 1 : 0) : k;
        const o = (j * COARSE + i) * 4, up = this.flow[o + 2], h = this.flow[o + 3];
        if (up < 0.6 || h < 0.35) continue;
        const along = ((k + random()) / COARSE - 0.5) * 2 * HALF;
        const x = nx ? nx * HALF : along, z = nz ? nz * HALF : along;
        if (h - this.ground(x, z) < 0.6) continue;
        const s = smooth(0.6, 1.3, up) * smooth(0.35, 1.1, h);
        if (random() < s * dt * 5) this.splash(x, z, 0.35, 0.5 * s);
        for (let n = some(s * 150 * dt); n > 0; n--) {
          const out = 0.15 + 1.1 * random() ** 2, side = (random() - 0.5) * 0.7;
          spray.add(x, h + 0.03, z, nx * out + nz * side, up * 0.8 + 2.2 * s * random() ** 2, nz * out + nx * side, 0.004 + 0.015 * random() ** 3, 3);
        }
      }

    // Drops that fall back in leave rings
    spray.step(dt, this.gravity, (x, z) => this.heightAt(x, z), this.floor);
    let rings = 0;
    for (const [x, z, size] of spray.landed) if (rings++ < 3) ocean.drop(x, z, 0.075, size * 1.4);
  }
}
