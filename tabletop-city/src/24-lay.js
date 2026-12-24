// ───────────────────────── the general city builder: any shoreline, any relief ─────────────────────────
// A place is a set of shorelines, a height function and one or more street grids. Grid nodes carry heights:
// crossings are level, streets are ramps between them, blocks step down the slope lot by lot.
const ROAD = { d: 31, w: 7.5 };                       // waterfront road: distance of its centre from the quay, and half its width

class Grid {
  constructor({ a0, b0, si, sj, map, avI = () => false, avJ = () => false, half = 6.5, wide = 13 }) {
    const run = (o, s) => { const r = [o]; for (const v of s) r.push(r[r.length - 1] + v); return r; }; this.A = run(a0, si); this.Bv = run(b0, sj); this.ni = si.length; this.nj = sj.length; const n = (this.ni + 1) * (this.nj + 1);
    this.P = []; for (let i = 0; i <= this.ni; i++) for (let j = 0; j <= this.nj; j++) this.P.push(map(this.A[i], this.Bv[j]));
    this.avi = this.A.map((_, i) => !!avI(i)); this.avj = this.Bv.map((_, j) => !!avJ(j)); this.wi = this.avi.map(v => v ? wide : half); this.wj = this.avj.map(v => v ? wide : half);
    this.st = new Int8Array(this.ni * this.nj); this.reg = new Int32Array(this.ni * this.nj); this.h = new Float32Array(n); this.onRoad = new Uint8Array(n); this.special = []; this.span = new Map();
  }
  k(i, j) { return i * (this.nj + 1) + j; }
  p(i, j) { return this.P[i * (this.nj + 1) + j]; }
  H(i, j) { return this.h[i * (this.nj + 1) + j]; }
  c(i, j) { return i < 0 || j < 0 || i >= this.ni || j >= this.nj ? -1 : i * this.nj + j; }
  built(i, j) { const c = this.c(i, j); return c >= 0 && this.st[c] > 0; }
  same(i, j, k, l) { const a = this.c(i, j), b = this.c(k, l); return a >= 0 && b >= 0 && this.reg[a] > 0 && this.reg[a] === this.reg[b]; }
  has(i, j) { return i >= 0 && j >= 0 && i <= this.ni && j <= this.nj; }
  dir(i, j, di, dj) { let a = this.p(i, j), b, s = 1; if (this.has(i + di, j + dj)) b = this.p(i + di, j + dj); else { b = this.p(i - di, j - dj); s = -1; } const x = (b[0] - a[0]) * s, z = (b[1] - a[1]) * s, l = Math.hypot(x, z) || 1; return [x / l, z / l]; }
  // block corner in one quadrant of a crossing: where the kerb lines of both streets meet
  corner(i, j, si, sj) { const n = this.p(i, j), u = this.dir(i, j, si, 0), v = this.dir(i, j, 0, sj), s = Math.max(0.35, Math.abs(u[0] * v[1] - u[1] * v[0])), a = this.wi[i] / s, b = this.wj[j] / s; return [n[0] + u[0] * a + v[0] * b, n[1] + u[1] * a + v[1] * b]; }
  quad(i, j) { return [this.corner(i, j, 1, 1), this.corner(i + 1, j, -1, 1), this.corner(i + 1, j + 1, -1, -1), this.corner(i, j + 1, 1, -1)]; }
  cell(i, j) { return [this.p(i, j), this.p(i + 1, j), this.p(i + 1, j + 1), this.p(i, j + 1)]; }
  hs(i, j) { return [this.H(i, j), this.H(i + 1, j), this.H(i + 1, j + 1), this.H(i, j + 1)]; }
  // streets exist between blocks, unless both sides belong to the same merged block
  streetI(i, j) { return (this.built(i - 1, j) || this.built(i, j)) && !this.same(i - 1, j, i, j); }
  streetJ(i, j) { return (this.built(i, j - 1) || this.built(i, j)) && !this.same(i, j - 1, i, j); }
  // outline of merged cells, set back from the streets round it
  outline(i, j, m, n) {
    if (m * n === 1) return this.quad(i, j); const pts = [], w = []; for (let q = 0; q < m; q++) { pts.push(this.p(i + q, j)); w.push(this.wj[j]); } for (let q = 0; q < n; q++) { pts.push(this.p(i + m, j + q)); w.push(this.wi[i + m]); } for (let q = m; q > 0; q--) { pts.push(this.p(i + q, j + n)); w.push(this.wj[j + n]); } for (let q = n; q > 0; q--) { pts.push(this.p(i, j + q)); w.push(this.wi[i]); }
    const N = pts.length, nrm = (a, b) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return [(b[1] - a[1]) / l, -(b[0] - a[0]) / l]; };
    return pts.map((p, q) => { const a = nrm(pts[(q + N - 1) % N], p), b = nrm(p, pts[(q + 1) % N]), d1 = w[(q + N - 1) % N], d2 = w[q], det = a[0] * b[1] - a[1] * b[0], c = a[0] * b[0] + a[1] * b[1]; if (Math.abs(det) < 0.25) { const d = Math.max(d1, d2) / (1 + c); return [p[0] - (a[0] + b[0]) * d, p[1] - (a[1] + b[1]) * d]; } return [p[0] - (d1 * b[1] - d2 * a[1]) / det, p[1] - (d2 * a[0] - d1 * b[0]) / det]; });
  }
}
// height inside a four-cornered cell, blended from its corners
function slopeIn(q, h) {
  const [a, b, c, d] = q;
  return (x, z) => { let u = 0.5, v = 0.5; for (let k = 0; k < 4; k++) { const px = a[0] * (1 - u) * (1 - v) + b[0] * u * (1 - v) + c[0] * u * v + d[0] * (1 - u) * v - x, pz = a[1] * (1 - u) * (1 - v) + b[1] * u * (1 - v) + c[1] * u * v + d[1] * (1 - u) * v - z, ux = (b[0] - a[0]) * (1 - v) + (c[0] - d[0]) * v, uz = (b[1] - a[1]) * (1 - v) + (c[1] - d[1]) * v, vx = (d[0] - a[0]) * (1 - u) + (c[0] - b[0]) * u, vz = (d[1] - a[1]) * (1 - u) + (c[1] - b[1]) * u, D = ux * vz - uz * vx || 1; u = clamp(u - (px * vz - pz * vx) / D, -0.3, 1.3); v = clamp(v - (ux * pz - uz * px) / D, -0.3, 1.3); } u = clamp(u, 0, 1); v = clamp(v, 0, 1); return h[0] * (1 - u) * (1 - v) + h[1] * u * (1 - v) + h[2] * u * v + h[3] * (1 - u) * v; };
}
const spaced = (rng, total, lo, hi) => { const o = []; let s = 0; while (s < total) { const v = rng.range(lo, hi); o.push(v); s += v; } return o; };
const NOLINE = { dist: () => 1e9 };
// quick lookup of the distance to a railway or road; `keep(p)` leaves out stretches in tunnels
function lineField(path, keep = () => true) { const f = new Field(-2688, -3088, 16, 337, 337, 160), P = path.p; for (let i = 1; i < P.length; i++) if (keep(P[i], i)) f.stamp(P[i - 1][0], P[i - 1][2], P[i][0], P[i][2], 160); return { dist: (x, z) => Math.abs(x) > 2680 || z < -3080 || z > 2280 ? 1e9 : f.at(x, z) }; }
// carry a street over the water: joins the two halves of a grid line that end on facing quays
function joinBridge(city, C, x, z, type, o = {}) {
  let best = null; const gap = o.max || 420; for (const r of C.runs) if (r.b && (r.wide || o.any)) for (const s of C.runs) if (s.a && (s.g === r.g || (s.g.o.twin && r.g.o.twin)) && s.dirJ === r.dirJ && s.q === r.q && s !== r) { const a = r.p[r.p.length - 1], b = s.p[0], l = Math.hypot(a[0] - b[0], a[2] - b[2]); if (l > gap || l < 50 || C.D.at((a[0] + b[0]) / 2, (a[2] + b[2]) / 2) > 0) continue; const q = Math.hypot((a[0] + b[0]) / 2 - x, (a[2] + b[2]) / 2 - z); if (!best || q < best.q) best = { q, r, s, a, b, l }; } if (!best) return null;
  const { r, s, a, b, l } = best, deck = span(C, [a[0], a[2]], [b[0], b[2]], o.rise ?? 8); const W = r.wide ? r.g.o.wide || 13 : 7; bridge(city, { type, deck, a: [a[0], a[2]], b: [b[0], b[2]], S: o.S || 1, W: W + 0.5, posts: Math.round(l / 3), piers: Math.max(4, Math.round(l / 44)) }); street(city, deck.p, W, { av: r.wide, deck: 1 }); return { deck, c: deck.at(deck.len / 2), len: l, dir: [(b[0] - a[0]) / l, (b[2] - a[2]) / l] };
}
function span(C, a, b, rise) { const n = Math.max(24, Math.round(Math.hypot(a[0] - b[0], a[1] - b[1]) / 7)), p = []; for (let i = 0; i <= n; i++) { const t = i / n; p.push([lerp(a[0], b[0], t), 0.08 + rise * Math.sin(Math.PI * t) ** 2, lerp(a[1], b[1], t)]); } (C.gates ||= []).push([...a, 40], [...b, 40]); return new Path(p); }

