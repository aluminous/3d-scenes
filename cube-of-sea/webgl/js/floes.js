// Floating ice: its shapes, and the physics that makes it bob, tip, drift and knock into things.
//
// Models are in units of a floe's radius, with the middle of the slab at y = 0. The iceberg is in block units, with the
// water at y = 0.

import { HALF, GRAVITY } from './ocean.js';
import { clamp, mix, smooth, m3, quat, rng, v3 } from './math.js';
import { noise } from './terrain.js';
import { Shape, blend, melt } from './shape.js';

const { PI, abs, hypot, min, max, cos, sin, exp } = Math;

// ---------------------------------------------------------------- shapes

export const TALL = [0.32, 0.44]; // thickness of the two kinds of floe at a radius of 1
const WEIGHT = 0.66; // of the ice, compared to water. Real ice is heavier, but then every wave would wash over it
const SNOW = [0.93, 0.96, 0.98], BLUE = [0.50, 0.80, 0.90], DEEP = [0.30, 0.66, 0.80];

/** The furthest out of a set of planes, with the edges between them rounded. */
const within = (planes, x, y, z, k) => {
  let d = -9;
  for (const [nx, ny, nz, r] of planes) d = -melt(-d, -(nx * x + ny * y + nz * z - r), k);
  return d;
};
const plane = ([x, y, z], r) => {
  const l = hypot(x, y, z);
  return [x / l, y / l, z / l, r];
};

/** A slab with a broken outline, a rim that other floes have pushed up, and a foot under the water. */
export function* floe(seed, tall, cell = 0.05) {
  const rand = rng(seed), n = 7 + Math.floor(rand() * 3), sides = [];
  for (let i = 0; i < n; i++) {
    const a = ((i + 0.7 * (rand() - 0.5)) / n) * 2 * PI;
    sides.push([cos(a), 0, sin(a), 0.80 + 0.13 * rand()]);
  }
  const edge = (x, z) => within(sides, x, 0, z, 0.10) + 0.035 * noise(x * 3.1 + seed, z * 3.1);
  const f = (x, y, z) => {
    const e = edge(x, z), foot = 0.10 * smooth(0.03, -0.05, y) * (1 - 0.6 * smooth(-0.05, -0.17, y));
    const rim = 0.035 * smooth(-0.30, -0.06, e) + 0.018 * noise(x * 2.3 + 5, z * 2.3 + seed);
    const top = y - (tall / 2 - 0.03) - rim, under = -y - tall / 2 + 0.05 * hypot(x, z);
    return -melt(-(e - foot), -max(top, under), 0.07);
  };
  const m = new Shape();
  yield* m.field(f, [-1.12, -tall / 2 - 0.07, -1.12], [1.12, tall / 2 + 0.09, 1.12], cell, {
    room: 0.2,
    paint: (x, y, z, nx, ny, nz, open) => {
      const wet = smooth(0.09, -0.04, y), steep = smooth(0.85, 0.3, ny);
      return [...blend(SNOW, blend(BLUE, DEEP, 0.6 * wet), max(0.9 * wet, 0.55 * steep)), 0.45 + 0.55 * open];
    },
  });
  return m.pack();
}

/** A lump that has come off something bigger. */
export function* chunk(seed, cell = 0.12) {
  const rand = rng(seed), planes = [];
  for (let i = 0; i < 13; i++) planes.push(plane([rand() - 0.5, (rand() - 0.5) * 1.3, rand() - 0.5], 0.62 + 0.3 * rand()));
  const m = new Shape();
  yield* m.field((x, y, z) => max(within(planes, x, y, z, 0.10), hypot(x, y, z) - 1.12), [-1.2, -1.2, -1.2], [1.2, 1.2, 1.2], cell, {
    room: 0.3, paint: (x, y, z, nx, ny) => blend(SNOW, BLUE, 0.35 + 0.4 * smooth(0.4, -0.4, ny)),
  });
  return m.pack();
}

