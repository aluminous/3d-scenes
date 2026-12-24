// Tools for modelling living and frozen things in code.
//
// Rounded shapes are written as distance fields: functions that say how far a point is from the surface, negative
// inside. Fields melt into each other smoothly, which is what makes a fin grow out of a body instead of being
// stuck on. `Shape.field` then wraps a field in a mesh. Stalks and branches are drawn as tubes, plates as sheets.

import { clamp, mix, v3 } from './math.js';

const { abs, hypot, min, max, sqrt, PI, sin, cos } = Math;

// ---------------------------------------------------------------- fields

/** The nearer of two surfaces, with the joint filled in over a width of k. */
export const melt = (a, b, k) => {
  const h = max(k - abs(a - b), 0) / k;
  return min(a, b) - h * h * k * 0.25;
};
/** What is left of a where b has been taken away, with a rounded edge. */
export const carve = (a, b, k) => -melt(-a, b, k);

export const ball = (x, y, z, r) => hypot(x, y, z) - r;
export function egg(x, y, z, rx, ry, rz) {
  const a = hypot(x / rx, y / ry, z / rz), b = hypot(x / (rx * rx), y / (ry * ry), z / (rz * rz));
  return b < 1e-9 ? -min(rx, ry, rz) : (a * (a - 1)) / b;
}
/** A rounded bar from a to b, whose radius goes from ra to rb. */
export function limb(x, y, z, a, b, ra, rb) {
  const dx = b[0] - a[0], dy = b[1] - a[1], dz = b[2] - a[2];
  const t = clamp(((x - a[0]) * dx + (y - a[1]) * dy + (z - a[2]) * dz) / (dx * dx + dy * dy + dz * dz));
  return hypot(x - a[0] - dx * t, y - a[1] - dy * t, z - a[2] - dz * t) - mix(ra, rb, t);
}

/** A smooth curve through points [[t, value, value, ...], ...] with rising t. Returns a function that gives one of the values. */
export function curve(points, n = 256) {
  const t0 = points[0][0], t1 = points[points.length - 1][0], tables = [];
  for (let k = 1; k < points[0].length; k++) {
    const P = points.map((p) => [p[0], p[k]]);
    // Tangents that never overshoot
    const m = P.map((p, i) => {
      if (!i || i === P.length - 1) return 0;
      const a = (p[1] - P[i - 1][1]) / (p[0] - P[i - 1][0]), b = (P[i + 1][1] - p[1]) / (P[i + 1][0] - p[0]);
      return a * b <= 0 ? 0 : (2 * a * b) / (a + b);
    });
    m[0] = (P[1][1] - P[0][1]) / (P[1][0] - P[0][0]);
    m[P.length - 1] = (P[P.length - 1][1] - P[P.length - 2][1]) / (P[P.length - 1][0] - P[P.length - 2][0]);
    const table = new Float32Array(n + 1);
    let i = 0;
    for (let j = 0; j <= n; j++) {
      const t = mix(t0, t1, j / n);
      while (i < P.length - 2 && t > P[i + 1][0]) i++;
      const h = P[i + 1][0] - P[i][0], u = (t - P[i][0]) / h, u2 = u * u, u3 = u2 * u;
      table[j] = (2 * u3 - 3 * u2 + 1) * P[i][1] + (u3 - 2 * u2 + u) * h * m[i] + (3 * u2 - 2 * u3) * P[i + 1][1] + (u3 - u2) * h * m[i + 1];
    }
    tables.push(table);
  }
  return (t, k = 0) => {
    const u = clamp((t - t0) / (t1 - t0)) * n, i = min(u | 0, n - 1), T = tables[k];
    return T[i] + (T[i + 1] - T[i]) * (u - i);
  };
}

/**
 * A body along x given by its cross-sections: [x, top, bottom, half width, height of the widest line].
 * square: 2 for ellipses, more for boxier sections.
 */