function buildPlace(place, seed) {
  const rng = makeRng(seed + 7919 * (1 + Object.keys(PLACES).indexOf(place))), R = PLACES[place].make(rng, seed === DEFAULT_SEED), B = new Builder(640), G = new Builder(1280), sea = R.sea ?? -5;
  const city = { place, seed, B, G, trees: [], roads: [], lanes: [], moored: [], movers: [], views: {}, heightPolys: [], wheel: null, sea, R };
  const mAsph = M(LAYER.ASPHALT, TINT.asphalt, 0, 0, 0, 205), mWalk = M(LAYER.PAVERS, TINT.walk, 0, 0, 0, 238), mGrass = M(LAYER.GRASS, TINT.grass, 0, 0, 0, 226), mQuay = M(LAYER.STONE, TINT.quay, 3, 0, 0, 236); city.mats = { mAsph, mWalk, mGrass, mQuay };
  city.tree = (x, z, s = 1, kind = 0, y) => city.trees.push(y === undefined ? [x, z, s, kind, rng()] : [x, z, s, kind, rng(), y]);

  // ── shore and relief
  const box = [-4352, -4752, 16, 545, 545], { D, T, shores } = makeShore(R.loops, box), radius = (x, z) => Math.hypot(x, (z + 250) * 0.92), flats = [...(R.flats || [])];
  const E = (x, z) => { const d = D.at(x, z); let h = R.hill ? R.hill(x, z, d) : 0; if (d < 90) { const t = T.near(x, z), c = t === 0 ? 0 : d <= 0 ? -1 : smooth(0, t === 2 ? 26 : 58, d) - 1; h = d <= 0 ? sea - 1 + Math.max(-11, d * 0.3) : h * smooth(0, 90, d) + c * -(sea + 0.4) * (t === 0 ? 0 : 1); } for (const f of flats) { const q = Math.hypot(x - f.x, z - f.z); if (q < f.r * 1.8) h = lerp(f.h, h, smooth(f.r, f.r * 1.8, q)); } return h; };
  const C = { rng, R, D, T, E, shores, radius, dens: R.dens, hway: NOLINE, rail: NOLINE, ground: E, front: R.front || (() => 1), overWater: (x, z, m = 0) => D.at(x, z) < m, grids: [], sea, flats }; city.C = C; city.shore = { D, T };
  R.lines?.(city, C);                                // rail and road alignments, needed before anything is placed

  // ── street grids: nodes near a quay slide onto the waterfront road, so blocks follow the shore
  for (const o of R.grids) {
    const g = new Grid(o); C.grids.push(g); g.o = o;
    for (let i = 0; i <= g.ni; i++) for (let j = 0; j <= g.nj; j++) { const k = g.k(i, j), p = g.P[k]; let d = D.at(...p); if (o.noShore || T.near(...p) !== 0) continue; if (Math.abs(d - ROAD.d) < 38) { let q = p; for (let t = 0; t < 3; t++) { const n = D.grad(...q); q = [q[0] + n[0] * (ROAD.d - d), q[1] + n[1] * (ROAD.d - d)]; d = D.at(...q); } if (Math.abs(d - ROAD.d) < 3) { g.P[k] = q; g.onRoad[k] = 1; } } }
    for (let i = 0; i < g.ni; i++) for (let j = 0; j < g.nj; j++) {
      const q = g.cell(i, j), c = centroid(q); if (polyArea(q) < (o.minArea || 1500) || !o.inside(c[0], c[1])) continue; let mn = 1e9, mx = -1e9; for (let a = 0; a < 4; a++) { const s = q[a], e = q[(a + 1) % 4]; for (const t of [0, 0.5]) { const d = D.at(lerp(s[0], e[0], t), lerp(s[1], e[1], t)); mn = Math.min(mn, d); mx = Math.max(mx, d); } } const near = D.at(...c); mn = Math.min(mn, near); mx = Math.max(mx, near);
      if (o.noShore) { if (mn > 0) g.st[g.c(i, j)] = 1; continue; } if (mn < 84 && [...q, c].some(p => T.near(...p) !== 0 && D.at(...p) < 84)) continue; if (mx < ROAD.d + ROAD.w + 26) continue; g.st[g.c(i, j)] = mn > ROAD.d + ROAD.w + 5 ? 1 : 2;
    }
  }
  const lineNear = (p, m) => { const c = centroid(p); for (let i = 0; i < p.length; i++) { const a = p[i], b = p[(i + 1) % p.length]; for (const t of [0, 0.33, 0.66]) { const x = lerp(a[0], b[0], t), z = lerp(a[1], b[1], t); if (C.hway.dist(x, z) < 17 + m || C.rail.dist(x, z) < 10 + m) return true; } } return C.hway.dist(...c) < 17 + m || C.rail.dist(...c) < 10 + m; }; C.blocked = (p, m = 0) => lineNear(p, m);

  // ── landmarks take whole groups of cells, which are levelled
  let nextRegion = 1;
  C.reserve = (type, x, z, m = 1, n = 1, o = {}) => {
    let best = null; const level = pts => Math.max(0, o.h ?? pts.reduce((s, p) => s + E(...p), 0) / pts.length), nodes = (g, i, j) => { const l = []; for (let s = 0; s <= m; s++) for (let t = 0; t <= n; t++) l.push([i + s, j + t]); return l; };
    for (const g of C.grids) if (o.grid === undefined || g === C.grids[o.grid]) for (let i = 0; i <= g.ni - m; i += o.grid === undefined ? 1 : g.o.join || 1) for (let j = 0; j <= g.nj - n; j++) { if (g.o.old && Array.from({ length: m - 1 }, (_, s) => g.avi[i + s + 1]).some(v => v)) continue; const a = g.p(i, j), b = g.p(i + m, j + n), q = Math.hypot((a[0] + b[0]) / 2 - x, (a[1] + b[1]) / 2 - z); if (q > (o.reach || 320) || (best && q > best.q)) continue; let ok = true; for (let s = 0; s < m && ok; s++) for (let t = 0; t < n; t++) { const c = g.c(i + s, j + t); if (g.st[c] !== 1 || g.reg[c]) { ok = false; break; } } if (!ok || (!o.over && lineNear(g.outline(i, j, m, n), 2))) continue;
      let lv; if (!o.drape && g.lv) { const l = nodes(g, i, j), by = l.map(([a, b]) => g.lv.get(g.k(a, b))).filter(v => v !== undefined); if (by.length) { lv = by[0]; if (by.some(v => Math.abs(v - lv) > 0.01) || Math.abs(level(l.map(([a, b]) => g.p(a, b))) - lv) > (o.h === undefined ? 7 : 0.35)) continue; } } best = { q, g, i, j, lv }; }   // levelled lots that share a corner share one height
    if (!best) return null; const { g, i, j } = best, id = nextRegion++; for (let s = 0; s < m; s++) for (let t = 0; t < n; t++) g.reg[g.c(i + s, j + t)] = id;
    const at = nodes(g, i, j), pts = at.map(([a, b]) => g.p(a, b)), c = [pts.reduce((s, p) => s + p[0], 0) / pts.length, pts.reduce((s, p) => s + p[1], 0) / pts.length], r = { type, i, j, m, n, id, c, o }; if (!o.drape) { r.h = best.lv ?? level(pts); for (const [a, b] of at) (g.lv ||= new Map()).set(g.k(a, b), r.h); if (r.h > 0.3 || pts.some(p => E(...p) > 0.3)) flats.push({ x: c[0], z: c[1], r: Math.max(...pts.map(p => Math.hypot(p[0] - c[0], p[1] - c[1]))) + 6, h: r.h }); } g.special.push(r); return r;
  };
  R.reserve?.(city, C);

  // ── node heights; blocks that would be too steep stay open ground
  for (const g of C.grids) {
    for (let i = 0; i <= g.ni; i++) for (let j = 0; j <= g.nj; j++) { const p = g.p(i, j); g.h[g.k(i, j)] = D.at(...p) < 60 && T.near(...p) === 0 ? 0 : Math.max(0, E(...p)); }
    for (const r of g.special) if (r.h !== undefined) for (let s = 0; s <= r.m; s++) for (let t = 0; t <= r.n; t++) g.h[g.k(r.i + s, r.j + t)] = r.h;
    const steep = R.steep || 0.27; for (let i = 0; i < g.ni; i++) for (let j = 0; j < g.nj; j++) { const c = g.c(i, j); if (!g.st[c] || (g.reg[c] && g.special.some(r => r.id === g.reg[c]))) continue; const q = g.cell(i, j), h = g.hs(i, j); let m = 0; for (let a = 0; a < 4; a++) { const b = (a + 1) % 4; m = Math.max(m, Math.abs(h[a] - h[b]) / Math.hypot(q[a][0] - q[b][0], q[a][1] - q[b][1])); } if (m > steep) g.st[c] = 0; }
    if (!g.o.old) for (let pass = 0; pass < 2; pass++) for (let i = 0; i < g.ni; i++) for (let j = 0; j < g.nj; j++) if (g.built(i, j) && !g.reg[g.c(i, j)] && [[1, 0], [-1, 0], [0, 1], [0, -1]].filter(([a, b]) => g.built(i + a, j + b)).length < 2) g.st[g.c(i, j)] = 0;
    if (!g.o.noLong) for (let i = 0; i < g.ni; i++) for (let j = 0; j < g.nj - 1; j++) { const a = g.c(i, j), b = g.c(i, j + 1); if (g.st[a] === 1 && g.st[b] === 1 && !g.reg[a] && !g.reg[b] && !g.avj[j + 1] && Math.max(...g.hs(i, j), ...g.hs(i, j + 1)) < 0.05 && rng.chance(0.13)) { g.span.set(nextRegion, [1, 2]); g.reg[a] = g.reg[b] = nextRegion++; } }
    if (g.o.join > 1) for (let j = 0; j < g.nj; j++) for (let i = 0; i + g.o.join <= g.ni; i += g.o.join) { const cs = Array.from({ length: g.o.join }, (_, s) => g.c(i + s, j)); if (cs.every(c => g.st[c] === 1 && !g.reg[c])) { g.span.set(nextRegion, [g.o.join, 1]); for (const c of cs) g.reg[c] = nextRegion; nextRegion++; } }
  }

  // ── which stretches of shore are quays
  const box2 = [-2688, -3088, 16, 337, 337], built = new Field(...box2), ground = new Field(...box2), quay = new Field(...box, 90);
  for (const g of C.grids) for (let i = 0; i < g.ni; i++) for (let j = 0; j < g.nj; j++) if (g.built(i, j)) { const q = g.cell(i, j), f = slopeIn(q, g.hs(i, j)), xs = q.map(p => p[0]), zs = q.map(p => p[1]); for (let b = Math.max(0, Math.ceil((Math.min(...zs) - built.z0) / 16)); b <= Math.min(336, Math.floor((Math.max(...zs) - built.z0) / 16)); b++) for (let a = Math.max(0, Math.ceil((Math.min(...xs) - built.x0) / 16)); a <= Math.min(336, Math.floor((Math.max(...xs) - built.x0) / 16)); a++) { const x = built.x0 + a * 16, z = built.z0 + b * 16; if (insidePoly(q, x, z)) { built.a[b * 337 + a] = 1; ground.a[b * 337 + a] = f(x, z); } } }
  for (const g of C.grids) for (let i = 0; i < g.ni; i++) for (let j = 0; j < g.nj; j++) if (g.built(i, j) && !(g.built(i - 1, j) && g.built(i + 1, j) && g.built(i, j - 1) && g.built(i, j + 1) && g.built(i - 1, j - 1) && g.built(i + 1, j + 1) && g.built(i + 1, j - 1) && g.built(i - 1, j + 1))) { const q = g.cell(i, j), w = grow(q, 12), f = slopeIn(q, g.hs(i, j)), xs = w.map(p => p[0]), zs = w.map(p => p[1]); for (let b = Math.max(0, Math.ceil((Math.min(...zs) - built.z0) / 16)); b <= Math.min(336, Math.floor((Math.max(...zs) - built.z0) / 16)); b++) for (let a = Math.max(0, Math.ceil((Math.min(...xs) - built.x0) / 16)); a <= Math.min(336, Math.floor((Math.max(...xs) - built.x0) / 16)); a++) { const x = built.x0 + a * 16, z = built.z0 + b * 16, k = b * 337 + a; if (!built.a[k] && insidePoly(w, x, z) && D.at(x, z) > 4) { built.a[k] = 2; ground.a[k] = f(x, z) - 0.3; } } }
  C.built = built; const inBuilt = (x, z) => x > built.x0 && x < -built.x0 && z > built.z0 && z < built.z0 + 5376 && built.near(x, z) > 0;
  for (const S of shores) { const n = S.n, u = S.quay = new Uint8Array(n); if (S.own) continue; for (let i = 0; i < n; i++) u[i] = S.type[i] === 0 && (inBuilt(...S.at(i, 48)) || inBuilt(...S.at(i, 64)) || R.quay?.(...S.at(i, 0))) ? 1 : 0; for (const [v, len] of [[0, 7], [1, 6]]) for (let i = 0; i < n; i++) if (u[i] === v && u[(i + n - 1) % n] !== v) { let l = 0; while (l < len && u[(i + l) % n] === v) l++; if (l < len) for (let q = 0; q < l; q++) u[(i + q) % n] = 1 - v; } for (let i = 0; i < n; i++) if (u[i] && u[(i + 1) % n]) { const a = S.P[i], b = S.P[(i + 1) % n]; quay.stamp(a[0], a[1], b[0], b[1], 90); } }
  const paved = (x, z) => (C.paved || []).some(p => insidePoly(p, x, z)), onQuay = (x, z, m = 46) => { const d = D.at(x, z); return d < m && d > -40 && quay.at(x, z) < Math.abs(d) + 5; };

  // ── ground raster: streets where there are streets, relief elsewhere, and a soft join between them
  const n2 = 337, known = new Int8Array(n2 * n2).fill(-1), off = new Float32Array(n2 * n2); C.drop = new Uint8Array(n2 * n2);
  for (let j = 0, k = 0; j < n2; j++) for (let i = 0; i < n2; i++, k++) { const x = ground.x0 + i * 16, z = ground.z0 + j * 16, e = E(x, z); if (built.a[k] && D.at(x, z) > 0) { known[k] = 0; off[k] = ground.a[k] - e; C.drop[k] = built.a[k] === 1 || paved(x, z) ? 1 : 0; } else if (built.a[k]) { known[k] = 0; ground.a[k] = sea - 9; C.drop[k] = 2; } else if (onQuay(x, z) || paved(x, z)) { const w = D.at(x, z) <= 0; known[k] = 0; off[k] = w ? 0 : -e; ground.a[k] = w ? sea - 9 : 0; C.drop[k] = w ? 2 : 1; } else ground.a[k] = e; }
  for (let s = 1; s <= 8; s++) { const add = []; for (let j = 1; j < n2 - 1; j++) for (let i = 1; i < n2 - 1; i++) { const k = j * n2 + i; if (known[k] >= 0) continue; let w = 0, v = 0; for (const o of [1, -1, n2, -n2, n2 + 1, n2 - 1, 1 - n2, -1 - n2]) if (known[k + o] >= 0 && known[k + o] < s) { w++; v += off[k + o]; } if (w) add.push([k, v / w]); } for (const [k, v] of add) { known[k] = s; off[k] = v; const z = D.at(ground.x0 + (k % n2) * 16, ground.z0 + Math.floor(k / n2) * 16); if (z > 0) ground.a[k] += v * (1 - smooth(0, 8.5, s)) * smooth(0, 40, z) * (R.firm ? R.firm(ground.x0 + (k % n2) * 16, ground.z0 + Math.floor(k / n2) * 16) : 1); } }
  C.ground = (x, z) => x > ground.x0 && x < -ground.x0 && z > ground.z0 && z < ground.z0 + 5376 ? ground.at(x, z) : E(x, z); C.onQuay = onQuay; C.inBuilt = inBuilt; city.land = { ground, drop: C.drop, E };

  liftLines(city, C); layStreets(city, C); const rows = city.trees.length; R.bridges?.(city, C); layShores(city, C); layBlocks(city, C); R.build?.(city, C); const wild = city.trees.length; if (R.wood) plantWild(city, C); keepShelves(city, C); clearTrees(city, rows, wild); if (R.palms) for (const t of city.trees) if (t[3] === 1 || (t[4] * 7.7) % 1 < R.palms) t[3] = 2;
  mendGround(city, C); const dt = city.views.downtown; if (dt) { dt.target[1] += 52; dt.dist = 880; dt.el = 0.26; }   // far enough back for the tallest spire
  clearViews(city, C); clearAir(city, R.balloons, { overview: R.view, ...city.views }, C.ground); return city;
}
// balloons drift in the sky, but never close in front of a camera that the page offers
function clearAir(city, balloons, views, ground) {
  const cams = Object.values(views).map(v => { const c = Math.cos(v.el), u = [Math.sin(v.az) * c, Math.sin(v.el), Math.cos(v.az) * c]; return [v.target.map((q, i) => q + u[i] * v.dist), u, v.dist]; });
  const blocks = (x, y, z) => cams.some(([e, u, d]) => { const q = [e[0] - x, e[1] - y, e[2] - z], a = q[0] * u[0] + q[1] * u[1] + q[2] * u[2], p = Math.sqrt(Math.max(0, q[0] ** 2 + q[1] ** 2 + q[2] ** 2 - a * a)); return a > -60 && ((a < 210 && p < Math.max(0, a) * 0.42 + 64) || (a < Math.min(500, d * 0.8) && p < 64)); });
  for (const b of balloons || []) for (let i = 1; i < 160 && blocks(b[0], b[1], b[2]); i++) { const a = i * 2.4, r = 26 * Math.sqrt(i); b.home ||= [b[0], b[2], b[1] - ground(b[0], b[2])]; b[0] = b.home[0] + Math.cos(a) * r; b[2] = b.home[1] + Math.sin(a) * r; b[1] = b.home[2] + ground(b[0], b[2]); }
}
// where the level ground of a block blends into the slopes, the shelf of a mountain road stays as it is, except beside houses; the woods stand there already, they rise and sink with the ground
function keepShelves(city, C) {
  const { ground: g } = city.land, { firm, hill } = C.R, shelf = []; if (!firm) return;
  const blends = (x, z) => { const q = Math.min(...C.flats.map(f => Math.hypot(x - f.x, z - f.z) / f.r)); return q > 1 && q < 1.8; }, taken = (x, z) => C.keep.some(c => Math.hypot(x - c[0], z - c[1]) < c[2] + 23);
  for (let k = 0; k < g.a.length; k++) { if (C.built.a[k] || C.drop[k]) continue; const x = g.x0 + (k % g.nx) * g.cell, z = g.z0 + Math.floor(k / g.nx) * g.cell, f = firm(x, z), d = C.D.at(x, z); if (f < 1 && d >= 90 && blends(x, z) && !taken(x, z)) shelf.push([k, lerp(hill(x, z, d), g.a[k], f)]); }
  const was = city.trees.map(t => C.ground(t[0], t[1])); for (const [k, h] of shelf) g.a[k] = h; city.trees.forEach((t, i) => { if (t[5] !== undefined) t[5] += C.ground(t[0], t[1]) - was[i]; });
}
// terrain makes way for streets in whole squares; where no street, lot or quay came to cover such a square, its ground is drawn after all
function mendGround(city, C) {
  const { ground, drop } = city.land, { D } = C, sea = city.sea, M = 12, K = 16 / M, N = 336 * M, X = ground.x0, Z = ground.z0, mask = new Uint8Array(N * N), mend = city.land.mend = new Uint8Array(336 * 336), wet = new Set();
  // marks what a triangle covers, row by row
  const fill = (ax, az, bx, bz, cx, cz) => { ax = (ax - X) / K - 0.5; az = (az - Z) / K - 0.5; bx = (bx - X) / K - 0.5; bz = (bz - Z) / K - 0.5; cx = (cx - X) / K - 0.5; cz = (cz - Z) / K - 0.5; const j1 = Math.min(N - 1, Math.floor(Math.max(az, bz, cz)));
    for (let j = Math.max(0, Math.ceil(Math.min(az, bz, cz))); j <= j1; j++) { let lo = 1e9, hi = -1e9, x; if (az !== bz && (j - az) * (j - bz) <= 0) lo = hi = ax + (bx - ax) * (j - az) / (bz - az); if (bz !== cz && (j - bz) * (j - cz) <= 0) { x = bx + (cx - bx) * (j - bz) / (cz - bz); if (x < lo) lo = x; if (x > hi) hi = x; } if (cz !== az && (j - cz) * (j - az) <= 0) { x = cx + (ax - cx) * (j - cz) / (az - cz); if (x < lo) lo = x; if (x > hi) hi = x; } lo = Math.max(0, Math.ceil(lo - 1e-3)); hi = Math.min(N - 1, Math.floor(hi + 1e-3)); if (hi >= lo) mask.fill(1, j * N + lo, j * N + hi + 1); } };
  for (const b of city.G.chunks.values()) { const P = b.pos, I = b.idx; for (let t = 0; t < b.m; t += 3) { const p = I[t] * 3, q = I[t + 1] * 3, r = I[t + 2] * 3; fill(P[p], P[p + 2], P[q], P[q + 2], P[r], P[r + 2]); } }
  for (const s of city.streets || []) if (s.deck) for (let i = 1; i < s.p.length; i++) { const a = s.p[i - 1], b = s.p[i], l = Math.hypot(b[0] - a[0], b[2] - a[2]) || 1, w = s.w + 0.8, x = -(b[2] - a[2]) / l * w, z = (b[0] - a[0]) / l * w; if (Math.min(a[1], b[1]) > 3) continue; fill(a[0] - x, a[2] - z, a[0] + x, a[2] + z, b[0] + x, b[2] + z); fill(a[0] - x, a[2] - z, b[0] + x, b[2] + z, b[0] - x, b[2] - z); }
  for (let j = 0; j < 336; j++) for (let i = 0; i < 336; i++) { const k = j * 337 + i, q = [k, k + 1, k + 337, k + 338]; if (!q.every(v => drop[v]) || !q.some(v => drop[v] === 1) || (C.R.mend && !C.R.mend(X + i * 16, Z + j * 16))) continue; let bare = false; for (let t = 0; t < M && !bare; t++) for (let s = 0; s < M && !bare; s++) bare = !mask[(j * M + t) * N + i * M + s] && D.at(X + i * 16 + (s + 0.5) * K, Z + j * 16 + (t + 0.5) * K) > 2; if (bare) { mend[j * 336 + i] = 1; for (const v of q) if (drop[v] === 2) wet.add(v); } }
  // beside the end of a quay the bank meets the water just behind the line of the quay wall
  const off = k => D.at(X + (k % 337) * 16, Z + Math.floor(k / 337) * 16); for (const k of wet) { let h = sea - 0.6; for (const o of [1, -1, 337, -337, 338, 336, -336, -338]) if (drop[k + o] !== 2) { const d = off(k + o), g = ground.a[k + o]; if (d > 0 && g > sea) h = Math.min(h, d > 0.6 ? g - (g - sea) * (d - off(k)) / (d - 0.5) : -99); } ground.a[k] = Math.max(sea - 40, h); }
}