const PEAK = [
  plane([1, 0.42, 0.25], 0.56), plane([-1, 0.30, 0.15], 0.62), plane([0.15, 0.26, 1], 0.60), plane([-0.1, 0.36, -1], 0.62), plane([0.8, 0.55, 0.9], 0.66),
  plane([-0.8, 0.45, 0.8], 0.68), plane([0.9, 0.35, -0.7], 0.70), plane([-0.75, 0.4, -0.8], 0.72), plane([0.42, 1, 0.25], 1.24), plane([-0.6, 1, -0.2], 1.30), [0, -1, 0, 0.9],
];
const SHOULDER = [
  plane([1, 0.10, 0.1], 1.18), plane([-1, 0.12, 0.2], 1.16), plane([0.1, 0.12, 1], 1.20), plane([0, 0.10, -1], 1.14), plane([0.9, 0.18, 0.8], 1.24), plane([-0.8, 0.12, 0.9], 1.22),
  plane([0.8, 0.12, -0.9], 1.26), plane([-0.9, 0.15, -0.8], 1.20), plane([0.10, 1, 0.13], 0.40), [0, -1, 0, 0.9],
];
const KEEL = [
  plane([1, 0.10, 0.2], 1.36), plane([-1, 0.05, 0.1], 1.34), plane([0.1, 0.05, 1], 1.36), plane([0.2, 0.08, -1], 1.30), plane([0.9, -0.1, 0.9], 1.46), plane([-0.8, -0.05, 0.9], 1.42),
  plane([0.9, -0.1, -0.8], 1.44), plane([-0.8, -0.1, -0.9], 1.40), plane([0.8, -0.62, 0.3], 1.78), plane([-0.9, -0.55, 0.2], 1.72), plane([0.1, -0.6, 0.9], 1.76), plane([0, -0.65, -0.9], 1.70),
  plane([0.5, -1, -0.4], 2.65), plane([-0.45, -1, 0.35], 2.75), plane([0.1, 1, 0], 0.10),
];
/** Distance from the surface of the iceberg, about its own middle. */
export function bergAt(x, y, z) {
  const px = x + 0.30, pz = z + 0.25;
  let d = 9;
  if (y > -0.7) {
    d = melt(within(PEAK, px, y, pz, 0.05), within(SHOULDER, x, y, z, 0.06), 0.10);
    d += 0.030 * noise(x * 3.3 + y, z * 3.3 - y) - 0.045 * max(0, noise(x * 1.7 + 9, y * 1.3 + z * 1.7)) + 0.06 * exp(-((y + 0.02) ** 2) / 0.006); // worn away at the waterline
  }
  // Under water the swell has rounded it and left hollows like thumb marks
  if (y < 0.4) d = melt(d, within(KEEL, x, y, z, 0.22) + 0.055 * abs(noise(x * 1.9 + 3, y * 1.6 + z * 1.1)) + 0.05 * noise(z * 1.3 + y, x * 1.2 + 7), 0.12);
  return d;
}
export const SHOULDER_TOP = 0.40; // height of the flat part of the berg
export function* berg(cell = 0.062) {
  const m = new Shape();
  yield* m.field(bergAt, [-1.75, -3.35, -1.75], [1.75, 1.62, 1.75], cell, {
    room: 0.35,
    paint: (x, y, z, nx, ny, nz, open) => {
      const wet = smooth(0.05, -0.12, y), steep = smooth(0.80, 0.25, ny);
      const band = smooth(0.12, 0.42, noise(y * 5.5 + 0.8 * x, z * 0.5 + x * 0.7)); // old layers of clear blue ice
      const c = blend(SNOW, BLUE, max(steep * (0.30 + 0.45 * band), 0.7 * wet));
      return [...blend(c, DEEP, 0.55 * smooth(-0.3, -2.6, y) + 0.25 * wet * band), 0.35 + 0.65 * open];
    },
  });
  return m.pack();
}

// ---------------------------------------------------------------- motion

/** Points where a floe asks the water for its height, in radii. */
const SPOTS = [[0, 0], ...Array.from({ length: 6 }, (_, i) => [0.68 * cos((i * PI) / 3), 0.68 * sin((i * PI) / 3)])];
const SMALL = 0.3; // smaller ones have just one such point

