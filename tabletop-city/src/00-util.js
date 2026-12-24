// ───────────────────────── maths, random numbers, polygons ─────────────────────────
const TAU = Math.PI * 2;
const clamp = (x, a, b) => x < a ? a : x > b ? b : x;
const lerp = (a, b, t) => a + (b - a) * t;
const smooth = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };

function makeRng(seed) {
  let a = (seed * 2654435761) >>> 0 || 1;
  const r = () => { a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  r.range = (lo, hi) => lo + (hi - lo) * r();
  r.int = (lo, hi) => Math.floor(lo + (hi - lo + 1) * r());
  r.pick = a => a[Math.floor(r() * a.length)];
  r.chance = p => r() < p;
  r.weighted = pairs => { let s = 0; for (const p of pairs) s += p[1]; let x = r() * s; for (const p of pairs) if ((x -= p[1]) <= 0) return p[0]; return pairs[0][0]; };
  return r;
}
const hash2 = (x, y) => { let h = Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263); h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };
function noise2(x, y) {
  const xi = Math.floor(x), yi = Math.floor(y); let u = x - xi, v = y - yi; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v);
  return lerp(lerp(hash2(xi, yi), hash2(xi + 1, yi), u), lerp(hash2(xi, yi + 1), hash2(xi + 1, yi + 1), u), v);
}

// Polygons are arrays of [x, z] with positive signed area; the outward normal of edge a→b is (dz, -dx).
const polyArea = p => { let s = 0; for (let i = 0, n = p.length; i < n; i++) { const a = p[i], b = p[(i + 1) % n]; s += a[0] * b[1] - b[0] * a[1]; } return s / 2; };
const orient = p => polyArea(p) < 0 ? p.slice().reverse() : p;
function centroid(p) { let x = 0, z = 0, s = 0; for (let i = 0, n = p.length; i < n; i++) { const a = p[i], b = p[(i + 1) % n], c = a[0] * b[1] - b[0] * a[1]; x += (a[0] + b[0]) * c; z += (a[1] + b[1]) * c; s += c; } return [x / (3 * s), z / (3 * s)]; }
function clipHalf(p, px, pz, nx, nz) {              // keep the side where (q-p)·n <= 0
  const out = [];
  for (let i = 0, n = p.length; i < n; i++) {
    const a = p[i], b = p[(i + 1) % n];
    const da = (a[0] - px) * nx + (a[1] - pz) * nz, db = (b[0] - px) * nx + (b[1] - pz) * nz;
    if (da <= 0) out.push(a);
    if ((da < 0 && db > 0) || (da > 0 && db < 0)) { const t = da / (da - db); out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]); }
  }
  return out;
}
function tidy(p, eps = 0.4) { const o = []; for (let i = 0; i < p.length; i++) { const a = p[i], b = p[(i + 1) % p.length]; if (Math.hypot(a[0] - b[0], a[1] - b[1]) > eps) o.push(a); } return o; }
function inset(p, d) {                              // d: a number, or one distance per edge
  let q = p;
  for (let i = 0, n = p.length; i < n; i++) {
    const a = p[i], b = p[(i + 1) % n], ex = b[0] - a[0], ez = b[1] - a[1], l = Math.hypot(ex, ez); if (l < 1e-3) continue;
    const nx = ez / l, nz = -ex / l, k = typeof d === 'number' ? d : d[i];
    q = clipHalf(q, a[0] - nx * k, a[1] - nz * k, nx, nz); if (q.length < 3) return [];
  }
  return tidy(q);
}
const scalePoly = (p, s, c = centroid(p)) => p.map(q => [c[0] + (q[0] - c[0]) * s, c[1] + (q[1] - c[1]) * s]);
const insidePoly = (p, x, z) => { for (let i = 0, n = p.length; i < n; i++) { const a = p[i], b = p[(i + 1) % n]; if ((x - a[0]) * (b[1] - a[1]) - (z - a[1]) * (b[0] - a[0]) > 0) return false; } return true; };
const insideAny = (p, x, z) => { let c = false; for (let i = 0, j = p.length - 1; i < p.length; j = i++) { const a = p[i], b = p[j]; if ((a[1] > z) !== (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0]) c = !c; } return c; };

