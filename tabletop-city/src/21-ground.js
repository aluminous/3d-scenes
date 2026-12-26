// ───────────────────────── ground, streets, blocks ─────────────────────────
const TINT = { asphalt: [92, 95, 100], walk: [184, 180, 172], grass: [112, 128, 72], earth: [170, 156, 128], quay: [172, 164, 150], deck: [186, 186, 184], steel: [206, 210, 212] };

function layGround(city, C) {
  const { node, cols, rows, colAv, rowAv, region, key, rng, radius, blocked, bridgeRows, special, regionPoly, X, f, hw, df, hway, rail, dens } = C, { B, G } = city;
  const mAsph = M(LAYER.ASPHALT, TINT.asphalt, 0, 0, 0, 205), mWalk = M(LAYER.PAVERS, TINT.walk, 0, 0, 0, 238), mGrass = M(LAYER.GRASS, TINT.grass, 0, 0, 0, 226), mQuay = M(LAYER.STONE, TINT.quay, 3, 0, 0, 236);
  city.mats = { mAsph, mWalk, mGrass, mQuay };
  const tree = (x, z, s = 1, kind = 0) => city.trees.push([x, z, s, kind, rng()]);
  city.tree = tree; const decks = bridgeRows.map(b => ({ a: node(-1, 0, b.k), b: node(1, 0, b.k), w: 13.8 })), mix2 = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t)];

  // base plane: two strips that stop exactly at the banks
  for (const s of [-1, 1]) for (let z = 9000; z > -9000;) {
    const step = z > 2200 || z <= -2600 ? 200 : 20, z2 = z - step, a = [X(s, 0, z), z], b = [X(s, 0, z2), z2], far = s * 9000;
    G.at(a[0], (z + z2) / 2); const mk = M(LAYER.ASPHALT, TINT.asphalt, 0, KIND.GROUND, 0, 222);
    let xs = [a[0], s * 1400 + a[0], s * 3600, far], xt = [b[0], s * 1400 + b[0], s * 3600, far];
    for (let i = 0; i < 3; i++) { const p = [[xs[i], 0, z], [xs[i + 1], 0, z], [xt[i + 1], 0, z2], [xt[i], 0, z2]]; G.quad(...(s > 0 ? p : [p[1], p[0], p[3], p[2]]), mk, [0, 0, 1, 1], [0, 1, 0]); }
    // quay wall and coping
    const wall = (p, q, y0, y1, m) => G.quad(...(s > 0 ? [[q[0], y0, q[1]], [p[0], y0, p[1]], [p[0], y1, p[1]], [q[0], y1, q[1]]] : [[p[0], y0, p[1]], [q[0], y0, q[1]], [q[0], y1, q[1]], [p[0], y1, p[1]]]), m, [0, 0, step / 4, (y1 - y0) / 4]);
    if (z < 2400 && z > -5600) {
      const a2 = [X(s, 1.4, z), z], b2 = [X(s, 1.4, z2), z2], a3 = [X(s, -3.2, z), z], b3 = [X(s, -3.2, z2), z2];
      const top = (p, q, r, t, y, m) => G.quad(...(s > 0 ? [[p[0], y, p[1]], [r[0], y, r[1]], [t[0], y, t[1]], [q[0], y, q[1]]] : [[r[0], y, r[1]], [p[0], y, p[1]], [q[0], y, q[1]], [t[0], y, t[1]]]), m, [0, 0, 1, step / 4], [0, 1, 0]);
      for (const [t0, t1, under] of parted(a, b, decks)) { const p = mix2(a, b, t0), q = mix2(a, b, t1), p2 = mix2(a2, b2, t0), q2 = mix2(a2, b2, t1); if (under) { wall(p, q, -5.2, 0, mQuay); continue; } wall(p, q, -5.2, 1.3, mQuay); top(p, q, p2, q2, 1.3, { ...mQuay, tone: 250 }); G.quad(...(s > 0 ? [[p2[0], 0.3, p2[1]], [q2[0], 0.3, q2[1]], [q2[0], 1.3, q2[1]], [p2[0], 1.3, p2[1]]] : [[q2[0], 0.3, q2[1]], [p2[0], 0.3, p2[1]], [p2[0], 1.3, p2[1]], [q2[0], 1.3, q2[1]]]), mQuay, [0, 0, step / 4, 0.25]); }
      wall(a3, b3, -8, -3.3, mQuay); top(a3, b3, a, b, -3.3, mWalk);
    } else wall(a, b, -8, 0, mQuay);
    z = z2;
  }

  // riverside promenade
  for (const s of [-1, 1]) for (let i = 0; i < 260; i++) {
    const z = 2000 - i * 20, z2 = z - 20; if (z < -3000) break; const P = d => [X(s, d, z), z], R = d => [X(s, d, z2), z2];
    const strip = (d0, d1, y, m) => { let p = [P(d0), P(d1), R(d1), R(d0)]; for (const q of beside(orient(p), decks)) { G.at(q[0][0], z).cap(q, y, m); if (y > 0.3) G.walls(q, 0, y, { ...mWalk, L: LAYER.STONE }); } };
    strip(1, 23.5, 0.35, mWalk); strip(3.5, 8.5, 0.42, mGrass); strip(14, 19, 0.42, mGrass);
    const zz = z - 10; if (!(hway.dist(X(s, 11, zz), zz) < 22) && rail.dist(X(s, 11, zz), zz) > 12 && !bridgeRows.some(b => Math.abs(rows[b.k] - zz) < 19)) { for (const d of [6, 16.5]) for (const o of [0, 10]) if (rng.chance(0.86)) { const at = d + rng.range(-1, 1); rng(); /* not used, but every later draw of the city depends on it */ const tz = z - o - rng.range(0, 6); tree(X(s, at, tz), tz, rng.range(0.85, 1.35)); } }
  }

  // people stroll along the paved strips; short paths lead across the grass between them, where no tree is in the way
  for (const s of [-1, 1]) {
    const line = (d, w) => { const p = []; for (let z = 1500; z >= -2000; z -= 20) p.push([X(s, d, z), 0.35, z]); walk(city, p, w, 'quay'); }; line(2.5, 0.7); line(11.25, 2.2); line(21.2, 1.6);
    const own = city.trees.filter(t => t[0] * s > f(t[1]) * s && Math.abs(t[0] - X(s, 11, t[1])) < 11);
    for (let z0 = 1420; z0 > -1900; z0 -= 76) for (let i = 0; i < 9; i++) { const z = z0 + (i & 1 ? 1 : -1) * ((i + 1) >> 1) * 4, P = d => [X(s, d, z), 0.35, z]; if (own.some(t => Math.abs(t[1] - z) < 3.2)) continue; for (const [a, b] of [[3.3, 8.7], [13.8, 19.2]]) { const q = orient([[X(s, a, z - 1.3), z - 1.3], [X(s, b, z - 1.3), z - 1.3], [X(s, b, z + 1.3), z + 1.3], [X(s, a, z + 1.3), z + 1.3]]); G.at(...q[0]).cap(q, 0.45, mWalk); } walk(city, [P(2), P(12), P(21.8)], 0.7, 'link'); break; }
  }

  // streets
  // streets rarely meet square here, so each one begins on the line between the two pavement corners beside it: t metres from the meeting point, k metres further out for every metre to the right
  const start = (s, j, k, dj, dk, w, wx) => {
    const n = node(s, j, k), u = unit(n, node(s, j + dj, k + dk)), v = [-1, 1].map(q => { const J = j + (dj ? 0 : q), K = k + (dj ? q : 0); return J < 0 || J >= cols[s].length || K < 0 || K >= rows.length ? null : unit(n, node(s, J, K)); }); v.forEach((e, i) => { if (!e) v[i] = v[1 - i].map(c => -c); });
    let L = wx, R = wx; for (const e of v) { const x = u[0] * e[1] - u[1] * e[0], d = (wx + w * (u[0] * e[0] + u[1] * e[1])) / Math.max(0.35, Math.abs(x)); if (x > 0) R = d; else L = d; } return { t: (L + R) / 2, k: (R - L) / (2 * w) };
  };
  const seg = (a, b, w, kind, detail, A, E) => {
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]); if (l < 8) return; const P = t => [lerp(a[0], b[0], t), 0.06, lerp(a[1], b[1], t)], m = M(LAYER.ASPHALT, TINT.asphalt, Math.round(w / 2), kind, 0, 222); G.at((a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
    if (detail && l > 22) { const u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l], g = G.b, h = w / 2, D = [[A.t - A.w, A.k], [A.t - A.w + 5.7, A.k], [l - E.t + E.w - 5.7, -E.k], [l - E.t + E.w, -E.k]]; for (let i = 0; i < 3; i++) { const i0 = g.n; for (const [d, k] of [D[i], D[i + 1]]) for (const x of [-h, h]) { const y = d + k * x; g.v(a[0] + u[0] * y - u[1] * x, 0.06, a[1] + u[1] * y + u[0] * x, 0, 1, 0, x, y, i === 1 ? m : { ...m, k: 9 }); } g.t(i0, i0 + 1, i0 + 2); g.t(i0 + 1, i0 + 3, i0 + 2); } } else G.ribbon(new Path([P(0), P(1)]), w, 0, m);
  };
  const trim = (a, b, ta, tb) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]), ux = (b[0] - a[0]) / l, uz = (b[1] - a[1]) / l; return [[a[0] + ux * ta, a[1] + uz * ta], [b[0] - ux * tb, b[1] - uz * tb]]; };
  const lineTrees = (a, b, off, gap, p = 1) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]), ux = (b[0] - a[0]) / l, uz = (b[1] - a[1]) / l; for (let D = 6; D < l - 5; D += gap) { const n = city.trees.length; for (const o of [-1, 1]) if (rng.chance(p)) { const d = off ? D : clamp(D, 9.6, Math.max(9.6, l - 9.6)), x = a[0] + ux * d - uz * off * o, z = a[1] + uz * d + ux * off * o; if (hway.dist(x, z) > 17 && rail.dist(x, z) > 9) tree(x, z, rng.range(0.6, 0.95)); } if (!off) city.trees.length = Math.min(city.trees.length, n + 1); } };   // in the middle both sides are the same spot
  const list = (a, b, A, E, w, av, d) => { if (radius(a[0], a[1]) > 2650 || radius(b[0], b[1]) > 2650) return; const l = Math.hypot(b[0] - a[0], b[1] - a[1]) - A.w - E.w, z = ({ t, k }) => d < 1500 && l >= 8 ? { t, k, z0: t + 1.2, z1: t + 5 } : { t, k }; if (l > 4) street(city, [[a[0], 0.06, a[1]], [b[0], 0.06, b[1]]], w, { av, a: z(A), b: z(E), u0: -A.w }); };
  // both ends of a street: near the middle of town as they are, further out simply square
  const both = (s, j, k, dj, dk, w, w0, w1, d) => { const L = Math.hypot(...[0, 1].map(i => node(s, j + dj, k + dk)[i] - node(s, j, k)[i])), fit = (e, wx) => { if (d >= 1500 || L - w0 - w1 < 22) return { t: wx, k: 0, w: wx }; const m = Math.max(0, (L / 2 - 9.5 - e.t) / w); return { t: e.t, k: clamp(e.k, -m, m), w: wx }; }, A = fit(start(s, j, k, dj, dk, w, w0), w0), E = fit(start(s, j + dj, k + dk, -dj, -dk, w, w1), w1); return [A, { ...E, k: -E.k }]; };
  for (const s of [-1, 1]) {
    const jw = j => colAv[s][j] ? 13 : j === 0 ? 7.5 : 6.5, kw = k => rowAv[k] ? 13 : 6.5;
    for (let j = 0; j < cols[s].length; j++) {
      for (let k = 0; k < rows.length - 1; k++) { const a = node(s, j, k), b = node(s, j, k + 1); const r = region[key(s, j, k)], open = !(j > 0 && r && r === region[key(s, j - 1, k)]); if (!open) continue;
        const [p, q] = trim(a, b, kw(k), kw(k + 1)), d = radius(a[0], a[1]), [A, E] = both(s, j, k, 0, 1, jw(j), kw(k), kw(k + 1), d); list(a, b, A, E, jw(j), colAv[s][j], d); if (d < 4200) seg(p, q, jw(j) * 2, colAv[s][j] ? KIND.AVENUE : KIND.STREET, d < 1500, A, E);
        if (d < 1500 && j > 0) lineTrees(p, q, jw(j) + 1.6, colAv[s][j] ? 11 : 15, colAv[s][j] ? 0.85 : 0.42); if (d < 1500 && colAv[s][j]) lineTrees(p, q, 0, 14, 0.4); } }
    for (let k = 0; k < rows.length; k++) for (let j = 0; j < cols[s].length - 1; j++) { const r = region[key(s, j, k)], open = !(k > 0 && r && r === region[key(s, j, k - 1)]); if (!open) continue; const a = node(s, j, k), b = node(s, j + 1, k), d = radius(a[0], a[1]); if (d > 4200) continue; const [p, q] = trim(a, b, jw(j), jw(j + 1)), [A, E] = both(s, j, k, 1, 0, kw(k), jw(j), jw(j + 1), d); list(a, b, A, E, kw(k), rowAv[k], d); seg(p, q, kw(k) * 2, rowAv[k] ? KIND.AVENUE : KIND.STREET, d < 1500, A, E); if (d < 1500) lineTrees(p, q, kw(k) + 1.6, rowAv[k] ? 11 : 15, rowAv[k] ? 0.85 : 0.42); }
  }
  for (const br of bridgeRows) { const a = node(-1, 0, br.k), b = node(1, 0, br.k), mid = []; for (let i = 0; i <= 24; i++) { const t = i / 24; mid.push([lerp(a[0], b[0], t), 0.1 + 8 * Math.sin(Math.PI * t) ** 2, lerp(a[1], b[1], t)]); } br.deck = new Path(mid); street(city, mid, 13, { av: true, deck: 1 }); }

  // blocks
  const done = new Set();
  for (const s of [-1, 1]) for (let j = 0; j < cols[s].length - 1; j++) for (let k = 0; k < rows.length - 1; k++) {
    const id = region[key(s, j, k)]; if (id && done.has(id)) continue; if (id) done.add(id);
    const sp = special.find(r => r.id === id), nk = sp ? sp.nk : id && region[key(s, j, k + 1)] === id ? 2 : 1, nj = sp ? sp.nj : 1;
    const poly = regionPoly(s, j, k, nj, nk); if (poly.length < 3) continue; const c = centroid(poly), d = radius(c[0], c[1]); if (d > 5200) continue;
    B.at(c[0], c[1]); G.at(c[0], c[1]);
    if (d < 3400) { G.walls(poly, 0, 0.4, { ...mWalk, L: LAYER.STONE }); if (nj * nk > 2) poly.convex = false; { const plan = poly.slice(); plan.convex = nj * nk < 2; G.cap(plan, 0.4, mWalk, 0.25); } if (d < 1750) footway(city, poly, 0.4); }
    if (sp) landmark(city, C, sp.type, poly, c); else fillBlock(city, C, poly, c, d);
  }
  infrastructure(city, C);
}

