// The architecture. Each chunk of avenue picks a district, two building lots, perhaps a
// structure that spans the road, and a back row. All local frames: x along the street,
// z out towards the street, y up; the front face of a lot is z = 0.
import { L, HW, DIP, hash, rng, pathX, pathDX, camAt, district, crossing, hall, open, place, bridged, FORE, roadY, gardenPath, walkway, busStop, crossAt, LEGS, DISTRICTS } from './path.js';
import { M, FL, WORDS, trade } from './builder.js';
import { KIND, any } from './props.js';
import { sitter, leaner, stander } from './people.js';
import { PARKED } from './cars.js';
import { hallChunk } from './hall.js';

const RED = [1, 0.13, 0.04], WARM = [1, 0.55, 0.22], SODIUM = [1, 0.5, 0.16], COOL = [0.7, 0.86, 1];
const scale = (c, k) => c.map(v => v * k), sat = v => Math.min(1, Math.max(0, v));
// seeds that give M.COLOUR its paints: brick red, ochre, teal, cream, black, bottle green, blue
const PAINT = [1, 3, 5, 7, 8, 10, 12].map(v => (v + 0.5) / 256);

// ------------------------------------------------------------------ facades
// Every facade fills a wall frame F with bays and floors.
const FAC = {
  blind(b, F, R, o) { b.blind(F, 0, F.len, 0, F.h, 0, o.mat, R()); },

  punched(b, F, R, o) {
    const cw = o.cw || R.r(3, 4.2), fh = o.fh, nb = Math.max(1, Math.round(F.len / cw)), nf = Math.max(1, Math.round(F.h / fh));
    const w = F.len / nb, h = F.h / nf, ww = w * R.r(0.42, 0.62), wh = h * R.r(0.45, 0.6), sill = h * 0.26, dep = R.r(0.5, 0.95), pm = o.mat;
    for (let j = 0; j < nf; j++) for (let i = 0; i < nb; i++) {
      const u = i * w, v = j * h, u0 = u + (w - ww) / 2, u1 = u0 + ww, s = R();
      b.r(F, u0, u1, v, v + sill, 0, pm, s, { fl: FL.SILL | FL.SOLID_SIDES }); b.r(F, u0, u1, v + sill + wh, v + h, 0, pm, s + 0.3, { fl: FL.SOLID_SIDES });
      b.r(F, u, u0, v, v + h, 0, pm, s + 0.5); b.r(F, u1, u + w, v, v + h, 0, pm, s + 0.7);
      b.window(F, u0, u1, v + sill, v + sill + wh, dep, R(), o.kind(R));
    }
  },

  // small windows gathered into runs on an otherwise blind wall
  cluster(b, F, R, o) {
    const cw = 2.1, fh = o.fh, nb = Math.max(1, Math.round(F.len / cw)), nf = Math.max(1, Math.round(F.h / fh)), w = F.len / nb, h = F.h / nf;
    const on = new Uint8Array(nb * nf), k = Math.max(2, Math.round(nb * nf / 46));
    for (let t = 0; t < k; t++) {
      const a = R.i(0, nb - 1), c = R.i(0, nf - 1), W = R.p(0.5) ? R.i(1, 2) : R.i(3, 9), H = R.p(0.5) ? R.i(2, 6) : R.i(1, 2);
      for (let j = c; j < Math.min(nf, c + H); j++) for (let i = a; i < Math.min(nb, a + W); i++) on[j * nb + i] = 1;
    }
    const sill = h * 0.24, wh = h * 0.6;
    for (let j = 0; j < nf; j++) {
      const v = j * h;
      for (let i = 0; i < nb;) {
        let e = i; const s = on[j * nb + i]; while (e < nb && on[j * nb + e] === s) e++;
        if (!s) b.r(F, i * w, e * w, v, v + h, 0, o.mat, R(), { pw: w * 2, ph: h });
        else {
          b.r(F, i * w, e * w, v, v + sill, 0, o.mat, R(), { fl: FL.SILL | FL.SOLID_SIDES }); b.r(F, i * w, e * w, v + sill + wh, v + h, 0, o.mat, R(), { fl: FL.SOLID_SIDES });
          for (let q = i; q < e; q++) {
            b.r(F, q * w, q * w + 0.28, v + sill, v + sill + wh, 0, o.mat, R()); b.r(F, (q + 1) * w - 0.28, (q + 1) * w, v + sill, v + sill + wh, 0, o.mat, R());
            b.window(F, q * w + 0.28, (q + 1) * w - 0.28, v + sill, v + sill + wh, 0.7, R(), o.kind(R), { sb: 0.01, st: 0.01 }); // a little smaller at the back: two that meet at a corner cut each other off
          }
        }
        i = e;
      }
    }
  },

  ribbon(b, F, R, o) {
    const fh = o.fh * 1.08, nf = Math.max(1, Math.round(F.h / fh)), h = F.h / nf, band = h * R.r(0.38, 0.52), end = Math.min(1.6, F.len * 0.1), dep = R.r(0.7, 1.3), proud = R.p(0.5) ? 0.35 : 0;
    const nb = Math.max(1, Math.round((F.len - end * 2) / 6.4)), w = (F.len - end * 2) / nb;
    for (let j = 0; j < nf; j++) {
      const v = j * h, a = v + h - band, s = R();
      b.r(F, 0, F.len, v, a, 0, o.mat, s, { pw: w, ph: h - band, fl: FL.SILL });
      b.r(F, 0, end, a, v + h, 0, o.mat, s + 0.2); b.r(F, F.len - end, F.len, a, v + h, 0, o.mat, s + 0.4);
      const [u0, u1, v0, v1, d] = b.hole(F, end, F.len - end, a, v + h, dep, { seed: s, mat: o.mat, head: M.SOFFIT, st: 0.02 }); // the head falls a little towards the glass: the soffit of what juts out above is level with its edge
      for (let i = 0; i < nb; i++) {
        const g0 = u0 + i * w, k = o.kind(R);
        b.glass(F, g0, g0 + w, v0, v1, d, R(), k < 0 ? 1 : k);
        if (i) pier(b, F, g0 - 0.22, g0 + 0.22, v0, v + h, d, proud || -0.12, o.mat, s);
      }
    }
  },

  // recessed glazing behind full-height fins
  fins(b, F, R, o) {
    const cw = o.cw || R.r(1.5, 2.6), nb = Math.max(2, Math.round(F.len / cw)), w = F.len / nb, fh = o.fh, nf = Math.max(1, Math.round(F.h / fh)), h = F.h / nf;
    const dep = R.r(0.7, 1.1), fw = Math.min(0.55, w * 0.24), sp = h * R.r(0.24, 0.4), seg = 4, out = R.p(0.5) ? 0.5 : 0;
    for (let j = 0; j < nf; j++) {
      const v = j * h;
      b.r(F, 0, F.len, v, v + sp, -dep + 0.3, M.BOARDH, R(), { pw: w * seg, ph: sp, a0: 0.55, a1: 0.6, fl: FL.SILL });
      const P = (u, vv, d) => [F.ax + F.tx * u + F.nx * d, F.y0 + vv, F.az + F.tz * u + F.nz * d];
      b.q([...P(0, v + sp, -dep + 0.3), ...P(F.len, v + sp, -dep + 0.3), ...P(F.len, v + sp, -dep), ...P(0, v + sp, -dep)], 0, 0, F.len, 0.3, F.len, 0.3, M.CAST, 0.2, 0.6);
      for (let i = 0; i < nb; i += seg) {
        const e = Math.min(nb, i + seg), k = o.kind(R);
        b.glass(F, i * w, e * w, v + sp, v + h, -dep, R(), k < 0 ? 1 : k);
      }
    }
    // from below one sees the undersides of the parapets, and of whatever closes the recess at the top. They fall a little towards the glass: two that meet
    // at a corner cut each other off
    const under = (v, d) => { const P = (u, v, d) => [F.ax + F.tx * u + F.nx * d, F.y0 + v, F.az + F.tz * u + F.nz * d]; b.q([...P(0, v - 0.01, -dep), ...P(F.len, v - 0.01, -dep), ...P(F.len, v, d), ...P(0, v, d)], 0, 0, F.len, d + dep, F.len, d + dep, M.CAST, 0.2, 0, 0, 0, 0, 0.6, 0.6, 0.9, 0.9); };
    for (let j = 1; j < nf; j++) under(j * h, -dep + 0.3); if (o.par !== 0) under(F.h, 0);
    for (let i = 0; i <= nb; i++) { const u = Math.min(F.len - fw / 2, Math.max(fw / 2, i * w)); pier(b, F, u - fw / 2, u + fw / 2, 0, F.h, -dep, out, M.BOARD, R(), true); }
  },

  // deep precast sun-breakers with splayed reveals
  coffer(b, F, R, o) {
    const cw = o.cw || R.r(3.2, 4.6), fh = o.fh * 1.05, nb = Math.max(1, Math.round(F.len / cw)), nf = Math.max(1, Math.round(F.h / fh)), w = F.len / nb, h = F.h / nf;
    const m = 0.2, dep = R.r(0.9, 1.6), su = w * R.r(0.1, 0.2), sb = h * R.r(0.12, 0.34), st = h * 0.08, skew = R.p(0.4);
    for (let j = 0; j < nf; j++) for (let i = 0; i < nb; i++) {
      const u = i * w, v = j * h, s = R();
      b.r(F, u, u + w, v, v + m, 0, o.mat, s); b.r(F, u, u + w, v + h - m, v + h, 0, o.mat, s);
      b.r(F, u, u + m, v + m, v + h - m, 0, o.mat, s); b.r(F, u + w - m, u + w, v + m, v + h - m, 0, o.mat, s);
      const [a, c, d, e, g] = b.hole(F, u + m, u + w - m, v + m, v + h - m, dep, { su: skew ? su * 0.5 : su, sb, st, seed: s, mat: o.mat });
      const k = o.kind(R);
      if (k < 0) b.r(F, a, c, d, e, g, M.GLOW, R(), { e: 0.5 }); else b.glass(F, a, c, d, e, g, R(), k);
    }
  },

  // recessed balconies: parapet, side walls, a glazed back wall, now and then a rail
  loggia(b, F, R, o) {
    const cw = o.cw || R.r(4.6, 6.4), fh = o.fh, nb = Math.max(1, Math.round(F.len / cw)), nf = Math.max(1, Math.round(F.h / fh)), w = F.len / nb, h = F.h / nf, dep = 1.7, rail = R.p(0.3), slab = 0.34, sw = 0.3;
    for (let j = 0; j < nf; j++) {
      const v = j * h;
      for (let i = 0; i < nb; i++) {
        const u = i * w, s = R();
        b.r(F, u, u + w, v, v + slab, 0, o.mat, s);
        b.r(F, u, u + sw, v + slab, v + h, 0, o.mat, s + 0.2); b.r(F, u + w - sw, u + w, v + slab, v + h, 0, o.mat, s + 0.4);
        const k = Math.max(0, o.kind(R)), [a, c, d, e, g] = b.hole(F, u + sw, u + w - sw, v + slab, v + h, dep, { seed: s, mat: M.CAST, head: M.SOFFIT, dark: 0.4, lit: k });
        const split = a + (c - a) * R.pick([0.35, 0.5, 0.65]);
        b.r({ ...F, top: F.y0 + v + h, fl: FL.SHELTER }, a, split, d, e, g, o.acc ? M.COLOUR : o.mat, o.acc || s, { a0: 0.5, a1: 0.4 });
        b.glass(F, split, c, d + 0.1, e, g, s, k);
        if (R.p(o.green)) ledge(b, R, F, a, c, v + slab + 0.95, 0.1); else if (R.p(0.05)) { const m = (a + c) / 2; leaner(b, R, F.ax + F.tx * m - F.nx * 0.62, F.y0 + v + slab, F.az + F.tz * m - F.nz * 0.62, Math.atan2(F.nx, F.nz) + R.r(-0.2, 0.2)); }
        if (rail) { const p = u => [F.ax + F.tx * u + F.nx * -0.1, F.az + F.tz * u + F.nz * -0.1]; const A = p(a), B = p(c); b.rail(A[0], A[1], B[0], B[1], F.y0 + v + slab); }
        else pier(b, F, a, c, v + slab, v + slab + 0.95, -0.32, 0.12, M.BOARD, R(), true);
      }
    }
  },

  // shops: stall riser, glass, a lettered fascia, an awning, and the cafe's tables outside
  shop(b, F, R, o) {
    const nb = Math.max(1, Math.round(F.len / R.r(6, 7.6))), w = F.len / nb, h = F.h, g1 = Math.min(h - 1.05, 3.1), top = g1 + 1, yaw = Math.atan2(F.nx, F.nz), out = F.out ?? 1;
    const P = (u, v, d) => [F.ax + F.tx * u + F.nx * d, F.y0 + v, F.az + F.tz * u + F.nz * d];
    for (let i = 0; i < nb; i++) {
      const u = i * w, s = R(), kind = R.p(0.36) ? 5 : 4, a = u + 0.4, c = u + w - 0.4, ink = PAINT[R.i(0, 6)];
      b.r(F, u, a, 0, top, 0, o.mat, s); b.r(F, c, u + w, 0, top, 0, o.mat, s + 0.2);
      const [p, q, r, t, g] = b.hole(F, a, c, 0, g1, 0.45, { seed: s, mat: M.CAST, head: M.SOFFIT, lit: kind });
      b.r(F, p, q, r, r + 0.42, g, M.COLOUR, ink, { a0: 0.7, a1: 0.8 }); b.glass(F, p, q, r + 0.42, t, g, s, kind);
      b.q([...P(a, g1, 0.07), ...P(c, g1, 0.07), ...P(c, top, 0.07), ...P(a, top, 0.07)], 0, 0, 1, 1, c - a, 1, M.COLOUR, R.p(0.4) ? ink : PAINT[4]);
      { const m = (a + c) / 2, l = Math.min(c - a, 6.4) / 2; b.q([...P(m - l, g1 + 0.1, 0.09), ...P(m + l, g1 + 0.1, 0.09), ...P(m + l, g1 + 0.9, 0.09), ...P(m - l, g1 + 0.9, 0.09)], 0, 0, 1, 1, l * 2, 0.8, M.WORDS, (trade(kind, s, R.i(0, 31)) + 32 * R.i(0, 7)) / 256); }
      if (R.p(0.5)) { // awning, seen from above and below
        const y0 = g1 + 0.02, y1 = g1 - 0.62, d1 = 1.55, L0 = P(a, y0, 0.08), R0 = P(c, y0, 0.08), L1 = P(a, y1, d1), R1 = P(c, y1, d1), L2 = P(a, y1 - 0.2, d1), R2 = P(c, y1 - 0.2, d1), W = c - a;
        b.q([...L1, ...R1, ...R0, ...L0], 0, 0, W, 1.6, W, 1.6, M.COLOUR, ink, 0.9); b.q([...R1, ...L1, ...L0, ...R0], 0, 0, W, 1.6, W, 1.6, M.COLOUR, ink, 0, 0, 0, 0, 0.8, 0.8, 0.5, 0.5); b.q([...L2, ...R2, ...R1, ...L1], 0, 0, W, 0.2, W, 0.2, M.COLOUR, ink, 0.5);
      }
      if (h > top + 0.05) b.r(F, u, u + w, top, h, 0, o.mat, s + 0.4);
      if (i % 2 === 0) { const l = P((a + c) / 2, 1.9, 1.7); b.light(l[0], l[1], l[2], scale(WARM, 26), 8); }
      if (!out) continue;
      const at = (kind, uu, d, yy = 0, size = 1, seed = R()) => { const q = P(uu, 0.08, d); b.prop(kind, q[0], q[1], q[2], yaw + yy, size, seed); };
      if (kind === 5) for (let k = 0, n = Math.floor(w / 2.3); k < n; k++) table(b, R, P(a + (k + 0.5) * (c - a) / n, 0.08, (o.porch ? o.porch + 0.9 : 2.5) + (k % 2) * 0.5), yaw, R.p(0.6)); // before the columns, if there are any
      else { if (R.p(0.4)) at(KIND.board, R.p(0.5) ? a + 0.5 : c - 0.5, 1.8, R.r(-0.3, 0.3)); if (R.p(0.5)) for (const uu of [a + 0.2, c - 0.2]) { at(KIND.box, uu, 0.75, 0, 0.8); at(R.p(0.5) ? KIND.ball0 : any('bush', R()), uu, 0.75, R() * 6, 0.85); b.props[b.props.length - 8] += 0.42; } if (R.p(0.3)) for (let k = 0; k < 3; k++) at(KIND.flowers0, a + 1 + k * 0.7, 0.75, R() * 6, 0.8); }
    }
  },

  // tall slits
  slots(b, F, R, o) {
    const cw = R.r(4.4, 7), nb = Math.max(1, Math.round(F.len / cw)), w = F.len / nb, sw = 0.9; let v = 0;
    while (v < F.h - 0.1) {
      let h = o.fh * R.i(3, 6); if (F.h - v - h < o.fh * 2) h = F.h - v;
      const m = 1.2;
      b.r(F, 0, F.len, v, v + m, 0, o.mat, R(), { pw: w, ph: m }); b.r(F, 0, F.len, v + h - m, v + h, 0, o.mat, R(), { pw: w, ph: m });
      for (let i = 0; i < nb; i++) {
        const u = i * w, c = u + w * 0.5, on = R.p(0.72);
        if (!on) { b.r(F, u, u + w, v + m, v + h - m, 0, o.mat, R(), { pw: w, ph: 3.3 }); continue; }
        b.r(F, u, c - sw / 2, v + m, v + h - m, 0, o.mat, R(), { pw: w / 2, ph: 3.3 }); b.r(F, c + sw / 2, u + w, v + m, v + h - m, 0, o.mat, R(), { pw: w / 2, ph: 3.3 });
        b.window(F, c - sw / 2, c + sw / 2, v + m, v + h - m, 1, R(), Math.max(0, o.kind(R)));
      }
      v += h;
    }
  },

  // ribbed shaft: cast ribs over a dark ground, as on the towers in the sunset reference
  ribs(b, F, R, o) {
    const cw = o.cw || R.r(1.5, 2.6), nb = Math.max(2, Math.round(F.len / cw)), w = F.len / nb, rw = w * R.r(0.3, 0.55), d = R.r(0.35, 0.6);
    b.blind(F, 0, F.len, 0, F.h, 0, M.BOARD, R(), { pw: w, ph: 6.6, a0: 0.75, a1: 0.8 });
    for (let i = 0; i <= nb; i++) { const u = Math.min(F.len - rw / 2, Math.max(rw / 2, i * w)); pier(b, F, u - rw / 2, u + rw / 2, 0, F.h, 0, d, o.mat, R(), true); }
  },
};