export function torso(sections, square = 2) {
  const S = curve(sections), x0 = sections[0][0], x1 = sections[sections.length - 1][0];
  return (x, y, z) => {
    const c = clamp(x, x0, x1), m = S(c, 3), dy = y - m, w = max(S(c, 2), 1e-4), h = max(dy > 0 ? S(c, 0) - m : m - S(c, 1), 1e-4);
    const u = abs(z) / w, v = abs(dy) / h;
    const r = square === 2 ? sqrt(u * u + v * v) : (u ** square + v ** square) ** (1 / square);
    const l = hypot(z, dy);
    const d = r < 1e-6 ? -min(w, h) : l < 1e-6 ? -min(w, h) : l - l / r;
    return x === c ? d * 0.92 : hypot(x - c, max(d, 0));
  };
}

/**
 * A fin: a thin blade that grows from `root` towards `tip`. Its outline is given along its length s (0 to 1) as
 * [s, front edge, back edge, half thickness, bend], measured along `front` (the direction it cuts the water) and
 * square to the blade.
 */
export function blade(root, tip, front, outline) {
  const along = v3.sub(tip, root), L = v3.len(along), a = v3.mul(along, 1 / L);
  const f = v3.norm(v3.sub(front, v3.mul(a, v3.dot(front, a)))), up = v3.cross(f, a);
  const O = curve(outline);
  return (x, y, z) => {
    const px = x - root[0], py = y - root[1], pz = z - root[2];
    const s0 = (px * a[0] + py * a[1] + pz * a[2]) / L, s = clamp(s0);
    const e0 = O(s, 0), e1 = O(s, 1), t = max(O(s, 2), 1e-4);
    const c = px * f[0] + py * f[1] + pz * f[2] - (e0 + e1) / 2, w = max((e0 - e1) / 2, 1e-4);
    const q = px * up[0] + py * up[1] + pz * up[2] - O(s, 3);
    const r = hypot(c / w, q / t), l = hypot(c, q);
    const d = l < 1e-6 ? -t : l - l / r;
    return s0 === s ? d * 0.9 : hypot((s0 - s) * L, max(d, 0));
  };
}

// ---------------------------------------------------------------- meshes

export class Shape {
  constructor() {
    this.p = [];
    this.n = [];
    this.c = []; // colour and openness
    this.r = []; // rig
    this.i = [];
  }
  get size() {
    return this.p.length / 3;
  }

  /** One corner: position, normal, [r, g, b, openness], four numbers for the rig. Returns its number. */
  add(p, n, c, r = null) {
    this.p.push(p[0], p[1], p[2]);
    this.n.push(n[0], n[1], n[2]);
    this.c.push(c[0], c[1], c[2], c[3] ?? 1);
    r ? this.r.push(r[0], r[1] || 0, r[2] || 0, r[3] || 0) : this.r.push(0, 0, 0, 0);
    return this.p.length / 3 - 1;
  }