/** A floe or a lump of ice: a rigid body in the water. Time is in seconds, water weighs 1. */
export class Floe {
  constructor({ r, at, yaw = 0, kind = 0, tall = TALL[kind] * r, weight = WEIGHT }) {
    Object.assign(this, { r, tall, kind });
    this.area = PI * r * r * 0.86;
    this.mass = weight * this.area * tall;
    // The water that has to move along with it counts too
    this.heave = this.mass + 0.9 * r ** 3;
    this.tip = (this.mass * r * r) / 4 + 0.22 * r ** 5;
    this.turn = (this.mass * r * r) / 2;
    this.spots = r > SMALL ? SPOTS : SPOTS.slice(0, 1);
    this.home = [...at];
    this.lie = tall * (0.5 - weight); // height of its middle when it lies still
    this.set([at[0], this.lie, at[1]], yaw);
  }
  set(pos, yaw = 0) {
    this.pos = pos;
    this.v = [0, 0, 0];
    this.w = [0, 0, 0];
    this.q = quat.axis([0, 1, 0], yaw);
    this.R = m3.fromQuat(this.q);
    this.force = this.rest = GRAVITY * this.mass;
    this.under = 0;
  }
  /** It melts, and floats all the same. */
  shrink(by) {
    const k = 1 - by / this.r;
    for (const [what, power] of [['r', 1], ['tall', 1], ['area', 2], ['mass', 3], ['heave', 3], ['tip', 5], ['turn', 5]]) this[what] *= k ** power;
  }
  /** A point on its top, given in radii from its middle. */
  top(u, v) {
    return v3.add(this.pos, m3.mul(this.R, [u * this.r, this.tall / 2, v * this.r]));
  }
  /** The other way about: where on it is this point? */
  local(x, z) {
    const { R, r } = this, q = m3.tmul(R, [x - this.pos[0], -((x - this.pos[0]) * R[3] + (z - this.pos[2]) * R[5]) / max(R[4], 0.3), z - this.pos[2]]);
    return [q[0] / r, q[2] / r];
  }
  get tilt() {
    return Math.acos(clamp(this.R[4], -1, 1));
  }

  /** Pushes it at a point given in radii, with a force. */
  press([u, v], F, dt) {
    const a = m3.mul(this.R, [u * this.r, 0, v * this.r]);
    for (let k = 0; k < 3; k++) this.v[k] += (F[k] / (k === 1 ? this.heave : this.mass)) * dt;
    const T = v3.cross(a, F);
    this.w[0] += (T[0] / this.tip) * dt;
    this.w[1] += (T[1] / this.turn) * dt;
    this.w[2] += (T[2] / this.tip) * dt;
  }

  step(world, dt) {
    const { pos, v, w, R, r, tall, spots } = this, share = this.area / spots.length, G = world.gravity;
    let up = 0, wet = 0, ux = 0, uz = 0, sx = 0, sz = 0, tx = 0, tz = 0, sea = 0;
    for (const [a, b] of spots) {
      const o = m3.mul(R, [a * r, 0, b * r]), x = pos[0] + o[0], z = pos[2] + o[2];
      const s = water(world, x, z), d = clamp(s[3] - (pos[1] + o[1] - tall / 2), 0, tall * 1.0), in_ = clamp(d / (0.25 * tall));
      const sink = v[1] + w[2] * o[0] - w[0] * o[2] - s[2];
      const f = share * (GRAVITY * d - in_ * (1.5 + 1.6 * abs(sink)) * sink);
      up += f;
      wet += in_ / spots.length;
      sea += s[3] / spots.length;
      ux += s[0]; uz += s[1];
      sx += s[3] * a; sz += s[3] * b;
      tx -= o[2] * f; // the lever of an upward push: r x F
      tz += o[0] * f;
    }
    this.aloft = pos[1] > sea + 0.6; // still falling
    const n = spots.length, k = n > 1 ? 1 / (3 * 0.68 * 0.68 * r) : 0; // the fit of a plane through the heights
    // From the floe's own axes to those of the block
    const slopeX = k ? sx * k * R[0] + sz * k * R[6] : 0, slopeZ = k ? sx * k * R[2] + sz * k * R[8] : 0;
    const draft = this.mass / this.area, rx = ux / n - v[0], rz = uz / n - v[2], rush = hypot(rx, rz);
    const m = this.mass * 1.25;
    // Never more than what brings it to rest within the step, or a crumb that the yacht hits gets faster and faster
    const drag = min(wet * (0.30 * this.area + 2 * r * draft * (0.4 + 1.1 * rush)), m / dt);
    v[0] += ((this.mass * G[0] - GRAVITY * this.area * draft * wet * slopeX + drag * rx) / m) * dt;
    v[2] += ((this.mass * G[2] - GRAVITY * this.area * draft * wet * slopeZ + drag * rz) / m) * dt;
    v[1] += ((this.mass * G[1] + up) / (wet > 0 ? this.heave : this.mass)) * dt;
    if (n > 1) {
      w[0] += (tx / this.tip) * dt;
      w[2] += (tz / this.tip) * dt;
      const lean = this.tilt; // it never turns over: the bottom is the heavier side
      if (lean > 0.45) {
        const a = v3.norm(v3.cross([R[3], R[4], R[5]], [0, 1, 0]));
        for (const j of [0, 2]) w[j] += a[j] * (lean - 0.45) * 60 * dt;
      }
    } else {
      // Small ones just follow the water, and tumble in the air
      const e = wet * 5 * dt;
      w[0] += (-R[5] * 6 * wet) * dt - w[0] * e;
      w[2] += (R[3] * 6 * wet) * dt - w[2] * e;
    }
    w[1] *= 1 - 0.7 * wet * dt;
    const calm = 1 - 0.5 * wet * dt;
    w[0] *= calm; w[2] *= calm;
    // A gentle current brings it home
    const far = [this.home[0] - pos[0], this.home[1] - pos[2]], l = hypot(...far), pull = (0.035 * min(l, 1.5)) / max(l, 0.01);
    v[0] += far[0] * pull * wet * dt;
    v[2] += far[1] * pull * wet * dt;
    // How hard it lands in the water
    const hit = this.under <= 0 && wet > 0 ? -v[1] : 0;
    this.under = wet;
    for (let j = 0; j < 3; j++) pos[j] += v[j] * dt;
    const h = 0.5 * dt, t = quat.mul([w[0] * h, w[1] * h, w[2] * h, 0], this.q);
    this.q = quat.norm([this.q[0] + t[0], this.q[1] + t[1], this.q[2] + t[2], this.q[3] + t[3]]);
    this.R = m3.fromQuat(this.q);
    this.force = max(up, 0);
    this.rest += (this.force - this.rest) * min(1, dt / 0.6);
    if (hit > 0.7) {
      const power = clamp(hit * 0.25);
      world.ocean.drop(pos[0], pos[2], max(r, 0.14), 0.05 + 0.12 * power);
      world.spray.crown(pos[0], world.heightAt(pos[0], pos[2]), pos[2], 0.15 + 0.5 * power * min(1, r * 3), r * 0.7);
      world.splash(pos[0], pos[2], r + 0.15, 0.3 + 0.5 * power);
    }
    if (!pos.every(Number.isFinite) || abs(pos[1]) > 9) this.set([this.home[0], this.lie, this.home[1]]);
  }

