// The people. Bodies, clothes, heads and hair are described as smooth solids that melt into one
// another; nets are then drawn tight over them, fine ones for close by and coarse ones for far off.
// Every point of a net knows the two bones of gait.js it hangs on. Metres, y up, z forward, x left.
import { J, B } from './gait.js';
import { M, STRIDE, WORDS } from './builder.js';

const { sin, cos, abs, min, max, sqrt, hypot, PI, round, floor, pow, atan2, exp } = Math, TAU = PI * 2;
const lerp = (a, b, t) => a + (b - a) * t, sat = v => min(1, max(0, v)), sm = (a, b, x) => { const t = sat((x - a) / (b - a)); return t * t * (3 - 2 * t); };
const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], unit = v => { const l = hypot(...v) || 1; return v.map(c => c / l); };
const AD = J.armDir, SHO = J.sho, UA = .285, FA = .252;

// ------------------------------------------------------------------ solids. Each is a function of a point: metres outside its skin, negative within
const cone = ([ax, ay, az], [bx, by, bz], ra, rb, flat = 1) => { const dx = bx - ax, dy = by - ay, dz = bz - az, q = 1 / (dx * dx + dy * dy + dz * dz); return (x, y, z) => { const px = x - ax, py = y - ay, pz = z - az, h = min(1, max(0, (px * dx + py * dy + pz * dz) * q)), ex = px - dx * h, ey = py - dy * h, ez = (pz - dz * h) * flat; return sqrt(ex * ex + ey * ey + ez * ez) - ra - (rb - ra) * h; }; };
const ball = (cx, cy, cz, rx, ry = rx, rz = rx) => { const a = 1 / rx, b = 1 / ry, c = 1 / rz; return (x, y, z) => { const p = (x - cx) * a, q = (y - cy) * b, r = (z - cz) * c, k = sqrt(p * p + q * q + r * r), g = sqrt(p * p * a * a + q * q * b * b + r * r * c * c); return g < 1e-6 ? -min(rx, ry, rz) : k * (k - 1) / g; }; };
const meld = (k, ...f) => (x, y, z) => { let d = f[0](x, y, z); for (let i = 1; i < f.length; i++) { const e = f[i](x, y, z), h = k - abs(d - e); d = min(d, e) - (h > 0 ? h * h / (4 * k) : 0); } return d; };
const cut = (k, f, g) => (x, y, z) => { const d = f(x, y, z), e = -g(x, y, z), h = k - abs(d - e); return max(d, e) + (h > 0 ? h * h / (4 * k) : 0); };
const both = f => (x, y, z) => f(abs(x), y, z);
// a body of changing girth round an upright line: rows of height, half width, depth in front, depth behind, middle
function lathe(rows, ex = 2.25) {
  const y0 = rows[0][0], y1 = rows[rows.length - 1][0], N = Math.ceil((y1 - y0) / .008), T = new Float32Array((N + 1) * 4), n = rows.length;
  for (let c = 0; c < 4; c++) { const Y = rows.map(r => r[c + 1] ?? 0), d = [], m = []; for (let i = 0; i < n - 1; i++) d.push((Y[i + 1] - Y[i]) / (rows[i + 1][0] - rows[i][0])); m.push(d[0]); for (let i = 1; i < n - 1; i++) m.push((d[i - 1] + d[i]) / 2); m.push(d[n - 2]); let i = 0; for (let k = 0; k <= N; k++) { const y = lerp(y0, y1, k / N); while (i < n - 2 && y > rows[i + 1][0]) i++; const h = rows[i + 1][0] - rows[i][0], t = (y - rows[i][0]) / h, u = 1 - t; T[k * 4 + c] = Y[i] * u * u * (1 + 2 * t) + m[i] * h * t * u * u + Y[i + 1] * t * t * (3 - 2 * t) - m[i + 1] * h * t * t * u; } }
  return (x, y, z) => { const v = min(N - 1e-3, max(0, (y - y0) / (y1 - y0) * N)), i = floor(v), f = v - i, g = c => T[i * 4 + c] + (T[i * 4 + c + 4] - T[i * 4 + c]) * f, rx = g(0), q = z - g(3), rz = q > 0 ? g(1) : g(2), a = abs(x) / rx, b = abs(q) / rz, k = pow(pow(a, ex) + pow(b, ex), 1 / ex), d = k > 1e-3 ? hypot(x, q) * (1 - 1 / k) : -min(rx, rz), e = max(y0 - y, y - y1); return e > 0 ? (d > 0 ? hypot(d, e) : e) : max(d, e); };
}
const wav = (x, y, z) => sin(x * 31 + y * 9 + 1.3) * sin(y * 37 - z * 11 + 2.1) * .5 + sin(z * 29 + y * 13 - x * 7 + .4) * sin(x * 17 + y * 23 + 5) * .5;

// ------------------------------------------------------------------ nets
class Net {
  constructor() { this.v = []; this.ix = []; this.n = 0; this.bend = []; }
  point(p, n, occ, u, v, part, style, w, tag = 0) { this.v.push(p[0], p[1], p[2], n[0], n[1], n[2], occ, u, v, part, style, w[0], w[1], w[2], tag); return this.n++; }
  done(mat = M.BODY) {
    const n = this.n, buf = new ArrayBuffer(n * STRIDE), f = new Float32Array(buf), i8 = new Int8Array(buf), u8 = new Uint8Array(buf), a = this.v; let r = 0;
    for (let i = 0; i < n; i++) { const k = i * 15, o = i * WORDS, b = o * 4; for (let c = 0; c < 3; c++) { f[o + c] = a[k + c]; i8[b + 12 + c] = round(a[k + 3 + c] * 127); } u8[b + 15] = 127 * sat(a[k + 6]); f[o + 4] = a[k + 7]; f[o + 5] = a[k + 8]; f[o + 6] = a[k + 14]; f[o + 7] = 1; u8[b + 32] = mat; u8[b + 33] = a[k + 9]; u8[b + 34] = 255 * (this.bend[i] || 0); u8[b + 35] = a[k + 10]; u8[b + 36] = a[k + 11]; u8[b + 37] = a[k + 12]; u8[b + 38] = 255 * a[k + 13]; r = max(r, hypot(a[k], a[k + 1], a[k + 2])); }
    return { verts: buf, n, index: new Uint32Array(this.ix), r };
  }
}
// how far a ray from inside a solid runs before it comes out. A straight line between the last two places tells where the skin should be,
// again and again until it is hit. An end that stays a second time counts half, or the other would only creep up to the skin
function cast(F, x, y, z, a, b, c, far) {
  let d = F(x, y, z), t = 0, t0 = 0, d0 = d, m = 0, was = 0; if (d >= 0) return 0;
  while (d < 0) { if (t >= far) return far; t0 = t; d0 = d; t = min(far, t + max(.0025, -d * .85)); d = F(x + a * t, y + b * t, z + c * t); }
  for (let k = 0; k < 20; k++) { m = lerp(t0, t, d0 / (d0 - d)); const e = F(x + a * m, y + b * m, z + c * m); if (abs(e) < 1e-7) break; if (e < 0) { t0 = m; d0 = e; if (was < 0) d /= 2; } else { t = m; d = e; if (was > 0) d0 /= 2; } was = e; } return m;
}
function slope(F, x, y, z, e = .004) { const a = F(x + e, y - e, z - e), b = F(x - e, y - e, z + e), c = F(x - e, y + e, z - e), d = F(x + e, y + e, z + e); return unit([a - b - c + d, -a - b + c + d, -a + b - c + d]); }

