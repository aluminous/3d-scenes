// Houses, lots and blocks. The same as gen/src/cases/buildings.rs.
const aDirection = r => unit([0, 0], [r.range(-1, 1), r.range(-1, 1)]);   // without sines, whose last digits are not the same on both sides
const aLot = (r, i, c) => {
  const w = r.range(12, 90), d = r.range(10, 80), p = rectPoly(c, aDirection(r), w, d), k = i % 5;
  return k < 2 ? p : k === 2 ? chamfer(p, r.range(0.05, 0.4)) : k === 3 ? clipHalf(p, c[0] + w * 0.2, c[1], ...aDirection(r)) : clipHalf(chamfer(p, 0.3), c[0], c[1] + d * 0.1, ...aDirection(r));
};
CASES.buildings = (city, C) => {
  const r = makeRng(21); for (let i = 0; i < 1500; i++) { const c = [r.range(-1500, 1500), r.range(-1500, 1500)], p = aLot(r, i, c), top = r.pick([21, 42, 95, 95, 250]), h = r.range(8, top), D = r.range(0, 1) * r.range(0, 1), lod = r.pick([0, 0, 0, 0, 1, 2]); city.B.at(...c); city.G.at(...c); building(city, C, p, h, D, lod, 0); }
};
CASES.blocks = (city, C) => {
  const r = makeRng(22); for (let i = 0; i < 60; i++) { const c = [r.range(-1500, 1500), r.range(-1500, 1500)], w = r.range(60, 190), e = r.range(50, 100), p = rectPoly(c, aDirection(r), w, e), d = r.pick([300, 900, 1500, 2000, 3000, 4000]); fillBlock(city, C, p, c, d); const q = aLot(r, i, [c[0] + 200, c[1]]); fillLot(city, C, q, centroid(q), i % 3, 2, r.range(0.3, 1)); }
};
