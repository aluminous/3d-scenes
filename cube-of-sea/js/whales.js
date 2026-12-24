// Models of the whale and the dolphin. Both are one unit long, nose at x = 0.5, back up. See shape.js for the tools.
//
// Every corner also gets four numbers that tell the graphics chip how it moves: where along the spine it hangs (0 nose,
// 1 tail), how far out on a fin it is, and the height and side of that fin's root, about which the fin turns.

import { clamp, mix, smooth } from './math.js';
import { noise } from './terrain.js';
import { Shape, blade, blend, curve, melt, torso } from './shape.js';

/** Cross-sections from nose to tail, [s, top, bottom, half width, height of the widest line], as shape.js wants them. */
const sections = (list) => list.map(([s, ...r]) => [0.5 - s, ...r]).reverse();

/** Number for the rig: the body bends with the spine, the fins keep their shape and turn about their roots. */
function rigger(fins) {
  return (x, y, z) => {
    let s = clamp(0.5 - x), out = 0, ry = 0, rz = 0;
    for (const { at, root, length } of fins) {
      const side = z < 0 ? -1 : 1, d = Math.hypot(x - root[0], y - root[1], z - side * root[2]) / length;
      const own = at(x, y, Math.abs(z));
      if (own > 0.012 || d < 0.05) continue;
      out = clamp(d * smooth(0.012, 0.004, own));
      s = mix(s, 0.5 - root[0], smooth(0, 0.25, out));
      ry = root[1];
      rz = side * root[2];
    }
    return [s, out, ry, rz];
  };
}

// ---------------------------------------------------------------- humpback whale

const WHALE = sections([
  [0.000, 0.004, -0.010, 0.006, -0.002], [0.015, 0.013, -0.028, 0.024, -0.006], [0.05, 0.023, -0.052, 0.046, -0.014], [0.10, 0.034, -0.076, 0.063, -0.022],
  [0.15, 0.046, -0.095, 0.076, -0.026], [0.20, 0.056, -0.108, 0.087, -0.024], [0.28, 0.068, -0.120, 0.098, -0.016], [0.38, 0.077, -0.120, 0.102, -0.010],
  [0.50, 0.075, -0.104, 0.095, -0.006], [0.60, 0.066, -0.082, 0.078, -0.004], [0.70, 0.053, -0.057, 0.054, -0.002], [0.80, 0.038, -0.036, 0.031, 0],
  [0.88, 0.026, -0.024, 0.017, 0], [0.94, 0.017, -0.015, 0.010, 0], [0.985, 0.009, -0.009, 0.008, 0], [1.000, 0.004, -0.004, 0.006, 0],
]);
/** Where the mouth runs: height for each s. The skin is drawn with the same numbers in thing-shaders.js. */
export const WHALE_MOUTH = [[0, 0.000], [0.05, -0.004], [0.11, -0.014], [0.165, -0.034], [0.20, -0.054]];