// building at a height: trees, skyline entries and views made inside `fn` are lifted with it
function atLevel(city, h, fn) {
  const { B, G } = city, t0 = city.trees.length, p0 = city.heightPolys.length, v0 = new Set(Object.keys(city.views)), q0 = (city.ponds ||= []).length, w0 = city.wheel; B.level(h); G.level(h); fn(); B.level(0); G.level(0); if (!h) return;
  for (let i = t0; i < city.trees.length; i++) { const t = city.trees[i]; t[5] = (t[5] ?? 0.3) + h; } for (let i = p0; i < city.heightPolys.length; i++) { const e = city.heightPolys[i]; e[1] += h; e[2] = h; } for (const k in city.views) if (!v0.has(k)) city.views[k].target[1] += h; for (let i = q0; i < city.ponds.length; i++) city.ponds[i].y = (city.ponds[i].y || 0.62) + h; if (city.wheel && city.wheel !== w0) city.wheel.c[1] += h;
}

// The railway and the expressway are planned before the streets have their heights. Here they rise wherever a street could not pass below them,
// on gentle slopes; their course on the plan stays as it is. Streets that still run into them are closed: see `clash`.
const HEADROOM = 3.8, LINES = R => [[R.track, 5.6, R.arches ? 4.6 : 2.2, 10.8, 0.028], [R.road, 13, 2.8, 11.4, 0.04]].filter(l => l[0]).map(([path, w, under, over, slope]) => ({ path, w, under, over, slope }));
function liftLines(city, C) {
  const K = 32, H = new Map(), key = (u, v) => u * 8192 + v, put = (x, y, z, w, line) => { const k = key(Math.floor(x / K), Math.floor(z / K)), l = H.get(k); if (l) l.push([x, y, z, w, line]); else H.set(k, [[x, y, z, w, line]]); };
  for (const g of C.grids) for (let i = 0; i <= g.ni; i++) for (let j = 0; j <= g.nj; j++) for (const di of [1, 0]) {
    if (di ? i === g.ni || !g.streetJ(i, j) : j === g.nj || !g.streetI(i, j)) continue; const e = di ? [i + 1, j] : [i, j + 1], a = g.p(i, j), b = g.p(...e), ha = g.H(i, j), hb = g.H(...e), L = Math.hypot(b[0] - a[0], b[1] - a[1]), w = di ? g.wj[j] : g.wi[i], ta = di ? g.wi[i] : g.wj[j], tb = di ? g.wi[i + 1] : g.wj[j + 1];
    for (let d = 0; d <= L; d += 4) { const x = lerp(a[0], b[0], d / L), z = lerp(a[1], b[1], d / L); if (g.o.noShore || C.D.at(x, z) > 24) put(x, lerp(ha, hb, clamp((d - ta) / Math.max(1, L - ta - tb), 0, 1)), z, w); }
  }
  for (const l of LINES(C.R)) {
    const { path, w, under, over, slope } = l, P = path.closed ? path.p.slice(0, -1) : path.p, n = P.length, at = path.closed ? i => (i + n) % n : i => clamp(i, 0, n - 1); let up = P.map((p, i) => {
      const a = P[at(i - 1)], b = P[at(i + 1)], t = unit([a[0], a[2]], [b[0], b[2]]); let m = 0; for (let u = Math.floor((p[0] - 34) / K); u <= Math.floor((p[0] + 34) / K); u++) for (let v = Math.floor((p[2] - 34) / K); v <= Math.floor((p[2] + 34) / K); v++) for (const [x, y, z, q, line] of H.get(key(u, v)) || []) { const dx = x - p[0], dz = z - p[2]; if (Math.abs(dx * t[0] + dz * t[1]) > 8 || Math.abs(dz * t[0] - dx * t[1]) > w + q - 0.5 || (line ? y > p[1] : y > p[1] + over)) continue; const e = y + under + (line ? 5.4 : HEADROOM) - p[1]; if (e < 14) m = Math.max(m, e); } return m; });
    if (up.some(v => v > 0)) { up = up.map((_, i) => { let m = 0; for (let k = -5; k <= 5; k++) m = Math.max(m, up[at(i + k)]); return m; }); for (let q = 0; q < 2; q++) { for (let i = 0; i < n; i++) up[i] = Math.max(up[i], up[at(i - 1)] - slope * hyp(P[i], P[at(i - 1)])); for (let i = n - 1; i >= 0; i--) up[i] = Math.max(up[i], up[at(i + 1)] - slope * hyp(P[i], P[at(i + 1)])); } const o = up.map((_, i) => { let m = 0; for (let k = -4; k <= 4; k++) m += up[at(i + k)]; return m / 9; }); P.forEach((p, i) => { p[1] += o[i]; }); }
    for (const p of P) put(p[0], p[1], p[2], w, 1);
  }
  const low = LINES(C.R).map(l => ({ ...l, at: shelf(l.path, 44) }));
  // does a road of half width w, running along u, collide with one of the lines (or with ground that is taken) at this spot?
  C.clash = (x, y, z, w, u) => { if (C.R.noStreet?.(x, z, w)) return true; for (const l of low) { const r = l.at(x, z); if (!r || r[0] > l.w + w - 0.5) continue; if (y > r[1] - l.under - HEADROOM + 0.4 && y < r[1] + l.over) return true; if (C.R.arches && l.w < 6 && y < r[1]) { const a = l.path.p[r[2] - 1], b = l.path.p[r[2]], t = unit([a[0], a[2]], [b[0], b[2]]); if (Math.abs(t[0] * u[0] + t[1] * u[1]) > 0.72) return true; } } return false; };
}

