// Sines, logarithms, powers and the like. The same as gen/src/cases/maths.rs. With --libm --exact they have the same last digit on both sides.
CASES.maths = (city, C, out) => {
  const r = makeRng(5), o = [], { sin, cos, tan, atan2, acos, exp, log, pow, hypot, PI } = Math;
  for (let i = 0; i < 40000; i++) { const a = r(), b = r(), x = (a - 0.5) * 40, y = (b - 0.5) * 4000; o.push(sin(x), cos(x), sin(y), cos(y), tan(x), atan2(x, y), acos(a * 2 - 1), exp(x), log(a), log(b * 4000), pow(a * 9e4, 0.25), pow(a, b * 4), pow(b * 9, x), pow(b, 3), hypot(x, y), hypot(x, y, a)); }
  for (let i = -960; i <= 960; i++) for (const e of [0, 1e-3, 1e-7, 1e-12, -1e-15]) { const a = i * PI / 24 + e; o.push(sin(a), cos(a), tan(a)); }
  for (let i = 1; i < 200; i++) for (const e of [-1e-13, -1e-7, 0, 1e-9, 1e-6]) { const a = i / 32 * (1 + e); o.push(log(a), pow(a, 1.3), pow(a, -2.4), pow(a, 3)); }
  out.put('maths', Float64Array.from(o));
};
