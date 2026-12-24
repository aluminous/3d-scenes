// What describes the harbour, and what stands by the water there and elsewhere. The same as gen/src/cases/harbour.rs.
const describeHarbour = tuned => (city, C, out) => {
  const R = PLACES.harbour.make(C.rng, tuned); out.say('next', C.rng()); const r = makeRng(9), spots = Array.from({ length: 20000 }, () => [r.range(-4000, 4000), r.range(-4500, 3500)]), l = R.loops[0], g = R.grids[0], F = a => Float64Array.from(a);
  out.say('shore', [l.pts, spots.map(p => l.type(...p, 0))]); out.say('grid', [g.a0, g.b0, g.si, g.sj]); out.say('avenues', Array.from({ length: 20 }, (_, i) => [g.avI(i), g.avJ(i)])); out.put('map', F(spots.flatMap(p => g.map(...p)))); out.put('inside', F(spots.map(p => +g.inside(...p))));
  R.lines(city, C); out.say('lines', [R.road.p, R.track.p, C.paved]); const o = [];
  for (const [x, z] of spots) { const h = r.range(0, 90), sl = r.range(0, 0.3), d = r.range(0, 120); o.push(R.hill(x, z, d), R.dens(x, z), R.front(x, z), R.wood(x, z, h, sl, d), R.field(x, z, h, sl, d), C.hway.dist(x, z), C.rail.dist(x, z), +R.noStreet(x, z, 6.5), +R.noBlock(rectPoly([x, z], [0.6, 0.8], 90, 60))); } out.put('spots', F(o));
};
CASES.harbour_tuned = describeHarbour(true); CASES.harbour_free = describeHarbour(false);
// an island in the sea of the small cases
const islandCase = C => { const r = makeRng(5), S = makeShore([{ pts: blob(100, -100, 520, 380, 0.3, r) }], [-1352, -1352, 16, 170, 170]); Object.assign(C, { D: S.D, T: S.T, shores: S.shores }); return S.shores[0]; };
CASES.harbour_waterside = (city, C) => {
  const S = islandCase(C); fingerPiers(city, C, S, [5, 30, 60, 90]); fingerPiers(city, C, S, [20, 45], 110, 24); for (const [i, n, gap, max] of [[40, 5, 66, 235], [75, 4, 60, 170], [110, 3, 62, 250]]) marina(city, C, S.at(i, -150), S.N[i], n, gap, max); marina(city, C, [1300, 900], [0.6, 0.8], 3);
  lighthouse(city, [900, 900], 2); lighthouse(city, [-900, 700], 1.4, { h: 30, name: 'Lighthouse' }); lighthouse(city, [-700, -900], 1.4, { h: 22, red: false }); sailing(city, C, 20, [-1200, -1200, 1200, 1200], [[800, 800, 200], [-900, 0, 150]]);
  for (let i = 0; i < 200; i++) { const m = boxPaint(i / 200); city.B.cap(ngon(i * 5, 1100, 2, 2, 5), 3, m); }
};
CASES.harbour_spans = (city, C, out) => {
  islandCase(C); const line = lifted([[-1300, 300, 13], [-600, 120, 30], [100, -60, 38], [1200, -400, 15]], 0, 14), level = lifted([[-900, -1100, 60], [900, -900, 60]], 0, 12);
  const list = [suspend(city, C, line, 420, 1500), suspend(city, C, level, 200, 1100, 82, 7.4), stayed(city, C, line, 300, 1300), stayed(city, C, level, 150, 1000, 236)];
  out.say('spans', list.map(s => [s.c, s.dir, Array.from({ length: 500 }, (_, i) => !!s.skip([0, 0, 0], i * 5))]));
};
CASES.harbour_port = (city, C) => {
  const f = axes([772, 660], unit([772, 660], [676, -60])); containerPort(city, C, f, 726);
  for (const [a, b, w] of [[300, 296, 9], [200, 251, 5], [500, 230, 7]]) street(city, [f(a, b, 1), f(a + 300, b + 40, 2)], w); containerPort(city, C, f, 726);
};
CASES.harbour_hall = (city, C) => {
  const S = islandCase(C); for (const i of [12, 70]) concertHall(city, C, S.at(i, 0), [-S.N[i][0], -S.N[i][1]]);
  breakwater(city, C, [[-1078, 980], [-1010, 1075], [-880, 1140], [-700, 1180], [-500, 1185]], { name: 'Lighthouse', h: 30 }); breakwater(city, C, [[930, 900], [905, 1010]], { h: 22, red: false });
};
