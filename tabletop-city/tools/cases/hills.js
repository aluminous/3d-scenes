// The hills and what stands on them. The same as gen/src/cases/hills.rs.
CASES.hills = (city, C, out) => {
  for (const tuned of [true, false]) {
    const r = makeRng(tuned ? 1 : 2), R = PLACES.hills.make(r, tuned), q = makeRng(5), o = [], g = R.grids[0], k = tuned ? 'tuned' : 'free'; R.lines(city, C);
    for (let i = 0; i < 3000; i++) { const x = q.range(-5000, 5000), z = q.range(-5000, 5000), t = q(), d = q.range(0, 60), h = q.range(0, 120), sl = q.range(0, 0.3); o.push(R.hill(x, z), R.dens(x / 4, z / 4), R.front(x, z), R.wood(x, z, h, sl, d), R.pine(x, z, h), R.field(x, z, h, sl, d), ...R.loops.map(l => l.type(x, z, t)), ...g.map(x, z), g.inside(x / 2, z / 2) ? 1 : 0, C.hway.dist(x / 2, z / 2), C.rail.dist(x / 2, z / 2)); }
    out.put(k, Float64Array.from(o)); out.say(`${k}/plan`, { loops: R.loops.map(l => l.pts), si: g.si, sj: g.sj, a0: g.a0, b0: g.b0, avenues: [Array.from({ length: 40 }, (_, i) => g.avI(i)), Array.from({ length: 40 }, (_, j) => g.avJ(j))], steep: R.steep, balloons: R.balloons, view: view1({ label: '', ...R.view }), air: R.air, road: R.road.p, track: R.track.p, trains: city.trains, next: r() });
  }
};
const MOUNDS = (x, z) => bump(x, z, 300, -200, 240, 90) + bump(x, z, -500, 300, 160, 45) + bump(x, z, -200, -700, 90, 16) + bump(x, z, 900, 500, 300, 120) + bump(x, z, 3600, 900, 300, 120) + 2 * Math.sin(x / 90);
CASES.tunnels = (city, C, out) => {
  C.ground = MOUNDS; const road = lifted([[-1200, 380, 12], [-500, 310, 14], [0, -100, 20], [300, -220, 22], [700, 100, 20], [900, 480, 26], [1500, 900, 40], [4400, 950, 30]], 12), track = lifted([[320, -200], [500, -500], [0, -800], [-500, -500], [-600, 200], [-300, 400], [0, 100]], 11, 12, true); C.R = { road, track };
  out.say('mouths', [tunnels(city, C, road, 27, 9.4), tunnels(city, C, track, 11.6, 8.8)]);
};
CASES.rows = (city, C, out) => {
  const r = makeRng(4), n = [], looks = [{}, { h: [8.5, 13.5], fine: false }, { style: 'dutch', w: [5.8, 8.2], d: [10.5, 13], h: [10.5, 17] }, { style: 'dutch', w: [7.5, 11], d: [9, 11], h: [6, 8.5], gap: 0.3 }, { h: [11, 18], w: [7, 10.4], d: [10.5, 13.5], pitch: true, pal: PAL.stucco, roofs: PAL.copper }];
  for (let i = 0; i < 30; i++) { const c = [r.range(-900, 900), r.range(-900, 900)], round = i % 4 === 3, p = round ? blob(...c, 60, 45, 0.4, r, 0.4, 14) : ngon(...c, r.range(36, 70), r.range(30, 60), 3 + i % 4, r.range(0, 3)), gx = r.range(-0.2, 0.2), gz = r.range(-0.2, 0.2); if (round) p.convex = false; n.push(rowHouses(city, C, p, i % 2 ? (x, z) => 20 + (x - c[0]) * gx + (z - c[1]) * gz : () => 0, looks[i % 5])); }
  out.say('count', n);
};
CASES.cableway = (city, C, out) => {
  C.ground = MOUNDS; const Usual = Path, loops = []; Path = class extends Usual { constructor(...a) { super(...a); loops.push(this.p.slice(0, -1)); } }; for (const [z, h] of [[-240, 20], [-120, 4], [60, 2]]) street(city, [[-900, h, z], [0, h, z + 10], [900, h, z]], 8);
  cableway(city, C, [[-300, 400, 11], [-150, 100, 36], [100, -120, 30], [300, -260, 11]], { cabins: 10 }); cableway(city, C, [[-800, -100, 11], [-560, 310, 8], [-300, 330, 8], [240, -100, 11]], { cabins: 7 }); Path = Usual; out.say('loops', loops); out.say('keep', C.keep);
};
CASES.sights = (city, C) => {
  const r = makeRng(9); for (const kind of ['castle', 'observatory', 'cascade']) for (let i = 0; i < 6; i++) {
    const c = [r.range(-1500, 1500), r.range(-1500, 1500)], a = r.range(0, TAU), w = r.range(44, 190), d = r.range(44, 190); let p = rectPoly(c, [Math.cos(a), Math.sin(a)], w, d).map(q => [q[0] + r.range(-9, 9), q[1] + r.range(-9, 9)]); if (i % 3 === 2) p = blob(...c, w / 2, d / 2, a, r, 0.1, 12);
    const gx = r.range(-0.3, 0.3), gz = r.range(-0.3, 0.3); city.B.at(...c); city.G.at(...c); landmark(city, C, kind, p, c, { o: {}, gf: (x, z) => 30 + (x - c[0]) * gx + (z - c[1]) * gz });
  }
};
CASES.slopes = (city, C, out) => {
  const R = PLACES.hills.make(C.rng, true), r = makeRng(3), done = []; R.lines(city, C); C.R = R; C.dens = R.dens;
  C.blocked = (p, m = 0) => { const near = (x, z) => C.hway.dist(x, z) < 17 + m || C.rail.dist(x, z) < 10 + m; return p.some((a, i) => { const b = p[(i + 1) % p.length]; return [0, 0.33, 0.66].some(t => near(lerp(a[0], b[0], t), lerp(a[1], b[1], t))); }) || near(...centroid(p)); };
  for (let i = 0; i < 60; i++) { const c = [r.range(-1500, 1500), r.range(-1300, 1500)], n = r.int(3, 6), rx = r.range(18, 70), rz = r.range(18, 60), p = ngon(...c, rx, rz, n, r.range(0, 3)), gx = r.range(-0.25, 0.25), gz = r.range(-0.25, 0.25), gf = (x, z) => 30 + (x - c[0]) * gx + (z - c[1]) * gz; city.B.at(...c); city.G.at(...c); done.push(R.slope(city, C, p, inset(p, 3.4), gf, c, Math.hypot(...c))); }
  out.say('done', done);
};
