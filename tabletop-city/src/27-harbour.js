// ───────────────────────── things that belong by the water ─────────────────────────
// local axes: a runs along u, b to its right (in plan), h up
const axes = (o, u) => { const f = (a, b, h) => h === undefined ? [o[0] + u[0] * a - u[1] * b, o[1] + u[1] * a + u[0] * b] : [o[0] + u[0] * a - u[1] * b, h, o[1] + u[1] * a + u[0] * b]; f.u = u; f.v = [-u[1], u[0]]; f.o = o; return f; };
const unit = (a, b) => { const x = b[0] - a[0], z = b[1] - a[1], l = Math.hypot(x, z) || 1; return [x / l, z / l]; };
const rectAt = (f, a0, a1, b0, b1) => orient([f(a0, b0), f(a1, b0), f(a1, b1), f(a0, b1)]);

const BOXES = [[176, 62, 44], [40, 98, 150], [214, 158, 52], [92, 126, 96], [208, 208, 204], [150, 74, 40], [34, 60, 92], [226, 112, 48]];   // container colours; the blues stay blue in the paper look
const boxPaint = r => { const i = Math.floor(r * 997) % BOXES.length; return NOTEX(BOXES[i], 0, i === 1 || i === 6 ? FLAG.BLUE : 0, 246); };
function quayCrane(B, f, a, blue, steel, reach = 52, out = 0) {   // ship-to-shore gantry; b < 0 is over the water
  const P = (x, b, h) => f(a + x, b, h), H = 40; B.at(...f(a, 0));
  for (const x of [-9, 9]) { for (const b of [5, 31]) B.beam(P(x, b, 0.4), P(x, b, H), 1.5, steel); B.beam(P(x, 5, 13), P(x, 31, 13), 1.3, steel); B.beam(P(x, 5, H - 1), P(x, 31, H - 1), 1.3, steel); B.beam(P(x, 5, 13), P(x, 31, H - 1), 0.8, steel); B.beam(P(x * 0.45, 9, H), P(x * 0.2, 9, 66), 1.1, blue); B.beam(P(x * 0.2, 9, 66), P(x, 31, H), 0.8, blue); }
  for (const b of [5, 31]) { B.beam(P(-9, b, 2.2), P(9, b, 2.2), 1.6, steel); B.beam(P(-9, b, H - 1), P(9, b, H - 1), 1.4, steel); }
  for (const x of [-3, 3]) { B.beam(P(x, 47, H + 2), P(x, -reach, H + 2), 1.1, blue, 2.2); for (const b of [-reach + 4, -reach * 0.5]) B.beam(P(x * 0.6, 9, 65), P(x, b, H + 3), 0.4, blue); B.beam(P(x * 0.6, 9, 65), P(x, 44, H + 3), 0.4, blue); } for (let b = -reach; b <= 47; b += 11) B.beam(P(-3, b, H + 2), P(3, b, H + 2), 0.7, blue);
  B.beam(P(-2, 9, 66), P(2, 9, 66), 1.4, blue); const u = f.u; B.box(f(a, 38), u, 8, 11, H + 3, H + 9, NOTEX([232, 235, 236], 0, 0, 250)); B.box(f(a, out), u, 5, 6, H - 1, H + 1.6, steel); B.box(f(a + 3.6, out + 2), u, 2.6, 3, H - 4, H - 1.2, NOTEX([60, 86, 108], KIND.GLASSPANE, 0, 200)); for (const [x, b] of [[-5, -1], [5, -1], [-5, 1], [5, 1]]) B.beam(P(x * 0.4, out + b, H - 1), P(x, out + b * 1.1, 25), 0.12, steel); B.box(f(a, out), u, 12.2, 2.5, 22, 24.8, NOTEX(BOXES[1], 0, FLAG.BLUE, 240));
  for (const x of [-9, 9]) B.box(f(a + x, 5), u, 5, 2.2, 0.4, 2, steel); B.beam(P(0, 9, 66), P(0, 9, 70), 0.4, NOTEX([190, 60, 40], 0, FLAG.RED, 236));
}