// R: rings, each [x, y, z of its middle, farthest reach, lift of the rays, more lift in front]. The rays lie in the plane of X and Z
function wrap(net, F, R, n, part, style, skin, o = {}) {
  if (net.thin) { n = max(4, round(n * .62)); if (R.length > 3) R = R.filter((_, i) => i % 2 === 0 || i === R.length - 1); } // somebody the height of a thumbnail
  const X = o.X || [1, 0, 0], Z = o.Z || [0, 0, 1], Y = cross(Z, X), A = o.shade, first = net.n, ang = o.ang || (t => t * TAU); let run = 0, last = null;
  R.forEach(([x, y, z, far, lift = 0, front = 0, inset = 0], i) => { if (last) run += hypot(x - last[0], y - last[1], z - last[2]); last = [x, y, z]; let round_ = 0, was = null;
    for (let j = 0; j <= n; j++) {
      const a = ang((j % n) / n), c = cos(a), s = sin(a), e = lift + front * (s > 0 ? s * s : 0), ce = cos(e), se = sin(e), dx = (X[0] * c + Z[0] * s) * ce + Y[0] * se, dy = (X[1] * c + Z[1] * s) * ce + Y[1] * se, dz = (X[2] * c + Z[2] * s) * ce + Y[2] * se, lim = o.half && x * dx < -1e-5 ? min(far, max(.002, (abs(x) - .0004) / abs(dx))) : far;
      const t = max(0, cast(F, x, y, z, dx, dy, dz, lim) - inset), p = [x + dx * t, y + dy * t, z + dz * t];  let g = slope(F, ...p); if (t <= 0 || t >= lim) g = [dx, dy, dz]; if (inset) g = g.map(v => -v);
      let occ = 1; if (A) { let q = 0; for (const [h, w] of [[.018, .9], [.05, .75], [.11, .5]]) q += w * sat((h - A(p[0] + g[0] * h, p[1] + g[1] * h, p[2] + g[2] * h)) / h); occ = max(.12, 1 - q * .62); } if (!part) occ = lerp(1, occ, .52); if (inset && part) occ *= .35;
      if (was) round_ += hypot(p[0] - was[0], p[1] - was[1], p[2] - was[2]); was = p; const w = skin(p[0], p[1], p[2]); if (o.mark) net.bend[net.n] = o.mark(p[0], p[1]); if (o.sink) { const d = o.sink(w); if (d > 0) for (let q = 0; q < 3; q++) p[q] += (inset ? 1 : -1) * g[q] * d; } net.point(p, g, occ, round_, run, part, style, w, o.tag || 0);
    } });
  const w = n + 1; for (let i = 0; i < R.length - 1; i++) for (let j = 0; j < n; j++) { const a = first + i * w + j, b = a + 1, c = b + w, d = a + w; net.ix.push(a, b, c, a, c, d); }
  if (o.cap) for (const [i, k] of o.cap === 2 ? [[0, 1], [R.length - 1, 0]] : [[R.length - 1, 0]]) { const a = first + i * w; let m = [0, 0, 0]; for (let j = 0; j < n; j++) for (let q = 0; q < 3; q++) m[q] += net.v[(a + j) * 15 + q] / n; const nn = Y.map(v => (k ? -v : v)), c = net.point(m, R.length > 1 && dot(nn, [R[R.length - 1][0] - R[0][0], R[R.length - 1][1] - R[0][1], R[R.length - 1][2] - R[0][2]]) * (k ? -1 : 1) < 0 ? nn.map(v => -v) : nn, .9, 0, run, part, style, skin(...m), o.tag || 0); for (let j = 0; j < n; j++) net.ix.push(a + j, a + j + 1, c); }
}
// a sheet given point by point, for bags and other made things. Normals from the shape itself
function sheet(net, G, part, style, bone, o = {}) {
  const R = G.length, C = G[0].length, first = net.n, mid = [0, 0, 0]; G.forEach(r => r.forEach(p => { for (let q = 0; q < 3; q++) mid[q] += p[q] / (R * C); }));
  for (let i = 0; i < R; i++) for (let j = 0; j < C; j++) { const a = G[i][o.ring ? (j + C - 1) % C : max(0, j - 1)], b = G[i][o.ring ? (j + 1) % C : min(C - 1, j + 1)], c = G[max(0, i - 1)][j], d = G[min(R - 1, i + 1)][j]; let n = cross(add(b, a, -1), add(d, c, -1)); const p = G[i][j]; n = hypot(...n) < 1e-9 ? unit(add(p, mid, -1)) : unit(n); if (dot(n, o.face || add(p, o.from ? o.from(p) : mid, -1)) < 0) n = n.map(v => -v); net.point(p, n, o.occ ? o.occ(p) : 1, o.u ? o.u(p) : j / (C - 1), o.v ? o.v(p) : i / (R - 1), part, style, typeof bone === 'function' ? bone(...p) : [bone, bone, 0], o.tag || 0); }
  for (let i = 0; i < R - 1; i++) for (let j = 0; j < (o.ring ? C : C - 1); j++) { const a = first + i * C + j, b = first + i * C + (j + 1) % C; net.ix.push(a, b, b + C, a, b + C, a + C); }
}
const rod = (net, P, n, part, style, bone, tag = 0) => { let u = null; const G = P.map((p, i) => { const t = unit(add(P[min(P.length - 1, i + 1)], P[max(0, i - 1)], -1)); u ||= abs(t[1]) > .8 ? [1, 0, 0] : [0, 1, 0]; u = unit(add(u, t, -dot(u, t))); const v = cross(t, u); return Array.from({ length: n }, (_, j) => { const a = j / n * TAU; return [0, 1, 2].map(k => p[k] + (u[k] * cos(a) + v[k] * sin(a)) * p[3]); }); }); sheet(net, G, part, style, bone, { ring: 1, tag, from: p => { let b = P[0], d = 9; for (let i = 0; i < P.length - 1; i++) { const e = add(P[i + 1], P[i], -1), h = sat(dot(add(p, P[i], -1), e) / dot(e, e)), q = add(P[i], e, h), l = hypot(...add(p, q, -1)); if (l < d) { d = l; b = q; } } return b; } }); };
// a box with soft corners
const block = (net, [x0, y0, z0], [x1, y1, z1], r, part, style, bone) => { const cx = (x0 + x1) / 2, cz = (z0 + z1) / 2, ring = (y, k) => Array.from({ length: 12 }, (_, j) => { const q = floor(j / 3), a = (j % 3) / 2 * PI / 2 + q * PI / 2, sx = [1, -1, -1, 1][q], sz = [1, 1, -1, -1][q]; return [cx + sx * ((x1 - x0) / 2 - r) + cos(a) * (r - k), y, cz + sz * ((z1 - z0) / 2 - r) + sin(a) * (r - k)]; }), mid = y => ring(y, 0).map(() => [cx, y, cz]); sheet(net, [mid(y0), ring(y0, r * .6), ring(y0 + r * .6, 0), ring(y1 - r * .6, 0), ring(y1, r * .6), mid(y1)], part, style, bone, { ring: 1, u: p => (p[0] - x0) / (x1 - x0) + (p[2] - z0), v: p => (p[1] - y0) / (y1 - y0) }); };

// ------------------------------------------------------------------ which bones carry a point
const mixw = (a, b, t) => [a, b, sat(t)], along = (x, y, z) => (x - SHO[0]) * AD[0] + (y - SHO[1]) * AD[1], offArm = (x, y, z) => { const s = min(UA + FA, max(0, along(x, y, z))); return hypot(x - SHO[0] - AD[0] * s, y - SHO[1] - AD[1] * s, z - SHO[2]); };
const armBone = (x, y, z) => { const l = x > 0, s = along(abs(x), y, z); return s < UA * .5 ? mixw(B.CHE, l ? B.LUA : B.RUA, sm(-.075, .055, s)) : s < UA + FA * .55 ? mixw(l ? B.LUA : B.RUA, l ? B.LFA : B.RFA, sm(UA - .045, UA + .045, s)) : mixw(l ? B.LFA : B.RFA, l ? B.LHA : B.RHA, sm(UA + FA - .02, UA + FA + .025, s)); };
const trunkBone = (core, R) => (x, y, z) => { // R: how thick the arm is with its sleeve. Whichever of the two skins is nearer has the point
  const ax = abs(x); if (y > 1.10 && ax > .09) { const s = along(ax, y, z), u = sm(.07, .20, s), t = sm(-.075, .055, s) * sm(-.050 + .035 * u, .034 - .029 * u, core(x, y, z) - offArm(ax, y, z) + R); if (t > .004) return mixw(B.CHE, x > 0 ? B.LUA : B.RUA, t); }
  if (y > 1.40) return mixw(B.CHE, B.NEC, sm(1.445, 1.52, y) * sm(.13, .07, ax)); return y > 1.12 ? mixw(B.SPI, B.CHE, sm(1.12, 1.24, y)) : mixw(B.PEL, B.SPI, sm(.98, 1.10, y));
};
// a sleeve follows the trunk's own rule as far as the armpit, or the two nets would part when the arm swings
const sleeveBone = trunk => (x, y, z) => (along(abs(x), y, z) >= .235 ? armBone : trunk)(x, y, z);
// metres past the seam of the armhole, for the painter. The trunk has a sleeve side only above the armpit
const armhole = xs => (x, y, sleeve) => { const d = abs(x) - xs - .157 + .9 * (y - 1.375) ** 2; return sat(.5 + (sleeve ? d : min(d, y - 1.315)) / .1); };
const legBone = (x, y, z) => { const l = x > 0, t = l ? B.LTH : B.RTH; return y > .70 ? mixw(B.PEL, t, sm(.99, .84, y) * sm(-.01, .045, abs(x))) : mixw(t, l ? B.LSH : B.RSH, sm(.555, .445, y)); };
const skirtBone = (x, y, z) => (y > .99 ? mixw(B.PEL, B.SPI, sm(.98, 1.10, y)) : z > 0 ? mixw(B.PEL, B.SF, sm(.98, .86, y) * sm(-.02, .09, z)) : mixw(B.PEL, B.SB, sm(.98, .86, y) * sm(.02, -.09, z)));
// a long skirt or coat below the seat: in front with the leading thigh, behind with the trailing one, between them at the sides
const hemBone = (x, y, z) => (y > .86 ? skirtBone(x, y, z) : mixw(B.SB, B.SF, sm(-.11, .11, z)));
const headBone = (x, y, z) => (y > 1.555 ? [B.HEA, B.HEA, 0] : y > 1.50 ? mixw(B.NEC, B.HEA, sm(1.50, 1.56, y)) : mixw(B.CHE, B.NEC, sm(1.42, 1.50, y)));
const footBone = (x, y, z) => mixw(x > 0 ? B.LFO : B.RFO, x > 0 ? B.LTO : B.RTO, sm(J.ball[2] - .018, J.ball[2] + .022, z)), all = b => () => [b, b, 0];

