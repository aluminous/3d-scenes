// ───────────────────────── open ground ─────────────────────────
// Two versions of the same relief: a smooth surface for the realistic look, and stacked sheets of card,
// cut along the contour lines, for the paper one. Vertex colour carries [woods, fields, natural shore].
// heights of the fine sheet, 337 points a side: below the streets it lies deeper, and squares that are all street are left out
function landNodes(city) {
  const { land, C } = city, { ground, drop, mend } = land, n0 = 336, mended = (i, j) => mend && i >= 0 && j >= 0 && i < n0 && j < n0 && mend[j * n0 + i], deep = C.R.sink || 2.6;
  const sunk = (i, j, k) => { if (!mended(i, j) && !mended(i - 1, j) && !mended(i, j - 1) && !mended(i - 1, j - 1)) return deep; let s = 0; for (const o of [1, -1, 337, -337]) if (drop[k + o] === 1) s = Math.max(s, Math.abs(ground.a[k + o] - ground.a[k]) / 16); return Math.min(deep, 0.35 + 5 * s); };
  return { mended, height: (i, j) => { const k = j * 337 + i; return drop[k] === 1 ? ground.a[k] - sunk(i, j, k) : ground.a[k]; }, gone: (i, j) => { const k = j * 337 + i; return drop[k] && drop[k + 1] && drop[k + 337] && drop[k + 338] && !mended(i, j); } };
}
// Roads in their beds: the sheet has a point every 16 m, and the paper one goes up in steps, so on a slope either can rise over a road
// or a path. There the points are lowered until roads, turning places and paths lie free; each look gets its own heights.
function bedRoads(city, net, ways, coarse = 1) {
  const { land } = city; if (!land) return; const { height, gone, mended } = landNodes(city), n = 337, X = land.ground.x0, Z = land.ground.z0, step = (city.C.R.card || 5) * coarse, soft = new Float32Array(n * n), T = [], w = [0, 0, 0], v = [0, 0, 0]; for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) soft[j * n + i] = height(i, j); const card = soft.slice(), was = soft.slice();
  // the drawn triangle below a point: its three corners in v, their weights in w
  const under = (x, z) => { const a = (x - X) / 16, b = (z - Z) / 16, i = Math.floor(a), j = Math.floor(b); if (!(i > 0 && j > 0 && i < n - 2 && j < n - 2) || gone(i, j)) return 0; const p = a - i, q = b - j, k = j * n + i; if ((i + j) & 1) { v[0] = k; v[2] = k + n + 1; if (p >= q) { v[1] = k + 1; w[0] = 1 - p; w[1] = p - q; w[2] = q; } else { v[1] = k + n; w[0] = 1 - q; w[1] = q - p; w[2] = p; } } else if (p + q <= 1) { v[0] = k; v[1] = k + 1; v[2] = k + n; w[0] = 1 - p - q; w[1] = p; w[2] = q; } else { v[0] = k + 1; v[1] = k + n; v[2] = k + n + 1; w[0] = 1 - q; w[1] = 1 - p; w[2] = p + q - 1; } return mended(i, j) ? 2 : 1; }, high = h => w[0] * h[v[0]] + w[1] * h[v[1]] + w[2] * h[v[2]], level = h => Math.floor((h + 0.4 * step) / step);
  const free = (x, y, z, low) => { const s = under(x, z); if (!s) return; const h = high(was), a = y - 0.05, b = s > 1 ? 1e9 : (Math.floor((low - 0.03) / step) + 0.6) * step - 0.02; if (h > a || h > b) T.push([...v, ...w, a, b]); };
  // up to the next spot a road may be `down` lower: a layer that only fits here would show above it there
  const line = (p, q, side, dy, gap) => { const l = Math.hypot(q[0] - p[0], q[2] - p[2]) || 1, m = Math.max(1, Math.ceil(l / gap)), ux = (q[0] - p[0]) / l, uz = (q[2] - p[2]) / l, down = Math.abs(q[1] - p[1]) / m; for (let k = 0; k <= m; k++) { const t = k / m, x = lerp(p[0], q[0], t), y = lerp(p[1], q[1], t) + dy, z = lerp(p[2], q[2], t); for (const o of side) free(x - uz * o, y, z + ux * o, y - down); }
    const r = side[side.length - 1], ex = q[0] - p[0], ez = q[2] - p[2], lo = (a, b, o) => Math.ceil((Math.min(a, b) - r - o) / 16), hi = (a, b, o) => Math.floor((Math.max(a, b) + r - o) / 16);   // and where the sheet has a point below it
    for (let j = lo(p[2], q[2], Z); j <= hi(p[2], q[2], Z); j++) for (let i = lo(p[0], q[0], X); i <= hi(p[0], q[0], X); i++) { const x = X + i * 16, z = Z + j * 16, t = clamp(((x - p[0]) * ex + (z - p[2]) * ez) / (ex * ex + ez * ez || 1), 0, 1); if (Math.hypot(x - p[0] - ex * t, z - p[2] - ez * t) <= r) { const y = lerp(p[1], q[1], t) + dy; free(x, y, z, y - down); } } };
  for (const s of city.streets || []) for (let i = 1; i < s.p.length; i++) line(s.p[i - 1], s.p[i], [-s.w - 0.8, -s.w / 2, 0, s.w / 2, s.w + 0.8], 0, 4);
  { const P = net.pts; for (let t = 0; t < net.n; t++) if (!net.wrap[t]) for (let i = 0; i < net.m[t]; i++) { const a = (net.p0[t] + i) * 6; line([P[a], P[a + 1], P[a + 2]], [P[a + 6], P[a + 7], P[a + 8]], [-1, 1], 0, 3); } }
  for (const c of city.circles || []) for (let i = 0; i < 16; i++) for (const k of [0.4, 0.8, 1.08]) free(c[0] + Math.cos(i / 16 * TAU) * c[3] * k, c[1], c[2] + Math.sin(i / 16 * TAU) * c[3] * k, c[1]);
  for (const [path, side] of [[city.C.R.road, [-13.4, -9, -4.5, 0, 4.5, 9, 13.4]], [city.C.R.track, [-5.9, -3, 0, 3, 5.9]]]) if (path) for (let i = 1; i < path.p.length; i++) if (!(city.bores || []).some(b => b[0] === path && i > b[1] && i <= b[2])) line(path.p[i - 1], path.p[i], side, 0, 4);
  for (const s of ways.W) for (let i = 1; i < s.p.length; i++) line(s.p[i - 1], s.p[i], [-s.w - 0.2, 0, s.w + 0.2], 0.02, 3);
  if (!T.length) return; for (const [h, e] of [[soft, 6], [card, 7]]) for (let pass = 0; pass < 14; pass++) { let left = 0; for (const t of T) { const d = t[3] * h[t[0]] + t[4] * h[t[1]] + t[5] * h[t[2]] - t[e]; if (d <= 0.004) continue; left++; const k = pass > 11 ? 0 : d / (t[3] * t[3] + t[4] * t[4] + t[5] * t[5]); for (let i = 0; i < 3; i++) h[t[i]] -= k ? k * t[3 + i] : d; } if (!left) break; }
  land.bed = { soft, card };
  // trees there go down with the ground; those left standing above a lowered step are dropped
  city.trees = city.trees.filter(t => { const s = t[5] === undefined ? 0 : under(t[0], t[1]); if (!s) return true; const h = high(was); if (Math.abs(t[5] - h) > 1.6) return true; if (s === 1 && level(high(card)) !== level(h)) return !(t.gone = true); t[5] -= h - high(soft); return true; });
}
// the relief of a place, in both looks
function landMeshes(city, coarse = 1) {
  const { C, land, sea } = city, { R, D, T } = C, { ground, E, bed } = land, { mended, height, gone } = landNodes(city), soft = new Buf(1 << 15), cards = new Builder(1344), step0 = (R.card || 5) * coarse, b8 = v => Math.round(clamp(v, 0, 1) * 255); let card = cards.b;
  const info = (x, z, h, sl) => { const d = D.at(x, z); return [b8(R.wood ? R.wood(x, z, h, sl, d) * (R.woodTone ?? 1) : 0), b8(R.field ? R.field(x, z, h, sl, d) : 0), b8(T.near(x, z) === 0 ? 0 : 1 - smooth(60, 160, d))]; };
  // one square ring of cells; H(i, j) is the height at a node, or null where there is nothing to draw
  function sheet(x0, z0, cell, n, H, hole, step, skirt, plain, steps) {
    const h = new Float32Array((n + 1) * (n + 1)), hc = steps ? Float32Array.from(h, (_, k) => steps(k % (n + 1), Math.floor(k / (n + 1)))) : h, id = new Int32Array((n + 1) * (n + 1)).fill(-1), K = (i, j) => j * (n + 1) + i; for (let j = 0; j <= n; j++) for (let i = 0; i <= n; i++) h[K(i, j)] = H(i, j);
    const slope = (i, j) => { const a = h[K(Math.min(n, i + 1), j)] - h[K(Math.max(0, i - 1), j)], b = h[K(i, Math.min(n, j + 1))] - h[K(i, Math.max(0, j - 1))]; return [a / (cell * (Math.min(n, i + 1) - Math.max(0, i - 1))), b / (cell * (Math.min(n, j + 1) - Math.max(0, j - 1)))]; };
    const cols = new Array((n + 1) * (n + 1)), col = (i, j) => { const k = K(i, j); if (!cols[k]) { const s = slope(i, j); cols[k] = info(x0 + i * cell, z0 + j * cell, h[k], Math.hypot(...s)); } return cols[k]; };
    const vert = (i, j) => { const k = K(i, j); if (id[k] < 0) { const s = slope(i, j), l = Math.hypot(s[0], 1, s[1]); id[k] = soft.v(x0 + i * cell, h[k], z0 + j * cell, -s[0] / l, 1 / l, -s[1] / l, 0, 0, { L: 255, k: KIND.LAND, tint: col(i, j), tone: 240 }); } return id[k]; };
    const flatPoly = (P, y, c) => { const m = { L: 255, k: KIND.CARD, tint: c, tone: 244 }, i0 = card.n; for (const q of P) card.v(q[0], y, q[1], 0, 1, 0, 0, 0, m); for (let i = 1; i < P.length - 1; i++) card.t(i0, i0 + i + 1, i0 + i); };
    const wall = (a, b, y0, y1, nx, nz, c) => { const m = { L: 255, k: KIND.CARD, tint: c, tone: 250 }; if ((b[1] - a[1]) * nx - (b[0] - a[0]) * nz > 0) { const t = a; a = b; b = t; } const i0 = card.v(a[0], y0, a[1], nx, 0, nz, 0, 0, m); card.v(b[0], y0, b[1], nx, 0, nz, 1, 0, m); card.v(b[0], y1, b[1], nx, 0, nz, 1, 1, m); card.v(a[0], y1, a[1], nx, 0, nz, 0, 1, m); card.t(i0, i0 + 1, i0 + 2); card.t(i0, i0 + 2, i0 + 3); };
    const leaf = (P, c) => { const m = { L: 255, k: KIND.CARD, tint: c, tone: 244 }, i0 = card.n; for (const q of P) card.v(q[0], q[2], q[1], 0, 1, 0, 0, 0, m); card.t(i0, i0 + 2, i0 + 1); };   // a patch between streets stays one smooth sheet
    // slice one triangle along the contour lines
    const slice = (p, c) => {
      const lo = Math.min(p[0][2], p[1][2], p[2][2]), hi = Math.max(p[0][2], p[1][2], p[2][2]), o = 0.4 * step, k0 = Math.floor((lo + o) / step), k1 = Math.floor((hi + o) / step); if (k1 - k0 > 60) return;
      if (k0 === k1) { flatPoly(p, k0 * step, c); return; }
      const e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]], e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]], det = e1[0] * e2[1] - e1[1] * e2[0] || 1; let gx = (e1[2] * e2[1] - e1[1] * e2[2]) / det, gz = (e1[0] * e2[2] - e1[2] * e2[0]) / det; const gl = Math.hypot(gx, gz) || 1; gx /= gl; gz /= gl;
      const cut = (P, H0, up) => { const r = []; for (let i = 0; i < P.length; i++) { const a = P[i], b = P[(i + 1) % P.length], da = (a[2] - H0) * up, db = (b[2] - H0) * up; if (da >= 0) r.push(a); if ((da > 0 && db < 0) || (da < 0 && db > 0)) { const t = da / (da - db); r.push([lerp(a[0], b[0], t), lerp(a[1], b[1], t), H0]); } } return r; };
      for (let k = k0; k <= k1; k++) { let P = p; if (k > k0) P = cut(P, k * step - o, 1); if (k < k1) P = cut(P, (k + 1) * step - o, -1); if (P.length > 2) flatPoly(P, k * step, c); if (k > k0) { const s = P.filter(q => Math.abs(q[2] - (k * step - o)) < 1e-4); if (s.length > 1) wall(s[0], s[1], (k - 1) * step, k * step, -gx, -gz, c); } }
    };
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
      if (hole && hole(i, j)) continue; const ks = [K(i, j), K(i + 1, j), K(i + 1, j + 1), K(i, j + 1)], hh = ks.map(k => h[k]); if (Math.max(...hh) < sea - 0.8) continue; const a = vert(i, j), b = vert(i + 1, j), c = vert(i + 1, j + 1), d = vert(i, j + 1), odd = (i + j) & 1; if (odd) { soft.t(a, c, b); soft.t(a, d, c); } else { soft.t(a, d, b); soft.t(b, d, c); }
      const x = x0 + i * cell, z = z0 + j * cell; card = cards.at(x, z).b; const flat = plain?.(i, j), hs = flat ? hh : ks.map(k => hc[k]), p = [[x, z, hs[0]], [x + cell, z, hs[1]], [x + cell, z + cell, hs[2]], [x, z + cell, hs[3]]], cc = col(i, j), cutUp = flat ? leaf : slice; if (odd) { cutUp([p[0], p[1], p[2]], cc); cutUp([p[0], p[2], p[3]], cc); } else { cutUp([p[0], p[1], p[3]], cc); cutUp([p[1], p[2], p[3]], cc); }
      if (skirt) for (const [q, w, nx, nz] of [[0, 1, 0, -1], [1, 2, 1, 0], [2, 3, 0, 1], [3, 0, -1, 0]]) if (skirt(i, j, nx, nz)) { const y = Math.min(p[q][2], p[w][2]); wall(p[q], p[w], y - 30, y - step * 0.5, nx, nz, cc); }
    }
  }
  const n0 = 336;
  // the border of the fine sheet follows the straight edges of the coarse one
  const edge = (i, j, c, f) => { const t = i % c, u = j % c; return t ? lerp(f(i - t, j), f(i - t + c, j), t / c) : u ? lerp(f(i, j - u), f(i, j - u + c), u / c) : f(i, j); };
  const fine = h => (i, j) => i === 0 || j === 0 || i === n0 || j === n0 ? edge(i, j, 4, (a, b) => E(ground.x0 + a * 16, ground.z0 + b * 16)) : h ? h[j * 337 + i] : height(i, j); sheet(ground.x0, ground.z0, 16, n0, fine(bed?.soft), gone, step0, null, mended, bed && fine(bed.card));
  const X1 = -5376, Z1 = -400 - 5376, E1 = (i, j) => E(X1 + i * 64, Z1 + j * 64); sheet(X1, Z1, 64, 168, (i, j) => i === 0 || j === 0 || i === 168 || j === 168 ? edge(i, j, 4, E1) : E1(i, j), (i, j) => i >= 42 && i < 126 && j >= 42 && j < 126, step0 * (R.cardFar || 2), (i, j, nx, nz) => (nx && (i + (nx > 0 ? 1 : 0) === 42 || i + (nx > 0 ? 1 : 0) === 126) && j >= 42 && j < 126) || (nz && (j + (nz > 0 ? 1 : 0) === 42 || j + (nz > 0 ? 1 : 0) === 126) && i >= 42 && i < 126));
  const X2 = -10752, Z2 = -400 - 10752; sheet(X2, Z2, 256, 84, (i, j) => E(X2 + i * 256, Z2 + j * 256), (i, j) => i >= 21 && i < 63 && j >= 21 && j < 63, step0 * (R.cardFar || 2) * 2, null);
  return { soft, cards };
}
// distance to the shore, for the water and beach shaders
function shoreTexture(city) {
  const { D, T } = city.shore, n = D.nx, d = new Uint16Array(n * n * 2), H = THREE.DataUtils.toHalfFloat; let w = Float32Array.from(T.a, v => v ? 1 : 0); for (let p = 0; p < 4; p++) { const o = new Float32Array(n * n); for (let j = 0, k = 0; j < n; j++) for (let i = 0; i < n; i++, k++) o[k] = (w[k] * 2 + w[j * n + Math.max(0, i - 1)] + w[j * n + Math.min(n - 1, i + 1)] + w[Math.max(0, j - 1) * n + i] + w[Math.min(n - 1, j + 1) * n + i]) / 6; w = o; } for (let i = 0; i < n * n; i++) { d[i * 2] = H(D.a[i] / 330); d[i * 2 + 1] = H(w[i]); }
  const t = new THREE.DataTexture(d, n, n, THREE.RGFormat, THREE.HalfFloatType); t.minFilter = t.magFilter = THREE.LinearFilter; t.needsUpdate = true; return t;
}
