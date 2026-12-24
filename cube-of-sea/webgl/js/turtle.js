// A sea turtle: its model, and how it rows about, comes up for air and keeps away from trouble.

import { clamp, ease, mix, smooth, v3 } from './math.js';
import { noise } from './terrain.js';
import { Shape, blade, blend, egg, limb, melt } from './shape.js';
import { Swimmer, keepIn } from './swim.js';

const { PI, abs, cos, hypot, max, min, random, sin } = Math;

/** Front flippers, hind flippers and head: the point each turns about, and the axis. */
export const JOINTS = [[[0.200, -0.010, 0.215], v3.norm([1, 0, 0.25])], [[0.200, -0.010, -0.215], v3.norm([1, 0, -0.25])], [[-0.30, -0.02, 0], [0, 1, 0]], [[0.300, 0.0, 0], [0, 0, 1]]];

// Middles of the horny plates of the shell, on one side
const PLATES = [[0.255, 0], [0.135, 0], [0.005, 0], [-0.125, 0], [-0.240, 0], [0.185, 0.135], [0.060, 0.158], [-0.075, 0.150], [-0.200, 0.115], [0.300, 0.10], [0.255, 0.215], [0.15, 0.262], [0.03, 0.282], [-0.09, 0.268], [-0.205, 0.222], [-0.300, 0.140], [-0.345, 0.045]];

/** One unit from beak to tail, nose towards +x. */
export function* turtle(cell = 0.0165) {
  const front = blade([0.215, -0.012, 0.19], [0.055, -0.030, 0.585], [1, 0, 0.35], [[0, 0.050, -0.050, 0.030, 0], [0.25, 0.062, -0.052, 0.021, 0], [0.55, 0.052, -0.050, 0.014, 0.004], [0.85, 0.022, -0.036, 0.010, 0], [1, -0.004, -0.020, 0.007, -0.006]]);
  const hind = blade([-0.255, -0.022, 0.13], [-0.420, -0.030, 0.265], [1, 0, 0.8], [[0, 0.036, -0.036, 0.022, 0], [0.5, 0.046, -0.050, 0.014, 0], [0.85, 0.030, -0.045, 0.010, 0], [1, 0.006, -0.026, 0.007, 0]]);
  const shell = (x, y, z) => {
    // A heart-shaped dome with a sharp rim
    const l = clamp((0.335 - x) / 0.70), wide = 0.300 * (0.86 + 0.34 * smooth(0, 0.35, l) - 0.62 * l * l);
    const up = egg(x + 0.015, y + 0.035, z * (0.30 / max(wide, 0.05)), 0.355, 0.170, 0.300), down = egg(x + 0.015, y + 0.035, z * (0.30 / max(wide, 0.05)), 0.355, 0.075, 0.300);
    return y > -0.035 ? up : down;
  };
  const f = (x, y, z) => {
    const a = abs(z);
    let d = shell(x, y, a) * 0.85;
    const head = melt(egg(x - 0.425, y - 0.012, z, 0.088, 0.060, 0.056), limb(x, y, z, [0.26, -0.02, 0], [0.40, 0.004, 0], 0.062, 0.046), 0.03);
    d = melt(d, head, 0.014);
    if (a > 0.08) d = melt(d, min(front(x, y, a), hind(x, y, a)), 0.012);
    return min(d, limb(x, y, z, [-0.33, -0.04, 0], [-0.43, -0.045, 0], 0.026, 0.006));
  };
  const skin = [0.24, 0.26, 0.13], pale = [0.72, 0.68, 0.44], brown = [0.23, 0.115, 0.035], amber = [0.62, 0.36, 0.10], cream = [0.80, 0.72, 0.46], seam = [0.62, 0.55, 0.30];
  const rig = (x, y, z) => {
    const a = abs(z), on = shell(x, y, a) < 0.004;
    if (!on && front(x, y, a) < 0.006 && x > -0.05) return [z > 0 ? 1 : 2, smooth(0.20, 0.30, a)];
    if (!on && x < -0.2) return [3, smooth(-0.24, -0.34, x)];
    return x > 0.30 && !on ? [4, smooth(0.30, 0.38, x)] : [0, 0];
  };
  const m = new Shape();
  yield* m.field(f, [-0.47, -0.16, -0.66], [0.55, 0.17, 0.66], cell, {
    rig, room: 0.05,
    paint: (x, y, z, nx, ny) => {
      const a = abs(z);
      if (shell(x, y, a) < 0.006) {
        if (ny < -0.05) return blend(cream, amber, 0.25 * smooth(0, 0.4, noise(x * 9, z * 9)));
        let one = 9, two = 9, p = PLATES[0];
        for (const q of PLATES) {
          const d = hypot(x - q[0], a - q[1]);
          if (d < one) [two, one, p] = [one, d, q];
          else if (d < two) two = d;
        }
        // Rays of amber across every plate, and pale seams between them
        const ray = 0.5 + 0.5 * sin(Math.atan2(a - p[1], x - p[0]) * 7 + 9 * noise(x * 7 + 4, a * 7)), c = blend(brown, amber, clamp(0.75 * ray * smooth(0.005, 0.05, one) + 0.1));
        return blend(c, seam, smooth(0.018, 0.004, two - one) * 0.85);
      }
      // Dark scales with pale edges
      let one = 9, two = 9;
      const k = 0.036, gx = Math.floor(x / k), gz = Math.floor(z / k);
      for (let i = -1; i <= 1; i++) for (let j = -1; j <= 1; j++) {
        const cx = (gx + i + 0.5 + 0.7 * noise((gx + i) * 0.71 + 3.3, (gz + j) * 0.93)) * k, cz = (gz + j + 0.5 + 0.7 * noise((gx + i) * 0.57, (gz + j) * 0.83 + 7.7)) * k, d = hypot(x - cx, z - cz);
        if (d < one) [two, one] = [one, d];
        else if (d < two) two = d;
      }
      let c = blend(pale, skin, smooth(0.001, 0.009, two - one));
      if (ny < -0.2) c = blend(c, cream, 0.75);
      const eye = hypot(x - 0.452, (y - 0.022) * 1.1, a - 0.046);
      return blend(c, [0.012, 0.012, 0.012], smooth(0.020, 0.013, eye));
    },
  });
  return m.pack();
}