// ------------------------------------------------------------------ bodies
const BODY = { // height, half width, depth in front, depth behind, middle
  m: [[.70, .146, .094, .106, -.004], [.80, .150, .096, .110, -.004], [.88, .167, .106, .124, -.006], [.95, .168, .108, .116, -.004], [1.03, .151, .106, .098, 0], [1.12, .143, .106, .090, 0], [1.22, .154, .116, .099, -.006], [1.31, .164, .118, .106, -.012], [1.39, .146, .096, .100, -.018], [1.45, .080, .066, .076, -.022], [1.50, .058, .054, .058, -.020]],
  f: [[.70, .152, .094, .110, -.004], [.80, .157, .096, .114, -.004], [.88, .176, .102, .130, -.006], [.95, .171, .102, .120, -.004], [1.03, .142, .094, .096, 0], [1.12, .122, .088, .082, 0], [1.20, .131, .098, .086, -.004], [1.27, .141, .112, .092, -.008], [1.34, .141, .100, .094, -.012], [1.41, .112, .075, .084, -.018], [1.46, .064, .054, .062, -.021], [1.50, .049, .046, .049, -.020]],
};
const PART = { SKIN: 0, HAIR: 1, TOP: 2, LEGS: 3, SHOES: 4, BAG: 5, EXTRA: 6, SHIRT: 7, HARD: 8 };
// styles, read again by the shader: tops 1 jacket 2 coat 3 hood 4 tee 5 shirt 6 dress 7 knit 8 quilted 9 trench; legs 1 pressed 2 jeans 3 loose 4 skirt
const fit = (sex, girth, thick) => BODY[sex].map(([y, a, f, b, c]) => { const t = typeof thick === 'function' ? thick(y) : thick; return [y, a * girth + t, f * girth + t, b * girth + t, c]; });

