// ───────────────────────── city layout ─────────────────────────
// A curvilinear street grid follows the river: "columns" run along the banks, "rows" cross them.
const PAL = {
  stone: [[214, 203, 184], [200, 188, 168], [222, 214, 200], [190, 180, 165], [208, 196, 172]],
  concrete: [[196, 194, 188], [178, 178, 176], [212, 210, 204], [165, 166, 168]],
  brick: [[158, 88, 66], [142, 74, 58], [172, 104, 76], [126, 72, 60], [186, 128, 98]],
  stucco: [[232, 214, 178], [226, 190, 150], [214, 168, 134], [238, 226, 204], [204, 188, 170], [220, 178, 158], [198, 206, 200]],
  glass: [[150, 186, 206], [130, 170, 186], [168, 188, 196], [120, 156, 190], [146, 188, 180]],
  bronze: [[176, 146, 112], [96, 104, 116], [120, 116, 112], [80, 96, 110]],
  white: [[236, 235, 230], [226, 226, 224], [240, 236, 226]],
  roof: [[168, 166, 160], [146, 146, 144], [186, 182, 172], [120, 122, 124], [198, 196, 190], [156, 140, 126]],
  tiles: [[176, 92, 62], [160, 80, 56], [188, 108, 74], [142, 78, 60], [120, 92, 80]],
  copper: [[104, 138, 126], [118, 146, 132], [96, 104, 110], [78, 82, 88], [88, 92, 96]]
};
const M = (L, tint, seed = 0, k = 0, f = 0, tone = 240) => ({ L, tint, seed, k, f, tone });
const NOTEX = (tint, k = 0, f = 0, tone = 240, seed = 0) => ({ L: LAYER.NONE, tint, k, f, tone, seed });
// Every stretch of road that is drawn is listed as well; the traffic network is made from this list.
// p: centre line on the road surface, w: half width, av: avenue with three lanes each way, one / off: one-way lane and where it runs,
// a, b: what is painted at each end, measured from that end: t kerb line of the crossing street, k its skew, z0..z1 zebra crossing
const street = (city, p, w, o = {}) => { (city.streets ||= []).push({ p, w, ...o }); };
// Lines that people walk along: p on the surface, w how far they spread to either side; closed round a block, open along quays, paths and bridges
const walk = (city, p, w, kind, o = {}) => { (city.walks ||= []).push({ p, w, kind, ...o }); };
function footway(city, poly, y, off = 2.65, w = 0.5) { const p = grow(tidy(poly, 1.5), -off); if (p.length > 2 && polyArea(p) > 80) walk(city, p.map(q => [q[0], typeof y === 'number' ? y : y(q[0], q[1]), q[1]]), w, off < 0 ? 'lane' : 'block', { closed: 1 }); }
// is a spot on one of the listed lines (streets, or lines that people walk along) with up to 8 m to spare, and does that line run below `top`?
function onLines(city, what) {
  const L = city[what] || [], memo = (city.lineTests ||= {}), old = memo[what]; if (old && old.n === L.length) return old.f; const K = 32, H = new Map(), none = [];
  for (const s of L) for (let i = 1; i < s.p.length + (s.closed ? 1 : 0); i++) { const a = s.p[i - 1], b = s.p[i % s.p.length], e = s.w + 8; for (let u = Math.floor((Math.min(a[0], b[0]) - e) / K); u <= Math.floor((Math.max(a[0], b[0]) + e) / K); u++) for (let v = Math.floor((Math.min(a[2], b[2]) - e) / K); v <= Math.floor((Math.max(a[2], b[2]) + e) / K); v++) { const k = u * 8192 + v, l = H.get(k); if (l) l.push([a, b, s.w]); else H.set(k, [[a, b, s.w]]); } }
  const f = (x, z, m = 0, top = 1e9) => { for (const [a, b, w] of H.get(Math.floor(x / K) * 8192 + Math.floor(z / K)) || none) { const ex = b[0] - a[0], ez = b[2] - a[2], t = clamp(((x - a[0]) * ex + (z - a[2]) * ez) / (ex * ex + ez * ez || 1), 0, 1); if (Math.hypot(x - a[0] - ex * t, z - a[2] - ez * t) < w + m && lerp(a[1], b[1], t) < top) return true; } return false; };
  memo[what] = { n: L.length, f }; return f;
}
// runs a piece of the generator without keeping anything it makes: the random numbers move on as before, so all that follows stays where it was
function unseen(city, fn) {
  const { B, G } = city, had = ['trees', 'heightPolys', 'ponds', 'lakes', 'walks', 'lots', 'streets', 'moored'].map(k => [k, city[k] ? city[k].length : -1]); city.B = new Builder(640); city.G = new Builder(1280); fn(); city.B = B; city.G = G; for (const [k, n] of had) if (n >= 0) city[k].length = n; else delete city[k];
}
// a round place to turn at the end of a road; the network leads traffic round it
function turnCircle(city, x, y, z, R, m) { const { G, mats } = city; G.at(x, z); G.cap(ngon(x, z, R + 0.6, R + 0.6, 40), y - 0.03, { ...mats.mWalk, L: LAYER.STONE, tone: 250 }); G.cap(ngon(x, z, R, R, 40), y + 0.012, m); (city.circles ||= []).push([x, y, z, R]); }
// nothing that grows stands in a lane or a turning place, or reaches up through the deck of an expressway or a railway
function pruneTrees(city, net) {
  const u2 = (t, c) => ((t[0] - c.x) * c.o[1] - (t[1] - c.z) * c.o[0]) / (c.d[0] * c.o[1] - c.d[1] * c.o[0]);
  const K = 6, H = new Map(), key = (x, z) => Math.floor(x / K) * 8192 + Math.floor(z / K), put = (x, y, z) => { const q = key(x, z), v = H.get(q); if (v) v.push(x, y, z); else H.set(q, [x, y, z]); }; for (let t = 0; t < net.n; t++) for (let i = 0; i < net.m[t]; i++) { const a = (net.p0[t] + i) * 6, P = net.pts, l = Math.hypot(P[a + 6] - P[a], P[a + 8] - P[a + 2]), n = Math.max(1, Math.ceil(l / 2)); for (let k = 0; k < n; k++) { const f = k / n, x = lerp(P[a], P[a + 6], f), z = lerp(P[a + 2], P[a + 8], f); put(x, lerp(P[a + 1], P[a + 7], f), z); } }
  for (const e of net.edges) if (e.av) { const m = medianOf(net, e), bare = (a, b) => { const n = Math.ceil((b - a) / 1.5); for (let i = 0; i <= n; i++) put(...net.spot(e, n ? lerp(a, b, i / n) : a)); }; if (!m) bare(0, e.len); else { bare(0, Math.max(0, m[0] - 1.7)); bare(Math.min(e.len, m[1] + 1.7), e.len); } }
  const lines = [[city.R?.road || city.hway, 13.4, 2.8], [city.R?.track || city.rail, 5.8, 2.2]].filter(l => l[0]).map(([p, w, d]) => [shelf(p, 30), w, d]);
  const stays = t => { const y = t[5] ?? 0.3; for (let i = -1; i < 2; i++) for (let j = -1; j < 2; j++) { const L = H.get(key(t[0] + i * K, t[1] + j * K)); if (L) for (let k = 0; k < L.length; k += 3) if (Math.abs(L[k + 1] - y) < 4 && (L[k] - t[0]) ** 2 + (L[k + 2] - t[1]) ** 2 < 2.9) return false; }
    for (const c of city.circles || []) if (Math.hypot(c[0] - t[0], c[2] - t[1]) < c[3] + 1.2 && Math.abs(c[1] - y) < 5) return false; for (const p of city.lakes || []) if (Math.abs(p.y - y) < 3 && insideAny(p, t[0], t[1])) return false; if (city.wetAt?.(t[0], y + 0.3, t[1])) return false;
    for (const [at, w, d] of lines) { const r = at(t[0], t[1]); if (r && r[0] < w && y < r[1] && y + 9.2 * t[2] > r[1] - d) return false; } return true; };
  city.trees = city.trees.filter(t => stays(t) || !(t.gone = true));   // the crowns of those marked as gone hide nothing any more
  // nothing grows where a crossing begins: such a tree moves along the street, or goes if there is no room
  const Z = 24, zones = new Map(), cell = (x, z) => Math.floor(x / Z) * 8192 + Math.floor(z / Z), add = (m, k, v) => { const l = m.get(k); if (l) l.push(v); else m.set(k, [v]); }; for (const z of net.zebras) { const R = z.half + z.deep + 3; for (let i = Math.floor((z.x - R) / Z); i <= Math.floor((z.x + R) / Z); i++) for (let j = Math.floor((z.z - R) / Z); j <= Math.floor((z.z + R) / Z); j++) add(zones, i * 8192 + j, z); }
  const spot = (x, y, z) => { for (const c of zones.get(cell(x, z)) || []) { if (Math.abs(c.y - y) > 3) continue; const u = x - c.x, v = z - c.z, q = c.d[0] * c.o[1] - c.d[1] * c.o[0], a = (c.d[0] * v - c.d[1] * u) / q; if (Math.abs((u * c.o[1] - v * c.o[0]) / q) < c.half + 2.4 && Math.abs(a) < c.deep + 0.35) return [c, a]; } return null; };
  const wood = new Map(), drop = new Set(); for (const t of city.trees) add(wood, cell(t[0], t[1]), t); for (const t of city.trees) { const y = t[5] ?? 0.3, h = spot(t[0], y, t[1]); if (!h) continue; const [c, a] = h, m = c.deep + 2.6 - a, x = t[0] + c.o[0] * m, z = t[1] + c.o[1] * m; let ok = Math.abs(u2(t, c)) > c.half && !spot(x, y, z); for (let i = -1; i < 2 && ok; i++) for (let j = -1; j < 2; j++) for (const o of wood.get(cell(x + i * Z, z + j * Z)) || []) if (o !== t && !drop.has(o) && Math.hypot(o[0] - x, o[1] - z) < 5.5) ok = false; if (ok) { t[0] = x; t[1] = z; } else { drop.add(t); t.gone = true; } }
  if (drop.size) city.trees = city.trees.filter(t => !drop.has(t));
}
// what is left of a flat convex piece where roads (centre line a→b, half width w) come down on it, and the same for a line
const nearRoad = (p, { a, b, w }) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l], x = p[0] - a[0], z = p[1] - a[1], q = x * u[0] + z * u[1]; return q > -30 && q < l + 30 ? u[0] * z - u[1] * x : 1e9; };
const beside = (p, roads) => { let L = [p]; for (const r of roads) L = L.flatMap(q => { const d = q.map(v => nearRoad(v, r)); if (d.some(v => v > 1e8) || Math.min(...d) > r.w || Math.max(...d) < -r.w) return [q]; const l = Math.hypot(r.b[0] - r.a[0], r.b[1] - r.a[1]), n = [-(r.b[1] - r.a[1]) / l, (r.b[0] - r.a[0]) / l]; return [1, -1].map(k => clipHalf(q, r.a[0] + n[0] * r.w * k, r.a[1] + n[1] * r.w * k, -n[0] * k, -n[1] * k)).filter(v => v.length > 2 && Math.abs(polyArea(v)) > 0.2); }); return L; };
const parted = (a, b, roads) => { const t = [0, 1]; for (const r of roads) { const x = nearRoad(a, r), y = nearRoad(b, r); if (x > 1e8 || y > 1e8 || Math.abs(x - y) < 1e-6) continue; for (const w of [-r.w, r.w]) { const k = (w - x) / (y - x); if (k > 0.001 && k < 0.999) t.push(k); } } t.sort((p, q) => p - q); return t.slice(1).map((v, i) => { const m = (v + t[i]) / 2, c = [lerp(a[0], b[0], m), lerp(a[1], b[1], m)]; return [t[i], v, roads.some(r => Math.abs(nearRoad(c, r)) < r.w)]; }); };
// the next listed street seen from a point in one direction: how far, how high, and how wide it is
function streetAhead(city, p, o, max) { let best = null; for (const s of city.streets || []) for (let i = 1; i < s.p.length; i++) { const a = s.p[i - 1], b = s.p[i], ex = b[0] - a[0], ez = b[2] - a[2], q = o[0] * ez - o[1] * ex; if (Math.abs(q) < 1e-6) continue; const dx = a[0] - p[0], dz = a[2] - p[1], t = (dx * ez - dz * ex) / q, u = (dx * o[1] - dz * o[0]) / q; if (t > 0 && t < (best ? best.t : max) && u >= 0 && u <= 1) best = { t, y: lerp(a[1], b[1], u), w: s.w }; } return best; }