function containerPort(city, C, f, len) {              // f: origin at one end of the quay, a along it, b inland
  const { rng } = C, { B, G, mats } = city, blue = NOTEX([24, 104, 190], KIND.METAL, FLAG.BLUE, 236), steel = metalM([222, 226, 228], 250), yard = M(LAYER.ASPHALT, [128, 130, 132], 0, 0, 0, 230);
  // the yard ends before the street behind it, and the sheds along its back take what room is left
  const o = f(0, 0); let deep = 312; for (const s of city.streets || []) if (!s.deck && !s.trucks) for (let i = 1; i < s.p.length; i++) { const p = s.p[i - 1], q = s.p[i], m = Math.max(1, Math.ceil(hyp(p, q) / 5)); for (let k = 0; k <= m; k++) { const x = lerp(p[0], q[0], k / m) - o[0], z = lerp(p[2], q[2], k / m) - o[1], a = x * f.u[0] + z * f.u[1], b = x * f.v[0] + z * f.v[1]; if (b > 250 && a > -14 - s.w && a < len + 14 + s.w) deep = Math.min(deep, b - s.w - 1.4); } } const shed = clamp(deep - 270, 14, 38);
  { const p = rectAt(f, -14, len + 14, 0, deep); G.at(...f(len / 2, deep / 2)); G.walls(p, city.sea - 5, 0.5, { ...mats.mQuay, tone: 244 }); for (let a = -14; a < len + 14; a += 74) for (let b = 0; b < deep; b += 78) G.cap(rectAt(f, a, Math.min(len + 14, a + 74), b, Math.min(deep, b + 78)), 0.5, yard, 0.25); }
  const paint = (a0, a1, b0, b1, t = [232, 234, 232]) => G.cap(rectAt(f, a0, a1, b0, b1), 0.56, NOTEX(t, 0, 0, 250)); for (const b of [5, 31]) paint(-8, len + 8, b - 0.4, b + 0.4, [120, 126, 130]); paint(-14, len + 14, 0.2, 1.1, [226, 186, 60]); for (let a = 4; a < len; a += 18) { const c = f(a, 1.8); B.at(...c); B.box(c, f.u, 1.2, 0.8, 0.5, 1.2, steel); }
  const n = Math.max(3, Math.round(len / 118)); for (let i = 0; i < n; i++) quayCrane(B, f, len * (i + 0.5) / n + rng.range(-16, 16), blue, steel, 52, rng.pick([-8, -16, -24, 14]));
  // stacks: only boxes that can be seen are built
  const bays = 8, rows = 6, cols = Math.floor(len / 122); for (let q = 0; q < cols; q++) for (let w = 0; w < 7; w++) {
    const a0 = (q + 0.5) * len / cols - bays * 6.35, b0 = 56 + w * 29, hs = [], base = rng.range(1.2, 4.6); if (rng.chance(0.07)) continue; for (let i = 0; i < bays; i++) for (let j = 0; j < rows; j++) hs.push(clamp(Math.round(base + rng.range(-1.7, 1.5) + (i > 1 && i < 6 ? 0.5 : -0.4)), 0, 5)); const at = (i, j) => i < 0 || j < 0 || i >= bays || j >= rows ? 0 : hs[i * rows + j]; const mono = rng.chance(0.3) ? rng() : -1;
    B.at(...f(a0 + 50, b0)); for (let i = 0; i < bays; i++) for (let j = 0; j < rows; j++) { const h = at(i, j); for (let k = 0; k < h; k++) if (k === h - 1 || Math.min(at(i - 1, j), at(i + 1, j), at(i, j - 1), at(i, j + 1)) <= k) { const c = f(a0 + (i + 0.5) * 12.7, b0 + (j + 0.5) * 2.62), m = boxPaint(mono >= 0 && rng.chance(0.8) ? mono : rng()); if (k === h - 1) B.box(c, f.u, 12.2, 2.44, 0.5 + k * 2.6, 0.5 + k * 2.6 + 2.55, m); else B.walls(rectPoly(c, f.u, 12.2, 2.44), 0.5 + k * 2.6, 0.5 + k * 2.6 + 2.55, m); } }
    if (rng.chance(0.5)) { const x = a0 + rng.range(20, 80), st = rng.chance(0.5) ? blue : steel; for (const b of [-3.4, 19.2]) { for (const e of [-5, 5]) B.beam(f(x + e, b0 + b, 1.6), f(x + e, b0 + b, 21), 0.9, st); B.beam(f(x - 5, b0 + b, 2), f(x + 5, b0 + b, 2), 1.3, st); } for (const e of [-5, 5]) B.beam(f(x + e, b0 - 3.4, 21), f(x + e, b0 + 19.2, 21), 1.3, st, 1.7); B.box(f(x, b0 + rng.range(2, 14)), f.u, 8, 3.4, 20, 22.6, steel); }
  }
  for (let a = 30; a < len; a += 122) for (const b of [45, 251.5]) { const p = f(a, b); B.at(...p); B.beam([p[0], 0.5, p[1]], [p[0], 34, p[1]], 0.8, steel); B.box(p, f.u, 5, 2.4, 33.4, 34.4, { ...steel, f: FLAG.HEAD, tint: [255, 240, 205] }); }
  // sheds and the harbour office along the back
  let a = 6; while (a < len - 50) { const w = rng.range(46, 92), c = f(a + w / 2, 267 + shed / 2), wall = { ...M(LAYER.LOUVER, rng.pick(PAL.concrete), rng.int(0, 255)), tone: 246 }, rf = { L: LAYER.SEAM, tint: rng.pick([PAL.concrete[2], PAL.copper[1], [196, 204, 208], [150, 90, 66]]), seed: 0, tone: 250 }; B.at(...c); if (a + w > len - 4) break; B.box(c, f.u, w, shed, 0.5, 11, wall); gable(B, c, f.u, rng, w, shed, f.u, 11, wall, rf); city.heightPolys.push([rectPoly(c, f.u, w, shed), 16]); a += w + 12; }
  const drive = [], loop = []; for (const [x, b, a0] of [[len - 24, 54, -1], [len - 24, 243, 0], [24, 243, 1], [24, 54, 2]]) for (let i = 0; i <= 5; i++) { const a = (a0 + i / 5) * Math.PI / 2; loop.push([x + Math.cos(a) * 16, b + Math.sin(a) * 16]); } { const wide = []; loop.forEach((p, i) => { const q = loop[(i + 1) % loop.length], n = Math.max(1, Math.round(Math.hypot(q[0] - p[0], q[1] - p[1]) / 30)); for (let k = 0; k < n; k++) wide.push([lerp(p[0], q[0], k / n), lerp(p[1], q[1], k / n)]); }); loop.splice(0, loop.length, ...wide); } for (const [x, b] of loop) { const p = f(x, b); drive.push([p[0], 0.62, p[1]]); } street(city, new Path(drive, true, 9).p, 6, { closed: true, trucks: 1 });
  city.moored.push([3, ...f(len * 0.27, -17.5), Math.atan2(f.u[1], f.u[0]), 1]); if (len > 560) city.moored.push([3, ...f(len * 0.73, -17.5), Math.atan2(-f.u[1], -f.u[0]), 1]); const e = f(len / 2, 90); view(city, 'port', 'Container port', e[0], 14, e[1], Math.atan2(-f.v[0], -f.v[1]) - 0.55, 0.34, 420);
}