export function* whale(cell = 0.0078) {
  const body = torso(WHALE, 2.3);
  // Flippers a third as long as the whale, with knobs along the front
  const edge = curve([[0, 0.046, -0.046, 0.021, 0], [0.18, 0.040, -0.043, 0.017, 0.002], [0.4, 0.041, -0.040, 0.013, 0.003], [0.65, 0.034, -0.035, 0.010, 0], [0.88, 0.020, -0.024, 0.0075, -0.008], [1, 0.006, -0.010, 0.0045, -0.014]]);
  const knobs = Array.from({ length: 49 }, (_, i) => {
    const s = i / 48, k = Math.max(0, Math.sin(s * Math.PI * 9)) ** 1.5 * 0.0065 * smooth(0.1, 0.25, s);
    return [s, edge(s, 0) + k, edge(s, 1), edge(s, 2), edge(s, 3)];
  });
  const flipper = { root: [0.215, -0.062, 0.062], length: 0.33 };
  flipper.at = blade(flipper.root, [0.085, -0.115, 0.355], [1, 0, 0.35], knobs);
  const dorsal = blade([-0.145, 0.030, 0], [-0.180, 0.090, 0], [1, 0, 0], [[0, 0.060, -0.040, 0.016, 0], [0.5, 0.029, -0.022, 0.011, 0], [0.8, 0.013, -0.014, 0.0075, 0], [1, 0.000, -0.009, 0.0045, 0]]);
  const teeth = Array.from({ length: 33 }, (_, i) => {
    const s = i / 32, back = curve([[0, -0.020], [0.10, -0.034], [0.45, -0.030], [0.8, -0.024], [1, -0.014]])(s);
    return [s, curve([[0, 0.040], [0.2, 0.040], [0.5, 0.030], [0.8, 0.014], [1, -0.006]])(s), back - 0.0016 * Math.sin(s * 34) * smooth(0.1, 0.3, s) * smooth(1, 0.8, s), curve([[0, 0.013], [0.3, 0.010], [0.7, 0.007], [1, 0.004]])(s), 0.006 * s * s];
  });
  const fluke = blade([-0.468, 0, 0], [-0.522, 0.004, 0.178], [1, 0, 0], teeth);
  // Round knobs on the snout and the jaw
  const lumps = [];
  for (let i = 0; i < 7; i++) lumps.push([0.465 - i * 0.032, 0.017 + i * 0.0055, 0]);
  for (let i = 0; i < 6; i++) lumps.push([0.458 - i * 0.036, 0.006 + i * 0.0025, 0.026 + i * 0.008]);
  for (let i = 0; i < 5; i++) lumps.push([0.470 - i * 0.034, -0.022 - i * 0.007, 0.026 + i * 0.0085]);
  const f = (x, y, z) => {
    z = Math.abs(z);
    let d = body(x, y, z);
    if (x > 0.24) for (const l of lumps) {
      const e = Math.hypot(x - l[0], y - l[1], z - l[2]);
      if (e < 0.05) d = melt(d, Math.max(e - 0.0075, d - 0.0055), 0.006);
    }
    if (z > 0.02 && x > 0.02 && x < 0.32) d = melt(d, flipper.at(x, y, z), 0.030);
    if (x < -0.05 && x > -0.24) d = melt(d, dorsal(x, y, z), 0.030);
    if (x < -0.38) d = melt(d, fluke(x, y, z), 0.022);
    return d;
  };
  const slate = [0.098, 0.118, 0.142], flank = [0.150, 0.178, 0.208], white = [0.74, 0.78, 0.79];
  const mouth = curve(WHALE_MOUTH);
  const paint = (x, y, z, nx, ny, nz, open) => {
    const s = 0.5 - x, a = Math.abs(z), blot = noise(x * 17 + 3, z * 21) + 0.6 * noise(x * 41, z * 37 + y * 30 + 9);
    let c = blend(flank, slate, smooth(-0.02, 0.05, y));
    if (flipper.at(x, y, a) < 0.006 && a > 0.075) return blend(blend(white, flank, smooth(0.20, 0.55, blot + 0.25 * ny)), white, smooth(0.15, 0.30, a) * 0.6);
    if (s > 0.93) return ny < 0 ? blend(white, slate, clamp(smooth(0.1, 0.45, blot) + smooth(0.13, 0.17, a) + smooth(0.992, 1.012, s))) : c;
    // Pale from the chin to the navel, with a ragged edge
    const low = s < 0.2 ? mouth(s) - 0.012 : mix(-0.062, -0.078, smooth(0.2, 0.55, s));
    c = blend(c, white, smooth(0.012, -0.012, y - low + 0.020 * blot) * smooth(0.74, 0.55, s));
    return c;
  };
  const m = new Shape();
  yield* m.field(f, [-0.56, -0.14, -0.40], [0.52, 0.11, 0.40], cell, { paint, rig: rigger([flipper]), room: 0.05 });
  return m.pack();
}

// ---------------------------------------------------------------- bottlenose dolphin