function person(net, o, q) {
  const f = o.sex === 'f', g = o.girth || 1, S = o.top, N = (a, b, c) => [a, b, c][q], few = L => (q === 0 ? L : L.filter((_, i) => i === 0 || i === L.length - 1 || i % (q === 1 ? 2 : 4) === 0));
  // ---- what each layer is made of
  const T = { 1: .024, 2: .034, 3: .026, 4: .012, 5: .014, 6: .008, 7: .021, 8: .046, 9: .030 }[S], loose = { 1: .012, 2: .012, 3: .014, 4: .012, 5: .014, 6: 0, 7: .010, 8: .008, 9: .014 }[S], hem = { 1: .775, 2: .50, 3: .865, 4: .86, 5: .875, 6: .56, 7: .885, 8: .84, 9: .52 }[S], long = hem < .7;
  const flare = y => T + loose * exp(-(((y - 1.11) / .13) ** 2)) + (S === 6 ? .050 * sm(.95, .55, y) - .010 * sm(1.0, 1.06, y) * sm(1.2, 1.1, y) : long ? .046 * sm(1.0, .5, y) : S === 1 ? .010 * sm(.98, .80, y) : 0);
  const rows = fit(o.sex, g, flare); if (long) { const r0 = rows.shift(); rows.unshift([hem - .05, r0[1] + (S === 6 ? .034 : .026), r0[2] + .044, r0[3] + .034, 0], [.68, r0[1] + .010, r0[2] + .020, r0[3] + .014, -.002]); }
  const bust = f && S !== 2 && S !== 8 ? both(ball(.066, 1.262, .070 + T * .6, .060 + T * .4, .058 + T * .3, .052 + T * .4)) : null, sr = (f ? .0415 : .0465) * (g * .5 + .5), xs = f ? -.010 : 0;
  const sl = { 1: .017, 2: .024, 3: .018, 4: .017, 5: .013, 6: .010, 7: .015, 8: .033, 9: .022 }[S], yoke = both(cone([.040, 1.462, -.022], [SHO[0] - .010 + xs, SHO[1] + .004, SHO[2]], (f ? .036 : .042) + T * .62, sr + sl * .9)), stop = { 4: .165, 5: o.rolled ? .345 : UA + FA - .004, 6: o.sleeve ?? .10 }[S] ?? UA + FA + .006;
  const P = s => [SHO[0] + xs + AD[0] * s, SHO[1] + AD[1] * s, SHO[2] + .004 * sm(UA, UA + FA, s)], arm1 = cone(P(0), P(UA), sr + sl, sr * .83 + sl), arm2 = cone(P(UA), P(UA + FA + .03), sr * .83 + sl, sr * .60 + sl * .85), core0 = lathe(rows, S === 8 ? 2.05 : 2.3), core = bust ? meld(.035, core0, bust) : core0;
  // creases: across the crook of the elbow, slack above the hem, long falls in a skirt
  const soft = { 1: .55, 2: .6, 3: 1.15, 4: .8, 5: 1, 6: .5, 7: 1, 8: .3, 9: .8 }[S], crease = (x, y, z) => { const ax = abs(x), s = along(ax, y, z); let d = 0; if (ax > .15 && y < 1.40 && offArm(ax, y, z) < .11) { const e = s - UA, inner = sm(-.05, .03, z - SHO[2]) * .75 + .25; d += .0060 * soft * inner * (exp(-((e / .011) ** 2)) * -1.1 + exp(-(((e - .026) / .012) ** 2)) + exp(-(((e + .026) / .012) ** 2)) + .55 * exp(-(((e - .055) / .014) ** 2)) + .5 * exp(-(((e + .056) / .014) ** 2))) + .0042 * soft * sin(s * 120 + z * 40) * sm(UA + FA - .09, UA + FA - .02, s) * (stop > .5 ? 1 : 0); }
    else { d += .0036 * soft * wav(x * .8, y * 1.6, z * .8) * sm(1.40, 1.25, y); if (S === 3 || S === 7 || S === 4 || S === 5) d += .0050 * soft * sin(y * 95 + x * 22 + z * 14) * exp(-(((y - hem - .055) / .035) ** 2)); if (long) { const a = atan2(z, x); d += (S === 6 ? .0095 : .0060) * sin(a * (S === 6 ? 11 : 7) + 1.2 + y * 3) * sm(.98, .62, y); } } return d; };
  const quilt = S === 8 ? (x, y, z) => { const ax = abs(x), s = ax > .17 && y < 1.40 ? along(ax, y, z) : 1.44 - y; return .0105 * sqrt(abs(sin(s / .062 * PI))) - .006; } : null;
  const arms = both(meld(.02, arm1, arm2)), stub = both(cone(P(-.004), P(.045), sr + sl, sr * (1 - .17 * .045 / UA) + sl)), make = limbs => (x, y, z) => { let d = core(x, y, z), e = yoke(x, y, z), h = .05 - abs(d - e); d = min(d, e) - (h > 0 ? h * h / .2 : 0); e = (limbs ? arms : stub)(x, y, z); h = .034 - abs(d - e); d = min(d, e) - (h > 0 ? h * h / .136 : 0); d -= crease(x, y, z); if (quilt) d -= quilt(x, y, z); return d; }, top = make(1), trunk = make(0);
  // ---- legs
  const L = o.legs, hang = S === 6 || o.skirt, hp = { 1: .012, 2: .008, 3: .014, 4: 0 }[L] ?? 0, kr = { 1: .068, 2: .060, 3: .084 }[L] || .054, hr = { 1: .061, 2: .050, 3: .100 }[L] || .036, low = o.boots ? .24 : L === 3 ? .034 : .046, rim = o.skirt ? .52 : hem;
  const hips = lathe(fit(o.sex, g, hp).filter(r => r[0] < 1.10), 2.3), th = cone([J.hip[0] + .002, .90, -.004], J.kne, (f ? .092 : .088) * g + hp, kr), sh = cone(J.kne, [J.ank[0], .05, -.012], kr, hr), calf = ball(.099, .345, -.016, .052, .115, .054), foot = cone([J.ank[0], .068, -.020], [J.ank[0] + .005, .036, .070], .0335, .0270), bareBone = (x, y, z) => (y > .125 ? legBone(x, y, z) : mixw(x > 0 ? B.LSH : B.RSH, x > 0 ? B.LFO : B.RFO, sm(.125, .075, y)));
  const bare = !L, legF = both(meld(.05, hips, bare ? meld(.03, cone([J.hip[0], .90, 0], J.kne, .088 * g, .053), cone(J.kne, [J.ank[0], .10, -.018], .050, .034), calf, foot) : meld(.05, th, sh))), leg = bare ? (x, y, z) => legF(x, y, z) + .040 * sm(rim + .04, .80, y) : (x, y, z) => { const ax = abs(x) - lerp(J.ank[0], J.kne[0], sat((y - .07) / .43)); let d = legF(x, y, z); const fr = sm(-.01, .05, z);
    d -= .0055 * sin(y * 128 + ax * 26) * sm(.20, .085, y) * (.35 + .65 * fr) + .0022 * sin(y * 92 - 1) * exp(-(((y - .495) / .055) ** 2)) * (1.1 - fr) + .0022 * sin(y * 85 + abs(ax) * 95) * exp(-(((y - .845) / .06) ** 2)) * fr + .0028 * wav(x, y * .7, z); if (L === 1) d -= .0050 * exp(-((ax / .010) ** 2)) * sm(.90, .75, y); if (L === 3) d -= .0060 * sin(atan2(z, ax) * 5 + 1) * sm(.75, .2, y); return d + .020 * sm(hem + .004, hem + .045, y) + (o.boots ? .014 * sm(.33, .30, y) : 0); };
  // ---- head
  const H = head(o), neck = meld(.02, cone([0, 1.42, -.028], [0, 1.585, -.012], f ? .049 : .058, f ? .046 : .055), both(cone([.030, 1.565, -.030], [.018, 1.445, .018], .018, .013))), skull = meld(.016, H.solid, neck), shade = (x, y, z) => min(top(x, y, z), y < 1.04 ? leg(x, y, z) : 9, y > 1.38 ? skull(x, y, z) : 9);
  // ---- nets. The trunk first: level rings, then a fan of rays over the shoulders, then the neckline
  const up = [.80, .84, .88, .92, .96, 1.0, 1.04, 1.08, 1.12, 1.16, 1.20, 1.24, 1.28, 1.32].filter(y => y > hem + .025), low_ = long ? [.56, .62, .68, .74].filter(y => y > hem + .03) : [], ys = few([hem, hem + .018, ...low_, ...up]), topB = trunkBone(core, sr + sl), seam = armhole(xs), tb = (x, y, z) => (y < .99 ? (long ? hemBone(x, y, z) : S === 6 ? hemBone(x, y, z) : mixw(...skirtBone(x, y, z))) : topB(x, y, z)), c0 = -.010;
  const lip = [[0, hem + .016, c0, .4, 0, 0, .012], [0, hem + .001, c0, .4, 0, 0, .006]], fan = [[.10], [.24], [.38], [.54], [.74], [.95]].filter((_, i) => !q || i % 2 === 1 || (q < 2 && i === 2)).map(([l]) => [0, 1.335, -.014, .30, l, l > .7 ? { 6: -.24 }[S] || 0 : 0]), open = { 4: [1.17, -.25], 5: [1.19, -.22], 6: [1.10, -.52], 7: [1.19, -.21], 3: [1.18, -.24] }[S] || [1.17, -.18];
  wrap(net, trunk, [...(q ? [] : lip), ...ys.map(y => [0, y, c0, .4]), ...fan, [0, 1.335, -.014, .30, ...open], ...(q ? [] : [[0, 1.335, -.014, .30, open[0] + .012, open[1], .006]])], N(36, 20, 10), PART.TOP, S, tb, { shade, tag: o.roll ? 1 : 0, mark: (x, y) => seam(x, y, 0) });
  // sleeves, and the arms that come out of short ones
  const slb = sleeveBone(topB);
  const armRings = (a, b, step, far) => { const r = [], n = max(1, round((b - a) / step)); for (let i = 0; i <= n; i++) { const s = lerp(a, b, i / n); r.push([...P(s), far]); } return r; }, X = [AD[1], -AD[0], 0], frame = s => ({ X: [X[0] * s, X[1], 0], Z: [0, 0, 1] });
  for (const s of [1, -1]) {
    const flip = R => R.map(([x, ...r]) => [x * s, ...r]), st = N(.022, .055, .13), R = armRings(-.012, stop, st, .105); R.unshift([...P(-.030), .105, 0, 0, .016]); if (!q) R.push([...P(stop + .001), .1, 0, 0, .004], [...P(stop - .012), .1, 0, 0, .010]);
    wrap(net, top, flip(R), N(16, 9, 6), PART.TOP, S, slb, { ...frame(s), shade, mark: (x, y) => seam(x, y, 1), sink: w => .024 * sm(.50, .22, w[1] === B.LUA || w[1] === B.RUA ? w[2] : w[0] === B.CHE || w[0] === B.SPI || w[0] === B.PEL ? 0 : 1) }); // it dives under the trunk's net where the arm has little say
    if (stop < .5) { const fore = (x, y, z) => { const a = along(x, y, z), q = P(min(UA + FA + .03, max(UA, a))), u = sm(UA + .05, UA + FA - .01, a), k = lerp(1, .70, u), r = lerp(sr * .86, .0282, u) + .003 * sm(UA, UA + .06, a) * sm(UA + .17, UA + .07, a), c = (x - q[0]) * AD[1] - (y - q[1]) * AD[0], b = z - q[2]; return (hypot(b, c / k) - r) * k; }, sk = both(meld(.02, cone(P(0), P(UA), sr, sr * .82), fore)); wrap(net, sk, flip([...armRings(stop - .02, UA + FA - .004, N(.03, .07, .16), .07), [...P(UA + FA + .008), .07, 0, 0, .0035], [...P(UA + FA + .016), .07, 0, 0, .012]].map(r => (r[6] ? [r[0], r[1], r[2], r[3], 0, 0, r[6]] : r))), N(10, 7, 5), PART.SKIN, 0, armBone, { ...frame(s), shade }); }
    else if (S === 1 && !q) { const sh_ = both(cone(P(UA + FA - .02), P(UA + FA + .02), sr * .60 + .007, sr * .58 + .007)); wrap(net, sh_, flip([[...P(UA + FA - .01), .05], [...P(UA + FA + .016), .05]]), 10, PART.SHIRT, 0, armBone, { ...frame(s), shade }); }
    hand(net, s, q, f ? .93 : 1, P(UA + FA));
  }
  // seat and legs
  if (!hang) wrap(net, leg, few([1.035, 1.0, .96, .92, .88, .85]).map(y => [0, y, -.006, .3]), N(24, 14, 8), PART.LEGS, L, legBone, { shade, cap: q ? 0 : 1, tag: S });
  if (o.skirt) { const sk = lathe([[.48, .199, .180, .186, 0], [.52, .196, .172, .178, 0], [.66, .190, .158, .166, 0], [.80, .184, .134, .150, -.004], [.92, .182, .114, .134, -.004], [1.03, .146, .100, .100, 0], [1.08, .136, .096, .092, 0]], 2.1), F = (x, y, z) => sk(x, y, z) - .0075 * sin(atan2(z, x) * 13 + y * 2) * sm(.86, .6, y) + .016 * sm(hem - .002, hem + .03, y); wrap(net, F, [...(q ? [] : [[0, .535, 0, .4, 0, 0, .008]]), ...few([.52, .56, .62, .68, .74, .80, .86, .92, .97, 1.02, 1.06]).map(y => [0, y, 0, .4])], N(34, 18, 9), PART.LEGS, 4, hemBone, { shade, tag: S }); }
  for (const s of [1, -1]) {
    const cx = y => (y > J.kne[1] ? lerp(J.kne[0], J.hip[0], sat((y - J.kne[1]) / .43)) : lerp(J.ank[0], J.kne[0], sat((y - .07) / .43))), cz = y => (y > .5 ? lerp(.010, -.002, sat((y - .5) / .4)) : lerp(-.016, .010, sat((y - .07) / .43)));
    const ys = bare ? [.80, .70, .60, .55, .50, .45, .39, .33, .26, .19, .14, .11, .09, .07, .05, .035] : [.90, .85, .80, .74, .68, .62, .57, .53, .495, .46, .42, .36, .30, .245, .205, .175, .145, .115, .085, low].filter(y => y >= low), R = (hang ? [.80, rim + .04, ...few(ys).filter(y => y < rim + .02)] : few(ys)).map(y => [s * cx(y), y, cz(y), .17]);
    const LF = s > 0 ? leg : leg; if (!bare && !q) R.push([s * cx(low), low + .001, cz(low), .17, 0, 0, .005], [s * cx(low), low + .014, cz(low), .17, 0, 0, .012]);
    wrap(net, LF, R.map(r => (s < 0 ? r : r)), N(15, 10, 6), bare ? PART.SKIN : PART.LEGS, bare ? 1 : L, bare ? bareBone : legBone, { shade, half: 1, X: [s, 0, 0], Z: [0, 0, 1], tag: S });
    shoe(net, s, q, o);
  }
  // the neck. A dress is cut so low that it shows the top of the chest too: there the net begins with a fan of rays, just under the cloth
  const cutLow = S === 6, bareNeck = cutLow ? meld(.025, (x, y, z) => trunk(x, y, z) + .010, skull) : skull, chest = cutLow ? [[1.0, -.52], [1.10, -.44], [1.22, -.36], [1.32, -.26]].filter((_, i) => !q || i !== 1).map(e => [0, 1.335, -.014, .30, ...e]) : [];
  wrap(net, bareNeck, [...chest, ...few(cutLow ? [1.52, 1.54] : [1.425, 1.45, 1.475, 1.50, 1.52, 1.54]).map(y => [0, y, lerp(-.026, -.008, sat((y - 1.44) / .14)), y > 1.53 ? .082 : .10]), [0, 1.556, -.008, .066], [0, 1.575, -.006, .066, 0, 0, .014]], N(16, 10, 6), PART.SKIN, o.beard ? 3 : 0, cutLow ? (x, y, z) => (y > 1.50 ? headBone : topB)(x, y, z) : headBone, { shade }); // it ends inside the jaw
  H.draw(net, q, shade, skull);
  if (!net.thin) collar(net, S, o, q, shade, trunk);
}

