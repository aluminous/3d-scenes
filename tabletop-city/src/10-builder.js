// ───────────────────────── geometry builder ─────────────────────────
// Everything static is merged into per-chunk buffers. Each vertex carries
//   uv    facade space (1 unit = one bay × one floor) or metres on roads
//   aMat  [texture layer (255 = untextured), seed, surface kind, flag]
//   aCol  [tint r, g, b, paper tone]
const LAYER = { GLASS: 0, GLASSDARK: 1, RIBBON: 2, PIERS: 3, BRICK: 4, GRID: 5, MASONRY: 6, BALCONY: 7, PANEL: 8, ARCH: 9, STUCCO: 10, LOUVER: 11, SHOP: 12, GRAVEL: 13, TILES: 14, SEAM: 15, STONE: 16, PAVERS: 17, ASPHALT: 18, GRASS: 19, NONE: 255 };
const NLAYERS = 20;
const KIND = { NONE: 0, STREET: 1, AVENUE: 2, HIGHWAY: 3, RAIL: 4, CROSS: 5, PATH: 6, PITCH: 7, HELIPAD: 8, GROUND: 9, SOLAR: 10, METAL: 11, LEAF: 12, GLASSPANE: 13, LAND: 14, CARD: 15 };
const FLAG = { NONE: 0, BLUE: 1, WARM: 2, RED: 3, COLOUR: 4, HEAD: 5 };   // BLUE: stays blue in paper mode; WARM/RED/COLOUR/HEAD: glow at night
const BAY = [4, 3.6, 4.2, 4.4, 4.2, 5, 4.6, 5.2, 4, 5, 4.2, 4, 6];
const FLOOR = [4.6, 4.4, 4.4, 4.6, 4.2, 4.8, 4.4, 3.9, 3.9, 5.2, 4.2, 4, 5.6];

function freeArray() { this.array = null; }
class Buf {
  constructor(n = 1024) { this.yo = 0; this.n = 0; this.m = 0; this.cap = n; this.icap = n * 2; this.pos = new Float32Array(n * 3); this.nor = new Int8Array(n * 4); this.uv = new Float32Array(n * 2); this.mat = new Uint8Array(n * 4); this.col = new Uint8Array(n * 4); this.idx = new Uint32Array(n * 2); }
  grow() { this.cap *= 2; for (const k of ['pos', 'nor', 'uv', 'mat', 'col']) { const a = this[k], b = new a.constructor(a.length * 2); b.set(a); this[k] = b; } }
  v(x, y, z, nx, ny, nz, u, w, m) {
    const i = this.n; if (i >= this.cap) this.grow();
    let k = i * 3; this.pos[k] = x; this.pos[k + 1] = y + this.yo; this.pos[k + 2] = z;
    k = i * 2; this.uv[k] = u; this.uv[k + 1] = w;
    k = i * 4; this.nor[k] = nx * 127; this.nor[k + 1] = ny * 127; this.nor[k + 2] = nz * 127;
    this.mat[k] = m.L; this.mat[k + 1] = m.seed || 0; this.mat[k + 2] = m.k || 0; this.mat[k + 3] = m.f || 0;
    const t = m.tint || WHITE; this.col[k] = t[0]; this.col[k + 1] = t[1]; this.col[k + 2] = t[2]; this.col[k + 3] = m.tone === undefined ? 240 : m.tone;
    return this.n++;
  }
  t(a, b, c) { if (this.m + 3 > this.icap) { this.icap *= 2; const b2 = new Uint32Array(this.icap); b2.set(this.idx); this.idx = b2; } this.idx[this.m++] = a; this.idx[this.m++] = b; this.idx[this.m++] = c; }
  geometry() {
    const g = new THREE.BufferGeometry(), n = this.n;
    g.setAttribute('position', new THREE.BufferAttribute(this.pos.slice(0, n * 3), 3));
    g.setAttribute('normal', new THREE.BufferAttribute(this.nor.slice(0, n * 4), 4, true));
    g.setAttribute('uv', new THREE.BufferAttribute(this.uv.slice(0, n * 2), 2));
    g.setAttribute('aMat', new THREE.BufferAttribute(this.mat.slice(0, n * 4), 4));
    g.setAttribute('aCol', new THREE.BufferAttribute(this.col.slice(0, n * 4), 4, true));
    g.setIndex(new THREE.BufferAttribute(this.idx.slice(0, this.m), 1)); g.computeBoundingSphere(); for (const k in g.attributes) g.attributes[k].onUpload(freeArray); g.index.onUpload(freeArray);   // the GPU keeps the only copy
    return g;
  }
}
const WHITE = [235, 235, 235];

