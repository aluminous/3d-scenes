// Reef fish: three body shapes that the graphics chip paints as many species, and how they swim, in schools or alone.

import { clamp, ease, mix, smooth, v3 } from './math.js';
import { Shape, curve } from './shape.js';
import { keepIn } from './swim.js';

const { PI, abs, cos, hypot, max, min, random, sin } = Math;

/** Species, in the order that thing-shaders.js paints them. */
export const WHO = { chromis: 0, anthias: 1, clown: 2, yellow: 3, blue: 4, butterfly: 5, sergeant: 6, parrot: 7, silver: 8 };

// ---------------------------------------------------------------- models: one unit long, nose at x = 0.5

// [s from nose to tail, top, bottom, half width]
const BODIES = {
  slim: [[0, 0.004, -0.006, 0.004], [0.04, 0.042, -0.036, 0.024], [0.12, 0.094, -0.080, 0.046], [0.25, 0.140, -0.124, 0.062], [0.40, 0.148, -0.140, 0.062], [0.56, 0.112, -0.112, 0.046], [0.70, 0.058, -0.060, 0.026], [0.80, 0.034, -0.034, 0.013], [0.86, 0.030, -0.030, 0.006]],
  disc: [[0, 0.004, -0.014, 0.005], [0.05, 0.036, -0.044, 0.022], [0.12, 0.120, -0.110, 0.040], [0.24, 0.232, -0.205, 0.056], [0.40, 0.262, -0.245, 0.058], [0.56, 0.205, -0.200, 0.044], [0.70, 0.085, -0.090, 0.024], [0.79, 0.040, -0.042, 0.013], [0.85, 0.036, -0.036, 0.006]],
  stout: [[0, 0.020, -0.028, 0.018], [0.03, 0.062, -0.060, 0.046], [0.10, 0.120, -0.108, 0.076], [0.24, 0.172, -0.158, 0.098], [0.40, 0.180, -0.172, 0.096], [0.56, 0.146, -0.146, 0.074], [0.70, 0.092, -0.094, 0.044], [0.80, 0.064, -0.064, 0.022], [0.86, 0.058, -0.058, 0.008]],
};
// dorsal and anal fins: from, to, height, how far they sweep back. tail: spread, length, fork
const FINS = {
  slim: { dorsal: [0.24, 0.72, 0.062, 0.07], anal: [0.50, 0.73, 0.055, 0.06], tail: [0.125, 0.19, 0.11], pectoral: 0.13 },
  disc: { dorsal: [0.17, 0.77, 0.085, 0.09], anal: [0.42, 0.77, 0.085, 0.09], tail: [0.110, 0.16, 0.025], pectoral: 0.12 },
  stout: { dorsal: [0.24, 0.76, 0.070, 0.06], anal: [0.54, 0.77, 0.075, 0.06], tail: [0.105, 0.17, -0.02], pectoral: 0.15 },
};

/** The paint says what a corner belongs to: how far out on a fin (red), and how high on the body (green). */
export function fish(kind, few) {
  const m = new Shape(), S = curve(BODIES[kind]), F = FINS[kind], rigid = (u, v, p) => [clamp(0.5 - p[0]), 0, 0, 0];
  m.sheet((u, v) => {
    const s = 0.86 * v ** 1.25, a = u * 2 * PI, top = S(s, 0), low = S(s, 1), mid = (top + low) / 2;
    return [0.5 - s, mid + ((top - low) / 2) * cos(a), S(s, 2) * sin(a)];
  }, few ? 8 : 12, few ? 8 : 13, { paint: (u) => [0, 0.5 + 0.5 * cos(u * 2 * PI), 0, 1], rig: rigid });
  const ridge = ([from, to, tall, sweep], side) => m.sheet((u, v) => {
    const s = mix(from, to, u), root = S(s, side > 0 ? 0 : 1) - side * 0.008;
    return [0.5 - s - sweep * v, root + side * v * tall * sin(PI * min(0.16 + u * 0.84, 0.97)) ** 0.6, 0];
  }, few ? 5 : 9, 1, { paint: (u, v) => [0.25 + 0.75 * v, side > 0 ? 1 : 0, 0, 1], rig: rigid });
  ridge(F.dorsal, 1);
  ridge(F.anal, -1);
  const [spread, long, fork] = F.tail;
  m.sheet((u, v) => {
    const y = 2 * u - 1;
    return [0.5 - 0.84 - v * (long - fork * (1 - abs(y) ** 1.4)), y * mix(0.032, spread, v ** 0.8), 0];
  }, few ? 4 : 8, 2, { paint: (u, v) => [0.25 + 0.75 * v, u, 1, 1], rig: rigid });
  for (const k of [-1, 1]) m.sheet((u, v) => {
    const l = F.pectoral * v;
    return [0.5 - 0.27 - 0.75 * l - 0.030 * (u - 0.5) * (1 + 1.6 * v), -0.035 - 0.25 * l + (u - 0.5) * 0.075 * (0.4 + v), k * (S(0.27, 2) * 0.92 + 0.62 * l)];
  }, 2, 2, { paint: (u, v) => [0.25 + 0.75 * v, 0.4, 0, 1], rig: rigid });
  return m.pack();
}