// upright standing proud of a wall, from depth d0 to d1. If it reaches into the wall, its sides and ends lie s inside the edges of its front:
// a side wall, a roof or a ceiling may be level with those
function pier(b, F, u0, u1, v0, v1, d0, d1, mat, seed, caps) {
  const P = (u, v, d) => [F.ax + F.tx * u + F.nx * d, F.y0 + v, F.az + F.tz * u + F.nz * d], w = u1 - u0, h = v1 - v0, t = d1 - d0, s = caps && d0 < 0 ? 0.02 : 0;
  const own = caps && h < 4, e0 = own ? Math.exp(-h / 7) : b.ex(F, v0), e1 = own ? 1 : b.ex(F, v1);
  b.on(F, own ? FL.SILL : 0);
  b.q([...P(u0, v0, d1), ...P(u1, v0, d1), ...P(u1, v1, d1), ...P(u0, v1, d1)], 0, 0, w, h, w, h, mat, seed, e0, e0, e1, e1);
  b.q([...P(u0 + s, v0, d0), ...P(u0 + s, v0, d1), ...P(u0 + s, v1, d1), ...P(u0 + s, v1, d0)], 0, 0, t, h, t, h, mat, seed + 0.2, e0, e0, e1, e1, 0.5, 1, 1, 0.5);
  b.q([...P(u1 - s, v0, d1), ...P(u1 - s, v0, d0), ...P(u1 - s, v1, d0), ...P(u1 - s, v1, d1)], 0, 0, t, h, t, h, mat, seed + 0.4, e0, e0, e1, e1, 1, 0.5, 0.5, 1);
  if (caps) {
    b.q([...P(u0, v1 - s, d1), ...P(u1, v1 - s, d1), ...P(u1, v1 - s, d0), ...P(u0, v1 - s, d0)], 0, 0, w, t, w, t, mat, seed, 1);
    b.q([...P(u0, v0 + s, d0), ...P(u1, v0 + s, d0), ...P(u1, v0 + s, d1), ...P(u0, v0 + s, d1)], 0, 0, w, t, w, t, mat, seed, 0, 0, 0, 0, 0.6, 0.6, 0.9, 0.9);
  }
  b.off();
}

// ------------------------------------------------------------------ volumes
// st: facade names for [front, right, back, left]
function vol(b, R, x0, x1, y0, y1, z0, z1, st, o) {
  const E = [[x0, z1, x1, z1], [x1, z1, x1, z0], [x1, z0, x0, z0], [x0, z0, x0, z1]], p = o.par ?? 1.1, th = 0.35;
  for (let i = 0; i < 4; i++) {
    const s = st[i]; if (!s) continue;
    const F = b.frame(...E[i], y0, y1, y1 + p); F.fl = p ? 0 : FL.SHELTER; F.hang = !!o.soffit;
    FAC[s](b, F, R, o);
    if (p > 0) b.r(b.frame(...E[i], y1, y1 + p), 0, F.len, 0, p, 0, o.mat, R(), { pw: 4.8, ph: p });
  }
  if (p > 0) {
    const a = x0 + th, c = x1 - th, d = z0 + th, e = z1 - th, Y = y1 + p, S = R();
    b.box(x0, Y, e, x1, Y + 0.02, z1, M.CAST, S, { mask: 16 }); b.box(x0, Y, z0, x1, Y + 0.02, d, M.CAST, S, { mask: 16 });
    b.box(x0, Y, d, a, Y + 0.02, e, M.CAST, S, { mask: 16 }); b.box(c, Y, d, x1, Y + 0.02, e, M.CAST, S, { mask: 16 });
    b.q([a, y1, d, c, y1, d, c, Y, d, a, Y, d], 0, 0, c - a, p, c - a, p, M.CAST, S, 0.7, 0.9); b.q([c, y1, e, a, y1, e, a, Y, e, c, Y, e], 0, 0, c - a, p, c - a, p, M.CAST, S, 0.7, 0.9);
    b.q([a, y1, e, a, y1, d, a, Y, d, a, Y, e], 0, 0, e - d, p, e - d, p, M.CAST, S, 0.7, 0.9); b.q([c, y1, d, c, y1, e, c, Y, e, c, Y, d], 0, 0, e - d, p, e - d, p, M.CAST, S, 0.7, 0.9);
    b.box(a, y1 - 0.1, d, c, y1, e, M.PEBBLE, S, { mask: 16, pw: 6, ph: 6 });
  } else b.box(x0, y1 - 0.16, z0, x1, y1 - 0.06, z1, M.CAST, R(), { mask: 16, pw: 5, ph: 5 }); // a little lower than the floors of what stands on it
  if (o.soffit) soffit(b, R, x0, x1, y0, o.soffit === true ? z0 : z1 - o.soffit, z1);
  if (o.roof) roof(b, R, x0 + 1, x1 - 1, y1, z0 + 1, z1 - 1);
}

// underside of a cantilever: dark board marked, with downstand ribs
function soffit(b, R, x0, x1, y, z0, z1) {
  b.box(x0, y, z0, x1, y + 0.1, z1, M.SOFFIT, R(), { mask: 32, pw: 3.2, ph: 3.2 });
  if (z1 - z0 < 2.5) return;
  const n = Math.max(2, Math.round((x1 - x0) / 3.6)), w = (x1 - x0) / n;
  for (let i = 1; i < n; i++) b.box(x0 + i * w - 0.2, y - 0.55, z0, x0 + i * w + 0.2, y, z1 - 0.7, M.SOFFIT, R(), { mask: 47, t: 0.2, b: 0 });
}

function roof(b, R, x0, x1, y, z0, z1) {
  const w = x1 - x0, d = z1 - z0; if (w < 5 || d < 4) return;
  if (y < 46 && w * d > 90 && R.p(0.5)) { // a garden, with a hut for the lift
    const g = Math.min(6, w * 0.3); b.box(x0, y, z0, x0 + g, y + 3, z0 + Math.min(5, d), M.BOARD, R(), { mask: 31 }); const a = x0 + g + 1, lawn = z1 - 1.2;
    b.box(a, y, z0 + 0.6, x1 - 0.6, y + 0.35, lawn, M.CAST, R(), { mask: 31, top: M.LAWN, pw: 4, ph: 4 });
    for (let k = 0, n = Math.min(5, Math.round(w * d / 60)); k < n; k++) plant(b, R, R.pick(['birch', 'cherry', 'cherry']), R.r(a + 1, x1 - 1.6), y + 0.3, R.r(z0 + 1.6, lawn - 1), R.r(0.5, 0.75));
    for (let k = 0, n = Math.min(12, Math.round((x1 - a) / 1.6)); k < n; k++) plant(b, R, R.pick(['bush', 'bush', 'grass', 'flowers']), Math.min(a + 0.8 + k * 1.6, x1 - 1), y + 0.3, lawn - 0.5, R.r(0.8, 1.2));
    if (R.p(0.6)) for (let k = 0; k < 2; k++) table(b, R, [R.r(x0 + 1.5, x0 + g), y, z1 - 2 - k * 2.4], 0, k); return;
  }
  const n = R.i(1, 3);
  for (let i = 0; i < n; i++) {
    const bw = R.r(3, Math.min(9, w * 0.5)), bd = R.r(3, Math.min(8, d * 0.7)), h = R.r(2.2, 5.5), x = R.r(x0, x1 - bw), z = R.r(z0, z1 - bd);
    b.box(x, y, z, x + bw, y + h, z + bd, R.pick([M.BOARD, M.CAST, M.RIB]), R(), { mask: 31 });
    b.box(x - 0.25, y + h, z - 0.25, x + bw + 0.25, y + h + 0.35, z + bd + 0.25, M.CAST, R());
    if (R.p(0.5)) b.box(x + bw * 0.2, y + 0.5, z + bd, x + bw * 0.8, y + h * 0.75, z + bd + 0.08, M.RIB, R(), { mask: 31 });
  }
  for (let i = 0, k = R.i(1, 5); i < k; i++) { const x = R.r(x0, x1), z = R.r(z0, z1), r = R.r(0.25, 0.6), P = b.circle(x, z, r, 8), h = R.r(0.8, 2.4); b.loft(P, y, P, y + h, M.METAL, R(), { sm: 1 }); b.cap(P, y + h, true, M.METAL, 0.5); }
  if (R.p(0.4)) {
    const x = R.r(x0, x1), z = R.r(z0, z1), h = R.r(8, 20);
    b.stick(x, y, z, x, y + h, z, 0.16, 0.05, M.METAL, 4);
    for (let i = 1; i < 5; i++) { const Y = y + h * (0.4 + i * 0.12), a = R() * 3; b.stick(x - Math.cos(a), Y, z - Math.sin(a), x + Math.cos(a), Y, z + Math.sin(a), 0.03, 0.03, M.METAL, 3); }
    b.box(x - 0.22, y + h, z - 0.22, x + 0.22, y + h + 0.45, z + 0.22, M.BEACON, R());
    b.light(x, y + h + 0.3, z, scale(RED, 60), 26, 2);
  }
}

// ------------------------------------------------------------------ pods, after the first reference
function pod(b, R, F, uc, v, w, h, out, kind) {
  const yaw = Math.atan2(F.nx, F.nz);
  b.push(F.ax + F.tx * uc, F.y0 + v, F.az + F.tz * uc, yaw);
  const round = R.p(0.45), c = R.r(1, 1.7), hw = w / 2, S = R(), one = R.p(0.35);
  const P = [];
  const corner = (cx, cz, a0) => { if (round) for (let i = 0; i <= 6; i++) { const a = a0 - (i / 6) * Math.PI / 2; P.push([cx + Math.cos(a) * c, cz + Math.sin(a) * c, Math.cos(a), Math.sin(a)]); } else { P.push([cx + Math.cos(a0) * c, cz + Math.sin(a0) * c]); P.push([cx + Math.cos(a0 - Math.PI / 2) * c, cz + Math.sin(a0 - Math.PI / 2) * c]); } };
  P.push([-hw, -0.3, -1, 0]);
  if (one) { P.push([-hw, out, -1, 0]); P.push([-hw, out, 0, 1]); } else corner(-hw + c, out - c, Math.PI);
  const fi = P.length - 1; // the front face starts here
  corner(hw - c, out - c, Math.PI / 2);
  P.push([hw, -0.3, 1, 0]);
  const y1 = 0.95, y2 = h - 0.95, mat = M.BOARD, skip = i => i === fi;
  const o = { open: 1, sm: round, pw: round ? 6 : 0, top: h, hang: 0, fl: round ? FL.SOLID_SIDES : 0 };
  b.loft(P, 0, P, y1, mat, S, { ...o, ph: y1 }); b.loft(P, y1, P, y2, mat, S + 0.2, { ...o, skip, ph: y2 - y1 }); b.loft(P, y2, P, h, mat, S + 0.4, { ...o, ph: h - y2 });
  // the front, with its deep window set off centre
  const G = b.frame(P[fi][0], out, P[fi + 1][0], out, y1, y2, h); const ww = Math.min(G.len * 0.66, R.r(2, 3.4)), u0 = R.p(0.6) ? G.len * 0.12 : (G.len - ww) / 2, wh = y2 - y1;
  b.r(G, 0, u0, 0, wh, 0, mat, S + 0.5); b.r(G, u0 + ww, G.len, 0, wh, 0, mat, S + 0.6);
  b.window(G, u0, u0 + ww, 0, wh, 0.95, R(), kind);
  if (kind === 1) b.light(P[fi][0] + u0 + ww / 2, y1 + wh / 2, out + 0.3, scale(RED, 9), 9, 1);
  // roof terrace
  const inner = P.map(p => [p[0] * 0.94, p[1] > 0 ? p[1] - 0.35 : p[1]]);
  b.loft(P, h, inner, h + 0.01, M.CAST, S, { open: 1, e0: 1, e1: 1 });
  b.cap(inner, h - 0.4, true, M.PEBBLE, S); b.loft(inner.slice().reverse(), h - 0.4, inner.slice().reverse(), h, M.CAST, S, { open: 1 });
  if (R.p(0.45)) { for (let i = 1; i < inner.length - 2; i++) if (Math.hypot(inner[i + 1][0] - inner[i][0], inner[i + 1][1] - inner[i][1]) > 1.2) b.rail(inner[i][0], inner[i][1], inner[i + 1][0], inner[i + 1][1], h); }
  if (R.p(0.55)) { plant(b, R, R.pick(['ficus', 'ball', 'cherry']), R.r(-0.3, 0.3) * hw, h - 0.4, out * 0.4, R.r(0.55, 0.9)); for (let k = 0; k < 3; k++) plant(b, R, 'bush', R.r(-0.75, 0.75) * hw, h - 0.4, out - R.r(0.8, 1.4), R.r(0.8, 1.2)); if (R.p(0.6)) b.prop(KIND.trail0, R.r(-0.4, 0.4) * hw, h, out - 0.05, 0, R.r(0.9, 1.4), R()); }
  // sloping underside, always darker and warmer than the walls
  const drop = R.r(1, 2.4), Q = P.map(p => [p[0] * 0.8, p[1] <= 0 ? p[1] : p[1] * 0.18, 0, 0]);
  b.loft(Q, -drop, P.map(p => [p[0], p[1]]), 0, M.SOFFIT, S, { open: 1, e0: 0, e1: 0.05, a0: 0.55, a1: 0.95 });
  b.cap(Q, -drop, false, M.SOFFIT, S, 0.6, 0);
  b.pop();
}

function recess(b, F, R, u0, u1, v0, v1, o) {
  // where two of them meet at a corner, the floor and the ceiling of the one in front lie over those of the one at the side
  const s = F.nz > 0.5 ? 0 : 0.04, [a, c, d, e, g] = b.hole(F, u0, u1, v0 - s, v1 + s, 3, { mat: M.CAST, head: M.SOFFIT, dark: 0.3, seed: R() }), h = v1 - v0;
  b.r({ ...F, top: F.y0 + v1, fl: FL.SHELTER }, a, c, d, d + h * 0.42, g, M.BOARD, R(), { a0: 0.45, a1: 0.4 });
  b.glass(F, a, c, d + h * 0.42, e, g, R(), R.p(o.red) ? 1 : 0);
  pier(b, F, u0, u1, v0, v0 + h * 0.36, -0.4, R.r(0.05, 0.9), M.BOARD, R(), true);
}

