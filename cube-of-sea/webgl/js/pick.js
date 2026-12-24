// Finds what a finger is pointing at. All rays are in block space.

import { HALF } from './ocean.js';
import { clamp, m4, v3 } from './math.js';

export class Picker {
  /** field: the yacht's distance field, as the renderer uses it */
  constructor(world, field) {
    this.world = world;
    this.field = field;
  }

  #distance(q) {
    const { data, dim, min, size } = this.field;
    let away = 0;
    const g = [0, 1, 2].map((k) => {
      const c = clamp(q[k], min[k], min[k] + size[k]);
      away += (q[k] - c) ** 2;
      return clamp(((c - min[k]) / size[k]) * dim[k] - 0.5, 0, dim[k] - 1.001);
    });
    const [i, j, k] = g.map(Math.floor);
    const [a, b, c] = [g[0] - i, g[1] - j, g[2] - k];
    let d = 0;
    for (let n = 0; n < 8; n++) {
      const x = n & 1, y = (n >> 1) & 1, z = n >> 2;
      d += data[((k + z) * dim[1] + j + y) * dim[0] + i + x] * (x ? a : 1 - a) * (y ? b : 1 - b) * (z ? c : 1 - c);
    }
    const out = Math.sqrt(away);
    return Math.max(out, d - out); // never more than the real distance
  }

  /** Distance along the ray to the yacht, or Infinity. A finger may miss it by `slack`. */
  yacht({ ro, rd }, slack) {
    const m = m4.invert(this.world.boat.matrix());
    const o = m4.point(m, ro), d = m4.dir(m, rd);
    const l = v3.len(d);
    const u = v3.mul(d, 1 / l);
    let t = Math.max(0, v3.dot(v3.mul(o, -1), u) - 3);
    const end = t + 6;
    let best = slack, at = Infinity;
    for (let i = 0; i < 60 && t < end; i++) {
      const s = this.#distance(v3.mad(o, u, t));
      if (s < best) {
        best = s;
        at = t;
      }
      if (s < 0.01) return t / l;
      t += Math.max(s, 0.02);
    }
    return at / l;
  }

  /** Where the ray meets the water: { t, x, y, z }, or null if it meets a cut face, land or nothing. */
  water({ ro, rd }) {
    let t0 = 0, t1 = 1e9;
    for (const [k, lo, hi] of [[0, -HALF, HALF], [1, -2.2, 2.2], [2, -HALF, HALF]]) {
      const a = (lo - ro[k]) / rd[k], b = (hi - ro[k]) / rd[k];
      t0 = Math.max(t0, Math.min(a, b));
      t1 = Math.min(t1, Math.max(a, b));
    }
    if (t0 >= t1) return null;
    const above = (t) => {
      const p = v3.mad(ro, rd, t);
      return p[1] - this.world.heightAt(p[0], p[2]);
    };
    if (above(t0 + 1e-3) < 0) return null;
    let a = t0;
    const step = (t1 - t0) / 48;
    for (let i = 1; i <= 48; i++) {
      let b = t0 + step * i;
      if (above(b) < 0) {
        for (let j = 0; j < 7; j++) {
          const m = (a + b) / 2;
          if (above(m) < 0) b = m;
          else a = m;
        }
        const p = v3.mad(ro, rd, b);
        return p[1] > this.world.ground(p[0], p[2]) - 0.05 ? { t: b, x: p[0], y: p[1], z: p[2] } : null;
      }
      a = b;
    }
    return null;
  }

  /** Where the ray crosses the level y, however far outside the block. */
  level({ ro, rd }, y) {
    if (rd[1] > -0.02) rd = v3.norm([rd[0], -0.02, rd[2]]);
    return v3.mad(ro, rd, Math.max(0, (y - ro[1]) / rd[1]));
  }

  at(ray, slack) {
    const t = this.yacht(ray, slack);
    const w = this.water(ray);
    if (t < Infinity && (!w || t < w.t + 0.35)) return { kind: 'yacht', point: v3.mad(ray.ro, ray.rd, t) };
    return w ? { kind: 'water', ...w } : null;
  }
}