  /**
   * Wraps a field in a mesh with one corner in every cell that the surface passes through ("surface nets").
   * @param paint (x, y, z, nx, ny, nz, open) => [r, g, b] or [r, g, b, openness]
   * @param rig   (x, y, z) => four numbers
   * @param room  how far around it looks for things that shade it
   */
  *field(f, lo, hi, cell, { paint, rig = null, room = 6 * cell } = {}) {
    const N = [0, 1, 2].map((k) => Math.ceil((hi[k] - lo[k]) / cell) + 1), [nx, ny, nz] = N;
    const F = new Float32Array(nx * ny * nz), at = new Int32Array(nx * ny * nz).fill(-1);
    // Whole blocks far from the surface need only one look
    const B = 6, far = 0.87 * B * cell * 1.35;
    for (let z0 = 0; z0 < nz; z0 += B) {
      for (let y0 = 0; y0 < ny; y0 += B)
        for (let x0 = 0; x0 < nx; x0 += B) {
          const d = f(lo[0] + (x0 + B / 2) * cell, lo[1] + (y0 + B / 2) * cell, lo[2] + (z0 + B / 2) * cell), skip = abs(d) > far;
          for (let z = z0; z < min(z0 + B, nz); z++)
            for (let y = y0; y < min(y0 + B, ny); y++)
              for (let x = x0; x < min(x0 + B, nx); x++) F[(z * ny + y) * nx + x] = skip ? d : f(lo[0] + x * cell, lo[1] + y * cell, lo[2] + z * cell);
        }
      yield;
    }
    const e = cell * 0.35, open = (x, y, z, n, r) => clamp(f(x + n[0] * r, y + n[1] * r, z + n[2] * r) / r + 0.05);
    const sx = 1, sy = nx, sz = nx * ny;
    const corners = [0, sx, sy, sx + sy, sz, sx + sz, sy + sz, sx + sy + sz];
    const edges = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
    for (let z = 0; z < nz - 1; z++) {
      for (let y = 0; y < ny - 1; y++)
        for (let x = 0; x < nx - 1; x++) {
          const o = (z * ny + y) * nx + x;
          let inside = 0;
          for (let k = 0; k < 8; k++) if (F[o + corners[k]] < 0) inside++;
          if (!inside || inside === 8) continue;
          let px = 0, py = 0, pz = 0, m = 0;
          for (const [a, b] of edges) {
            const fa = F[o + corners[a]], fb = F[o + corners[b]];
            if (fa < 0 === fb < 0) continue;
            const t = fa / (fa - fb);
            px += (a & 1) + t * ((b & 1) - (a & 1));
            py += ((a >> 1) & 1) + t * (((b >> 1) & 1) - ((a >> 1) & 1));
            pz += (a >> 2) + t * ((b >> 2) - (a >> 2));
            m++;
          }
          let q = [lo[0] + (x + px / m) * cell, lo[1] + (y + py / m) * cell, lo[2] + (z + pz / m) * cell], n;
          for (let k = 0; k < 2; k++) {
            const g = [f(q[0] + e, q[1], q[2]) - f(q[0] - e, q[1], q[2]), f(q[0], q[1] + e, q[2]) - f(q[0], q[1] - e, q[2]), f(q[0], q[1], q[2] + e) - f(q[0], q[1], q[2] - e)];
            n = v3.norm(g);
            if (k) break;
            const steep = v3.len(g) / (2 * e); // settle right on the surface
            q = v3.mad(q, n, clamp(-f(...q) / max(steep, 0.3), -0.5 * cell, 0.5 * cell));
          }
          const shut = 0.5 * open(...q, n, room * 0.3) + 0.5 * open(...q, n, room);
          const c = paint(...q, ...n, shut);
          at[o] = this.add(q, n, [c[0], c[1], c[2], c[3] ?? 0.25 + 0.75 * shut], rig?.(...q));
        }
      yield;
    }
    for (let z = 0; z < nz - 1; z++) {
      for (let y = 0; y < ny - 1; y++)
        for (let x = 0; x < nx - 1; x++) {
          const o = (z * ny + y) * nx + x, inside = F[o] < 0;
          if (y && z && F[o + sx] < 0 !== inside) this.quad(at[o], at[o - sy], at[o - sy - sz], at[o - sz]);
          if (x && z && F[o + sy] < 0 !== inside) this.quad(at[o], at[o - sz], at[o - sz - sx], at[o - sx]);
          if (x && y && F[o + sz] < 0 !== inside) this.quad(at[o], at[o - sx], at[o - sx - sy], at[o - sy]);
        }
    }
    return this;
  }
  quad(a, b, c, d) {
    if (a < 0 || b < 0 || c < 0 || d < 0) return;
    this.i.push(a, b, c, a, c, d);
  }