function layStreets(city, C) {
  const { rng, D, radius, R } = C, { G } = city, mk = (w, k, tone = 222) => M(LAYER.ASPHALT, TINT.asphalt, Math.round(w), k, 0, tone), detailR = 1500;
  // a sloping piece of road from its four corners; x across, y along, in metres, for the lane markings
  const slab = (a, u, aL, aR, bR, bL, ha, hb, m, dy = 0.06) => { const us = m.k ? 1 : 0.25; const s = [-u[1], u[0]], b = G.b, f = (p, h) => { const x = p[0] - a[0], z = p[1] - a[1]; return [x * s[0] + z * s[1], x * u[0] + z * u[1], h]; }, len = Math.hypot((bL[0] + bR[0] - aL[0] - aR[0]) / 2, (bL[1] + bR[1] - aL[1] - aR[1]) / 2) || 1, g = (hb - ha) / len, ny = 1 / Math.hypot(1, g); const i0 = b.n; for (const [p, h] of [[aL, ha], [aR, ha], [bL, hb], [bR, hb]]) { const [x, y] = f(p); b.v(p[0], h + dy, p[1], -g * u[0] * ny, ny, -g * u[1] * ny, x * us, y * us, m); } b.t(i0, i0 + 1, i0 + 2); b.t(i0 + 1, i0 + 3, i0 + 2); };
  const mix2 = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t)];
  const lineTrees = (a, b, ha, hb, off, gap, p, m0 = 0, m1 = 0) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]), ux = (b[0] - a[0]) / l, uz = (b[1] - a[1]) / l; for (let d = 6; d < l - 5; d += gap) for (const o of off ? [-1, 1] : [1]) if (rng.chance(p)) { const x = a[0] + ux * d - uz * off * o, z = a[1] + uz * d + ux * off * o; if (C.hway.dist(x, z) > 17 && C.rail.dist(x, z) > 9 && !(R.noTree && R.noTree(x, z))) { city.tree(x, z, rng.range(0.6, 0.95), 0, lerp(ha, hb, d / l) + 0.3); if (d < m0 || d > l - m1) city.trees.pop(); } } };
  // where no block adjoins, a road ends in a low kerb on top of a retaining wall
  const deep = (R.card || 5) + 1.2, wallM = { ...city.mats.mWalk, L: LAYER.STONE }, kerb = (p, q, hp, hq, n) => { const l = Math.hypot(q[0] - p[0], q[1] - p[1]); if (l < 0.5) return; if ((q[1] - p[1]) * n[0] - (q[0] - p[0]) * n[1] < 0) { [p, q] = [q, p]; [hp, hq] = [hq, hp]; } const P = [p[0] + n[0] * 0.5, p[1] + n[1] * 0.5], Q = [q[0] + n[0] * 0.5, q[1] + n[1] * 0.5], uv = [0, 0, l / 4, 1], T = 0.34; G.quad([Q[0], hq - deep, Q[1]], [P[0], hp - deep, P[1]], [P[0], hp + T, P[1]], [Q[0], hq + T, Q[1]], wallM, uv, [n[0], 0, n[1]]); G.quad([p[0], hp + T, p[1]], [q[0], hq + T, q[1]], [Q[0], hq + T, Q[1]], [P[0], hp + T, P[1]], city.mats.mWalk, uv, [0, 1, 0]); G.quad([p[0], hp, p[1]], [q[0], hq, q[1]], [q[0], hq + T, q[1]], [p[0], hp + T, p[1]], wallM, uv, [-n[0], 0, -n[1]]); };
  // a street that comes down to the waterfront has solid sides, for the plot beside it may have been too small to build on
  const skirt = (p, q, hp, hq, n) => { if ((q[1] - p[1]) * n[0] - (q[0] - p[0]) * n[1] < 0) { [p, q] = [q, p]; [hp, hq] = [hq, hp]; } const y = Math.min(hp, hq) - 1.2; G.quad([q[0], y, q[1]], [p[0], y, p[1]], [p[0], hp, p[1]], [q[0], hq, q[1]], wallM, [0, 0, Math.hypot(q[0] - p[0], q[1] - p[1]) / 4, 1], [n[0], 0, n[1]]); };
  C.runs = [];
  for (const g of C.grids) { const brick = g.o.brick && M(LAYER.PAVERS, g.o.brick, 0, 0, FLAG.WARM, 226), open = !(brick && g.o.old), drawn = new Set(), closed = new Set();
    const edge = (i, j, di, dj, w, wide) => {          // street from node (i, j) to its neighbour; returns the drivable line
      const a = g.p(i, j), b = g.p(i + di, j + dj), ka = g.k(i, j), kb = g.k(i + di, j + dj); if (g.onRoad[ka] && g.onRoad[kb] && D.at((a[0] + b[0]) / 2, (a[1] + b[1]) / 2) < 52) return null;
      const da = D.at(...a), db = D.at(...b), L = Math.hypot(b[0] - a[0], b[1] - a[1]), u = [(b[0] - a[0]) / L, (b[1] - a[1]) / L], s = [-u[1], u[0]], ha = g.h[ka], hb = g.h[kb], shore = !g.o.noShore; let t0 = 0, t1 = 1, cutA = false, cutB = false;
      if (shore) { cutA = g.onRoad[ka] || da < ROAD.d + 1; cutB = g.onRoad[kb] || db < ROAD.d + 1; if (cutA && cutB && !(g.onRoad[ka] && g.onRoad[kb]) && Math.max(da, db) < ROAD.d + 4) return null; if (cutA && !g.onRoad[ka]) t0 = shoreCross(a, b, D, ROAD.d); if (cutB && !g.onRoad[kb]) t1 = shoreCross(a, b, D, ROAD.d); if ((t1 - t0) * L < 24) return null; }
      // corners at each end, the −s side first
      const P0 = mix2(a, b, t0), P1 = mix2(a, b, t1), sq = (p, e, k) => [p[0] + s[0] * e * w + u[0] * k, p[1] + s[1] * e * w + u[1] * k];
      const cor = (ni, nj, back) => { const o = [1, -1].map(q => { const c = di ? g.corner(ni, nj, back ? -1 : 1, q) : g.corner(ni, nj, q, back ? -1 : 1); return c; }); const e = c => (c[0] - a[0]) * s[0] + (c[1] - a[1]) * s[1]; return e(o[0]) < e(o[1]) ? o : [o[1], o[0]]; };
      const rw = ROAD.w, [aL, aR] = cutA ? [sq(P0, -1, rw), sq(P0, 1, rw)] : cor(i, j, false), [bL, bR] = cutB ? [sq(P1, -1, -rw), sq(P1, 1, -rw)] : cor(i + di, j + dj, true), h0 = cutA && !g.onRoad[ka] ? 0 : ha, h1 = cutB && !g.onRoad[kb] ? 0 : hb, r = radius(a[0], a[1]);   // cut off by the waterfront road, it comes down to it
      const len = (t1 - t0) * L, off = (o, d, l, r) => { const e = c => (c[0] - o[0]) * s[0] + (c[1] - o[1]) * s[1], q = c => ((c[0] - o[0]) * u[0] + (c[1] - o[1]) * u[1]) * d, k = (q(r) - q(l)) / (e(r) - e(l) || 1); return { t: q(l) - e(l) * k, k }; }, A = off(P0, 1, aL, aR), E = off(P1, -1, bL, bR), f = (len - A.t - E.t) / len; let shut = false;
      for (let d = 0; d <= len && !shut; d += 4) shut = C.clash(P0[0] + u[0] * d, lerp(h0, h1, clamp((d - A.t) / Math.max(1, len - A.t - E.t), 0, 1)), P0[1] + u[1] * d, w, u);
      G.at((a[0] + b[0]) / 2, (a[1] + b[1]) / 2); const face = brick || mk(w, wide ? KIND.AVENUE : KIND.STREET), marked = r < detailR && len > 34 && !brick; if (shut) { closed.add(ka); closed.add(kb); } else if (marked) { const f = [0, 5.7 / len, 1 - 5.7 / len, 1]; for (let i = 0; i < 3; i++) { const p = f[i], q = f[i + 1]; slab(a, u, mix2(aL, bL, p), mix2(aR, bR, p), mix2(aR, bR, q), mix2(aL, bL, q), lerp(h0, h1, p), lerp(h0, h1, q), i === 1 ? face : { ...face, k: 9 }); } } else slab(a, u, aL, aR, bR, bL, h0, h1, face);
      if (!shut) { drawn.add(ka * 65536 + kb); if (open && r < 2700) { const c = [[i, j], di ? [i, j - 1] : [i - 1, j]].map(q => ({ on: g.built(...q), side: g.has(q[0], q[1]) && g.has(q[0] + 1, q[1] + 1) ? Math.sign((centroid(g.cell(...q))[0] - a[0]) * s[0] + (centroid(g.cell(...q))[1] - a[1]) * s[1]) : 0 })); if (!c[0].side) c[0].side = -c[1].side; if (!c[1].side) c[1].side = -c[0].side; for (const q of c) if (q.side) { const side = !q.on ? kerb : (cutA || cutB) && Math.abs(h1 - h0) > 0.25 ? skirt : null; if (side) q.side < 0 ? side(aL, bL, h0 + 0.06, h1 + 0.06, [-s[0], -s[1]]) : side(aR, bR, h0 + 0.06, h1 + 0.06, s); } } }
      const trimA = Math.min(len * 0.3, 7), c0 = [P0[0] + u[0] * trimA, P0[1] + u[1] * trimA], c1 = [P1[0] - u[0] * trimA, P1[1] - u[1] * trimA];
      const planted = city.trees.length; if (r < detailR && !brick) { lineTrees(c0, c1, h0, h1, w + 1.6, wide ? 11 : 15, (wide ? 0.85 : 0.42) * (R.streetTrees ?? 1), A.t + 2.6 - trimA, E.t + 2.6 - trimA); if (wide) lineTrees(c0, c1, h0, h1, 0, 14, 0.4, A.t + 8.6 - trimA, E.t + 8.6 - trimA); }
      if (shut) { city.trees.length = planted; return null; }
      if (!(g.o.old && wide)) {                       // the main streets of an old town run on over the canals, so they are listed there
        if (marked) for (const v of [A, E]) { v.z0 = v.t + 1.2 * f; v.z1 = v.t + 5 * f; }
        const at = (t, y) => [P0[0] + u[0] * t, y + 0.06, P0[1] + u[1] * t], canal = g.o.old && di ? (j === 0 ? g.o.first ? 0 : 1 : j === g.nj ? g.o.final ? 0 : -1 : 0) : 0; if (len - A.t - E.t > 4) street(city, [at(0, h0), at(A.t, h0), at(len - E.t, h1), at(len, h1)], w, { av: wide, a: A, b: E, brick: !!brick, u0: t0 * L, ...(g.o.old ? { one: (i + j) % 2 && !di || di && (j + (g.o.first ? 0 : 1)) % 2 ? 1 : -1, off: canal * 1.2 } : {}) });
      }
      return { p: [[P0[0], h0, P0[1]], [c0[0], h0, c0[1]], [c1[0], h1, c1[1]], [P1[0], h1, P1[1]]], cutA, cutB };
    };
    // whole lines, so that bridges can join their ends
    const line = (dirJ, q) => { const n = dirJ ? g.ni : g.nj, w = dirJ ? g.wj[q] : g.wi[q], wide = dirJ ? g.avj[q] : g.avi[q], runs = []; let run = null; for (let t = 0; t < n; t++) { const i = dirJ ? t : q, j = dirJ ? q : t, open = dirJ ? g.streetJ(i, j) : g.streetI(i, j); if (!open) { run = null; continue; } const e = edge(i, j, dirJ ? 1 : 0, dirJ ? 0 : 1, w, wide); if (!e) { run = null; continue; } if (!run || e.cutA) runs.push(run = { p: [], wide, a: e.cutA, dirJ, q, g }); run.p.push(...(run.p.length ? e.p.slice(1) : e.p)); if (e.cutB) { run.b = true; run = null; } } C.runs.push(...runs); return runs; };
    for (let j = 0; j <= g.nj; j++) line(true, j); for (let i = 0; i <= g.ni; i++) line(false, i);
    // level crossings
    for (let i = 0; i <= g.ni; i++) for (let j = 0; j <= g.nj; j++) { if (!(g.built(i, j) || g.built(i - 1, j) || g.built(i, j - 1) || g.built(i - 1, j - 1)) || g.onRoad[g.k(i, j)]) continue; if (g.same(i, j, i - 1, j - 1) && g.same(i, j, i - 1, j) && g.same(i, j, i, j - 1)) continue; const n = g.p(i, j), k0 = g.k(i, j); if (!g.o.noShore && D.at(...n) < ROAD.d) continue; G.at(...n);
      { const to = [[-1, 0], [1, 0], [0, -1], [0, 1]].map(([x, z]) => { const k = g.has(i + x, j + z) ? g.k(i + x, j + z) : -1; return k >= 0 && drawn.has(x + z > 0 ? k0 * 65536 + k : k * 65536 + k0); }); if (closed.has(k0) && !to.some(v => v)) continue; const h = g.H(i, j) + 0.055;
        // sides without a street are closed by the same kerb, unless one large block lies there
        if (open && radius(...n) < 2700 && (g.o.noShore || D.at(...n) > 75)) [[-1, 0], [1, 0], [0, -1], [0, 1]].forEach(([x, z], q) => { if (to[q]) return; const c = x ? [[x < 0 ? i - 1 : i, j - 1], [x < 0 ? i - 1 : i, j]] : [[i - 1, z < 0 ? j - 1 : j], [i, z < 0 ? j - 1 : j]]; if (g.same(...c[0], ...c[1])) return; const p = g.corner(i, j, x || -1, z || -1), e = g.corner(i, j, x || 1, z || 1), l = Math.hypot(e[0] - p[0], e[1] - p[1]) || 1; let v = [(e[1] - p[1]) / l, -(e[0] - p[0]) / l]; if ((p[0] + e[0] - 2 * n[0]) * v[0] + (p[1] + e[1] - 2 * n[1]) * v[1] < 0) v = [-v[0], -v[1]]; kerb(p, e, h, h, v); }); } G.cap([g.corner(i, j, -1, -1), g.corner(i, j, 1, -1), g.corner(i, j, 1, 1), g.corner(i, j, -1, 1)], g.H(i, j) + 0.055, brick || mk(0, 0)); }
  }
}
// quays, promenades and the waterfront road, along every built-up stretch of shore
function layShores(city, C) {
  const { rng, R, sea } = C, { G, mats } = city, { mWalk, mGrass, mQuay } = mats, plain = R.plainQuay || (() => false), decks = (city.streets || []).filter(s => s.deck).flatMap(s => { const a = s.p[0], b = s.p[s.p.length - 1]; return Math.abs(a[1] - b[1]) < 3 && a[1] < 3 ? [{ a: [a[0], a[2]], b: [b[0], b[2]], w: s.w + 0.8 }] : []; }), mix2 = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t)];
  const upright = (p, q, y0, y1, n, m) => { if ((q[1] - p[1]) * n[0] - (q[0] - p[0]) * n[1] > 0) [p, q] = [q, p]; const l = Math.hypot(q[0] - p[0], q[1] - p[1]); G.quad([p[0], y0, p[1]], [q[0], y0, q[1]], [q[0], y1, q[1]], [p[0], y1, p[1]], m, [0, 0, l / 4, (y1 - y0) / 4], [n[0], 0, n[1]]); };
  C.quays = [];
  for (const S of C.shores) {
    const n = S.n, u = S.quay; if (!u.some(v => v)) continue; const flatTop = (i, d0, d1, y, m) => { const p = orient([S.at(i, d0), S.at(i, d1), S.at(i + 1, d1), S.at(i + 1, d0)]); G.at(...p[0]); for (const q of y > 0 ? beside(p, decks) : [p]) G.cap(q, y, m); return p; };
    for (let i = 0; i < n; i++) {
      if (!u[i] || !u[(i + 1) % n]) continue; const a = S.at(i, 0), b = S.at(i + 1, 0), nw = [-S.N[i][0], -S.N[i][1]]; if (Math.hypot(a[0], a[1]) > 4200) continue; G.at(...a); const work = plain(...a);
      { const a2 = S.at(i, 1.4), b2 = S.at(i + 1, 1.4); for (const [t0, t1, under] of parted(a, b, decks)) { upright(mix2(a, b, t0), mix2(a, b, t1), sea - 0.4, under ? 0 : 1.3, nw, mQuay); if (!under) upright(mix2(a2, b2, t0), mix2(a2, b2, t1), 0.3, 1.3, S.N[i], mQuay); } flatTop(i, 0, 1.4, 1.3, { ...mQuay, tone: 250 }); }
      if (!work && sea < -4) { upright(S.at(i, -3.2), S.at(i + 1, -3.2), sea - 3, sea + 1.7, nw, mQuay); flatTop(i, -3.2, 0, sea + 1.7, mWalk); }
      flatTop(i, 1.4, 23.6, 0.35, mWalk); flatTop(i, 23.4, 46, 0.0, M(LAYER.ASPHALT, TINT.asphalt, 0, 0, 0, 222));
      { const a2 = S.at(i, 23.6), b2 = S.at(i + 1, 23.6); for (const [t0, t1, under] of parted(a2, b2, decks)) if (!under) upright(mix2(a2, b2, t0), mix2(a2, b2, t1), -0.2, 0.35, S.N[i], { ...mWalk, L: LAYER.STONE }); }   // kerb
      if (!work) { flatTop(i, 3.5, 8.5, 0.42, mGrass); flatTop(i, 14, 19, 0.42, mGrass); const c = S.at(i, 11); if (C.hway.dist(...c) > 22 && C.rail.dist(...c) > 12 && !(C.gates || []).some(g => Math.hypot(g[0] - c[0], g[1] - c[1]) < g[2]) && C.radius(...c) < 2300) for (const d of [6, 16.5]) for (const o of [0.1, 0.6]) if (rng.chance(0.86)) { const p = S.at(i, d + rng.range(-1, 1)), q = S.at(i + 1, d + rng.range(-1, 1)), t = o + rng.range(0, 0.3); city.tree(lerp(p[0], q[0], t), lerp(p[1], q[1], t), rng.range(0.85, 1.35)); } }
    }
    // people on the paved strips, with a path across the grass now and then
    for (let i = 0; i < n; i++) { const ok = k => { k = ((k % n) + n) % n; return u[k] && u[(k + 1) % n] && !plain(...S.at(k, 0)) && C.radius(...S.at(k, 0)) < 1750; }; if (!ok(i) || ok(i - 1)) continue; let e = i; while (e < i + n && ok(e)) e++; if (e - i < 3) continue;
      for (const [d, w] of [[2.5, 0.7], [11.25, 2.2], [21.2, 1.6]]) { const p = []; for (let k = i; k <= e; k++) { const q = S.at(k, d); p.push([q[0], 0.35, q[1]]); } walk(city, unloop(p), w, 'quay'); }
      for (let k = i + 1; k < e; k++) { if (hash2(k, 77) > 0.24) continue; const P = (d, t) => { const a = S.at(k, d), b = S.at(k + 1, d); return [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]; }, L = Math.hypot(P(11, 1)[0] - P(11, 0)[0], P(11, 1)[1] - P(11, 0)[1]) || 1; for (const t of [0.5, 0.25, 0.75, 0.05, 0.95]) { const a = P(2, t), b = P(12, t), c = P(21.8, t); if (decks.some(q => { const u = unit(q.a, q.b); return [a, b, c].some(v => { const x = v[0] - q.a[0], z = v[1] - q.a[1], y = x * u[0] + z * u[1]; return y > -9 && y < hyp([q.a[0], 0, q.a[1]], [q.b[0], 0, q.b[1]]) + 9 && Math.abs(x * u[1] - z * u[0]) < q.w + 1.6; }); })) continue; if (city.trees.some(v => { const f = [c[0] - a[0], c[1] - a[1]], l = Math.hypot(...f), x = v[0] - a[0], z = v[1] - a[1], q = (x * f[0] + z * f[1]) / l; return q > -2 && q < l + 2 && Math.abs(x * f[1] - z * f[0]) / l < 2.9; })) continue; for (const [d0, d1] of [[3.3, 8.7], [13.8, 19.2]]) { const h = 1.3 / L, q = orient([P(d0, t - h), P(d1, t - h), P(d1, t + h), P(d0, t + h)]); G.at(...q[0]).cap(q, 0.45, mWalk); } walk(city, [a, b, c].map(v => [v[0], 0.35, v[1]]), 0.7, 'link'); break; } } if (e >= i + n) break; }
    // the road itself, as long ribbons
    const all = u.every(v => v); let i = 0; if (!all) while (u[i] || !u[(i + 1) % n]) i++; const start = i + 1; for (let k = all ? 0 : start; k < start + n;) { if (!all && !u[k % n]) { k++; continue; } const pts = []; let e = k; while (e < (all ? n + 1 : start + n) && (all || u[e % n])) { const p = S.at(e, ROAD.d); if (R.noStreet?.(p[0], p[1], ROAD.w)) break; pts.push([p[0], 0.06, p[1]]); e++; } if (pts.length > 4) { const p = new Path(pts); C.quays.push({ S, i0: k, i1: e - 1, path: p, all }); for (let q = 0; q < pts.length - 1; q += 40) { G.at(pts[q][0], pts[q][2]); G.ribbon(p, ROAD.w * 2, 0.01, M(LAYER.ASPHALT, TINT.asphalt, 8, KIND.STREET, 0, 222), 0, q, Math.min(pts.length - 1, q + 40)); } street(city, pts, ROAD.w, { closed: all, quay: 1 }); } k = e + 1; if (all) break; }
  }
}

