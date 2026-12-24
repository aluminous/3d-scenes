// The water, on the CPU.
//
// Two linear wave fields are added together:
//
//  1. The tank. Everything that happens inside the block (sloshing when it tilts, the wake,
//     a finger, a splash) is a sum of standing-wave modes cos(kx x) cos(kz z), which are the
//     exact solutions for water between four walls. Each mode is one oscillator:
//        height'    =  K * potential
//        potential' = -G * height - pressure
//     with K = k tanh(k depth) and G = gravity + surface tension * k^2. Written in the right
//     units that is a plain rotation, so a step is exact for any dt, waves of different length
//     travel at their true speeds, and reflections off the walls come for free.
//
//  2. The sea. Wind waves that travel straight through the block as if it had been cut out of
//     open water: two bands of sinusoids with a wind-sea spectrum.
//
// The GPU only turns the coefficients into a surface (see synth shaders).

import { mix, rng, gaussian, clamp } from './math.js';

export const SIDE = 10; // the block is SIDE x SIDE, centred on the origin
export const HALF = SIDE / 2;
export const GRAVITY = 9.0;
const TENSION = 0.0025; // surface tension / density; exaggerated a little so that ripples outrun waves
const PI = Math.PI;

export const SEA_N = 64; // wavevectors per axis in each band of the sea
export const SEA_A = 13.7; // tile of the long band, bigger than the block so that it never repeats
export const SEA_B = 2.93; // tile of the short band
const SPLIT = 9; // wavenumber where the short band takes over

const LOW = 40; // modes per axis that a floating body can feel (shortest wave: half a unit)
const SEA_LONG = 10; // and the same for the sea, in steps of its tile (shortest wave: 1.4 units)

export class Ocean {
  /**
   * @param modes  standing-wave modes per axis
   * @param dt     fixed step
   * @param grid   spacing of the GPU grid, for the spline prefilter
   * @param depth  mean depth, which sets how fast long waves travel
   */
  constructor({ modes = 128, dt = 1 / 120, grid = 10 / 255, gridB = SEA_B / 128, depth = 4.6 } = {}) {
    this.depth = depth;
    const M = (this.M = modes);
    const n = M * M;
    this.dt = dt;
    this.time = 0;
    this.body = [0, 0]; // sideways part of gravity, in the frame of the block

    this.A = new Float32Array(n); // height of each mode
    this.B = new Float32Array(n); // its potential, scaled to the units of a height
    this.S = new Float32Array(n); // pressure on it during this step
    this.fix = new Float32Array(LOW * LOW); // hydrostatic dent under floating bodies, see press()
    this.kx = new Float32Array(M);
    for (let m = 0; m < M; m++) this.kx[m] = (m * PI) / SIDE;

    this.invG = new Float32Array(n);
    this.cos = new Float32Array(n);
    this.sin = new Float32Array(n);
    this.damp = new Float32Array(n);
    this.omega = new Float32Array(n);
    this.toPotential = new Float32Array(n);
    this.toShift = new Float32Array(n);
    this.pre = new Float32Array(M); // undoes the blur of the spline that the GPU interpolates with
    for (let m = 0; m < M; m++) this.pre[m] = 3 / (2 + Math.cos(this.kx[m] * grid));
    for (let j = 0; j < M; j++)
      for (let m = 0; m < M; m++) {
        const i = j * M + m;
        const k = Math.hypot(this.kx[m], this.kx[j]);
        const G = GRAVITY + TENSION * k * k;
        this.invG[i] = 1 / G;
        if (!i) continue; // the mean level never changes: water is conserved
        const K = k * Math.tanh(k * depth);
        const w = Math.sqrt(K * G);
        this.omega[i] = w;
        this.cos[i] = Math.cos(w * dt);
        this.sin[i] = Math.sin(w * dt);
        // Ripples die within seconds, a slosh takes much longer to settle.
        this.damp[i] = Math.exp(-dt * (0.17 + 0.0016 * k * k));
        this.toPotential[i] = Math.sqrt(G / K);
        this.toShift[i] = 1 / (k * Math.tanh(k * depth));
      }

    this.coef = new Float32Array(n * 4);
    this.ux = new Float32Array(M);
    this.uz = new Float32Array(M);
    this.cx = new Float64Array(M);
    this.sx = new Float64Array(M);
    this.cz = new Float64Array(M);
    this.sz = new Float64Array(M);

    this.bandA = this.#band(SEA_A, 0, SPLIT, 11, grid);
    this.bandB = this.#band(SEA_B, SPLIT, 62, 29, gridB);
    this.wind = -0.93; // direction the sea runs towards, radians from +x to +z
    this.setSea(0.3);
  }

