// Everything that stands about in numbers, people aside: trees, plants, cars, furniture. Each kind is
// modelled once, at up to three levels of detail, and drawn by instancing (renderer.js).
// Local frame: y up, z forward, feet or wheels at y = 0. Sizes in metres.
import { M } from './builder.js';
import { Kit, lerp, sat, S, unit, cross, dot, sub, mad, TAU } from './kit.js';
import { MODELS } from './cars.js';
import { rng } from './path.js';

const { sin, cos, abs, min, max, sqrt, hypot, PI, floor, round } = Math;

// ------------------------------------------------------------------ trees. A crown is a cluster of
// puffs on branches; each puff is a shell of leaf cards that take their light from its round shape
const TREES = {
  plane: { h: 12.4, bole: 3.7, rx: 4.3, ry: 4.2, puffs: 19, puff: 1.75, card: 1.12, n: 900, leaf: 0, trunk: .23, bark: 0 },
  birch: { h: 10.6, bole: 2.3, rx: 2.0, ry: 4.2, puffs: 19, puff: .98, card: .74, n: 640, leaf: 1, trunk: .12, bark: 1, hang: .7 },
  pine: { h: 14.2, bole: 8.4, rx: 3.7, ry: 2.3, puffs: 14, puff: 1.35, card: .92, n: 640, leaf: 2, trunk: .2, bark: 2, flat: .55 },
  cherry: { h: 5.6, bole: 1.6, rx: 2.5, ry: 1.9, puffs: 13, puff: 1.05, card: .74, n: 560, leaf: 4, trunk: .12, bark: 3 },
  column: { h: 12.2, bole: 1.1, rx: 1.25, ry: 5.5, puffs: 20, puff: .95, card: .74, n: 640, leaf: 1, trunk: .14, bark: 0 },
  ficus: { h: 3.5, bole: 1.25, rx: .95, ry: 1.05, puffs: 10, puff: .5, card: .46, n: 300, leaf: 0, trunk: .035, bark: 3 },
  ball: { h: 2.35, bole: 1.1, rx: .66, ry: .66, puffs: 1, puff: .66, card: .30, n: 420, leaf: 1, trunk: .04, bark: 3, tight: 1 },
};
// which leaf picture a card shows, and in whose colours: bigger cards take the picture with the smaller leaves
const far = (leaf, lod) => (leaf ? leaf : lod ? 17 : 0);
function tree(k, sp, seed, lod) {
  const R = rng(seed), T = TREES[sp], C = [R.r(-.2, .2) * T.rx * .5, T.h - T.ry, R.r(-.2, .2) * T.rx * .5], P = [], lean = [R.r(-.03, .03), R.r(-.03, .03)];
  for (let i = 0; i < T.puffs; i++) {
    if (T.tight) { P.push([...C, T.puff]); break; }
    const y = lerp(-.82, .95, (i + .5) / T.puffs) + R.r(-.08, .08), r = sqrt(max(.04, 1 - y * y)) * R.r(.62, .84), a = i * 2.39996 + R.r(-.4, .4);
    P.push([C[0] + cos(a) * r * T.rx, C[1] + y * T.ry * .80, C[2] + sin(a) * r * T.rx, T.puff * R.r(.78, 1.18) * (y > .5 ? .86 : 1)]);
  }
  const wood = (h, w = T.trunk) => [lean[0] * h, h, lean[1] * h, w], top = T.tight ? C[1] : C[1] + T.ry * .35, sides = [9, 6, 4][lod];
  const st = h => { const v = (h / T.h) ** 2; return [v, v, v, v]; };
  const bole = [[lean[0] * -.1, -.15, 0, T.trunk * 1.75], wood(.22, T.trunk * 1.22), wood(T.bole * .5, T.trunk * .98), wood(T.bole, T.trunk * .86), wood(lerp(T.bole, top, .5), T.trunk * .55), wood(top, T.trunk * .16)];
  k.pipe(lod > 1 ? [bole[0], bole[3], bole[5]] : bole, sides, M.BARK, T.bark);
  if (lod < 2 && !T.tight) P.forEach((p, i) => {
    if (lod && i % 2) return; const h0 = min(p[1] - .15, lerp(T.bole * .92, top, sat((p[1] - (C[1] - T.ry)) / (2 * T.ry)) * .8)), s = wood(h0), w = T.trunk * lerp(.46, .20, h0 / T.h);
    k.pipe([[s[0], h0, s[2], w], [lerp(s[0], p[0], .45), lerp(h0, p[1], .32), lerp(s[2], p[2], .45), w * .62], [p[0], p[1], p[2], w * .18]], lod ? 3 : 5, M.BARK, T.bark, { sway: st(p[1]) });
  });
  const n = round(T.n * [1, .30, .085][lod]), big = [1, 1.72, 3.0][lod];
  for (let i = 0; i < n; i++) {
    const q = P[i % P.length], out = unit([(q[0] - C[0]) / T.rx, (q[1] - C[1]) / T.ry, (q[2] - C[2]) / T.rx]), rv = () => { const z = R.r(-1, 1), a = R() * TAU, r = sqrt(1 - z * z); return [cos(a) * r, z, sin(a) * r]; };
    let d = rv(); if (!T.tight) d = unit(mad(d, out, .6)); const flat = T.flat || 1, e = q[3] * (T.tight ? R.r(.86, 1) : sqrt(R.r(.35, 1))), c = [q[0] + d[0] * e, q[1] + d[1] * e * flat, q[2] + d[2] * e], s = T.card * big * R.r(.74, 1.2) * .5;
    const g = unit(mad(d, rv(), T.tight ? .35 : .75)), hang = T.hang || .3; let up = unit(mad(mad(d, rv(), .7), [0, -1, 0], hang)); up = unit(mad(up, g, -dot(up, g))); const rt = cross(up, g);
    const cor = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => [0, 1, 2].map(a => c[a] + rt[a] * x * s + up[a] * y * s));
    const no = cor.map(v => unit([0, 1, 2].map(a => (v[a] - q[a]) / q[3] * .6 + out[a] * (T.tight ? 0 : .5) + (a === 1 ? .22 : 0))));
    const occ = cor.map(v => { const u = hypot((v[0] - C[0]) / T.rx, (v[1] - C[1]) / T.ry, (v[2] - C[2]) / T.rx), l = hypot(...sub(v, q)) / q[3]; return sat((T.tight ? .5 : .20 + .55 * S(.25, 1.0, u) + .28 * S(.35, 1.1, l)) + (T.tight ? .5 * S(.8, 1.1, l) : 0)) * (.78 + .22 * sat((v[1] - C[1]) / T.ry * .5 + .5)); });
    k.n4(cor, no, [[0, 0], [1, 0], [1, 1], [0, 1]], M.LEAF, floor(R() * 256), { a: occ, sway: cor.map(v => min(1, .12 + .8 * (v[1] / T.h) ** 2)), w: far(T.leaf, lod), h: s });
  }
}
// cards round a centre: the building block of small plants
function leaves(k, R, n, layer, f) { for (let i = 0; i < n; i++) { const c = f(i / n, i); k.n4(c.p, c.n, c.u || [[0, 0], [1, 0], [1, 1], [0, 1]], M.LEAF, floor(R() * 256), { a: c.a || [.35, .35, 1, 1], sway: c.s || [0, 0, .3, .3], w: layer, h: c.h || .3 }); } }
const upright = (x, y, z, a, w, h, tilt = 0) => { const c = cos(a), s = sin(a), o = tilt * h; return { p: [[x - c * w, y, z - s * w], [x + c * w, y, z + s * w], [x + c * w - s * o, y + h, z + s * w + c * o], [x - c * w - s * o, y + h, z - s * w + c * o]], n: Array(4).fill(unit([-s * tilt, .9, c * tilt])) }; };
const PLANTS = {
  bush(k, R, lod) { k.rings([[-.05, .46], [.28, .50], [.52, .34], [.62, .02]], lod ? 6 : 9, M.LEAF, 0, { w: -1 }); leaves(k, R, lod ? 26 : 96, far(R.p(.5) ? 0 : 1, lod), () => { const z = R.r(-.1, 1), a = R() * TAU, r = sqrt(1 - z * z), d = [cos(a) * r, z, sin(a) * r], c = [d[0] * .62, .1 + d[1] * .62, d[2] * .62], g = unit(mad(d, [R() - .5, R() - .5, R() - .5], .9)), s = R.r(.14, .22) * (lod ? 1.9 : 1); const rt = unit(cross([0, 1, .01], g)), up = cross(g, rt); return { p: [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => [0, 1, 2].map(q => c[q] + rt[q] * x * s + up[q] * y * s)), n: Array(4).fill(unit([d[0], d[1] + .3, d[2]])), a: Array(4).fill(.45 + .5 * z), s: Array(4).fill(.12) }; }); },
  hedge(k, R, lod) { // clipped, two metres long, a metre high
    k.slab(-.96, 0, -.32, .96, .92, .32, M.LEAF, 0, { w: -1, a: [.3, .3, .5, .5] });
    // for each face which way it looks, its middle, how far it goes to both edges and how many twigs lie side by side that way: spread evenly, they leave no holes
    const [top, side, end] = lod ? [[6, 2], [5, 2], [2, 2]] : [[12, 4], [10, 5], [3, 4]], X = [.95, 0, 0], Y = [0, .42, 0], Z = [0, 0, .33];
    for (const [d, m, x, y, [nx, ny]] of [[[0, 1, 0], [0, .95, 0], X, Z, top], [[0, .15, 1], [0, .5, .35], X, Y, side], [[0, .15, -1], [0, .5, -.35], X, Y, side], [[1, .15, 0], [.98, .5, 0], Z, Y, end], [[-1, .15, 0], [-.98, .5, 0], Z, Y, end]])
      leaves(k, R, nx * ny, 1, (t, i) => { const u = 2 * (i % nx + R()) / nx - 1, v = 2 * (floor(i / nx) + R()) / ny - 1, c = mad(mad(m, x, u), y, v), s = R.r(.13, .19) * (lod ? 1.8 : 1), g = unit(mad(d, [R() - .5, R() - .5, R() - .5], .8)), rt = unit(cross([.01, 1, .02], g)), up = cross(g, rt), o = .5 + .5 * c[1]; return { p: [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => [0, 1, 2].map(q => c[q] + rt[q] * x * s + up[q] * y * s)), n: Array(4).fill(unit(mad(d, [0, 1, 0], .3))), a: [o, o, o, o], s: [0, 0, 0, 0] }; });
  },
  fern(k, R, lod) { // each frond goes up at first and then over in an arc: how far out, how high, how open, how much it sways
    const n = lod ? 6 : 15, arc = [[0, 0, .3, 0], [.17, .3, .6, .04], [.42, .5, .85, .12], [.72, .55, .95, .22], [1, .44, 1, .35]].filter((p, j) => !lod || j % 2 === 0), m = arc.length - 1;
    for (let i = 0; i < n; i++) { const a = i / n * TAU + R.r(-.3, .3), L = R.r(.5, .85), c = cos(a), s = sin(a), w = L * .17; for (let j = 0; j < m; j++) { const [P, Q] = [arc[j], arc[j + 1]], p = [P[0] * L, .05 + P[1] * L], q = [Q[0] * L, .05 + Q[1] * L], n0 = unit([-c * (q[1] - p[1]), q[0] - p[0], -s * (q[1] - p[1])]); k.n4([[c * p[0] + s * w, p[1], s * p[0] - c * w], [c * p[0] - s * w, p[1], s * p[0] + c * w], [c * q[0] - s * w, q[1], s * q[0] + c * w], [c * q[0] + s * w, q[1], s * q[0] - c * w]], Array(4).fill(n0), [[0, j / m], [1, j / m], [1, (j + 1) / m], [0, (j + 1) / m]], M.LEAF, floor(R() * 256), { a: [P[2], P[2], Q[2], Q[2]], sway: [P[3], P[3], Q[3], Q[3]], w: 3, h: .4 }); } }
  },
  grass(k, R, lod) { leaves(k, R, lod ? 4 : 9, 6, (t, i) => { const a = i * 1.1 + R.r(-.4, .4), r = R() * .22; return { ...upright(cos(a * 3) * r, 0, sin(a * 3) * r, a, R.r(.34, .5), R.r(.75, 1.15), R.r(-.25, .25)), s: [0, 0, .75, .75] }; }); },
  flowers(k, R, lod) { leaves(k, R, lod ? 6 : 16, 8, (t, i) => { const a = R() * TAU, r = sqrt(R()) * .5; return { ...upright(cos(a) * r, 0, sin(a) * r, R() * PI, .3, R.r(.38, .58), R.r(-.3, .3)), s: [0, 0, .25, .25] }; }); },
  // hangs over an edge that runs along x, falling towards +z
  trail(k, R, lod) {
    const n = lod ? 4 : 9; for (let i = 0; i < n; i++) { const x = lerp(-.8, .8, n > 1 ? i / (n - 1) : .5) + R.r(-.1, .1), w = R.r(.3, .46), d = R.r(.5, 1.35), z = R.r(.03, .14), t = R.r(-.12, .12), q = [[x + w, 0, z + .02], [x - w, 0, z + .02], [x - w + t, -d, z + .03], [x + w + t, -d, z + .03]].map(p => p); k.n4([q[3], q[2], q[1], q[0]].map(p => p), Array(4).fill(unit([R.r(-.2, .2), .35, 1])), [[0, 0], [1, 0], [1, 1], [0, 1]], M.LEAF, floor(R() * 256), { a: [.95, .95, .8, .8], sway: [.25, .25, 0, 0], w: 5, h: .4 }); }
    leaves(k, R, lod ? 7 : 22, far(0, lod), () => { const a = R() * TAU, s = R.r(.13, .22) * (lod ? 1.6 : 1), c = [R.r(-.9, .9), R.r(.02, .26), R.r(-.16, .12)], g = unit([R() - .5, R.r(.2, 1), R.r(-.3, .8)]), rt = unit(cross([cos(a), .2, sin(a)], g)), up = cross(g, rt); return { p: [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => [0, 1, 2].map(q => c[q] + rt[q] * x * s + up[q] * y * s)), n: Array(4).fill(unit([g[0] * .5, 1, g[2] * .6 + .2])), a: Array(4).fill(.55 + c[1] * 1.6) }; });
  },
  // long arching blades, as beside the gallery in the second interior picture
  palm(k, R, lod) { const n = lod ? 7 : 17; for (let i = 0; i < n; i++) { const a = i * 2.4 + R.r(-.2, .2), L = R.r(.85, 1.35), up = R.r(.55, 1.25), c = cos(a), s = sin(a), w = R.r(.10, .15), r = [[.03, .1], [L * .32, .1 + up * .72], [L * .72, .1 + up * .86], [L, .1 + up * .55]]; for (let j = 0; j < 3; j++) { const p = r[j], q = r[j + 1], n0 = unit([-c * (q[1] - p[1]), q[0] - p[0] + .15, -s * (q[1] - p[1])]); k.n4([[c * p[0] + s * w, p[1], s * p[0] - c * w], [c * p[0] - s * w, p[1], s * p[0] + c * w], [c * q[0] - s * w, q[1], s * q[0] + c * w], [c * q[0] + s * w, q[1], s * q[0] - c * w]], Array(4).fill(n0), [[0, j / 3], [1, j / 3], [1, (j + 1) / 3], [0, (j + 1) / 3]], M.LEAF, floor(R() * 256), { a: [.35 + j * .25, .35 + j * .25, .6 + j * .2, .6 + j * .2], sway: [j * .1, j * .1, .1 + j * .1, .1 + j * .1], w: 7, h: .4 }); } } },
};