// Where two streets meet at a very sharp angle, the block between them would reach into both: what is left of it, the pieces cut off, and how far it stood out
function keepOff(g, i, j, p) {
  let q = p, out = 0; const off = [], c = centroid(p); for (const [on, a, b, w] of [[g.streetJ(i, j), g.p(i, j), g.p(i + 1, j), g.wj[j]], [g.streetJ(i, j + 1), g.p(i, j + 1), g.p(i + 1, j + 1), g.wj[j + 1]], [g.streetI(i, j), g.p(i, j), g.p(i, j + 1), g.wi[i]], [g.streetI(i + 1, j), g.p(i + 1, j), g.p(i + 1, j + 1), g.wi[i + 1]]]) {
    if (!on || q.length < 3) continue; const u = unit(a, b); let n = [u[1], -u[0]]; if ((c[0] - a[0]) * n[0] + (c[1] - a[1]) * n[1] > 0) n = [-n[0], -n[1]]; const d = Math.max(...q.map(v => (v[0] - a[0]) * n[0] + (v[1] - a[1]) * n[1] + w)); if (d < 0.08) continue; out = Math.max(out, d); const k = [a[0] - n[0] * w, a[1] - n[1] * w], r = clipHalf(q, ...k, -n[0], -n[1]); if (r.length > 2) off.push(r); q = clipHalf(q, ...k, ...n); }
  return { slab: q, off, out };
}
function layBlocks(city, C) {
  const { rng, D, radius, R } = C, { B, G, mats } = city, { mWalk, mAsph, mGrass } = mats;
  for (const g of C.grids) { const done = new Set(); for (let i = 0; i < g.ni; i++) for (let j = 0; j < g.nj; j++) {
    const c0 = g.c(i, j); if (!g.st[c0]) continue; const id = g.reg[c0]; if (id && done.has(id)) continue; if (id) done.add(id); const sp = id && g.special.find(r => r.id === id), [m, n] = sp ? [sp.m, sp.n] : (id && g.span.get(id)) || [1, 1];
    const h = g.hs(i, j), lo = Math.min(...h), hi = Math.max(...h), level = sp || hi - lo < 0.12; let p = g.outline(i, j, m, n); if (!g.o.noShore) { const near = Math.min(...p.map(q => D.at(...q)), D.at(...centroid(p))); if (g.st[c0] === 2 || near < ROAD.d + ROAD.w + 12) { const base = cutToShore(g.cell(i, j), D, 14); if (base.length && lo < 0.2) { G.at(...base[0]); G.cap(base, -0.02, { ...mAsph, tone: 222 }); } p = cutToShore(p, D, ROAD.d + ROAD.w); } }
    if (p.length < 3) continue; const c = centroid(p), d = radius(c[0], c[1]); B.at(...c); G.at(...c);
    if (sp && sp.o.drape) { const gf = slopeIn(g.outline(i, j, m, n).length === 4 ? g.quad(i, j) : p, h); skirt(city, p, gf); landmark(city, C, sp.type, p, c, { ...sp, gf }); if (d < 1750) footway(city, p, (x, z) => gf(x, z) + 0.4, 1.4, 0.3); continue; }
    // houses in old towns and villages stand on the kerb, so people walk in the lane
    const cut = m * n === 1 && !sp && !g.o.old ? keepOff(g, i, j, p) : { slab: p, off: [], out: 0 }, { slab } = cut; if (cut.out > 0) { const gf = level ? () => lo : slopeIn(g.quad(i, j), h), road = g.o.brick ? M(LAYER.PAVERS, g.o.brick, 0, 0, FLAG.WARM, 226) : M(LAYER.ASPHALT, TINT.asphalt, 0, 0, 0, 222); if (cut.out < 2.4) for (const q of cut.off) drape(G.b, q, gf, 0.055, road); else if (slab.length > 2) { skirt(city, slab, gf); const green = inset(slab, 2.6); if (green.length > 2) drape(G.b, green, gf, 0.46, mGrass); } }
    if (R.noBlock?.(p) || cut.out >= 2.4) { unseen(city, () => level ? atLevel(city, lo, () => { if (sp) landmark(city, C, sp.type, p, c, sp); else if (R.block) R.block(city, C, p, c, d, g, i, j); else fillBlock(city, C, p, c, d); }) : slopeBlock(city, C, p, slopeIn(g.quad(i, j), h), c, d)); continue; }
    const [side, wd] = g.o.old ? [-0.95, 0.35] : g.o.village ? [-0.7, 0.25] : !sp && R.homes && C.dens(...c) <= 0.36 ? [0.85, 0.3] : [2.65, 0.5], kerb = side < 0 ? 0.07 : 0.4;
    if (level) atLevel(city, sp ? sp.h : lo, () => { if (d < 3400) { G.walls(slab, -1.2, 0.4, { ...mWalk, L: LAYER.STONE }); if (m * n > 2 || g.o.old) p.convex = false; G.cap(slab, 0.4, mWalk, 0.25); } if (sp) landmark(city, C, sp.type, p, c, sp); else if (R.block) R.block(city, C, p, c, d, g, i, j); else fillBlock(city, C, p, c, d); });
    else slopeBlock(city, C, p, slopeIn(g.quad(i, j), h), c, d, slab);
    if (d < 1750) { const gf = level ? null : slopeIn(g.quad(i, j), h); footway(city, slab, level ? (sp ? sp.h : lo) + kerb : (x, z) => gf(x, z) + kerb, side, wd); }
  } }
}