// long sheds on piles, with ferries alongside
function fingerPiers(city, C, S, list, len = 118, wide = 26) {
  const { rng } = C, { B, G, mats } = city, con = conc(); for (const i of list) {
    const o = S.at(i, 0), f = axes(o, [-S.N[i][0], -S.N[i][1]]), a = Math.atan2(f.u[1], f.u[0]); B.at(...f(len / 2, 0)); G.at(...f(len / 2, 0)); const p = rectAt(f, -3, len, -wide / 2, wide / 2); B.walls(p, -1.4, 0.7, con); G.cap(p, 0.7, mats.mWalk); for (let x = 6; x < len; x += 11) for (const b of [-0.42, 0, 0.42]) B.box(f(x, b * wide), f.u, 1.4, 1.4, city.sea - 3, -1.2, con);
    const wall = { ...M(LAYER.ARCH, rng.pick(PAL.stone), rng.int(0, 255)), tone: 248 }, rf = { L: LAYER.SEAM, tint: rng.pick([PAL.copper[0], PAL.copper[1], PAL.concrete[2]]), seed: 0, tone: 250 }, c = f(len * 0.5, 0), w = len * 0.82, d = wide * 0.62; B.box(c, f.u, w, d, 0.7, 9, wall); gable(B, c, f.u, rng, w, d, f.u, 9, wall, rf); B.box(f(3, 0), f.u, 7, d + 4, 0.7, 13, { ...wall, L: LAYER.STONE }); city.heightPolys.push([rectPoly(c, f.u, w, d), 12]);
    if (rng.chance(0.75)) city.moored.push([0, ...f(len * 0.5, wide / 2 + 7.5), a, 1.1]); if (rng.chance(0.55)) city.moored.push([rng.pick([0, 7, 7]), ...f(len * rng.range(0.35, 0.7), -wide / 2 - 7.5), a + Math.PI, 1.1]);
  }
}

