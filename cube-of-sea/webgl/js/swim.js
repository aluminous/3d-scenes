// How animals with a spine get about. The head steers, and the rest of the body follows the path that the head took.

import { clamp, mix, v3 } from './math.js';

const KEEP = 26; // points of the path behind the nose

export class Swimmer {
  /** size: from nose to tail. radius: of the tightest turn. beats: strokes of the tail for every length swum. swing: of the tail, in lengths */
  constructor({ size, pos, dir, radius, beats = 0.8, swing = 0.09 }) {
    Object.assign(this, { size, radius, beats, swing });
    this.gap = size / 16;
    this.trail = new Float32Array(KEEP * 3);
    this.up = [0, 1, 0];
    this.speed = 0;
    this.effort = 0.4; // how hard it works its tail
    this.stroke = Math.random() * 6;
    this.bank = 0;
    this.lift = 0; // how far the tail is raised above the path, in lengths
    this.put(pos, dir);
  }

  /** Sets it down with its body straight. */
  put(pos, dir) {
    this.pos = [...pos];
    this.dir = v3.norm(dir);
    this.lead = this.gap;
    for (let i = 0; i < KEEP; i++) for (let k = 0; k < 3; k++) this.trail[i * 3 + k] = pos[k] - this.dir[k] * this.gap * (i + 1);
  }
  /** Takes over from a body that moved otherwise: its spine becomes the path that it follows. */
  follow(spine, dir) {
    this.put(spine[0], dir);
    for (let i = 0; i < KEEP; i++) {
      const s = ((i + 1) * this.gap) / this.size;
      const p = along(spine, s);
      for (let k = 0; k < 3; k++) this.trail[i * 3 + k] = p[k];
    }
  }

  /** Turns towards `want` as far as it can, and swims on. bank: how far it leans into a turn. */
  swim(dt, want, speed, radius = this.radius, bank = 0.35) {
    const { dir, pos } = this;
    this.speed = speed;
    const c = clamp(v3.dot(dir, want), -1, 1), a = Math.acos(c), most = (speed * dt) / radius;
    let turn = 0;
    if (a > 1e-4) {
      let axis = v3.cross(dir, want);
      const flat = Math.hypot(dir[0], dir[2]);
      if (c < -0.1 && flat > 0.4) {
        // Right about: by the side where the middle of the block is, and no change of mind on the way
        const side = dir[0] * pos[2] - dir[2] * pos[0];
        if (Math.abs(side) > 0.35 || !this.hand) this.hand = Math.sign(side) || 1;
        const l = (Math.sqrt(1 - want[1] * want[1]) * this.hand) / flat;
        axis = v3.cross(dir, [dir[2] * l, want[1], -dir[0] * l]);
      } else if (v3.len(axis) < 1e-4) axis = flat > 0.4 ? [0, 1, 0] : [1, 0, 0];
      axis = v3.norm(axis);
      const t = Math.min(a, most), s = Math.sin(t), x = v3.cross(axis, dir);
      this.dir = v3.norm(v3.add(v3.mul(dir, Math.cos(t)), v3.mul(x, s)));
      turn = (axis[1] * t) / Math.max(most, 1e-6);
    }
    this.bank = mix(this.bank, -turn * bank, 1 - Math.exp(-dt / 0.5));
    this.move(v3.mul(this.dir, speed * dt));
  }
  /** Moves the nose by d; the path and the stroke of the tail follow. */
  move(d) {
    const { pos, trail } = this;
    const far = v3.len(d);
    for (let k = 0; k < 3; k++) pos[k] += d[k];
    this.lead += far;
    this.stroke += (far / this.size) * this.beats * 2 * Math.PI;
    while (this.lead >= this.gap) {
      trail.copyWithin(3, 0, (KEEP - 1) * 3);
      this.lead -= this.gap;
      for (let k = 0; k < 3; k++) trail[k] = pos[k] - this.dir[k] * this.lead;
    }
  }

  /** The point a share s of its length behind the nose. */
  at(s) {
    const { pos, trail, lead, gap } = this;
    const d = s * this.size;
    if (d <= lead) return v3.mix(pos, [trail[0], trail[1], trail[2]], d / Math.max(lead, 1e-6));
    const u = Math.min((d - lead) / gap, KEEP - 1.001), i = Math.floor(u), f = u - i, o = i * 3;
    return [mix(trail[o], trail[o + 3], f), mix(trail[o + 1], trail[o + 4], f), mix(trail[o + 2], trail[o + 5], f)];
  }
  /** Four points along the spine, for things.js. ahead: seconds since the last step */
  spine(ahead = 0) {
    const go = v3.mul(this.dir, this.speed * ahead);
    const p = [0, 1 / 3, 2 / 3, 1].map((s) => v3.add(this.at(s), go));
    if (this.lift) {
      p[2][1] += this.lift * this.size * 0.28;
      p[3][1] += this.lift * this.size;
    }
    return p;
  }
  /** The direction of its back. */
  back() {
    const d = this.dir, up = v3.norm(v3.sub([0, 1, 0], v3.mul(d, d[1])));
    const side = v3.cross(d, up);
    return v3.norm(v3.add(v3.mul(up, Math.cos(this.bank)), v3.mul(side, Math.sin(this.bank))));
  }
}

/** A point on the smooth curve through four points of a spine. The shader draws the same curve. */
export function along(p, s) {
  const a = s * 3;
  const w = [(-(a - 1) * (a - 2) * (a - 3)) / 6, (a * (a - 2) * (a - 3)) / 2, (-a * (a - 1) * (a - 3)) / 2, (a * (a - 1) * (a - 2)) / 6];
  return [0, 1, 2].map((k) => w[0] * p[0][k] + w[1] * p[1][k] + w[2] * p[2][k] + w[3] * p[3][k]);
}

/**
 * Bends the way that a swimmer wants to go so that it keeps clear of the glass, the bottom and the surface.
 * look: how far ahead it sees them coming, which should be about the radius of its turns.
 */
export function keepIn({ pos, dir }, want, { wall = 4.2, reach = 1, look = 0.6, top = -0.5, bottom = () => -99 }) {
  const out = [...want], p = v3.mad(pos, dir, look);
  for (const k of [0, 2]) {
    const near = clamp((Math.abs(p[k]) - wall + reach) / reach, 0, 1.5), s = Math.sign(p[k]);
    if (near > 0) out[k] = Math.min(out[k] * s, mix(1, -1.2, near)) * s;
  }
  const deep = Math.min(p[1] - bottom(p[0], p[2]), pos[1] - bottom(pos[0], pos[2]));
  if (deep < 1) out[1] = Math.max(out[1], 1 - deep);
  if (p[1] > top - 0.6) out[1] = Math.min(out[1], (top - p[1]) * 1.6);
  return v3.norm(out);
}