// ------------------------------------------------------------------ furniture and street things. Cloth parts from 10 up have fixed colours
const THINGS = {
  bench(k) { for (const x of [-.85, .85]) k.slab(x - .13, 0, -.24, x + .13, .40, .24, M.CLOTH, 14); for (let i = 0; i < 5; i++) k.slab(-1.15, .40, -.27 + i * .11, 1.15, .455, -.27 + i * .11 + .092, M.WOOD, 0); },
  chair(k) { // cafe chair in bent steel and ply
    for (const s of [1, -1]) { k.pipe([[s * .19, 0, .20, .011], [s * .18, .44, .17, .011], [s * .18, .45, -.17, .011], [s * .19, .82, -.24, .011]], 5, M.CLOTH, 10); k.pipe([[s * .18, .44, -.14, .011], [s * .20, 0, -.24, .011]], 5, M.CLOTH, 10); }
    k.slab(-.20, .445, -.20, .20, .465, .20, M.WOOD, 1); k.sheet([.58, .80].map((y, i) => [-.21, 0, .21].map(x => [x, y, -.205 - i * .035 - .02 * (1 - (x / .21) ** 2)])), M.WOOD, 1, { face: [0, 0, 1] }); k.sheet([.58, .80].map((y, i) => [-.21, 0, .21].map(x => [x, y, -.222 - i * .035 - .02 * (1 - (x / .21) ** 2)])), M.WOOD, 1, { face: [0, 0, -1] });
  },
  round(k) { k.rings([[0, .24], [.02, .24], [.035, .03], [.70, .025]], 14, M.CLOTH, 10, { from: [0, 0, 0] }); k.rings([[.70, .02], [.70, .38], [.735, .38]], 18, M.CLOTH, 11, { from: [0, .60, 0] }); k.disc(0, .735, 0, .38, 18, [0, 1, 0], M.CLOTH, 11); },
  parasol(k) { k.pipe([[0, 0, 0, .025], [0, 2.55, 0, .022]], 6, M.CLOTH, 14); k.rings([[0, .26], [.07, .26], [.08, .05]], 12, M.CLOTH, 14); const r = (q, y) => Array.from({ length: 8 }, (_, j) => { const a = (j + .5) / 8 * TAU; return [cos(a) * q, y, sin(a) * q]; }); for (const [f, h, z] of [[1, 0, 1], [-1, .035, .985]]) { k.sheet([r(1.52 * z, 2.12), r(1.52 * z, 2.24 - h), r(.8 * z, 2.46 - h), r(.001, 2.62 - h)], M.CLOTH, 12, { wrap: 1, from: [0, f > 0 ? 1.2 : 5, 0], uv: (p, i, j) => [j, i / 3] }); } },
  shell(k, lod) { // moulded lounge chair on a splayed steel foot
    const n = lod ? 5 : 9, G = (o, sc) => Array.from({ length: n }, (_, i) => { const t = i / (n - 1), z = lerp(.34, -.30, S(0, .62, t)) - .16 * S(.6, 1, t), y = .40 + .07 * (1 - S(0, .3, t)) - .02 + .55 * S(.45, 1, t) ** 1.2; return Array.from({ length: 7 }, (_, j) => { const u = j / 3 - 1, w = .34 * sc * (1 - .25 * t ** 3); return [u * w, y + .20 * u ** 4 * (1 - .6 * t) + o * .6, z + .12 * u * u * S(.4, 1, t) + o]; }); });
    k.sheet(G(0, 1), M.SHELL, 0, { face: [0, 1, .6] }); k.sheet(G(-.018, 1.02), M.SHELL, 0, { face: [0, -1, -.6] }); k.pipe([[0, .38, -.02, .03], [0, .16, -.02, .025]], 6, M.CLOTH, 10); for (let i = 0; i < 4; i++) { const a = i / 4 * TAU + .78; k.pipe([[0, .17, -.02, .016], [cos(a) * .30, .01, sin(a) * .30 - .02, .012]], 4, M.CLOTH, 10); }
  },
  table(k) { k.slab(-1.05, .70, -.38, 1.05, .745, .38, M.WOOD, 0); for (const x of [-.95, .95]) for (const z of [-.3, .3]) k.pipe([[x, 0, z, .016], [x, .70, z, .016]], 5, M.CLOTH, 10); k.slab(-.98, .60, -.31, .98, .64, -.29, M.CLOTH, 10); },
  slabtable(k) { k.slab(-.80, 0, -.55, .80, .10, .55, M.CLOTH, 10); k.slab(-1, .10, -.75, 1, .42, .75, M.CLOTH, 11); },
  sofa(k) { k.slab(-1.0, .05, -.38, 1.0, .20, .38, M.CLOTH, 10); for (const s of [-1, 1]) { k.slab(s < 0 ? -.98 : .02, .20, -.30, s < 0 ? -.02 : .98, .43, .40, M.CLOTH, 13); k.slab(s < 0 ? -.98 : .02, .36, -.42, s < 0 ? -.02 : .98, .82, -.20, M.CLOTH, 13); k.slab(s < 0 ? -1.16 : .98, .12, -.42, s < 0 ? -.98 : 1.16, .60, .40, M.CLOTH, 13); } },
  pot(k) { k.rings([[0, .30], [.55, .40], [.60, .41], [.60, .36], [.52, .35]], 16, M.CLOTH, 14, { from: [0, .3, 0] }); k.disc(0, .54, 0, .36, 14, [0, 1, 0], M.TYRE, 0); },
  box(k) { k.slab(-.46, 0, -.46, .46, .56, .46, M.CLOTH, 10, { open: 1 }); k.slab(-.41, .55, -.41, .41, .565, .41, M.TYRE, 0); },
  bin(k) { k.rings([[0, .20], [.02, .22], [.78, .23], [.80, .23]], 14, M.CLOTH, 10); k.rings([[.80, .235], [.92, .235], [.96, .16], [.965, .001]], 14, M.CLOTH, 12); },
  board(k) { for (const s of [1, -1]) { const P = [[-.32, .02, s * .26], [.32, .02, s * .26], [.32, 1.05, s * .03], [-.32, 1.05, s * .03]], q = s > 0 ? P : [P[1], P[0], P[3], P[2]]; k.n4(q, Array(4).fill(unit([0, .22, s])), [[0, 0], [1, 0], [1, 1], [0, 1]], M.POSTER, 40 + s, { w: .64, h: 1.05 }); } },
  // the striped post and amber globe beside a crossing
  beacon(k) { k.pipe([[0, 0, 0, .040], [0, 2.52, 0, .040]], 9, M.CLOTH, 15); k.rings([[0, .075], [.05, .075], [.07, .042]], 10, M.CLOTH, 10); k.rings([[2.50, .045], [2.55, .055], [2.575, .105], [2.66, .148], [2.76, .148], [2.85, .100], [2.885, .001]], 14, M.TAIL, 3, { from: [0, 2.70, 0] }); },
  // bus stop: a slim post, a flag that faces the traffic, a case for the timetable
  busflag(k) {
    k.pipe([[0, 0, 0, .034], [0, 2.92, 0, .034]], 8, M.CLOTH, 10); k.slab(.04, 2.36, -.012, .50, 2.90, .012, M.CLOTH, 10); k.slab(-.17, 1.02, -.052, .17, 1.60, -.036, M.CLOTH, 10); k.slab(-.17, 1.02, .036, .17, 1.60, .052, M.CLOTH, 10);
    for (const s of [1, -1]) { const F = (x0, x1, y0, y1, z, m, part) => { const a = s > 0 ? x0 : x1, c = s > 0 ? x1 : x0; k.n4([[a, y0, s * z], [c, y0, s * z], [c, y1, s * z], [a, y1, s * z]], Array(4).fill([0, 0, s]), [[0, 0], [1, 0], [1, 1], [0, 1]], m, part, { w: x1 - x0, h: y1 - y0 }); }; F(.052, .488, 2.372, 2.888, .0165, M.CLOTH, 16); F(-.15, .15, 1.04, 1.58, .057, M.CLOTH, 17); }
  },
  // a narrow boat, long enough to live in
  boat(k, lod) {
    const L = 6.6, w = z => 1.02 * (1 - S(3.9, 6.6, z) ** 2 * .94) * (1 - S(5.2, 6.6, -z) ** 2 * .35), Z = [-6.6, -6.2, -5.4, -3, 0, 3, 4.2, 5.2, 5.9, 6.4, 6.6], hull = (e, z) => [-.45, .12, .50].map((y, i) => [e * w(z) * (.86 + i * .07), y + (i ? .30 * S(3.8, 6.6, z) : 0), z]); for (const e of [1, -1]) { k.sheet(Z.map(z => hull(e, z)), M.PAINT, 13, { from: [0, 0, 0] }); k.sheet([hull(1, e * L), hull(-1, e * L)], M.PAINT, 13, { face: [0, 0, e] }); k.sheet([.52, 1.42].map((y, i) => [-4.3, 0, 3.6].map(z => [e * (.86 - i * .13), y, z])), M.PAINT, 14, { from: [0, 0, 0] }); for (let i = 0; i < 5; i++) { const z = -3.6 + i * 1.6; k.sheet([.86, 1.20].map((y, j) => [z, z + .75].map(q => [e * (.86 - .05 - j * .05 + .014), y, q])), M.BUSWIN, 20 + i, { from: [0, 0, 0], uv: (p, i, j) => [j, i], w: .75, h: .34 }); } }
    k.sheet([-4.45, 3.72].map(z => [.77, .72, 0, -.72, -.77].map(x => [x, abs(x) > .75 ? 1.42 : abs(x) > .5 ? 1.47 : 1.54, z])), M.PAINT, 15, { face: [0, 1, 0] }); for (const e of [1, -1]) k.n4((e > 0 ? [[-.863, .5, 3.6], [.863, .5, 3.6], [.724, 1.46, 3.6], [-.724, 1.46, 3.6]] : [[.863, .5, -4.3], [-.863, .5, -4.3], [-.724, 1.46, -4.3], [.724, 1.46, -4.3]]), Array(4).fill([0, 0, e]), [[0, 0], [1, 0], [1, 1], [0, 1]], M.PAINT, 14, { w: 1.6, h: .9 });
    k.sheet(Z.map(z => [1, 0, -1].map(x => [x * w(z) * .992, .46 + .30 * S(3.8, 6.6, z), z])), M.WOOD, 0, { face: [0, 1, 0] }); k.pipe([[.4, 1.5, 1.2, .05], [.4, 1.86, 1.2, .05]], 7, M.CHROME, 0); k.pipe([[0, .5, -5.2, .02], [.1, 1.1, -5.9, .02]], 5, M.CHROME, 0);
  },
};