// a block on a hillside: sloping pavements round it, and a level terrace for every lot
function skirt(city, poly, gf) { const { G, mats } = city; for (let i = 0; i < poly.length; i++) { const a = poly[i], b = poly[(i + 1) % poly.length], ha = gf(...a), hb = gf(...b), l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; G.quad([b[0], hb - 0.9, b[1]], [a[0], ha - 0.9, a[1]], [a[0], ha + 0.4, a[1]], [b[0], hb + 0.4, b[1]], { ...mats.mWalk, L: LAYER.STONE }, [0, 0, l / 4, 0.3], [(b[1] - a[1]) / l, 0, -(b[0] - a[0]) / l]); } drape(G.b, poly, gf, 0.4, mats.mWalk); }
function slopeBlock(city, C, poly, gf, c, d, slab = poly) {
  const { rng, R } = C, { B, G, mats } = city, inner = inset(poly, 3.4), stone = { ...M(LAYER.STONE, rng.pick(PAL.stone), 5, 0, 0, 238) }; if (inner.length < 3) return;
  const tri = (P, y, m) => { const b = G.b, i0 = b.n, e = 2, gx = (gf(c[0] + e, c[1]) - gf(c[0] - e, c[1])) / (2 * e), gz = (gf(c[0], c[1] + e) - gf(c[0], c[1] - e)) / (2 * e), l = Math.hypot(gx, 1, gz); for (const q of P) b.v(q[0], gf(q[0], q[1]) + y, q[1], -gx / l, 1 / l, -gz / l, q[0] * 0.25, q[1] * 0.25, m); for (let i = 1; i < P.length - 1; i++) b.t(i0, i0 + i + 1, i0 + i); };
  G.at(...c); for (let i = 0; i < slab.length; i++) { const a = slab[i], b = slab[(i + 1) % slab.length], ha = gf(...a), hb = gf(...b), l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; G.quad([b[0], hb - 0.6, b[1]], [a[0], ha - 0.6, a[1]], [a[0], ha + 0.4, a[1]], [b[0], hb + 0.4, b[1]], { ...mats.mWalk, L: LAYER.STONE }, [0, 0, l / 4, 0.25], [(b[1] - a[1]) / l, 0, -(b[0] - a[0]) / l]); }
  if (inner.length === poly.length && slab === poly) for (let i = 0; i < poly.length; i++) { const j = (i + 1) % poly.length; tri([poly[i], poly[j], inner[j], inner[i]], 0.4, mats.mWalk); } else tri(slab, 0.4, mats.mWalk);
  if (R.slope?.(city, C, poly, inner, gf, c, d)) return;
  const D = C.dens(...c), lod = d < 1750 ? 0 : d < 2800 ? 1 : 2, area = lod ? 1300 : D > 0.5 ? rng.range(800, 1500) : rng.range(330, 700), lots = subdivide(inner, area, rng); rng();     // not used, but all that comes after depends on how many numbers were drawn
  for (const lot of lots) {
    const hs = lot.map(q => gf(...q)), lo = Math.min(...hs), hi = Math.max(...hs), base = lo + (hi - lo) * 0.4, lc = centroid(lot); B.at(...lc); G.at(...lc);
    for (let i = 0; i < lot.length; i++) { const j = (i + 1) % lot.length, a = lot[i], b = lot[j], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, n = [(b[1] - a[1]) / l, 0, -(b[0] - a[0]) / l], uv = [0, 0, l / 4, 1]; if (Math.min(hs[i], hs[j]) < base) G.quad([b[0], Math.min(hs[j], base) - 0.4, b[1]], [a[0], Math.min(hs[i], base) - 0.4, a[1]], [a[0], base + 0.42, a[1]], [b[0], base + 0.42, b[1]], stone, uv, n); if (Math.max(hs[i], hs[j]) > base) G.quad([a[0], base, a[1]], [b[0], base, b[1]], [b[0], Math.max(hs[j], base) + 0.42, b[1]], [a[0], Math.max(hs[i], base) + 0.42, a[1]], stone, uv, n.map(v => -v)); }
    atLevel(city, base, () => { G.cap(lot, 0.4, rng.chance(0.4) ? mats.mGrass : mats.mWalk); if (d < 3400 && C.blocked(lot, 2)) { G.cap(inset(lot, 0.6), 0.5, mats.mGrass); return; } fillLot(city, C, lot, lc, lod, C.front(...lc)); });
  }
}