  /** Hands its push to the water, so that it makes waves of its own. */
  weigh(ocean) {
    if (this.r > SMALL) ocean.float(this.pos[0], this.pos[2], this.r * 0.55, this.force, this.rest);
  }
}

/** The water at a point, off the coarse map: velocity along x and z, vertical speed, height. */
const N = 32, found = [0, 0, 0, 0];
export function water({ flow }, x, z) {
  const u = clamp(((x + HALF) / (2 * HALF)) * N - 0.5, 0, N - 1.001), v = clamp(((z + HALF) / (2 * HALF)) * N - 0.5, 0, N - 1.001);
  const i = Math.floor(u), j = Math.floor(v), a = u - i, b = v - j, o = (j * N + i) * 4;
  for (let k = 0; k < 4; k++) found[k] = mix(mix(flow[o + k], flow[o + 4 + k], a), mix(flow[o + N * 4 + k], flow[o + N * 4 + 4 + k], a), b);
  return found;
}

/** Two round things that overlap by `over` along the flat direction n (from a to b) push each other away and lose a little speed. */
function part(a, b, n, over, ma, mb) {
  const m = ma + mb, away = (b.v[0] - a.v[0]) * n[0] + (b.v[2] - a.v[2]) * n[1];
  for (const [o, s, share] of [[a, -1, mb / m], [b, 1, ma / m]]) {
    const slide = min(over * 0.4, 0.02) * s * share; // what has come down on top slides off and is not shot out
    o.pos[0] += n[0] * slide;
    o.pos[2] += n[1] * slide;
    if (away < 0) {
      o.v[0] -= n[0] * away * s * share * 1.25;
      o.v[2] -= n[1] * away * s * share * 1.25;
    }
  }
  return max(0, -away);
}

