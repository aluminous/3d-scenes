// Tools for modelling small things by hand: smooth sheets, stacked rings, bars, cushions, discs.
import { Builder, WORDS } from './builder.js';

const { sin, cos, abs, min, max, sqrt, hypot, PI, floor, round } = Math;
export const TAU = PI * 2;
export const lerp = (a, b, t) => a + (b - a) * t, sat = v => min(1, max(0, v)), S = (a, b, x) => { const t = sat((x - a) / (b - a)); return t * t * (3 - 2 * t); };
export const unit = v => { const l = hypot(v[0], v[1], v[2]) || 1; return [v[0] / l, v[1] / l, v[2] / l]; };
export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], mad = (a, b, k) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
// value at x of a line through [x, y] points
export const at = (P, x) => { if (x <= P[0][0]) return P[0][1]; for (let i = 1; i < P.length; i++) if (x <= P[i][0]) return lerp(P[i - 1][1], P[i][1], (x - P[i - 1][0]) / (P[i][0] - P[i - 1][0])); return P[P.length - 1][1]; };

export class Kit extends Builder {
  constructor() { super(6000); this.late = []; }
  // panes of clear glass are kept back and come last, so that they can be drawn by themselves once everything behind them is lit. Returns how many corners come before them
  model(make, lod) { make(this, lod); const n = this.n; for (const f of this.late) f(); return n; }
  pane(f) { this.late.push(f); }
  // a quad with place, normal and uv given corner by corner. o: a occlusion, sway, bone, w and h
  n4(P, N, U, mat, part = 0, o = {}) {
    if (this.n + 4 > this.room) this.alloc(this.room * 2);
    const { f, i8, u8 } = this;
    for (let k = 0; k < 4; k++) {
      const q = (this.n + k) * WORDS, b = q * 4, p = P[k], n = N[k];
      for (let a = 0; a < 3; a++) { f[q + a] = p[a]; if (p[a] < this.min[a]) this.min[a] = p[a]; if (p[a] > this.max[a]) this.max[a] = p[a]; i8[b + 12 + a] = round(n[a] * 127); }
      u8[b + 15] = 127 * (o.a ? o.a[k] : 1); f[q + 4] = U[k][0]; f[q + 5] = U[k][1]; f[q + 6] = o.w ?? 1; f[q + 7] = o.h ?? 1;
      u8[b + 32] = mat; u8[b + 33] = part; u8[b + 34] = 255 * (o.sway ? o.sway[k] : 0); u8[b + 35] = 128; u8[b + 36] = o.bone ?? 0; const c = o.hub; u8[b + 37] = c ? round((c[0] + 1.28) * 100) : 0; u8[b + 38] = c ? round(c[1] * 200) : 0; u8[b + 39] = c ? round((c[2] + 6.4) * 20) : 0; // the wheel it belongs to: see propshade.js
    }
    this.n += 4;
  }
  // a sheet of points G[row][column], shaded smooth, facing away from o.from or towards o.face, with o.each every point by itself. mat may choose cell by cell, o.N the normals
  sheet(G, mat, part = 0, o = {}) {
    const R = G.length, C = G[0].length, w = o.wrap, out = p => (o.face ? o.face : sub(p, o.from || [0, p[1], 0]));
    const N = G.map((row, i) => row.map((p, j) => { const a = row[w ? (j + C - 1) % C : max(0, j - 1)], b = row[w ? (j + 1) % C : min(C - 1, j + 1)], c = G[max(0, i - 1)][j], d = G[min(R - 1, i + 1)][j], n = cross(sub(b, a), sub(d, c)); return hypot(...n) < 1e-7 ? null : unit(n); }));
    let s = 0; if (!o.axis) G.forEach((r, i) => r.forEach((p, j) => { if (N[i][j]) s += dot(N[i][j], out(p)); })); s = s < 0 ? -1 : 1;
    const uv = o.uv || (p => [p[2], p[1]]), nn = o.N || ((i, j) => { const n = N[i][j % C], f = out(G[i][j % C]), t = o.each ? (dot(n || f, f) < 0 ? -1 : 1) : s; return n ? n.map(v => v * t) : unit(f); });
    for (let i = 0; i < R - 1; i++) for (let j = 0; j < (w ? C : C - 1); j++) {
      const m = typeof mat === 'function' ? mat(i, j) : mat; if (m == null) continue;
      const q = s > 0 ? [[i, j], [i, j + 1], [i + 1, j + 1], [i + 1, j]] : [[i, j + 1], [i, j], [i + 1, j], [i + 1, j + 1]];
      this.n4(q.map(([a, b]) => G[a][b % C]), q.map(([a, b]) => nn(a, b)), q.map(([a, b]) => uv(G[a][b % C], a, b)), m, part, { ...o, a: o.occ && q.map(([a, b]) => o.occ(G[a][b % C], a, b)) });
    }
  }
  // level rings [y, rx, rz, x, z] stacked into a body
  rings(L, sides, mat, part, o = {}) { this.sheet(L.map(([y, rx, rz = rx, x = 0, z = 0]) => Array.from({ length: sides }, (_, j) => { const a = -j / sides * TAU; return [x + cos(a) * rx, y, z + sin(a) * rz]; })), mat, part, { wrap: 1, from: [L[0][3] || 0, (L[0][0] + L[L.length - 1][0]) / 2, L[0][4] || 0], uv: (p, i, j) => [j / sides * TAU * L[0][1], p[1]], ...o }); }
  // a round bar through points [x, y, z, r]
  pipe(P, sides, mat, part, o = {}) {
    const G = []; let u = null;
    P.forEach((p, i) => { const t = unit(sub(P[min(P.length - 1, i + 1)], P[max(0, i - 1)])); u ||= abs(t[1]) > .8 ? [1, 0, 0] : [0, 1, 0]; u = unit(mad(u, t, -dot(u, t))); const v = cross(t, u); G.push(Array.from({ length: sides }, (_, j) => { const a = j / sides * TAU; return [0, 1, 2].map(k => p[k] + (u[k] * cos(a) + v[k] * sin(a)) * p[3]); })); });
    let len = 0; const run = P.map((p, i) => (len += i ? hypot(...sub(p, P[i - 1])) : 0));
    this.sheet(G, mat, part, { wrap: 1, ...o, uv: (p, i, j) => [j / sides * TAU * P[i][3], run[i]], axis: 1 });
  }
  // rounded box standing on y0
  slab(x0, y0, z0, x1, y1, z1, mat, part = 0, o = {}) {
    const c = [(x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2], F = (P, n, u, v) => this.n4(P, [n, n, n, n], P.map(p => [p[u], p[v]]), mat, part, o);
    F([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0, 0, 1], 0, 1); F([[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]], [0, 0, -1], 0, 1);
    F([[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]], [1, 0, 0], 2, 1); F([[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], [-1, 0, 0], 2, 1);
    F([[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]], [0, 1, 0], 0, 2); if (!o.open) F([[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], [0, -1, 0], 0, 2);
  }
  // a cushion: a box with its edges rounded over by r, on any frame. c: middle, h: half sizes, U V W: its axes
  pad(c, h, r, mat, part = 0, o = {}) {
    const U = o.U || [1, 0, 0], V = o.V || [0, 1, 0], W = o.W || cross(U, V), n = o.n ?? 2, P = [], put = (x, y, z) => [0, 1, 2].map(k => c[k] + U[k] * x + V[k] * y + W[k] * z);
    for (let q = 0; q < 4; q++) for (let i = 0; i <= n; i++) { const a = (q + i / n) * PI / 2, sx = q === 0 || q === 3 ? 1 : -1, sz = q < 2 ? 1 : -1; P.push([sx * (h[0] - r) + cos(a) * r, sz * (h[2] - r) + sin(a) * r, cos(a), sin(a)]); }
    const row = (t, y) => P.map(([x, z, a, b]) => put(x - a * r * t, y, z - b * r * t)), L = [row(1, -h[1]), row(.3, -h[1] + r * .3), row(0, -h[1] + r), row(0, h[1] - r), row(.3, h[1] - r * .3), row(1, h[1])];
    this.sheet(L, mat, part, { ...o, wrap: 1, from: c, axis: 0, uv: (p, i, j) => { const d = sub(p, c); return [dot(d, abs(dot(d, U)) / h[0] > abs(dot(d, W)) / h[2] ? W : U), dot(d, V)]; } });
    for (const s of [1, -1]) { const G = [1, .33, -.33, -1].map(z => [1, 0, -1].map(x => put(x * (h[0] - r), s * h[1], z * (h[2] - r)))); this.sheet(G, mat, part, { ...o, wrap: 0, face: V.map(v => v * s), uv: p => { const d = sub(p, c); return [dot(d, U), dot(d, W)]; } }); }
  }
  disc(x, y, z, r, n, face, mat, part, o = {}) {
    const f = unit(face), u = unit(abs(f[1]) > .9 ? [1, 0, 0] : cross([0, 1, 0], f)), v = cross(f, u), P = i => { const a = i / n * TAU; return [0, 1, 2].map(k => [x, y, z][k] + (u[k] * cos(a) + v[k] * sin(a)) * r); };
    for (let i = 1; i < n - 1; i += 2) { const q = [P(0), P(i), P(i + 1), P(min(i + 2, n - 1))]; this.n4(q, [f, f, f, f], q.map(p => [dot(sub(p, [x, y, z]), u) / r, dot(sub(p, [x, y, z]), v) / r]), mat, part, o); }
  }
}