  // ---------------------------------------------------------------- the tank

  /** Fills c and s with cos and sin of m * angle. */
  #harmonics(angle, c, s, count) {
    const c1 = Math.cos(angle);
    const s1 = Math.sin(angle);
    let a = 1;
    let b = 0;
    for (let m = 0; m < count; m++) {
      c[m] = a;
      s[m] = b;
      const t = a * c1 - b * s1;
      b = b * c1 + a * s1;
      a = t;
    }
  }

  /** Adds a round bump of the given volume to a field of modes. Its mirror images in the walls are included. */
  #bump(dst, x, z, sigma, volume) {
    const { M, kx, ux, uz, cx, sx, cz, sz } = this;
    const lim = Math.min(M, Math.ceil((3.4 * SIDE) / (PI * sigma)));
    this.#harmonics((PI * (x + HALF)) / SIDE, cx, sx, lim);
    this.#harmonics((PI * (z + HALF)) / SIDE, cz, sz, lim);
    const q = 0.5 * sigma * sigma;
    const scale = volume / (SIDE * SIDE);
    for (let m = 0; m < lim; m++) {
      const g = (m ? 2 : 1) * Math.exp(-q * kx[m] * kx[m]);
      ux[m] = g * cx[m];
      uz[m] = g * cz[m] * scale;
    }
    const lim2 = lim * lim;
    for (let j = 0; j < lim; j++) {
      const w = uz[j];
      const row = j * M;
      const end = Math.min(lim, Math.ceil(Math.sqrt(lim2 - j * j)));
      for (let m = 0; m < end; m++) dst[row + m] += w * ux[m];
    }
    dst[0] = 0;
  }

  /** Pushes down on the water with a force (per unit density) spread over a round patch, for this step only. */
  push(x, z, sigma, force) {
    this.#bump(this.S, x, z, sigma, force);
  }

  /**
   * The push of a floating body. Water at rest under a hull is held down by exactly the hull's
   * weight, and a wide smooth patch would show that as a dent around the boat that real water
   * does not have. `resting` is the slowly varying part of the force; its dent is added back
   * to the surface, so that only the waves the body makes remain.
   */
  float(x, z, sigma, force, resting) {
    const { M, kx, ux, uz, cx, sx, cz, sz, S, fix, invG } = this;
    this.#harmonics((PI * (x + HALF)) / SIDE, cx, sx, LOW);
    this.#harmonics((PI * (z + HALF)) / SIDE, cz, sz, LOW);
    const q = 0.5 * sigma * sigma;
    const scale = 1 / (SIDE * SIDE);
    for (let m = 0; m < LOW; m++) {
      const g = (m ? 2 : 1) * Math.exp(-q * kx[m] * kx[m]);
      ux[m] = g * cx[m];
      uz[m] = g * cz[m] * scale;
    }
    for (let j = 0; j < LOW; j++) {
      const w = uz[j];
      const row = j * M;
      const low = j * LOW;
      for (let m = 0; m < LOW; m++) {
        const f = w * ux[m];
        S[row + m] += f * force;
        fix[low + m] += f * resting * invG[row + m];
      }
    }
    fix[0] = 0;
  }

  /** Moves the surface itself: a crater with a raised rim, which holds as much water as was pushed out. */
  drop(x, z, sigma, depth) {
    const v = depth * 2 * PI * sigma * sigma;
    this.#bump(this.A, x, z, sigma, -v);
    this.#bump(this.A, x, z, sigma * 1.7, v);
  }

  begin() {
    this.S.fill(0);
    this.fix.fill(0);
  }

  /** Starts out with floating bodies already settled in, instead of letting them drop. */
  settle() {
    const { A, M, fix } = this;
    for (let j = 0; j < LOW; j++) for (let m = 0; m < LOW; m++) A[j * M + m] -= fix[j * LOW + m];
  }

  /** Advances everything by one fixed step under the pressure collected since begin(). */
  step() {
    const { A, B, S, M, invG, cos, sin, damp } = this;
    // A sideways pull is a pressure that falls linearly across the tank: only odd modes along one axis.
    const [gx, gz] = this.body;
    if (gx || gz)
      for (let m = 1; m < M; m += 2) {
        const c = ((4 * SIDE) / (PI * PI * m * m)) * Math.exp(-((m / 50) ** 2));
        S[m] += gx * c;
        S[m * M] += gz * c;
      }
    for (let i = 1, n = A.length; i < n; i++) {
      const rest = S[i] * invG[i];
      const a = A[i] + rest;
      const b = B[i];
      const c = cos[i];
      const s = sin[i];
      const d = damp[i];
      A[i] = (a * c + b * s) * d - rest;
      B[i] = (b * c - a * s) * d;
    }
    this.#advance(this.bandA);
    this.#advance(this.bandB);
    this.time += this.dt;
  }

  /**
   * Linear waves never break, so a hard shake could pile them up without end. Beyond a limit this
   * takes energy out the way breaking does, measured from the level the water is trying to reach.
   */
  tame(limit = 0.40) {
    const { A, B, M, invG, body } = this;
    const rest = (m, g) => (m & 1 ? -g * ((4 * SIDE) / (PI * PI * m * m)) * invG[m] : 0);
    let e = 0;
    for (let j = 0; j < 24; j++)
      for (let m = 0; m < 24; m++) {
        const a = A[j * M + m] - (j ? 0 : rest(m, body[0])) - (m ? 0 : rest(j, body[1]));
        e += (a * a + B[j * M + m] ** 2) * (j && m ? 0.125 : 0.25);
      }
    const rms = Math.sqrt(e);
    if (rms > limit) {
      const f = Math.pow(limit / rms, 0.12);
      for (let i = 1; i < A.length; i++) {
        const j = Math.floor(i / M), m = i % M;
        const r = j ? (m ? 0 : rest(j, body[1])) : rest(m, body[0]);
        A[i] = r + (A[i] - r) * f;
        B[i] *= f;
      }
    }
    return rms;
  }

  calm() {
    this.A.fill(0);
    this.B.fill(0);
  }

  // ---------------------------------------------------------------- the sea

  #band(size, lo, hi, seed, grid) {
    const N = SEA_N;
    const rand = rng(seed);
    const b = { size, lo, hi, H: new Float32Array(N * N * 2), base: new Float32Array(N * N * 2), amp: new Float32Array(N * N), rot: new Float64Array(N * N * 2), k: new Float32Array(N * N * 3), w: new Float32Array(N * N), pre: new Float32Array(N), out: new Float32Array(N * N * 4), phase: new Float64Array(N * N * 2) };
    for (let i = 0; i < N; i++) b.pre[i] = 3 / (2 + Math.cos(((i - N / 2) * 2 * PI * grid) / size));
    for (let j = 0; j < N; j++)
      for (let i = 0; i < N; i++) {
        const o = j * N + i;
        const kx = ((i - N / 2) * 2 * PI) / size;
        const kz = ((j - N / 2) * 2 * PI) / size;
        const k = Math.hypot(kx, kz);
        const re = gaussian(rand);
        const im = gaussian(rand);
        const live = i && j && k > lo && k <= hi && k > 0;
        b.k[o * 3] = kx;
        b.k[o * 3 + 1] = kz;
        b.k[o * 3 + 2] = live ? k : 0;
        b.base[o * 2] = live ? re * Math.SQRT1_2 : 0;
        b.base[o * 2 + 1] = live ? im * Math.SQRT1_2 : 0;
        const w = live ? Math.sqrt((GRAVITY * k + TENSION * k * k * k) * Math.tanh(k * this.depth)) : 0;
        b.w[o] = w;
        b.rot[o * 2] = Math.cos(w * this.dt);
        b.rot[o * 2 + 1] = -Math.sin(w * this.dt);
        b.phase[o * 2] = b.base[o * 2];
        b.phase[o * 2 + 1] = b.base[o * 2 + 1];
      }
    return b;
  }

  /** Sea state from 0 (glassy) to 1 (gale). */
  setSea(s) {
    this.sea = s;
    const height = mix(0.03, 0.9, Math.pow(s, 1.5)); // significant wave height
    const kp = (2 * PI) / mix(2.1, 5.0, s);
    const tail = mix(0.0006, 0.0046, Math.pow(s, 0.8));
    const steer = (theta, k) => {
      // Long waves follow the wind, short ones run every way.
      const p = mix(9, 1.1, clamp((k / kp - 1) / 2.5));
      const c = Math.cos((theta - this.wind) / 2);
      return Math.pow(c * c, p) * 0.3 * Math.sqrt(p);
    };
    const shapeTail = (k) => tail * Math.pow(k, -4) * Math.exp(-1.25 * (kp / k) ** 2);
    const shapePeak = (k) => Math.pow(k, -4) * Math.exp(-0.5 * (Math.log(k / kp) / 0.3) ** 2);
    const a = this.bandA;
    const dk2 = (2 * PI / a.size) ** 2;
    let mTail = 0;
    let mPeak = 0;
    const N = SEA_N * SEA_N;
    for (let o = 0; o < N; o++) {
      const k = a.k[o * 3 + 2];
      if (!k) continue;
      const d = steer(Math.atan2(a.k[o * 3 + 1], a.k[o * 3]), k) * dk2;
      mTail += shapeTail(k) * d;
      mPeak += shapePeak(k) * d;
    }
    const gain = Math.max(0, ((height / 4) ** 2 - mTail) / mPeak);
    for (let o = 0; o < N; o++) {
      const k = a.k[o * 3 + 2];
      if (!k) continue;
      const d = steer(Math.atan2(a.k[o * 3 + 1], a.k[o * 3]), k) * dk2;
      a.amp[o] = Math.sqrt(2 * (shapeTail(k) + gain * shapePeak(k)) * d);
    }
    // Few long waves fit in the tile, so the dice matter: scale to the height that was asked for
    let e = 0;
    for (let o = 0; o < N; o++) e += 0.5 * a.amp[o] ** 2 * (a.base[o * 2] ** 2 + a.base[o * 2 + 1] ** 2);
    const fit = height / 4 / Math.sqrt(e);
    for (let o = 0; o < N; o++) a.amp[o] *= fit;
    const b = this.bandB;
    const dk2b = (2 * PI / b.size) ** 2;
    for (let o = 0; o < N; o++) {
      const k = b.k[o * 3 + 2];
      if (!k) continue;
      const c = Math.cos(Math.atan2(b.k[o * 3 + 1], b.k[o * 3]) - this.wind);
      b.amp[o] = Math.sqrt(2 * tail * Math.pow(k, -4) * dk2b * (0.1 + 0.18 * (0.5 + 0.5 * c)) * Math.exp(-((k / 52) ** 4)));
    }
  }

  #advance(b) {
    const { phase, rot } = b;
    for (let o = 0; o < phase.length; o += 2) {
      const r = phase[o];
      const i = phase[o + 1];
      phase[o] = r * rot[o] - i * rot[o + 1];
      phase[o + 1] = i * rot[o] + r * rot[o + 1];
    }
  }

  /** Packs height + i shiftX and shiftZ + i height of a band into its upload array. */
  #pack(b, ahead) {
    const N = SEA_N;
    const { phase, amp, k, out, pre, w } = b;
    for (let j = 1; j < N; j++)
      for (let i = 1; i < N; i++) {
        const o = j * N + i;
        const kk = k[o * 3 + 2];
        const q = o * 4;
        if (!kk) {
          out[q] = out[q + 1] = out[q + 2] = out[q + 3] = 0;
          continue;
        }
        const p = (N - j) * N + (N - i); // the opposite wavevector
        const f = 0.5 * pre[i] * pre[j];
        const t = w[o] * ahead; // a small turn; both wavevectors have the same frequency
        const re = f * ((phase[o * 2] + t * phase[o * 2 + 1]) * amp[o] + (phase[p * 2] + t * phase[p * 2 + 1]) * amp[p]);
        const im = f * ((phase[o * 2 + 1] - t * phase[o * 2]) * amp[o] - (phase[p * 2 + 1] - t * phase[p * 2]) * amp[p]);
        const nx = k[o * 3] / kk;
        const nz = k[o * 3 + 1] / kk;
        // shift = i * (k/|k|) * height, so i * shiftX = -(kx/|k|) * height
        out[q] = re - nx * re;
        out[q + 1] = im - nx * im;
        out[q + 2] = -nz * im - im;
        out[q + 3] = nz * re + re;
      }
    return out;
  }

  // ---------------------------------------------------------------- output

  /**
   * Coefficients for the GPU: height and height / k for every tank mode, plus both sea bands.
   * `ahead` is how long after the last step the picture is shown. Screens refresh at their own pace,
   * and without it the motion would stutter.
   */
  pack(ahead = 0) {
    const { M, A, B, omega, fix, coef, pre, toShift } = this;
    for (let j = 0; j < M; j++)
      for (let m = 0; m < M; m++) {
        const i = j * M + m;
        const h = (A[i] + B[i] * omega[i] * ahead + (j < LOW && m < LOW ? fix[j * LOW + m] : 0)) * pre[m] * pre[j];
        coef[i * 4] = h;
        coef[i * 4 + 1] = h * toShift[i];
      }
    return { tank: coef, seaA: this.#pack(this.bandA, ahead), seaB: this.#pack(this.bandB, ahead) };
  }

  /**
   * The surface at a point, as a floating body feels it.
   * out: [height, vertical speed, slope x, slope z, water speed x, water speed z]
   */
  sample(x, z, out) {
    const { M, A, B, fix, kx, omega, toPotential, cx, sx, cz, sz } = this;
    this.#harmonics((PI * (x + HALF)) / SIDE, cx, sx, LOW);
    this.#harmonics((PI * (z + HALF)) / SIDE, cz, sz, LOW);
    let h = 0, w = 0, hx = 0, hz = 0, ux = 0, uz = 0;
    for (let j = 0; j < LOW; j++) {
      let a0 = 0, a1 = 0, w0 = 0, p0 = 0, p1 = 0;
      const row = j * M;
      const low = j * LOW;
      const end = Math.ceil(Math.sqrt(LOW * LOW - j * j));
      for (let m = 0; m < end; m++) {
        const i = row + m;
        const a = A[i] + fix[low + m];
        const b = B[i];
        const c = cx[m];
        const s = sx[m] * kx[m];
        const p = b * toPotential[i];
        a0 += a * c;
        a1 += a * s;
        w0 += b * omega[i] * c;
        p0 += p * c;
        p1 += p * s;
      }
      const c = cz[j];
      const s = sz[j] * kx[j];
      h += a0 * c;
      hx -= a1 * c;
      hz -= a0 * s;
      w += w0 * c;
      ux -= p1 * c;
      uz -= p0 * s;
    }
    // Sea waves longer than about 1.3 units
    const b = this.bandA;
    const R = SEA_LONG;
    const mid = SEA_N / 2;
    const { phase, amp, k, w: om } = b;
    const step = (2 * PI) / b.size;
    this.#harmonics(step * x, cx, sx, R + 1);
    this.#harmonics(step * z, cz, sz, R + 1);
    for (let j = -R; j <= R; j++) {
      const zc = cz[Math.abs(j)];
      const zs = j < 0 ? -sz[-j] : sz[j];
      for (let i = -R; i <= R; i++) {
        if (i * i + j * j > R * R) continue;
        const o = (j + mid) * SEA_N + i + mid;
        const am = amp[o];
        if (am < 2e-4) continue;
        const xc = cx[Math.abs(i)];
        const xs = i < 0 ? -sx[-i] : sx[i];
        const er = xc * zc - xs * zs;
        const ei = xs * zc + xc * zs;
        const re = am * (phase[o * 2] * er - phase[o * 2 + 1] * ei);
        const im = am * (phase[o * 2] * ei + phase[o * 2 + 1] * er);
        const kX = k[o * 3];
        const kZ = k[o * 3 + 1];
        const v = om[o];
        h += re;
        hx -= kX * im;
        hz -= kZ * im;
        w += v * im;
        const vk = (v * re) / k[o * 3 + 2];
        ux += vk * kX;
        uz += vk * kZ;
      }
    }
    out[0] = h;
    out[1] = w;
    out[2] = hx;
    out[3] = hz;
    out[4] = ux;
    out[5] = uz;
    return out;
  }

  /**
   * The surface on a coarse n x n grid (cell centres), for drifting foam, landing spray and picking:
   * current x, current z and vertical speed of the tank, then the height with the long sea waves in it.
   */
  coarse(n, out) {
    const { M, A, B, fix, kx, toPotential, omega } = this;
    const R = 24;
    if (!this.tab || this.tab.n !== n) {
      const c = new Float32Array(n * R);
      const s = new Float32Array(n * R);
      for (let i = 0; i < n; i++)
        for (let m = 0; m < R; m++) {
          const a = kx[m] * ((i + 0.5) / n) * SIDE;
          c[i * R + m] = Math.cos(a);
          s[i * R + m] = Math.sin(a) * kx[m];
        }
      const L = SEA_LONG * 2 + 1;
      const ec = new Float32Array(n * L);
      const es = new Float32Array(n * L);
      for (let i = 0; i < n; i++)
        for (let m = 0; m < L; m++) {
          const a = (((m - SEA_LONG) * 2 * PI) / SEA_A) * (((i + 0.5) / n) * SIDE - HALF);
          ec[i * L + m] = Math.cos(a);
          es[i * L + m] = Math.sin(a);
        }
      this.tab = { n, c, s, t: new Float32Array(n * R * 4), ec, es, u: new Float32Array(n * L * 2) };
    }
    const { c, s, t, ec, es, u } = this.tab;
    for (let j = 0; j < R; j++)
      for (let i = 0; i < n; i++) {
        let p0 = 0, p1 = 0, w0 = 0, h0 = 0;
        for (let m = 0; m < R; m++) {
          const o = j * M + m;
          const p = B[o] * toPotential[o];
          p0 += p * c[i * R + m];
          p1 += p * s[i * R + m];
          w0 += B[o] * omega[o] * c[i * R + m];
          h0 += (A[o] + fix[j * LOW + m]) * c[i * R + m];
        }
        const q = (j * n + i) * 4;
        t[q] = p0;
        t[q + 1] = p1;
        t[q + 2] = w0;
        t[q + 3] = h0;
      }
    for (let j = 0; j < n; j++)
      for (let i = 0; i < n; i++) {
        let ux = 0, uz = 0, w = 0, h = 0;
        for (let r = 0; r < R; r++) {
          const q = (r * n + i) * 4;
          const cc = c[j * R + r];
          ux -= t[q + 1] * cc;
          uz -= t[q] * s[j * R + r];
          w += t[q + 2] * cc;
          h += t[q + 3] * cc;
        }
        const o = (j * n + i) * 4;
        out[o] = ux;
        out[o + 1] = uz;
        out[o + 2] = w;
        out[o + 3] = h;
      }
    const { phase, amp } = this.bandA;
    const L = SEA_LONG * 2 + 1;
    for (let j = 0; j < L; j++)
      for (let i = 0; i < n; i++) {
        let re = 0, im = 0;
        for (let m = 0; m < L; m++) {
          const o = (j - SEA_LONG + SEA_N / 2) * SEA_N + m - SEA_LONG + SEA_N / 2;
          const a = amp[o] * phase[o * 2], b = amp[o] * phase[o * 2 + 1];
          const x = ec[i * L + m], y = es[i * L + m];
          re += a * x - b * y;
          im += a * y + b * x;
        }
        u[(j * n + i) * 2] = re;
        u[(j * n + i) * 2 + 1] = im;
      }
    for (let j = 0; j < n; j++)
      for (let i = 0; i < n; i++) {
        let h = 0;
        for (let r = 0; r < L; r++) h += u[(r * n + i) * 2] * ec[j * L + r] - u[(r * n + i) * 2 + 1] * es[j * L + r];
        out[(j * n + i) * 4 + 3] += h;
      }
    return out;
  }
}