function marina(city, C, centre, toShore, n, gap = 62, max = 250) {
  const { rng } = C, { B } = city, wood = NOTEX([186, 158, 118], 0, 0, 246), f = axes(centre, toShore); let boats = 0;
  for (let k = 0; k < n; k++) {
    const b = (k - (n - 1) / 2) * gap; let a = 0; while (a < 700 && C.D.at(...f(a, b)) < -1) a += 3; if (a >= 700) continue; const end = a - max; B.at(...f(a - max / 2, b)); let e = a; while (e > end && C.D.at(...f(e - 12, b)) < 2 && C.D.at(...f(e, b)) > -260) e -= 6;
    B.prism(rectAt(f, e - 1.2, a + 2, b - 1.7, b + 1.7), city.sea + 0.35, city.sea + 0.95, wood); const p = f(a + 1, b); B.box(p, f.u, 9, 3.6, city.sea + 0.9, 1.35, wood); B.box(f(e - 3.7, b), f.u, 5, 16, city.sea + 0.35, city.sea + 0.95, wood);
    for (let x = a - 34; x > e + 4; x -= 13.4) for (const s of [-1, 1]) { B.box(f(x, b + s * 7.4), f.u, 0.9, 11.6, city.sea + 0.45, city.sea + 0.85, wood); for (const d of [-3.4, 3.4]) if (rng.chance(0.82)) { const q = f(x + d, b + s * 8.4), sail = rng.chance(0.66); if (C.D.at(...q) > -9) continue; city.moored.push([sail ? 8 : 2, ...q, Math.atan2(f.v[1], f.v[0]) + (rng.chance(0.5) ? Math.PI : 0) + rng.range(-0.03, 0.03), sail ? rng.range(0.82, 1.06) : rng.range(0.62, 0.8)]); boats++; } }
  }
  { let a = 0; while (a < 700 && C.D.at(...f(a, 0)) < -1) a += 3; const c = f(a - max * 0.55, 0); view(city, 'marina', 'Marina', c[0], 0, c[1], Math.atan2(-toShore[0], -toShore[1]) + 0.5, 0.36, 300); } return boats;
}