// ── open country: woods, meadows and hill parks
// a view that would look into the back of a tower, a hill or a tree is turned until its target can be seen
function clearViews(city, C) {
  const K = 48, cells = new Map(), put = (x, z, o) => { const k = Math.floor(x / K) * 8192 + Math.floor(z / K), l = cells.get(k); if (l) l.push(o); else cells.set(k, [o]); }, within = (p, x, z) => { let s = false; for (let i = 0, j = p.length - 1; i < p.length; j = i++) if (p[i][1] > z !== p[j][1] > z && x < (p[j][0] - p[i][0]) * (z - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0]) s = !s; return s; };
  for (const o of city.heightPolys) { let a = 1e9, b = -1e9, c = 1e9, d = -1e9; for (const q of o[0]) { a = Math.min(a, q[0]); b = Math.max(b, q[0]); c = Math.min(c, q[1]); d = Math.max(d, q[1]); } for (let i = Math.floor(a / K); i <= Math.floor(b / K); i++) for (let j = Math.floor(c / K); j <= Math.floor(d / K); j++) put(i * K, j * K, o); } for (const t of city.trees) put(t[0], t[1], t);
  const hidden = (v, az, el, from) => {
    const [tx, ty, tz] = v.target, c = Math.cos(el), u = [Math.sin(az) * c, Math.sin(el), Math.cos(az) * c]; let n = 0;
    for (const w of [-0.11, 0, 0.11]) for (let s = from; s < v.dist; s += 9) {
      const e = w * (v.dist - s), x = tx + u[0] * s + Math.cos(az) * e, y = ty + u[1] * s, z = tz + u[2] * s - Math.sin(az) * e; if (C.ground(x, z) > y - 3) n += 2;
      for (const o of cells.get(Math.floor(x / K) * 8192 + Math.floor(z / K)) || []) if (typeof o[0] === 'number') { if (s > v.dist * 0.5 && Math.hypot(o[0] - x, o[1] - z) < 5 * o[2] && y < (o[5] ?? C.ground(o[0], o[1])) + 15 * o[2]) n += 0.6; } else if (o[1] > y && (o[2] ?? -1e9) < y && within(o[0], x, z)) { n++; break; }
    } return n;
  };
  for (const [k, v] of Object.entries(city.views)) {
    const from = k === 'downtown' ? v.dist * 0.5 : k === 'station' || k === 'dome' ? 30 : Math.min(90, v.dist * 0.3); if (hidden(v, v.az, v.el, from) < 3) continue; let best = null; for (const e of [0, 0.14, 0.3, 0.5]) for (const t of [0, 0.3, 0.6, 0.9, 1.2, 1.6, 2, 2.5, Math.PI]) for (const q of [1, -1]) { const az = v.az + t * q, el = Math.min(1.3, v.el + e), n = hidden(v, az, el, from) + t * 1.4 + e * 9; if (!best || n < best.n - 1e-6) best = { n, az, el }; }
    v.was = [v.az, v.el]; v.az = Math.atan2(Math.sin(best.az), Math.cos(best.az)); v.el = best.el;
  }
}
// trees that stand on a road or in a house go: rows beside a street run on across roads that meet it at a slant, and neither they nor the woods know what else is built; those on quays and lots, numbers from `rows` up to `wild`, stay; but no tree at all may be in the way of a cable car, whose cabins hang 9 m below the rope
function clearTrees(city, rows, wild) {
  const K = 48, H = new Map(), put = (P, e, f) => { const x = P.map(q => q[0]), z = P.map(q => q[1]); for (let i = Math.floor((Math.min(...x) - e) / K); i <= Math.floor((Math.max(...x) + e) / K); i++) for (let j = Math.floor((Math.min(...z) - e) / K); j <= Math.floor((Math.max(...z) + e) / K); j++) { const k = i * 8192 + j, l = H.get(k); if (l) l.push(f); else H.set(k, [f]); } };
  for (const s of city.streets) for (let i = 1; i < s.p.length; i++) { const a = s.p[i - 1], b = s.p[i], ex = b[0] - a[0], ez = b[2] - a[2]; put([[a[0], a[2]], [b[0], b[2]]], s.w, (x, z, y) => { const t = clamp(((x - a[0]) * ex + (z - a[2]) * ez) / (ex * ex + ez * ez || 1), 0, 1), d = Math.hypot(x - a[0] - ex * t, z - a[2] - ez * t); return d < s.w - 0.5 && !(s.av && d < 2) && Math.abs(lerp(a[1], b[1], t) - y) < 4; }); }   // the middle of an avenue is green
  for (const [P, top, base] of city.heightPolys) put(P, 0, (x, z, y) => top > y + 2 && (base ?? -1e9) < y + 3 && insideAny(P, x, z));
  const ropes = (city.ropes || []).flatMap(p => p.slice(1).map((b, i) => [p[i], b])), brushed = (x, z, y, s) => ropes.some(([a, b]) => { if (Math.abs(x - a[0]) > 60 || Math.abs(z - a[2]) > 60) return false; const ex = b[0] - a[0], ez = b[2] - a[2], t = clamp(((x - a[0]) * ex + (z - a[2]) * ez) / (ex * ex + ez * ez || 1), 0, 1); return Math.hypot(x - a[0] - ex * t, z - a[2] - ez * t) < 2 + 4 * s && y + 12 * s > lerp(a[1], b[1], t) - 9; });
  city.trees = city.trees.filter((t, i) => !brushed(t[0], t[1], t[5] ?? 0.3, t[2]) && ((i >= rows && i < wild) || !(H.get(Math.floor(t[0] / K) * 8192 + Math.floor(t[1] / K)) || []).some(f => f(t[0], t[1], t[5] ?? 0.3))));
}
function plantWild(city, C) {
  const { rng, R, D, radius } = C, step = R.treeStep || 11; let n = 0; const cap = R.maxTrees || 26000;
  for (let z = -2300; z < 1900; z += step) for (let x = -2200; x < 2200; x += step) { const px = x + rng.range(-5, 5), pz = z + rng.range(-5, 5), r = radius(px, pz); if (r > 2150 || n > cap) continue; const d = D.at(px, pz); if (d < 6 || C.inBuilt(px, pz) || C.onQuay(px, pz, 40)) continue; const h = C.ground(px, pz), e = 7, sl = Math.hypot(C.ground(px + e, pz) - C.ground(px - e, pz), C.ground(px, pz + e) - C.ground(px, pz - e)) / (2 * e), w = R.wood(px, pz, h, sl, d) * (1 - 0.55 * smooth(1300, 2100, r)); if (w > 0 && rng.chance(w) && C.hway.dist(px, pz) > 18 && C.rail.dist(px, pz) > 11 && !(C.keep || []).some(k => Math.hypot(k[0] - px, k[1] - pz) < k[2])) { city.tree(px, pz, rng.range(...(R.treeSize || [0.8, 1.5])), rng.chance(R.pine ? R.pine(px, pz, h) : 0.2) ? 1 : 0, h - 0.4); n++; } }
}