class Builder {
  constructor(chunk = 0) { this.size = chunk; this.yo = 0; this.chunks = new Map(); this.b = null; this.at(0, 0); }
  level(y) { this.yo = y; this.b.yo = y; return this; }  // everything built from here on sits at this height
  at(x, z) { const k = this.size ? Math.floor(x / this.size) + ',' + Math.floor(z / this.size) : '0'; this.b = this.chunks.get(k); if (!this.b) this.chunks.set(k, this.b = new Buf()); this.b.yo = this.yo; return this; }
  // four corners, counter-clockwise seen from outside
  quad(a, b, c, d, m, uv = [0, 0, 1, 1], nrm) {
    const B = this.b; let nx, ny, nz;
    if (nrm) [nx, ny, nz] = nrm; else {
      const ux = c[0] - a[0], uy = c[1] - a[1], uz = c[2] - a[2], vx = d[0] - b[0], vy = d[1] - b[1], vz = d[2] - b[2];
      nx = uy * vz - uz * vy; ny = uz * vx - ux * vz; nz = ux * vy - uy * vx; const l = Math.hypot(nx, ny, nz) || 1; nx /= l; ny /= l; nz /= l;
    }
    const i = B.v(a[0], a[1], a[2], nx, ny, nz, uv[0], uv[1], m); B.v(b[0], b[1], b[2], nx, ny, nz, uv[2], uv[1], m); B.v(c[0], c[1], c[2], nx, ny, nz, uv[2], uv[3], m); B.v(d[0], d[1], d[2], nx, ny, nz, uv[0], uv[3], m);
    B.t(i, i + 1, i + 2); B.t(i, i + 2, i + 3);
  }
  // vertical walls round a polygon with whole numbers of bays and floors
  walls(p, y0, y1, m, inward = false) {
    if (y1 - y0 < 0.02) return;
    const tex = m.L < 13, fh = tex ? FLOOR[m.L] : 4, bw = tex ? BAY[m.L] : 4, nf = tex ? Math.max(1, Math.round((y1 - y0) / fh)) : (y1 - y0) / fh;
    for (let i = 0, n = p.length; i < n; i++) {
      let a = p[i], b = p[(i + 1) % n]; const l = Math.hypot(b[0] - a[0], b[1] - a[1]); if (l < 0.05) continue;
      if (inward) { const t = a; a = b; b = t; }
      let nx = (b[1] - a[1]) / l, nz = -(b[0] - a[0]) / l, mm = m;
      if (tex && l < bw * 0.55 && !m.round) mm = { ...m, L: LAYER.STONE };
      const nb = tex ? (m.round ? l / bw * m.round : Math.max(1, Math.round(l / bw))) : l / bw, u0 = m.round ? i * nb : 0;
      this.quad([b[0], y0, b[1]], [a[0], y0, a[1]], [a[0], y1, a[1]], [b[0], y1, b[1]], mm, [u0, 0, u0 + nb, nf], [nx, 0, nz]);
    }
  }
  cap(p, y, m, s = 0.25) {
    const B = this.b, i0 = B.n; for (const q of p) B.v(q[0], y, q[1], 0, 1, 0, q[0] * s, q[1] * s, m);
    if (p.length < 5 || p.convex !== false) for (let i = 1; i < p.length - 1; i++) B.t(i0, i0 + i + 1, i0 + i);
    else for (const f of THREE.ShapeUtils.triangulateShape(p.map(q => new THREE.Vector2(q[0], q[1])), [])) { const [a, b, c] = f.map(i => p[i]), up = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) < 0; B.t(i0 + f[0], i0 + f[up ? 1 : 2], i0 + f[up ? 2 : 1]); }
  }
  under(p, y, m) { const B = this.b, i0 = B.n; for (const q of p) B.v(q[0], y, q[1], 0, -1, 0, q[0] * 0.25, q[1] * 0.25, m); for (let i = 1; i < p.length - 1; i++) B.t(i0, i0 + i, i0 + i + 1); }
  prism(p, y0, y1, m, top = m, under = false) { this.walls(p, y0, y1, m); this.cap(p, y1, top); if (under) this.under(p, y0, m); }
  ring(p, q, y, m) { for (let i = 0, n = p.length; i < n; i++) { const a = p[i], b = p[(i + 1) % n], c = q[(i + 1) % n], d = q[i]; this.quad([b[0], y, b[1]], [a[0], y, a[1]], [d[0], y, d[1]], [c[0], y, c[1]], m, [0, 0, 1, 1], [0, 1, 0]); } }
  // flat roof sunk behind a parapet
  roof(p, y, wall, roof, h = 1.3, t = 0.7) {
    const q = inset(p, t); const w = { ...wall, L: LAYER.STONE };
    if (q.length !== p.length) { this.cap(p, y, roof); return p; }
    this.walls(p, y, y + h, w); this.ring(p, q, y + h, { ...w, tone: 250 }); this.walls(q, y, y + h, w, true); this.cap(q, y + 0.05, roof); return q;
  }
  loft(p, q, y0, y1, m) {                            // walls between two rings of the same size
    const fh = m.L < 13 ? FLOOR[m.L] : 4, bw = m.L < 13 ? BAY[m.L] : 4, nf = m.L < 13 ? Math.max(1, Math.round((y1 - y0) / fh)) : (y1 - y0) / fh, v0 = m.v0 || 0;
    for (let i = 0, n = p.length; i < n; i++) { const a = p[i], b = p[(i + 1) % n], c = q[(i + 1) % n], d = q[i]; const l = Math.max(Math.hypot(b[0] - a[0], b[1] - a[1]), Math.hypot(c[0] - d[0], c[1] - d[1])); if (l < 0.05) continue; this.quad([b[0], y0, b[1]], [a[0], y0, a[1]], [d[0], y1, d[1]], [c[0], y1, c[1]], m, [0, v0, Math.max(1, Math.round(l / bw)), v0 + nf]); }
  }
  box(c, u, w, d, y0, y1, m, top) { this.prism(rectPoly(c, u, w, d), y0, y1, m, top || m); }
  beam(a, b, t, m, t2 = t) {                         // square bar between two points
    const dx = b[0] - a[0], dy = b[1] - a[1], dz = b[2] - a[2], l = Math.hypot(dx, dy, dz); if (l < 1e-3) return;
    const D = [dx / l, dy / l, dz / l]; let S = Math.abs(D[1]) > 0.95 ? [1, 0, 0] : [-D[2], 0, D[0]]; const sl = Math.hypot(...S); S = S.map(v => v / sl);
    const U = [S[1] * D[2] - S[2] * D[1], S[2] * D[0] - S[0] * D[2], S[0] * D[1] - S[1] * D[0]];
    const c = (p, s, w) => [p[0] + S[0] * s * t / 2 + U[0] * w * t2 / 2, p[1] + S[1] * s * t / 2 + U[1] * w * t2 / 2, p[2] + S[2] * s * t / 2 + U[2] * w * t2 / 2];
    const k = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
    for (let i = 0; i < 4; i++) { const p = k[i], q = k[(i + 1) % 4]; const n = [S[0] * (p[0] + q[0]) / 2 + U[0] * (p[1] + q[1]) / 2, S[1] * (p[0] + q[0]) / 2 + U[1] * (p[1] + q[1]) / 2, S[2] * (p[0] + q[0]) / 2 + U[2] * (p[1] + q[1]) / 2]; this.quad(c(a, ...q), c(a, ...p), c(b, ...p), c(b, ...q), m, [0, 0, 1, l / 4], n); }
  }
  // surface of revolution from [radius, y] pairs
  lathe(cx, cz, prof, n, m, sx = 1, sz = 1, rot = 0) {
    const B = this.b, i0 = B.n, k = prof.length;
    for (let j = 0; j < k; j++) { const p0 = prof[Math.max(0, j - 1)], p1 = prof[Math.min(k - 1, j + 1)]; let nr = p1[1] - p0[1], ny = -(p1[0] - p0[0]); const l = Math.hypot(nr, ny) || 1; nr /= l; ny /= l;
      for (let i = 0; i <= n; i++) { const a = rot + i / n * TAU, c = Math.cos(a), s = Math.sin(a); const N = [nr * c / sx, ny, nr * s / sz], nl = Math.hypot(...N) || 1; B.v(cx + c * prof[j][0] * sx, prof[j][1], cz + s * prof[j][0] * sz, N[0] / nl, N[1] / nl, N[2] / nl, i * (m.ur || 1), prof[j][1] / 4, m); } }
    for (let j = 0; j < k - 1; j++) for (let i = 0; i < n; i++) { const a = i0 + j * (n + 1) + i, b = a + 1, c = a + n + 1, d = c + 1; B.t(a, c, b); B.t(b, c, d); }
  }
  // sweep a closed cross-section [side, up] along a path
  sweep(path, prof, m, from = 0, to = path.p.length - 1) {
    const P = path.p, B = this.b, F = i => { const a = P[Math.max(0, i - 1)], b = P[Math.min(P.length - 1, i + 1)]; let x = b[0] - a[0], z = b[2] - a[2]; if (path.closed && (i === 0 || i === P.length - 1)) { x = P[1][0] - P[P.length - 2][0]; z = P[1][2] - P[P.length - 2][2]; } const l = Math.hypot(x, z) || 1; return [-z / l, x / l]; };
    for (let k = 0; k < prof.length; k++) {
      const a = prof[k], b = prof[(k + 1) % prof.length], du = b[0] - a[0], dv = b[1] - a[1], L = Math.hypot(du, dv), ns = dv / L, ny = -du / L; const i0 = B.n;
      for (let i = from; i <= to; i++) { const p = P[i], s = F(i); for (const q of [a, b]) B.v(p[0] + s[0] * q[0], p[1] + q[1], p[2] + s[1] * q[0], s[0] * ns, ny, s[1] * ns, q === a ? 0 : L / 4, path.s[i] / 4, m); }
      for (let i = 0; i < to - from; i++) { const q = i0 + i * 2; B.t(q, q + 2, q + 1); B.t(q + 1, q + 2, q + 3); }
    }
  }
  // flat ribbon with uv in metres, used by roads, rails and paths
  ribbon(path, w, dy, m, off = 0, from = 0, to = path.p.length - 1) {
    const P = path.p, B = this.b, i0 = B.n;
    for (let i = from; i <= to; i++) {
      let a = P[Math.max(0, i - 1)], b = P[Math.min(P.length - 1, i + 1)]; if (path.closed && (i === 0 || i === P.length - 1)) { a = P[P.length - 2]; b = P[1]; }
      let x = b[0] - a[0], z = b[2] - a[2]; const l = Math.hypot(x, z) || 1, sx = -z / l, sz = x / l, p = P[i]; let ny = 1, nl = 0; if (path.graded) { const g = (b[1] - a[1]) / l; ny = 1 / Math.hypot(1, g); nl = -g * ny; }
      for (const s of [-1, 1]) B.v(p[0] + sx * (off + s * w / 2), p[1] + dy, p[2] + sz * (off + s * w / 2), nl * x / l, ny, nl * z / l, s * w / 2, path.s[i], m);
    }
    for (let i = 0; i < to - from; i++) { const q = i0 + i * 2; B.t(q, q + 1, q + 2); B.t(q + 1, q + 3, q + 2); }
  }
}