// ---------------------------------------------------------------- behaviour

/** One small fish. Its tail end follows where the head was looking a moment ago. */
export class Fish {
  constructor(who, size, pos) {
    const a = random() * 2 * PI;
    Object.assign(this, { who, size, pos: [...pos], dir: [cos(a), 0, sin(a)], beat: random() * 6, speed: 0.3, fear: 0, phase: random() * 100 });
    this.tail = [...this.dir];
  }
  /** Turns towards `want`, no faster than it can, and swims on. */
  swim(dt, want, speed, agile) {
    const { dir, pos, tail } = this;
    this.speed = mix(this.speed, speed, ease(dt, speed > this.speed ? 0.08 : 0.5));
    const k = min(agile * dt, 1);
    let l = 0;
    for (let i = 0; i < 3; i++) l += (dir[i] = mix(dir[i], want[i], k)) ** 2;
    l = Math.sqrt(l) || 1;
    const lag = ease(dt, 0.16);
    for (let i = 0; i < 3; i++) {
      dir[i] /= l;
      pos[i] += dir[i] * this.speed * dt;
      tail[i] = mix(tail[i], dir[i], lag);
    }
    this.beat += dt * (5 + (this.speed / this.size) * 5.5);
  }
  show(kind, i, ahead) {
    const { pos, dir, tail, size } = this, go = this.speed * ahead, step = size / 3;
    const a = [pos[0] + dir[0] * go, pos[1] + dir[1] * go, pos[2] + dir[2] * go];
    const b = v3.mad(a, dir, -step), c = [0, 1, 2].map((k) => b[k] - (0.55 * dir[k] + 0.45 * tail[k]) * step), d = v3.mad(c, tail, -step);
    kind.swimmer(i, [a, b, c, d], v3.norm([-dir[0] * dir[1], 1 - dir[1] * dir[1], -dir[2] * dir[1]]), size, this.beat, size * (0.035 + 0.05 * min(this.speed, 1.6)), 0, this.who);
  }
}

/** Lifts a fish off the rock where it would have swum into it. */
function clear(f, rock, dt) {
  const least = rock(f.pos[0], f.pos[2]) + 0.35 * f.size;
  if (f.pos[1] < least) f.pos[1] += (least - f.pos[1]) * ease(dt, 0.07);
}

/** Frightens a fish of everything that comes too near. Returns the way it wants to flee, and remembers its fear. */
function flee(f, threats, dt) {
  const away = [0, 0, 0];
  let most = 0;
  for (const { at, reach } of threats) {
    const dx = f.pos[0] - at[0], dy = (f.pos[1] - at[1]) * 0.7, dz = f.pos[2] - at[2], d = hypot(dx, dy, dz) || 1, k = clamp(1.25 * (1 - d / reach));
    if (!k) continue;
    most = max(most, k);
    away[0] += (dx / d) * k;
    away[1] += (dy / d) * k * 0.6 - 0.15 * k;
    away[2] += (dz / d) * k;
  }
  f.fear = max(f.fear - dt * 0.75, most);
  return away;
}

