// The shared base: polygons, curves, noise, shapes. The same as gen/src/cases/base.rs.
CASES.numbers = (city, C, out) => {
  const r = makeRng(12345), o = [], H = THREE.DataUtils.toHalfFloat;
  for (let i = 0; i < 2000; i++) { const x = r.range(-3000, 3000), y = r.range(-3000, 3000); o.push(x, hash2(x, y), noise2(x / 99, y / 77), pnoise(x / 60, y / 70), rolling(x / 500, y / 500), ridged(x / 700, y / 600), r.int(-3, 9), Math.sin(x), Math.cos(y), Math.atan2(x, y), Math.exp(x / 1000), Math.hypot(x, y), Math.pow(Math.abs(x), 1.3), Math.round(x / 10), r.pick([1, 5, 9]), r.weighted([[1, 3], [2, 5], [7, 0.4]]), H(x / 360), H(x * y * 1e-12)); }
  out.put('numbers', Float64Array.from(o)); const polys = [];
  for (let i = 0; i < 60; i++) { const c = [r.range(-900, 900), r.range(-900, 900)], n = 4 + i % 7, rx = r.range(20, 90), rz = r.range(20, 90), p = ngon(...c, rx, rz, n), q = fitRect(p), b = obb(p); polys.push([inset(p, 6), grow(p, 3), scalePoly(p, 0.8), centroid(p), polyArea(p)], [chamfer(p, 0.2), rectPoly(q.c, q.u, q.w, q.d), rectPoly(b.c, b.u, b.w, b.d), [insidePoly(p, c[0] + 15, c[1]) ? 1 : 0, insideAny(p, c[0], c[1] + 40) ? 1 : 0], q.w]); for (const s of subdivide(p, 900, r)) polys.push([tidy(s), clipHalf(s, ...c, 0.6, 0.8), [], [0, 0], 0]); } out.say('polys', polys);
};
CASES.paths = (city, C, out) => {
  const r = makeRng(77), list = []; for (let k = 0; k < 24; k++) { const n = 3 + k % 6, p = Array.from({ length: n }, () => [r.range(-900, 900), r.range(0, 60), r.range(-900, 900)]), c = k < 12 ? new Path(p, k % 2 === 1, 9 + k) : new Path(p), o = Array.from({ length: 12 }, () => { const d = r.range(-50, c.len + 50); return [c.at(d), c.dir(d)]; }), near = c.dist(r.range(-900, 900), r.range(-900, 900)); list.push([c.p, c.s, c.len, o, near]); } out.say('paths', list);
  const tri = []; for (let k = 0; k < 40; k++) { const p = blob(10 * k, -40, 90, 60, r.range(0, 3), r, 0.5, 12 + k * 2); tri.push([THREE.ShapeUtils.triangulateShape(p.map(q => new THREE.Vector2(...q)), []).flat(), p]); } out.say('triangles', tri);
};
CASES.shapes = city => {
  const r = makeRng(3), B = city.B; for (let i = 0; i < 40; i++) {
    const c = [r.range(-1200, 1200), r.range(-1200, 1200)], rx = r.range(12, 40), rz = r.range(12, 40), p = ngon(...c, rx, rz, 3 + i % 8, 0.3 * i), tint = jitter(r, [180, 160, 140]), L = [LAYER.GLASS, LAYER.STONE, LAYER.SHOP, LAYER.BRICK][i % 4], m = M(L, tint, r.int(0, 255), 0, 0, 240), q = { ...m, L: LAYER.STONE, tone: 250 }; B.at(...c); if (i % 5 === 0) B.level(r.range(1, 30)); const h = r.range(9, 60);
    B.walls(p, 0, h, m); B.walls(grow(p, -2), h, h + 1.2, q, true); B.cap(p, h, q); B.ring(p, grow(p, -2), h + 1.2, q); B.under(p, 0.2, q); B.prism(grow(p, -4), h, h + 5, m); B.prism(grow(p, -7), h + 5, h + 9, m, q); B.roof(grow(p, 3), h + 12, m, q); B.roof(grow(p, 6), h + 14, m, q, 2.2, 0.7); B.loft(p, grow(p, -5), h + 20, h + 40, m);
    B.box(c, [0.6, 0.8], 10, 6, h + 40, h + 48, m); B.box(c, [0.8, -0.6], 9, 5, h + 48, h + 52, m, q); B.beam([c[0], h + 50, c[1]], [c[0] + 9, h + 60, c[1] - 4], 0.7, q); B.beam([c[0], h + 50, c[1]], [c[0], h + 70, c[1]], 1.7, q, 0.4); B.lathe(...c, [[6, h + 70], [7, h + 74], [2, h + 80], [0.1, h + 90]], 14, m); B.lathe(...c, [[6, h + 90], [4, h + 99]], 9, q, 1.4, 0.7, 0.4);
    shopBase(B, p, m); ledge(B, p, h * 0.5, 0.8, 0.4, q); gable(B, c, [0.6, 0.8], r, 12, 18, [0.8, -0.6], h * 0.7, m, q); const concave = blob(...c, 60, 40, 0.5, r, 0.5, 20); concave.convex = false; B.cap(concave, h + 100, q); B.level(0);
    const path = new Path([[c[0], 9, c[1]], [c[0] + 160, 14, c[1] + 40], [c[0] + 260, 10, c[1] - 90]], false, 12); B.sweep(path, [[-3, 0], [3, 0], [3, 1.2], [-3, 1.2]], q); B.ribbon(path, 7, 0.3, m); chunked(B, path, [[-3, 4], [3, 4], [0, 6.2]], q, 6); chunkRibbon(B, path, 5, 2.3, m);
  }
};
CASES.shore = (city, C, out) => {
  const r = makeRng(5), a = blob(300, -200, 900, 700, 0.4, r, 0.3), b = blob(-1700, 900, 400, 300, 1.4, r, 0.2, 30), { D, T, shores } = makeShore([{ pts: a, type: (x, z, t) => x > 700 ? 1 : z < -500 && t > 0.2 ? 2 : 0 }, { pts: b, type: () => 1 }], [-4352, -4752, 16, 545, 545]); out.put('d', D.a); out.put('t', T.a);
  out.say('shores', shores.map(s => [s.P, Array.from({ length: Math.ceil(s.n / 7) }, (_, i) => s.at(i * 7 - 30, 24))])); const cut = []; for (let i = 0; i < 60; i++) { const c = shores[0].at(i * 5, 30), p = rectPoly(c, [0.6, 0.8], 90, 60), x = shoreCross(shores[0].at(i * 5, 90), shores[0].at(i * 5, -60), D, 12); cut.push([cutToShore(p, D, 20), x, D.at(...c), D.near(...c), D.grad(...c)]); } out.say('cuts', cut);
};