// oriented box along the longest edge: {c:[x,z], u:[x,z], w (along u), d (along v)}
function obb(p) {
  let best = 0, ux = 1, uz = 0;
  for (let i = 0, n = p.length; i < n; i++) { const a = p[i], b = p[(i + 1) % n], l = Math.hypot(b[0] - a[0], b[1] - a[1]); if (l > best) { best = l; ux = (b[0] - a[0]) / l; uz = (b[1] - a[1]) / l; } }
  let a0 = 1e9, a1 = -1e9, b0 = 1e9, b1 = -1e9;
  for (const q of p) { const s = q[0] * ux + q[1] * uz, t = -q[0] * uz + q[1] * ux; a0 = Math.min(a0, s); a1 = Math.max(a1, s); b0 = Math.min(b0, t); b1 = Math.max(b1, t); }
  const s = (a0 + a1) / 2, t = (b0 + b1) / 2;
  return { c: [s * ux - t * uz, s * uz + t * ux], u: [ux, uz], w: a1 - a0, d: b1 - b0 };
}
const rectPoly = (c, u, w, d) => { const hx = u[0] * w / 2, hz = u[1] * w / 2, vx = -u[1] * d / 2, vz = u[0] * d / 2; return [[c[0] - hx - vx, c[1] - hz - vz], [c[0] + hx - vx, c[1] + hz - vz], [c[0] + hx + vx, c[1] + hz + vz], [c[0] - hx + vx, c[1] - hz + vz]]; };
function fitRect(p) {                               // largest-ish rectangle that stays inside
  const o = obb(p), c = centroid(p); let s = 1;
  for (let i = 0; i < 14; i++, s *= 0.93) { const r = rectPoly(c, o.u, o.w * s, o.d * s); if (r.every(q => insidePoly(p, q[0], q[1]))) return { c, u: o.u, w: o.w * s, d: o.d * s, poly: r }; }
  return { c, u: o.u, w: o.w * s, d: o.d * s, poly: rectPoly(c, o.u, o.w * s, o.d * s) };
}
function subdivide(p, area, rng, out = []) {
  const A = polyArea(p); if (p.length < 3 || A < 40) return out;
  if (A < area * rng.range(1.1, 1.9)) { out.push(p); return out; }
  const o = obb(p), t = rng.range(-0.1, 0.1); let nx = o.u[0], nz = o.u[1], k = o.w;
  if (o.d > o.w) { nx = -o.u[1]; nz = o.u[0]; k = o.d; }
  const x = o.c[0] + nx * k * t, z = o.c[1] + nz * k * t;
  subdivide(tidy(clipHalf(p, x, z, nx, nz)), area, rng, out); subdivide(tidy(clipHalf(p, x, z, -nx, -nz)), area, rng, out);
  return out;
}
const ngon = (cx, cz, rx, rz, n, rot = 0) => { const o = []; for (let i = 0; i < n; i++) { const a = rot + i / n * TAU; o.push([cx + Math.cos(a) * rx, cz + Math.sin(a) * rz]); } return o; };

// arc-length parameterised 3-D polyline
class Path {
  constructor(pts, closed = false, step = 0) {
    if (step) { const c = new THREE.CatmullRomCurve3(pts.map(p => new THREE.Vector3(...p)), closed, 'centripetal'); const n = Math.ceil(c.getLength() / step); pts = c.getSpacedPoints(n).map(v => [v.x, v.y, v.z]); if (closed) pts.pop(); }
    this.closed = closed; this.p = closed ? [...pts, pts[0]] : pts; this.s = [0];
    for (let i = 1; i < this.p.length; i++) { const a = this.p[i - 1], b = this.p[i]; this.s.push(this.s[i - 1] + Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2])); }
    this.len = this.s[this.s.length - 1];
  }
  at(d) {
    if (this.closed) d = ((d % this.len) + this.len) % this.len; else d = clamp(d, 0, this.len);
    let lo = 0, hi = this.s.length - 1; while (hi - lo > 1) { const m = (lo + hi) >> 1; if (this.s[m] <= d) lo = m; else hi = m; }
    const a = this.p[lo], b = this.p[hi], t = (d - this.s[lo]) / (this.s[hi] - this.s[lo] || 1);
    return [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
  }
  dir(d) { const a = this.at(d - 3), b = this.at(d + 3), l = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]) || 1; return [(b[0] - a[0]) / l, (b[1] - a[1]) / l, (b[2] - a[2]) / l]; }
  dist(x, z) {
    let m = 1e18; const p = this.p;
    for (let i = 1; i < p.length; i++) { const ax = p[i - 1][0], az = p[i - 1][2], ex = p[i][0] - ax, ez = p[i][2] - az; const t = clamp(((x - ax) * ex + (z - az) * ez) / (ex * ex + ez * ez || 1), 0, 1); const dx = x - ax - ex * t, dz = z - az - ez * t; const d = dx * dx + dz * dz; if (d < m) m = d; }
    return Math.sqrt(m);
  }
}