const DOLPHIN = sections([
  [0.000, 0.000, -0.013, 0.006, -0.006], [0.012, 0.007, -0.020, 0.013, -0.006], [0.045, 0.010, -0.026, 0.0185, -0.007], [0.070, 0.015, -0.030, 0.023, -0.007],
  [0.082, 0.028, -0.034, 0.030, -0.005], [0.100, 0.044, -0.041, 0.041, 0], [0.135, 0.058, -0.052, 0.054, 0.002], [0.200, 0.072, -0.068, 0.068, 0],
  [0.300, 0.086, -0.084, 0.081, 0], [0.390, 0.090, -0.089, 0.083, 0], [0.500, 0.083, -0.082, 0.074, 0], [0.600, 0.068, -0.066, 0.056, 0],
  [0.700, 0.050, -0.046, 0.036, 0], [0.800, 0.033, -0.030, 0.020, 0], [0.880, 0.022, -0.020, 0.012, 0], [0.950, 0.013, -0.012, 0.009, 0], [1.000, 0.005, -0.005, 0.006, 0],
]);

export function* dolphin(cell = 0.0110) {
  const body = torso(DOLPHIN);
  const flipper = { root: [0.232, -0.050, 0.050], length: 0.17 };
  flipper.at = blade(flipper.root, [0.128, -0.118, 0.158], [1, 0, 0.3], [[0, 0.034, -0.034, 0.014, 0], [0.4, 0.028, -0.030, 0.0105, 0], [0.8, 0.010, -0.022, 0.0075, 0], [1, -0.008, -0.018, 0.005, 0]]);
  const dorsal = blade([-0.010, 0.066, 0], [-0.092, 0.176, 0], [1, 0.25, 0], [[0, 0.070, -0.052, 0.016, 0], [0.35, 0.045, -0.030, 0.012, 0], [0.7, 0.024, -0.016, 0.0085, 0], [1, 0.001, -0.012, 0.005, 0]]);
  const fluke = blade([-0.458, 0, 0], [-0.528, 0.002, 0.128], [1, 0, 0], [[0, 0.036, -0.018, 0.013, 0], [0.15, 0.036, -0.030, 0.011, 0], [0.5, 0.027, -0.028, 0.009, 0], [0.85, 0.008, -0.020, 0.007, 0], [1, -0.008, -0.016, 0.005, 0]]);
  const f = (x, y, z) => {
    z = Math.abs(z);
    let d = body(x, y, z);
    if (x > 0.05 && x < 0.30) d = melt(d, flipper.at(x, y, z), 0.022);
    if (x < 0.10 && x > -0.16 && y > 0) d = melt(d, dorsal(x, y, z), 0.030);
    if (x < -0.36) d = melt(d, fluke(x, y, z), 0.018);
    return d;
  };
  const cape = [0.115, 0.148, 0.185], side = [0.31, 0.37, 0.42], belly = [0.80, 0.83, 0.84];
  const m = new Shape();
  yield* m.field(f, [-0.56, -0.14, -0.19], [0.53, 0.20, 0.19], cell, {
    rig: rigger([flipper]), room: 0.05,
    paint: (x, y, z, nx, ny) => {
      const s = 0.5 - x, a = Math.abs(z);
      if (flipper.at(x, y, a) < 0.006 && a > 0.07) return blend(cape, side, ny < 0 ? 0.7 : 0.15);
      if (s > 0.94 || y > 0.093) return cape;
      const wave = 0.012 * Math.sin(s * 15 + 0.6);
      let c = blend(side, cape, smooth(0.006, 0.040, y - 0.010 + wave + 0.05 * smooth(0.55, 0.8, s)));
      c = blend(c, belly, smooth(-0.022, -0.046, y + wave * 0.7 - 0.012 * smooth(0.5, 0.75, s)) * smooth(0.90, 0.72, s));
      if (s < 0.09) c = blend(c, belly, smooth(-0.006, -0.014, y) * 0.9);
      // The smile, and the eye just behind it
      const mouth = smooth(0.0065, 0.002, Math.abs(y + 0.0085 + 0.10 * Math.max(0, s - 0.10))) * smooth(0.137, 0.12, s);
      const eye = Math.hypot(s - 0.150, (y - 0.002) * 1.2);
      return blend(c, [0.012, 0.014, 0.018], Math.max(0.75 * mouth, smooth(0.0145, 0.0095, eye)));
    },
  });
  return m.pack();
}