// ------------------------------------------------------------------ the list. reach: metres at which each level gives way to the next
const LIST = {}, def = (name, reach, make, o = {}) => { LIST[name] = { reach, make, ...o }; };
for (const sp in TREES) { const small = sp === 'ficus' || sp === 'ball'; for (let v = 0; v < (small ? 1 : sp === 'plane' ? 3 : 2); v++) def(sp + v, small ? [30, 90, 210] : [52, 170, 1100], (k, l) => tree(k, sp, 100 + v * 17 + sp.length * 31, l), { shade: 3 }); }
for (const p in PLANTS) for (let v = 0; v < (p === 'bush' ? 2 : 1); v++) def(p + v, [26, p === 'trail' || p === 'bush' ? 210 : 130], (k, l) => PLANTS[p](k, rng(700 + v * 9 + p.length), l), { shade: 1 });
for (const m of MODELS) def(m.name, m.reach, m.make, { shade: 2 });
for (const t in THINGS) def(t, t === 'boat' ? [60, 330] : t === 'shell' ? [20, 100] : [130], (k, l) => THINGS[t](k, l), { shade: t === 'boat' ? 2 : 1 });

export const KINDS = Object.keys(LIST), KIND = Object.fromEntries(KINDS.map((n, i) => [n, i])), INFO = KINDS.map(n => LIST[n]);
// name with a variant picked from r: any('plane', R) may give plane2
const VAR = {}; for (const n of KINDS) { const m = /^([a-z]+)(\d)$/.exec(n); if (m) (VAR[m[1]] ||= []).push(KIND[n]); }
export const any = (name, r) => (VAR[name] ? VAR[name][floor(r * VAR[name].length)] : KIND[name]);

export function buildProps() {
  return INFO.map(p => p.reach.map((_, l) => { const k = new Kit(), clear = k.model(p.make, l); return { ...k.done(), clear, r: hypot(...[0, 1, 2].map(a => max(abs(k.min[a]), abs(k.max[a])))) }; }));
}