// ------------------------------------------------------------------ archetypes
const A = {
  pods(b, R, W, D, o) {
    const nx = Math.max(3, Math.round(W / 8.4)), w = W / nx, h = 8.2, nf = R.i(5, 11), H = nf * h, base = 6;
    // plinth and shafts
    vol(b, R, -W / 2, W / 2, 0, base, -D, 0, ['shop', 'blind', null, 'blind'], { ...o, par: 0, fh: 2 });
    const face = (F, n) => {
      const cw = F.len / n, taken = new Set();
      for (let j = 0; j < nf; j++) for (let i = 0; i < n; i++) {
        const u = i * cw, v = j * h, stag = (i + j) % 2, r = R();
        if (stag && r < 0.72 && !taken.has(i + ',' + (j - 1))) {
          b.r(F, u, u + cw, v, v + h, 0, M.BOARD, R(), { pw: cw / 2, ph: h / 2 });
          pod(b, R, F, u + cw / 2 + R.r(-0.5, 0.5), v + R.r(0.8, 1.8), cw * R.r(0.78, 1.05), R.r(5.2, 6.6), R.r(2.6, 5), R.p(o.red + 0.06) ? 1 : 0); taken.add(i + ',' + j);
        } else if (r < 0.45) recess(b, F, R, u, u + cw, v, v + h, o);
        else if (r < 0.7) { const a = u + cw * 0.22, c = u + cw * 0.78; b.r(F, u, a, v, v + h, 0, M.BOARD, R()); b.r(F, c, u + cw, v, v + h, 0, M.BOARD, R()); b.r(F, a, c, v, v + 2.8, 0, M.BOARD, R()); b.r(F, a, c, v + 6, v + h, 0, M.BOARD, R()); b.window(F, a, c, v + 2.8, v + 6, 1.2, R(), o.kind(R)); }
        else b.r(F, u, u + cw, v, v + h, 0, M.BOARD, R(), { pw: cw / 2, ph: h / 2 });
      }
    };
    face(b.frame(-W / 2, 0, W / 2, 0, base, base + H, base + H + 1), nx);
    face(b.frame(-W / 2, -D, -W / 2, 0, base, base + H, base + H + 1), Math.max(2, Math.round(D / 8.4)));
    face(b.frame(W / 2, 0, W / 2, -D, base, base + H, base + H + 1), Math.max(2, Math.round(D / 8.4)));
    vol(b, R, -W / 2, W / 2, base + H, base + H + 0.6, -D, 0, ['blind', 'blind', 'blind', 'blind'], { ...o, roof: true });
    // service shafts standing proud, splitting the frontage
    for (let k = 0, n = R.i(1, 3); k < n; k++) { const x = -W / 2 + w * R.i(1, nx - 1), s = R.r(1.2, 2.4), t = R.r(0.8, 2.4), hh = base + H + R.r(3, 12); b.box(x - s, 0, -3, x + s, hh, t, R.pick([M.BOARD, M.RIB]), R(), { mask: 31, pw: s * 2, ph: 8.2 }); b.clear(x - s - 1.5, x + s + 1.5, -3, t + .95, KIND.round); }
    return base + H;
  },

  // shifted masses with big overhangs, after the second reference
  cantilever(b, R, W, D, o) {
    let y = 0; const n = R.i(3, 5); const reach = o.wide ? 13 : 8;
    const lw = W * R.r(0.36, 0.5), lx = R.r(-W * 0.2, W * 0.2);
    let bx0 = lx - lw / 2, bx1 = lx + lw / 2, bz0 = -D, bz1 = R.r(-6, -3);
    for (let i = 0; i < n; i++) {
      const last = i === n - 1, h = (i % 2 ? R.r(9, 18) : R.r(14, 30)) * (last ? 1.2 : 1);
      let x0 = bx0, x1 = bx1, z0 = bz0, z1 = bz1;
      if (i % 2) { x0 = Math.max(-W / 2 - 3, x0 - R.r(3, 12)); x1 = Math.min(W / 2 + 3, x1 + R.r(3, 12)); z1 = Math.min(reach, bz1 + R.r(6, 14)); }
      else if (i) { const s = R.r(0.55, 0.85), cw = (x1 - x0) * s, c = R.r(x0 + cw / 2, x1 - cw / 2); x0 = c - cw / 2; x1 = c + cw / 2; z1 = Math.min(z1 - R.r(1, 8), 2); z1 = Math.max(z1, z0 + 9); }
      const f = i % 2 ? R.pick(['cluster', 'cluster', 'ribbon', 'coffer']) : R.pick(['cluster', 'slots', 'ribs', 'fins']);
      vol(b, R, x0, x1, y, y + h, z0, z1, [f, R.pick(['cluster', 'blind', 'slots']), i > 2 ? 'blind' : null, R.pick(['cluster', 'blind', 'slots'])], { ...o, soffit: i % 2 === 1, roof: true, par: last || i % 2 ? 1.4 : 0 });
      if (i % 2 && z1 - bz1 > 5) {
        // raking struts under the overhang
        for (const x of [bx0 + 1.5, (bx0 + bx1) / 2, bx1 - 1.5]) { const t = 0.7, r = z1 - bz1 - 1, S = R(), dn = Math.min(r * 1.4, y - 2);
          const a = [x - t, y - dn, bz1], c = [x + t, y - dn, bz1], d = [x + t, y, bz1 + r], e = [x - t, y, bz1 + r], a2 = [x - t, y - dn + 2, bz1], c2 = [x + t, y - dn + 2, bz1], d2 = [x + t, y, bz1 + r - 1.6], e2 = [x - t, y, bz1 + r - 1.6], l = Math.hypot(r, dn);
          b.q([...a, ...c, ...d, ...e], 0, 0, t * 2, l, t * 2, l, M.SOFFIT, S, 0, 0.2);
          b.q([...c, ...c2, ...d2, ...d], 0, 0, 1.8, l, 1.8, l, M.BOARD, S, 0, 0.3); b.q([...a2, ...a, ...e, ...e2], 0, 0, 1.8, l, 1.8, l, M.BOARD, S, 0, 0.3); }
      }
      y += h; bx0 = x0; bx1 = x1; bz0 = z0; bz1 = z1;
    }
    return y;
  },

  // colonnade, finned body, heavy attic and a blind stair tower, after the third reference
  fins(b, R, W, D, o) {
    const base = R.r(5.5, 8), H = R.i(6, 14) * o.fh, att = R.r(4, 9), x0 = -W / 2, x1 = W / 2, tw = R.r(6, 10), side = R.p(0.5) ? 1 : -1, body = R.pick(['fins', 'fins', 'ribbon', 'coffer']);
    const a = side > 0 ? x0 : x0 + tw, c = side > 0 ? x1 - tw : x1;
    vol(b, R, a + 0.5, c - 0.5, 0, base, -D, -4, [R.p(0.7) ? 'shop' : 'ribbon', null, null, null], { ...o, par: 0, fh: base, porch: 4 });
    { // its side, where the stair tower does not hide it, and the ceiling of the gap that leaves
      const l = side > 0, x = l ? a + 0.5 : c - 0.5, F = b.frame(x, l ? -D : -4, x, l ? -4 : -D, 0, base); F.fl = FL.SHELTER; b.blind(F, 0, F.len, 0, base, 0, o.mat, 0.5);
      b.box(l ? a : x, base, -D, l ? x : c, base + 0.1, -4, M.SOFFIT, 0.5, { mask: 32, pw: 0.5, ph: 3.2 });
    }
    colonnade(b, R, a, c, base, -0.9, o);
    vol(b, R, a, c, base, base + H, -D, 0, [body, body, null, body], { ...o, par: 0, soffit: 4 });
    vol(b, R, a - 0.8, c + 0.8, base + H, base + H + att, -D, R.r(0.8, 3), [R.pick(['slots', 'blind', 'ribs']), 'blind', null, 'blind'], { ...o, soffit: 6, roof: true });
    const t0 = side > 0 ? c : x0, hh = base + H + att + R.r(4, 16), tz = R.r(0.5, 2.5), tf = R.pick(['ribs', 'blind', 'slots']);
    vol(b, R, t0, t0 + tw, 0, hh, -D * 0.6, tz, [tf, 'ribs', 'blind', 'blind'], { ...o, mat: M.BOARD });
    sign(b, R, t0 + tw / 2, hh - 6, tf === 'ribs' ? tz + 0.6 : tz, tw * 0.7);
    return hh;
  },

  coffer(b, R, W, D, o) {
    const base = R.r(5, 9), nf = R.i(7, 17), H = nf * o.fh, x0 = -W / 2, x1 = W / 2, st = R.pick(['coffer', 'coffer', 'punched']);
    vol(b, R, x0 + 3, x1 - 3, 0, base, -D + 2, -5, [R.p(0.7) ? 'shop' : 'ribbon', 'blind', null, 'blind'], { ...o, par: 0, fh: base, porch: 5 });
    colonnade(b, R, x0 + 0.6, x1 - 0.6, base, -1, o);
    vol(b, R, x0, x1, base, base + H, -D, 0, [st, st, null, st], { ...o, soffit: 6, roof: true, par: 2.4 });
    if (R.p(0.6)) { const w = R.r(6, 11), x = R.r(x0 + 4, x1 - w - 4); vol(b, R, x, x + w, 0, base + H + R.r(6, 14), -D * 0.8, 1.6, ['ribs', 'blind', 'blind', 'blind'], { ...o, mat: M.BOARD }); b.clear(x - 1.5, x + w + 1.5, -5, 2, KIND.round); }
    return base + H;
  },

  // blind ribbed towers with a few huge glowing openings, after the fourth reference
  monolith(b, R, W, D, o) {
    const n = R.i(2, 4); let x = -W / 2, top = 0; const ws = []; let s = 0; for (let i = 0; i < n; i++) { ws.push(R.r(0.7, 1.4)); s += ws[i]; }
    for (let i = 0; i < n; i++) {
      const w = ws[i] / s * W, h = R.r(26, 74), z1 = R.r(-6, 1), F = b.frame(x, z1, x + w, z1, 0, h, h + 1), gap = 0.6;
      top = Math.max(top, h);
      const glow = w > 8 && R.p(0.8), st = R.pick(['ribs', 'ribs', 'fins']);
      vol(b, R, x + gap / 2, x + w - gap / 2, 0, h, -D, z1, [glow ? null : st, 'ribs', 'blind', 'ribs'], { ...o, par: 1.4, cw: R.r(1.6, 3), mat: M.BOARD, roof: true });
      if (glow) {
        // split the front into bands; some of them are framed voids
        let v = 0; const m = 1.1, k = R.r(1.7, 2.8);
        const parts = [[0, R.r(4, 8), 0], [0, R.r(6, 10), 1], [0, R.r(10, 16), 0], [0, R.r(5, 9), 1], [0, 400, 0]];
        for (const [, hh, g] of parts) {
          const v1 = Math.min(h, v + hh); if (v1 - v < 1.5) break;
          const G = b.frame(x + gap / 2, z1, x + w - gap / 2, z1, v, v1, h + 1);
          if (g && v1 < h - 2) {
            const u0 = m, u1 = G.len * (R.p(0.4) ? R.r(0.5, 0.75) : 1) - m;
            pier(b, G, 0, G.len, 0, m, 0, 0.7, M.CAST, R(), true); pier(b, G, 0, G.len, G.h - m, G.h, 0, 0.7, M.CAST, R(), true);
            pier(b, G, 0, u0, m, G.h - m, 0, 0.7, M.CAST, R()); pier(b, G, u1, G.len, m, G.h - m, 0, 0.7, M.CAST, R());
            const [a, c, d, e, q] = b.hole(G, u0, u1, m, G.h - m, 2.2, { mat: M.CAST, head: M.SOFFIT, dark: 0.5 });
            b.r(G, a, c, d, e, q, M.GLOW, R(), { e: 0.5 });
            for (let t = a + k; t < c - 0.6; t += k) pier(b, G, t - 0.1, t + 0.1, d, e, q, q + 0.5, M.METAL, R());
            b.light(x + gap / 2 + (u0 + u1) / 2, v + (v1 - v) * 0.4, z1 + 1.9, scale([1, 0.40, 0.11], 62), 24, 1);
          } else FAC[st](b, G, R, { ...o, mat: M.BOARD, cw: k });
          v = v1;
        }
        // the parapet, and what the bands have left over below it
        const T = b.frame(x + gap / 2, z1, x + w - gap / 2, z1, v, h + 1.4); b.r(T, 0, T.len, 0, T.h, 0, M.BOARD, 0.4, { pw: 4.8, ph: 1.4 });
      }
      x += w;
    }
    return top;
  },

  // stepped housing, either receding from the street or leaning over it
  ziggurat(b, R, W, D, o) {
    const inv = o.inv ?? R.p(0.4), nf = inv ? R.i(4, 6) : R.i(6, 9), h = 3.5, step = inv ? R.r(1.4, 2.2) : R.r(2.2, 3), x0 = -W / 2, x1 = W / 2, base = inv ? 9 : 4.5, nb = Math.round(W / 6.4), w = W / nb;
    if (inv) {
      const z = -nf * step - 1;
      vol(b, R, x0 + 8, x1 - 8, 0, base, -D, z - 3, ['ribbon', 'blind', null, 'blind'], { ...o, par: 0, fh: base });
      for (let i = 0; i <= nb; i += 2) { const x = Math.min(x1 - 0.7, Math.max(x0 + 0.7, x0 + i * w)); rake(b, R, x, 0.65, 0, base, z - 4, z + 1.5, -1); }
    } else vol(b, R, x0, x1, 0, base, -D, 0, ['shop', 'blind', null, 'blind'], { ...o, par: 1, fh: 1.5 });
    for (let j = 0; j < nf; j++) {
      const y = base + j * h, z1 = inv ? -(nf - 1 - j) * step : -(j + 1) * step, next = inv ? z1 : -(j + 2) * step, zb = Math.min(-D, z1 - 8);
      const F = b.frame(x0, z1, x1, z1, y, y + h, y + h + 1); if (inv) F.fl = FL.SHELTER;
      FAC[inv ? 'ribbon' : 'loggia'](b, F, R, { ...o, fh: h, cw: w, green: 0.16 });
      const foot = inv || j ? 0 : 1; // the parapet round the base covers the first metre
      b.r(b.frame(x1, z1, x1, zb, y, y + h), 0, z1 - zb, foot, h, 0, M.BOARD, R(), { pw: 4, ph: h }); b.r(b.frame(x0, zb, x0, z1, y, y + h), 0, z1 - zb, foot, h, 0, M.BOARD, R(), { pw: 4, ph: h });
      if (inv) { const s = R(); if (j) b.box(x0, y, z1 - step, x1, y + 0.1, z1, M.SOFFIT, s, { mask: 32, pw: w, ph: step }); else soffit(b, R, x0, x1, y, zb, z1); }
      else {
        // terrace with planter
        b.box(x0, y + h - 0.2, next - 0.2, x1, y + h, z1, M.PAVE, R(), { mask: 16, pw: 3, ph: 3 });
        b.box(x0 + 0.04, y + h - 0.2, z1 - 0.9, x1 - 0.04, y + h + 0.9, z1 + 0.25, M.BOARDH, R(), { pw: w, ph: 1.1 });
        for (let i = 0; i < nb; i++) if (R.p(0.72)) { const x = x0 + (i + 0.5) * w; for (let k = 0; k < 3; k++) plant(b, R, R.pick(['bush', 'bush', 'fern', 'flowers', 'grass']), x + (k - 1) * w * 0.3, y + h + 0.72, z1 - 0.35, R.r(0.75, 1.15)); for (let k = 0; k < 2; k++) if (R.p(0.7)) b.prop(KIND.trail0, x + (k - 0.5) * w * 0.45, y + h + 0.9, z1 + 0.2, 0, R.r(0.9, 1.4), R()); }
      }
    }
    const y = base + nf * h, zt = inv ? 0 : -(nf + 1) * step;
    vol(b, R, x0, x1, y, y + 0.5, Math.min(-D, zt - 8), zt, ['blind', 'blind', 'blind', 'blind'], { ...o, roof: true });
    // cross walls that carry the section to the ground
    if (!inv) for (let i = 0; i <= nb; i += 3) { const x = Math.min(x1 - 0.3, Math.max(x0 + 0.3, x0 + i * w)); rake(b, R, x, 0.28, base, y - 0.02, 0.4, -nf * step + 0.4, 1, 1.4); }
    return y;
  },

  // slab with a detached stair tower and bridges, after Trellick
  slab(b, R, W, D, o) {
    const nf = R.i(12, 22), H = nf * o.fh, tw = 7, g = 5, side = R.p(0.5) ? 1 : -1, x0 = side > 0 ? -W / 2 : -W / 2 + tw + g, x1 = side > 0 ? W / 2 - tw - g : W / 2, base = 5, d = Math.min(D, 14);
    colonnade(b, R, x0, x1, base, -1, o);
    vol(b, R, x0 + 1, x1 - 1, 0, base, -d, -5, ['shop', 'blind', null, 'blind'], { ...o, par: 0, fh: base, porch: 5 });
    vol(b, R, x0, x1, base, base + H, -d, 0, ['loggia', 'cluster', 'punched', 'cluster'], { ...o, soffit: 6, roof: true, cw: 5.4 });
    const t0 = side > 0 ? W / 2 - tw : -W / 2, th = base + H + R.r(7, 12);
    vol(b, R, t0, t0 + tw, 0, th - 8, -9, -1, ['slots', 'blind', 'blind', 'blind'], { ...o, mat: M.BOARD, par: 0 });
    vol(b, R, t0 - 1, t0 + tw + 1, th - 8, th, -10, 2.4, ['cluster', 'ribbon', 'blind', 'ribbon'], { ...o, mat: M.BOARD, soffit: true, roof: true });
    const b0 = side > 0 ? x1 : t0 + tw;
    for (let j = 2; j < nf; j += 3) { const y = base + j * o.fh; b.box(b0, y, -6.5, b0 + g, y + 2.7, -3.5, M.BOARDH, R(), { mask: 53, bot: M.SOFFIT }); b.box(b0 + 0.8, y + 0.9, -3.5, b0 + g - 0.8, y + 2.1, -3.45, M.GLASS, R(), { mask: 1, t: 0.03, b: 0.03 }); }
    sign(b, R, t0 + tw / 2, th - 13, -1, 4.4);
    return th;
  },

  // drums with ring balconies
  drums(b, R, W, D, o) {
    const n = W > 44 ? 3 : 2; let top = 0;
    vol(b, R, -W / 2, W / 2, 0, 6, -D, -1, ['shop', 'blind', null, 'blind'], { ...o, par: 1.1, fh: 6 });
    for (let i = 0; i < n; i++) {
      const r = Math.min(W / n / 2 - 1.2, R.r(6.5, 9)), x = -W / 2 + (i + 0.5) * W / n, z = -r - R.r(2, 6), nf = R.i(9, 19), fh = 3.3, y0 = 6 + (i % 2) * 0.02, H = nf * fh, N = 24; // the balconies of neighbours overlap, so they are not quite level
      const C = b.circle(x, z, r, N), petals = R.p(0.6), S = R();
      top = Math.max(top, y0 + H);
      for (let j = 0; j < nf; j++) {
        const y = y0 + j * fh;
        for (let k = 0; k < N; k++) {
          const a = C[k], c = C[(k + 1) % N], F = b.frame(a[0], a[1], c[0], c[1], y, y + fh, y + fh); F.fl = FL.SHELTER | FL.SOLID_SIDES;
          b.r(F, 0, F.len, 0, 0.5, 0, M.CAST, S);
          if (k % 3 === 0) b.r(F, 0, F.len, 0.5, fh, 0, M.BOARD, S + 0.2); else b.glass(F, 0, F.len, 0.5, fh, -0.15, hash(k, j + i * 50), Math.max(0, o.kind(R)));
        }
        const ro = r + 1.7, pet = kk => (petals ? ro + 0.55 * Math.abs(Math.sin((kk / N) * Math.PI * 6)) : ro);
        const O = b.circle(x, z, 1, petals ? 48 : N).map((p, k) => { const q = petals ? r + 1.1 + 1.1 * Math.abs(Math.sin((k / 48) * Math.PI * 8)) : pet(k); return [x + p[2] * q, z + p[3] * q, p[2], p[3]]; }), I = O.map(p => [x + (p[0] - x) * 0.965, z + (p[1] - z) * 0.965]);
        b.loft(O, y - 0.15, O, y + 0.95, M.BOARD, S + j * 0.13, { sm: !petals, pw: 5, top: y + 0.95, hang: y - 0.15, ph: 1.1, fl: FL.SOLID_SIDES });
        b.loft(O, y + 0.95, I, y + 0.96, M.CAST, S, { e0: 1, e1: 1 }); b.loft(I.slice().reverse(), y + 0.1, I.slice().reverse(), y + 0.95, M.CAST, S);
        b.cap(O, y - 0.15, false, M.SOFFIT, S, 0.8, 0); b.cap(I, y + 0.1, true, M.CAST, S, 0.7, 0.2);
      }
      const T = b.circle(x, z, r + 0.6, N); b.loft(T, y0 + H, T, y0 + H + 2.2, M.BOARD, S, { sm: 1, pw: 5 }); b.cap(T, y0 + H + 2.2, true, M.PEBBLE, S); b.cap(T, y0 + H, false, M.SOFFIT, S, 0.8, 0);
      const U = b.circle(x, z, r * 0.45, 14); b.loft(U, y0 + H + 2.2, U, y0 + H + 6, M.RIB, S, { sm: 1, pw: 3 }); b.cap(U, y0 + H + 6, true, M.CAST, S);
    }
    return top;
  },

  // open ground with a monument
  plaza(b, R, W, D, o) {
    for (let i = 0; i < 4; i++) b.box(-W / 2 + i * 1.2, i * 0.42, -D + i, W / 2 - i * 1.2, i * 0.42 + 0.42, -2 - i * 1.2, M.PAVE, R(), { mask: 31, pw: 2.4, ph: 2.4 });
    const y = 1.68, z = -D * 0.45, k = R.i(0, 3);
    if (k === 0) { // split wings
      const H = R.r(20, 32), w = R.r(7, 11);
      for (const s of [-1, 1]) for (let j = 0; j < 3; j++) wing(b, R, s, w * (1 + j * 0.42), H * (1 - j * 0.24), z - j * 1.9 + 2, y, 1.5);
      b.light(0, y + 1.5, z + 6, scale(WARM, 160), 26);
    } else if (k === 1) { // stack of turned blocks
      let Y = y; for (let j = 0, n = R.i(5, 8); j < n; j++) { const s = 7.5 * (0.7 + 0.5 * Math.abs(Math.sin(j * 1.7 + 1))), h = R.r(2.4, 4.6); b.push(0, Y, z, j * 0.42); b.box(-s / 2, 0, -s / 2, s / 2, h, s / 2, j % 2 ? M.CAST : M.BOARD, R(), { bot: M.SOFFIT }); b.pop(); Y += h; }
      b.light(0, y + 1.5, z + 8, scale(WARM, 160), 24);
    } else if (k === 2) { // concentric rings on a plinth
      const r = R.r(7, 10); b.box(-3, y, z - 2, 3, y + 3, z + 2, M.BOARD, R());
      for (let j = 0; j < 3; j++) ring(b, R, 0, y + 3 + r, z + (j - 1) * 2.2, r * (1 - j * 0.2), r * (1 - j * 0.2) - 1.7, 1.7);
      b.light(0, y + 4, z, scale(RED, 130), 24);
    } else { // forest of slabs
      for (let j = 0; j < 9; j++) { const h = R.r(6, 24), w = R.r(1.6, 4); b.push(R.r(-W * 0.32, W * 0.32), y, z + R.r(-7, 7), R.r(-0.5, 0.5)); b.box(-w / 2, 0, -0.6, w / 2, h, 0.6, R.pick([M.BOARD, M.CAST, M.RIB]), R(), { mask: 31, pw: w, ph: 3.2 }); b.pop(); }
    }
    const sp = R.pick(['plane', 'birch', 'cherry', 'column']); for (let j = 0; j < 5; j++) plant(b, R, sp, -W / 2 + 5 + (W - 10) * (j / 4) + R.r(-1, 1), y, -D + 5 + R.r(-1, 1), R.r(0.7, 0.95));
    for (const s of [-1, 1]) { bed(b, R, s * W * 0.33 - 5, -6.2, s * W * 0.33 + 5, -4.4, y - 0.02, 0.45, ['bush', 'grass', 'flowers', 'fern']); for (let j = 0; j < 2; j++) { const x = s * W * 0.33 + (j - 0.5) * 5; b.prop(KIND.bench, x, y, -7.1, Math.PI, 1, R()); if (R.p(0.7)) sitter(b, R, x + R.r(-0.5, 0.5), y, -7.1, Math.PI); } }
    for (let j = 0; j < 4; j++) stander(b, R, R.r(-W * 0.3, W * 0.3), y, R.r(-9.5, -8), R() * 6.28);
    vol(b, R, -W / 2, W / 2, 0, R.r(16, 34), -D - 12, -D, [R.pick(['coffer', 'punched', 'fins']), 'blind', null, 'blind'], { ...o, roof: true });
    return 30;
  },
};

