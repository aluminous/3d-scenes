// ───────────────────────── shorelines, height fields and noise for the other places ─────────────────────────
class Field {                                         // a square raster of numbers, read with bilinear filtering
  constructor(x0, z0, cell, nx, nz, fill = 0) { Object.assign(this, { x0, z0, cell, nx, nz }); this.a = new Float32Array(nx * nz).fill(fill); }
  at(x, z) {
    const n = this.nx, a = this.a; let u = clamp((x - this.x0) / this.cell, 0, n - 1.001), v = clamp((z - this.z0) / this.cell, 0, this.nz - 1.001); const i = u | 0, j = v | 0, k = j * n + i; u -= i; v -= j;
    return (a[k] * (1 - u) + a[k + 1] * u) * (1 - v) + (a[k + n] * (1 - u) + a[k + n + 1] * u) * v;
  }
  near(x, z) { const i = clamp(Math.round((x - this.x0) / this.cell), 0, this.nx - 1), j = clamp(Math.round((z - this.z0) / this.cell), 0, this.nz - 1); return this.a[j * this.nx + i]; }
  grad(x, z, e = this.cell * 0.8) { const gx = this.at(x + e, z) - this.at(x - e, z), gz = this.at(x, z + e) - this.at(x, z - e), l = Math.hypot(gx, gz) || 1; return [gx / l, gz / l]; }
  fill(fn) { for (let j = 0, k = 0; j < this.nz; j++) for (let i = 0; i < this.nx; i++, k++) this.a[k] = fn(this.x0 + i * this.cell, this.z0 + j * this.cell, this.a[k], k); return this; }
  // lower every value near the line a→b to its distance from that line; `tag` remembers which line was closest
  stamp(ax, az, bx, bz, R, tag, tv) {
    const { x0, z0, cell, nx, nz, a } = this, i0 = Math.max(0, Math.ceil((Math.min(ax, bx) - R - x0) / cell)), i1 = Math.min(nx - 1, Math.floor((Math.max(ax, bx) + R - x0) / cell)), j0 = Math.max(0, Math.ceil((Math.min(az, bz) - R - z0) / cell)), j1 = Math.min(nz - 1, Math.floor((Math.max(az, bz) + R - z0) / cell)), ex = bx - ax, ez = bz - az, L = ex * ex + ez * ez || 1;
    for (let j = j0; j <= j1; j++) { const z = z0 + j * cell - az; for (let i = i0; i <= i1; i++) { const x = x0 + i * cell - ax, t = clamp((x * ex + z * ez) / L, 0, 1), d = Math.hypot(x - ex * t, z - ez * t), k = j * nx + i; if (d < a[k]) { a[k] = d; if (tag) tag.a[k] = tv; } } }
  }
}
// gradient noise in roughly -1..1, and two ways of stacking it
const gdot = (xi, yi, x, y) => { const a = hash2(xi, yi) * TAU; return Math.cos(a) * x + Math.sin(a) * y; };
function pnoise(x, y) { const xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, a = u * u * u * (u * (u * 6 - 15) + 10), b = v * v * v * (v * (v * 6 - 15) + 10); return 1.5 * lerp(lerp(gdot(xi, yi, u, v), gdot(xi + 1, yi, u - 1, v), a), lerp(gdot(xi, yi + 1, u, v - 1), gdot(xi + 1, yi + 1, u - 1, v - 1), a), b); }
function rolling(x, y, n = 4) { let s = 0, w = 0.5; for (let i = 0; i < n; i++) { s += w * pnoise(x, y); x = x * 2.03 + 17.1; y = y * 2.03 - 9.7; w *= 0.5; } return s; }
function ridged(x, y, n = 5) { let s = 0, w = 0.5, p = 1; for (let i = 0; i < n; i++) { const r = 1 - Math.abs(pnoise(x, y)); const q = r * r * p; s += w * q; p = clamp(q * 1.6, 0, 1); x = x * 2.07 + 5.3; y = y * 2.07 + 31.7; w *= 0.5; } return s; }

