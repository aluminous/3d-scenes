'use strict';
/* ---------------------------------------------------------------------------
   builder.js : turns architectural forms into surfaces AND drawn edges.
   Every part and every line carries a feature size in metres. The renderer
   sorts by it, so it can stop drawing at whatever is too small to see, the
   way a draughtsman leaves out what the pencil can't resolve.
--------------------------------------------------------------------------- */
{
  const { clamp, mod, V } = UC;

  /* surface patterns, see facade() in shaders.js */
  const T = { PLAIN: 0, PANELS: 1, WINDOWS: 2, RIBS: 3, WAFFLE: 4, FLOORS: 5, UNDER: 6, ROCK: 7, DECK: 8, TRAIN: 9, SHARDS: 10, WATER: 11, LOUVRE: 12, GREEN: 13, ROOF: 14, DARK: 15, WHITE: 16, SIGN: 17, PIPE: 18, HULL: 19, TRACK: 20, GLASS: 21, FALL: 22, STEPS: 23, CLOTH: 24 };
  /* line flags */
  const L = { CORNER: 1, WHITE: 2, GUIDE: 4, CABLE: 8, POLY: 16 };
  /* these need outlines found in screen space because they are round or ragged */
  const EDGE = 64;

  const encSize = (s) => clamp(Math.round(Math.log2(Math.max(s, 0.26)) * 16 + 32), 0, 255);

  class Sink {
    constructor() {
      this.vb = new ArrayBuffer(28 * 2048); this.vf = new Float32Array(this.vb); this.v8 = new Uint8Array(this.vb); this.vi = new Int8Array(this.vb);
      this.nv = 0; this.ix = new Uint32Array(6144); this.ni = 0; this.parts = [];
      this.lb = new ArrayBuffer(28 * 2048); this.lf = new Float32Array(this.lb); this.l8 = new Uint8Array(this.lb); this.nl = 0;
      this.people = []; this.green = [];
    }
    growV() { const b = new ArrayBuffer(this.vb.byteLength * 2); new Uint8Array(b).set(this.v8); this.vb = b; this.vf = new Float32Array(b); this.v8 = new Uint8Array(b); this.vi = new Int8Array(b); }
    growI(n) { let c = this.ix.length; while (c < n) c *= 2; const a = new Uint32Array(c); a.set(this.ix); this.ix = a; }
    growL() { const b = new ArrayBuffer(this.lb.byteLength * 2); new Uint8Array(b).set(this.l8); this.lb = b; this.lf = new Float32Array(b); this.l8 = new Uint8Array(b); }
  }

  class Builder {
    constructor(period, cells, seed) {
      this.P = period; this.n = cells; this.C = period / cells; this.r = UC.rng(seed);
      this.sinks = Array.from({ length: cells * cells }, () => new Sink());
      this.sx = this.sz = 0; this.k = this.sinks[0];
      this.faceYaw = null; /* set while building relief on a wall: it only casts if that wall faces the sun */
    }
    /* choose the chunk that owns whatever is built next */
    at(x, z) {
      const P = this.P; this.sx = -Math.floor(x / P) * P; this.sz = -Math.floor(z / P) * P;
      this.k = this.sinks[Math.floor((z + this.sz) / this.C) * this.n + Math.floor((x + this.sx) / this.C)];
      return this;
    }
    frame(x, y, z, yaw) { return { o: [x, y, z], c: Math.cos(yaw), s: Math.sin(yaw), yaw }; }
    w(F, x, y, z) { return [F.o[0] + x * F.c + z * F.s, F.o[1] + y, F.o[2] - x * F.s + z * F.c]; }
    sub(F, x, y, z, yaw = 0) { return this.frame(...this.w(F, x, y, z), F.yaw + yaw); }

    /* --- raw emitters --- */
    open(o, size) {
      const k = this.k, r = this.r;
      this.mt = o.type ?? 0; this.tn = o.tone ?? 128; this.sd = o.seed ?? (r() * 255 | 0); this.id = 1 + (r() * 254 | 0); this.fl = o.edge ? EDGE : 0;
      this.fy = this.faceYaw === null || o.cast === true ? 0 : 1 + Math.round(mod(this.faceYaw, UC.TAU) / UC.TAU * 126) % 126;
      this.pt = { s: k.ni, n: 0, z: o.size ?? size, c: o.cast !== false };
      return this.pt;
    }
    shut() { const p = this.pt; p.n = this.k.ni - p.s; if (p.n) this.k.parts.push(p); }
    vx(p, u, v, n) {
      const k = this.k; if ((k.nv + 1) * 28 > k.vb.byteLength) k.growV();
      const f = k.nv * 7, b = k.nv * 28, vf = k.vf;
      vf[f] = p[0] + this.sx; vf[f + 1] = p[1]; vf[f + 2] = p[2] + this.sz; vf[f + 3] = u; vf[f + 4] = v;
      k.vi[b + 20] = n[0] * 127; k.vi[b + 21] = n[1] * 127; k.vi[b + 22] = n[2] * 127; k.vi[b + 23] = this.fy;
      k.v8[b + 24] = this.mt | this.fl; k.v8[b + 25] = this.tn; k.v8[b + 26] = this.id; k.v8[b + 27] = this.sd;
      return k.nv++;
    }
    tri(a, b, c) { const k = this.k; if (k.ni + 3 > k.ix.length) k.growI(k.ni + 3); k.ix[k.ni++] = a; k.ix[k.ni++] = b; k.ix[k.ni++] = c; }
    line(a, b, w, size, fl = 0) {
      const k = this.k; if ((k.nl + 1) * 28 > k.lb.byteLength) k.growL();
      const f = k.nl * 7, q = k.nl * 28, lf = k.lf;
      lf[f] = a[0] + this.sx; lf[f + 1] = a[1]; lf[f + 2] = a[2] + this.sz; lf[f + 3] = b[0] + this.sx; lf[f + 4] = b[1]; lf[f + 5] = b[2] + this.sz;
      k.l8[q + 24] = clamp(w, 0, 1) * 255; k.l8[q + 25] = this.r() * 255; k.l8[q + 26] = encSize(size); k.l8[q + 27] = fl;
      k.nl++;
    }
    poly(pts, w, size, fl = 0, closed = false) {
      const n = pts.length; for (let i = 0; i < n - (closed ? 0 : 1); i++) this.line(pts[i], pts[(i + 1) % n], w, size, fl | L.POLY);
    }
    cable(a, b, sag, w = 0.5, size = 14, n = 12) {
      const p = []; for (let i = 0; i <= n; i++) { const t = i / n, q = V.lerp(a, b, t); q[1] -= sag * 4 * t * (1 - t); p.push(q); }
      this.poly(p, w, size, L.CABLE);
    }
    person(p, kind, dir = 0, speed = 0, reach = 15, climb = 0) { reach = Math.min(reach, 15); this.k.people.push(p[0] + this.sx, p[1], p[2] + this.sz, kind, dir, reach < 2 ? 0 : speed, reach, climb); }
    bush(p, size, kind) { this.k.green.push(p[0] + this.sx, p[1], p[2] + this.sz, size, kind); }

    /* --- forms --- */

    /* box in a frame: x along, y up, z towards the front */
    box(F, x0, x1, y0, y1, z0, z1, o = {}) {
      const dx = x1 - x0, dy = y1 - y0, dz = z1 - z0; if (dx <= 0 || dy <= 0 || dz <= 0) return;
      const s = [dx, dy, dz].sort((a, b) => b - a);
      this.open(o, Math.sqrt(s[0] * s[1]));
      const P = []; for (let i = 0; i < 8; i++) P.push(this.w(F, i & 1 ? x1 : x0, i & 2 ? y1 : y0, i & 4 ? z1 : z0));
      const c = F.c, sn = F.s, nx = [c, 0, -sn], nz = [sn, 0, c], Y = F.o[1], t0 = this.mt;
      const face = (a, b, d, e, n, u0, u1, v0, v1) => { const i = this.vx(P[a], u0, v0, n); this.vx(P[b], u1, v0, n); this.vx(P[d], u1, v1, n); this.vx(P[e], u0, v1, n); this.tri(i, i + 1, i + 2); this.tri(i, i + 2, i + 3); };
      face(4, 5, 7, 6, nz, x0, x1, Y + y0, Y + y1);
      if (!o.noBack) face(1, 0, 2, 3, V.mul(nz, -1), x1 + dz, x0 + dz, Y + y0, Y + y1);
      this.mt = o.side ?? t0;
      face(5, 1, 3, 7, nx, x1, x1 + dz, Y + y0, Y + y1);
      face(0, 4, 6, 2, V.mul(nx, -1), x0 - dz, x0, Y + y0, Y + y1);
      if (o.cap !== null) { this.mt = o.cap ?? T.ROOF; face(6, 7, 3, 2, [0, 1, 0], x0, x1, z1, z0); }
      if (o.base !== null) { this.mt = o.base ?? T.PLAIN; face(0, 1, 5, 4, [0, -1, 0], x0, x1, z0, z1); }
      this.shut();
      const lw = o.lw ?? 0.6; if (!lw) return;
      const es = (len, d1, d2, hi1, hi2) => { /* of two edges that crowd each other, let one fade first */
        const near = Math.min(d1, d2), far = Math.max(d1, d2), keep = d1 < d2 ? hi1 : hi2;
        return Math.min(len, 2.4 * (keep ? far : near), o.ls ?? 1e9);
      };
      const X = (y, z) => this.line(P[y * 2 + z * 4], P[1 + y * 2 + z * 4], lw, es(dx, dy, dz, y, z), 1);
      const Yv = (x, z) => this.line(P[x + z * 4], P[x + 2 + z * 4], lw, es(dy, dx, dz, x, z), 1);
      const Z = (x, y) => this.line(P[x + y * 2], P[x + y * 2 + 4], lw, es(dz, dx, dy, x, y), 1);
      for (let i = 0; i < 4; i++) { const a = i & 1, b = i >> 1; if (!(o.noBack && !b)) { X(a, b); Yv(a, b); } Z(a, b); }
    }

    /* square bar between any two points */
    beam(a, b, w, h, o = {}) {
      const t = V.norm(V.sub(b, a)), up0 = Math.abs(t[1]) > 0.95 ? [1, 0, 0] : [0, 1, 0], s = V.norm(V.cross(t, up0)), q = V.cross(s, t), L3 = V.dist(a, b);
      this.open(o, Math.sqrt(L3 * Math.max(w, h)));
      const P = []; for (const c of [a, b]) for (const [i, j] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) P.push(V.mad(V.mad(c, s, i * w / 2), q, j * h / 2));
      for (let i = 0; i < 4; i++) {
        const j = (i + 1) % 4, n = i % 2 ? V.mul(s, i === 1 ? 1 : -1) : V.mul(q, i === 0 ? -1 : 1), v = i % 2 ? h : w;
        const k = this.vx(P[i], 0, 0, n); this.vx(P[i + 4], L3, 0, n); this.vx(P[j + 4], L3, v, n); this.vx(P[j], 0, v, n); this.tri(k, k + 1, k + 2); this.tri(k, k + 2, k + 3);
      }
      for (const e of [0, 4]) { const k = this.vx(P[e], 0, 0, t); this.vx(P[e + 1], w, 0, t); this.vx(P[e + 2], w, h, t); this.vx(P[e + 3], 0, h, t); this.tri(k, k + 1, k + 2); this.tri(k, k + 2, k + 3); }
      this.shut(); const lw = o.lw ?? 0.5, big = Math.max(w, h);
      if (lw) for (let i = 0; i < 4; i++) this.line(P[i], P[i + 4], lw, Math.min(L3, o.ls ?? 1e9, i === 2 || i === 3 ? big * 5 : big * 2.4), L.CORNER);
    }

    /* upright prism. poly: [[x,z],...]; y1 may be a function (x,z) for cut tops */
    prism(F, poly, y0, y1, o = {}) {
      const n = poly.length, top = o.top ?? poly, Y = F.o[1];
      const yt = typeof y1 === 'function' ? y1 : () => y1, yb = typeof y0 === 'function' ? y0 : () => y0;
      let peri = 0, minx = 1e9, maxx = -1e9, minz = 1e9, maxz = -1e9;
      for (const p of poly) { minx = Math.min(minx, p[0]); maxx = Math.max(maxx, p[0]); minz = Math.min(minz, p[1]); maxz = Math.max(maxz, p[1]); }
      const H = Math.max(...top.map((p) => yt(p[0], p[1]))) - Math.min(...poly.map((p) => yb(p[0], p[1])));
      const wd = Math.max(maxx - minx, maxz - minz), sm = Math.min(maxx - minx, maxz - minz);
      this.open(o, Math.sqrt(H * wd));
      const A = poly.map((p) => this.w(F, p[0], yb(p[0], p[1]), p[1])), B = top.map((p) => this.w(F, p[0], yt(p[0], p[1]), p[1]));
      const types = o.types, t0 = this.mt;
      for (let i = 0; i < n; i++) {
        const j = (i + 1) % n, e = V.dist(A[i], A[j]), nn = V.norm(V.cross(V.sub(A[j], A[i]), V.sub(B[i], A[i])));
        if (types) this.mt = types[i] ?? t0;
        const a = this.vx(A[i], peri, A[i][1], nn); this.vx(A[j], peri + e, A[j][1], nn); this.vx(B[j], peri + e, B[j][1], nn); this.vx(B[i], peri, B[i][1], nn);
        this.tri(a, a + 1, a + 2); this.tri(a, a + 2, a + 3); peri += e;
      }
      const capf = (Q, src, type) => {
        this.mt = type; const nn = V.norm(V.cross(V.sub(Q[1], Q[0]), V.sub(Q[2], Q[0]))); const s = this.k.nv;
        for (let i = 0; i < n; i++) this.vx(Q[i], src[i][0], src[i][1], nn);
        for (let i = 1; i < n - 1; i++) this.tri(s, s + i, s + i + 1);
      };
      if (o.cap !== null) capf(B, top, o.cap ?? T.ROOF);
      if (o.base !== null) capf(A, poly, o.base ?? T.PLAIN);
      this.shut();
      const lw = o.lw ?? 0.6; if (!lw) return;
      const cut = o.ls ?? 1e9, thin = Math.min(H, sm);
      for (let i = 0; i < n; i++) {
        const h = (i + n - 1) % n, j = (i + 1) % n;
        const a = Math.atan2(poly[i][1] - poly[h][1], poly[i][0] - poly[h][0]), b = Math.atan2(poly[j][1] - poly[i][1], poly[j][0] - poly[i][0]);
        const turn = Math.abs(Math.atan2(Math.sin(b - a), Math.cos(b - a))), e = V.dist(A[i], A[j]);
        if (turn > 0.26) this.line(A[i], B[i], lw, Math.min(H, 2.4 * Math.min(e, V.dist(A[h], A[i])) + sm * 0.4, cut), 1);
        const f = e < wd * 0.2 && n > 8 ? L.POLY : 1;
        this.line(B[i], B[j], lw, Math.min(Math.max(e, sm), 2.4 * Math.max(H, sm), cut), f);
        if (o.base !== null) this.line(A[i], A[j], lw, Math.min(Math.max(e, sm), 2.4 * thin, cut), f);
      }
    }

    /* a profile in the z,y plane pushed along x */
    extr(F, prof, x0, x1, o = {}) {
      const n = prof.length, dx = x1 - x0;
      const zs = prof.map((p) => p[0]), ys = prof.map((p) => p[1]), h = Math.max(...ys) - Math.min(...ys), d = Math.max(...zs) - Math.min(...zs);
      const s = [dx, h, d].sort((a, b) => b - a);
      this.open(o, Math.sqrt(s[0] * s[1]));
      const A = prof.map((p) => this.w(F, x0, p[1], p[0])), B = prof.map((p) => this.w(F, x1, p[1], p[0])), t0 = this.mt, Y = F.o[1];
      let run = 0;
      for (let i = 0; i < n; i++) {
        const j = (i + 1) % n, e = V.dist(A[i], A[j]); if (e < 1e-4) continue;
        const nn = V.norm(V.cross(V.sub(B[i], A[i]), V.sub(A[j], A[i])));
        const steep = Math.abs(nn[1]) < 0.5; if (o.types) this.mt = o.types[i] ?? t0; else this.mt = steep ? t0 : (o.slope ?? T.PLAIN);
        const v0 = steep ? A[i][1] : run, v1 = steep ? A[j][1] : run + e;
        const a = this.vx(A[i], x0, v0, nn); this.vx(B[i], x1, v0, nn); this.vx(B[j], x1, v1, nn); this.vx(A[j], x0, v1, nn);
        this.tri(a, a + 1, a + 2); this.tri(a, a + 2, a + 3); run += e;
      }
      if (o.ends !== null) for (const Q of [A, B]) {
        this.mt = o.ends ?? T.PLAIN; const nn = V.norm(V.cross(V.sub(B[0], A[0]), [0, 1, 0])), nx = V.norm(V.sub(B[0], A[0])); const st = this.k.nv;
        for (let i = 0; i < n; i++) this.vx(Q[i], prof[i][0], Y + prof[i][1], nx);
        for (let i = 1; i < n - 1; i++) this.tri(st, st + i, st + i + 1);
      }
      this.shut();
      const lw = o.lw ?? 0.6; if (!lw) return;
      const cut = o.ls ?? 1e9, big = Math.max(h, d), sm = Math.min(h, d);
      for (let i = 0; i < n; i++) {
        const j = (i + 1) % n, k = (i + n - 1) % n, e = V.dist(A[i], A[j]); if (e < 1e-4) continue;
        const near = Math.min(e, V.dist(A[k], A[i]));
        this.line(A[i], B[i], lw, Math.min(dx, 2.4 * near + (i === 0 ? big : sm * 0.5), cut), 1);
        this.line(A[i], A[j], lw, Math.min(e * 1.2, 2.4 * Math.max(dx, sm), cut), 1); this.line(B[i], B[j], lw, Math.min(e * 1.2, 2.4 * Math.max(dx, sm), cut), 1);
      }
    }

    /* surface through a lattice of points P[i*nk+k] */
    grid(P, ni, nk, o = {}) {
      const at = (i, k) => P[i * nk + k];
      let sz = o.size;
      if (sz === undefined) { const a = at(0, 0), b = at(ni - 1, 0), c = at(0, nk - 1), m = at(ni >> 1, 0); sz = Math.sqrt(Math.max(V.dist(a, m) + V.dist(m, b), 1) * Math.max(V.dist(a, c), 1)); }
      this.open(o, sz);
      const fn = new Array((ni - 1) * (nk - 1));
      for (let i = 0; i < ni - 1; i++) for (let k = 0; k < nk - 1; k++) {
        const a = at(i, k), b = at(i + 1, k), c = at(i + 1, k + 1), d = at(i, k + 1);
        fn[i * (nk - 1) + k] = V.norm(V.cross(V.sub(c, a), V.sub(d, b)));
      }
      const wrapK = o.closedK, wrapI = o.closedI;
      const sI = typeof o.smoothI === 'function' ? o.smoothI : () => o.smoothI !== false, sK = typeof o.smoothK === 'function' ? o.smoothK : () => !!o.smoothK;
      const F = (i, k) => {
        if (i < 0) { if (!wrapI) return null; i = ni - 2; } if (i > ni - 2) { if (!wrapI) return null; i = 0; }
        if (k < 0) { if (!wrapK) return null; k = nk - 2; } if (k > nk - 2) { if (!wrapK) return null; k = 0; }
        return fn[i * (nk - 1) + k];
      };
      const U = [0], W = [0], mk = nk >> 1;
      for (let i = 1; i < ni; i++) U.push(U[i - 1] + V.dist(at(i, mk), at(i - 1, mk)));
      for (let k = 1; k < nk; k++) { let m = 0; for (const i of [0, ni >> 1, ni - 1]) m = Math.max(m, V.dist(at(i, k), at(i, k - 1))); W.push(W[k - 1] + m); }
      const t0 = this.mt, u0 = o.u0 ?? 0, v0 = o.v0 ?? 0;
      for (let k = 0; k < nk - 1; k++) {
        if (o.types) this.mt = o.types[k] ?? t0; if (o.tones) this.tn = o.tones[k] ?? 128;
        for (let i = 0; i < ni - 1; i++) {
          const f = F(i, k), corner = (ci, ck) => {
            const di = ci === i ? -1 : 1, dk = ck === k ? -1 : 1; let n = f;
            const a = sI(ci), b = sK(ck);
            if (a) { const q = F(i + di, k); if (q) n = V.add(n, q); }
            if (b) { const q = F(i, k + dk); if (q) n = V.add(n, q); }
            if (a && b) { const q = F(i + di, k + dk); if (q) n = V.add(n, q); }
            n = V.norm(n);
            return o.swap ? this.vx(at(ci, ck), v0 + W[ck], u0 + U[ci], n) : this.vx(at(ci, ck), u0 + U[ci], v0 + W[ck], n);
          };
          const a = corner(i, k); corner(i + 1, k); corner(i + 1, k + 1); corner(i, k + 1);
          this.tri(a, a + 1, a + 2); this.tri(a, a + 2, a + 3);
        }
      }
      this.shut();
      if (o.lineK) for (let k = 0; k < nk; k++) { const q = o.lineK(k); if (q) for (let i = 0; i < ni - 1; i++) this.line(at(i, k), at(i + 1, k), q[0], q[1], L.POLY); }
      if (o.lineI) for (let i = 0; i < ni; i++) { const q = o.lineI(i); if (q) for (let k = 0; k < nk - 1; k++) { const a = at(i, k), b = at(i, k + 1); if (V.dist(a, b) > 0.05) this.line(a, b, q[0], q[1], q[2] ?? L.POLY); } }
    }

    /* turned form. prof: [[r,y],...]; angle 0 faces the front (+z) */
    lathe(F, prof, a0, a1, n, o = {}) {
      const nk = prof.length, P = [], full = Math.abs(a1 - a0 - UC.TAU) < 1e-3;
      for (let i = 0; i <= n; i++) { const a = a0 + (a1 - a0) * i / n, s = Math.sin(a), c = Math.cos(a); for (const q of prof) P.push(this.w(F, q[0] * s, q[1], q[0] * c)); }
      const sharp = (k) => {
        if (k === 0 || k === nk - 1) return true;
        const a = Math.atan2(prof[k][1] - prof[k - 1][1], prof[k][0] - prof[k - 1][0]), b = Math.atan2(prof[k + 1][1] - prof[k][1], prof[k + 1][0] - prof[k][0]);
        return Math.abs(Math.atan2(Math.sin(b - a), Math.cos(b - a))) > 0.42;
      };
      const R = Math.max(...prof.map((p) => p[0])), lw = o.lw ?? 0.6;
      const gap = (k) => { let g = 1e9; for (let j = 0; j < nk; j++) if (j !== k && sharp(j)) g = Math.min(g, Math.hypot(prof[j][0] - prof[k][0], prof[j][1] - prof[k][1])); return g; };
      const ends = !full && o.ends !== null;
      this.grid(P, n + 1, nk, {
        edge: true, ...o, closedI: full, smoothI: true, smoothK: (k) => !sharp(k), swap: false,
        size: o.size ?? Math.sqrt(R * Math.max(...prof.map((p) => p[1])) - R * Math.min(...prof.map((p) => p[1])) || R * R),
        lineK: lw ? (k) => (sharp(k) && prof[k][0] > 0.01 ? [lw, Math.min(R * 2, o.ls ?? 1e9, k === (o.lead ?? 0) ? 1e9 : 2.4 * gap(k))] : 0) : null,
        lineI: o.meridian ? (i) => (i % o.meridian === 0 ? [lw * 0.8, o.ms ?? R * 0.6] : 0) : ends && lw ? (i) => (i === 0 || i === n ? [lw, R] : 0) : null,
      });
    }

    /* round tube through points */
    pipe(pts, rad, o = {}) {
      const ns = o.sides ?? 8, n = pts.length, P = []; let up = [0, 1, 0];
      for (let i = 0; i < n; i++) {
        const t = V.norm(V.sub(pts[Math.min(i + 1, n - 1)], pts[Math.max(i - 1, 0)]));
        if (Math.abs(V.dot(t, up)) > 0.95) up = Math.abs(t[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0];
        const s = V.norm(V.cross(t, up)), q = V.cross(s, t); up = q;
        const R = typeof rad === 'function' ? rad(i / (n - 1)) : rad;
        for (let k = 0; k <= ns; k++) { const a = k / ns * UC.TAU; P.push(V.mad(V.mad(pts[i], s, Math.cos(a) * R), q, Math.sin(a) * R)); }
      }
      const R0 = typeof rad === 'function' ? rad(0) : rad;
      this.grid(P, n, ns + 1, { type: T.PIPE, edge: true, closedK: true, smoothK: true, size: o.size ?? Math.max(R0 * 6, 3), ...o, lineI: o.rings ? (i) => (i % o.rings === 0 ? [0.5, R0 * 2.6] : 0) : null });
    }

    /* handrail: a top line, a mid line and posts */
    rail(pts, h = 1.25, step = 2.4, w = 0.55) {
      const up = pts.map((p) => [p[0], p[1] + h, p[2]]);
      this.poly(up, w, 7); this.poly(pts.map((p) => [p[0], p[1] + h * 0.5, p[2]]), w * 0.6, 2.2);
      let carry = 0;
      for (let i = 0; i < pts.length - 1; i++) {
        const a = pts[i], b = pts[i + 1], d = V.dist(a, b);
        for (let s = carry; s < d; s += step) { const p = V.lerp(a, b, s / d); this.line(p, [p[0], p[1] + h * 1.06, p[2]], w * 0.9, h * 1.5, L.POLY); }
        carry = (carry - d) % step; if (carry < 0) carry += step;
      }
    }

    /* The whole city as one table of numbers, ready to be a texture 2048 wide:
       faces first, then strokes, people and leaves, each kind in groups of 64. */
    pack() {
      const K = this.sinks, r = this.r, octave = (s) => clamp(20 - Math.floor(Math.log2(s)), 0, 31), kinds = {}; let texels = 0;
      const words = K.map((k) => [new Uint32Array(k.vb), new Uint32Array(k.lb)]);
      const kind = (name, each, n, room, size, rank) => { const t = grove(n, room, size, rank), rows = t.groups * MANY * each; t.each = each * MANY; t.first = texels; texels += rows; return kinds[name] = t; };

      /* a face has four corners; a triangle says its last one twice */
      let n = 0; for (const k of K) n += k.ni / 3;
      const q = new Uint32Array(n * 4), of = new Uint8Array(n); let room = new Float32Array(n * 6), size = new Float32Array(n), rank = new Uint8Array(n); n = 0;
      K.forEach((k, s) => {
        const ix = k.ix, vf = k.vf;
        for (const p of k.parts) {
          const c = octave(p.z) + (p.c && p.z > 2.5 ? 0 : 32); /* whatever casts a shadow comes before whatever does not */
          for (let i = p.s, e = p.s + p.n; i < e; i += 3) {
            const o = n * 4; q[o] = ix[i]; q[o + 1] = ix[i + 1]; q[o + 2] = q[o + 3] = ix[i + 2]; if (i + 3 < e && ix[i + 3] === q[o] && ix[i + 4] === q[o + 2]) { q[o + 3] = ix[i + 5]; i += 3; }
            for (let x = 0; x < 3; x++) { const A = vf[q[o] * 7 + x], B = vf[q[o + 1] * 7 + x], C = vf[q[o + 2] * 7 + x], D = vf[q[o + 3] * 7 + x]; room[n * 6 + x] = Math.min(A, B, C, D); room[n * 6 + 3 + x] = Math.max(A, B, C, D); }
            of[n] = s; size[n] = p.z; rank[n++] = c;
          }
        }
      });
      const face = kind('face', 8, n, room, size, rank); face.casts = face.start[32];

      n = 0; for (const k of K) n += k.nl;
      room = new Float32Array(n * 6); size = new Float32Array(n); rank = new Uint8Array(n); const from = new Uint32Array(n), lof = new Uint8Array(n); n = 0;
      K.forEach((k, s) => { for (let i = 0; i < k.nl; i++, n++) { for (let x = 0; x < 3; x++) { const A = k.lf[i * 7 + x], B = k.lf[i * 7 + 3 + x]; room[n * 6 + x] = Math.min(A, B); room[n * 6 + 3 + x] = Math.max(A, B); } size[n] = Math.pow(2, (k.l8[i * 28 + 26] - 32) / 16); rank[n] = octave(size[n]); from[n] = i; lof[n] = s; } });
      const line = kind('line', 2, n, room, size, rank);

      const folk = [], green = [], luck = [[], []], roll = () => r() * 255; /* chance values are drawn here, before sorting, so everybody keeps their own */
      for (const k of K) { for (const v of k.people) folk.push(v); for (const v of k.green) green.push(v); for (const [i, m] of [[0, k.people.length / 8], [1, k.green.length / 5]]) for (let j = 0; j < m * 2; j++) luck[i].push(roll()); }
      const spread = (m, each) => { n = m; room = new Float32Array(n * 6); size = new Float32Array(n); rank = new Uint8Array(n); for (let i = 0; i < n; i++) each(i, i * 6); };
      const about = (o, x, y, z, w, lo, hi) => { room[o] = x - w; room[o + 1] = y - lo; room[o + 2] = z - w; room[o + 3] = x + w; room[o + 4] = y + hi; room[o + 5] = z + w; };
      spread(folk.length / 8, (i, o) => { const s = i * 8, w = folk[s + 5] ? folk[s + 6] : 0, u = w * Math.abs(folk[s + 7]); about(o, folk[s], folk[s + 1], folk[s + 2], w + 1, 0.2 + u, 2.6 + u); size[i] = 2.2; });
      const people = kind('people', 2, n, room, size, rank);
      spread(green.length / 5, (i, o) => { const g = i * 5, s = green[g + 3]; about(o, green[g], green[g + 1], green[g + 2], s * 0.56, s * 0.05, s); size[i] = s; rank[i] = octave(s); });
      const bush = kind('green', 2, n, room, size, rank);

      const rows = Math.ceil(texels / 2048), table = new Uint32Array(rows * 2048 * 4), real = new Float32Array(table.buffer), small = new Uint8Array(table.buffer);
      for (let i = 0; i < face.order.length; i++) { const t = face.order[i]; if (t < 0) continue; const v = words[of[t]][0]; for (let c = 0, o = (face.first + i * 8) * 4; c < 4; c++, o += 8) { const s = q[t * 4 + c] * 7; table[o] = v[s]; table[o + 1] = v[s + 1]; table[o + 2] = v[s + 2]; table[o + 3] = v[s + 5]; table[o + 4] = v[s + 3]; table[o + 5] = v[s + 4]; table[o + 6] = v[s + 6]; } }
      for (let i = 0; i < line.order.length; i++) { const t = line.order[i]; if (t < 0) continue; const v = words[lof[t]][1], s = from[t] * 7, o = (line.first + i * 2) * 4; for (let j = 0; j < 7; j++) table[o + j] = v[s + j]; }
      /* the fourth word of the second texel says that somebody is really there */
      for (let i = 0; i < people.order.length; i++) { const t = people.order[i]; if (t < 0) continue; const s = t * 8, o = (people.first + i * 2) * 4; for (let j = 0; j < 3; j++) real[o + j] = folk[s + j]; real[o + 3] = folk[s + 4]; small.set([folk[s + 3], folk[s + 5] * 100, luck[0][t * 2], luck[0][t * 2 + 1]], (o + 4) * 4); real[o + 5] = folk[s + 6]; real[o + 6] = folk[s + 7]; table[o + 7] = 1; }
      for (let i = 0; i < bush.order.length; i++) { const t = bush.order[i]; if (t < 0) continue; const s = t * 5, o = (bush.first + i * 2) * 4; for (let j = 0; j < 4; j++) real[o + j] = green[s + j]; small.set([green[s + 4], luck[1][t * 2], luck[1][t * 2 + 1], 0], (o + 4) * 4); table[o + 7] = 1; }
      for (const k in kinds) { delete kinds[k].order; delete kinds[k].start; }
      return { table, rows, kinds };
    }

    /* one small thing by itself, sorted by feature size, as plain typed arrays */
    finish() {
      return this.sinks.map((k) => {
        const parts = k.parts.sort((a, b) => b.z - a.z), ix = new Uint32Array(k.ni), cuts = [], sizes = [], cast = [];
        let q = 0;
        for (const p of parts) { ix.set(k.ix.subarray(p.s, p.s + p.n), q); q += p.n; cuts.push(q); sizes.push(p.z); if (p.c && p.z > 2.5) cast.push(k.ix.subarray(p.s, p.s + p.n)); }
        const nc = cast.reduce((a, b) => a + b.length, 0), cx = new Uint32Array(nc); let w = 0; for (const c of cast) { cx.set(c, w); w += c.length; }
        const ord = Uint32Array.from({ length: k.nl }, (_, i) => i).sort((a, b) => k.l8[b * 28 + 26] - k.l8[a * 28 + 26]);
        const lo = new Uint8Array(k.nl * 28), src32 = new Uint32Array(k.lb), dst32 = new Uint32Array(lo.buffer), hist = new Uint32Array(257);
        for (let i = 0; i < ord.length; i++) { const a = ord[i] * 7, b = i * 7; for (let j = 0; j < 7; j++) dst32[b + j] = src32[a + j]; hist[k.l8[ord[i] * 28 + 26]]++; }
        const upto = new Uint32Array(257); for (let s = 255; s >= 0; s--) upto[s] = upto[s + 1] + hist[s]; /* lines at least this size */
        const lo3 = [1e9, 1e9, 1e9], hi3 = [-1e9, -1e9, -1e9];
        for (let i = 0; i < k.nv; i++) for (let a = 0; a < 3; a++) { const v = k.vf[i * 7 + a]; if (v < lo3[a]) lo3[a] = v; if (v > hi3[a]) hi3[a] = v; }
        for (let i = 0; i < k.nl; i++) for (let e = 0; e < 6; e += 3) for (let a = 0; a < 3; a++) { const v = k.lf[i * 7 + e + a]; if (v < lo3[a]) lo3[a] = v; if (v > hi3[a]) hi3[a] = v; }
        const np = k.people.length / 6, pb = new ArrayBuffer(np * 20), pf = new Float32Array(pb), p8 = new Uint8Array(pb), r = this.r;
        for (let i = 0; i < np; i++) { const s = i * 6; pf[i * 5] = k.people[s]; pf[i * 5 + 1] = k.people[s + 1]; pf[i * 5 + 2] = k.people[s + 2]; pf[i * 5 + 3] = k.people[s + 4]; const b = i * 20 + 16; p8[b] = k.people[s + 3]; p8[b + 1] = k.people[s + 5] * 100; p8[b + 2] = r() * 255; p8[b + 3] = r() * 255; }
        const ng = k.green.length / 5, gb = new ArrayBuffer(ng * 20), gf = new Float32Array(gb), g8 = new Uint8Array(gb);
        for (let i = 0; i < ng; i++) { const s = i * 5; for (let j = 0; j < 4; j++) gf[i * 5 + j] = k.green[s + j]; g8[i * 20 + 16] = k.green[s + 4]; g8[i * 20 + 17] = r() * 255; g8[i * 20 + 18] = r() * 255; }
        return { nv: k.nv, vb: k.vb.slice(0, k.nv * 28), ix, cuts, sizes, cx, nl: k.nl, lb: lo, upto, np, pb, ng, gb, lo: lo3, hi: hi3 };
      });
    }
  }

  /* Cut a long list of things into groups of 64 that lie close together and are
     about as big as each other, and grow a tree over the groups. Nodes are kept in
     the order you would walk them; `skip` says where to go on when one is passed
     over. `room` holds six numbers a thing: its lowest and highest corner. */
  const MANY = 64;
  function grove(n, room, size, rank) {
    const count = new Uint32Array(257); for (let i = 0; i < n; i++) count[rank[i] + 1]++;
    let groups = 0, top = 0; for (let k = 0; k < 256; k++) { const g = Math.ceil(count[k + 1] / MANY); groups += g; top += g ? 2 * g - 1 : 0; count[k + 1] += count[k]; }
    const a = new Uint32Array(n), at = count.slice(); for (let i = 0; i < n; i++) a[at[rank[i]]++] = i;
    const mid = new Float32Array(n * 3); for (let i = 0; i < n; i++) for (let x = 0; x < 3; x++) mid[i * 3 + x] = (room[i * 6 + x] + room[i * 6 + 3 + x]) / 2;
    const box = new Float32Array(top * 6), big = new Float32Array(top), skip = new Uint32Array(top), leaf = new Int32Array(top).fill(-1), order = new Int32Array(groups * MANY).fill(-1), start = new Uint32Array(257);
    let node = 0, group = 0;
    const part = (s, e, k, x) => { /* put the smallest k - s of them first, measured along x */
      let l = s, r = e - 1; while (l < r) {
        const p = mid[a[(l + r) >> 1] * 3 + x]; let i = l, j = r;
        while (i <= j) { while (mid[a[i] * 3 + x] < p) i++; while (mid[a[j] * 3 + x] > p) j--; if (i <= j) { const t = a[i]; a[i++] = a[j]; a[j--] = t; } }
        if (k <= j) r = j; else if (k >= i) l = i; else return;
      }
    };
    const grow = (s, e) => {
      const me = node++, b = me * 6;
      if (e - s <= MANY) {
        let x0 = 1e9, y0 = 1e9, z0 = 1e9, x1 = -1e9, y1 = -1e9, z1 = -1e9, m = 0;
        for (let i = s; i < e; i++) { const t = a[i], q = t * 6; order[group * MANY + i - s] = t; if (size[t] > m) m = size[t]; if (room[q] < x0) x0 = room[q]; if (room[q + 1] < y0) y0 = room[q + 1]; if (room[q + 2] < z0) z0 = room[q + 2]; if (room[q + 3] > x1) x1 = room[q + 3]; if (room[q + 4] > y1) y1 = room[q + 4]; if (room[q + 5] > z1) z1 = room[q + 5]; }
        box[b] = x0; box[b + 1] = y0; box[b + 2] = z0; box[b + 3] = x1; box[b + 4] = y1; box[b + 5] = z1; big[me] = m; leaf[me] = group++;
      } else {
        let x0 = 1e9, y0 = 1e9, z0 = 1e9, x1 = -1e9, y1 = -1e9, z1 = -1e9; for (let i = s; i < e; i++) { const q = a[i] * 3, x = mid[q], y = mid[q + 1], z = mid[q + 2]; if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y; if (z < z0) z0 = z; if (z > z1) z1 = z; }
        const dx = x1 - x0, dy = y1 - y0, dz = z1 - z0, m = s + Math.round((e - s) / MANY / 2) * MANY; part(s, e, m, dx >= dy && dx >= dz ? 0 : dy >= dz ? 1 : 2);
        const l = node * 6; grow(s, m); const r = node * 6; grow(m, e);
        for (let x = 0; x < 3; x++) { box[b + x] = Math.min(box[l + x], box[r + x]); box[b + 3 + x] = Math.max(box[l + 3 + x], box[r + 3 + x]); } big[me] = Math.max(big[l / 6], big[r / 6]);
      }
      skip[me] = node;
    };
    for (let k = 0; k < 256; k++) { start[k] = node; if (count[k + 1] > count[k]) grow(count[k], count[k + 1]); } start[256] = node;
    return { n: node, groups, box, big, skip, leaf, order, start };
  }

  Object.assign(UC, { Builder, T, L, EDGE, MANY, encSize });
}