function wing(b, R, s, w, h, z, y, t) {
  // a leaning blade cut to a point
  const P = [[s * 0.7, 0], [s * 3.2, 0], [s * w, h], [s * (w - 2.6), h * 1.12], [s * 1.6, h * 0.42]], S = R();
  const Q = s > 0 ? P : P.slice().reverse(), n = Q.length;
  for (const f of [1, 0]) for (let i = 1; i < n - 1; i++) { const a = Q[0], c = f ? Q[i] : Q[i + 1], d = f ? Q[i + 1] : Q[i], Z = z + (f ? t / 2 : -t / 2); b.q([a[0], y + a[1], Z, c[0], y + c[1], Z, d[0], y + d[1], Z, d[0], y + d[1], Z], 0, 0, 4, 4, -40, -40, M.BOARD, S, a[1] / h, c[1] / h, d[1] / h, d[1] / h); }
  for (let i = 0; i < n; i++) { const a = Q[i], c = Q[(i + 1) % n], l = Math.hypot(c[0] - a[0], c[1] - a[1]); b.q([a[0], y + a[1], z - t / 2, c[0], y + c[1], z - t / 2, c[0], y + c[1], z + t / 2, a[0], y + a[1], z + t / 2], 0, 0, l, t, l, t, M.CAST, S + 0.3, 0.6, 0.6); }
}

function ring(b, R, x, y, z, r, ri, t) {
  const N = 40, S = R(), P = (a, q, Z) => [x + Math.cos(a) * q, y + Math.sin(a) * q, Z], z0 = z - t / 2, z1 = z + t / 2;
  for (let i = 0; i < N; i++) {
    const a = i / N * Math.PI * 2, c = (i + 1) / N * Math.PI * 2, u = a * r, u1 = c * r;
    const Q = (p, d) => b.q(p, u, 0, u1, d, -3, -d, M.BOARD, S, 0.5, 0.5);
    Q([...P(a, r, z1), ...P(a, r, z0), ...P(c, r, z0), ...P(c, r, z1)], t); Q([...P(a, ri, z0), ...P(a, ri, z1), ...P(c, ri, z1), ...P(c, ri, z0)], t);
    Q([...P(a, ri, z1), ...P(a, r, z1), ...P(c, r, z1), ...P(c, ri, z1)], r - ri); Q([...P(a, r, z0), ...P(a, ri, z0), ...P(c, ri, z0), ...P(c, r, z0)], r - ri);
  }
}

// slab whose front edge slopes from (z0 at y0) to (z1 at y1)
function rake(b, R, x, t, y0, y1, z0, z1, dir, deep = 4) {
  const S = R(), l = Math.hypot(y1 - y0, z1 - z0), a = [x - t, y0, z0], c = [x + t, y0, z0], d = [x + t, y1, z1], e = [x - t, y1, z1], B = deep;
  b.q([...a, ...c, ...d, ...e], 0, 0, t * 2, l, t * 2, l, M.CAST, S, 0.2, 0.8);
  b.q([...c, x + t, y0, z0 - B, x + t, y1, z1 - B, ...d], 0, 0, B, l, B, l, M.BOARD, S, 0.2, 0.2, 0.9, 0.9);
  b.q([x - t, y0, z0 - B, ...a, ...e, x - t, y1, z1 - B], 0, 0, B, l, B, l, M.BOARD, S, 0.2, 0.2, 0.9, 0.9);
  b.q([x + t, y0, z0 - B, x - t, y0, z0 - B, x - t, y1, z1 - B, x + t, y1, z1 - B], 0, 0, t * 2, l, t * 2, l, M.CAST, S, 0.2, 0.8);
  b.q([...e, ...d, x + t, y1, z1 - B, x - t, y1, z1 - B], 0, 0, t * 2, B, t * 2, B, M.CAST, S, 1);
}

function colonnade(b, R, x0, x1, h, z, o) {
  const n = Math.max(2, Math.round((x1 - x0) / 6.4)), w = (x1 - x0) / n, k = R.i(0, 2);
  for (let i = 0; i <= n; i++) {
    const x = Math.min(x1 - 0.8, Math.max(x0 + 0.8, x0 + i * w)), S = R();
    if (k === 0) b.box(x - 0.45, 0, z - 1.5, x + 0.45, h, z + 0.5, M.BOARD, S, { mask: 15, t: 0.3, ab: 0.8 });
    else if (k === 1) { // splayed column head
      const p = (a, d) => [[x - a, z - 0.5 + d], [x + a, z - 0.5 + d], [x + a, z - 0.5 - d], [x - a, z - 0.5 - d]];
      b.loft(p(0.42, 0.42), 0, p(0.42, 0.42), h * 0.5, M.BOARD, S, { e1: 0.2, a0: 0.8 }); b.loft(p(0.42, 0.42), h * 0.5, p(1.5, 1), h, M.BOARD, S, { e0: 0.1, e1: 0.3 });
    } else { const P = b.circle(x, z - 0.5, 0.55, 12); b.loft(P, 0, P, h, M.BOARD, S, { sm: 1, pw: 1.7, e1: 0.3, a0: 0.8 }); }
  }
  if (o.lights) for (let i = 1; i < n; i += 2) { b.box(x0 + (i + 0.5) * w - 0.7, h - 0.12, z - 2.4, x0 + (i + 0.5) * w + 0.7, h - 0.02, z - 2.1, M.LAMP, 0.3); b.light(x0 + (i + 0.5) * w, h - 0.7, z - 2.2, scale(WARM, 30), 13); }
}

function sign(b, R, x, y, z, s) {
  // a two-digit stencilled block number; the shader looks the digits up from the seed
  b.q([x - s / 2, y - s / 2, z + 0.03, x + s / 2, y - s / 2, z + 0.03, x + s / 2, y + s / 2, z + 0.03, x - s / 2, y + s / 2, z + 0.03], 0, 0, 1, 1, s, s, M.SIGN, R(), 0.4, 0.5);
}

// ------------------------------------------------------------------ planting and furniture, all of it props
const plant = (b, R, name, x, y, z, size) => b.prop(any(name, R()), x, y, z, R() * 6.28, size, R(), R.r(0.92, 1.1));

// something green on a ledge between u0 and u1 of a wall
function ledge(b, R, F, u0, u1, v, d) {
  const yaw = Math.atan2(F.nx, F.nz), at = u => [F.ax + F.tx * u + F.nx * d, F.y0 + v, F.az + F.tz * u + F.nz * d], n = Math.max(1, Math.round((u1 - u0) / 2.2));
  for (let k = 0; k < n; k++) if (R.p(0.8)) { const p = at(u0 + (k + 0.5) * (u1 - u0) / n); if (R.p(0.65)) b.prop(KIND.trail0, p[0], p[1], p[2], yaw, R.r(0.8, 1.2), R()); else b.prop(R.p(0.5) ? KIND.flowers0 : any('bush', R()), p[0] - F.nx * 0.2, p[1] - 0.12, p[2] - F.nz * 0.2, yaw, R.r(0.6, 0.85), R()); }
}

// a planting bed with low concrete sides, filled from a list of plants
function bed(b, R, x0, z0, x1, z1, y, h, mix, dense = 1) {
  const t = 0.14, S = R(), w = x1 - x0, d = z1 - z0, Y = y + h;
  b.box(x0, y, z0, x1, Y, z1, M.CAST, S, { mask: 15, pw: 9, ph: 9 });
  for (const [a, c, e, f] of [[x0, z1 - t, x1, z1], [x0, z0, x1, z0 + t], [x0, z0 + t, x0 + t, z1 - t], [x1 - t, z0 + t, x1, z1 - t]]) b.box(a, Y, c, e, Y, f, M.CAST, S, { mask: 16 });
  b.box(x0 + t, Y - 0.06, z0 + t, x1 - t, Y - 0.06, z1 - t, M.SOIL, S, { mask: 16 });
  const I = [[x0 + t, z0 + t], [x1 - t, z0 + t], [x1 - t, z1 - t], [x0 + t, z1 - t]]; b.loft(I, Y - 0.06, I, Y, M.CAST, S);
  const n = Math.max(2, Math.round((w - 0.5) * (d - 0.4) * 1.15 * dense)), long = w > d;
  for (let k = 0; k < n; k++) { const u = (k + R.r(0.2, 0.8)) / n, x = long ? x0 + 0.45 + u * (w - 0.9) : R.r(x0 + 0.45, x1 - 0.45), z = long ? R.r(z0 + 0.4, Math.max(z0 + 0.41, z1 - 0.4)) : z0 + 0.45 + u * (d - 0.9); plant(b, R, mix[Math.floor(u * 0.999 * mix.length + R.r(-0.45, 0.45) + mix.length) % mix.length], x, Y - 0.08, z, R.r(0.75, 1.15)); }
}