function buildCity(seed, Q) {
  const rng = makeRng(seed), B = new Builder(640), G = new Builder(1280);   // buildings / ground surfaces
  const city = { seed, B, G, trees: [], roads: [], boats: [], views: {}, lamps: [], heightPolys: [], wheel: null };

  // ── river: a sum of sines, so it can be smoothed in closed form for streets further from the bank
  const ph = rng() * TAU, ph2 = rng() * TAU;
  const W = seed === DEFAULT_SEED ? [[232, TAU / 2350, 2.55], [40, TAU / 1050, 1.1]] : [[rng.range(150, 250), TAU / rng.range(2200, 2900), ph], [rng.range(20, 42), TAU / rng.range(1000, 1300), ph2]];
  const raw = (z, s) => { let v = 0; for (const [A, k, p] of W) v += A * Math.exp(-k * k * s * s / 2) * Math.sin(k * z + p); return v; };
  const f0 = raw(0, 0), f = (z, s = 0) => raw(z, s) - f0;
  const df = (z, s = 0) => { let v = 0; for (const [A, k, p] of W) v += A * k * Math.exp(-k * k * s * s / 2) * Math.cos(k * z + p); return v; };
  const hw = z => 66 + 13 * Math.sin(z * 0.0031 + ph) + 40 * smooth(-1700, -4200, z);
  const X = (s, d, z) => f(z, d * 0.55) + s * (hw(z) + d) * Math.sqrt(1 + df(z, 40 + d * 0.8) ** 2);
  city.river = { f, df, hw, X };

  // ── density: where the skyline rises
  const J = k => (seed === DEFAULT_SEED ? 0 : rng.range(-k, k));
  const peaks = [[560 + J(120), -560 + J(160), 330, 1], [-640 + J(120), -1050 + J(200), 330, 0.85], [1350 + J(200), -1750 + J(200), 430, 0.9], [-1900 + J(300), -2100 + J(300), 520, 0.75], [-900 + J(200), 330 + J(100), 200, 0.42], [900, -3400, 700, 0.7]];
  const dens = (x, z) => { let m = 0; for (const [px, pz, r, h] of peaks) m = Math.max(m, h * Math.exp(-((x - px) ** 2 + (z - pz) ** 2) / (2 * r * r))); return clamp(m * 0.95 + (noise2(x / 260 + seed, z / 260) - 0.45) * 0.28, 0, 1); };

  // ── grid lines
  const cols = {}, colAv = {};
  for (const s of [-1, 1]) { const c = [31], a = [false]; let d = 31, i = 1; while (d < 4700) { d += rng.range(78, 122) * (d > 1500 ? 1.7 : 1); c.push(d); a.push(i % 4 === 2); i++; } cols[s] = c; colAv[s] = a; }
  const rows = [], rowAv = []; { let z = 1950, i = 0; while (z > -5200) { rows.push(z); rowAv.push(i % 6 === 3); z -= rng.range(72, 112) * (z < -2300 || z > 1500 ? 1.7 : 1); i++; } }
  const nearestRow = z => rows.reduce((b, v, i) => Math.abs(v - z) < Math.abs(rows[b] - z) ? i : b, 0);
  const cache = new Map();
  const node = (s, j, k) => { const key = s * (j * 1000 + k + 1); let p = cache.get(key); if (!p) { const d = cols[s][j], z = rows[k] - s * df(rows[k], 130) * 190 * (1 - Math.exp(-d / 190)); cache.set(key, p = [X(s, d, z), z]); } return p; };
  const radius = (x, z) => Math.hypot(x, (z + 250) * 0.92);

  // ── elevated lines
  const bank = (s, d, z) => X(s, d, z);
  const hwPts = [[-6000, 1500], [-3200, 1080], [-1500, 720], [-760, 500], [-380, 300], [f(120) - 70, 120], [f(-30) + 95, -40], [bank(1, 78, -240), -240], [bank(1, 74, -480), -480], [bank(1, 74, -760), -760], [bank(1, 80, -1060), -1060], [f(-1330) + 70, -1330], [f(-1560) - 100, -1520], [bank(-1, 150, -1840), -1840], [-1000, -2500], [-1700, -3400], [-2600, -5600]];
  const hway = new Path(hwPts.map(([x, z]) => [x, 21 + 3 * Math.sin(z / 300), z]), false, 14);
  const railPts = []; for (let i = 0; i < 18; i++) { const a = i / 18 * TAU, r = 1 + 0.1 * Math.sin(2 * a + ph) + 0.07 * Math.sin(3 * a + ph2); railPts.push([f(-230) + Math.cos(a) * 830 * r, 12.5, -300 + Math.sin(a) * 700 * r]); }
  const rail = new Path(railPts, true, 12);
  city.rail = rail; city.hway = hway;
  const blocked = (p, m = 0) => { const c = centroid(p); for (const [path, w] of [[hway, 17], [rail, 10]]) { if (path.dist(c[0], c[1]) < w + m + 60) for (let i = 0; i < p.length; i++) { const a = p[i], b = p[(i + 1) % p.length]; for (const t of [0, 0.33, 0.66]) if (path.dist(lerp(a[0], b[0], t), lerp(a[1], b[1], t)) < w + m) return true; if (path.dist(c[0], c[1]) < w + m) return true; } } return false; };
  const crossed = p => [[hway, 17], [rail, 10]].some(([path, w]) => { const q = grow(p, w); return path.p.some(a => insideAny(q, a[0], a[2])); });   // for a block of any size; a line can slip through between the few spots that blocked looks at

  // ── reserve merged cells for landmarks and parks
  const region = {}, key = (s, j, k) => s + ',' + j + ',' + k; let nextRegion = 1; const special = [];
  function reserve(type, s, x, z, nj, nk, search = 1) {
    let best = null;
    for (let k = 0; k < rows.length - nk; k++) for (let j = 0; j < cols[s].length - nj; j++) {
      const a = node(s, j, k), b = node(s, j + nj, k + nk), cx = (a[0] + b[0]) / 2, cz = (a[1] + b[1]) / 2, D = Math.hypot(cx - x, cz - z); if (D > 420 * search || (best && D > best.D)) continue;
      let ok = true; for (let q = 0; q < nk && ok; q++) for (let p = 0; p < nj; p++) if (region[key(s, j + p, k + q)]) { ok = false; break; } if (!ok) continue;
      const poly = regionPoly(s, j, k, nj, nk, 0); if (blocked(poly, 2) || (type === 'stadium' && crossed(poly))) continue; best = { D, j, k };
    }
    if (!best) return null; const id = nextRegion++; for (let q = 0; q < nk; q++) for (let p = 0; p < nj; p++) region[key(s, best.j + p, best.k + q)] = id;
    const r = { type, s, j: best.j, k: best.k, nj, nk, id }; special.push(r); return r;
  }
  function regionPoly(s, j, k, nj, nk, grow = null) {   // outline inset by the surrounding streets
    const pts = [], w = [], jw = j => colAv[s][j] ? 13 : j === 0 ? 7.5 : 6.5, kw = k => rowAv[k] ? 13 : 6.5;
    for (let i = 0; i < nj; i++) { pts.push(node(s, j + i, k)); w.push(kw(k)); }
    for (let i = 0; i < nk; i++) { pts.push(node(s, j + nj, k + i)); w.push(jw(j + nj)); }
    for (let i = nj; i > 0; i--) { pts.push(node(s, j + i, k + nk)); w.push(kw(k + nk)); }
    for (let i = nk; i > 0; i--) { pts.push(node(s, j, k + i)); w.push(jw(j)); }
    let P = pts, D = w; if (polyArea(P) < 0) { P = pts.slice().reverse(); D = w.slice().reverse(); D.push(D.shift()); }
    if (nj * nk === 1) return inset(P, D);
    // offset each vertex along its mitre, which copes with the gentle curves of merged cells
    return P.map((p, i) => { const n = P.length, a = P[(i + n - 1) % n], b = P[(i + 1) % n]; const N = (u, v) => { const l = Math.hypot(v[0] - u[0], v[1] - u[1]); return [(v[1] - u[1]) / l, -(v[0] - u[0]) / l]; }; const n1 = N(a, p), n2 = N(p, b), d1 = D[(i + n - 1) % n], d2 = D[i], c = n1[0] * n2[0] + n1[1] * n2[1], det = n1[0] * n2[1] - n1[1] * n2[0]; if (Math.abs(det) < 0.2) { const d = Math.max(d1, d2), k = d / (1 + c) ; return [p[0] - (n1[0] + n2[0]) * k, p[1] - (n1[1] + n2[1]) * k]; } return [p[0] - (d1 * n2[1] - d2 * n1[1]) / det, p[1] - (d2 * n1[0] - d1 * n2[0]) / det]; });
  }
  city.dens = dens;
  const flip = seed !== DEFAULT_SEED && rng.chance(0.5) ? -1 : 1;
  reserve('wheel', flip, flip * 210, 190, 1, 2);
  reserve('park', flip, flip * 760, 60, 3, 4, 2);
  reserve('tower', -flip, -flip * 420, -330, 2, 2, 1.5);
  reserve('stadium', -flip, -flip * 1010, -330, 3, 3, 2);
  reserve('dome', -flip, -flip * 300, 60, 2, 1, 1.5);
  reserve('crown', flip, flip * 470, -480, 1, 1);
  reserve('twist', flip, flip * 640, -700, 1, 1);
  reserve('halo', -flip, -flip * 560, -1080, 1, 1);
  reserve('basalt', flip, flip * 1000, -1300, 1, 1, 2);
  reserve('square', -flip, -flip * 250, -620, 1, 1);
  reserve('park', -flip, -flip * 1250, -1250, 2, 3, 2);
  reserve('park', flip, flip * 330, -1500, 2, 2, 2);
  reserve('park', -flip, -flip * 560, 760, 2, 2, 2);
  for (let i = 0; i < 26; i++) { const s = rng.chance(0.5) ? 1 : -1; reserve('pocket', s, s * rng.range(200, 1500), rng.range(-2300, 1000), 1, 1); }
  for (const s of [-1, 1]) for (let j = 0; j < cols[s].length - 1; j++) for (let k = 0; k < rows.length - 2; k++)   // long blocks
    if (rng.chance(0.13) && !region[key(s, j, k)] && !region[key(s, j, k + 1)] && !rowAv[k + 1]) region[key(s, j, k)] = region[key(s, j, k + 1)] = nextRegion++;

  // ── bridges sit on avenue rows
  const bridgeRows = []; const wantB = [[-430, 'suspension'], [560, 'arch'], [-740, 'cable'], [-1900, 'arch'], [1150, 'girder'], [-2900, 'girder']];
  for (const [z, type] of wantB) { const k = nearestRow(z); if (!bridgeRows.some(b => b.k === k)) { bridgeRows.push({ k, type }); rowAv[k] = true; for (let j = 0; j < 40; j++) for (const s of [-1, 1]) { const a = region[key(s, j, k - 1)]; if (a && a === region[key(s, j, k)] && !special.some(r => r.id === a)) { region[key(s, j, k)] = nextRegion++; } } } }

  layGround(city, { node, cols, rows, colAv, rowAv, region, key, rng, radius, blocked, bridgeRows, special, regionPoly, X, f, hw, df, hway, rail, dens });
  return city;
}