function breakwater(city, C, pts, light) {
  const { rng } = C, { B, mats } = city, p = curve2(pts, false, 6), P = p.p, rock = M(LAYER.STONE, [150, 144, 134], 4, 0, 0, 232), prof = [[-18, -8], [-12, -4.4], [-7, -1.4], [-4.6, 1.5], [4.6, 1.5], [7, -1.4], [12, -4.4], [18, -8]];
  const ring = P.map((q, i) => { const a = P[Math.max(0, i - 1)], b = P[Math.min(P.length - 1, i + 1)], u = unit([a[0], a[2]], [b[0], b[2]]), e = Math.min(1, 0.35 + Math.min(i, P.length - 1 - i) * 0.22); return prof.map(([s, h], k) => { const j = k > 0 && k < 7 && k !== 3 && k !== 4 ? 1.7 : 0, w = s * (k === 3 || k === 4 ? 1 : e) + rng.range(-j, j); return [q[0] - u[1] * w + u[0] * rng.range(-j, j), h + rng.range(-j, j) * 0.5, q[2] + u[0] * w + u[1] * rng.range(-j, j)]; }); });
  for (let i = 0; i < ring.length - 1; i++) { B.at(P[i][0], P[i][2]); for (let k = 0; k < 7; k++) { const a = ring[i][k], b = ring[i + 1][k], c = ring[i + 1][k + 1], d = ring[i][k + 1]; B.quad(a, d, c, b, k === 3 ? { ...mats.mWalk, tone: 250 } : { ...rock, tone: rng.int(214, 246), tint: jitter(rng, rock.tint, 20) }, [0, 0, 1, 1]); } }
  for (const [e, i] of [[ring[0], 1], [ring[ring.length - 1], 0]]) for (let k = 1; k < 7; k++) { const t = [e[0], e[k], e[k + 1]]; if (i) t.reverse(); B.quad(t[0], t[1], t[2], t[2], rock); }
  if (light) { const q = P[P.length - 1]; lighthouse(city, [q[0], q[2]], 1.4, light); }
}
function lighthouse(city, c, y, { h = 34, red = true, name } = {}) {
  const B = city.B, wh = NOTEX([242, 243, 240], 0, 0, 254), rd = red ? NOTEX([190, 44, 36], 0, FLAG.BLUE, 240) : wh, band = red ? { ...rd } : wh; B.at(...c); if (red) band.tint = [196, 44, 38]; const st = M(LAYER.STONE, PAL.stone[2], 0, 0, 0, 248), R = t => 4.4 - 1.7 * t; B.prism(ngon(...c, 9, 9, 10), y - 4, y + 1.2, st); const n = 5;
  for (let i = 0; i < n; i++) { const a = i / n, b = (i + 1) / n; B.lathe(...c, [[R(a), y + 1.2 + a * h], [R(b), y + 1.2 + b * h]], 18, i % 2 ? { ...band, f: 0 } : wh); } const t = y + 1.2 + h; B.lathe(...c, [[2.7, t], [3.9, t + 0.2], [3.9, t + 0.8], [2.2, t + 0.9]], 18, st); for (let i = 0; i < 10; i++) { const a = i / 10 * TAU; B.beam([c[0] + Math.cos(a) * 3.7, t + 0.8, c[1] + Math.sin(a) * 3.7], [c[0] + Math.cos(a) * 3.7, t + 2, c[1] + Math.sin(a) * 3.7], 0.14, wh); }
  B.lathe(...c, [[1.9, t + 0.8], [1.9, t + 4]], 12, NOTEX([255, 236, 180], 0, FLAG.HEAD, 252)); B.lathe(...c, [[2.4, t + 4], [2.3, t + 4.6], [1.2, t + 6], [0.3, t + 6.6], [0.1, t + 8.4]], 14, { ...band, f: 0 }); B.box([c[0] + 6, c[1] + 1], [1, 0], 6, 5, y + 1, y + 5, wh, { L: LAYER.TILES, tint: PAL.tiles[0], tone: 240 });
  if (name) view(city, 'lighthouse', name, c[0], y + 16, c[1], 0.5, 0.2, 190);
}