// a cafe table with its chairs, some of them taken
function table(b, R, p, yaw, shade) {
  b.prop(KIND.round, p[0], p[1], p[2], yaw, 1, R()); if (shade) b.prop(KIND.parasol, p[0], p[1], p[2], yaw, 1, R.pick([0.05, 0.05, 0.2, 0.35, 0.8])); const n = R.i(2, 3), o = R() * 6.28;
  for (let k = 0; k < n; k++) { const a = o + k * 6.28 / n + R.r(-0.2, 0.2), x = p[0] + Math.sin(a) * 0.74, z = p[2] + Math.cos(a) * 0.74; b.prop(KIND.chair, x, p[1], z, a + Math.PI, 1, R()); if (R.p(0.5)) sitter(b, R, x, p[1], z, a + Math.PI, { table: 1 }); }
}

function lamp(b, R, x, y, z, side, kind) {
  // tapered concrete mast with a folded arm
  const h = 9.5, col = kind === 'cool' ? COOL : SODIUM;
  b.stick(x, y, z, x, y + h, z, 0.17, 0.1, M.CAST, 6);
  b.stick(x, y + h, z, x - side * 2.4, y + h + 0.7, z, 0.1, 0.07, M.CAST, 5);
  b.box(x - side * 2.4 - 0.75, y + h + 0.58, z - 0.2, x - side * 2.4 + 0.75, y + h + 0.78, z + 0.2, M.METAL, 0.4);
  b.box(x - side * 2.4 - 0.62, y + h + 0.52, z - 0.14, x - side * 2.4 + 0.62, y + h + 0.58, z + 0.14, M.LAMP, kind === 'cool' ? 0.8 : 0.2);
  b.light(x - side * 2.4, y + h + 0.3, z, scale(col, 260), 30, 3);
}

// ------------------------------------------------------------------ the ground
const across = z0 => (o, z) => { const s = pathDX(z), n = 1 / Math.hypot(1, s); return [pathX(z) + o * n, z - o * s * n - z0]; };
const lawnY = (o, z) => { const e = Math.abs(o - gardenPath(z)); return 0.03 + 1.05 * sat((e - 2) / 3.4) ** 2 * sat((8.9 - Math.abs(o)) / 2.6) * (0.45 + 0.55 * Math.sin(z / 9.3 + (o > gardenPath(z) ? 0 : 2.4))) * sat(Math.min(z % L, L - z % L) / 9 + 0.35); };

function ground(b, R, i, id) {
  const z0 = i * L, at = across(z0), canal = id === 'water', green = id === 'garden', roofed = id === 'hall', street = !canal && !green && !roofed;
  const off = ((z0 % 3072) + 3072) % 3072, pat = { housing: 0, ministry: 1, monolith: 2, water: 3, garden: 0, hall: 1 }[id], paved = (pat + 0.5) / 256;
  // [offset a, height a, offset b, height b, material, exposure], drawn out along the path. Heights may follow the road
  const S = [], KERB = 1, sym = (a, ya, c, yc, m, e = 1, t = 128) => { S.push([a, ya, c, yc, m, e, t]); S.push([-c, yc, -a, ya, m, e, t]); };
  const strip = (a, ya, c, yc, m, e, N, seed, from = 0, to = L) => { const Y = (y, z) => (typeof y === 'function' ? y(z) : y); for (let k = 0; k < N; k++) {
    const za = z0 + from + k / N * (to - from), zb = z0 + from + (k + 1) / N * (to - from), p = at(a, za), q = at(c, za), r = at(c, zb), s = at(a, zb), flat = Math.abs(Y(yc, za) - Y(ya, za)) < 0.05, u1 = flat ? c : a + Math.abs(Y(yc, za) - Y(ya, za));
    b.q([s[0], Y(ya, zb), s[1], r[0], Y(yc, zb), r[1], q[0], Y(yc, za), q[1], p[0], Y(ya, za), p[1]], a, off + zb - z0, u1, off + za - z0, -2.4, -2.4, m, seed, e);
  } };
  if (canal) { S.push([-11, -1.7, 11, -1.7, M.WATER, 1]); sym(11, -1.7, 11.02, 0.7, M.BOARDH, 0.4); sym(11.02, 0.7, 11.7, 0.7, M.CAST); sym(11.7, 0.7, 11.72, 0.15, M.CAST); sym(11.72, 0.15, 60, 0.15, M.PAVE); }
  else if (green) { sym(9.2, -0.2, 9.22, 0.24, M.CAST); sym(9.22, 0.24, 9.4, 0.24, M.CAST); sym(9.4, 0.24, 9.42, 0.1, M.CAST); sym(9.42, 0.1, 60, 0.12, M.PAVE); }
  else if (roofed) sym(17.4, 0.16, 60, 0.18, M.PAVE);
  else { sym(8.4, 0.16, 60, 0.18, M.PAVE); if (roadY(z0 + 1) > -0.01 && roadY(z0 + L - 1) > -0.01) sym(8, 0, 8.02, 0.16, M.PAVE, 1, KERB); sym(8.02, 0.16, 8.4, 0.16, M.PAVE, 1, KERB); }
  const fore = canal ? [hall(i - 1) ? FORE : 0, hall(i + 1) ? FORE : 0] : [0, 0]; // the water stops short of a hall's doors
  for (const [a, ya, c, yc, m, e, t] of S) { b.tone = t ?? 128; const cut = canal && m !== M.PAVE; strip(a, ya, c, yc, m, e, 8, m === M.PAVE ? paved : 0.5, cut ? fore[0] : 0, cut ? L - fore[1] : L); } b.tone = 128;
  if (fore[0]) strip(-12.2, 0.14, 12.2, 0.14, M.PAVE, 1, 2, paved, 0, FORE); if (fore[1]) strip(-12.2, 0.14, 12.2, 0.14, M.PAVE, 1, 2, paved, L - FORE, L);
  if (street) {
    // the road itself. Beside a hall, a canal or a garden it dives between two walls
    const ramp = roadY(z0 + 1) < -0.01 || roadY(z0 + L - 1) < -0.01; if (ramp) strip(-8, roadY, 8, roadY, M.ASPHALT, 1, 20, 0.2); else carriageway(b, i, at, off); if (i & 1) crossingEnds(b, R, i, at, off, paved);
    if (ramp) for (let k = 0; k < 16; k++) {
      const za = z0 + k * 4, zb = za + 4, ya = roadY(za), yb = roadY(zb); if (ya > -0.02 && yb > -0.02) { for (const s of [1, -1]) { const p = at(s * 8, za), q = at(s * 8, zb), [m, n] = s > 0 ? [p, q] : [q, p]; b.q([m[0], 0, m[1], n[0], 0, n[1], n[0], 0.16, n[1], m[0], 0.16, m[1]], 0, 0, 4, 0.16, 4, 0.16, M.CAST, 0.5, 0.5); } continue; }
      for (const s of [1, -1]) {
        const deep = Math.min(ya, yb) < -0.45, top = deep ? 1.12 : 0.17, p = at(s * 8, za), q = at(s * 8, zb), [m, n, ym, yn] = s > 0 ? [p, q, ya, yb] : [q, p, yb, ya], u = s > 0 ? off + za - z0 : z0 - off - zb;
        b.fl = FL.SILL; b.q([m[0], ym, m[1], n[0], yn, n[1], n[0], top, n[1], m[0], top, m[1]], u, ym, u + 4, top, -4, -3.3, M.BOARD, hash(i, 63 + s), Math.exp((ym - top) / 7), Math.exp((yn - top) / 7), 1, 1); b.fl = 0;
        if (deep) { const P = at(s * 8.4, za), Q = at(s * 8.4, zb), [A1, B1, C1, D1] = s > 0 ? [q, Q, P, p] : [Q, q, p, P]; b.q([A1[0], top, A1[1], B1[0], top, B1[1], C1[0], top, C1[1], D1[0], top, D1[1]], 0, 0, 0.4, 4, 0.4, 4, M.CAST, 0.4, 1); const [m2, n2] = s > 0 ? [Q, P] : [P, Q]; b.q([m2[0], 0.16, m2[1], n2[0], 0.16, n2[1], n2[0], top, n2[1], m2[0], top, m2[1]], 0, 0, 4, 1, 4, 1, M.BOARDH, 0.3, 0.7, 0.7, 1, 1);
          // where it begins, one sees its end
          for (const [z, far] of [[za, za - 4], [zb, zb + 4]]) if (Math.min(roadY(z), roadY(far)) > -0.45) { const [a, c] = (s > 0) === (far > z) ? [8, 8.4] : [8.4, 8], A2 = at(s * a, z), B2 = at(s * c, z); b.q([A2[0], 0, A2[1], B2[0], 0, B2[1], B2[0], top, B2[1], A2[0], top, A2[1]], 0, 0, 0.4, top, 0.4, top, M.CAST, 0.4, 0.8, 0.8, 1, 1); } }
      }
    }
    for (const e of [0, 1]) if (!open(i + (e ? 1 : -1))) { // over the mouth of the tunnel, a beam with something growing on it
      const z = z0 + e * L, c = at(0, z), wet = DISTRICTS[district(i + (e ? 1 : -1))].id === 'water' && !hall(i + (e ? 1 : -1)); b.push(c[0], 0, c[1], Math.atan(pathDX(z)) + (e ? Math.PI : 0));
      b.box(-8.7, wet ? -2.4 : -1.5, -0.5, 8.7, 0.95, 0.05, M.BOARD, 0.35, { mask: 63, pw: 4.35, ph: 2.45, bot: M.SOFFIT }); bed(b, R, -8.2, -1.9, 8.2, -0.5, 0.16, 0.6, ['bush', 'flowers', 'grass', 'bush', 'fern'], 1.2); for (let k = 0; k < 6; k++) if (R.p(0.75)) b.prop(KIND.trail0, -6.8 + k * 2.7, 0.95, 0.02, 0, R.r(1, 1.5), R()); b.pop();
    }
  } else tunnels(b, i, at, canal ? -2.4 : -1.5);
  if (canal) for (const [z, nb] of [[z0 + fore[0], i - 1], [z0 + L - fore[1], i + 1]]) if (DISTRICTS[district(nb)].id !== 'water' || hall(nb)) { const c = at(0, z); b.push(c[0], 0, c[1], Math.atan(pathDX(z))); const w = hall(nb) ? 11.72 : 12; b.box(-w, -2.2, -1.2, w, 0.72, 1.2, M.BOARD, 0.4, { pw: 4, ph: 2 }); b.pop(); }
  if (green) garden(b, R, i, at, z0, off, paved);
  if (green) for (const [z, nb, e] of [[z0, i - 1, 1], [z0 + L, i + 1, -1]]) if (place(nb) !== 'garden') { const c = at(0, z); b.push(c[0], 0, c[1], Math.atan(pathDX(z))); for (const s of [1, -1]) b.box(s > 0 ? 9.19 : -9.43, -0.2, e > 0 ? -0.02 : -0.22, s > 0 ? 9.43 : -9.19, 0.243, e > 0 ? 0.22 : 0.02, M.CAST, 0.5); b.pop(); } // ends of the kerb
  if (green) for (const [z, nb, a, c] of [[z0, i - 1, 0.08, 0.4], [z0 + L, i + 1, -0.4, -0.08]]) if (hall(nb)) { const p = at(0, z), g = gardenPath(z); b.push(p[0], 0, p[1], Math.atan(pathDX(z))); for (const [x0, x1] of [[-9.2, g - 2.1], [g + 2.1, 9.2]]) b.box(x0, -0.2, a, x1, 0.43, c, M.CAST, 0.4, { pw: 2.6, ph: 0.63 }); b.pop(); } // a low wall ends the lawn in front of a hall
  // where one kind of place meets the next, the pavements differ by a few centimetres: a band of stone takes up the step
  if (!roofed && !hall(i - 1) && place(i) !== place(i - 1)) { const c = at(0, z0); b.push(c[0], 0, c[1], Math.atan(pathDX(z0))); for (const s of [1, -1]) for (const [x0, x1, y] of [[8.7, 21, 0.169], [21, 34, 0.174], [34, 60, 0.184]]) b.box(s > 0 ? x0 : -x1, -0.4, -0.17, s > 0 ? x1 : -x0, y, 0.17, M.CAST, 0.3, { mask: 21, pw: 2.05, ph: 2 }); b.pop(); }
  return at;
}

// a level street: lanes and cycle tracks in one strip, and along each kerb eight pieces that know whether they belong to a bus stop.
// Their tone is 200 plus the number of pieces past the stop, the way the bus goes; 128 for parking
function carriageway(b, i, at, off) {
  const z0 = i * L; for (let k = 0; k < 8; k++) {
    const za = z0 + k * 8, zb = za + 8, Q = (a, c, t) => { const p = at(a, za), q = at(c, za), r = at(c, zb), s = at(a, zb); b.tone = t; b.q([s[0], 0, s[1], r[0], 0, r[1], q[0], 0, q[1], p[0], 0, p[1]], a, off + zb - z0, c, off + za - z0, -2.4, -2.4, M.ASPHALT, 0.5, 1); };
    Q(-5.34, 5.34, 128); for (const s of [1, -1]) { let t = 128; for (const c of [i - 1, i, i + 1]) { const p = busStop(c, s); if (p === null) continue; const j = Math.round(-s * (za + 4 - p) / 8); if (j >= -2 && j <= 1) t = 200 + j; } if (s > 0) Q(5.34, 8, t); else Q(-8, -5.34, t); }
  }
  b.tone = 128;
}

// at a crossing the pavement reaches out to the lanes: a dropped kerb with studded slabs in the middle, rounded corners, a bed of flowers on either hand
function crossingEnds(b, R, i, at, off, paved) {
  const z0 = i * L, zc = crossAt((i - 1) / 2); if (zc === null) return; const Y = 0.16, X0 = 5.45, K = 0.30, back = 8.02, half = 2.2, flare = 3.3;
  for (const s of [1, -1]) {
    // corners are given as metres from the middle of the road, metres along from the crossing, height. The order is that of somebody who looks at the kerb from the road
    const P = ([o, d, y]) => { const p = at(s * o, zc + d); return [p[0], y, p[1]]; };
    // flat pieces run (near kerb, this end), (near kerb, far end), (back, far end), (back, this end)
    const flat = (o0, o1, d0, d1, y0, y1, tone, y2 = y0, y3 = y1) => { const z = off + zc - z0, a = P([o0, d0, y0]), c = P([o0, d1, y2]), e = P([o1, d1, y3]), g = P([o1, d0, y1]), V = s > 0 ? [c, e, g, a] : [e, c, a, g]; b.tone = tone; b.q(V.flat(), s > 0 ? o0 : -o1, z + d1, s > 0 ? o1 : -o0, z + d0, -2.4, -2.4, M.PAVE, paved, 1); };
    const face = (A, B, u0, u1) => { const a = P([A[0], A[1], 0]), c = P([B[0], B[1], 0]), e = P([B[0], B[1], B[2]]), g = P([A[0], A[1], A[2]]), V = s > 0 ? [g, a, c, e] : [e, c, a, g]; b.tone = 1; b.q(V.flat(), 0.16, s > 0 ? u0 : u1, 0, s > 0 ? u1 : u0, -2.4, -2.4, M.PAVE, 0.99, 0.9); };
    flat(X0, X0 + 0.15, -half, half, 0.018, 0.045, 1); flat(X0 + 0.15, X0 + 0.75, -half, half, 0.045, Y, 0); flat(X0 + 0.75, X0 + 1.55, -half, half, Y, Y, 0); flat(X0 + 1.55, back, -half, half, Y, Y, 128); face([X0, -half, 0.018], [X0, half, 0.018], -half, half);
    for (const e of [1, -1]) {
      const D = (d0, d1) => (e > 0 ? [d0, d1] : [-d1, -d0]), f = (o0, o1, d0, d1, y0, y1, tone, y2 = y0, y3 = y1) => (e > 0 ? flat(o0, o1, d0, d1, y0, y1, tone, y2, y3) : flat(o0, o1, -d1, -d0, y2, y3, tone, y0, y1));
      f(X0, X0 + 0.15, half, flare, 0.018, 0.045, 1, Y, Y); f(X0 + 0.15, X0 + 0.75, half, flare, 0.045, Y, 128, Y, Y); f(X0 + 0.75, back, half, flare, Y, Y, 128);
      // the kerb from there on: straight, round the corner and back to the old line
      const r = 1.7, c = [X0 + r, 5.3], O = [[X0, flare, Y], [X0, 5.3, Y]], N = [[X0 + K, flare, Y], [X0 + K, 5.3, Y]]; for (let k = 1; k <= 6; k++) { const a = k / 6 * Math.PI / 2; O.push([c[0] - r * Math.cos(a), c[1] + r * Math.sin(a), Y]); N.push([c[0] - (r - K) * Math.cos(a), c[1] + (r - K) * Math.sin(a), Y]); } O.push([back, c[1] + r, Y]); N.push([back, c[1] + r - K, Y]);
      { const A = [X0, e * half, 0.018], B = [X0, e * flare, Y]; e > 0 ? face(A, B, 0, 1.1) : face(B, A, 0, 1.1); }
      let u = 0; for (let k = 0; k + 1 < O.length; k++) {
        const l = Math.hypot(O[k + 1][0] - O[k][0], O[k + 1][1] - O[k][1]), M_ = p => [p[0], e * p[1], p[2]], A = M_(O[k]), B = M_(O[k + 1]), C1 = M_(N[k + 1]), D1 = M_(N[k]);
        e > 0 ? face(A, B, u, u + l) : face(B, A, u + l, u);
        { const V = [A, B, C1, D1].map(P), W = s * e > 0 ? [V[1], V[2], V[3], V[0]] : [V[2], V[1], V[0], V[3]]; b.tone = 1; b.q(W.flat(), s * e > 0 ? 0 : K, u + l, s * e > 0 ? K : 0, u, -2.4, -2.4, M.PAVE, 0.99, 1); }
        if (N[k + 1][1] - N[k][1] > 1e-3) { const a = N[k], g = N[k + 1], V = [M_(a), M_(g), [back, e * g[1], Y], [back, e * a[1], Y]], W = s * e > 0 ? [V[1], V[2], V[3], V[0]] : [V[2], V[1], V[0], V[3]]; b.tone = 128; b.q(W.map(P).flat(), 0, 0, 1, 1, -2.4, -2.4, M.PAVE, paved, 1); W.forEach((p, j) => { const o = (b.n - 4 + j) * WORDS; b.f[o + 4] = s * p[0]; b.f[o + 5] = off + zc - z0 + p[1]; }); }
        u += l;
      }
      const p = at(s * 7.12, zc + e * 4.85); b.tone = 128; b.push(p[0], Y, p[1], Math.atan(pathDX(zc)) + (s > 0 ? Math.PI : 0)); bed(b, R, -0.62, -1.05, 0.62, 1.05, 0, 0.36, R.pick([['flowers', 'grass'], ['flowers', 'flowers'], ['grass', 'flowers', 'fern']]), 2.2); b.pop();
    }
    // the beacon stands on the side the traffic comes from
    const p = at(s * 5.98, zc + s * 3.55); b.prop(KIND.beacon, p[0], Y, p[1], 0, 1, hash(i, 97));
  }
  b.tone = 128;
}