export class Turtle {
  constructor(size, spots) {
    Object.assign(this, { size, spots });
    this.reset();
  }
  reset() {
    const p = this.spots[0];
    this.body = new Swimmer({ size: this.size, pos: p, dir: [-0.6, 0, 0.8], radius: 0.9 });
    this.pos = [...p];
    this.time = 0;
    this.row = 0; // where the flippers are in their stroke
    this.effort = 0.5;
    this.next = 1;
    this.air = 16 + 8 * random(); // seconds until it needs to breathe
    this.fear = 0;
    this.fwd = [...this.body.dir];
    this.up = [0, 1, 0];
    this.nod = 0;
  }
  scare() {
    this.fear = 1.6;
    this.next = this.#farthest(this.pos);
  }
  #farthest(from) {
    let best = 0, d = -1;
    this.spots.forEach((p, i) => {
      const l = hypot(p[0] - from[0], p[2] - from[2]) * (0.7 + 0.3 * random());
      if (l > d) [best, d] = [i, l];
    });
    return best;
  }
  live(world, dt, threats, land) {
    const { body } = this;
    this.time += dt;
    this.air -= dt;
    this.fear = max(0, this.fear - dt * 0.5);
    let to = this.spots[this.next], away = [0, 0, 0];
    if (hypot(to[0] - body.pos[0], to[2] - body.pos[2]) < 0.8) {
      this.next = (this.next + 1 + Math.floor(random() * (this.spots.length - 1))) % this.spots.length;
      to = this.spots[this.next];
    }
    for (const { at, reach } of threats) {
      const d = v3.sub(body.pos, at), l = v3.len(d) || 1, k = clamp(1.2 - l / (0.8 * reach));
      if (k > 0) this.fear = max(this.fear, k);
      away = v3.mad(away, d, (2.2 * k) / l);
    }
    const rising = this.air < 0, p = body.pos, level = world.heightAt(p[0], p[2]);
    let want = v3.norm(v3.sub(to, p));
    want = v3.norm([want[0] + away[0], rising ? clamp((level - 0.02 - p[1]) * 1.4, -0.3, 0.6) : clamp(want[1] + away[1] * 0.5, -0.5, 0.35), want[2] + away[2]]);
    want = keepIn(body, want, { wall: 4.35, reach: 1.1, look: 0.75, top: rising ? 1 : -0.62, bottom: (x, z) => land(x, z) - 0.45 });
    const beat = max(0, sin(this.row)), speed = (0.26 + 0.16 * beat) * (1 + 1.6 * min(this.fear, 1)) * (rising && p[1] > level - 0.15 ? 0.6 : 1);
    body.swim(dt, want, mix(body.speed, speed, ease(dt, 0.35)), 0.9 / (1 + 0.6 * min(this.fear, 1)), 0.7);
    // Its nose is out: it breathes
    if (rising && p[1] > level - 0.07) {
      this.breath = (this.breath || 0) + dt;
      if (this.breath > 0.5 && this.breath - dt <= 0.5) {
        world.splash(p[0], p[2], 0.22, 0.35);
        for (let i = 0; i < 9; i++) world.spray.add(p[0] + 0.03 * random(), level + 0.03, p[2] + 0.03 * random(), 0.3 * (random() - 0.5) + body.dir[0] * 0.3, 0.7 + 0.6 * random(), 0.3 * (random() - 0.5) + body.dir[2] * 0.3, 0.05 + 0.03 * random(), 0.5, 1);
      }
      if (this.breath > 2.4) {
        this.air = 24 + 20 * random();
        this.breath = 0;
      }
    }
    if (p[1] > level - 0.02) p[1] = mix(p[1], level - 0.02, ease(dt, 0.1));
    this.effort = mix(this.effort, clamp(0.45 + 0.5 * this.fear + (body.dir[1] > 0.1 ? 0.3 : 0)), ease(dt, 0.6));
    this.row += dt * (1.6 + 3.4 * this.effort);
    const d = body.dir, k = ease(dt, 0.25);
    this.fwd = v3.norm(v3.mix(this.fwd, d, k));
    this.up = v3.norm(v3.mix(this.up, body.back(), k));
    this.up = v3.norm(v3.mad(this.up, this.fwd, -v3.dot(this.up, this.fwd)));
    this.nod = mix(this.nod, rising ? 0.30 : 0.10 * sin(this.time * 0.6), k);
    this.pos = v3.mad(p, this.fwd, -0.5 * this.size);
  }
  /** Draws it as copy i of a solid. */
  show(kind, i, ahead) {
    const { fwd, up } = this, side = v3.cross(fwd, up), s = sin(this.row), lift = 0.10 + (0.35 + 0.42 * this.effort) * (s > 0 ? s ** 0.8 : -((-s) ** 1.2) * 0.85);
    kind.solid(i, [...fwd, ...up, ...side], v3.mad(this.pos, fwd, this.body.speed * ahead), this.size, -lift, lift, 0.35 * sin(this.row * 0.5 + 1), this.nod);
  }
}