// ------------------------------------------------------------------ heads. The eyes, brows and lips are painted by the shader at the places given here
const EYE = [.0318, 1.6440, .0790];
// height, half width, reach in front and behind, middle
const SKULL = [[1.515, .006, .010, .010, .046], [1.528, .016, .022, .022, .048], [1.536, .0275, .027, .034, .049], [1.548, .0385, .033, .048, .048], [1.560, .0465, .042, .060, .038], [1.575, .0530, .054, .078, .026], [1.590, .0575, .064, .092, .016], [1.605, .0615, .072, .098, .008], [1.622, .0655, .077, .100, .002], [1.640, .0700, .080, .101, -.001], [1.660, .0740, .084, .102, -.003], [1.680, .0757, .087, .101, -.004], [1.700, .0738, .085, .096, -.006], [1.720, .0675, .077, .086, -.008]];
function head(o) {
  const f = o.sex === 'f', old = o.old ? 1 : 0, crown = ball(0, 1.680, -.0110, f ? .0732 : .0757, .0825, f ? .0920 : .0940), low = lathe(SKULL.map(([y, w, a, b, m]) => { const jaw = sm(1.63, 1.55, y); return [y, w * (f ? .965 - .11 * jaw : 1 + .02 * old * jaw), a - (f ? .0030 * jaw + .0015 * sm(1.64, 1.66, y) * sm(1.70, 1.67, y) : 0), b * (f ? .975 : 1), m]; }), 2.2), base = (x, y, z) => { const t = sm(1.660, 1.690, y); return t <= 0 ? low(x, y, z) : t >= 1 ? crown(x, y, z) : lerp(low(x, y, z), crown(x, y, z), t); };
  const cheek = both(ball(.0435, 1.6210, .0400, .0150, .0125, .0185)), brow = both(cone([.008, 1.6605, .0725], [.040, 1.6620, .0600], f ? .0075 : .0098, f ? .0060 : .0078)), pits = both(ball(.0335, 1.6460, .0985, .0180, .0108, .0165)), eyes = both(ball(EYE[0], EYE[1], EYE[2] - .0110, .0128, .0118, .0125));
  const nose = meld(.006, cone([0, 1.6490, .0790], [0, 1.6130, f ? .0935 : .0950], .0055, f ? .0076 : .0086), cone([0, 1.6100, .0930], [0, 1.6050, .0840], .0050, .0050)), wings = both(ball(f ? .0088 : .0098, 1.6105, .0835, .0066, .0060, .0085)), lip1 = both(cone([.0035, 1.5842, .0805], [.0165, 1.5800, .0725], f ? .0056 : .0048, .0030)), lip2 = both(cone([0, 1.5742, .0800], [.0125, 1.5775, .0730], f ? .0064 : .0056, .0034)), chin = ball(0, 1.5470, .0660, f ? .0140 : .0185, .0120, .0155);
  let solid = meld(.022, base, cheek, chin); solid = meld(.012, solid, brow); solid = cut(.012, solid, pits); solid = meld(.0035, solid, eyes); solid = meld(.010, solid, nose, wings); solid = meld(.0045, solid, lip1, lip2); const plain = solid;
  // an ear, tilted back and standing a little away from the head
  const ear = (() => { const cy = cos(.42), sy = sin(.42), ct = cos(.20), st = sin(.20), O = [.0735, 1.6330, -.0120], T = (x, y, z) => { const a = x - O[0], b = y - O[1], c = z - O[2], u = a * cy + c * sy, w = c * cy - a * sy; return [u, b * ct - w * st, w * ct + b * st]; }, shell = ball(0, 0, 0, .0085, .0315, .0185), lobe = ball(.001, -.0230, .0050, .0068, .0110, .0095), bowl = ball(.0110, .0030, .0010, .0085, .0215, .0110), g = cut(.004, meld(.006, shell, lobe), bowl); return { F: (x, y, z) => g(...T(abs(x), y, z)), O, d: [cy, 0, sy] }; })();
  const O = [0, 1.640, .002], front = .70, ang = t => { const a = t * TAU; return a - front * sin(a) + PI / 2; }, E = q => (q === 0 ? [-1.08, -.92, -.78, -.66, -.55, -.46, -.385, -.325, -.265, -.21, -.155, -.10, -.045, .01, .065, .13, .20, .29, .40, .53, .68, .85, 1.04, 1.25, 1.45] : q === 1 ? [-1.0, -.72, -.48, -.33, -.20, -.07, .05, .20, .42, .72, 1.08, 1.42] : [-.95, -.45, -.1, .3, .8, 1.35]);
  const draw = (net, q, shade, skull) => {
    wrap(net, skull, E(q).map(e => [...O, .15, e]), [38, 20, 10][q], PART.SKIN, o.beard ? 3 : f ? 4 : 2, all(B.HEA), { shade, ang, cap: 1, tag: o.hair === 'thin' ? 3 : o.hair === 'cap' ? 1 : 2 }); const hs = o.old || o.hair === 'thin' ? 2 : o.hair === 'afro' || o.hair === 'curl' ? 3 : 1;
    if (q < 2 && o.hair !== 'bob' && o.hair !== 'long') for (const s of [1, -1]) wrap(net, ear.F, (q ? [-.030, -.012, .012, .031] : [-.034, -.030, -.020, -.008, .004, .016, .026, .032]).map(h => [s * (ear.O[0] + .001 + (h < -.018 ? .001 : 0)), ear.O[1] + h * .98, ear.O[2] - h * .20 + (h < -.018 ? .003 : 0), .03]), q ? 7 : 12, PART.SKIN, 5, all(B.HEA), { shade: null, cap: 2 });
    // hair: a second surface over the scalp whose thickness runs out at the hairline
    const st = o.hair, D = { crop: .0045, side: .013, short: .011, curl: .024, afro: .050, bob: .017, long: .015, tail: .010, bun: .010, thin: .004, cap: .004, hood: .004 }[st] ?? .011;
    const line = (x, y, z) => { const a = atan2(abs(x), z), hl = st === 'thin' ? 1.712 : f ? 1.701 : 1.706; let t = lerp(hl, 1.655, sm(.55, 1.05, a)); t = lerp(t, f || st === 'bob' ? 1.60 : 1.628, sm(1.05, 1.40, a)); t = lerp(t, st === 'thin' ? 1.60 : 1.565, sm(1.75, 2.3, a)); return (y - t) / .016; };
    const lift = (x, y, z) => { const a = atan2(x, z), n = wav(x * 1.6, y * 1.2, z * 1.6), up = sm(1.68, 1.75, y); let d = D * (.55 + .65 * up); if (st === 'side') d += .010 * sm(-.055, .03, x) * up * sm(-.09, .06, z) - .007 * exp(-(((x + .036) / .007) ** 2)) * up; if (st === 'short') d += .004 * n + .004 * up; if (st === 'curl' || st === 'afro') d += (st === 'afro' ? .006 : .0065) * sin(x * 190) * sin(y * 180 + 1) * sin(z * 185 + 2) + .006 * n; if (st === 'bob' || st === 'long' || st === 'tail' || st === 'bun') d += .0022 * sin(a * 26 + y * 20) + .004 * up - .006 * exp(-((x / .006) ** 2)) * sm(1.69, 1.74, y) * (st === 'long' || st === 'bob' ? 1 : 0); return d; };
    if (st !== 'none') { const F = (x, y, z) => { const k = line(x, y, z); return plain(x, y, z) - (k > 0 ? lift(x, y, z) * sm(0, 1, k) : 0) + .006 * sm(.35, -.6, k); }; wrap(net, F, (q === 0 ? [-.78, -.64, -.5, -.37, -.25, -.14, -.03, .08, .19, .30, .41, .53, .66, .80, .95, 1.1, 1.25, 1.42] : q === 1 ? [-.7, -.42, -.18, .05, .25, .45, .7, 1.0, 1.35] : [-.6, -.1, .35, .8, 1.3]).map(e => [0, 1.645, -.006, .22, e]), [34, 18, 9][q], PART.HAIR, hs, all(B.HEA), { shade, cap: 1, ang: t => t * TAU - PI / 2 }); }
    const hb = (x, y, z) => (y > 1.52 ? [B.HEA, B.HEA, 0] : mixw(B.HEA, B.CHE, sm(1.52, 1.40, y)));
    if (st === 'bob' || st === 'long') { // what falls round the back and sides, open at the face
      const lo = st === 'bob' ? 1.535 : 1.335, h = lathe([[lo, st === 'bob' ? .086 : .078, .03, st === 'bob' ? .062 : .036, st === 'bob' ? -.028 : -.072], [lo + .05, .094, .040, .062, st === 'bob' ? -.026 : -.055], ...(st === 'long' ? [[1.47, .100, .046, .084, -.052], [1.54, .100, .050, .086, -.040]] : []), [1.60, .0935, .050, .074, -.024], [1.68, .088, .045, .088, -.016], [1.72, .070, .03, .076, -.014]], 2.1), F = (x, y, z) => max(h(x, y, z), z - .020 - .02 * sm(1.60, 1.68, y)) - .0030 * sin(atan2(x, -z) * 24 + y * 9) - .0035 * wav(x, y, z); wrap(net, F, (q === 0 ? [.004, .03, .06, .09, .12, .16, .20, .25, .30, .35] : st === 'bob' ? [.004, .08, .16] : q === 1 ? [.004, .08, .17, .27, .36] : [.004, .2, .36]).map(d => [0, lo + d, lerp(st === 'bob' ? -.035 : -.075, -.028, sat(d / .2)), .14]).filter(r => r[1] < 1.70), [24, 14, 8][q], PART.HAIR, hs, hb, { shade, cap: 2 }); }
    if (st === 'tail') rod(net, [[0, 1.695, -.086, .010], [0, 1.698, -.112, .013], [0, 1.688, -.128, .020], [0, 1.645, -.137, .0225], [0, 1.585, -.134, .0195], [0, 1.525, -.124, .0125], [0, 1.480, -.117, .003]], [9, 6, 4][q], PART.HAIR, hs, hb);
    if (st === 'bun') wrap(net, ball(0, 1.738, -.086, .035, .033, .033), (q ? [-1.2, 0, 1.2] : [-1.4, -.8, -.25, .25, .8, 1.4]).map(e => [0, 1.738, -.086, .05, e]), [12, 8, 5][q], PART.HAIR, hs, all(B.HEA), {});
    if (st === 'cap') { const c = ball(0, 1.702, -.010, .0890, .0765, .1090), F = meld(.018, c, ball(0, 1.692, .062, .070, .018, .066)); wrap(net, (x, y, z) => max(F(x, y, z), 1.682 - y + (z < 0 ? .10 * -z : 0)), (q ? [-.12, .1, .5, 1.1] : [-.18, -.06, .06, .2, .4, .65, .95, 1.3]).map(e => [0, 1.700, .006, .18, e]), [26, 14, 8][q], PART.EXTRA, 1, all(B.HEA), { shade, cap: 1 }); }
    if (o.beanie) { const c = ball(0, 1.698, -.010, .088, .092, .104); wrap(net, (x, y, z) => c(x, y, z) - (y < 1.700 ? .006 : 0), (q ? [-.16, .2, .7, 1.2] : [-.20, -.10, .0, .03, .2, .4, .65, .95, 1.3]).map(e => [0, 1.700, -.006, .2, e]), [22, 12, 7][q], PART.EXTRA, 2, all(B.HEA), { shade, cap: 1 }); }
    if (o.glasses && q < 2) for (const s of [1, -1]) { const R = [], e = EYE; for (let i = 0; i <= 12; i++) { const a = i / 12 * TAU, c = cos(a), n = sin(a); R.push([s * (e[0] + .0205 * Math.sign(c) * pow(abs(c), .8)), e[1] - .001 + .0155 * Math.sign(n) * pow(abs(n), .8), .0965 - .012 * sat((e[0] + .0205 * c - .02) / .05), .0015]); } rod(net, R, 4, PART.HARD, 1, all(B.HEA)); rod(net, [[s * .0520, 1.648, .0880, .0014], [s * .0765, 1.652, .040, .0014], [s * .079, 1.648, -.012, .0013]], 3, PART.HARD, 1, all(B.HEA)); if (s > 0) rod(net, [[-.0115, 1.6465, .0985, .0014], [0, 1.6495, .1000, .0014], [.0115, 1.6465, .0985, .0014]], 3, PART.HARD, 1, all(B.HEA)); }
  };
  return { solid, draw };
}