// concert hall folded from flat facets, like a paper star: ridges run out to the points and valleys lie between them
function foldedStar(B, c, rot, n, R, H, y0) {
  const tile = M(LAYER.STONE, [244, 244, 240], 0, 0, 0, 254), under = NOTEX([214, 216, 214], 0, 0, 236), glass = NOTEX([112, 146, 160], KIND.GLASSPANE, FLAG.WARM, 216, 1), edge = metalM([232, 236, 238], 253), P = (r, a, y) => [c[0] + Math.cos(a) * r, y0 + y, c[1] + Math.sin(a) * r], s = Math.PI / n, r0 = 0.24 * R, tri = (a, b, d, m) => B.quad(a, b, d, d, m, [0, 0, 6, 6]);
  for (let i = 0; i < n; i++) {
    const a = rot + i * 2 * s, tip = P(R, a, H * 0.58), top = P(r0, a, H), side = [-1, 1].map(k => [P(R * 0.74, a + k * s, H * 0.07), P(r0 * 0.96, a + k * s, H * 0.74)]);
    side.forEach(([foot, dip], k) => { const f = k ? [tip, foot, dip, top] : [foot, tip, top, dip], up = [[f[3], f[2], f[1]], [f[3], f[1], f[0]]], low = q => [q[0], q[1] - 0.9, q[2]]; for (const t of up) { tri(t[0], t[1], t[2], tile); tri(low(t[2]), low(t[1]), low(t[0]), under); } B.beam(tip, foot, 0.9, edge); B.beam(foot, [foot[0], y0 - 0.5, foot[2]], 1.6, edge); }); B.beam(tip, top, 0.55, edge);
    // glass gable under each point
    const rm = R * 0.7 * Math.cos(s), t = (R - rm) / (R - r0), ap = P(rm, a, lerp(H * 0.58, H, t) - 1.2), g = [-1, 1].map(k => P(R * 0.7, a + k * s, 0)), h = [-1, 1].map(k => P(R * 0.7, a + k * s, H * 0.09)); B.quad(g[1], g[0], h[0], h[1], glass, [0, 0, 5, 1]); B.quad(h[1], h[0], ap, ap, glass, [0, 1, 5, 6]);
    const q = [P(r0 * 0.9, a - s, H * 0.7), P(r0 * 0.9, a + s, H * 0.7), P(r0 * 0.9, a + s, H * 1.12), P(r0 * 0.9, a - s, H * 1.12)]; B.quad(q[1], q[0], q[3], q[2], glass, [0, 0, 1, 3]); B.beam(q[1], q[2], 0.5, edge); B.beam(q[2], q[3], 0.6, edge); const cap = P(r0 * 1.12, a, H * 1.16), d0 = P(r0 * 0.96, a - s, H * 1.1), d1 = P(r0 * 0.96, a + s, H * 1.1), z = P(0, 0, H * 1.36); tri(z, cap, d0, tile); tri(z, d1, cap, tile);
  }
}
function concertHall(city, C, o, out) {
  const { B, G, mats } = city, f = axes(o, out), pod = M(LAYER.STONE, [212, 200, 182], 7, 0, 0, 246), O = f(84, 0), disc = (r, x = 0) => ngon(...f(84 + x, 0), r, r, 64); B.at(...O); G.at(...O);
  const base = disc(84); B.walls(base, city.sea - 4, 2, { ...mats.mQuay }); G.cap(base, 2, { ...mats.mWalk, tone: 250 }); G.at(...f(0, 0)); const way = rectAt(f, -9, 26, -26, 26); B.walls(way, city.sea - 4, 1.9, { ...mats.mQuay }); G.cap(way, 1.9, { ...mats.mWalk, tone: 250 }); for (let i = 0; i < 6; i++) B.prism(disc(70 - i * 1.9), 2, 2.7 + i * 0.7, pod); const y = 6.2;
  foldedStar(B, f(80, -8), Math.atan2(out[1], out[0]) + 0.13, 12, 52, 33, y); foldedStar(B, f(134, 40), Math.atan2(out[1], out[0]) + 0.4, 9, 17, 13, 2); for (let i = 0; i < 26; i++) { const a = i / 26 * TAU + 0.1, p = [O[0] + Math.cos(a) * 78, O[1] + Math.sin(a) * 78]; if (Math.hypot(p[0] - f(134, 40)[0], p[1] - f(134, 40)[1]) > 24) city.tree(...p, 0.75, 0, 2); }
  city.heightPolys.push([ngon(...f(80, -8), 38, 38, 16), 30]); view(city, 'hall', 'Concert hall', O[0], 18, O[1], Math.atan2(out[0], out[1]) - 0.75, 0.32, 330);
}