// the road on its way beneath a hall, a garden or a canal: forty metres of it, lit from the ceiling
function tunnels(b, i, at, roof) {
  const z0 = i * L, off = ((z0 % 3072) + 3072) % 3072 - z0; for (const e of [0, 1]) if (open(i + (e ? 1 : -1))) {
    b.bake = (x, y, z) => { const d = e ? L - z : z; return [0.5 * Math.exp(-d / 6), 0.42]; };
    for (let k = 0; k < 11; k++) {
      const a = z0 + (e ? L - (k + 1) * 4 : k * 4), c = a + 4, Q = (o, z) => at(o, z), y = -DIP, l = [Q(-8, a), Q(8, a), Q(8, c), Q(-8, c)];
      b.q([l[3][0], y, l[3][1], l[2][0], y, l[2][1], l[1][0], y, l[1][1], l[0][0], y, l[0][1]], -8, c - z0, 8, a - z0, -2.4, -2.4, M.ASPHALT, 0.2); b.q([l[0][0], roof, l[0][1], l[1][0], roof, l[1][1], l[2][0], roof, l[2][1], l[3][0], roof, l[3][1]], -8, off + a, 8, off + c, -4, -4, M.SOFFIT, 0.3);
      b.q([l[1][0], y, l[1][1], l[2][0], y, l[2][1], l[2][0], roof, l[2][1], l[1][0], roof, l[1][1]], off + a, y, off + c, roof, -4, -2.6, M.BOARDH, 0.4); b.q([l[3][0], y, l[3][1], l[0][0], y, l[0][1], l[0][0], roof, l[0][1], l[3][0], roof, l[3][1]], off + a, y, off + c, roof, -4, -2.6, M.BOARDH, 0.7);
      for (const s of [-1, 1]) { const p = Q(s * 3.2, a + 0.8), q = Q(s * 3.2 + 0.4, a + 0.8), r = Q(s * 3.2 + 0.4, a + 3.2), t = Q(s * 3.2, a + 3.2), Y = roof - 0.03; b.q([p[0], Y, p[1], q[0], Y, q[1], r[0], Y, r[1], t[0], Y, t[1]], 0, 0, 1, 1, 0.4, 2.4, M.DOWNLIGHT, 0.5); }
    }
    b.bake = null;
  }
}

// lawns, a path that takes its time, ponds and beds
function garden(b, R, i, at, z0, off, paved) {
  // features stand on the side of the path that has more room
  const used = [], room = (o, z, r) => Math.abs(o - gardenPath(z)) > r + 1.9 && Math.abs(o) + r < 9 && used.every(u => Math.hypot(u[0] - o, u[1] - z) > u[2] + r);
  const spot = (r, tries = 14) => { for (let k = 0; k < tries; k++) { const z = z0 + R.r(r + 1.5, L - r - 1.5), g = gardenPath(z), o = g > 0 ? R.r(-8.8 + r, g - r - 2) : R.r(g + r + 2, 8.8 - r); if (room(o, z, r)) { used.push([o, z, r]); return [o, z]; } } return null; };
  const put = (o, z, f, yaw = 0, y = 0) => { const p = at(o, z); b.push(p[0], y, p[1], Math.atan(pathDX(z)) + yaw); f(); b.pop(); }, k = i % 3;
  // the first is one to sit on. It stands as high as the lowest ground around it, and the lawn makes way for it
  const r0 = k === 0 ? 3.3 : 2.4, s0 = spot(r0), low = s0 ? Math.min(...b.circle(s0[0], s0[1], r0, 16).map(p => lawnY(p[0], p[1]))) : 0;
  const lawn = (o, z) => (s0 ? Math.min(lawnY(o, z), low + 0.4 * Math.max(0, Math.hypot(o - s0[0], z - s0[1]) - r0)) : lawnY(o, z));
  const NX = 14, NZ = 20, W = 9.2, P = (o, z) => { const p = at(o, z); return [p[0], lawn(o, z), p[1]]; }, nrm = (o, z) => { const e = 0.3, x = (lawn(o - e, z) - lawn(o + e, z)) / (2 * e), k = (lawn(o, z - e) - lawn(o, z + e)) / (2 * e), l = 127 / Math.hypot(1, x, k); return [x * l, l, k * l]; };
  for (let j = 0; j < NZ; j++) for (let k = 0; k < NX; k++) {
    const a = -W + k / NX * 2 * W, c = a + 2 * W / NX, za = z0 + j / NZ * L, zb = za + L / NZ, n = b.n, V = [[a, zb], [c, zb], [c, za], [a, za]]; b.q(V.flatMap(v => P(...v)), a, off + zb - z0, c, off + za - z0, -2.4, -2.4, M.LAWN, 0.3, 1);
    for (let q = 0; q < 4; q++) { const m = nrm(...V[q]), o = (n + q) * WORDS * 4 + 12; b.i8[o] = m[0]; b.i8[o + 1] = m[1]; b.i8[o + 2] = m[2]; }
  }
  for (let j = 0; j < 24; j++) { const za = z0 + j / 24 * L, zb = za + L / 24, g = gardenPath(za), h = gardenPath(zb), y = 0.09; for (const [a, c, m] of [[-1.55, 1.55, M.PAVE], [-1.7, -1.55, M.CAST], [1.55, 1.7, M.CAST]]) { const A1 = at(h + a, zb), B1 = at(h + c, zb), C1 = at(g + c, za), D1 = at(g + a, za), q = m === M.CAST ? 0.04 : 0; b.q([A1[0], y + q, A1[1], B1[0], y + q, B1[1], C1[0], y + q, C1[1], D1[0], y + q, D1[1]], h + a, off + zb - z0, h + c, off + za - z0, -2.4, -2.4, m, m === M.PAVE ? 3.5 / 256 : 0.5, 1); } }
  if (s0) put(s0[0], s0[1], () => {
    if (k === 0) { // a round pool with a rim to sit on
      const r = 3, A1 = b.circle(0, 0, r, 28), I = b.circle(0, 0, r - 0.42, 28), S = R(); b.loft(A1, 0, A1, 0.46, M.BOARDH, S, { sm: 1, pw: 3, ph: 0.46 }); b.loft(A1, 0.46, I, 0.47, M.CAST, S, { e0: 1, e1: 1 }); b.loft(I.slice().reverse(), 0.2, I.slice().reverse(), 0.47, M.CAST, S); b.cap(I, 0.33, true, M.WATER, S);
      const C = b.circle(0, 0, 0.42, 12), T = b.circle(0, 0, 0.62, 12); b.loft(C, 0.2, C, 1.5, M.BOARD, S, { sm: 1, pw: 1.3 }); b.loft(C, 1.5, T, 1.7, M.CAST, S, { sm: 1 }); b.loft(T, 1.7, T, 1.82, M.CAST, S, { sm: 1 }); b.cap(T, 1.82, true, M.WATER, S);
      for (let q = 0; q < 7; q++) { const a = R() * 6.28; plant(b, R, 'grass', Math.sin(a) * 2.1, 0.3, Math.cos(a) * 2.1, R.r(0.7, 1)); } const taken = []; for (let q = 0; q < 3; q++) { let a = R() * 6.28; while (taken.some(c => Math.cos(a - c) > 0.97)) a += 0.3; taken.push(a); sitter(b, R, Math.sin(a) * 2.85, 0.02, Math.cos(a) * 2.85, a); }
    } else if (k === 1) { // blocks to climb on
      for (let q = 0; q < 6; q++) { const a = q / 6 * 6.28, r = 1.35, h = 0.45 + 0.42 * q; b.push(Math.cos(a) * r, 0, Math.sin(a) * r, a); b.box(-0.55, 0, -0.55, 0.55, h, 0.55, q % 2 ? M.CAST : M.BOARD, R(), { mask: 31 }); b.pop(); } sitter(b, R, Math.cos(0) * 1.35 + 0.3, 0, 0, 1.57);
    } else { ring(b, R, 0, 2.3, 0, 2.2, 1.35, 1.1); b.box(-1.1, 0, -0.9, 1.1, 0.42, 0.9, M.CAST, R(), { mask: 31 }); }
  }, 0, low - 0.03);
  for (let q = 0; q < 3; q++) { const s = spot(1.9); if (s) put(s[0], s[1], () => bed(b, R, -1.7, -1.7, 1.7, 1.7, 0, 0.42, R.pick([['flowers', 'flowers', 'bush'], ['flowers', 'grass', 'flowers'], ['bush', 'flowers', 'fern']]), 1.25)); }
  // benches beside the path, some of them taken
  for (let q = 0; q < 4; q++) { const z = z0 + (q + R.r(0.25, 0.75)) * L / 4, s = R.p(0.5) ? 1 : -1, o = gardenPath(z) + s * 2.35; if (Math.abs(o) < 8.6) put(o, z, () => { b.prop(KIND.bench, 0, 0.06, 0, -s * Math.PI / 2, 1, R()); for (const x of [-0.6, 0.45]) if (R.p(0.5)) sitter(b, R, 0, 0.06, x, -s * Math.PI / 2); }); }
  // trees, kept clear of the path and of the way the camera takes
  const sp = [['cherry', 'birch', 'plane'], ['plane', 'cherry', 'cherry'], ['birch', 'pine', 'cherry']][((i >> 1) % 3 + 3) % 3];
  for (let q = 0; q < 26; q++) { const z = z0 + R() * L, o = R.r(-8.4, 8.4), kind = R.pick(sp), size = kind === 'cherry' ? R.r(0.8, 1.15) : R.r(0.55, 0.85), r = size * { cherry: 3.2, birch: 2.8, plane: 5.4, pine: 4 }[kind], hh = size * { cherry: 6.4, birch: 11, plane: 13.4, pine: 14.6 }[kind], c = camAt(z); if (!room(o, z, 0.4) || kind === 'cherry' && Math.abs(o) + 2.4 * size > 9.6 || Math.abs(o - c.off) < r + 1.7 && c.y < hh + 2 || used.some(u => u[3] && Math.hypot(u[0] - o, u[1] - z) < (u[3] + r) * 0.62)) continue; used.push([o, z, 0.4, r]); const p = at(o, z); plant(b, R, kind, p[0], lawn(o, z) - 0.05, p[1], size); }
  for (let q = 0; q < 34; q++) { const z = z0 + R() * L, o = R.r(-8.6, 8.6), n = R.pick(['grass', 'grass', 'bush', 'fern', 'flowers']); if (!room(o, z, 0.3)) continue; for (let v = 0, m = R.i(1, 4); v < m; v++) { const oo = o + R.r(-0.7, 0.7), zz = Math.min(z0 + L, Math.max(z0, z + R.r(-0.7, 0.7))), p = at(oo, zz); if (Math.abs(oo - gardenPath(zz)) > 2) plant(b, R, n, p[0], lawn(oo, zz) - 0.05, p[1], R.r(0.7, 1.2)); } }
}

// ------------------------------------------------------------------ what stands on the pavement
const TREES = { housing: ['plane', 'birch', 'plane'], ministry: ['column', 'plane', 'column'], monolith: ['pine', 'birch', 'plane'], water: ['plane', 'birch', 'cherry'], garden: ['cherry', 'plane', 'cherry'] };
const SIZE = { plane: [0.62, 0.82], birch: [0.68, 0.92], column: [0.66, 0.86], pine: [0.6, 0.8], cherry: [0.8, 1.05] };

