// Sine and cosine step by step as in Rust's libm crate, so that both sides get the same last digit; V8's own differ in it about once in a
// hundred calls. Some choices of the original hang on that digit, such as the longer of two equal sides of a block.
const f = new Float64Array(1), u = new Uint32Array(f.buffer), high = x => { f[0] = x; return u[1] & 0x7fffffff; };
const kSin = (x, y, reduced) => {
  const z = x * x, v = z * x, r = 8.33333333332248946124e-03 + z * (-1.98412698298579493134e-04 + z * 2.75573137070700676789e-06) + z * (z * z) * (-2.50507602534068634195e-08 + z * 1.58969099521155010221e-10), S1 = -1.66666666666666324348e-01;
  return reduced ? x - ((z * (0.5 * y - v * r) - y) - v * S1) : x + v * (S1 + z * r);
};
const kCos = (x, y) => {
  const z = x * x, zz = z * z, r = z * (4.16666666666666019037e-02 + z * (-1.38888888888741095749e-03 + z * 2.48015872894767294178e-05)) + zz * zz * (-2.75573143513906633035e-07 + z * (2.08757232129817482790e-09 + z * -1.13596475577881948265e-11)), h = 0.5 * z, w = 1 - h;
  return w + (((1 - w) - h) + (z * r - x * y));
};
// x less a multiple n of a quarter turn, as [n, rest, rest of the rest]; a quarter turn comes in up to three pieces of 33 bits
const PARTS = [[1.57079632673412561417, 6.07710050650619224932e-11], [6.07710050630396597660e-11, 2.02226624879595063154e-21], [2.02226624871116645580e-21, 8.47842766036889956997e-32]];
const few = (x, n) => { const [p, t] = PARTS[0], z = x - n * p, y = z - n * t; return [n, y, (z - y) - n * t]; };
const medium = (x, ix) => {
  const big = 1.5 / 2.2204460492503131e-16, n = x * 6.36619772367581382433e-01 + big - big, lost = y => (ix >> 20) - (high(y) >> 20);
  let r = x - n * PARTS[0][0], w = n * PARTS[0][1], y = r - w; for (const [k, bits] of [[1, 16], [2, 49]]) { if (lost(y) <= bits) break; const t = r; w = n * PARTS[k][0]; r = t - w; w = n * PARTS[k][1] - ((t - r) - w); y = r - w; }
  return [n, y, (r - y) - w];
};
const reduce = (x, ix) => {
  const s = Math.sign(x), near = ix <= 0x400f6a7a ? (ix & 0xfffff) === 0x921fb : ix === 0x4012d97c || ix === 0x401921fb; if (near || ix > 0x401c463b) return medium(x, ix);
  return few(x, s * (ix <= 0x4002d97c ? 1 : ix <= 0x400f6a7a ? 2 : ix <= 0x4015fdbc ? 3 : 4));
};
const wave = (own, turn, small) => x => { const ix = high(x); if (ix <= 0x3fe921fb) return small(x, ix); if (ix >= 0x413921fb) return own(x); const [n, y, t] = reduce(x, ix), k = (n + turn) & 3, v = k & 1 ? kCos(y, t) : kSin(y, t, true); return k & 2 ? -v : v; };
export const sin = wave(Math.sin, 0, (x, ix) => ix < 0x3e500000 ? x : kSin(x, 0, false)), cos = wave(Math.cos, 1, (x, ix) => ix < 0x3e46a09e ? 1 : kCos(x, 0));
