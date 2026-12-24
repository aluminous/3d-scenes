// What describes the islands, and what is built only there. The same as gen/src/cases/islands.rs.
const describeIslands = tuned => (city, C, out) => {
  const R = PLACES.islands.make(C.rng, tuned); out.say('next', C.rng()); out.say('loops', R.loops.map(l => [l.pts, Array.from({ length: 200 }, (_, i) => l.type(i * 9, i * -7, i / 200))]));
  out.say('grids', R.grids.map(g => { const l = Array.from({ length: 60 }, (_, i) => g.map(i * 30 - 900, i * 17 - 400)); return [g.a0, g.b0, g.si, g.sj, l, Array.from({ length: 12 }, (_, i) => [g.avI(i), g.avJ(i)]).flat(), l.map(p => g.inside(...p))]; }));
  const r = makeRng(9), o = []; for (let i = 0; i < 20000; i++) { const x = r.range(-4000, 4000), z = r.range(-4500, 3500), h = r.range(0, 30), sl = r.range(0, 1), d = r.range(0, 120); o.push(R.hill(x, z, d), R.dens(x, z), R.front(x, z), +R.quay(x, z), +R.plainQuay(x, z), R.wood(x, z, h, sl, d), R.pine(x, z, h), R.field(x, z, h, sl, d)); } out.put('spots', Float64Array.from(o));
};
CASES.islands_tuned = describeIslands(true); CASES.islands_free = describeIslands(false);
const flood = C => { C.D.a.fill(-20); C.overWater = () => true; };
CASES.airport = (city, C, out) => {
  flood(C); airport(city, C, axes([-1390, -560], [Math.cos(-1.15), Math.sin(-1.15)]), 770, 262);
  const shapes = [], parked = []; city.movers.pop()({ add: g => { shapes.push(g); return { kind: shapes.length - 1 }; }, place: (m, i, p, d) => parked.push([[p[0], p[2]], [d[0], d[2]], m.kind]) });
  shapes.forEach((g, k) => out.geo(`plane${k}`, g)); out.say('parked', parked); carPark(city, axes([200, 90], [0.6, 0.8]), 1.2);
};
CASES.lagoon = (city, C) => { flood(C); lagoonHuts(city, C, [[0, 0], [40, 0], [86, 14], [128, 52], [150, 108], [146, 170]]); };
CASES.beach = (city, C) => { const r = makeRng(5), { shores } = makeShore([{ pts: blob(300, -200, 900, 700, 0.4, r, 0.3), type: x => x > 100 ? 1 : 0 }], [-4352, -4752, 16, 545, 545]); beachLife(city, C, shores[0]); beachLife(city, C, shores[0], (x, z) => z < 0, 15); };
CASES.terraces = (city, C) => L_.terraces(city, C, ngon(30, -50, 48, 40, 7), [30, -50]);
CASES.link_bridge = (city, C, out) => {
  flood(C); C.runs = Array.from({ length: 9 }, (_, i) => { const a = i * 0.7, at = r => [Math.cos(a) * r, 0.06, Math.sin(a + 0.05 * i) * r]; return { p: [at(170), at(200), at(240)], wide: i % 3 === 0, a: true, b: i % 4 === 0 }; });
  out.say('links', [[20, 10, { max: 480, S: 0.8 }], [-60, 90, { max: 520, rise: 10, reach: 700 }], [0, 0, { max: 100 }], [30, 0, { to: [30, 0], reach: 700 }]].map(([x, z, o]) => { const l = linkBridge(city, C, x, z, 'arch', { any: true, ...o }); return l && [l.deck.p, l.c, l.len, l.dir]; }));
};
