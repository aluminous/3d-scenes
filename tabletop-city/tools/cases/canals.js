// The canals: their plan, and their builders one at a time. The same as gen/src/cases/canals.rs.
CASES['canals-place'] = (city, C, out) => {
  const rng = makeRng(city.seed + 7919 * 5), R = PLACES.canals.make(rng, city.seed === DEFAULT_SEED), after = rng(), r = makeRng(9), spots = Array.from({ length: 4000 }, () => [r.range(-7000, 7000), r.range(-7000, 3000)]), few = spots.slice(0, 200);
  out.say('loops', R.loops.map(l => [l.pts, l.step ?? 16, !!l.own, few.map(p => l.type ? l.type(p[0] * 0.4, p[1] * 0.4, 0.5) : 0)]));
  out.say('grids', R.grids.map(g => [[g.a0, g.b0, g.si, g.sj, spots.slice(0, 50).map(p => g.map(p[0] * 0.05, p[1] * 0.05)), spots.map(p => g.inside(p[0] * 0.3, p[1] * 0.3)), Array.from({ length: 40 }, (_, i) => [!!g.avI?.(i), !!g.avJ?.(i)]), [!!g.noShore, !!g.noLong, !!g.old, !!g.village, !!g.twin, !!g.first, !!g.final]], [g.half ?? 6.5, g.wide ?? 13, g.minArea ?? 1500, g.join || 0, g.brick || null]]));
  out.say('country', spots.map(p => { const x = p[0] * 0.5, z = p[1] * 0.5, h = r.range(0, 60), d = r.range(0, 120); return [[R.hill(...p, 90), R.dens(x, z), 1, R.wood(x, z, 0, 0, 0)], R.pine(x, z, h), R.field(x, z, h, 0, d), R.mend(x, z), 1]; }));
  R.lines(city, C); out.say('lines', [R.road.p, R.track.p, spots.map(p => [C.hway.dist(...p), C.rail.dist(...p)]), C.paved, after]); out.say('facts', [R.sea, R.sink, R.balloons, [R.view.target, R.view.az, R.view.el, R.view.dist], R.air]);
};
const canalPlan = (K, rows, wind) => { const O = [0, 360], wide = 8, CW = 26, lines = [], banks = []; let q0 = 70; for (const n of rows) { const L = [q0]; for (let i = 0; i < n; i++) L.push(q0 += 59); lines.push(L); banks.push(q0 + 5.6); q0 += 5.6 + CW + 6.2; } const last = lines.length - 1, RW = lines[last][rows[last]] + 5, RC = RW + 44, Rp = RC + 178; return { O, lines, banks, CW, K, wide, RW, RC, Rp, fort: starFort(O, RC, K), mills: 1, wind }; };
CASES['canals-town'] = (city, C) => {
  for (const [K, rows] of [[6, [2, 1, 1, 1, 1]], [5, [2, 1, 1, 2]], [7, [1, 1, 1, 1, 2]]]) { const T = canalPlan(K, rows, 2 + K * 0.1); T.reach = []; T.join = []; for (let k = 0; k <= K; k++) { T.reach.push(k % K === 0 ? 0 : T.Rp + 30 + 12 * C.rng.int(0, 60)); T.join.push(k === 2 ? { r: T.reach[k] + 40, y: 1.5, w: 6.5 } : null); } canalTown(city, C, T); ramparts(city, C, T); }
};
CASES['canals-mills'] = (city, { rng }) => {
  for (let i = 0; i < 12; i++) { const c = [rng.range(-900, 900), rng.range(-900, 900)], y = rng.range(0, 6), face = rng.range(-3, 3); windmill(city, ...c, y, face, 1 + i * 0.03); turbine(city, c[1], c[0], 0, face); }
};
CASES['canals-country'] = (city, C) => {
  const { rng } = C; for (let i = 0; i < 6; i++) { const a = rng.range(-3, 3), u = [Math.cos(a), Math.sin(a)], x = rng.range(-900, 900), z = rng.range(-900, 900); farm(city, C, [x, z], u); flowerField(city, C, [z, x], u, rng.range(100, 200), rng.range(60, 114)); greenhouses(city, C, [x + 300, z], u, rng.int(3, 11), rng.range(80, 168)); }
  for (let i = 0; i < 5; i++) street(city, Array.from({ length: 60 }, (_, k) => [k * 40 * Math.cos(i), 0.3, k * 40 * Math.sin(i)]), 4.5);
  polder(city, C, (x, z, m) => Math.hypot(x, z) > 400 + m && noise2(x / 300, z / 300) < 0.8, (i, j) => Math.floor(hash2(i, j) * 4));
};
CASES['canals-landmarks'] = (city, C) => {
  const r = makeRng(17); for (let i = 0; i < 30; i++) { const c0 = [r.range(-900, 900), r.range(-900, 900)], a = r.range(0, TAU), w = r.range(45, 190), d = r.range(40, 130), p = rectPoly(c0, [Math.cos(a), Math.sin(a)], w, d).map(q => [q[0] + r.range(-6, 6), q[1] + r.range(-6, 6)]), c = centroid(p); L_[i % 2 ? 'market' : 'church'](city, C, p, c, i % 3 ? undefined : { o: { tall: 1.2 } }); }
};
CASES['canals-lines'] = (city, C, out) => {
  const road = lifted([[-900, -700, 11], [-300, -500, 27], [200, 0, 38], [400, 700, 22]], 11); out.say('spans', [[300, 760], [900, 1080]].map(([a, b]) => { const s = bowstring(city, C, road, a, b, 82); return [s.c, s.dir, Array.from({ length: 200 }, (_, i) => s.skip(null, i * 8))]; }));
  const track = city.rail = lifted([[-900, 500], [-420, 446], [420, 446], [760, 430]], 8); for (const [d, L] of [[700, 196], [1200, 150]]) { const p = track.at(d); terminus(city, C, d, axes([p[0], p[2]], [1, 0]), L); } delete city.rail;
};
