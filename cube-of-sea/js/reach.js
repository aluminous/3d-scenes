// Questions that several kinds of creatures ask: how near is something, and what does a finger point at?

import { clamp, v3 } from './math.js';
import { HALF } from './ocean.js';

const INDEX = 1.333;

/** The part of a ray that runs through the water, bent as it enters. Null if it never does. */
export function intoWater({ ro, rd }) {
  let t0 = 0, t1 = 1e9, axis = -1;
  [[-HALF, HALF], [-99, 0], [-HALF, HALF]].forEach(([lo, hi], k) => {
    const a = (lo - ro[k]) / rd[k], b = (hi - ro[k]) / rd[k];
    if (Math.min(a, b) > t0) [t0, axis] = [Math.min(a, b), k];
    t1 = Math.min(t1, Math.max(a, b));
  });
  if (t0 >= t1 || axis < 0) return null;
  const n = [0, 0, 0];
  n[axis] = -Math.sign(rd[axis]);
  const l = v3.len(rd), d = v3.mul(rd, 1 / l), c = -v3.dot(n, d), e = 1 / INDEX;
  return { ro: v3.mad(ro, rd, t0), rd: v3.norm(v3.add(v3.mul(d, e), v3.mul(n, e * c - Math.sqrt(1 - e * e * (1 - c * c))))) };
}

/** Distance over the water from a point to the hull of the yacht. */
export function offYacht(world, p) {
  const { pos, R } = world.boat, dx = p[0] - pos[0], dz = p[2] - pos[2];
  const l = Math.hypot(R[0], R[2]) || 1, fx = R[0] / l, fz = R[2] / l;
  const a = clamp(dx * fx + dz * fz, -1.4, 1.3);
  return Math.hypot(dx - a * fx, dz - a * fz) - 0.42;
}

/** Distance from a point to the nearest of some others. */
export function near(points, p) {
  let d = 1e9;
  for (const q of points) d = Math.min(d, Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]));
  return d;
}