// ------------------------------------------------------------------ hands: a palm, four fingers a little curled, a thumb
function hand(net, s, q, k, W) {
  const d = [AD[0], AD[1], 0], n = [AD[1], -AD[0], 0], at = (a, b, c) => [s * (W[0] + d[0] * a * k + n[0] * c * k), W[1] + d[1] * a * k + n[1] * c * k, W[2] + b * k], bone = all(s > 0 ? B.LHA : B.RHA), X = [n[0] * s, n[1], 0], Z = [0, 0, 1];
  const palm = (x, y, z) => { const px = x * s - W[0], py = y - W[1], a = (px * d[0] + py * d[1]) / k, c = (px * n[0] + py * n[1]) / k, b = (z - W[2]) / k, w = lerp(.0220, .0285, sm(-.013, .012, a)) + .0115 * sm(.012, .060, a), t = (lerp(.0140, .0188, sm(-.013, .010, a)) - .0056 * sm(.015, .075, a)) * (1 - .42 * sm(.074, .098, a)) + .004 * sm(.0, .03, b) * sm(.07, .02, a); const u = abs(b - .002) / w, v = abs(c) / t, m = pow(pow(u, 2.6) + pow(v, 2.6), 1 / 2.6); return m > .001 ? hypot(b, c) * (1 - 1 / m) * k : -.01; };
  wrap(net, palm, (q === 0 ? [-.012, .004, .022, .042, .062, .080, .090, .097] : q === 1 ? [-.01, .035, .07, .098] : [-.01, .06, .135]).map(a => [...at(a, .002, 0), .06]), [11, 7, 5][q], PART.SKIN, 1, bone, { X, Z, cap: 1 }); if (q > 1) return;
  const finger = (b, l, r, curl, a0 = .086) => { const P = []; let a = a0, c = 0, g = curl * .45, w = b; for (const [t, rr] of [[0, 1], [.42, 1.02], [.74, .94], [.97, .72]]) { P.push([...at(a, w, c), r * rr * k]); g += curl * .36; const e = l * .33; a += cos(g) * e; c += sin(g) * e; w += b * .02; } return P; };
  if (q === 0) { for (const [b, l, r] of [[.0305, .077, .0087], [.0110, .086, .0090], [-.0085, .081, .0086], [-.0270, .063, .0076]]) { const v = net.n; rod(net, finger(b, l, r, .62), 6, PART.SKIN, 1, bone); for (let i = v; i < net.n; i++) net.bend[i] = floor((i - v) / 6) / 3; } rod(net, [[...at(.012, .026, .004), .0125 * k], [...at(.036, .044, .010), .0112 * k], [...at(.062, .052, .018), .0098 * k], [...at(.084, .053, .024), .0072 * k]], 6, PART.SKIN, 1, bone); }
  else { const v = net.n; rod(net, [[...at(.090, .004, 0), .024 * k], [...at(.128, .004, .016), .021 * k], [...at(.152, .004, .036), .012 * k]], 5, PART.SKIN, 1, bone); for (let i = v; i < net.n; i++) net.bend[i] = [0, .55, 1][floor((i - v) / 5)]; rod(net, [[...at(.02, .034, .004), .011 * k], [...at(.075, .052, .02), .008 * k]], 4, PART.SKIN, 1, bone); }
}

