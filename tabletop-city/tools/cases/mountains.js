// The mountains: the lie of the land, and single builders. The same as gen/src/cases/mountains.rs.
CASES.mountainPlace = (city, C, out) => {
  [true, false, false].forEach((tuned, i) => {
    const R = PLACES.mountains.make(C.rng, tuned), X = { E: (x, z) => R.hill(x, z, 300) }; R.lines(city, X); const r = makeRng(50 + i), spots = [];
    for (let k = 0; k < 6000; k++) { const x = r.range(-3600, 3600), z = r.range(-4300, 2900), h = R.hill(x, z, 300); spots.push(x, z, h, R.dens(x, z), R.front(x, z), R.firm(x, z), R.pine(x, z, h), R.wood(x, z, h, 0.1, 200), R.field(x, z, h, 0.07, 80), X.hway.dist(x, z), X.rail.dist(x, z)); } out.put(`spots${i}`, Float64Array.from(spots));
    R.loops.forEach((l, k) => out.say(`loop${i}.${k}`, [l.pts, l.pts.map(p => l.type(p[0], p[1], 0)), l.step || 16]));
    R.grids.forEach((g, k) => { const o = []; for (let q = 0; q < 1500; q++) { const a = r.range(-1150, 950), b = r.range(-770, 560), [x, z] = g.map(a, b); o.push(x, z, g.inside(x, z) ? 1 : 0); } out.put(`streets${i}.${k}`, Float64Array.from(o)); out.say(`grid${i}.${k}`, [g.a0, g.b0, g.si, g.sj, Array.from({ length: 30 }, (_, i) => [+g.avI(i), +g.avJ(i)]), g.half, g.wide, g.brick || null]); });
    out.say(`lines${i}`, [R.road.p, R.track.p]);
  });
};
// steep open country
const STEEP = (x, z) => 70 + 60 * Math.sin(x / 210 + 0.4) + 25 * Math.cos(z / 130 + x / 300) + 4 * Math.sin(z / 31), climb = C => { C.ground = C.E = STEEP; }, kept = (C, out) => out.say('keep', C.keep.map(k => [[k[0], k[1], k[2]], k[3] === 'inn']));
CASES.mountainWater = (city, C, out) => {
  climb(C); const r = makeRng(8); for (let i = 0; i < 5; i++) { const a = r.range(-3, 3), x = r.range(-900, 900), z = r.range(-900, 900), f = axes([x, z], [Math.cos(a), Math.sin(a)]); waterfall(city, C, Array.from({ length: 4 + i % 2 }, (_, k) => f(k * 70, r.range(-20, 20))), 9 + i, 14 + 2 * i); plume(city, C, f(-20, 200), f(40 + 4 * i, 210), 12 + i, 25); } kept(C, out);
};
CASES.mountainDam = (city, C) => { climb(C); archDam(city, C, [-262, -420], [190, -330], { top: 190, foot: 60, basin: [[60, -700], [240, -900], [60, -1200], [-300, -1100], [-340, -760]] }); };
// outlines of blocks: from four to seven corners, of all sizes
const outline = (r, i) => { const c = [r.range(-1200, 1200), r.range(-1200, 1200)], rx = r.range(40, 90), rz = r.range(34, 70), p = ngon(...c, rx, rz, 4 + i % 4, r.range(0, 3)); return [p, centroid(p)]; };
CASES.mountainHouses = (city, C, out) => {
  climb(C); const r = makeRng(12), gf = STEEP; for (let i = 0; i < 12; i++) { const x = r.range(-900, 900), z = r.range(-900, 900), a = r.range(-3, 3); chalet(city, C, x, z, a, r.range(0.9, 1.7), gf); } for (let i = 0; i < 16; i++) chaletBlock(city, C, outline(r, i)[0], i % 3 === 0 ? () => 0.4 : gf); lookout(city, C, 200, 300, 0.7); lookout(city, C, -500, 100, -2.2);
  C.built = new Field(-2688, -3088, 16, 337, 337, 0); C.built.a.forEach((_, i, a) => { a[i] = i % 7 < 2 ? 1 : 0; }); hamlets(city, C, 40, (x, z) => x + z < 1500); C.D.a.fill(-20); coveredBridge(city, [-30, 14], [31, 40]); C.D.a.fill(9); coveredBridge(city, [100, 14], [80, 90]); kept(C, out);
};
// a railway above streets and footpaths, over land and water, and roads that begin near a street or far from all
CASES.mountainRoads = (city, C, out) => {
  climb(C); const r = makeRng(21); for (let i = 0; i < 90; i++) { const x = r.range(-900, 900), z = r.range(-500, 500), a = r.range(-3, 3), l = r.range(60, 300), y = r.range(0, 90), b = [x + Math.cos(a) * l, y + r.range(-3, 3), z + Math.sin(a) * l]; street(city, [[x, y, z], b], r.range(4, 10)); walk(city, [[x + 30, y, z], [b[0], b[1], b[2] + 40]], r.range(0.8, 2), 'block'); }
  const track = new Path([[-900, 96, -200], [-400, 90, 60], [0, 84, 20], [500, 92, -90], [900, 88, 200]], false, 11); stoneArches(city, C, track, 60, 800); C.overWater = () => true; stoneArches(city, C, track, 1000, 1010); stoneArches(city, C, track, 1100, 1500); C.overWater = () => false;
  for (let k = 0; k < 6; k++) { let x0 = r.range(-700, 700); const z0 = r.range(-400, 400), a0 = r.range(-3, 3); if (k === 5) x0 = 5000; passRoad(city, C, new Path(Array.from({ length: 7 }, (_, i) => { const l = i * 60, a = a0 + i * 0.2, x = x0 + Math.cos(a) * l, z = z0 + Math.sin(a) * l; return [x, STEEP(x, z) + 2, z]; }), false, 7)); } kept(C, out);
};
// the landmarks, on blocks of many shapes, with the water now on one side and now on the other
CASES.mountainSights = (city, C) => {
  const D = C.D = new Field(-4352, -4752, 16, 545, 545, 0), r = makeRng(31); D.a.forEach((_, i, a) => { a[i] = 100 * Math.sin((-4352 + (i % 545) * 16) / 150) + 80 * Math.cos((-4752 + Math.floor(i / 545) * 16) / 170); });
  for (let i = 0; i < 5; i++) { const q = [0, 1, 2].map(k => { const [p, c] = outline(r, i + k), size = r.range(1, 1.9), w = r.range(-0.2, 0.2); return [p.map(q => [c[0] + (q[0] - c[0]) * size, c[1] + (q[1] - c[1]) * (size + w)]), c]; }), o = i % 2 ? {} : { gate: 0.95 + i, az: 0.5 }; L_.hotel(city, C, ...q[0]); L_.citadel(city, C, ...q[1], i === 3 ? undefined : { o }); L_.saddle(city, C, ...q[2]); }
};
// what fills the blocks, level and sloping, away from the middle of the town
CASES.mountainBlocks = (city, C, out) => {
  const R = PLACES.mountains.make(C.rng, true), r = makeRng(77), sloped = []; for (let i = 0; i < 60; i++) { const [p, c] = outline(r, i), d = r.range(0, 3000); if (R.dens(...c) > 0.36) sloped.push(R.slope(city, C, p, p, () => 0, c, d)); else if (i % 2 === 0) R.block(city, C, p, c, d); else sloped.push(R.slope(city, C, p, p, STEEP, c, d)); } out.say('sloped', sloped);
};