// towers and cables for a stretch of raised road: a long suspension bridge from distance s0 to s1 along the path
function suspend(city, C, path, s0, s1, H = 104, W = 13.4) {
  const { B } = city, st = metalM([198, 209, 217], 252),  con = conc(), L = s1 - s0, t0 = s0 + L * 0.2, t1 = s1 - L * 0.2, side = (s, o, y) => { const p = path.at(s), d = path.dir(s), l = Math.hypot(d[0], d[2]); return [p[0] - d[2] / l * o, y ?? p[1], p[2] + d[0] / l * o]; };
  for (const s of [t0, t1]) { const p = path.at(s), d = path.dir(s), u = [d[0], d[2]], g = C.D.at(p[0], p[2]) < 4 ? city.sea - 5 : -1; B.at(p[0], p[2]); if (g < -2) B.prism(chamfer(rectPoly([p[0], p[2]], u, 26, 52), 0.3), g, -1.5, con); for (const o of [-W - 2.6, W + 2.6]) { const a = side(s, o * 1.08, -1), b = side(s, o * 0.9, H); B.beam(a, b, 5.4, st, 5.4); B.beam([b[0], H, b[2]], [b[0], H + 5, b[2]], 3, st); } for (const y of [H * 0.2, H * 0.55, H * 0.78, H - 2]) B.beam(side(s, -W - 2, y), side(s, W + 2, y), 3.6, st, 4.6); }
  for (const o of [-W - 1.8, W + 1.8]) { let pr = null; const n = Math.round(L / 11); for (let i = 0; i <= n; i++) { const s = s0 + L * i / n, deck = path.at(s)[1]; let y; if (s <= t0) y = lerp(deck + 1, H + 3, ((s - s0) / (t0 - s0)) ** 1.25); else if (s >= t1) y = lerp(deck + 1, H + 3, (Math.max(0, s1 - s) / (s1 - t1)) ** 1.25); else { const q = (s - (t0 + t1) / 2) / ((t1 - t0) / 2), mid = path.at((t0 + t1) / 2)[1] + 5; y = mid + (H + 3 - mid) * q * q; } const p = side(s, o, y); B.at(p[0], p[2]); if (pr) B.beam(pr, p, 1.3, st); if (y > deck + 2) B.beam([p[0], deck, p[2]], p, 0.3, st); pr = p; } }
  { const a = path.p.findIndex((_, i) => path.s[i] >= s0), b = path.p.findIndex((_, i) => path.s[i] >= s1); chunked(B, path, [[-13.6, -5.4], [13.6, -5.4], [13.6, -2.4], [-13.6, -2.4]], st, 40, a, b); }
  const m = path.at((s0 + s1) / 2), d = path.dir((s0 + s1) / 2); return { skip: (p, s) => s > t0 - 24 && s < t1 + 24 || (s > s0 - 8 && s < s1 + 8 && Math.abs((s - s0) % 72) > 36), c: m, dir: [d[0], d[2]] };
}