function fillBlock(city, C, poly, c, d) {
  const { rng, dens, blocked } = C, { B, G } = city, D = dens(c[0], c[1]);
  const lod = d < 1750 ? 0 : d < 2800 ? 1 : 2, front = C.front ? C.front(c[0], c[1]) : c[1] > 420 ? 0.72 : 1;
  const inner = inset(poly, lod < 2 ? 3.4 : 1); if (inner.length < 3) return;
  const area = lod === 2 ? 3400 : lod === 1 ? 1700 : D > 0.55 ? rng.range(1100, 2300) : D > 0.28 ? rng.range(620, 1300) : rng.range(420, 900);
  const lots = subdivide(inner, area, rng); rng();     // not used, but all that comes after depends on how many numbers were drawn
  for (let lot of lots) {
    const lc = centroid(lot); B.at(lc[0], lc[1]); G.at(lc[0], lc[1]);
    if (d < 3400 && blocked(lot, 2)) { if (lod === 0) { G.cap(inset(lot, 0.6), 0.5, city.mats.mGrass); const n = rng.int(2, 5); for (let i = 0; i < n; i++) { const o = obb(lot), x = lc[0] + rng.range(-0.4, 0.4) * o.w, z = lc[1] + rng.range(-0.4, 0.4) * o.d; if (insidePoly(lot, x, z) && C.hway.dist(x, z) > 18 && C.rail.dist(x, z) > 10) city.tree(x, z, rng.range(0.7, 1.2)); } } continue; }
    fillLot(city, C, lot, lc, lod, front);
  }
}
function fillLot(city, C, lot, lc, lod, front) {
  const { rng, dens } = C, dl = clamp(dens(lc[0], lc[1]) + rng.range(-0.08, 0.08), 0, 1);
  let h = (13 + 26 * rng() ** 1.4 + 205 * dl ** 1.7 * rng.range(0.32, 1.15)) * front; if (rng.chance(0.045) && dl > 0.12) h *= rng.range(1.35, 1.8); h = Math.min(h, 250);
  if (lod === 0 && rng.chance(0.05)) { pocketGreen(city, C, lot); return; }
  building(city, C, lot, h, dl, lod);
}
function pocketGreen(city, C, lot) { const { rng } = C, q = inset(lot, 1.5); if (q.length < 3) return; city.G.cap(q, 0.5, city.mats.mGrass); const o = obb(q), c = centroid(q), n = Math.round(polyArea(q) / 90); for (let i = 0; i < n; i++) { const x = c[0] + rng.range(-0.5, 0.5) * o.w, z = c[1] + rng.range(-0.5, 0.5) * o.d; if (insidePoly(q, x, z)) city.tree(x, z, rng.range(0.7, 1.35)); } }
