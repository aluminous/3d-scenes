// The great hall, after the two interior pictures: three storeys of galleries round a sky-lit void,
// red carpet, flagstones, a stair up to a planted landing. The avenue runs straight through it.
// It is a cross-section drawn out along the path. o is metres from the centre line, y metres up.
import { L, hash, pathX, pathDX } from './path.js';
import { M, WORDS, trade } from './builder.js';
import { KIND, any } from './props.js';
import { sitter, leaner } from './people.js';

const { min, max, abs, sign, exp, sqrt, floor, round, atan, PI, hypot } = Math, sat = v => min(1, max(0, v));
export const FLOOR = .17, EDGE = [6.8, 7.4, 8.0], LEVEL = [4.4, 8.6, 12.8], WALL = 12.6, SLAB = .55, DROP = .4, PAR = 1.1, TOP = 17, GLASS = 18.4, SKYX = 8.4, LONG = 2 * L;
const ROW = WALL - 1.2, ceil_ = l => (l > 2 ? TOP : LEVEL[l] - SLAB); // l counts storeys from the floor up

// ------------------------------------------------------------------ light. The section is solved once
// as a flat radiosity problem: sky through the roof lights in one channel, lamps in the other
let solved = null;
function solve() {
  const cm = v => round(v * 100) / 100, B = [], box = (...v) => { const [x0, y0, x1, y1] = v.slice(0, 4).map(cm), a = v[4]; B.push({ x0, y0, x1, y1, a }); if (x0 > 0) B.push({ x0: -x1, y0, x1: -x0, y1, a }); };
  box(-16, -2, 16, FLOOR, .30); box(WALL, -2, 16, 21, .24); box(SKYX, TOP, 16, 21, .42);
  LEVEL.forEach((y, l) => { box(EDGE[l] + .1, y - SLAB, WALL + 1, y, .34); box(EDGE[l], y - SLAB - DROP, EDGE[l] + .3, y + PAR, .5); });
  const inside = (x, y) => B.some(b => x > b.x0 && x < b.x1 && y > b.y0 && y < b.y1);
  // nearest solid along a ray, as a key into the table of face radiances; -1 for the sky
  const D = .6, cast = (x, y, dx, dy) => {
    const ix = 1 / (dx || 1e-9), iy = 1 / (dy || 1e-9); let t = 1e9, w = -1, f = 0;
    for (let i = 0; i < B.length; i++) { const b = B[i], a = (b.x0 - x) * ix, c = (b.x1 - x) * ix, d = (b.y0 - y) * iy, e = (b.y1 - y) * iy, tx = min(a, c), ty = min(d, e), n = max(tx, ty), q = min(max(a, c), max(d, e)); if (n < q && n > 1e-4 && n < t) { t = n; w = i; f = tx > ty ? (dx > 0 ? 0 : 1) : dy > 0 ? 2 : 3; } }
    if (w < 0) return y + dy * 1e3 > TOP ? -1 : -2; const b = B[w]; return ((w * 4 + f) << 8) | floor((f < 2 ? y + dy * t - b.y0 : x + dx * t - b.x0) / D);
  };
  const lamps = []; for (let l = 0; l < 4; l++) for (const s of [1, -1]) for (const o of [ROW, l < 3 ? EDGE[l] + 1.5 : 0]) if (o) lamps.push([s * o, ceil_(l) - .05, .62, 9]);
  for (const s of [1, -1]) lamps.push([s * 4.2, TOP - .45, 3.4, 24]);
  const direct = (x, y, nx, ny) => { let e = 0; for (const [a, c, power, reach] of lamps) { const dx = a - x, dy = c - y, r = hypot(dx, dy); if (dy < .05 || r > reach) continue; const cs = (dx * nx + dy * ny) / r, ct = dy / r; if (cs <= 0 || ct < .45) continue; const h = cast(x, y, dx / r, dy / r), hit = h >= 0 ? B[h >> 10] : null; if (hit) { const X = [(hit.x0 - x) / (dx / r || 1e-9), (hit.x1 - x) / (dx / r || 1e-9)], Y = [(hit.y0 - y) / (dy / r), (hit.y1 - y) / (dy / r)], t = max(min(...X), min(...Y)); if (t < r - .12) continue; } e += cs * ((ct - .45) / .55) ** .8 * power / (r + .25); } return e; };
  const SKY = .60, table = new Map(), P = [];
  B.forEach((b, i) => { for (let f = 0; f < 4; f++) { const n = [[-1, 0], [1, 0], [0, -1], [0, 1]][f], len = f < 2 ? b.y1 - b.y0 : b.x1 - b.x0; for (let k = 0; k * D < len; k++) { const u = min(len - .01, (k + .5) * D), x = f < 2 ? (f ? b.x1 : b.x0) + n[0] * .02 : b.x0 + u, y = f < 2 ? b.y0 + u : (f === 3 ? b.y1 : b.y0) + n[1] * .02; if (inside(x, y) || abs(x) > 14 || y > 20 || y < 0) continue; const p = { a: b.a, sky: 0, lamp: 0, d: direct(x, y, ...n), h: rays(x, y, ...n) }; table.set(((i * 4 + f) << 8) | k, p); P.push(p); } } });
  function rays(x, y, nx, ny) { const h = []; for (let i = 0; i < 40; i++) { const s = (i + .5) / 20 - 1, c = sqrt(1 - s * s); h.push(cast(x, y, nx * c - ny * s, ny * c + nx * s)); } return h; }
  const sum = h => { let a = 0, b = 0; for (const k of h) { if (k === -1) a += SKY; else if (k >= 0) { const p = table.get(k); if (p) { a += p.sky; b += p.lamp; } } } return [a / h.length, b / h.length]; };
  for (let it = 0; it < 7; it++) { const n = P.map(p => sum(p.h)); P.forEach((p, i) => { p.sky = p.a * n[i][0]; p.lamp = p.a * (n[i][1] + p.d); }); }
  // light falling on a small face at o, y. all: include the lamps themselves, for things without a scallop of their own.
  // Worked out for the nearest centimetre: neither who asks first nor the last digit of a sine may decide whether a corner is inside a wall
  const memo = new Map();
  return solved = (o, y, no, ny, all) => {
    o = cm(o); y = cm(y); no = round(no * 20) / 20; ny = round(ny * 20) / 20; if (abs(o) === WALL) o -= sign(o) * .01; // the sky does not shine through the back wall
    const key = `${o},${y},${no},${ny},${all ? 1 : 0}`; let r = memo.get(key); if (r) return r;
    const f = hypot(no, ny); let x = o, Y = y, ok = false;
    for (const t of [.04, .18, .4, .8]) { x = o + no * t; Y = y + ny * t; if (!inside(x, Y)) { ok = true; break; } } if (!ok) for (const [a, c] of [[-.3, .3], [-.3, -.3], [-.8, .5], [-1.4, 0], [0, .9]]) { x = o + (o > 0 ? a : -a); Y = y + c; if (!inside(x, Y)) break; }
    let a = [0, 0]; if (f > .3) { a = sum(rays(x, Y, no / f, ny / f)); if (all) a[1] += direct(x, Y, no / f, ny / f); }
    if (f < .95) { const h = []; for (let i = 0; i < 48; i++) { const q = (i + .5) / 48 * 2 * PI; h.push(cast(x, Y, Math.cos(q), Math.sin(q))); } const c = sum(h), k = f * f; a = [a[0] * k + c[0] * (1 - k), a[1] * k + (c[1] + (all ? .10 : .02)) * (1 - k)]; }
    memo.set(key, a); return a;
  };
}

