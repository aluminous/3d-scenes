// Landmarks and parks, bridges, raised lines. The same as gen/src/cases/landmarks.rs.
{
  // a block somewhere: four uneven corners, or every third time a rounder outline
  const block = (r, i, size) => {
    const c = [r.range(-1500, 1500), r.range(-1500, 1500)], a = r.range(0, TAU), w = size * r.range(0.8, 1.3), d = size * r.range(0.8, 1.3); if (i % 3 === 2) return blob(...c, w / 2, d / 2, a, r, 0.1, 12);
    return rectPoly(c, [Math.cos(a), Math.sin(a)], w, d).map(q => [q[0] + r.range(-0.06, 0.06) * size, q[1] + r.range(-0.06, 0.06) * size]);
  };
  const build = (city, C, kinds, sizes) => kinds.forEach((kind, i) => sizes.forEach((size, j) => { const p = block(makeRng(100 + i * 10 + j), i + j, size), c = centroid(p); city.B.at(...c); city.G.at(...c); landmark(city, C, kind, p, c, {}); }));
  CASES.parks = (city, C) => build(city, C, ['pocket', 'park', 'square'], [70, 110, 260]);
  CASES.halls = (city, C) => build(city, C, ['wheel', 'stadium', 'dome'], [90, 170, 260]);
  CASES.towers = (city, C) => build(city, C, ['tower', 'crown', 'trio', 'twist', 'halo', 'basalt'], [60, 80, 110]);
  // all kinds of bridges: wide and narrow, long and short
  CASES.bridges = city => {
    const r = makeRng(43); for (const type of ['suspension', 'arch', 'cable', 'girder']) for (const [W, S, posts, piers] of [[13.5, 1, 60, 4], [13.5, 1.6, 90, 6], [7.5, 1, 40, 2], [4.4, 1, 30, 2]]) {
      const a = [r.range(-1500, 1500), r.range(-1500, 1500)], u = r.range(0, TAU), l = r.range(60, 400) * S, b = [a[0] + Math.cos(u) * l, a[1] + Math.sin(u) * l], n = r.int(24, 50), p = []; for (let i = 0; i <= n; i++) { const t = i / n; p.push([lerp(a[0], b[0], t), 0.1 + 8 * Math.sin(Math.PI * t) ** 2, lerp(a[1], b[1], t)]); }
      bridge(city, { type, deck: new Path(p), a, b, W, S, posts, piers });
    }
  };
  // an expressway and a railway over a river, streets and people
  CASES.lines = (city, C) => {
    const r = makeRng(41), D = C.D = new Field(-2688, -3088, 16, 337, 337, 300); D.stamp(-400, -2400, 300, 1900, 300); for (let i = 0; i < D.a.length; i++) D.a[i] -= 70;
    C.overWater = (x, z, m = 0) => D.at(x, z) < m; C.ground = (x, z) => { const d = D.at(x, z); return d <= 0 ? -6 + Math.max(-11, d * 0.3) : 0; };
    for (let i = 0; i < 160; i++) { const a = [r.range(-1500, 1500), 0, r.range(-1200, 1200)], b = [a[0] + r.range(-300, 300), r.range(0, 12), a[2] + r.range(-300, 300)]; street(city, [a, b], r.range(4, 13)); walk(city, [[a[0] + 20, 0, a[2]], [b[0], 0, b[2] - 20]], r.range(0.5, 2), 'block'); }
    const road = C.hway = new Path([[-2600, 22, -900], [-1200, 20, -100], [-200, 24, 300], [900, 21, -200], [1500, 18, -1400], [3800, 20, -2600]], false, 14), ring = []; for (let i = 0; i < 14; i++) { const a = i / 14 * TAU, k = 1 + r.range(-0.1, 0.1); ring.push([Math.cos(a) * 900 * k, 12.5, Math.sin(a) * 700 * k]); } const rail = C.rail = new Path(ring, true, 12);
    expressway(city, C, road, (p, d) => d > 900 && d < 1100); railway(city, C, rail, d => d > 500 && d < 700); city.stations = pickStations(C, rail, 4, p => p[0] < 700); for (const d of city.stations) station(city, C, rail, d); station(city, C, road, 700, 150, 20);
  };
}