/** A school that wanders between places, stays together, and scatters when something startles it. */
export class School {
  /** goal(time) gives where it is off to; span is how far it spreads */
  constructor({ who, n, size, goal, span = 0.7, speed = 0.36, floor = 0.15 }) {
    Object.assign(this, { goal, span, speed, floor, time: random() * 50 });
    const [x, y, z] = goal(this.time);
    this.fish = Array.from({ length: n }, () => new Fish(who, size * (0.85 + 0.3 * random()), [x + (random() - 0.5) * span * 1.6, y + (random() - 0.5) * span * 0.6, z + (random() - 0.5) * span * 1.6]));
  }
  /** land(x, z) gives the height of the ground with everything that grows on it, rock(x, z) without, level(x, z) that of the water */
  live(dt, threats, { land, rock, level }) {
    const { fish, span } = this, n = fish.length;
    this.time += dt;
    const goal = this.goal(this.time), mid = [0, 0, 0], way = [0, 0, 0];
    for (const f of fish) for (let k = 0; k < 3; k++) {
      mid[k] += f.pos[k] / n;
      way[k] += f.dir[k] / n;
    }
    const room = span / Math.cbrt(n) * 1.15;
    for (const f of fish) {
      const p = f.pos, out = flee(f, threats, dt), calm = 1 - f.fear;
      // Together, the same way, and not too close
      let wx = way[0] * 0.55, wy = way[1] * 0.3, wz = way[2] * 0.55;
      const cx = mid[0] - p[0], cy = mid[1] - p[1], cz = mid[2] - p[2], far = hypot(cx, cy * 1.6, cz), pull = 0.9 * smooth(0.45 * span, 1.7 * span, far) / (far || 1);
      wx += cx * pull; wy += cy * 1.6 * pull; wz += cz * pull;
      const gx = goal[0] - mid[0], gy = goal[1] - mid[1], gz = goal[2] - mid[2], gl = hypot(gx, gy, gz) || 1, go = min(gl, 1) * 0.75 / gl;
      wx += gx * go; wy += gy * go; wz += gz * go;
      for (const o of fish) {
        const dx = p[0] - o.pos[0], dy = p[1] - o.pos[1], dz = p[2] - o.pos[2], q = dx * dx + dy * dy + dz * dz;
        if (q > room * room || q < 1e-9) continue;
        const d = Math.sqrt(q), k = (0.8 * (room - d)) / (room * d);
        wx += dx * k; wy += dy * k; wz += dz * k;
      }
      const t = this.time + f.phase;
      wx += 0.22 * sin(t * 1.3); wy += 0.10 * sin(t * 0.9 + 1); wz += 0.22 * cos(t * 1.1);
      const want = v3.norm([wx * calm + out[0] * 3, (wy * 0.8) * calm + out[1] * 3, wz * calm + out[2] * 3]);
      want[1] = clamp(want[1], -0.55, 0.55);
      const w = keepIn(f, want, { wall: 4.72, reach: 0.7, look: 0.22 + 0.15 * f.speed, top: min(level(p[0], p[2]), 0) - 0.30, bottom: (x, z) => land(x, z) + this.floor - 0.80 });
      f.swim(dt, w, this.speed * (0.8 + 0.5 * smooth(0.6, 1.6, far) + 0.12 * sin(t * 0.7)) + 2.1 * f.fear ** 1.5, 3.2 + 9 * f.fear);
      clear(f, rock, dt);
    }
  }
}

/** A fish that goes from place to place by itself, and stops at each to nibble. */
export class Loner extends Fish {
  /** spots: where it likes to be. shy: how near anything may come */
  constructor(who, size, spots, { speed = 0.35, stay = 3, nibble = 0.4 } = {}) {
    super(who, size, spots[Math.floor(random() * spots.length)]);
    Object.assign(this, { spots, pace: speed, stay, nibble, to: this.pos.slice(), wait: random() * stay });
  }
  live(dt, threats, { land, rock, level }) {
    this.phase += dt;
    const out = flee(this, threats, dt), d = v3.sub(this.to, this.pos), l = v3.len(d), t = this.phase, there = l < 0.22 + this.size * 0.4;
    if (there && (this.wait -= dt) < 0 || this.fear > 0.8 && random() < dt * 3) {
      for (let i = 0; i < 6; i++) { // the next place, if there is nothing in the way
        this.to = this.spots[Math.floor(random() * this.spots.length)];
        if ([0.2, 0.4, 0.6, 0.8].every((t) => { const p = v3.mix(this.pos, this.to, t); return p[1] > land(p[0], p[2]) - 0.05; })) break;
      }
      this.wait = this.stay * (0.4 + random());
    }
    const want = there
      ? [0.5 * sin(t * 0.8) + d[0] * 2.5, -this.nibble * (0.5 + 0.5 * sin(t * 1.9)) + d[1] * 2, 0.5 * cos(t * 0.63) + d[2] * 2.5]
      : v3.add(v3.mul(d, 1 / l), [0.25 * sin(t * 1.2), 0.1 * sin(t), 0.25 * cos(t)]);
    const go = v3.norm([want[0] + out[0] * 3, want[1] + out[1] * 2, want[2] + out[2] * 3]);
    go[1] = clamp(go[1], -0.7, 0.6);
    const w = keepIn(this, go, { wall: 4.8, reach: 0.5, look: 0.25, top: min(level(this.pos[0], this.pos[2]), 0) - 0.35, bottom: (x, z) => land(x, z) - 0.86 });
    this.swim(dt, w, this.pace * (there ? 0.25 : 1) + 1.7 * this.fear, 2.6 + 7 * this.fear);
    clear(this, rock, dt);
  }
}