function street(b, R, i, id, at, cr) {
  const z0 = i * L, canal = id === 'water', green = id === 'garden', road = !canal && !green, edge = canal ? 12.02 : green ? 13.2 : 9.2, y = canal ? 0.15 : green ? 0.1 : 0.16, hw = walkway(i), pal = { housing: 0, ministry: 1, monolith: 2, water: 0, garden: 1 }[id];
  // local x points at the middle of the avenue, whichever side we are on
  const put = (o, z, f, turn = 0) => { const p = at(o, z0 + z); b.push(p[0], y, p[1], Math.atan(pathDX(z0 + z)) + (o > 0 ? Math.PI : 0) + turn); f(); b.pop(); };
  const dc = z => Math.abs(z - L / 2), clear = (z, r = 0) => !LEGS[cr] || dc(z) > LEGS[cr] + r, zebra = (z, r = 0) => road && crossAt(Math.floor((z0 + z) / 128)) !== null && Math.abs((((z0 + z) % 128) + 128) % 128 - 95.8) < 8 + r;
  for (let k = 0; k < 3; k++) {
    const z = zebra((k + 0.4) * L / 3) ? L / 2 + 4.8 : (k + 0.4) * L / 3, C = camAt(z0 + z), by = s => Math.abs(C.off - s * (edge - 2.4)) < 3.6 && Math.abs(C.y - 10.3) < 3.4; let s = (k + i) % 2 ? 1 : -1; if (!clear(z, 1)) continue;
    if (by(s)) s = -s; if (by(s)) continue; // the arm keeps out of the way of the flight
    const bs = road ? busStop(i, s) : null; put(s * edge, bs !== null && Math.abs(bs - z0 - z) < 4.6 ? bs - z0 + 5.2 : z, () => { lamp(b, R, 0, 0, 0, -1, id === 'ministry' || id === 'monolith' ? 'cool' : 'warm'); if (pal === 1) for (const q of [-1, 1]) { const ink = PAINT[(i * 2 + k) % 3 === 0 ? 0 : (i + k) % 2 ? 1 : 2], Q = [[0.05, 0], [0.05, q * 0.95]]; b.stick(0, 7.3, 0, 0, 7.3, q * 1, 0.025, 0.025, M.METAL, 3); b.stick(0, 4.7, 0, 0, 4.7, q * 1, 0.02, 0.02, M.METAL, 3); for (const f of [1, -1]) { const [m, n] = (f * q > 0) ? [Q[1], Q[0]] : [Q[0], Q[1]]; b.q([f * 0.012, 4.75, m[1], f * 0.012, 4.75, n[1], f * 0.012, 7.25, n[1], f * 0.012, 7.25, m[1]], 0, 0, 0.95, 2.5, 0.95, 2.5, M.COLOUR, ink, 0.8); } } else if (R.p(0.6)) b.prop(KIND.flowers0, 0.1, 3.4, 0, 0, 0.75, R()); });
  }
  const sp = TREES[id][Math.floor(hash(i >> 1, 51) * 3)], low = cr === 'sky';
  for (const s of [-1, 1]) {
    const up = hw === s, bus = road ? busStop(i, s) : null, stop = bus === null ? -1 : Math.floor((bus - z0) / 8);
    // the verge: hedges, flowers and grasses between the road and the pavement
    if (road) for (let k = 0; k < 8; k++) {
      const z = (k + 0.5) * 8; if (zebra(z) || k === stop) continue; if (R.p(0.7)) put(s * 9.1, z, () => { const kind = pal === 1 ? 0 : R.i(0, 2); if (kind === 0) { bed(b, R, -0.55, -3, 0.55, 3, 0, 0.3, ['flowers'], 0.01); for (let q = 0; q < 3; q++) b.prop(KIND.hedge0, 0, 0.2, -2 + q * 2, Math.PI / 2, 0.9, R()); } else bed(b, R, -0.55, -3, 0.55, 3, 0, 0.3, kind === 1 ? ['grass', 'flowers', 'grass', 'bush'] : ['flowers', 'bush', 'flowers', 'fern'], 1.35); });
      else for (const q of [-2, 0.6]) put(s * 8.8, z + q, () => { b.box(-0.2, 0, -0.2, 0.2, 0.8, 0.2, M.CAST, R(), { mask: 31 }); });
    }
    // parked cars, one to a bay
    const bay = z => [i - 1, i, i + 1].some(c => { const p = busStop(c, s); return p !== null && s * (p - z0 - z) > -23.2 && s * (p - z0 - z) < 16.2; }); // where a bus swings in and out again
    if (road) for (let q = Math.ceil((z0 - 3) / 6); q * 6 + 3 < z0 + L; q++) { const z = q * 6 + 3 - z0; if (z < 0 || zebra(z, 2) || bay(z) || roadY(z0 + z - 3) < -0.01 || roadY(z0 + z + 3) < -0.01 || !R.p({ housing: 0.72, ministry: 0.4, monolith: 0.55 }[id])) continue; const p = at(s * (6.78 + R.r(-0.1, 0.1)), z0 + z + R.r(-0.3, 0.3)); b.prop(KIND[R.pick(PARKED)], p[0], 0, p[1], Math.atan(pathDX(z0 + z)) + (s > 0 ? Math.PI : 0) + R.r(-0.02, 0.02), 1, R()); }
    // boats tied up along the quay
    if (canal) for (let k = 0; k < 4; k++) if (R.p(0.55) && !(k === 0 && hall(i - 1)) && !(k === 3 && hall(i + 1))) { const z = (k + 0.5) * 16, p = at(s * 9.75, z0 + z); b.prop(KIND.boat, p[0], -1.66, p[1], Math.atan(pathDX(z0 + z)) + (R.p(0.5) ? Math.PI : 0) + R.r(-0.015, 0.015), 1, R()); }
    // trees and what goes between them, a bay every eight metres
    for (let k = 0; k < 8; k++) {
      let z = (k + 0.5) * 8 + R.r(-0.8, 0.8); if (cr === 'ribs' && dc(z) < 30) z = L / 2 + Math.round((z - L / 2) / 7.4) * 7.4; if (!clear(z, 1.5) || zebra(z) && k % 2) continue;
      if (!canal && (k === 7 && place(i + 1) === 'canal' || k === 0 && place(i - 1) === 'canal') || bridged(i) && dc(z) < 7) continue; // people turn off here
      const tight = up || cr === 'ribs', kind = tight ? 'column' : low ? 'cherry' : sp, size = R.r(...SIZE[kind]) * (low ? 0.82 : 1) * (canal ? 0.9 : 1), o = s * ((canal ? up ? 16.4 : tight ? 15.9 : 16.2 : tight ? 13.25 : 14.4) + (kind === 'cherry' ? 0.4 : k % 2 === 0 && !tight && (i + (s > 0 ? 1 : 0)) % 3 === 2 ? 0.25 : 0));
      if (k === stop) { put(s * 14, bus - z0, () => shelter(b, R)); put(s * 8.72, bus - z0 - s * 3.3, () => b.prop(KIND.busflag, 0, 0, 0, s > 0 ? 0 : 0, 1, R())); continue; }
      if (k % 2 === 0 && clear(z, 4)) put(o, z, () => {
        const style = Math.min(tight ? 1 : 2, (i + (s > 0 ? 1 : 0)) % 3); // planted in the ground, in a square planter, or in a long one with a seat along it
        if (canal && up) bed(b, R, -0.55, -3, 0.55, 3, 0, 0.45, ['flowers', 'fern', 'grass', 'flowers'], 1.2); // no room for a tree below the walkway
        else if (style === 0) { b.fl = FL.GRILLE; b.box(-0.9, 0, -0.9, 0.9, 0.035, 0.9, M.CAST, R(), { mask: 31, top: M.SOIL }); b.fl = 0; plant(b, R, kind, 0, 0, 0, size); }
        else if (style === 1) { bed(b, R, -1.2, -1.2, 1.2, 1.2, 0, 0.55, ['bush', 'flowers', 'fern'], 1); plant(b, R, kind, 0, 0.42, 0, size); }
        else { bed(b, R, -1.1, -3, 1.1, 3, 0, 0.6, ['bush', 'grass', 'flowers', 'bush'], 0.85); plant(b, R, kind, 0, 0.45, 0, size); b.box(1.1, 0.4, -2.4, 1.62, 0.47, 2.4, M.WOOD, R(), { mask: 63 }); for (const q of [-2, 2]) b.box(1.12, 0, q - 0.1, 1.5, 0.4, q + 0.1, M.CAST, R(), { mask: 15 }); for (const q of [-1.7, -0.2, 1.4]) if (R.p(0.4)) sitter(b, R, 1.36, 0, q, Math.PI / 2); }
      });
      else { const t = R(); put(o, z, () => {
        if (t < 0.26) { b.prop(KIND.bench, 0, 0, 0, Math.PI / 2, 1, R()); for (const q of [-0.6, 0.4]) if (R.p(0.5)) sitter(b, R, 0, 0, q, Math.PI / 2); b.prop(KIND.bin, 0, 0, 1.9, 0, 1, R()); }
        else if (t < 0.44 && !(canal && up)) for (let q = 0, n = R.i(3, 6); q < n; q++) { b.stick(-0.1, 0, (q - n / 2) * 0.75, -0.1, 0.75, (q - n / 2) * 0.75, 0.03, 0.03, M.METAL, 4); if (R.p(0.8)) b.prop(KIND.bike, 0.05, 0, (q - n / 2) * 0.75 + 0.16, Math.PI / 2 + R.r(-0.1, 0.1), 1, R()); }
        else if (t < 0.62) { const a = R() * 6.28, n = R.i(2, 3); for (let q = 0; q < n; q++) stander(b, R, Math.sin(a + q * 6.28 / n) * 0.55, 0, Math.cos(a + q * 6.28 / n) * 0.55, a + q * 6.28 / n + Math.PI); }
        else if (t < 0.8) bed(b, R, canal && up ? -0.55 : -0.8, -2.4, canal && up ? 0.55 : 0.8, 2.4, 0, 0.5, ['flowers', 'bush', 'grass', 'flowers'], 1.2);
      }); }
    }
  }
  if (canal && i % 2 && !cr) put(0.01, L / 2, () => footbridge(b, R));
  if (hw) {
    const N = 8, w = 1.7, c = 16.4, Y = 5.2, s = hw, first = walkway(i - 1) !== s, last = walkway(i + 1) !== s;
    for (let k = 0; k < N; k++) {
      const za = z0 + k / N * L, zb = z0 + (k + 1) / N * L, P = at(s * c, (za + zb) / 2), l = Math.hypot(...[0, 1].map(j => at(s * c, zb)[j] - at(s * c, za)[j])) + 0.12;
      b.push(P[0], 0, P[1], Math.atan(pathDX((za + zb) / 2))); const t = k % 2 * 0.015; // the pieces overlap. Every other one is a little thinner, so that only one of them shows there
      b.box(-w + t, Y + t, -l / 2, w - t, Y + 0.45 - t, l / 2, M.BOARDH, 0.3, { mask: 58, bot: M.SOFFIT, top: M.PAVE });
      for (const e of [-1, 1]) { b.box(e > 0 ? w - 0.25 + t : -w + t, Y + 0.45 - t, -l / 2, e > 0 ? w - t : -w + 0.25 - t, Y + 1.45 - t, l / 2, M.BOARD, R(), { mask: 58 }); if (e === -s) for (let q = 0; q < 3; q++) if (R.p(0.55)) b.prop(KIND.trail0, e * (w - 0.02), Y + 1.45, (q - 1) * 2.5, e * Math.PI / 2, R.r(0.9, 1.4), R()); }
      if (k % 2 === 0) { b.box(-0.35, 0, -0.9, 0.35, Y - 0.7, 0.9, M.BOARD, R(), { mask: 15 }); b.box(-w + 0.1, Y - 0.7, -0.6, w - 0.1, Y, 0.6, M.CAST, R(), { mask: 47 }); }
      else { b.box(-0.5, Y - 0.1, -0.12, 0.5, Y - 0.02, 0.12, M.LAMP, 0.2); if (k % 4 === 1) b.light(0, Y - 0.6, 0, scale(WARM, 34), 13); if (R.p(0.4)) leaner(b, R, -s * (w - 0.62), Y + 0.45, R.r(-2, 2), -s * Math.PI / 2); }
      if ((first && k === 0) || (last && k === N - 1)) { const e = k ? 1 : -1; b.box(-w - 0.02, 0, e * l / 2 - 0.4, w + 0.02, Y + 1.47, e * l / 2 + 0.4, M.BOARD, R()); }
      b.pop();
    }
    for (const f of [1, 0]) { const a = at(s * (c + (f ? 0.5 : -0.5)), z0), e = at(s * (c + (f ? 0.5 : -0.5)), z0 + L), A1 = [a[0], Y + 0.45, a[1]], B1 = [e[0], Y + 0.45, e[1]], M1 = at(s * (c + (f ? 0.5 : -0.5)), z0 + L / 2), C1 = [M1[0], Y + 0.45, M1[1]]; for (const [p, q] of f ? [[A1, C1], [C1, B1]] : [[B1, C1], [C1, A1]]) b.way(1, p, q, 1.25 + 0.15 * f, 11, R()); }
  }
}

// a bus shelter: one slab of concrete folded over a bench
function shelter(b, R) {
  b.box(-0.75, 2.45, -2.7, 1.15, 2.66, 2.7, M.CAST, R(), { bot: M.SOFFIT }); b.box(-0.75, 0, -2.7, -0.55, 2.45, -1.2, M.BOARD, R(), { mask: 15 }); b.box(-0.75, 0, 1.2, -0.55, 2.45, 2.7, M.BOARD, R(), { mask: 15 }); b.box(-0.68, 0.3, -1.2, -0.64, 2.2, 1.2, M.COLOUR, PAINT[R.pick([0, 1, 2, 6])], { mask: 63 }); b.box(-0.5, 0.4, -1.1, -0.06, 0.47, 1.1, M.WOOD, 0.5); for (const z of [-0.9, 0.9]) b.box(-0.4, 0, z - 0.06, -0.16, 0.4, z + 0.06, M.CAST, 0.5, { mask: 15 });
  for (const s of [1, -1]) { const x = s > 0 ? -0.54 : -0.76, z = s > 0 ? [2.55, 1.35] : [1.35, 2.55]; b.q([x, 0.5, z[0], x, 0.5, z[1], x, 2.2, z[1], x, 2.2, z[0]], 0, 0, 1, 1, 1.2, 1.7, M.POSTER, R()); }
  b.box(0, 2.38, -1.2, 0.2, 2.44, 1.2, M.LAMP, 0.5, { mask: 47 }); b.light(0.1, 2.1, 0, scale([1, 0.78, 0.5], 24), 7);
  if (R.p(0.6)) sitter(b, R, -0.26, 0, R.r(-0.6, 0.6), Math.PI / 2);
}

function footbridge(b, R) {
  const w = 1.5, e = 10.9, Y = 1.75, S = R();
  b.box(-e, Y - 0.5, -w, e, Y, w, M.BOARDH, S, { bot: M.SOFFIT, top: M.PAVE, pw: 4, ph: 0.5 }); for (const s of [-1, 1]) { b.box(-e, Y, s * w - 0.12, e, Y + 1, s * w + 0.12, M.BOARD, S, { mask: 31, pw: 4.36, ph: 1 }); for (let k = 0; k < 7; k++) if (R.p(0.6)) b.prop(KIND.trail0, -9 + k * 3, Y + 1, s * (w + 0.1), s > 0 ? 0 : Math.PI, R.r(0.9, 1.3), R()); }
  for (const s of [-1, 1]) for (let k = 0; k < 9; k++) { const x0 = e + k * 0.32, h = Y - (k + 1) * (Y / 10); b.box(s > 0 ? x0 : -x0 - 0.32, 0, -w - 0.12, s > 0 ? x0 + 0.32 : -x0, h, w + 0.12, M.CAST, S, { mask: 31 }); }
  b.way(1, [-e + 0.4, Y, 0.45], [e - 0.4, Y, 0.45], 1.2, 5, R()); b.way(1, [e - 0.4, Y, -0.45], [-e + 0.4, Y, -0.45], 1.1, 6, R()); if (R.p(0.7)) for (const x of [-2.5, 1.2]) leaner(b, R, x, Y, w - 0.62, 0);
}