// ------------------------------------------------------------------ shoes: 1 leather, 2 trainers, 3 boots, 4 flat
function shoe(net, s, q, o) {
  const K = o.shoes, c = z => J.ank[0] + .006 + .006 * sat(z / .15), wide = z => lerp(.0335, .0445, sm(-.06, .09, z)) * sqrt(max(.02, 1 - max(0, (z - .108) / .082) ** 2)) * sqrt(max(.1, 1 - max(0, (-.055 - z) / .036) ** 2)), solid = K === 2 ? .030 : K === 4 ? .010 : .021, up = K === 3 ? .20 : .105;
  const vamp = K === 4 ? meld(.016, ball(0, .022, .095, .0415, .027, .088), cone([0, .027, -.048], [0, .029, .030], .033, .036)) : meld(.022, ball(0, .030, .095, .0425, K === 2 ? .038 : .034, .090), cone([0, .050, -.040], [0, .062, .020], .036, .036), ball(0, .040, -.050, .0365, .042, .034), cone([0, .07, -.030], [0, up, -.030], .040, K === 3 ? .048 : .041));
  const F = (x, y, z) => { const p = abs(x) - c(z), w = wide(z); let d = vamp(p, y, z) + (p * p) * 1.5; const e = max(abs(p) - w - (K === 2 ? .0035 : .0015), max(z - .188, -.088 - z), y - solid); d = min(d, e); const arch = K === 2 || K === 4 ? 0 : .010 * sm(-.045, -.030, z) * sm(.055, .02, z); return max(d, arch - y); };
  const zs = q === 0 ? [-.086, -.078, -.060, -.040, -.018, .006, .032, .060, .088, .115, .140, .160, .174, .182] : q === 1 ? [-.085, -.05, 0, .05, .10, .15, .180] : [-.084, .0, .10, .18];
  wrap(net, F, zs.map(z => [s * c(z), solid * .55 + (K === 4 ? .001 : K === 2 ? .002 : .006), z, .085]), [14, 9, 6][q], PART.SHOES, K, footBone, { X: [1, 0, 0], Z: [0, 1, 0], cap: 2, shade: null });
  if (K === 3) { const b = cone([0, .08, -.026], [0, .34, -.010], .050, .070); wrap(net, (x, y, z) => b(abs(x) - lerp(J.ank[0], J.kne[0], sat((y - .07) / .43)), y, z), (q ? [q > 1 ? .06 : .09, .30] : [.08, .12, .17, .23, .28, .30]).map(y => [s * lerp(J.ank[0], J.kne[0], (y - .07) / .43), y, lerp(-.026, -.012, y / .34), .09]), [13, 9, 6][q], PART.SHOES, K, (x, y, z) => mixw(x > 0 ? B.LFO : B.RFO, x > 0 ? B.LSH : B.RSH, sm(.08, .15, y)), { X: [s, 0, 0] }); }
}

// ------------------------------------------------------------------ what goes round the neck
function collar(net, S, o, q, shade, F) {
  const n = [22, 13, 6][q], bend = (t, k) => (k === 1 ? t : t + (k - 1) * sin(t * TAU) / TAU), cb = (x, y, z) => mixw(B.CHE, B.NEC, sm(1.445, 1.52, y) * sm(.13, .07, abs(x))), // the opening of a jacket at height y, the same as in folkshade.js. The collar's ends follow it
    V = y => min(S === 1 ? (y - 1.105) * .245 : S === 2 ? (y - 1.235) * .40 : (y - 1.215) * .34, .0625 + (y - 1.36) * .05) + .001,
    band = (rows, part, st, gap = 0, k = 1) => { const m = n * 1, G = rows.map(([y, r, dz = 0, tilt = 0, over = 0, tip = 0]) => { let gap_ = gap; if (gap < 0) { gap_ = .7; for (let i = 0; i < 6; i++) gap_ = Math.asin(min(.985, V(y - tilt * cos(gap_)) / r)); } return Array.from({ length: m + 1 }, (_, j) => { const a = PI / 2 + gap_ + (TAU - 2 * gap_) * bend(j / m, k), e = min(a - PI / 2, TAU + PI / 2 - a) - gap_; let p = [cos(a) * r, y - tilt * sin(a) - tip * exp(-((e / .30) ** 2)), -.020 + dz + sin(a) * r * .98]; if (over) for (let i = 0; i < 5; i++) { const d = F(...p), t = abs(over); if (d < t || over < 0) p = add(p, slope(F, ...p), t - d); } return p; }); }); sheet(net, G, part, st, cb, { tag: part === PART.TOP ? 2 : 0, from: p => [0, p[1] - .004, -.02], occ: p => .55 + .45 * sat((p[1] - 1.45) / .05) }); };
  const f = o.sex === 'f', r = f ? .054 : .062;
  // a row's fifth number: how far above the cloth beneath it must lie, at the least, or exactly so if it is negative
  if (S === 1) { if (!o.roll) band([[1.462, r + .006, 0, .020], [1.505, r + .003, .002, .020], [1.507, r - .001, .002, .020]], PART.SHIRT, 0); else band([[1.455, r + .004, 0, .018], [1.500, r + .007, 0, .010], [1.522, r + .003, 0, .008], [1.515, r - .002, 0, .008]], PART.SHIRT, 1); band([[1.450, r + .034, 0, .046, -.005], [1.473, r + .024, -.002, .045, .005], [1.494, r + .014, -.004, .044, .004], [1.498, r + .009, -.004, .044], [1.480, r + .006, -.004, .044]], PART.TOP, S, -1, .8); }
  if (S === 2 || S === 9) band([[1.440, r + .056, 0, .042, -.006], [1.472, r + .040, -.003, .040, .006], [1.502, r + .027, -.006, .036, .006], [1.522, r + .022, -.008, .036], [1.518, r + .014, -.008, .036], [1.47, r + .012, 0, .036]], PART.TOP, S, -1, .8);
  if (S === 5) band([[1.452, r + .003, 0, .026], [1.498, r + .005, .002, .022], [1.504, r + .010, .002, .024, .003], [1.488, r + .021, .002, .029, .004, .008], [1.468, r + .032, .002, .034, -.004, .026]], PART.TOP, S, .10, .55);
  if (S === 7) band([[1.452, r + .014, 0, .016], [1.476, r + .008, 0, .014], [1.482, r + .001, 0, .014]], PART.TOP, S);
  if (S === 4 && !q) band([[1.446, r + .016, 0, .030], [1.456, r + .013, 0, .030], [1.455, r + .008, 0, .030]], PART.TOP, S);
  if (S === 8) band([[1.450, r + .034, 0, .012], [1.485, r + .036, 0, .010], [1.515, r + .026, 0, .008], [1.535, r + .014, 0, .006], [1.515, r + .006, 0, .006]], PART.TOP, S);
  if (S === 3) { const h = meld(.03, cone([.045, 1.462, -.060], [-.045, 1.462, -.060], .040, .040), both(cone([.045, 1.462, -.058], [.060, 1.440, .012], .036, .020)), ball(0, 1.430, -.085, .062, .050, .034)); wrap(net, h, (q ? [-1, -.2, .6, 1.3] : [-1.3, -.8, -.35, 0, .35, .8, 1.3]).map(e => [0, 1.445, -.072, .14, e]), [20, 12, 7][q], PART.TOP, S, all(B.CHE), { shade, cap: 1 }); }
  if (o.scarf) { const w = S === 2 || S === 9 ? .55 : 1; band([[1.440, r + .034 * w, 0, .034], [1.462, r + .046 * w, 0, .032], [1.492, r + .044 * w, 0, .028], [1.520, r + .030 * w, 0, .022], [1.530, r + .012, 0, .020]], PART.EXTRA, 3); if (q < 2) { const G = [[1.468, .100], [1.40, .136], [1.32, .160], [1.23, .166], [1.15, .160]].map(([y, z]) => [-.028, .004, .036].map(x => [x, y, z - x * x * 5])); sheet(net, G, PART.EXTRA, 3, B.CHE, { face: [0, 0, 1] }); } }
}