/** Keeps floes from running into each other, the glass, the shelf, the iceberg and the yacht. shelf(x, z): how far off it a point is */
export function collide(world, floes, shelf, rock) {
  const { boat } = world;
  for (let i = 0; i < floes.length; i++) {
    const a = floes[i], { pos, v } = a, r = a.r * 0.93;
    if (a.aloft) continue;
    for (let j = i + 1; j < floes.length; j++) {
      const b = floes[j], dx = b.pos[0] - pos[0], dz = b.pos[2] - pos[2], d = hypot(dx, dz) || 1, over = r + b.r * 0.93 - d;
      if (over > 0 && !b.aloft) {
        const slip = ((b.v[0] - v[0]) * -dz + (b.v[2] - v[2]) * dx) / d;
        part(a, b, [dx / d, dz / d], over, a.mass, b.mass);
        a.w[1] -= clamp(slip * 0.4 / a.r, -1, 1) * 0.1;
        b.w[1] -= clamp(slip * 0.4 / b.r, -1, 1) * 0.1;
      }
    }
    const off = shelf(pos[0], pos[2]) - r * 0.95;
    if (off < 0) {
      const e = 0.12, n = [shelf(pos[0] + e, pos[2]) - shelf(pos[0] - e, pos[2]), shelf(pos[0], pos[2] + e) - shelf(pos[0], pos[2] - e)], l = hypot(...n) || 1;
      pos[0] -= (n[0] / l) * max(off, -0.3) * 0.3;
      pos[2] -= (n[1] / l) * max(off, -0.3) * 0.3;
      const into = (v[0] * n[0] + v[2] * n[1]) / l;
      if (into < 0) for (const [k, j] of [[0, 0], [2, 1]]) v[k] -= (n[j] / l) * into * 1.25;
    }
    const dx = pos[0] - rock.pos[0], dz = pos[2] - rock.pos[2], d = hypot(dx, dz) || 1;
    if (d < r + rock.r) part(rock, a, [dx / d, dz / d], r + rock.r - d, 1e3, a.mass);
    if (abs(boat.pos[1] - pos[1]) < 0.8) {
      const p = nearHull(boat, pos), over = r + 0.40 - p.d;
      if (over > 0) {
        const n = [p.n[0], p.n[1]], hit = part(boat, a, n, over, boat.mass, a.mass);
        // Off the middle, the knock turns the yacht as well
        boat.w[1] += clamp((p.a * (n[1] * boat.R[0] - n[0] * boat.R[2]) * hit) * 0.5, -0.4, 0.4);
        a.w[0] += n[1] * hit * 0.35;
        a.w[2] -= n[0] * hit * 0.35;
      }
    }
  }
  // The glass comes last, so that a crowd cannot push anything through it
  for (const { pos, v, r } of floes) for (const k of [0, 2]) {
    const over = abs(pos[k]) + r * 0.93 + 0.03 - HALF, s = Math.sign(pos[k]);
    if (over <= 0) continue;
    pos[k] -= s * max(over * 0.5, over - 0.06);
    if (v[k] * s > 0) v[k] *= -0.25;
  }
  // The yacht and the iceberg, which does not give way
  const p = nearHull(boat, rock.pos), over = rock.r + 0.36 - p.d;
  if (over > 0 && boat.pos[1] < 1.2) {
    const hit = part(boat, rock, p.n, over, boat.mass, 1e3);
    boat.w[1] += clamp(p.a * (p.n[1] * boat.R[0] - p.n[0] * boat.R[2]) * hit * 0.8, -0.6, 0.6);
  }
}
/** The keel line of the yacht seen from above: distance to a point, the direction there, and how far forward the nearest spot is. */
function nearHull({ pos, R }, p) {
  const l = hypot(R[0], R[2]) || 1, fx = R[0] / l, fz = R[2] / l, dx = p[0] - pos[0], dz = p[2] - pos[2], a = clamp(dx * fx + dz * fz, -1.4, 1.3);
  const x = dx - a * fx, z = dz - a * fz, d = hypot(x, z) || 1e-3;
  return { d, n: [x / d, z / d], a };
}

/** The iceberg: so heavy that it only sways a little with the swell. */
export class Berg {
  constructor(at, r) {
    this.home = at;
    this.r = r;
    this.reset();
  }
  reset() {
    this.pos = [this.home[0], 0, this.home[1]];
    this.v = [0, 0, 0];
    this.lean = [0, 0];
    this.rate = [0, 0];
    this.R = [1, 0, 0, 0, 1, 0, 0, 0, 1];
  }
  step(world, dt) {
    const [x, , z] = this.pos, r = this.r * 0.8, h = (a, b) => water(world, x + a, z + b)[3];
    const n = h(0, -r), s = h(0, r), e = h(r, 0), w = h(-r, 0);
    const k = 3.2, spring = (v, to, d) => k * (to - v) - 1.1 * d;
    this.v[1] += spring(this.pos[1], 0.45 * (n + s + e + w) * 0.25, this.v[1]) * dt;
    this.pos[1] += this.v[1] * dt;
    [(e - w) / (2 * r), (s - n) / (2 * r)].forEach((slope, i) => {
      this.rate[i] += spring(this.lean[i], clamp(0.35 * slope, -0.12, 0.12), this.rate[i]) * dt;
      this.lean[i] += this.rate[i] * dt;
    });
    this.v[0] = this.v[2] = 0;
    [this.pos[0], this.pos[2]] = this.home;
    const up = v3.norm([-this.lean[0], 1, -this.lean[1]]), a = v3.norm([up[1], -up[0], 0]);
    this.R = [...a, ...up, ...v3.cross(a, up)];
  }
}