// ------------------------------------------------------------------ one half of the hall, 64 m
// kit: the tools of city.js that the outside of the building needs
export function hallChunk(b, R, i, half, at, { vol, opts, foot }) {
  const z0 = i * L, start = half === 1 ? z0 : z0 - L, Z = z => z0 + z - start, lum = solved || solve(), N = 16, dz = L / N, off = ((z0 % 3072) + 3072) % 3072;
  const LAND = [[38.2, 44.4, 1], [108.4, 114, 1]], HIGH = [[19, 22.6], [78, 82]];
  // chunk coordinates in, light out: daylight also comes in at the open ends, and bridges keep some of it off
  const bake = (x, y, z, nx, ny, nz, all) => {
    const s = pathDX(z0 + z), n = 1 / hypot(1, s), o = (x - pathX(z0 + z)) * n, no = nx * n - nz * s * n, na = nx * s * n + nz * n, q = Z(z), l = lum(o, y, no, ny, all), e0 = exp(-max(0, q) / 7.5), e1 = exp(-max(0, LONG - q) / 7.5), low = y < 12.4 ? 1 : .35;
    let sky = l[0] * (1 - .55 * exp(-max(0, min(q, LONG - q)) / 5)); if (abs(o) < 9) for (const [a, c, k] of [...LAND.map(v => [v[0], v[1], LEVEL[0]]), ...HIGH.map(v => [v[0], v[1], LEVEL[2]])]) if (y < k - .3) sky *= 1 - .62 * exp(-(k - y) / 10) * sat(1 - max(a - q, q - c, 0) / 2.4);
    sky += low * (e0 * (.22 + .5 * max(0, -na)) + e1 * (.22 + .5 * max(0, na))); return [min(1, sky), min(1, l[1] * 1.0)];
  };
  b.bake = bake;
  // ---- tools
  const G = (o, z) => at(o, z0 + z), T = 41;
  // a face drawn out between za and zb from section point (o0, y0) to (o1, y1); solids run counter-clockwise
  const E = (o0, y0, o1, y1, za, zb, mat, seed, o = {}) => {
    const flat = abs(o1 - o0) > abs(y1 - y0), A = G(o0, za), B = G(o1, za), C = G(o1, zb), Dd = G(o0, zb), r = o.row, w = (oo, y) => [abs(abs(oo) - ROW), r - y];
    if (r) b.row = flat ? [w(o0, y0), w(o1, y1), w(o1, y1), w(o0, y0)] : [w(o1, y1), w(o1, y1), w(o0, y0), w(o0, y0)];
    if (flat) b.q([A[0], y0, A[1], B[0], y1, B[1], C[0], y1, C[1], Dd[0], y0, Dd[1]], o0, off + za, o1, off + zb, -(o.pw || 4), -(o.ph || 4), mat, seed, 0, 0, 0, 0, o.a ?? 1, o.b ?? 1, o.b ?? 1, o.a ?? 1);
    else b.q([B[0], y1, B[1], C[0], y1, C[1], Dd[0], y0, Dd[1], A[0], y0, A[1]], off + za, y1, off + zb, y0, -(o.pw || 4), -(o.ph || 4), mat, seed, 0, 0, 0, 0, o.b ?? 1, o.b ?? 1, o.a ?? 1, o.a ?? 1);
    b.row = null;
  };
  const Es = (s, o0, y0, o1, y1, za, zb, mat, seed, o = {}) => (s > 0 ? E(o0, y0, o1, y1, za, zb, mat, seed, o) : E(-o1, y1, -o0, y0, za, zb, mat, seed, { ...o, a: o.b, b: o.a })); // the mirror image
  const put = (o, z, f, yaw = 0) => { const p = G(o, z); b.push(p[0], 0, p[1], atan(pathDX(z0 + z)) + yaw); f(); b.pop(); };
  // the back wall of a gallery between za and zb, as a frame to hang doors and pictures on
  const back = (s, za, zb, y0, y1) => { const A = G(s * WALL, s > 0 ? za : zb), B = G(s * WALL, s > 0 ? zb : za); return b.frame(A[0], A[1], B[0], B[1], y0, y1, y1 + 9); };
  const wall = (F, row, u0, u1, v0, v1, d, mat, seed, o = {}) => { const y = v => row - F.y0 - v; b.row = [[1.2 - d, y(v0)], [1.2 - d, y(v0)], [1.2 - d, y(v1)], [1.2 - d, y(v1)]]; b.r(F, u0, u1, v0, v1, d, mat, seed, o); b.row = null; };
  const sheet = (F, row, u0, u1, v0, v1, d, mat, seed) => { const y = v => row - F.y0 - v, P = (u, v) => [F.ax + F.tx * u + F.nx * d, F.y0 + v, F.az + F.tz * u + F.nz * d]; if (row) b.row = [[1.2, y(v0)], [1.2, y(v0)], [1.2, y(v1)], [1.2, y(v1)]]; b.q([...P(u0, v0), ...P(u1, v0), ...P(u1, v1), ...P(u0, v1)], 0, 0, 1, 1, u1 - u0, v1 - v0, mat, seed); b.row = null; };
  const copper = (200 + R.i(0, 50)) / 256, dark = R.pick([4, 2, 5]), ink = k => ([1, 3, 5, 7, 8, 10, 12][k] + .5) / 256;

  // ---- floor, galleries, roof
  for (let k = 0; k < N; k++) {
    const za = k * dz, zb = za + dz, q = Z(za);
    const X = [0, 1.55, 3.4, 5.4, 7.2, 9.6, WALL + .1]; for (let j = 0; j < X.length - 1; j++) for (const s of [1, -1]) Es(s, X[j + 1], FLOOR, X[j], FLOOR, za, zb, M.FLOOR, half === 1 ? .5 / 256 : 1.5 / 256, { row: X[j] > 5 ? ceil_(0) : 0 });
    for (const s of [1, -1]) for (let l = 0; l < 3; l++) {
      const e = EDGE[l], y = LEVEL[l], y1 = y - SLAB, sd = hash(k >> 1, i * 9 + l * 3 + s), up = ceil_(l + 1), mid = (e + WALL) / 2;
      Es(s, e + .3, y1, mid, y1, za, zb, M.SOFFIT, sd, { pw: 4, ph: 2.4, a: .55, b: .85 }); Es(s, mid, y1, WALL, y1, za, zb, M.SOFFIT, sd, { pw: 4, ph: 2.4, a: .85, b: .6 });
      Es(s, e, y + PAR, e, y1 - DROP, za, zb, M.BOARD, sd, { pw: [8, 4, 5.333][l], ph: PAR + SLAB + DROP });
      Es(s, e, y1 - DROP, e + .3, y1 - DROP, za, zb, M.CAST, .3); Es(s, e + .3, y1 - DROP, e + .3, y1, za, zb, M.CAST, .3, { b: .6 });
      Es(s, e + .3, y + PAR, e, y + PAR, za, zb, M.CAST, .4); Es(s, e + .3, y, e + .3, y + PAR, za, zb, M.BOARDH, sd + .2, { ph: PAR, row: up, a: .6 });
      Es(s, mid, y, e + .3, y, za, zb, l ? M.FLOOR : M.CARPET, .01, { row: up, b: .7 }); Es(s, WALL, y, mid, y, za, zb, l ? M.FLOOR : M.CARPET, .01, { row: up, a: .7 });
      const A = G(s * (e + .15), za), B = G(s * (e + .15), zb); b.stick(A[0], y + PAR + .13, A[1], B[0], y + PAR + .13, B[1], .028, .028, M.METAL, 5); if (k % 2) b.stick(A[0], y + PAR, A[1], A[0], y + PAR + .13, A[1], .014, .014, M.METAL, 3);
    }
    for (const s of [1, -1]) {
      Es(s, SKYX, TOP, WALL, TOP, za, zb, M.SOFFIT, .4, { pw: 4, ph: 2.4, b: .7 }); Es(s, SKYX, GLASS + .5, SKYX, TOP, za, zb, M.BOARDH, .6, { ph: 1.9 });
      // lamps in the ceilings
      for (let l = 0; l < 4; l++) for (const o of l < 3 ? [ROW, EDGE[l] + 1.5] : [ROW]) put(s * o, za + dz / 2, () => { b.box(-.21, ceil_(l) - .03, -.21, .21, ceil_(l) + .1, .21, M.CAST, .5, { mask: 15 }); b.q([-.17, ceil_(l) - .032, -.17, .17, ceil_(l) - .032, -.17, .17, ceil_(l) - .032, .17, -.17, ceil_(l) - .032, .17], 0, 0, 1, 1, .34, .34, M.DOWNLIGHT, .5); });
    }
    // beams between the roof lights, and the glass, which only keeps the rain off
    if (q > 5 && q < LONG - 5) put(0, za, () => { b.box(-SKYX, TOP - .1, -.2, SKYX, GLASS, .2, M.BOARDH, hash(k, i), { mask: 37, pw: 4.2, ph: 1.5 }); for (const x of [-4.2, 4.2]) { b.box(x - .2, TOP - .45, -.2, x + .2, TOP - .1, .2, M.METAL, .5, { mask: 15 }); b.q([x - .18, TOP - .45, -.18, x + .18, TOP - .45, -.18, x + .18, TOP - .45, .18, x - .18, TOP - .45, .18], 0, 0, 1, 1, .36, .36, M.DOWNLIGHT, .5); } });
    for (const o of [-4.2, 0, 4.2]) { const A = G(o, za), B = G(o, zb); b.stick(A[0], GLASS, A[1], B[0], GLASS, B[1], .05, .05, M.METAL, 4); }
    b.bake = null; E(SKYX, GLASS + .1, -SKYX, GLASS + .1, za, zb, M.ROOF, .5);
    for (const s of [1, -1]) { Es(s, WALL + 5, GLASS + .5, SKYX, GLASS + .5, za, zb, M.PEBBLE, .5, { pw: 6, ph: 6 }); Es(s, WALL + 5, 0, WALL + 5, GLASS + .5, za, zb, M.BOARD, hash(k >> 1, i + 5), { pw: 8, ph: 4.6 }); } b.bake = bake;
  }

  // ---- back walls, in bays of eight metres
  for (let k = 0; k < 8; k++) for (const s of [1, -1]) {
    const za = k * 8, zb = za + 8;
    for (let l = 0; l < 4; l++) {
      const y0 = l ? LEVEL[l - 1] : FLOOR, y1 = ceil_(l), F = back(s, za, zb, y0, y1), w = F.len, h = y1 - y0, u = R(), sd = R(), frames = (n, c) => { for (let j = 0; j < n; j++) { const m = c + (j - (n - 1) / 2) * 1.9, pw = R.r(.42, .56), v = 1.05; sheet(F, y1, m - pw, m + pw, v, v + pw * 2 * 1.42, .035, M.POSTER, R()); } };
      const pier = c => { b.on(F); const P = (d, x, v) => [F.ax + F.tx * x + F.nx * d, F.y0 + v, F.az + F.tz * x + F.nz * d]; for (const [x0, d0, x1, d1] of [[c - .35, 0, c - .35, .32], [c - .35, .32, c + .35, .32], [c + .35, .32, c + .35, 0]]) { b.row = [[1.2 - d0, h], [1.2 - d1, h], [1.2 - d1, .05], [1.2 - d0, .05]]; b.q([...P(d0, x0, 0), ...P(d1, x1, 0), ...P(d1, x1, h), ...P(d0, x0, h)], 0, 0, .7, h, .7, h, M.BOARD, .3, 0, 0, 0, 0, d0 ? 1 : .6, d1 ? 1 : .6, d1 ? 1 : .6, d0 ? 1 : .6); b.row = null; } b.off(); };
      if (l === 0 && u < .46) { // a shop or a cafe
        const g = R(), kind = g * 1e3 % 1 < .3 ? 5 : 4; wall(F, y1, 0, w, 0, .35, 0, M.CAST, sd); b.glass(F, .3, w - .3, .3, 3, -.02, g, kind); wall(F, y1, 0, .35, .35, 2.95, 0, M.BOARD, sd); wall(F, y1, w - .35, w, .35, 2.95, 0, M.BOARD, sd); wall(F, y1, 0, w, 2.95, h, 0, M.COLOUR, ink(dark)); sheet(F, 0, w / 2 - 2.3, w / 2 + 2.3, 3.0, 3.58, .05, M.WORDS, (trade(kind, g, R.i(0, 31)) + 32 * R.i(2, 5)) / 256);
      } else if (u < .66) { wall(F, y1, 0, w, 0, h, 0, M.COLOUR, copper); if (R.p(.7)) { wall(F, y1, w * .5 - 1.05, w * .5 + 1.05, 0, 2.3, .02, M.COLOUR, ink(4)); wall(F, y1, w * .5 - .02, w * .5 + .02, 0, 2.3, .03, M.METAL, .5); } else frames(2, w / 2); }
      else if (u < .84 || l === 0) { wall(F, y1, 0, w, 0, h, 0, M.COLOUR, ink(l === 0 ? 4 : dark)); frames(l === 0 ? 3 : 2, w / 2); }
      else { wall(F, y1, 0, w, 0, .9, 0, M.BOARDH, sd); wall(F, y1, 0, w, 2.9, h, 0, M.BOARDH, sd + .3); b.glass(F, 0, w, .85, 2.95, -.02, R(), 2); }
      pier(0.0);
    }
  }

  // ---- landings with a stair up to them, and bridges overhead
  const deck = (a, c, y, stair) => {
    const e = EDGE[y === LEVEL[0] ? 0 : 2], za = a + start - z0, zb = c + start - z0; if (zb <= 0 || za >= L) return; const m = (za + zb) / 2, d = (c - a) / 2;
    put(0, m, () => {
      b.box(-e, y - SLAB, -d, e, y, d, M.CAST, .4, { mask: 32, bot: M.SOFFIT, pw: 4, ph: 3 }); for (let j = 0; j < 6; j++) { const x0 = -e + j * e / 3, x1 = x0 + e / 3; b.q([x0, y, d, x1, y, d, x1, y, -d, x0, y, -d], x0 + 60, 0, x1 + 60, 2 * d, -4, -4, M.CARPET, .5); }
      for (const f of [-1, 1]) { const gap = stair && f < 0 ? stair : 0, z1 = f * d, zz = f * (d - .3), run = (x0, x1) => { const p = f > 0 ? [x0, x1] : [x1, x0], lo = y - SLAB - DROP, hi = y + PAR; b.q([p[0], lo, z1, p[1], lo, z1, p[1], hi, z1, p[0], hi, z1], p[0] + 60, lo, p[1] + 60, hi, -4.533, -(PAR + SLAB + DROP), M.BOARD, .37); b.q([p[1], y, zz, p[0], y, zz, p[0], hi, zz, p[1], hi, zz], p[1] + 60, 0, p[0] + 60, PAR, -4.5, -PAR, M.BOARDH, .6); b.box(x0, hi - .01, min(z1, zz), x1, hi, max(z1, zz), M.CAST, .4, { mask: 16 }); b.box(x0, lo, min(z1, zz), x1, y - SLAB, max(z1, zz), M.CAST, .3, { mask: f > 0 ? 36 : 33 }); b.stick(x0, hi + .13, (z1 + zz) / 2, x1, hi + .13, (z1 + zz) / 2, .028, .028, M.METAL, 5); }; if (gap) { run(-e, -gap); run(gap, e); b.box(-gap, y - SLAB - DROP, -d, gap, y, -d + .01, M.CAST, .5, { mask: 4 }); } else run(-e, e); }
      for (const x of [-e * .55, 0, e * .55]) b.q([x - .17, y - SLAB - .02, -.17, x + .17, y - SLAB - .02, -.17, x + .17, y - SLAB - .02, .17, x - .17, y - SLAB - .02, .17], 0, 0, 1, 1, .34, .34, M.DOWNLIGHT, .5);
      if (stair) for (const s of [1, -1]) planter(s * (e - 1.9), d - .95, y, 1.5, .55, 5);
    });
  };
  // a planting bed of poured concrete, full to the brim
  const planter = (x, z, y, w, d, n, big) => {
    b.box(x - w, y, z - d, x + w, y + .5, z + d, M.CAST, R(), { mask: 15, pw: 9, ph: 9 }); b.box(x - w, y + .5, z - d, x + w, y + .51, z - d + .12, M.CAST, .5, { mask: 16 }); b.box(x - w, y + .5, z + d - .12, x + w, y + .51, z + d, M.CAST, .5, { mask: 16 }); b.box(x - w, y + .5, z - d + .12, x - w + .12, y + .51, z + d - .12, M.CAST, .5, { mask: 16 }); b.box(x + w - .12, y + .5, z - d + .12, x + w, y + .51, z + d - .12, M.CAST, .5, { mask: 16 }); b.box(x - w + .12, y + .36, z - d + .12, x + w - .12, y + .42, z + d - .12, M.SOIL, .5, { mask: 16 });
    const l = x - w + .12, r = x + w - .12, e = z - d + .12, f = z + d - .12, I = [[l, e], [r, e], [r, f], [l, f]]; b.loft(I, y + .42, I, y + .5, M.CAST, .5);
    for (let j = 0; j < n; j++) b.prop(R.p(.5) ? any('bush', R()) : KIND.fern0, x + R.r(-w + .4, w - .4), y + .42, z + R.r(-d + .3, d - .3), R() * 6.3, R.r(.7, 1.15), R()); if (big) b.prop(big, x, y + .42, z, R() * 6.3, R.r(.9, 1.1), R());
  };
  const stair = (a, c, w) => { // from the floor at a to the landing at c
    const n = 26, za = a + start - z0, zb = c + start - z0; if (zb <= 0 || za >= L) return; put(0, za, () => {
      const len = c - a, t = len / n, h = (LEVEL[0] - FLOOR) / n;
      for (let j = 0; j < n; j++) { const y = FLOOR + j * h, z = j * t; b.q([w, y, z, -w, y, z, -w, y + h, z, w, y + h, z], 0, 0, 2 * w, h, 2 * w, h, M.CAST, .2, 0, 0, 0, 0, .55, .55, .8, .8); b.q([-w, y + h, z + t, w, y + h, z + t, w, y + h, z - .03, -w, y + h, z - .03], 0, 0, 2 * w, t, 2 * w, t, M.CAST, .7 + .01 * (j % 5), 0, 0, 0, 0, .7, .7, 1, 1); }
      for (const s of [1, -1]) { const o = s * w, p = s * (w + .32), Y = z => FLOOR + z / len * (LEVEL[0] - FLOOR), f = (x, flip) => { const v = [x, FLOOR, 0, x, FLOOR, len, x, Y(len) + .95, len, x, Y(0) + .95, 0], q = flip ? [...v.slice(3, 6), ...v.slice(0, 3), ...v.slice(9), ...v.slice(6, 9)] : v; b.q(q, flip ? len : 0, 0, flip ? 0 : len, 3, -2.4, -2.4, M.CAST, .35); }; f(p, s > 0); f(o, s < 0); const l = min(o, p), r = max(o, p);
        b.q([r, Y(0) + .95, 0, l, Y(0) + .95, 0, l, Y(len) + .95, len, r, Y(len) + .95, len], 0, 0, .32, len, .32, len, M.CAST, .5); b.q([r, FLOOR, 0, l, FLOOR, 0, l, Y(0) + .95, 0, r, Y(0) + .95, 0], 0, 0, .32, .95, .32, .95, M.CAST, .5); }
      { const o = w + .32, y = LEVEL[0] - SLAB; b.q([-o, FLOOR, len, o, FLOOR, len, o, y, len, -o, y, len], 0, 0, 2 * o, y - FLOOR, -2.4, -2.4, M.CAST, .35, 0, 0, 0, 0, .6, .6, .8, .8); } // its back, as one sees it from under the landing
    });
  };
  LAND.forEach(([a, c], j) => { const w = j ? 3.1 : 2.2; deck(a, c, LEVEL[0], w); stair(a - 11.2, a, w); }); HIGH.forEach(([a, c]) => deck(a, c, LEVEL[2], 0));

  // ---- furniture. q is metres from the front door
  const here = (o, q, f, yaw) => { const z = q + start - z0; if (z >= 0 && z < L) put(o, z, f, yaw); }, set = (kind, o, q, yaw = 0, size = 1, y = FLOOR, seed = R()) => here(o, q, () => b.prop(kind, 0, y, 0, yaw, size, seed));
  const rest = (o, q, yaw, y = FLOOR, how) => here(o, q, () => sitter(b, R, 0, y, 0, yaw, how)), lean = (o, q, yaw, y) => here(o, q, () => leaner(b, R, 0, y, 0, yaw));
  const sit = (o, q, yaw, y = FLOOR) => { set(KIND.shell, o, q, yaw, 1, y, R.pick([.05, .06, .11, .7])); if (R.p(.45)) rest(o, q, yaw, y); };
  for (const s of [1, -1]) {
    here(s * 2.7, 13.5, () => planter(0, 0, FLOOR, 1.25, 1.5, 9, KIND.ficus0)); here(s * 2.7, 21.5, () => planter(0, 0, FLOOR, 1.25, 1.9, 11)); set(KIND.box, s * 4.9, 17.6, 0, 1); set(KIND.ball0, s * 4.9, 17.6, 0, 1.15, FLOOR + .5); set(KIND.box, s * 4.7, 25.4); set(KIND.ball0, s * 4.7, 25.4, 1, 1, FLOOR + .5);
    sit(s * 3.2, 24.6, PI * .75 * -s); sit(s * 3.5, 9.4, -s * PI / 2); set(KIND.fern0, s * 5.0, 7, 0, 1.5); set(KIND.table, s * 9.9, 30, 0); set(KIND.board, s * 9.4, 34, .4); for (const q of [27, 32]) sit(s * 10.1, q, -s * PI / 2);
    set(KIND.sofa, s * 10.9, 52, -s * PI / 2); set(KIND.slabtable, s * 9.5, 52, PI / 2, .8); set(KIND.pot, s * 10.9, 48.6); set(KIND.palm0, s * 10.9, 48.6, 0, 1.2, FLOOR + .5); set(KIND.sofa, s * 10.9, 92, -s * PI / 2); set(KIND.round, s * 9.5, 92, 0);
    for (const q of [60, 76]) { set(KIND.round, s * 10.2, q); for (const a of [0, 2.1, 4.2]) { set(KIND.chair, s * 10.2 + Math.sin(a) * .72, q + Math.cos(a) * .72, a + PI); if (R.p(.5)) rest(s * 10.2 + Math.sin(a) * .74, q + Math.cos(a) * .74, a + PI, FLOOR, { table: 1 }); } }
    for (const q of [66, 82, 98]) { set(KIND.box, s * 4.9, q, 0, 1.1); set(q === 82 ? KIND.ficus0 : KIND.ball0, s * 4.9, q, 0, q === 82 ? 1 : 1.2, FLOOR + .5); }
    here(s * 4.6, 121, () => planter(0, 0, FLOOR, 1.1, 2.2, 10, KIND.ficus0)); here(s * 11.05, 11.5, () => planter(0, 0, FLOOR, 1.4, 1.4, 7, KIND.palm0));
    LEVEL.forEach((y, l) => { for (let j = 0; j < 7; j++) { const q = 6 + j * 17.5 + R.r(-3, 3) + l * 5, e = EDGE[l]; if (R.p(.55)) set(any('trail', 0), s * (e + .05), q, -s * PI / 2, R.r(.9, 1.3), y + PAR); if (R.p(.5)) { set(KIND.pot, s * (e + .85), q + 2.4, 0, .9, y); if (R.p(.6)) set(KIND.palm0, s * (e + .85), q + 2.4, 0, R.r(1.1, 1.4), y + .48); else for (const [z, v] of [[-.28, 1.15], [.3, 1.35]]) set(any('bush', R()), s * (e + .8), q + 2.4 + z, R() * 6.3, v, y + .42, R() * .7); } if (R.p(.62)) lean(s * (e + .62), q + 5.5, -s * PI / 2 + R.r(-.2, .2), y); if (R.p(.3)) { set(KIND.sofa, s * (WALL - .9), q + 8, -s * PI / 2, 1, y); if (R.p(.6)) rest(s * (WALL - .95), q + 8, -s * PI / 2, y); } } });
  }
  set(KIND.slabtable, 1.1, 7.2, .0, 1); sit(0, 56, .5); sit(0, 72, -.4); sit(0, 88, 2.8); set(KIND.board, -5.6, 3.2, 0); set(KIND.board, 5.1, 95, .3);
  // people upstairs, on the stairs and the landings
  for (const s of [1, -1]) for (let l = 0; l < 3; l++) for (const [za, zb] of [[1, 32], [32, 63]]) { const f = R.p(.5), o = s * (EDGE[l] + 2 + R.r(0, 1.2)), A = G(o, f ? za : zb), B = G(o, f ? zb : za), C = G(o, za + 9), lt = bake(C[0], LEVEL[l] + 1, C[1], 0, 1, 0, 1); b.ways.push([1, A[0], LEVEL[l], A[1], B[0], LEVEL[l], B[1], R.r(.9, 1.3), 10, R(), lt[0], lt[1]]); }
  for (const [a] of LAND) { const za = a - 11.2 + start - z0, s = -.9 * 11.2 / 26; if (za >= 0 && za < L) put(0, za, () => { // that much before the first step the line up begins to run along the treads, and nobody sinks into them
    for (const [x, up] of [[1.2, 1], [-1.2, 0]]) { const p = [x, FLOOR, s], q = [x, LEVEL[0], s + 11.2]; b.way(1, up ? p : q, up ? q : p, .62, 4.2, R(), .35, .3); }
  }); }

  // ---- the ends: a wall over the doorway on the inside, the front of the building on the outside
  const end = half === 1 ? 0 : L, dir = half === 1 ? -1 : 1, yaw = half === 1 ? PI : 0;
  for (const s of [1, -1]) for (let l = 0; l < 2; l++) put(0, end - dir * .16, () => { // galleries close with a parapet across
    const y = LEVEL[l], e = EDGE[l] - .02, lo = y - SLAB - DROP - .02, hi = y + PAR + .02, x0 = s > 0 ? e : -WALL, x1 = s > 0 ? WALL : -e; // a little larger than those of the galleries
    b.box(x0, lo, -.15, x1, hi, .15, M.BOARD, .37 + l * .1, { pw: 4.5, ph: hi - lo }); b.stick(x0, hi + .13, 0, x1, hi + .13, 0, .028, .028, M.METAL, 5);
    for (let j = 0; j < 3; j++) if (R.p(.7)) b.prop(any('trail', 0), s * (e + 1 + j * 1.8), hi, dir * .1, dir < 0 ? PI : 0, R.r(1, 1.35), R());
  });
  put(0, end - dir * 5, () => { const w = WALL, y0 = 12.35, y1 = GLASS + .5; for (let j = 0; j < 4; j++) { const x0 = -w + j * w / 2, x1 = x0 + w / 2; b.q([x0, y0, 0, x1, y0, 0, x1, y1, 0, x0, y1, 0], x0 + 60, y0, x1 + 60, y1, -4.2, -3.2, M.BOARD, .3); } const Y = y0 + .02; b.q([-w, Y, -1, w, Y, -1, w, Y, 0, -w, Y, 0], 0, 0, 2 * w, 1, -4.2, -5, M.SOFFIT, .3); }, half === 1 ? 0 : PI); // and the gap up to the soffit outside, which is wider where the avenue runs aslant
  b.bake = null; b.tone = R.i(20, 235);
  put(0, end, () => {
    const o = opts(R), a = WALL + .4; for (const [x0, x1] of [[-60, -34], [-34, -17], [-17, 0], [0, 17], [17, 34], [34, 60]]) b.box(x0, -.6, -.75, x1, FLOOR + (abs(x0 + x1) > 60 ? .02 : .004), .06, M.CAST, .3, { mask: 31, pw: 3.4, ph: 2 }); // the threshold
    vol(b, R, -a, a, 12.35, 27, -5.2, 1.4, [R.pick(['coffer', 'fins']), 'blind', null, 'blind'], { ...o, soffit: 6, roof: true, mat: M.BOARD });
    for (const s of [1, -1]) { // piers of the doorway, then the wings with shops at their feet
      const q = R(); /* it reaches a little way in, where the wall of the hall stands in front of it */ for (const [z, mask] of [[-5, s > 0 ? 23 : 29], [0, s > 0 ? 8 : 2]]) b.box(s > 0 ? WALL : -a - .8, 0, z, s > 0 ? a + .8 : -WALL, 12.4, 2.2, M.BOARD, q, { mask, pw: 2.4, ph: 4.2 }); const x0 = s > 0 ? a + .8 : -a - 26, x1 = x0 + 25.2, H = R.r(18, 34);
      vol(b, R, x0, x1, foot, 4.6, -18, -.6, ['shop', s > 0 ? 'shop' : null, null, s < 0 ? 'shop' : null], { ...o, par: 0, fh: 4.6 }); vol(b, R, x0, x1, 4.6, H, -18, .6, [R.pick(['loggia', 'coffer', 'punched']), 'punched', 'blind', 'punched'], { ...o, soffit: 1.4, roof: true });
    }
    const W = (x, y, w, z) => b.q([x - w, y, z, x + w, y, z, x + w, y + w / 4, z, x - w, y + w / 4, z], 0, 0, 1, 1, 2 * w, w / 4, M.WORDS, (R.pick([6, 7, 12, 5, 21]) + 32) / 256); W(0, 12.42, 6.4, 1.62);
  }, yaw);
  // what stands beside the hall, seen over its roof
  for (const s of [1, -1]) { const p = G(s * 34, L / 2); b.push(p[0], 0, p[1], atan(pathDX(z0 + L / 2)) - s * PI / 2); vol(b, R, -R.r(14, 26), R.r(14, 26), 0, R.r(20, 56), -16, 8, ['ribs', 'ribs', null, 'ribs'], { ...opts(R), cw: 3.4, fh: 4, roof: true }); b.pop(); }
}