// a flat band along points, each with the direction that faces away from the body
function belt(net, P, w, t, part, style, bone) {
  const G = P.map(([p, f], i) => { const g = unit(add(P[min(P.length - 1, i + 1)][0], P[max(0, i - 1)][0], -1)), k = unit(cross(g, f)), o = unit(cross(k, g)); return [[-1, 0], [-.86, 1], [.86, 1], [1, 0]].map(([a, b]) => [0, 1, 2].map(q => p[q] + k[q] * w * a + o[q] * t * b)); }); sheet(net, G, part, style, bone, { face: undefined, from: p => { let b = P[0], d = 9; for (const q of P) { const l = hypot(...add(p, q[0], -1)); if (l < d) { d = l; b = q; } } return add(b[0], unit(b[1]), -.02); } });
}
// where the strap of a rucksack runs: place, and height and depth of the way it faces
const STRAP = [[.082, 1.395, -.146, .5, -1], [.088, 1.455, -.118, .9, -.6], [.094, 1.492, -.066, 1, -.2], [.098, 1.497, -.010, 1, .25], [.101, 1.472, .046, .8, .7], [.105, 1.420, .092, .35, 1], [.112, 1.350, .122, .12, 1], [.122, 1.275, .130, -.05, 1], [.137, 1.200, .112, -.1, .8], [.152, 1.145, .060, -.1, .3], [.156, 1.110, -.020, -.1, -.1], [.140, 1.085, -.120, -.1, -.5], [.108, 1.076, -.164, -.1, -.8]];
// ------------------------------------------------------------------ who there is
export const WHO = [
  { sex: 'm', top: 1, legs: 1, shoes: 1, hair: 'side' },
  { sex: 'f', top: 2, legs: 2, shoes: 3, boots: 1, hair: 'long', scarf: 1 },
  { sex: 'm', top: 3, legs: 2, shoes: 2, hair: 'crop', girth: 1.02 },
  { sex: 'f', top: 6, legs: 0, shoes: 4, hair: 'tail' },
  { sex: 'm', top: 4, legs: 2, shoes: 2, hair: 'curl', beard: 1 },
  { sex: 'f', top: 7, legs: 3, shoes: 2, hair: 'bun', glasses: 1 },
  { sex: 'm', top: 1, legs: 1, shoes: 1, hair: 'cap', roll: 1, girth: 1.12, old: 1, beard: 1 },
  { sex: 'f', top: 8, legs: 2, shoes: 2, hair: 'bob' },
  { sex: 'm', top: 5, legs: 1, shoes: 1, hair: 'short', rolled: 1, glasses: 1, girth: 1.05 },
  { sex: 'f', top: 1, legs: 0, skirt: 1, shoes: 4, hair: 'bob', roll: 1 },
  { sex: 'm', top: 9, legs: 1, shoes: 1, hair: 'thin', girth: 1.08 },
  { sex: 'f', top: 5, legs: 3, shoes: 4, hair: 'afro' },
];
// things people have with them. Each hangs on the same bones, so anybody can carry any of them
export const HAVE = {
  briefcase(n, q) { const c = add(add(J.wri, AD, .085), [-.022, -.014, 0], 1), b = B.LC; block(n, [c[0] - .045, c[1] - .355, c[2] - .20], [c[0] + .045, c[1] - .055, c[2] + .20], .018, 5, 1, b); if (q < 2) rod(n, [[c[0], c[1] - .058, c[2] - .07, .008], [c[0], c[1] - .012, c[2] - .055, .009], [c[0], c[1] - .006, c[2], .010], [c[0], c[1] - .012, c[2] + .055, .009], [c[0], c[1] - .058, c[2] + .07, .008]], 5, 5, 1, b); },
  shopper(n, q) { const c = add(add(J.wri, AD, .085), [-.022, -.014, 0], 1), b = B.LC; block(n, [c[0] - .065, c[1] - .54, c[2] - .155], [c[0] + .065, c[1] - .17, c[2] + .155], .008, 5, 2, b); if (q < 2) for (const s of [-1, 1]) rod(n, [[c[0] + s * .05, c[1] - .172, c[2] - .07, .004], [c[0] + s * .012, c[1] - .02, c[2] - .03, .004], [c[0] + s * .012, c[1] - .02, c[2] + .03, .004], [c[0] + s * .05, c[1] - .172, c[2] + .07, .004]], 4, 5, 2, b); },
  tote(n, q) { const b = B.CHE; block(n, [.190, .72, -.185], [.262, 1.02, .135], .02, 5, 3, B.PEL); if (q < 2) for (const z of [-.13, .08]) rod(n, [[.225, 1.01, z, .008], [.222, 1.20, z * .7 - .008, .009], [.190, 1.40, z * .35 - .012, .010], [.120, 1.482, -.014, .011]], 4, 5, 3, (x, y) => mixw(B.PEL, B.CHE, sm(1.0, 1.3, y))); },
  pack(n, q) { const b = B.CHE, G = [[1.02, .10, -.150, -.215], [1.05, .135, -.142, -.262], [1.16, .148, -.138, -.282], [1.30, .142, -.140, -.270], [1.40, .110, -.140, -.225], [1.43, .07, -.142, -.190]], r = ([y, w, z0, z1]) => Array.from({ length: 14 }, (_, j) => { const a = j / 14 * TAU, c = cos(a), s = sin(a); return [Math.sign(c) * pow(abs(c), .6) * w, y, lerp(z0, z1, .5 - .5 * Math.sign(s) * pow(abs(s), .6))]; }); sheet(n, [r([1.02, .001, -.18, -.181]), ...G.map(r), r([1.44, .001, -.17, -.171])], 5, 4, b, { ring: 1 }); if (q < 2) for (const s of [1, -1]) belt(n, STRAP.filter((_, i) => !q || i % 2 === 0 || i > 8).map(([x, y, z, a, c]) => [[s * x, y, z], [s * (x - .5 * .1) * 1.2, a, c]]), .021, .007, 5, 4, b); },
  brolly(n, q) { // held upright: the shaft leans with nobody
    const c = add(J.wri, AD, .085), x = -c[0] + .0215, y = c[1], z = c[2] + .004, b = B.RC, tilt = .10; rod(n, [[x, y - .10, z, .011], [x, y - .02, z, .010], [x + .02, y + .05, z, .0055], [x + tilt * .9, y + .78, z - .10, .0050]], 5, 8, 2, b); const m = 8, C = [x + tilt * .9, z - .10], ring = (r, h, d) => Array.from({ length: m * 2 }, (_, j) => { const a = j / (m * 2) * TAU, k = j % 2 ? 1 - .06 * r / .56 : 1; return [C[0] + cos(a) * r * k, y + .78 + h - (j % 2 ? .012 * r / .56 : 0) - d, C[1] + sin(a) * r * k]; });
    for (const [d, f] of [[0, 1], [.022, -1]]) sheet(n, [ring(.60, -.20, d), ring(.46, -.095, d), ring(.27, -.028, d), ring(.10, .0, d), ring(.001, .006, d)], 6, 4, b, { ring: 1, face: [0, f, 0] }); if (q < 1) for (let j = 0; j < m; j++) { const a = j / m * TAU, e = [C[0] + cos(a) * .59, y + .78 - .222, C[1] + sin(a) * .59]; rod(n, [[C[0], y + .755, C[1], .002], [C[0] + cos(a) * .30, y + .78 - .06, C[1] + sin(a) * .30, .002], [...e, .002]], 3, 8, 2, b); } },
  phone(n, q) { const c = add(J.wri, AD, .072), k = [AD[1], -AD[0], 0], P = (a, b, t) => [-(c[0] + AD[0] * a + k[0] * (.0235 + t)), c[1] + AD[1] * a + k[1] * (.0235 + t), c[2] + .016 + b], f = [-k[0], k[1], 0], m = q ? 1 : 3, R = (r, t) => [[1, 1], [-1, 1], [-1, -1], [1, -1]].flatMap(([u, v], i) => Array.from({ length: m }, (_, j) => { const a = (i + (m > 1 ? j / (m - 1) : .5)) * PI / 2; return P(u * .027 + cos(a) * r, v * .061 + sin(a) * r, t); })), mid = t => R(0, t).map(() => P(0, 0, t)); sheet(n, [mid(0), R(.006, 0), R(.0085, .002), R(.0085, .0065)], 8, 4, B.RHA, { ring: 1, from: () => P(0, 0, .004) }); sheet(n, [[P(-.0355, -.0695, .0085), P(.0355, -.0695, .0085)], [P(-.0355, .0695, .0085), P(.0355, .0695, .0085)]], 8, 3, B.RHA, { face: f }); },
  cup(n, q) { const c = add(J.wri, AD, .095), k = [AD[1], -AD[0], 0], o = [-(c[0] + k[0] * .036), c[1] + k[1] * .036, c[2] + .004], G = [[.001, -.048], [.027, -.048], [.036, .052], [.038, .054], [.034, .062], [.001, .062]].map(([r, h]) => Array.from({ length: q ? 7 : 12 }, (_, j) => { const a = j / (q ? 7 : 12) * TAU; return [o[0] + cos(a) * r, o[1] + sin(a) * r * .0 + AD[0] * 0 + h * 0 + sin(a) * r * 1, o[2] + h]; })); sheet(n, G, 8, 5, B.RHA, { ring: 1 }); },
};
export const HAVES = Object.keys(HAVE);
// one figure or thing at one level of detail: 0 close by, 2 far off, and 3, for figures only, very far
export function figure(i, q) { const n = new Net(); n.thin = q > 2; person(n, WHO[i], min(q, 2)); return n.done(); }
export function item(name, q) { const n = new Net(); HAVE[name](n, q); return n.done(); }
// everybody and everything, at every level of detail
export const crowd = () => [...WHO.map((_, i) => [0, 1, 2, 3].map(q => figure(i, q))), ...HAVES.map(n => [0, 1, 2].map(q => item(n, q)))];