const flat3 = pts => pts.map(p => [p[0], 0, p[1]]);
const curve2 = (pts, closed, step) => new Path(flat3(pts), closed, step);   // smooth, evenly spaced line through plan points
// an organic closed outline: an ellipse pushed in and out by a few harmonics
function blob(cx, cz, rx, rz, rot, r, rough = 0.12, n = 40) { const h = [2, 3, 4, 5].map(k => [k, rough * r.range(0.5, 1) / Math.sqrt(k - 1), r() * TAU]), c = Math.cos(rot), s = Math.sin(rot), o = []; for (let i = 0; i < n; i++) { const a = i / n * TAU; let q = 1; for (const [k, w, p] of h) q += w * Math.sin(k * a + p); const x = Math.cos(a) * rx * q, z = Math.sin(a) * rz * q; o.push([cx + x * c - z * s, cz + x * s + z * c]); } return o; }

// Shorelines are loops round the land. Builds the signed distance to the nearest shore (positive on land)
// and, for every loop, evenly spaced points with normals that point inland.
function makeShore(loops, box, reach = 330) {
  const D = new Field(...box, reach), T = new Field(...box, 0), shores = [];
  for (const { pts, type = () => 0, step = 16, own } of loops) {
    const path = curve2(pts, true, step), P = path.p, n = P.length - 1, S = { path, n, P: P.slice(0, n).map(p => [p[0], p[2]]), N: [], type: [], own };
    for (let i = 0; i < n; i++) { const a = S.P[(i + n - 1) % n], b = S.P[(i + 1) % n], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; S.N.push([-(b[1] - a[1]) / l, (b[0] - a[0]) / l]); S.type.push(type(S.P[i][0], S.P[i][1], i / n)); }
    if (polyArea(S.P) < 0) S.N = S.N.map(v => [-v[0], -v[1]]);
    for (let i = 0; i < n; i++) { const a = S.P[i], b = S.P[(i + 1) % n]; D.stamp(a[0], a[1], b[0], b[1], reach, T, S.type[i]); }
    S.at = (i, d) => { const q = ((i % n) + n) % n; return [S.P[q][0] + S.N[q][0] * d, S.P[q][1] + S.N[q][1] * d]; }; shores.push(S);
  }
  // sign: even-odd fill along every raster row
  for (let j = 0; j < D.nz; j++) { const z = D.z0 + j * D.cell + 0.013, xs = []; for (const S of shores) for (let i = 0; i < S.n; i++) { const a = S.P[i], b = S.P[(i + 1) % S.n]; if ((a[1] > z) !== (b[1] > z)) xs.push(a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0])); } xs.sort((a, b) => a - b); let k = 0; for (let i = 0; i < D.nx; i++) { const x = D.x0 + i * D.cell; while (k < xs.length && xs[k] < x) k++; if (!(k & 1)) D.a[j * D.nx + i] *= -1; } }
  for (const S of shores) { let v = 0; for (let i = 0; i < S.n; i += 3) { const p = S.at(i, 24); if (p[0] > D.x0 && p[1] > D.z0 && p[0] < -D.x0 && p[1] < D.z0 + D.cell * D.nz) v += Math.sign(D.at(...p)); } if (v < 0) S.N = S.N.map(n => [-n[0], -n[1]]); }
  return { D, T, shores };
}

// cut a convex block back until all of it lies at least L metres inland
function cutToShore(p, D, L) {
  for (let it = 0; it < 7 && p.length > 2; it++) {
    let worst = L - 0.8, w = null; for (let i = 0, n = p.length; i < n; i++) { const a = p[i], b = p[(i + 1) % n]; for (const t of [0, 0.2, 0.4, 0.6, 0.8]) { const x = lerp(a[0], b[0], t), z = lerp(a[1], b[1], t), d = D.at(x, z); if (d < worst) { worst = d; w = [x, z]; } } }
    if (!w) break; const g = D.grad(...w); let c = [w[0] + g[0] * (L - worst), w[1] + g[1] * (L - worst)]; const h = D.grad(...c), e = L - D.at(...c); c = [c[0] + h[0] * e, c[1] + h[1] * e]; p = tidy(clipHalf(p, c[0], c[1], -h[0], -h[1]), 0.6);
  }
  return p.length > 2 && polyArea(p) > 30 ? p : [];
}
// where the segment a→b crosses distance L from the shore
function shoreCross(a, b, D, L) { let lo = 0, hi = 1; const s = D.at(...a) > L; for (let i = 0; i < 18; i++) { const m = (lo + hi) / 2; if ((D.at(lerp(a[0], b[0], m), lerp(a[1], b[1], m)) > L) === s) lo = m; else hi = m; } return (lo + hi) / 2; }
