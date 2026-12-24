// What the grounds of the cubes have in common: noise to shape them with, and the maps that the renderer reads.

import { clamp, mix, rng } from './math.js';
import { HALF } from './ocean.js';

const P = new Uint8Array(512);
{
  const r = rng(77);
  const a = Array.from({ length: 256 }, (_, i) => i);
  for (let i = 255; i > 0; i--) {
    const j = Math.floor(r() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  for (let i = 0; i < 512; i++) P[i] = a[i & 255];
}
const GX = Float32Array.from({ length: 256 }, (_, i) => Math.cos((i / 256) * 2 * Math.PI));
const GZ = Float32Array.from({ length: 256 }, (_, i) => Math.sin((i / 256) * 2 * Math.PI));

/** A number from 0 to 1 for every cell of a grid. */
export const hash = (i, j) => P[P[i & 255] + (j & 255)] / 255;

/** Gradient noise, about -0.7 to 0.7. */
export function noise(x, z) {
  const xi = Math.floor(x), zi = Math.floor(z);
  const xf = x - xi, zf = z - zi;
  const X = xi & 255, Z = zi & 255;
  const u = xf * xf * xf * (xf * (xf * 6 - 15) + 10);
  const v = zf * zf * zf * (zf * (zf * 6 - 15) + 10);
  const g = (h, a, b) => GX[h] * a + GZ[h] * b;
  const n00 = g(P[P[X] + Z], xf, zf);
  const n10 = g(P[P[X + 1] + Z], xf - 1, zf);
  const n01 = g(P[P[X] + Z + 1], xf, zf - 1);
  const n11 = g(P[P[X + 1] + Z + 1], xf - 1, zf - 1);
  return mix(mix(n00, n10, u), mix(n01, n11, u), v);
}
export function fbm(x, z, octaves, gain = 0.5) {
  let s = 0, a = 1;
  for (let i = 0; i < octaves; i++) {
    s += a * noise(x, z);
    x = x * 2.03 + 17.1;
    z = z * 2.03 - 9.4;
    a *= gain;
  }
  return s;
}

/** The smaller of two numbers, with the corner between them rounded over a width of k. */
export function softMin(a, b, k) {
  const h = clamp(0.5 + (0.5 * (b - a)) / k);
  return mix(b, a, h) - k * h * (1 - h);
}

/**
 * Samples a ground into n x n maps. `data`: height, normal x, normal z, openness to the sky. `tint`: its colour,
 * and how far that replaces plain sand. Pauses after every few rows, see work.js.
 * @param place { ground(x, z), relief(x, z, h, slope), tint(x, z, { h, slope, open }) }; the last two may be missing
 */
export function* bakeGround(n, { ground, relief, tint }) {
  const w = n + 2;
  const H = new Float32Array(w * w);
  const cell = (2 * HALF) / n;
  for (let j = -1; j <= n; j++) {
    for (let i = -1; i <= n; i++) H[(j + 1) * w + i + 1] = ground(-HALF + (i + 0.5) * cell, -HALF + (j + 0.5) * cell);
    if (j % 8 === 0) yield;
  }
  if (relief) {
    const R = new Float32Array(w * w);
    for (let j = 0; j < w; j++) {
      const a = Math.max(j - 1, 0), b = Math.min(j + 1, w - 1);
      for (let i = 0; i < w; i++) {
        const o = j * w + i, c = Math.max(i - 1, 0), d = Math.min(i + 1, w - 1); // one-sided along the rim
        const slope = Math.hypot((H[j * w + d] - H[j * w + c]) / (d - c), (H[b * w + i] - H[a * w + i]) / (b - a)) / cell;
        R[o] = relief(-HALF + (i - 0.5) * cell, -HALF + (j - 0.5) * cell, H[o], slope);
      }
      if (j % 8 === 0) yield;
    }
    for (let o = 0; o < H.length; o++) H[o] += R[o];
  }
  const at = (i, j) => H[(clamp(j, -1, n) + 1) * w + clamp(i, -1, n) + 1];
  const data = new Float32Array(n * n * 4);
  const colour = tint ? new Uint8Array(n * n * 4) : null;
  const rings = [[0.12, 0.35], [0.4, 0.4], [1.1, 0.35]].map(([r, w]) => {
    const c = Math.max(1, Math.round(r / cell));
    return { c, w, r: c * cell, d: Math.max(1, Math.round(c * Math.SQRT1_2)) };
  });
  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const h = at(i, j);
      const sx = (at(i + 1, j) - at(i - 1, j)) / (2 * cell);
      const sz = (at(i, j + 1) - at(i, j - 1)) / (2 * cell);
      const l = 1 / Math.hypot(sx, sz, 1);
      let shut = 0;
      for (const { c, w, r, d } of rings) {
        let s = 0;
        for (const [a, b] of [[c, 0], [-c, 0], [0, c], [0, -c], [d, d], [-d, d], [d, -d], [-d, -d]]) {
          const e = (at(i + a, j + b) - h) / r;
          if (e > 0) s += e / Math.sqrt(1 + e * e);
        }
        shut += (w * s) / 8;
      }
      const o = (j * n + i) * 4, open = clamp(1 - 1.35 * shut, 0.12, 1);
      data[o] = h;
      data[o + 1] = -sx * l;
      data[o + 2] = -sz * l;
      data[o + 3] = open;
      if (tint) {
        const c = tint(-HALF + (i + 0.5) * cell, -HALF + (j + 0.5) * cell, { h, slope: Math.hypot(sx, sz), open });
        for (let k = 0; k < 3; k++) colour[o + k] = 255 * Math.sqrt(clamp(c[k])); // the square root keeps detail in the dark
        colour[o + 3] = 255 * clamp(c[3]);
      }
    }
    if (j % 8 === 0) yield;
  }
  return { n, data, tint: colour };
}

/** Reads the height back from a baked ground: much quicker than working it out again. */
export function heightOf({ n, data }) {
  const k = n / (2 * HALF);
  return (x, z) => {
    const u = clamp((x + HALF) * k - 0.5, 0, n - 1.001), v = clamp((z + HALF) * k - 0.5, 0, n - 1.001);
    const i = Math.floor(u), j = Math.floor(v), a = u - i, b = v - j, o = (j * n + i) * 4, p = o + n * 4;
    return mix(mix(data[o], data[o + 4], a), mix(data[p], data[p + 4], a), b);
  };
}