// ------------------------------------------------------------------ structures across the avenue
const X = {
  sky(b, R, i, cam, o) {
    const n = R.i(1, 3); let z = -L * 0.34;
    for (let k = 0; k < n; k++) {
      const d = R.r(6, 11), h = R.i(1, 2) * 3.6 + 1.2, c = cam(z + d / 2), over = c.y < 22 || R.p(0.6);
      let y = over ? c.y + R.r(7, 13) : c.y - R.r(8, 12) - h; if (!over && y < 6) y = c.y + 9;
      const w = HW + 12;
      vol(b, R, -w, w, y, y + h, z, z + d, [R.pick(['ribbon', 'coffer', 'cluster']), null, R.pick(['ribbon', 'coffer', 'cluster']), null], { ...o, soffit: true, par: 0.9, fh: 3.6 });
      z += d + R.r(9, 18); if (z > L * 0.3) break;
    }
  },
  road(b, R, i, cam, o) {
    const c = cam(0), up = c.y < 19, y = up ? c.y + 9 : c.y - 11, w = 66, d = 9;
    b.box(-w, y, -d, w, y + 1.1, d, M.BOARDH, R(), { mask: 5, pw: 6, ph: 1.1 }); b.q([-w, y + 0.5, -d, -w, y + 0.5, d, w, y + 0.5, d, w, y + 0.5, -d], -d, 0, d, w * 2, 1, 1, M.ASPHALT, 0.2, 1); for (const s of [1, -1]) b.way(0, [-s * w, y + 0.5, s * 2.1], [s * w, y + 0.5, s * 2.1], 12, 21, R());
    b.box(-w, y, -d, w, y + 0.02, d, M.SOFFIT, R(), { mask: 32, pw: 6, ph: 3 });
    for (const s of [-1, 1]) { b.box(-w, y + 0.5, s * d - 0.18, w, y + 1.55, s * d + 0.18, M.CAST, R(), { mask: 21, pw: 6, ph: 1.1 }); b.box(-w, y - 1.8, s * 4 - 0.6, w, y, s * 4 + 0.6, M.BOARDH, R(), { mask: 37, pw: 6, ph: 1.8, bot: M.SOFFIT }); }
    for (const x of [-HW - 7, -HW + 1.5, HW - 1.5, HW + 7]) {
      const p = (a, e) => [[x - a, e], [x + a, e], [x + a, -e], [x - a, -e]], hh = y - 1.8;
      b.loft(p(0.9, 2.2), 0, p(0.9, 2.2), hh * 0.7, M.BOARD, R(), { pw: 4.4, ph: 3 }); b.loft(p(0.9, 2.2), hh * 0.7, p(1.1, 6.4), hh, M.BOARD, R(), {});
    }
    for (const x of [-40, -14, 14, 40]) { b.push(x, y + 0.5, d - 0.3, Math.PI / 2); lamp(b, R, 0, 0, 0, -1, 'warm'); b.pop(); }
  },
  portal(b, R, i, cam, o) {
    const a = cam(-16), c = cam(16), hi = Math.max(a.y, c.y), y = hi + R.r(9, 14), H = R.r(22, 42), d = 15, w = HW - 3;
    for (const s of [-1, 1]) {
      const x0 = s > 0 ? w : -w - 13, x1 = x0 + 13;
      vol(b, R, x0, x1, 0, y, -d + 2, d - 2, [R.pick(['cluster', 'ribs']), 'cluster', R.pick(['cluster', 'ribs']), 'cluster'], { ...o, par: 0 });
    }
    const f = R.pick(['cluster', 'coffer', 'ribbon', 'fins']);
    vol(b, R, -w - 20, w + 20, y, y + H, -d, d, [f, 'cluster', f, 'cluster'], { ...o, roof: true, par: 2 });
    b.box(-w - 20, y, -d, w + 20, y + 0.1, d, M.SOFFIT, R(), { mask: 32, pw: 4, ph: 4 });
    // coffered underside with lit pans
    for (let x = -w - 20; x <= w + 20.1; x += 5) b.box(x - 0.25, y - 1.3, -d, x + 0.25, y, d, M.SOFFIT, R(), { mask: 47, t: 0.1, b: 0 });
    for (let z = -d; z <= d + 0.1; z += 5) b.box(-w - 20, y - 1.28, z - 0.25, w + 20, y, z + 0.25, M.SOFFIT, R(), { mask: 47, t: 0.1, b: 0 }); // not quite as deep as those they cross
    for (let k = -1; k <= 1; k++) for (let q = -1; q <= 1; q += 2) { b.box(k * 10 + 1.5, y - 0.3, q * 7.5 - 0.8, k * 10 + 3.5, y - 0.1, q * 7.5 + 0.8, M.LAMP, R.p(0.5) ? 0.2 : 0.5); if (k) b.light(k * 10 + 2.5, y - 2, q * 7.5, scale(o.red > 0.3 ? RED : WARM, 110), 26); }
  },
  oculus(b, R, i, cam, o) {
    const c = cam(0), r = R.r(12, 14.5), t = R.r(3, 5), cx = c.off, cy = c.y, W = HW + 18, H = Math.max(cy + r + 9, R.r(38, 58)), N = 64, S = R();
    const edge = a => { const x = Math.cos(a), y = Math.sin(a), kx = x > 0 ? (W - cx) / x : x < 0 ? (-W - cx) / x : 1e9, ky = y > 0 ? (H - cy) / y : y < 0 ? -cy / y : 1e9, k = Math.min(kx, ky); return [cx + x * k, cy + y * k]; };
    // snap rays to the corners so the rectangle stays true
    const as = []; for (let k = 0; k < N; k++) as.push(k / N * Math.PI * 2); for (const [x, y] of [[W, H], [-W, H], [-W, 0], [W, 0]]) as.push((Math.atan2(y - cy, x - cx) + Math.PI * 2) % (Math.PI * 2)); as.sort((p, q) => p - q);
    // at the foot it widens into a slot four metres high, so that the pavements run through as well
    const B = place(i) === 'canal' ? 15 : 12.7, TOP = 4, side = a => (Math.cos(a) > 0 ? B - cx : -B - cx) / Math.cos(a), inner = a => (Math.sin(a) < 0 && cy + side(a) * Math.sin(a) < TOP ? Math.max(r, side(a)) : r);
    for (const s of [1, -1]) { const top = Math.atan2(TOP - cy, s * B - cx), foot = Math.atan2(-cy, s * B - cx); for (const a of [top - 1e-5, top + 1e-5, foot]) as.push((a + Math.PI * 2) % (Math.PI * 2)); } as.sort((p, q) => p - q);
    for (let k = 0; k < as.length; k++) {
      const a = as[k], q = as[(k + 1) % as.length], ra = inner(a), rb = inner(q), pa = [cx + Math.cos(a) * ra, Math.max(0, cy + Math.sin(a) * ra)], pb = [cx + Math.cos(q) * rb, Math.max(0, cy + Math.sin(q) * rb)], ea = edge(a), eb = edge(q);
      const e = y => Math.exp(-(H - y) / 8), uv = (n) => { for (const [j, p] of n.entries()) { const v = (b.n - 4 + j) * WORDS; b.f[v + 4] = p[0] + 60; b.f[v + 5] = p[1]; } };
      const f = (P, z, m) => { if (Math.abs((P[1][0] - P[0][0]) * (P[2][1] - P[0][1]) - (P[1][1] - P[0][1]) * (P[2][0] - P[0][0])) + Math.abs((P[2][0] - P[0][0]) * (P[3][1] - P[0][1]) - (P[2][1] - P[0][1]) * (P[3][0] - P[0][0])) < 0.01) return; b.q(P.flatMap(p => [p[0], p[1], z]), 0, 0, 1, 1, -5.2, -3.9, M.BOARD, S, e(P[0][1]), e(P[1][1]), e(P[2][1]), e(P[3][1])); uv(P); };
      f([pa, ea, eb, pb], t); f([ea, pa, pb, eb], -t);
      const u = a * r, u1 = (q < a ? q + Math.PI * 2 : q) * r;
      if (Math.max(pa[1], pb[1]) > 1e-6) { b.q([pa[0], pa[1], -t, pa[0], pa[1], t, pb[0], pb[1], t, pb[0], pb[1], -t], u, 0, u1, t * 2, -3.2, -t * 2, M.SOFFIT, S, 0.2, 0.2); }
    }
    b.box(-W, 0, -t, W, H, t, M.BOARD, S, { mask: 26, pw: 5, ph: 3.9 });
    // smaller openings read as recessed discs
    for (const s of [-1, 1]) { b.box(s * (HW + 10) - 3, H * 0.62, t, s * (HW + 10) + 3, H * 0.62 + 6, t + 0.5, M.CAST, R()); b.box(s * (HW + 10) - 2.2, H * 0.62 + 0.8, t + 0.5, s * (HW + 10) + 2.2, H * 0.62 + 5.2, t + 0.52, M.GLOW, R(), { mask: 1, t: 0.5, b: 0.5 }); b.box(s * (HW + 10) - 3, H * 0.62, -t - 0.5, s * (HW + 10) + 3, H * 0.62 + 6, -t, M.CAST, R()); b.box(s * (HW + 10) - 2.2, H * 0.62 + 0.8, -t - 0.52, s * (HW + 10) + 2.2, H * 0.62 + 5.2, -t - 0.5, M.GLOW, R(), { mask: 4, t: 0.5, b: 0.5 }); }
    b.light(0, 3, t + 6, scale(WARM, 90), 24); b.light(0, 3, -t - 6, scale(WARM, 90), 24);
  },
  ribs(b, R, i, cam, o) {
    const n = 8, k = R.i(0, 2), w = HW - 4; let S;
    for (let j = 0; j < n; j++) {
      const z = (j - (n - 1) / 2) * 7.4, c = cam(z), top = c.y + (k === 1 ? 11 : 9.5), t = 0.8; S = R();
      const pts = k === 0 ? [[-w, 0], [-w, top * 0.72], [-w * 0.45, top + 3], [w * 0.45, top + 3], [w, top * 0.72], [w, 0]] : k === 1 ? [[-w - 3, 0], [-w + 1, top], [w - 1, top], [w + 3, 0]] : [[-w, 0], [-w, top + 1], [w, top + 4], [w, 0]];
      const g = 1.9, m = pts.length;
      const out = pts.map((p, q) => { const a = pts[Math.max(0, q - 1)], c = pts[Math.min(m - 1, q + 1)], tx = c[0] - a[0], ty = c[1] - a[1], l = Math.hypot(tx, ty); return q === 0 ? [p[0] - g, 0] : q === m - 1 ? [p[0] + g, 0] : [p[0] - ty / l * g * 1.25, p[1] + tx / l * g * 1.25]; });
      for (let q = 0; q < m - 1; q++) {
        const a = pts[q], c = pts[q + 1], A1 = out[q], C = out[q + 1], l = Math.hypot(c[0] - a[0], c[1] - a[1]);
        b.q([A1[0], A1[1], z + t, a[0], a[1], z + t, c[0], c[1], z + t, C[0], C[1], z + t], 0, 0, g, l, g, l, M.BOARD, S, 0.3, 0.3); b.q([a[0], a[1], z - t, A1[0], A1[1], z - t, C[0], C[1], z - t, c[0], c[1], z - t], 0, 0, g, l, g, l, M.BOARD, S, 0.3, 0.3);
        b.q([a[0], a[1], z + t, a[0], a[1], z - t, c[0], c[1], z - t, c[0], c[1], z + t], 0, 0, t * 2, l, t * 2, l, M.SOFFIT, S, 0.2, 0.2); b.q([A1[0], A1[1], z - t, A1[0], A1[1], z + t, C[0], C[1], z + t, C[0], C[1], z - t], 0, 0, t * 2, l, t * 2, l, M.CAST, S, 0.9, 0.9);
      }
      if (j % 2) for (const s of [-1, 1]) { b.box(s * (w - 0.1) - 0.08, 2.2, z - 0.3, s * (w - 0.1) + 0.08, 3.4, z + 0.3, M.LAMP, 0.2); b.light(s * (w - 0.7), 2.8, z, scale(WARM, 40), 14); }
    }
  },
};

// ------------------------------------------------------------------ chunk assembly
const MIX = {
  housing: ['pods', 'pods', 'pods', 'slab', 'ziggurat', 'drums', 'plaza', 'cantilever'],
  ministry: ['fins', 'fins', 'coffer', 'coffer', 'ziggurat', 'plaza', 'monolith'],
  monolith: ['cantilever', 'cantilever', 'cantilever', 'monolith', 'pods', 'fins'],
  water: ['ziggurat', 'coffer', 'drums', 'pods', 'plaza', 'fins'],
  garden: ['monolith', 'monolith', 'monolith', 'cantilever', 'plaza', 'slab'],
};
const TALL = { pods: 1, slab: 1, cantilever: 1, monolith: 1 };

function options(R, id) {
  const red = { housing: 0.2, ministry: 0.02, monolith: 0.14, water: 0.06, garden: 0.05 }[id], office = id === 'ministry' ? 0.42 : 0.1, glow = id === 'monolith' ? 0.03 : 0.004;
  const rr = R.p(0.42) ? red * 2 : red * 0.1, bright = R.r(0.84, 0.97);
  return { mat: R.pick([M.BOARD, M.BOARD, M.CAST, M.BOARDH]), fh: R.r(3.1, 3.7), red: rr, lights: true, green: { housing: 0.24, ministry: 0.1, monolith: 0.12, water: 0.26, garden: 0.36 }[id], acc: R.p(0.4) ? PAINT[R.pick([0, 0, 1, 2, 5, 6])] : 0, kind: R => { const r = R(); return r < glow ? -1 : r < glow + rr * 0.5 ? 1 : r < glow + rr * 0.5 + office ? 2 : r > bright ? 3 : 0; } };
}

// how high the buildings stand: 8 cm below the pavement, so that what they put out in front, 8 cm up, stands on it
const foot = id => ({ water: 0.07, garden: 0.03 }[id] ?? 0.1);
const pickAt = (i, s, id) => { const m = MIX[id]; return m[Math.floor(hash(i * 2 + (s > 0 ? 1 : 0), 41) * m.length)]; };

export function buildChunk(b, i) {
  b.reset();
  const id = DISTRICTS[district(i)].id, R = rng(i * 7919 + 13), z0 = i * L, zc = z0 + L / 2, cr = crossing(i);
  const inside = hall(i), at = ground(b, R, i, inside ? 'hall' : id);
  if (inside) { b.tone = 128; hallChunk(b, R, i, inside, at, { vol, opts: R => options(R, id), foot: foot(id) }); } else street(b, R, i, id, at, cr);
  const h = Math.atan(pathDX(zc)), n = [Math.cos(h), -Math.sin(h)], P = [pathX(zc), zc - z0];
  for (const s of [-1, 1]) {
    const Rs = rng(i * 104729 + (s > 0 ? 7 : 3)), o = options(Rs, id), yaw = Math.atan2(-s * n[0], -s * n[1]);
    let kind = pickAt(i, s, id); if (kind === pickAt(i - 1, s, id) && Rs.p(0.6)) kind = MIX[id][(MIX[id].indexOf(kind) + 3) % MIX[id].length];
    const W = Rs.r(42, 57), D = Rs.r(17, 26), back = (cr === 'portal' ? 17 : cr === 'oculus' ? 19.5 : 0) + (id === 'garden' ? Rs.r(0, 5) : id === 'monolith' ? Rs.r(1, 5) : Rs.r(id === 'water' ? 1.4 : 0, 6)) + (kind === 'pods' ? 2.5 : 0), off = HW + back;
    b.tone = Rs.i(20, 235);
    b.push(P[0] + n[0] * s * off, foot(id), P[1] + n[1] * s * off, yaw);
    b.push(Rs.r(-2, 2), 0, 0, 0);
    if (!inside) { A[kind](b, Rs, W, D, { ...o, wide: back > 6 }); if (kind === 'cantilever' || kind === 'monolith' || kind === 'ziggurat') for (let k = 0; k < 3; k++) if (Rs.p(0.7)) { const x = (k - 1) * W / 3; bed(b, Rs, x - W * 0.13, 0.7, x + W * 0.13, 2.2, 0.06, 0.5, Rs.pick([['bush', 'fern', 'bush', 'grass'], ['flowers', 'bush', 'flowers', 'grass'], ['grass', 'grass', 'flowers']]), 1); if (kind !== 'ziggurat') plant(b, Rs, 'cherry', x, 0.5, 1.45, Rs.r(0.55, 0.75)); } }
    b.pop();
    // back row: simpler and taller, seen over the rooftops and through the gaps
    for (let k = 0; k < 2; k++) {
      const w = Rs.r(16, 30), d = Rs.r(12, 20), hh = Rs.r(34, 105) * (TALL[kind] ? 1 : 0.8), x = (k - 0.5) * 32 + Rs.r(-4, 4), z = -D - 26 - Rs.r(0, 26); b.tone = Rs.i(20, 235);
      const st = Rs.pick(['fins', 'ribs', 'ribbon', 'slots', 'ribs']), oo = { ...options(Rs, id), fh: 4, cw: st === 'fins' || st === 'ribs' ? 3.4 : 5 };
      vol(b, Rs, x - w / 2, x + w / 2, 0, hh, z - d, z, [st, 'ribs', null, 'ribs'], { ...oo, cw: 3.4, roof: true });
      if (Rs.p(0.5)) vol(b, Rs, x - w / 2 - 3, x + w / 2 + 3, hh * 0.7, hh * 0.7 + 8, z - d, z + 3, ['ribbon', 'blind', null, 'blind'], { ...oo, soffit: 3 });
    }
    b.pop();
    // third row, far-field material
    for (let k = 0; k < 2; k++) { const x = P[0] + n[0] * s * Rs.r(118, 250), z = P[1] + n[1] * s * 150 + (k - 0.5) * 34; farTower(b, Rs, x, z, yaw, Rs.r(16, 34), Rs.r(14, 26), Rs.r(40, 130)); }
  }
  if (cr) { const Rc = rng(i * 31337 + 5); b.tone = Rc.i(30, 220); b.push(P[0], 0, P[1], h); X[cr](b, Rc, i, z => camAt(zc + z), { ...options(Rc, id) }); b.pop(); }
  return b.done();
}

function farTower(b, R, x, z, yaw, w, d, h) {
  b.push(x, 0, z, yaw); b.tone = R.i(20, 235);
  const S = R(), box = (a, c, y0, y1, e, f, s) => b.box(a, y0, e, c, y1, f, M.FAR, s, { mask: 63, t: 0.8 });
  box(-w / 2, w / 2, 0, h, -d, 0, S);
  if (R.p(0.6)) { const o = R.r(2, 6), y = h * R.r(0.4, 0.75); box(-w / 2 - o, w / 2 + o, y, y + R.r(8, 20), -d, o * 0.8, R()); }
  if (R.p(0.7)) { const s = R.r(4, 7), a = R.p(0.5) ? -w / 2 - s : w / 2; b.box(a, 0, -d * 0.7, a + s, h + R.r(4, 16), -d * 0.2, M.RIB, R(), { mask: 31, pw: s, ph: 6 }); }
  if (R.p(0.6)) box(-w * 0.3, w * 0.2, h, h + R.r(4, 10), -d * 0.8, -d * 0.2, R());
  b.pop();
}

// The skyline: one very light mesh for every 512 m, reaching well past the detailed city
export const FAR = 512;
export function buildFar(b, j) {
  b.reset(); const R = rng(j * 15485863 + 99), z0 = j * FAR;
  for (let k = 0; k < 64; k++) {
    const s = R.p(0.5) ? 1 : -1, z = R() * FAR, r = Math.pow(R(), 1.4), x = pathX(z0 + z) + s * (290 + r * 1250), big = R.p(0.14);
    farTower(b, R, x, z, R.r(-0.5, 0.5) + (s > 0 ? -1.57 : 1.57), R.r(26, 62), R.r(20, 44), (big ? R.r(150, 260) : R.r(30, 120)) * (1 + r * 0.35));
  }
  // the plain the city stands on, outside the detailed strip
  const off = ((z0 % 3072) + 3072) % 3072;
  for (let k = 0; k < 8; k++) {
    const za = k / 8 * FAR, zb = (k + 1) / 8 * FAR;
    for (const s of [-1, 1]) for (const [p, q] of [[56, 260], [260, 2600]]) {
      const P = (o, z) => [pathX(z0 + z) + s * o, z], [a, c] = s > 0 ? [p, q] : [q, p], A1 = P(a, zb), B1 = P(c, zb), C = P(c, za), D1 = P(a, za);
      b.q([A1[0], 0, A1[1], B1[0], 0, B1[1], C[0], 0, C[1], D1[0], 0, D1[1]], s * a, off + zb, s * c, off + za, -2.4, -2.4, M.PAVE, 2.5 / 256, 1);
    }
  }
  return b.done();
}