  /**
   * A tube along points, whose radius may change on the way.
   * @param paint (t, a) => colour, with t from 0 to 1 along the tube and a around it; or a colour
   * @param rig   (t, point) => four numbers
   */
  tube(points, radius, { sides = 6, paint, rig = null, cap = true, flat = 1 } = {}) {
    const n = points.length, base = this.size, r = typeof radius === 'function' ? radius : () => radius;
    let side = null;
    for (let i = 0; i < n; i++) {
      const t = i / (n - 1), d = v3.norm(v3.sub(points[min(n - 1, i + 1)], points[max(0, i - 1)]));
      if (!side) side = abs(d[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0];
      const x = v3.norm(v3.cross(side, d)), y = v3.cross(d, x), R = r(t);
      const slope = (r(min(1, t + 0.02)) - r(max(0, t - 0.02))) / max(1e-6, 0.04 * v3.len(v3.sub(points[n - 1], points[0])));
      side = y;
      for (let j = 0; j < sides; j++) {
        const a = (j / sides) * 2 * PI, u = v3.add(v3.mul(x, cos(a)), v3.mul(y, sin(a) * flat));
        const p = v3.mad(points[i], u, R);
        this.add(p, v3.norm(v3.mad(v3.norm(u), d, -slope)), typeof paint === 'function' ? paint(t, a, p) : paint, rig?.(t, p));
      }
    }
    for (let i = 0; i < n - 1; i++)
      for (let j = 0; j < sides; j++) {
        const a = base + i * sides + j, b = base + i * sides + ((j + 1) % sides);
        this.quad(a, b, b + sides, a + sides);
      }
    if (cap) {
      const d = v3.norm(v3.sub(points[n - 1], points[n - 2])), last = base + (n - 1) * sides, p = v3.mad(points[n - 1], d, r(1) * 0.7);
      const tip = this.add(p, d, typeof paint === 'function' ? paint(1, 0, p) : paint, rig?.(1, p));
      for (let j = 0; j < sides; j++) this.i.push(last + j, last + ((j + 1) % sides), tip);
    }
    return this;
  }

  /** A sheet (u, v) => point, seen from both sides. paint and rig get (u, v, point). */
  sheet(fn, nu, nv, { paint, rig = null, closed = false } = {}) {
    const base = this.size, e = 1e-3;
    for (let j = 0; j <= nv; j++)
      for (let i = 0; i <= nu; i++) {
        const u = i / nu, v = j / nv, p = fn(u, v);
        const a = clamp(u, 0.02, 0.98), b = clamp(v, 0.02, 0.98);
        const n = v3.norm(v3.cross(v3.sub(fn(a + e, b), fn(a - e, b)), v3.sub(fn(a, b + e), fn(a, b - e))));
        this.add(p, n, typeof paint === 'function' ? paint(u, v, p) : paint, rig?.(u, v, p));
      }
    const w = nu + 1;
    for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) this.quad(base + j * w + i, base + j * w + i + 1, base + (j + 1) * w + i + 1, base + (j + 1) * w + i);
    return this;
  }

  /** Adds a copy of another shape. turn maps its points, and its directions with a second argument of 0. */
  join(other, turn = null, tint = null, rig = null) {
    const base = this.size;
    for (let i = 0; i < other.size; i++) {
      let p = other.p.slice(i * 3, i * 3 + 3), n = other.n.slice(i * 3, i * 3 + 3), c = other.c.slice(i * 4, i * 4 + 4), r = other.r.slice(i * 4, i * 4 + 4);
      if (tint) c = tint(c, p, n);
      if (rig) r = rig(r, p);
      if (turn) {
        p = turn(p, 1);
        n = v3.norm(turn(n, 0));
      }
      this.add(p, n, c, r);
    }
    for (const i of other.i) this.i.push(base + i);
    return this;
  }

  /** Packs everything up for the graphics chip, with every triangle wound the way its normals point. */
  pack() {
    const { p, n, c, i } = this;
    for (let t = 0; t < i.length; t += 3) {
      const [a, b, d] = [i[t] * 3, i[t + 1] * 3, i[t + 2] * 3];
      const ux = p[b] - p[a], uy = p[b + 1] - p[a + 1], uz = p[b + 2] - p[a + 2], wx = p[d] - p[a], wy = p[d + 1] - p[a + 1], wz = p[d + 2] - p[a + 2];
      const s = (uy * wz - uz * wy) * (n[a] + n[b] + n[d]) + (uz * wx - ux * wz) * (n[a + 1] + n[b + 1] + n[d + 1]) + (ux * wy - uy * wx) * (n[a + 2] + n[b + 2] + n[d + 2]);
      if (s < 0) [i[t + 1], i[t + 2]] = [i[t + 2], i[t + 1]];
    }
    const paint = new Uint8Array(c.length);
    for (let k = 0; k < c.length; k++) paint[k] = 255 * (k % 4 === 3 ? clamp(c[k]) : sqrt(clamp(c[k]))); // the square root keeps detail in the dark
    return { position: new Float32Array(p), normal: new Float32Array(n), paint, rig: new Float32Array(this.r), index: new Uint32Array(i) };
  }
}

export const blend = (a, b, t) => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