// long cable-stayed bridge: the road passes through two tall, leaf-shaped loops
function stayed(city, C, path, s0, s1, H = 176, W = 13.4) {
  const { B } = city, wh = metalM([234, 238, 241], 253), con = conc(), L = s1 - s0, side = (s, o, y) => { const p = path.at(s), d = path.dir(s), l = Math.hypot(d[0], d[2]); return [p[0] - d[2] / l * o, y ?? p[1], p[2] + d[0] / l * o]; }, at = [s0 + L * 0.24, s1 - L * 0.24];
  for (const s of at) {
    const p = path.at(s), d = path.dir(s), u = [d[0], d[2]], y0 = city.sea - 4, half = y => { const t = clamp((y - y0) / (H - y0), 0, 1); return 1.2 + 25 * Math.sin(Math.PI * t ** 0.72) ** 0.85; }, n = 34; B.at(p[0], p[2]); B.prism(ngon(p[0], p[2], 17, 17, 20), y0, -1.6, con); for (const k of [-1, 1]) for (let i = 0; i < n; i++) { const a = lerp(y0 + 2, H, i / n), b = lerp(y0 + 2, H, (i + 1) / n), t = lerp(7.4, 3.4, i / n); B.beam(side(s, k * half(a), a), side(s, k * half(b), b + 0.4), t, wh, t * 0.8); } B.beam([p[0], H - 3, p[2]], [p[0], H + 16, p[2]], 1.4, wh); B.beam(side(s, -half(p[1] - 5), p[1] - 5), side(s, half(p[1] - 5), p[1] - 5), 3.4, wh, 3.6); B.beam(side(s, -half(H * 0.72), H * 0.72), side(s, half(H * 0.72), H * 0.72), 1.8, wh, 2.4); void u;
    const reach = [Math.min(s - s0, s1 - s) - 10, (s1 - s0) * 0.26 - 4], m = 17; for (const [dir, l] of [[s === at[0] ? -1 : 1, reach[0]], [s === at[0] ? 1 : -1, reach[1]]]) for (let i = 1; i <= m; i++) { const q = s + dir * l * (0.1 + 0.9 * i / m), y = lerp(H * 0.56, H - 8, (i / m) ** 0.8); for (const k of [-1, 1]) { const a = side(q, k * (W + 0.6)), b = side(s, k * half(y) * 0.92, y); B.at(a[0], a[2]); B.beam(b, a, 0.42, wh); } }
  }
  { const a = path.p.findIndex((_, i) => path.s[i] >= s0), b = path.p.findIndex((_, i) => path.s[i] >= s1); chunked(B, path, [[-9, -5], [9, -5], [14.2, -1.8], [-14.2, -1.8]], wh, 40, a, b); }
  const m = path.at((s0 + s1) / 2), d = path.dir((s0 + s1) / 2); return { skip: (p, s) => s > at[0] - 30 && s < at[1] + 30 || (s > s0 - 8 && s < s1 + 8 && Math.abs((s - s0) % 72) > 36), c: m, dir: [d[0], d[2]] };
}

// ── water traffic. Every route is a closed loop, so nothing ever has to turn on the spot
function lane(city, kind, pts, v, s0 = 0, scale = 1) { city.lanes.push({ kind, path: new Path(pts.map(([x, z]) => [x, 0, z]), true, 16), v, s0, scale }); }
function sailing(city, C, n, [x0, z0, x1, z1], avoid = []) {
  const { rng, D } = C; let tries = 0; while (n > 0 && tries++ < 500) { const x = rng.range(x0, x1), z = rng.range(z0, z1), a = rng.range(50, 170), p = blob(x, z, a, a * rng.range(0.35, 0.7), rng() * TAU, rng, 0.12, 12); if (p.some(q => D.at(...q) > -30 || C.hway.dist(...q) < 34 || C.rail.dist(...q) < 26 || avoid.some(k => Math.hypot(k[0] - q[0], k[1] - q[1]) < k[2]))) continue; lane(city, 5, p, rng.range(2.2, 4) * (rng.chance(0.5) ? 1 : -1), rng() * 900, rng.range(0.9, 1.3)); n--; }
}
const nearShore = (C, x, z) => { let b = null; for (const S of C.shores) for (let i = 0; i < S.n; i++) { const q = Math.hypot(S.P[i][0] - x, S.P[i][1] - z); if (!b || q < b.q) b = { q, S, i }; } return b; };
// distance along a path at the point closest to (x, z)
const along = (path, x, z) => { let b = 1e18, r = 0; path.p.forEach((p, i) => { const q = (p[0] - x) ** 2 + (p[2] - z) ** 2; if (q < b) { b = q; r = path.s[i]; } }); return r; };
const lifted = (pts, base, step = 12, closed = false) => new Path(pts.map(([x, z, y = base]) => [x, y, z]), closed, step);
