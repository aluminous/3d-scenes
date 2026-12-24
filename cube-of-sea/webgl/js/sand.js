// The sandbank: a rippled seabed that sweeps up to a beach and a low dune along the two far edges,
// like the inside of a breaking wave.

import { mix, smooth, rng, gaussian } from './math.js';
import { HALF } from './ocean.js';
import { noise, fbm, softMin } from './terrain.js';

/** Height of the sand at a point, without its ripples. Water level is at 0. */
export function ground(x, z) {
  // The coast hugs the whole right-hand far edge and slips under water along the left one.
  let d = softMin(z + HALF, x + HALF + smooth(-3.6, 3.2, z) * 5.4 + 0.25, 2.2); // distance to it
  d += 0.62 * noise(x * 0.42 + 3.1, z * 0.42) + 0.20 * noise(x * 1.15, z * 1.15 + 7);

  // A low dune and a beach, then a steep slope down to a gently uneven bed
  const dune = 0.44 + 0.15 * noise(x * 0.5 + 40, z * 0.5) + 0.04 * noise(x * 1.4, z * 1.4 + 20);
  const beach = dune - 0.23 * (d + Math.sqrt(d * d + 0.16));
  const edge = 1.75 + 0.5 * noise(x * 0.3 + 11, z * 0.3 + 2);
  const slope = -0.4 - 1.02 * (d - edge);
  const bed = -4.75 + 0.42 * noise(x * 0.21 + 5, z * 0.21 + 1) + 0.13 * noise(x * 0.75, z * 0.75);
  let y = -softMin(-softMin(beach, slope, 0.5), -bed, 2.2);
  // Sand has slid down the slope here and there
  y += (0.03 + 0.05 * smooth(-0.5, -1.5, y) * smooth(-4.2, -3, y)) * fbm(x * 0.95, z * 0.95 + 50, 2, 0.38);
  return y;
}

// Ripples, as waves leave them: crests that run side by side, meander, fork and fade out. Many plane waves of
// nearly the same length and direction add up to a wave whose phase does just that, and the phase sets the profile.
const RIPPLE = 0.25; // from crest to crest
const TURN = 4096, SINE = Float32Array.from({ length: TURN }, (_, i) => Math.sin((i / TURN) * 2 * Math.PI));
const WAVES = []; // for each: turns per unit along x and z, and where it starts
{
  const r = rng(5);
  for (let i = 0; i < 24; i++) {
    const a = -1.2 + 0.12 * gaussian(r), k = (TURN / RIPPLE) * (1 + 0.06 * gaussian(r));
    WAVES.push(k * Math.cos(a), k * Math.sin(a), r() * TURN);
  }
}

/** Height of the ripples at a point: sharp crests, wide troughs, 0 on average. */
function ripple(x, z) {
  const u = x + 0.35 * noise(x * 0.9 + 3, z * 0.9), v = z + 0.35 * noise(x * 0.9, z * 0.9 + 8);
  let c = 0, s = 0;
  for (let i = 0; i < WAVES.length; i += 3) {
    const t = Math.floor(WAVES[i] * u + WAVES[i + 1] * v + WAVES[i + 2]);
    s += SINE[t & (TURN - 1)];
    c += SINE[(t + TURN / 4) & (TURN - 1)];
  }
  const strong = Math.min(1, Math.hypot(c, s) / 2.2); // weak where crests fork
  const f = Math.atan2(s, c);
  return strong * (0.64 - Math.pow(Math.abs(Math.sin(0.5 * (f + 0.35 * Math.sin(f)))), 1.15));
}

/** Ripples form under water, off the steepest slopes and below the surf, and not everywhere alike. */
export function relief(x, z, h, slope) {
  if (h > -0.12) return 0;
  return 0.036 * smooth(-0.12, -0.7, h) * mix(1, 0.4, smooth(0.45, 1.0, slope)) * mix(0.6, 1.05, smooth(-0.3, 0.25, noise(x * 0.4 + 60, z * 0.4))) * ripple(x, z);
}
