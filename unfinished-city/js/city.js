'use strict';
/* ---------------------------------------------------------------------------
   city.js : the city plan
   A canyon winds through a tile 4096 m on a side that repeats for ever. Its
   walls are megastructures, its floor a river; bridges, rail lines, terraces
   and cables lace the two sides together, and more city stands behind.
--------------------------------------------------------------------------- */
{
  const { rng, clamp, lerp, smooth, mod, pnoise, V, T, L, TAU, Builder } = UC;
  const P = 4096, N = 8;

  /* --- the canyon's course --- */
  const w1 = TAU / P;
  const gx = (z) => 2048 + 175 * Math.sin(w1 * z + 0.6) + 78 * Math.sin(2 * w1 * z + 2.1) + 24 * Math.sin(3 * w1 * z + 4);
  const islands = [[905, 0.34], [2330, -0.36], [3480, 0.3]];
  const wrapd = (a, b) => { let d = mod(a - b, P); return d > P / 2 ? d - P : d; };
  const gw = (z) => { let w = 158 + 30 * Math.sin(2 * w1 * z + 1) + 22 * Math.sin(5 * w1 * z + 2.2); for (const [i] of islands) w += 78 * Math.exp(-((wrapd(z, i) / 250) ** 2)); return w; };
  const dgx = (z) => (gx(z + 2) - gx(z - 2)) / 4;
  /* the clear way the camera cruises along: nothing is built across it */
  const wayY = (z) => 318 + 74 * Math.sin(2 * w1 * z + 0.4) + 38 * Math.sin(5 * w1 * z + 2);
  const wayX = (z) => { let x = gx(z) + 42 * Math.sin(3 * w1 * z + 1.3); for (const [i, k] of islands) x -= Math.sign(k) * 95 * Math.exp(-((wrapd(z, i) / 210) ** 2)); return x; };

  function build(seed = 7) {
    const B = new Builder(P, N, seed), r = rng(seed * 31 + 5);
    const part = (n) => { r.seed(seed * 7919 + n * 104729); B.r.seed(seed * 6007 + n * 15013); }; /* so that changing one part leaves the others alone */
    const pick = (a) => a[Math.floor(r() * a.length)], R = r.range;
    const tracks = [], decks = [], steam = [], K = { P, B, r, R, pick, tracks, steam, gx, gw, dgx, wayX, wayY, islands };

    /* a frame standing on one wall of the canyon, looking across it */
    const wall = (z, side, back = 0, y = 0) => {
      const g = dgx(z), q = Math.hypot(1, g), nx = 1 / q, nz = -g / q, x = gx(z) + side * (gw(z) + back) * q;
      return B.frame(x, y, z, side < 0 ? Math.atan2(nx, nz) : Math.atan2(-nx, -nz));
    };

    /* ---------------- small things ---------------- */
    const someone = (p, dir = r() * TAU, walk = 0.35, reach = 15, climb = 0) => B.person(p, r() < 0.06 ? 7 : Math.floor(r() * 7), dir, r() < walk ? R(0.5, 1.5) : 0, reach, climb);
    /* which way a deck runs at s, how steeply, and how far it goes on */
    const stroll = (D, s) => { const q = D.across(s), e = 4 / D.len, a = D.mid(Math.max(0, s - e)), b = D.mid(Math.min(1, s + e)); return [Math.atan2(-q[2], q[0]), Math.min(s, 1 - s) * D.len - 1, (b[1] - a[1]) / Math.hypot(b[0] - a[0], b[2] - a[2])]; };
    /* people gather along an edge, lean on it, leave gaps */
    const lineUp = (pts, density, inset = 1.2) => {
      for (let i = 0; i < pts.length - 1; i++) {
        const a = pts[i], b = pts[i + 1], d = V.dist(a, b), t = V.norm(V.sub(b, a)), n = [-t[2], 0, t[0]];
        let s = R(0, 3);
        while (s < d) { if (pnoise((a[0] + a[2] + s) * 0.045, a[1] * 0.1, 4096, 3) > 0.62 - density * 0.5) someone(V.mad(V.lerp(a, b, s / d), n, inset * R(0.7, 2.6)), 0, 0); s += R(0.55, 2.1) / (0.5 + density); }
      }
    };
    const scatter = (F, x0, x1, z0, z1, y, n, dir) => { for (let i = 0; i < n; i++) { const c = R(0, 1) < 0.5 ? 1 : 3, x = R(x0, x1), z = R(z0, z1); for (let k = 0; k < c; k++) someone(B.w(F, x + (k ? R(-1.4, 1.4) : 0), y, z + (k ? R(-1.4, 1.4) : 0)), dir ?? r() * TAU, 0.6, Math.min(x - x0, x1 - x, z - z0, z1 - z) + 1); } };
    const hedge = (pts, size = 5, gap = 0.62) => { for (let i = 0; i < pts.length - 1; i++) { const d = V.dist(pts[i], pts[i + 1]); for (let s = 0; s < d; s += size * gap * R(0.7, 1.5)) B.bush(V.lerp(pts[i], pts[i + 1], s / d), size * R(0.65, 1.3), Math.floor(r() * 4)); } };
    const tree = (p, s) => B.bush(p, s, 4 + Math.floor(r() * 4));
    const lamp = (p, h = 7) => { B.line(p, [p[0], p[1] + h, p[2]], 0.75, 9, L.POLY); B.line([p[0], p[1] + h, p[2]], [p[0] + 1.6, p[1] + h + 0.3, p[2]], 0.75, 5, L.POLY); };
    const dangle = (p, len) => { B.line(p, [p[0], p[1] - len, p[2]], R(0.35, 0.75), 7 + len * 0.3, L.CABLE); if (r() < 0.4) B.beam([p[0], p[1] - len - 2.4, p[2]], [p[0], p[1] - len, p[2]], 0.8, 0.8, { tone: 190, cast: false, lw: 0.4 }); };

    /* machinery hung under a deck, or bolted to a wall: boxes of descending size */
    const plant = (F, x, y, z, s, down = true) => {
      const n = r.int(3, 7); let cy = y;
      for (let i = 0; i < n; i++) {
        const w = s * R(0.5, 1.25), h = s * R(0.25, 0.7), d = s * R(0.5, 1.1), cx = x + R(-0.4, 0.4) * s, cz = z + R(-0.3, 0.3) * s, y1 = down ? cy : cy + h, y0 = down ? cy - h : cy;
        const ch = Math.min(h, d) * 0.3;
        if (r() < 0.55) B.extr(B.sub(F, cx, 0, cz), down ? [[-d / 2, y1], [-d / 2, y0 + ch], [-d / 2 + ch, y0], [d / 2 - ch, y0], [d / 2, y0 + ch], [d / 2, y1]] : [[-d / 2, y0], [d / 2, y0], [d / 2, y1 - ch], [d / 2 - ch, y1], [-d / 2 + ch, y1], [-d / 2, y1 - ch]], -w / 2, w / 2, { type: pick([T.LOUVRE, T.PANELS, T.RIBS, T.PLAIN]), tone: 140 + r() * 30, lw: 0.6 });
        else B.box(F, cx - w / 2, cx + w / 2, y0, y1, cz - d / 2, cz + d / 2, { type: pick([T.LOUVRE, T.PANELS, T.WINDOWS]), tone: 140 + r() * 34, lw: 0.6 });
        if (r() < 0.6) cy = down ? y0 : y1;
      }
      return cy;
    };
    const pipes = (F, x, z, y0, y1, n = 3) => { for (let i = 0; i < n; i++) { const q = R(0.7, 1.9), X = x + i * 4.2; const j = r() < 0.4 ? R(5, 16) * r.sign() : 0, ym = lerp(y0, y1, R(0.3, 0.7)); const p = j ? [[X, y0, z], [X, ym, z], [X + j, ym + Math.abs(j), z], [X + j, y1, z]] : [[X, y0, z], [X, (y0 + y1) / 2, z], [X, y1, z]]; B.pipe(p.map((a) => B.w(F, ...a)), q, { sides: 7, tone: 118 }); } };
    const ledge = (F, x0, x1, y, z, out, crowd = 0.4) => {
      B.extr(F, [[z, y - 1.2 - out * 0.35], [z + out * 0.55, y - 1.6], [z + out, y - 1.1], [z + out, y], [z, y]], x0, x1, { type: T.WHITE, slope: T.PLAIN, lw: 0.6, tone: 124 });
      const pts = [B.w(F, x0, y, z), B.w(F, x0, y, z + out - 0.3), B.w(F, x1, y, z + out - 0.3), B.w(F, x1, y, z)]; B.rail(pts, 1.2, 2.2);
      lineUp([pts[1], pts[2]], crowd, F.s >= 0 ? -1.1 : -1.1);
      B.box(F, lerp(x0, x1, 0.42), lerp(x0, x1, 0.42) + 3.4, y, y + 4.2, z - 0.2, z + 0.25, { type: T.DARK, cast: false, lw: 0.5 });
    };
    const sign = (F, x, y, z, s) => { B.open({ type: T.SIGN, seed: Math.floor(r() * 16), cast: false }, s * 1.4); const q = [[x - s / 2, y], [x + s / 2, y], [x + s / 2, y + s], [x - s / 2, y + s]].map((a) => B.w(F, a[0], a[1], z)), n = [F.s, 0, F.c]; const i = B.vx(q[0], 0, 0, n); B.vx(q[1], 1, 0, n); B.vx(q[2], 1, 1, n); B.vx(q[3], 0, 1, n); B.tri(i, i + 1, i + 2); B.tri(i, i + 2, i + 3); B.shut(); };
    const mast = (F, x, y, z, h) => { const a = B.w(F, x, y, z), b = B.w(F, x, y + h, z); B.line(a, b, 0.75, Math.min(60, h), L.POLY); for (let i = 1; i < 5; i++) { const q = y + h * i / 5, s = (1 - i / 6) * h * 0.06; B.line(B.w(F, x - s, q, z), B.w(F, x + s, q, z), 0.5, 9, L.POLY); } };

    Object.assign(K, { someone, stroll, lineUp, scatter, hedge, tree, lamp, dangle, plant, pipes, ledge, sign, mast });

    /* ---------------- walls and towers ---------------- */

    /* a face built up from upright strips of slabs at different depths */
    const strips = (F, w, y0, y1, z, o = {}) => {
      const n = o.n ?? clamp(Math.round(w / 24), 3, 8), cut = [0]; for (let i = 1; i < n; i++) cut.push((i + R(-0.3, 0.3)) / n); cut.push(1);
      for (let i = 0; i < n; i++) {
        const a = -w / 2 + cut[i] * w + 0.8, b = -w / 2 + cut[i + 1] * w - 0.8; let y = y0 + R(-30, 20), deep = pick([2.5, 5, 8, 12]);
        const kind = pick([T.PANELS, T.PANELS, T.RIBS, T.SHARDS, T.WINDOWS, T.FLOORS]), cast = o.cast;
        while (y < y1 - 20) {
          const h = Math.min(R(50, 230) * (o.k ?? 1), y1 - y + R(-14, 14)); if (h < 16) break;
          const d = deep * R(0.6, 1.3), c = Math.min(d * R(0.8, 2.6), h * 0.3), c2 = Math.min(d * R(0.3, 1.6), h * 0.3);
          B.extr(F, [[z, y], [z + d, y + c], [z + d, y + h - c2], [z, y + h]], a, b, { type: r() < 0.75 ? kind : pick([T.PANELS, T.PLAIN, T.LOUVRE]), tone: 122 + R(-10, 16), lw: 0.62, cast });
          if (r() < 0.22) sign(F, (a + b) / 2, y + h * R(0.4, 0.75), z + d + 0.15, Math.min((b - a) * 0.6, R(7, 16)));
          if (r() < 0.3 && b - a > 8) B.box(F, a + (b - a) * 0.2, a + (b - a) * R(0.4, 0.8), y + h * 0.2, y + h * R(0.45, 0.8), z + d, z + d + R(0.8, 2.2), { type: pick([T.LOUVRE, T.RIBS, T.PANELS]), tone: 140, lw: 0.5 });
          y += h + (r() < 0.6 ? R(3, 9) : R(12, 34)); if (r() < 0.3) deep = pick([2.5, 5, 8, 12]);
        }
      }
    };
    const collar = (F, w, dep, y, out, h) => {
      B.extr(F, [[-dep * 0.3, y - out * 0.9], [0, y - out * 0.9], [out, y], [out, y + h], [-dep * 0.3, y + h]], -w / 2 - out * 0.6, w / 2 + out * 0.6, { type: pick([T.PANELS, T.WINDOWS, T.WHITE, T.RIBS]), slope: T.UNDER, lw: 0.75, ls: 120 });
      const a = B.w(F, -w / 2 - out * 0.5, y + h, out - 0.5), b = B.w(F, w / 2 + out * 0.5, y + h, out - 0.5); B.rail([a, b]); lineUp([a, b], 0.35, F.s > 0 ? -1.4 : -1.4);
    };

    const arch = {
      /* a sheer slab with cut corners and a slanted top */
      monolith(F, w, dep, H) {
        const a = w / 2, c1 = R(0.06, 0.32) * w, c2 = R(0.06, 0.32) * w, d1 = R(0.1, 0.45) * dep, d2 = R(0.1, 0.45) * dep, k = R(-0.5, 0.5), m = R(-0.35, 0.5), q = R(0.86, 1);
        const poly = [[-a, -dep], [-a, -d1], [-a + c1, 0], [a - c2, 0], [a, -d2], [a, -dep]], top = poly.map((p) => [p[0] * q, lerp(p[1], -dep * 0.55, 1 - q)]);
        B.prism(F, poly, -40, (x, z) => H + k * x + m * z, { top, type: T.SHARDS, tone: 116, lw: 0.85, ls: 400 });
        const mid = (c1 - c2) / 2, n = r.int(1, 3);
        for (let i = 0; i < n; i++) { const x = mid + R(-0.22, 0.22) * w, s = R(3, 8), y = R(0.15, 0.45) * H, h = R(0.2, 0.4) * H, lean = (y + h) / H * (1 - q) * dep * 0.45; B.box(F, x, x + s, y, y + h, -8 - lean, 0.7 - y / H * (1 - q) * dep * 0.45, { type: T.LOUVRE, tone: 170, lw: 0.6 }); }
        for (let i = 0; i < 2; i++) if (r() < 0.7) ledge(F, mid + R(-0.3, 0) * w, mid + R(0.02, 0.28) * w, R(120, Math.min(H - 60, 560)), -R(2, 6), R(9, 15));
        if (r() < 0.5) sign(F, mid + R(-0.2, 0.2) * w, R(200, 420), 0.3, R(16, 34));
        if (r() < 0.6) B.box(F, -a * 0.5, a * 0.35, H * 0.9, H + R(30, 110), -dep * 0.85, -dep * 0.35, { type: T.FLOORS, tone: 120, lw: 0.7 });
      },
      kitbash(F, w, dep, H) {
        B.box(F, -w / 2 + 5, w / 2 - 5, -40, H, -dep, -9, { type: T.PANELS, tone: 138, lw: 0.7, ls: 300 });
        strips(F, w, -10, H, -9);
        for (const s of [1, -1]) strips(B.sub(F, s * (w / 2 - 5), 0, -dep / 2, s * Math.PI / 2), dep * 0.85, 60, H, 0, { n: 3, cast: false });
        let y = R(130, 240); while (y < H - 60) { collar(F, w, dep, y, R(8, 18), R(7, 16)); y += R(140, 330); }
        if (r() < 0.75) { const h = R(40, 110), o = R(14, 30); B.extr(F, [[-dep, H - 6], [0, H - 6], [o, H + o], [o, H + h - 10], [o - 10, H + h], [-dep, H + h]], -w * 0.4, w * 0.4, { type: T.PANELS, slope: T.UNDER, tone: 130, lw: 0.8, ls: 200 }); }
        mast(F, R(-0.2, 0.2) * w, H + 30, -dep * 0.4, R(40, 120));
        pipes(F, R(-0.4, 0.3) * w, 5, 60, R(200, 420), r.int(2, 4));
      },
      /* a fluted drum with ring terraces */
      drum(F, w, dep, H) {
        const Q = w * 0.46, G = B.sub(F, 0, 0, -Q * 0.55); B.box(F, -w / 2, w / 2, -40, H * R(0.55, 0.8), -dep, -Q * 0.6, { type: T.PANELS, tone: 126, lw: 0.7 });
        const pr = [[Q * 1.06, -40]]; let y = 60; while (y < H - 50) { const h = R(70, 190); pr.push([Q, y], [Q, Math.min(H, y + h)], [Q * 1.05, Math.min(H, y + h) + 3], [Q * 1.05, Math.min(H, y + h) + 13]); y += h + 16; } pr.push([Q * 0.97, H], [Q * 0.8, H + 16], [0, H + 20]);
        B.lathe(G, pr, 0, TAU, 40, { type: T.RIBS, tone: 122, lw: 0.6, ls: 60 });
        y = R(120, 220); while (y < H - 80) {
          const q = Q * R(1.16, 1.5); B.lathe(G, [[Q * 0.9, y], [q - 0.9, y], [q - 0.9, y + 1.1], [q, y + 1.1], [q, y - 2], [q * 0.93, y - 5], [Q * 0.98, y - (q - Q) * 0.9 - 6]], -2.4, 2.4, 44, { types: [T.DECK, T.WHITE, T.WHITE, T.WHITE, T.PLAIN, T.HULL], lw: 0.75, ls: 60, lead: 3 });
          const e = []; for (let i = 0; i <= 26; i++) { const a = -2.3 + 4.6 * i / 26; e.push(B.w(G, Math.sin(a) * (q - 1), y, Math.cos(a) * (q - 1))); } B.rail(e, 1.2, 2.4); lineUp(e, 0.55, F.s > 0 ? -1 : -1); if (r() < 0.4) hedge(e, 3.4, 0.9);
          y += R(80, 230);
        }
      },
      /* a long bowed face of deep concrete cells */
      waffle(F, w, dep, H) {
        const n = 16, bow = R(10, 34) * r.sign(), f = (t) => -Math.abs(bow) * (bow > 0 ? (2 * t - 1) ** 2 : 1 - (2 * t - 1) ** 2), h0 = R(46, 90);
        const face = (y0, y1, out, o) => { const p = [], q = [], u = []; for (let i = 0; i <= n; i++) { const t = i / n, x = -w / 2 + w * t; p.push(B.w(F, x, y0, f(t) + out), B.w(F, x, y1, f(t) + out)); q.push(B.w(F, x, y1, f(t) + out), B.w(F, x, y1, -dep)); u.push(B.w(F, x, y0, f(t) + out), B.w(F, x, y0, -dep)); }
          B.grid(p, n + 1, 2, { ...o, v0: y0, lineK: () => [0.8, 200], lineI: (i) => (i === 0 || i === n ? [0.8, 200, L.CORNER] : 0) }); B.grid(q, n + 1, 2, { type: T.ROOF }); B.grid(u, n + 1, 2, { type: T.UNDER, tone: 140 }); };
        face(h0, H, 0, { type: T.WAFFLE, tone: 120 }); face(H, H + 12, 3, { type: T.WHITE, tone: 124 }); face(-40, h0, -18, { type: T.PANELS, tone: 146 });
        for (const s of [-1, 1]) B.box(F, s > 0 ? w / 2 - 6 : -w / 2 - 5, s > 0 ? w / 2 + 5 : -w / 2 + 6, -40, H + 18, -dep, Math.max(f(0), f(0)) + 5, { type: T.SHARDS, tone: 120, lw: 0.75, ls: 200 });
        const e = []; for (let i = 0; i <= n; i++) e.push(B.w(F, -w / 2 + w * i / n, H + 12, f(i / n) + 1.4)); hedge(e, 5); B.rail(e);
        for (let x = -w / 2 + 14; x < w / 2; x += 17) B.beam(B.w(F, x, -30, -8), B.w(F, x, h0, -5), 4, 4, { tone: 130, lw: 0.55 });
        for (let i = 0; i < 3; i++) B.box(F, R(-0.4, 0.2) * w, R(0.25, 0.4) * w, H, H + R(24, 70), -dep * 0.9, -dep * R(0.4, 0.6), { type: T.FLOORS, lw: 0.6 });
      },
      /* leaning fins with dark bays between, like the flank of a cathedral */
      buttress(F, w, dep, H) {
        const n = Math.max(3, Math.round(w / R(24, 36))), s = w / n, t = R(6, 10), out = R(14, 30);
        B.box(F, -w / 2, w / 2, -40, H - 8, -dep, -out * 0.7, { type: pick([T.WINDOWS, T.LOUVRE, T.FLOORS, T.PANELS]), tone: 146, lw: 0.6 });
        for (let i = 0; i <= n; i++) { const x = -w / 2 + i * s; B.extr(F, [[-out * 0.8, -40], [out * 0.6, -40], [out * 0.45, H * 0.42], [out * 0.1, H * 0.8], [-out * 0.35, H + 6], [-out * 0.8, H + 6]], x - t / 2, x + t / 2, { type: T.SHARDS, ends: T.PANELS, tone: 116, lw: 0.75, ls: 160 }); }
        let y = R(80, 130); while (y < H - 30) { const h = R(5, 10); B.box(F, -w / 2, w / 2, y, y + h, -out * 0.75, -out * Math.min(R(0.1, 0.35), 0.2 + 1 / out), { type: T.WHITE, tone: 126, lw: 0.55 }); if (r() < 0.6) { const a = B.w(F, -w / 2, y + h, -out * 0.2), b = B.w(F, w / 2, y + h, -out * 0.2); lineUp([a, b], 0.35, -1.6); } y += R(48, 104); }
        B.box(F, -w / 2 - 6, w / 2 + 6, H, H + R(14, 26), -dep, out * 0.35, { type: T.PANELS, base: T.UNDER, tone: 124, lw: 0.8, ls: 200 });
        for (let i = 0; i < n; i++) if (r() < 0.35) pipes(F, -w / 2 + (i + 0.4) * s, -out * 0.45, 20, R(140, H * 0.8), r.int(1, 3));
      },
      /* stepped gardens */
      terraces(F, w, dep, H) {
        const n = r.int(5, 8), st = dep * 0.62 / n; let y0 = -40;
        for (let i = 0; i < n; i++) {
          const y1 = H * Math.pow((i + 1) / n, 0.9), a = w / 2 - i * w * 0.024, z = -i * st;
          B.box(F, -a, a, y0, y1, -dep, z, { type: pick([T.FLOORS, T.WINDOWS, T.PANELS, T.SHARDS]), cap: T.DECK, tone: 120, lw: 0.75, ls: 200 });
          B.box(F, -a - 1, a + 1, y1, y1 + 1.6, z - 1.8, z + 1, { type: T.WHITE, cap: T.WHITE, lw: 0.65, ls: 100 });
          const p = B.w(F, -a, y1 + 1, z - 1.2), q = B.w(F, a, y1 + 1, z - 1.2); hedge([p, q], R(4, 7)); scatter(F, -a, a, z - st * 0.8, z - 4, y1, 8);
          for (let k = 0; k < 4; k++) if (r() < 0.7) tree(B.w(F, R(-a, a), y1, z - st * R(0.35, 0.8)), R(8, 15));
          y0 = y1;
        }
        B.box(F, -w * 0.2, w * 0.24, y0, y0 + R(60, 200), -dep, -dep * 0.66, { type: T.RIBS, lw: 0.7 });
      },
      /* two columns carrying a head */
      twins(F, w, dep, H) {
        B.box(F, -w / 2, w / 2, -40, H * R(0.8, 1.05), -dep, -46, { type: pick([T.SHARDS, T.PANELS]), tone: 126, lw: 0.8, ls: 260 });
        const q = R(9, 13), X = w * 0.2 + 4, hy = clamp(H * R(0.42, 0.62), 240, 620), Z = -16;
        for (const s of [-1, 1]) { const G = B.sub(F, s * X, 0, Z), pr = [[q * 1.5, -40], [q * 1.5, 30], [q, 40]]; let y = 90; while (y < hy - 60) { pr.push([q, y], [q * 1.12, y + 1.5], [q * 1.12, y + 5], [q, y + 6.5]); y += R(40, 110); } pr.push([q, hy - 34], [q * 1.7, hy - 8]); B.lathe(G, pr, 0, TAU, 24, { type: T.RIBS, tone: 118, lw: 0.6, ls: 26 }); }
        const S = [], m = 14, rx = w * 0.42, rz = 30; for (let i = 0; i <= m * 2; i++) { const a = i / (m * 2) * TAU, c = Math.cos(a), s = Math.sin(a), e = 0.62; S.push([Math.sign(c) * Math.pow(Math.abs(c), e) * rx, Z - 4 + Math.sign(s) * Math.pow(Math.abs(s), e) * rz]); }
        const ring = [[1, 0], [1, 1.3], [1.03, 1.3], [1.03, -4], [0.9, -9], [0.6, -20]], g = []; for (const p of S) for (const k of [[0, 0], ...ring]) g.push(B.w(F, p[0] * k[0], hy + k[1], (p[1] - Z + 4) * k[0] + Z - 4));
        B.grid(g, S.length, ring.length + 1, { closedI: true, types: [T.DECK, T.WHITE, T.WHITE, T.WHITE, T.PLAIN, T.HULL], edge: true, lineK: (k) => (k === 3 ? [0.9, 120] : k === 4 ? [0.7, 40] : k === 1 || k === 2 ? [0.4, 5] : k > 4 ? [0.5, 24] : 0) });
        const e = S.map((p) => B.w(F, p[0] * 0.98, hy, (p[1] - Z + 4) * 0.98 + Z - 4)); B.rail(e); lineUp(e, 0.8, F.s > 0 ? 1 : 1); scatter(F, -rx * 0.8, rx * 0.8, Z - 20, Z + 14, hy, 26);
        for (let y = R(110, 160); y < hy - 60; y += R(70, 120)) ledge(F, -X, X, y, Z - 4, R(10, 16), 0.5);
      },
      /* slim shaft, heavy head */
      cantilever(F, w, dep, H) {
        const s = w * R(0.3, 0.38), h0 = H * R(0.42, 0.6), o = R(22, 52);
        B.box(F, -s, s, -40, h0 + 10, -dep, -6, { type: T.PANELS, tone: 130, lw: 0.8, ls: 260 }); strips(F, s * 2, 0, h0, -6, { n: 4 });
        B.extr(F, [[-dep, h0 - 24], [-10, h0 - 24], [o, h0 + o * 0.8], [o, H - 16], [o - 16, H], [-dep, H]], -w / 2, w / 2, { type: T.PANELS, slope: T.UNDER, ends: T.PANELS, tone: 124, lw: 0.9, ls: 400 });
        strips(B.sub(F, 0, 0, 0), w * 0.96, h0 + o * 0.8 + 8, H - 22, o, { k: 0.8 });
        for (let i = 0; i < 9; i++) { const x = R(-0.45, 0.45) * w, t = R(0.1, 0.9); dangle(B.w(F, x, h0 - 24 + (o * 0.8 + 24) * t, -10 + (o + 10) * t), R(8, 60)); }
        for (let i = 0; i < 2; i++) plant(F, R(-0.3, 0.3) * w, h0 - 20, R(-18, 4), R(10, 18));
        for (const k of [-1, 1]) B.extr(B.sub(F, k * s * 0.7, 0, 0), [[-8, h0 - 120], [-2, h0 - 120], [o * 0.7, h0 + o * 0.5], [-8, h0 + o * 0.5]], -2.4, 2.4, { type: T.PLAIN, tone: 122, lw: 0.65 });
        mast(F, 0, H, -dep * 0.3, R(50, 140)); collar(F, w, dep, H - 40, o + 6, 5);
      },
    };

    /* a few shafts, bays and roof boxes give a distant tower its scale */
    const dress = (F, a, b, y0, H, o, n = r.int(2, 5)) => {
      for (let i = 0; i < n; i++) {
        const s = r.int(0, 3), hw = s % 2 ? b : a, hd = s % 2 ? a : b, G = B.sub(F, 0, 0, 0, s * Math.PI / 2), x = R(-0.8, 0.4) * hw, w = R(0.14, 0.6) * hw, y = lerp(y0, H, R(0, 0.55)), t = lerp(y, H, R(0.25, 1));
        B.box(G, x, Math.min(x + w, hw * 0.96), y, t, hd - 2, hd + R(2, 10), { ...o, type: pick([T.LOUVRE, T.PANELS, T.WINDOWS, T.RIBS, T.FLOORS, T.WAFFLE]), tone: 118 + r() * 30, lw: 0.55, ls: 160 });
      }
      for (let i = r.int(1, 3); i--;) { const x = R(-0.7, 0.3) * a, z = R(-0.7, 0.3) * b; B.box(F, x, x + R(0.2, 0.6) * a, H - 4, H + R(6, 34), z, z + R(0.2, 0.6) * b, { ...o, type: pick([T.LOUVRE, T.PANELS, T.WINDOWS]), tone: 134, lw: 0.55 }); }
    };

    /* towers standing further back: big shapes, few marks */
    const backTower = (x, z, w, d, H, yaw, y0 = 40) => {
      B.at(x, z); const F = B.frame(x, 0, z, yaw), k = r(), a = w / 2, b = d / 2;
      const type = () => pick([T.SHARDS, T.SHARDS, T.PANELS, T.RIBS, T.FLOORS, T.WINDOWS]), o = { cast: false, tone: 114 + r() * 22, lw: 0.7 };
      if (k < 0.3) { const c = R(0.1, 0.34); B.prism(F, [[-a, -b], [a * (1 - c), -b], [a, -b * (1 - c)], [a, b], [-a * (1 - c), b], [-a, b * (1 - c)]], y0, (X, Z) => H + X * 0.35 - Z * 0.2, { ...o, type: type(), ls: 500 }); if (r() < 0.5) B.box(F, -a * 0.4, a * 0.4, H * 0.95, H * 1.14, -b * 0.5, b * 0.4, { ...o, type: type() }); dress(F, a, b, y0, H * 0.96, o); }
      else if (k < 0.62) { let y = y0, s = 1; const n = r.int(2, 4); for (let i = 0; i < n; i++) { const t = i === n - 1 ? H : lerp(y, H, R(0.35, 0.65)); B.box(F, -a * s, a * s, y, t, -b * s, b * s, { ...o, type: type(), ls: 400 }); if (r() < 0.5) B.box(F, -a * s - 5, a * s + 5, t - 9, t, -b * s - 5, b * s + 5, { ...o, type: T.WHITE, base: T.UNDER, ls: 90 }); dress(F, a * s, b * s, y, t, o, r.int(1, 3)); y = t; s *= R(0.62, 0.9); } mast(F, 0, H, 0, R(30, 160)); }
      else if (k < 0.8) { B.lathe(F, [[a, y0], [a * 0.96, H * 0.5], [a * 1.05, H * 0.5 + 4], [a * 1.05, H * 0.5 + 16], [a * 0.9, H * 0.5 + 20], [a * 0.84, H], [a * 0.6, H + 14], [0, H + 16]], 0, TAU, 20, { ...o, type: pick([T.RIBS, T.PANELS]), ls: 200 }); }
      else { const h0 = H * R(0.5, 0.7); B.box(F, -a * 0.6, a * 0.6, y0, h0, -b * 0.6, b * 0.6, { ...o, type: type(), ls: 400 }); B.prism(F, [[-a * 0.6, -b * 0.6], [a * 0.6, -b * 0.6], [a * 0.6, b * 0.6], [-a * 0.6, b * 0.6]], h0, h0 + 34, { ...o, top: [[-a, -b], [a, -b], [a, b], [-a, b]], type: T.UNDER, ls: 200 }); B.box(F, -a, a, h0 + 34, H, -b, b, { ...o, type: type(), ls: 400 }); dress(F, a, b, h0 + 34, H, o); }
      if (H > 500 && r() < 0.5) { const y = R(0.3, 0.7) * H; B.box(F, -a - 7, a + 7, y, y + R(8, 22), -b - 7, b + 7, { ...o, type: pick([T.WHITE, T.WINDOWS]), base: T.UNDER, ls: 80 }); }
    };

    /* both walls of the canyon, block after block */
    const blocks = [[], []], names = Object.keys(arch); part(1);
    [-1, 1].forEach((side, si) => {
      let z = 0, last = '', tall = false;
      while (z < P - 1) {
        let w = R(92, 215); if (P - z - w < 90) w = P - z;
        const st = UC.stairs, special = side === st.side && z === st.z; if (special) w = st.w; else if (side === st.side && z < st.z && z + w > st.z - 70) w = st.z - z;
        const zc = z + w / 2; tall = !tall || r() < 0.28 || UC.needTall.some((q) => Math.abs(wrapd(zc, q[0])) < q[1] + w / 2);
        if (special) { const F = wall(zc, side, 4); B.at(F.o[0], F.o[2]); UC.stairBlock(K, F, w, 470); blocks[si].push({ z0: z, z1: z + w, zc, H: 300, F, w, dep: 200, name: 'stairs', side, back: 4 }); z += w; tall = false; continue; }
        const H = tall ? R(560, 1180) : R(270, 470); let name; do name = pick(tall ? names.filter((n) => n !== 'terraces') : ['waffle', 'terraces', 'buttress', 'waffle', 'monolith', 'kitbash', 'drum']); while (name === last); last = name;
        const back = tall ? R(-6, 16) : R(6, 40), dep = R(110, 170), F = wall(zc, side, back);
        B.at(F.o[0], F.o[2]); B.faceYaw = F.yaw; arch[name](F, w * 0.985, dep, H); B.faceYaw = null;
        blocks[si].push({ z0: z, z1: z + w, zc, H, F, w, dep, name, side, back }); z += w;
        /* a second rank rises behind */
        const G = B.sub(F, R(-0.2, 0.2) * w, 0, -dep - R(70, 110)); backTower(G.o[0], G.o[2], R(80, 130), R(80, 130), H < 480 ? R(620, 1300) : R(300, 900), F.yaw + R(-0.1, 0.1));
      }
    });
    const blockAt = (z, si) => blocks[si].find((b) => mod(z, P) >= b.z0 && mod(z, P) < b.z1) || blocks[si][0];

    /* the rest of the city, in districts that swell and thin out */
    const step = 186, nn = Math.round(P / step), cell = P / nn; part(2);
    for (let i = 0; i < nn; i++) for (let j = 0; j < nn; j++) {
      const x = (i + 0.5 + R(-0.2, 0.2)) * cell, z = (j + 0.5 + R(-0.2, 0.2)) * cell, off = Math.abs(wrapd(x, gx(z))) - gw(z) * Math.hypot(1, dgx(z));
      if (off < 330) continue;
      const den = pnoise(x / 512, z / 512, 8, 5), H = 220 + 1150 * Math.pow(den, 1.6) * R(0.5, 1.25) + (r() < 0.05 ? 700 : 0), yaw = Math.round(r() * 3) * Math.PI / 2 + (pnoise(x / 1024, z / 1024, 4, 9) - 0.5) * 0.8;
      backTower(x, z, R(62, 128), R(62, 128), H, yaw, 60);
      if (r() < 0.8) { const f = B.frame(x, 0, z, yaw); for (let k = 0; k < 3; k++) { const a = R(-90, 60), b = R(-90, 60); B.box(f, a, a + R(24, 58), 60, R(130, 250), b, b + R(24, 58), { type: pick([T.WINDOWS, T.PANELS, T.FLOORS]), cast: false, lw: 0.5 }); } }
      if (r() < 0.5) { const y = R(200, 520), f = B.frame(x, y, z, r() < 0.5 ? 0 : Math.PI / 2); B.box(f, 0, cell, 0, R(6, 12), -7, 7, { type: T.WHITE, base: T.UNDER, cast: false, lw: 0.6, ls: 60 }); B.box(f, 0, cell, -9, 0, -5, 5, { type: T.WINDOWS, base: T.UNDER, cast: false, lw: 0.5 }); }
    }

    /* ---------------- decks ---------------- */

    /* sweep a road section between two points; sec(s) gives [across, up] */
    const sweep = (A, Bp, n, sec, o) => {
      const d = V.sub(Bp, A), len = Math.hypot(d[0], d[2]), t = [d[0] / len, 0, d[2] / len], nrm = [t[2], 0, -t[0]], pts = []; let nk = 0;
      const mid = (s) => { const p = V.lerp(A, Bp, s), b = o.bow ? o.bow(s) : 0, y = o.arc ? o.arc(s) : 0; return [p[0] + nrm[0] * b, p[1] + y, p[2] + nrm[2] * b]; };
      const across = (s) => { if (!o.bow) return nrm; const a = mid(Math.max(0, s - 0.01)), b = mid(Math.min(1, s + 0.01)), q = V.norm([b[0] - a[0], 0, b[2] - a[2]]); return [q[2], 0, -q[0]]; };
      for (let i = 0; i <= n; i++) { const s = i / n, c = mid(s), q = across(s), S = sec(s); nk = S.length; for (const p of S) pts.push([c[0] + q[0] * p[0], c[1] + p[1], c[2] + q[2] * p[0]]); }
      B.grid(pts, n + 1, nk, { smoothI: true, ...o });
      return { mid, across, len, at: (s, a, y = 0) => { const c = mid(s), q = across(s); return [c[0] + q[0] * a, c[1] + y, c[2] + q[2] * a]; }, edge: (a, y, m = n) => Array.from({ length: m + 1 }, (_, i) => { const s = i / m, c = mid(s), q = across(s); return [c[0] + q[0] * a, c[1] + y, c[2] + q[2] * a]; }) };
    };
    /* the classic section: white parapets, a shadowed belly of depth d(s) */
    const road = (hw, d, belly = 0.5) => (s) => { const D = d(s); return [[-hw + 0.9, 0], [-hw + 0.9, 1.1], [-hw, 1.1], [-hw, -1.7], [-hw * 0.74, -1.7 - (D - 1.7) * 0.72], [-hw * belly, -D], [hw * belly, -D], [hw * 0.74, -1.7 - (D - 1.7) * 0.72], [hw, -1.7], [hw, 1.1], [hw - 0.9, 1.1], [hw - 0.9, 0], [-hw + 0.9, 0]]; };
    /* closes a road where it ends in mid-air; done last, so that nobody else's luck changes */
    const seals = [], seal = (D, s, hw, d) => seals.push(() => { const p = D.at(s, 0), q = D.across(s), k = -1.7 - (d - 1.7) * 0.72; B.at(p[0], p[2]); B.extr(B.frame(...p, Math.atan2(q[0], q[2])), [[-hw, 0], [-hw, -1.7], [-hw * 0.74, k], [-hw / 2, -d], [hw / 2, -d], [hw * 0.74, k], [hw, -1.7], [hw, 0]], -0.3, 0.3, { type: T.WHITE, slope: T.PLAIN, ends: T.WHITE, lw: 0.75 }); });
    const roadTypes = [T.WHITE, T.WHITE, T.WHITE, T.HULL, T.HULL, T.UNDER, T.HULL, T.HULL, T.WHITE, T.WHITE, T.WHITE, T.DECK];
    const roadLines = (k) => ({ 2: [0.9, 140], 9: [0.9, 140], 3: [0.75, 70], 8: [0.75, 70], 1: [0.4, 4], 10: [0.4, 4], 0: [0.35, 4], 11: [0.35, 4], 5: [0.65, 40], 6: [0.65, 40], 4: [0.45, 24], 7: [0.45, 24] }[k] || 0);

    /* life along a deck */
    const furnish = (D, hw, o = {}) => {
      const { crowd = 0.5, green = 0, lamps = true, junk = 0.6 } = o;
      for (const s of [-1, 1]) { const e = D.edge(s * (hw - 0.45), 0, 40); B.rail(e.map((p) => [p[0], p[1] + 0.9, p[2]]), 0.7, 2.6, 0.5); lineUp(e, crowd, s * 1.1); if (green && r() < green) hedge(D.edge(s * (hw - 1.6), 0.4, 24), R(3, 5.4)); }
      for (let i = 0; i < D.len * hw * 0.011 * crowd * 2; i++) { const s = R(0.03, 0.97), p = D.at(s, R(-0.8, 0.8) * hw), [dir, reach, climb] = stroll(D, s); for (let k = r.int(1, 3); k--;) { const at = [p[0] + R(-1, 1), p[1], p[2] + R(-1, 1)], back = r() < 0.5; someone(at, dir + (back ? Math.PI : 0), 0.7, reach, back ? -climb : climb); } }
      if (lamps) for (let s = 0.06; s < 0.96; s += 26 / D.len) lamp(D.at(s, (hw - 1.4) * (Math.round(s * 100) % 2 ? 1 : -1)));
      const dn = Math.round(D.len / 46 * junk * 3); for (let i = 0; i < dn; i++) dangle(D.at(R(0.05, 0.95), r.sign() * hw * R(0.4, 0.96), -2.5), R(3, 26));
      for (let i = 0; i < 2; i++) if (r() < junk) { const s = R(0.12, 0.88), p = D.at(s, R(-0.3, 0.3) * hw, 0), q = D.across(s); plant(B.frame(p[0], p[1], p[2], Math.atan2(q[0], q[2])), 0, -(o.depth ? o.depth(s) : 4) + 1, 0, R(6, 12)); }
    };
    const ends = (z, y, skew = 0) => { const a = z - skew / 2, b = z + skew / 2; const p = (q, s) => { const F = wall(q, s, blockAt(q, s < 0 ? 0 : 1).back + 14); return [F.o[0], y, F.o[2]]; }; return [p(a, -1), p(b, 1)]; };
    const portal = (p, dir, w, h) => { const F = B.frame(p[0], p[1], p[2], dir); B.box(F, -w / 2 - 4, w / 2 + 4, -10, h + 6, -20, 4, { type: T.PANELS, tone: 122, lw: 0.75, ls: 90 }); B.box(F, -w / 2, w / 2, 0, h, 3.6, 4.4, { type: T.DARK, lw: 0.6, cast: false }); };

    const bridges = {
      haunch(z, y) { const [a, b] = ends(z, y, R(-40, 40)), hw = R(11, 17), e = R(24, 46), d = (s) => 4.2 + e * Math.pow(Math.abs(2 * s - 1), 2.6); B.at(gx(z), z); const D = sweep(a, b, 34, road(hw, d, R(0.35, 0.7)), { types: roadTypes, lineK: roadLines, size: 90 }); furnish(D, hw, { crowd: R(0.3, 0.8), green: 0.6, depth: d }); return D; },
      thin(z, y) { const [a, b] = ends(z, y, R(-90, 90)), hw = R(3.4, 6), d = (s) => 2.6 + 9 * Math.pow(Math.abs(2 * s - 1), 5); B.at(gx(z), z); const c = R(2, 9), D = sweep(a, b, 26, road(hw, d, 0.6), { types: roadTypes, lineK: roadLines, arc: (s) => c * 4 * s * (1 - s), size: 46 }); furnish(D, hw, { crowd: R(0.2, 0.5), lamps: false, junk: 0.35, depth: d });
        if (r() < 0.6) for (const s of [0.18, 0.34, 0.66, 0.82]) for (const q of [-1, 1]) { const p = D.at(s, q * hw, 1), e = s < 0.5 ? a : b; B.line(p, [e[0], e[1] + 120, e[2]], 0.5, 22, L.CABLE); } return D; },
      twin(z, y) { const [a, b] = ends(z, y, R(-60, 60)), hw = R(8, 11), g = R(14, 18), d = (s) => 3.4 + 12 * Math.pow(Math.abs(2 * s - 1), 6); B.at(gx(z), z); const lo = (p) => [p[0], p[1] - g, p[2]];
        const U = sweep(a, b, 22, road(hw, () => 3.6, 0.8), { types: roadTypes, lineK: roadLines, size: 80 }), D = sweep(lo(a), lo(b), 22, road(hw, d, 0.8), { types: roadTypes, lineK: roadLines, size: 80 });
        const n = Math.round(U.len / 27); for (let i = 1; i < n; i++) for (const s of [-1, 1]) { const c = U.at(i / n, s * hw * 0.62, 0), P2 = []; const q = U.across(0.5), t = [-q[2], 0, q[0]]; for (let k = 0; k <= 6; k++) { const v = k / 6, w = 1.5 + 2.6 * Math.pow(Math.abs(2 * v - 1), 2.4), Y = y - g + v * (g - 3.6); for (const m of [[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]]) P2.push([c[0] + t[0] * m[0] * w + q[0] * m[1] * 1.4, Y, c[2] + t[2] * m[0] * w + q[2] * m[1] * 1.4]); } B.grid(P2, 7, 5, { closedK: true, type: T.PLAIN, tone: 126, swap: true, lineK: () => [0.6, 14] }); }
        furnish(U, hw, { crowd: 0.3, junk: 0 }); furnish(D, hw, { crowd: 0.55, lamps: false, depth: d }); return U; },
      truss(z, y) { const [a, b] = ends(z, y, R(-50, 50)), hw = R(5, 8), h = R(9, 14); B.at(gx(z), z); const D = sweep(a, b, 12, road(hw, () => 2.2, 0.8), { types: roadTypes, lineK: roadLines, size: 60 }), n = Math.round(D.len / 15);
        for (const s of [-1, 1]) for (let i = 0; i < n; i++) { const p = D.at(i / n, s * hw, -2), q = D.at((i + 1) / n, s * hw, -2), p2 = D.at(i / n, s * hw * 0.8, -h), q2 = D.at((i + 1) / n, s * hw * 0.8, -h); B.beam(p2, q2, 1.1, 1.1, { lw: 0.55 }); B.beam(i % 2 ? p : p2, i % 2 ? q2 : q, 0.8, 0.8, { lw: 0.5 }); B.beam(p, p2, 0.7, 0.7, { lw: 0.45 }); }
        furnish(D, hw, { crowd: 0.45, junk: 0.4, depth: () => 3 }); return D; },
      arch(z, y) { const [a, b] = ends(z, y), hw = R(7, 11), rise = R(60, 100); B.at(gx(z), z); const D = sweep(a, b, 16, road(hw, () => 3, 0.8), { types: roadTypes, lineK: roadLines, size: 80 });
        const f = (s) => -4 - rise * Math.pow(2 * s - 1, 2); for (const s of [-1, 1]) { const q = hw * 0.62 * s, pts = []; for (let i = 0; i <= 28; i++) { const u = 0.03 + 0.94 * i / 28; for (const m of [[-2, 0], [2, 0], [2, -5], [-2, -5], [-2, 0]]) pts.push(D.at(u, q + m[0], f(u) + m[1])); } B.grid(pts, 29, 5, { closedK: true, type: T.PLAIN, tone: 122, lineK: (k) => (k < 4 ? [0.7, 50] : 0) }); const n = Math.round(D.len / 13); for (let i = 1; i < n; i++) { const u = i / n; if (f(u) < -9) B.beam(D.at(u, q, f(u)), D.at(u, q, -2), 1.5, 1.5, { lw: 0.5 }); } }
        furnish(D, hw, { crowd: 0.5, green: 0.3, junk: 0.3, depth: () => 3 }); return D; },
      curve(z, y) { const [a, b] = ends(z, y, R(-120, 120)), hw = R(9, 14), A = R(26, 60) * r.sign(), d = (s) => 5 + 9 * Math.pow(Math.abs(2 * s - 1), 3); B.at(gx(z), z); const one = r() < 0.5, D = sweep(a, b, 46, road(hw, d, 0.3), { types: roadTypes, lineK: roadLines, bow: (s) => A * (one ? Math.sin(Math.PI * s) : Math.sin(TAU * s)), size: 90 }); furnish(D, hw, { crowd: 0.65, green: 0.7, depth: d }); return D; },
      tube(z, y) { const [a, b] = ends(z, y, R(-70, 70)), q = R(4.5, 7), n = 26, pts = []; B.at(gx(z), z); for (let i = 0; i <= n; i++) pts.push(V.lerp(a, b, i / n)); B.pipe(pts, q, { sides: 14, type: T.GLASS, tone: 120, size: 60, ls: 30 }); for (let i = 1; i < 14; i++) { const p = V.lerp(a, b, i / 14), t = V.norm(V.sub(b, a)); B.pipe([V.mad(p, t, -0.8), V.mad(p, t, 0.8)], q * 1.1, { sides: 14, type: T.WHITE, size: 9 }); } for (let i = 0; i < 5; i++) dangle(V.add(V.lerp(a, b, R(0.1, 0.9)), [0, -q, 0]), R(5, 30)); return { len: V.dist(a, b), mid: (s) => V.lerp(a, b, s) }; },
      /* a pier that stops in mid-air, with a canopy at its tip */
      pier(z, y) { const [a, b] = ends(z, y, R(-30, 30)), k = r() < 0.5, A = k ? a : b, e = V.lerp(A, k ? b : a, R(0.42, 0.68)), hw = R(9, 13), d = (s) => 2.4 + 26 * Math.pow(1 - s, 2.2); B.at(gx(z), z); const D = sweep(A, e, 20, road(hw, d, 0.5), { types: roadTypes, lineK: roadLines, size: 80 }); furnish(D, hw, { crowd: 0.7, depth: d, junk: 0.8 }); seal(D, 1, hw, d(1));
        const q = D.across(1), F = B.frame(...D.at(0.84, 0, 0), Math.atan2(q[0], q[2])), l = D.len * 0.14; B.box(F, -l, l, 7, 8.2, -hw * 0.9, hw * 0.9, { type: T.WHITE, cap: T.ROOF, base: T.UNDER, lw: 0.75, ls: 80 }); for (let x = -l + 3; x < l; x += 7) for (const s of [-1, 1]) B.line(B.w(F, x, 0, s * hw * 0.6), B.w(F, x, 7, s * hw * 0.6), 0.7, 12, L.POLY); B.box(F, l - 1, l, 0, 7, -hw * 0.9, hw * 0.9, { type: T.GLASS, lw: 0.4 });
        const tip = e, hi = [A[0], A[1] + 130, A[2]]; for (const s of [-1, 1]) for (const u of [0.5, 0.75, 1]) B.line(D.at(u, s * hw, 1), hi, 0.5, 26, L.CABLE); return D; },
      /* a building that happens to be a bridge */
      lived(z, y) { const [a, b] = ends(z, y), hw = R(15, 20), h = R(26, 44), d = (s) => h + 22 * Math.pow(Math.abs(2 * s - 1), 3); B.at(gx(z), z); const sec = (s) => { const D = d(s); return [[-hw + 0.9, 0], [-hw + 0.9, 1.1], [-hw - 1.5, 1.1], [-hw - 1.5, -3], [-hw, -3.4], [-hw, -h + 6], [-hw * 0.7, -D], [hw * 0.7, -D], [hw, -h + 6], [hw, -3.4], [hw + 1.5, -3], [hw + 1.5, 1.1], [hw - 0.9, 1.1], [hw - 0.9, 0], [-hw + 0.9, 0]]; };
        const D = sweep(a, b, 24, sec, { types: [T.WHITE, T.WHITE, T.WHITE, T.PLAIN, T.WINDOWS, T.HULL, T.UNDER, T.HULL, T.WINDOWS, T.PLAIN, T.WHITE, T.WHITE, T.WHITE, T.DECK], size: 120, lineK: (k) => ({ 2: [0.9, 160], 11: [0.9, 160], 3: [0.7, 60], 10: [0.7, 60], 5: [0.7, 70], 8: [0.7, 70], 6: [0.6, 50], 7: [0.6, 50], 1: [0.4, 4], 12: [0.4, 4] }[k] || 0) }); furnish(D, hw, { crowd: 0.7, green: 1, depth: d });
        for (let i = 0; i < 6; i++) { const s = R(0.12, 0.88), q = D.across(s), F = B.frame(...D.at(s, R(-0.4, 0.4) * hw), Math.atan2(q[0], q[2])), w = R(8, 20); B.box(F, -w / 2, w / 2, 0, R(7, 22), -5, 5, { type: pick([T.WINDOWS, T.GLASS, T.FLOORS]), lw: 0.6 }); }
        for (let i = 0; i < 7; i++) tree(D.at(R(0.05, 0.95), R(-0.6, 0.6) * hw), R(6, 11)); return D; },
    };

    /* choose crossings so that they stack, but never block the way through */
    {
      const order = ['haunch', 'thin', 'twin', 'curve', 'truss', 'haunch', 'pier', 'lived', 'thin', 'arch', 'curve', 'tube', 'haunch', 'pier', 'thin', 'twin', 'lived', 'curve'], recent = []; let z = 30, i = 0; part(3);
      while (z < P - 40) {
        const kind = order[i++ % order.length], cap = Math.min(blockAt(z, 0).H, blockAt(z, 1).H) - 24, wy = wayY(z); let y = 0, ok = false;
        for (let t = 0; t < 40 && !ok; t++) {
          y = r() < 0.5 ? R(wy + 46, Math.min(cap, wy + 330)) : R(128, wy - 40); const need = { lived: 58, twin: 40, arch: 40 }[kind] || 26;
          ok = y < cap && y > 118 && UC.keepClear.every((k) => Math.abs(wrapd(z, k[0])) > k[1] || y < k[2] || y > k[3]) && (y > wy ? y - (kind === 'lived' ? 44 : kind === 'twin' ? 22 : 6) > wy + 34 : y < wy - 34) && recent.every((q) => z - q[0] > 190 || Math.abs(y - q[1]) > need);
        }
        if (ok) { const D = bridges[kind](z, y); decks.push({ z, y, kind }); recent.push([z, y]); if (D) for (let k = 0; k < 2; k++) if (r() < 0.5) { const p = D.mid(R(0.15, 0.85)); const h = R(180, 620); B.line([p[0], p[1] + 1, p[2]], [p[0] + R(-4, 4), p[1] + h, p[2]], R(0.35, 0.6), 60, L.CABLE); } }
        z += R(44, 104);
      }
    }

    /* ---------------- terraces like ships' hulls ---------------- */
    const hull = (F, y, Q) => {
      const G = B.sub(F, 0, y, 6), n = 40; B.lathe(G, [[0, 0], [Q - 0.9, 0], [Q - 0.9, 1.2], [Q, 1.2], [Q, -2.4], [Q * 0.93, -Q * 0.13], [Q * 0.72, -Q * 0.32], [Q * 0.44, -Q * 0.52], [Q * 0.2, -Q * 0.78], [Q * 0.06, -Q * 1.15]], -1.75, 1.75, n, { types: [T.DECK, T.WHITE, T.WHITE, T.WHITE, T.HULL, T.HULL, T.HULL, T.HULL, T.HULL], ends: null, lw: 0.85, ls: 160, lead: 3 });
      for (let i = 1; i < 12; i++) { const a = -1.6 + 3.2 * i / 12, c = [[Q, -2.4], [Q * 0.93, -Q * 0.13], [Q * 0.72, -Q * 0.32], [Q * 0.44, -Q * 0.52], [Q * 0.2, -Q * 0.78]].map((p) => B.w(G, Math.sin(a) * p[0] * 1.004, p[1] - 0.2, Math.cos(a) * p[0] * 1.004)); B.poly(c, 0.6, 26); }
      const e = []; for (let i = 0; i <= 36; i++) { const a = -1.6 + 3.2 * i / 36; e.push(B.w(G, Math.sin(a) * (Q - 1.4), 0, Math.cos(a) * (Q - 1.4))); }
      B.rail(e, 1.7, 2.1, 0.6); lineUp(e, 1, -1.2); lineUp(e, 0.6, -3.4);
      for (let i = 0; i < Q * 1.2; i++) { const a = R(-1.4, 1.4), q = Math.sqrt(r()) * Q * 0.85; for (let k = r.int(1, 4); k--;) someone(B.w(G, Math.sin(a) * q + R(-1.6, 1.6), 0, Math.cos(a) * q + R(-1.6, 1.6)), r() * TAU, 0.6, Math.min(Q - 3.5 - q, 4 + Math.cos(a) * q)); }
      for (const s of [-1, 1]) B.box(G, s * Q * 0.22 - 3.4, s * Q * 0.22 + 3.4, 0, 6.4, Q * 0.3, Q * 0.3 + 5, { type: T.PLAIN, tone: 158, lw: 0.75 });
      B.box(G, -Q * 0.5, Q * 0.5, 0, 0.7, Q * 0.24, Q * 0.52, { type: T.WHITE, cap: T.DECK, lw: 0.5 });
      for (let i = 0; i < 5; i++) if (r() < 0.75) tree(B.w(G, R(-0.6, 0.6) * Q, 0, R(0.08, 0.3) * Q), R(7, 13));
      for (let i = 0; i < 6; i++) { const a = R(-1.4, 1.4), q = Q * R(0.5, 0.9); dangle(B.w(G, Math.sin(a) * q, -Q * 0.24, Math.cos(a) * q), R(6, 34)); }
      return G;
    };
    part(4);
    for (const list of blocks) for (const b of list) {
      if (r() > 0.6 || b.name === 'drum' || b.name === 'cantilever' || b.name === 'stairs' || Math.abs(wrapd(b.zc, 1480)) < 110 || (b.side > 0 && Math.abs(wrapd(b.zc, 1290)) < 260)) continue; const Q = Math.min(b.w * 0.42, R(28, 58)); let y = R(150, Math.min(b.H - 40, 520));
      if (Math.abs(y - wayY(b.zc)) < 40 && gw(b.zc) - Q < 70) y += y > wayY(b.zc) ? 60 : -60; if (y < 120 || y > b.H - 20) continue;
      B.at(b.F.o[0], b.F.o[2]); hull(b.F, y, Q);
    }

    /* ---------------- islands: towers rising from the river itself ---------------- */
    islands.forEach(([z, k], i) => { part(5 + i);
      const x = gx(z) + k * gw(z), F = B.frame(x, 0, z, Math.atan2(dgx(z), 1) + 0.1), w = 58 + i * 7, H = [880, 1240, 990][i]; B.at(x, z);
      B.box(F, -w / 2, w / 2, -60, H, -w / 2, w / 2, { type: T.PANELS, tone: 134, lw: 0.9, ls: 500 });
      for (let q = 0; q < 4; q++) { const G = B.sub(F, 0, 0, 0, q * Math.PI / 2); B.faceYaw = G.yaw; strips(G, w * 1.02, 30, H, w / 2, { n: 4 }); } B.faceYaw = null;
      for (let y = 170; y < H; y += R(120, 210)) { const o = R(7, 20), h = R(8, 22); B.prism(F, [[-w / 2, -w / 2], [w / 2, -w / 2], [w / 2, w / 2], [-w / 2, w / 2]], y - o, y, { top: [[-1, -1], [1, -1], [1, 1], [-1, 1]].map((p) => [p[0] * (w / 2 + o), p[1] * (w / 2 + o)]), type: T.UNDER, lw: 0.7, ls: 120, cap: null }); B.box(F, -w / 2 - o, w / 2 + o, y, y + h, -w / 2 - o, w / 2 + o, { type: pick([T.WINDOWS, T.PANELS, T.WHITE]), cap: T.DECK, lw: 0.75, ls: 140 }); const c = w / 2 + o - 0.6, e = [[-c, -c], [c, -c], [c, c], [-c, c], [-c, -c]].map((p) => B.w(F, p[0], y + h, p[1])); B.rail(e); lineUp(e, 0.5, 1.3); }
      for (let q = 0; q < 10; q++) dangle(B.w(F, r.sign() * (w / 2 + 6), R(200, 700), R(-w / 2, w / 2)), R(20, 90)); mast(F, 0, H, 0, 150);
      for (const s of [-1, 1]) { const y = 190 + i * 46 + (s > 0 ? 170 : 0), si = s < 0 ? 0 : 1, E = wall(z, s, blockAt(z, si).back + 12); if (Math.abs(y - wayY(z)) < 40) continue; const D = sweep([x, y, z], [E.o[0], y, E.o[2]], 18, road(8, () => 4.4, 0.6), { types: roadTypes, lineK: roadLines, size: 70 }); furnish(D, 8, { crowd: 0.7, depth: () => 4 }); }
    });

    /* ---------------- rail ---------------- */
    const line = (off, y, hw, gauge) => {
      const X = (z) => gx(z) + off(z), n = 256, st = P / n, path = Array.from({ length: n + 1 }, (_, i) => [X(i * st), y(i * st), i * st]);
      const sec = () => [[-hw, 0], [-hw, 1.5], [-hw - 0.7, 1.5], [-hw - 0.7, -1.4], [-hw * 0.7, -4.4], [hw * 0.7, -4.4], [hw + 0.7, -1.4], [hw + 0.7, 1.5], [hw, 1.5], [hw, 0], [-hw, 0]];
      for (let c = 0; c < 32; c++) {
        const pts = [], S = sec(); const m = path[c * 8 + 4]; B.at(m[0], m[2]);
        for (let i = 0; i <= 8; i++) { const j = c * 8 + i, p = path[j], a = j ? path[j - 1] : [X(-st), y(-st), -st], b = j < n ? path[j + 1] : [X(P + st), y(P + st), P + st], t = V.norm(V.sub(b, a)), q = [t[2], 0, -t[0]]; for (const s of S) pts.push([p[0] + q[0] * s[0], p[1] + s[1], p[2] + q[2] * s[0]]); }
        B.grid(pts, 9, S.length, { u0: c * 8 * st, v0: gauge ? -1.333 : 0.755, types: [T.WHITE, T.WHITE, T.WHITE, T.PLAIN, T.UNDER, T.PLAIN, T.WHITE, T.WHITE, T.WHITE, T.TRACK], size: 60, lineK: (k) => ({ 2: [0.85, 110], 7: [0.85, 110], 3: [0.65, 50], 6: [0.65, 50], 4: [0.5, 30], 5: [0.5, 30], 1: [0.4, 4], 8: [0.4, 4], 0: [0.3, 3], 9: [0.3, 3] }[k] || 0) });
        /* a pier under every other length */
        const p = path[c * 8 + 4], F = B.frame(p[0], 0, p[2], Math.atan2(dgx(p[2]), 1)), top = p[1] - 4.4, floor = ground(p[0], p[2]) - 8;
        if (top - floor < 330) { B.box(F, -3.4, 3.4, floor, top - 9, -5, 5, { type: T.RIBS, tone: 124, lw: 0.75, ls: 90 }); B.prism(F, [[-3.4, -5], [3.4, -5], [3.4, 5], [-3.4, 5]], top - 9, top, { top: [[-hw, -5], [hw, -5], [hw, 5], [-hw, 5]], type: T.PLAIN, lw: 0.65, cap: null }); }
        else { const s = Math.sign(off(p[2])) || 1, E = wall(p[2], s, 14); for (const u of [-6, 6]) B.beam([p[0], top - 1, p[2] + u], [E.o[0], top - 34, E.o[2] + u], 3, 4, { lw: 0.65, tone: 124 }); }
      }
      tracks.push({ X, y, hw, gauge, st, path });
    };

    /* ---------------- river and rock ---------------- */
    const course = (z) => gx(z) + 34 * Math.sin(4 * w1 * z + 1) + 14 * Math.sin(9 * w1 * z);
    function ground(x, z) {
      const g = gx(z), a = Math.abs(x - course(z)), wd = gw(z) * Math.hypot(1, dgx(z)), t = clamp((a - 44 - 12 * Math.sin(7 * w1 * z)) / (wd - 60), 0, 1.3);
      let h = 104 * Math.pow(t, 0.72) * (0.72 + 0.56 * pnoise(x / 64, z / 64, 64, 1)); if (t <= 0) return -3;
      const c = pnoise(x / 64, z / 64, 64, 2) * 24 + pnoise(x / 32, z / 32, 128, 4) * 11 - 16; h += c * smooth(0, 0.16, t);
      const s = 13, q = Math.floor(h / s) * s, f = (h - q) / s; h = lerp(h, q + s * smooth(0.45, 0.95, f), 0.45); return h - 2;
    }
    {
      const st = 14.2222, m = Math.round(P / st), wide = 21, rows = 16;
      for (let c = 0; c < m; c += rows) {
        const zc = (c + rows / 2) * st; B.at(gx(zc), zc); const H = new Map(), at = (i, j) => { const k = i * 1000 + j; let p = H.get(k); if (!p) { const z = i * st, x = gx(z) + (j - wide) * st + (pnoise(i, j, m, 8) - 0.5) * 9 * (j % 2 ? 1 : -1) * (i % m ? 1 : 1); H.set(k, p = [x, ground(x, z), z]); } return p; };
        B.open({ type: T.ROCK, tone: 122, edge: true, seed: 40 }, 120); const nr = new Map();
        const tri = (a, b, d, key) => { const n = V.norm(V.cross(V.sub(b, a), V.sub(d, a))); if (n[1] < 0) { n[0] *= -1; n[1] *= -1; n[2] *= -1; } nr.set(key, n); const u = Math.abs(n[0]) > Math.abs(n[2]) ? 2 : 0; const f = (p) => B.vx(p, p[u], n[1] > 0.82 ? p[2 - u] : p[1] * 1.15, n); B.tri(f(a), f(b), f(d)); };
        for (let i = c; i < Math.min(m, c + rows); i++) for (let j = 0; j < wide * 2; j++) { const a = at(i, j), b = at(i + 1, j), d = at(i + 1, j + 1), e = at(i, j + 1); if (Math.max(a[1], b[1], d[1], e[1]) < -4) continue; if ((i + j) % 2) { tri(a, b, d, i * 1e4 + j * 2); tri(a, d, e, i * 1e4 + j * 2 + 1); } else { tri(a, b, e, i * 1e4 + j * 2); tri(b, d, e, i * 1e4 + j * 2 + 1); } }
        B.shut();
        for (let i = c; i < Math.min(m, c + rows); i++) for (let j = 1; j < wide * 2; j++) { const a = nr.get(i * 1e4 + (j - 1) * 2 + 1), b = nr.get(i * 1e4 + j * 2); if (a && b && V.dot(a, b) < 0.62) B.line(at(i, j), at(i + 1, j), 0.55, 24, L.POLY); }
        /* the water */
        B.open({ type: T.WATER, seed: 9, tone: 116, cast: false }, 200); const wv = (x, z) => B.vx([x, 0, z], z, x - gx(z), [0, 1, 0]);
        for (let i = c; i < Math.min(m, c + rows); i += 2) { const z0 = i * st, z1 = Math.min(P, (i + 2) * st), a = wv(gx(z0) - 130, z0), b = wv(gx(z1) - 130, z1), d = wv(gx(z1) + 130, z1), e = wv(gx(z0) + 130, z0); B.tri(a, b, d); B.tri(a, d, e); }
        B.shut();
        for (let i = 0; i < 26; i++) { const z = R(c, c + rows) * st, s = r.sign(), x = gx(z) + s * R(0.5, 0.98) * gw(z), y = ground(x, z); if (y > 14) tree([x, y - 0.5, z], R(6, 13)); }
      }
    }
    part(9);
    /* crags: split slabs that all lean the way the strata dip */
    const crag = (x, z, s) => {
      const dip = pnoise(x / 512, z / 512, 8, 21) * TAU * 1.5 + 0.4, m = r.int(3, 6), t = R(0.35, 0.8);
      for (let i = 0; i < m; i++) { /* a row of slabs stepping down along the strike */
        const u = (i - (m - 1) / 2) * s * 0.62, c = Math.cos(dip), d = Math.sin(dip), v = R(-0.35, 0.35) * s, X = x + u * d + v * c, Z = z + u * c - v * d, y = ground(X, Z);
        const e = 1 - Math.abs(2 * i / (m - 1) - 1) * 0.5, q = s * R(0.55, 0.95) * (0.6 + 0.4 * e), h = s * R(0.45, 1.05) * e, n = r.int(4, 6), k = R(0.5, 0.9), F = B.frame(X, y - 14, Z, dip + R(-0.16, 0.16)), lean = -h * R(0.05, 0.35);
        const a0 = R(0, 1), poly = Array.from({ length: n }, (_, j) => { const b = -(j + a0 + R(-0.28, 0.28)) / n * TAU; return [Math.cos(b) * q * R(0.75, 1.2), Math.sin(b) * q * 0.62 * R(0.75, 1.2)]; });
        B.prism(F, poly, 0, (w) => 14 + h - (w - lean) * t, { top: poly.map((p) => [p[0] * k + lean, p[1] * k]), type: T.ROCK, cap: T.ROCK, tone: 118 + r() * 18, lw: 0.8, base: null });
      }
    };
    for (let z = 0; z < P; z += R(12, 30)) for (const s of [-1, 1]) { const u = R(0.22, 0.98), x = gx(z) + s * u * gw(z), wet = ground(x, z) < -1; if (wet && r() < 0.75) continue; if (s === UC.stairs.side && u > 0.5 && Math.abs(z - UC.stairs.z - UC.stairs.w / 2) < 112) continue; B.at(x, z); crag(x, z, wet ? R(6, 12) : R(14, 42) * (0.55 + 0.7 * pnoise(x / 128, z / 128, 32, 6))); }

    line((z) => -0.56 * gw(z), () => 212, 7.4, 3.6);
    line((z) => 0.5 * gw(z), () => 150, 7.4, 3.6);
    line((z) => 0.24 * gw(z), (z) => 462 + 26 * Math.sin(3 * w1 * z), 5.4, 0);

    Object.assign(K, { wall, sweep, seal, road, roadTypes, roadLines, furnish, ends, ground, strips, collar, blockAt, blocks });
    UC.landmarks.forEach((f, i) => { part(40 + i); f(K); });

    /* ---------------- cables, everywhere ---------------- */
    part(11);
    for (let i = 0; i < 210; i++) { const z = r() * P, s = R(-0.82, 0.82), x = gx(z) + s * gw(z); if (Math.abs(x - wayX(z)) < 26) continue; B.at(x, z); const y0 = R(120, 520), n = r.int(1, 4); for (let k = 0; k < n; k++) { const a = x + k * R(3, 9), b = z + R(-6, 6); B.line([a, y0 + R(-40, 40), b], [a, y0 + R(160, 460), b], R(0.32, 0.62), 40, L.CABLE); } }
    for (let i = 0; i < 150; i++) { const z = r() * P, y = R(170, 760), far = R(0.4, 1), k = r() < 0.5 ? -1 : 1, A = wall(z, k, 10, 0), z2 = z + R(-90, 90), C = far > 0.8 ? wall(z2, -k, 10, 0).o : [gx(z2) + k * (1 - 2 * far) * gw(z2), 0, z2]; const y2 = y + R(-60, 60), yw = wayY(z); if (y < yw + 30 && y > yw - 110) continue; B.at(gx(z), z); const m = r.int(1, 3); for (let q = 0; q < m; q++) B.cable([A.o[0], y + q * 3, A.o[2]], [C[0], y2 + q * 3, C[2]], R(12, 58), R(0.35, 0.6), 30, 16); }
    /* long guide lines the draughtsman never rubbed out */
    for (let i = 0; i < 90; i++) { const z = r() * P, s = r.sign(), F = wall(z, s, R(-4, 6)); B.at(F.o[0], F.o[2]); const x = R(-60, 60); if (r() < 0.6) B.line(B.w(F, x, R(-20, 60), 1), B.w(F, x, R(900, 1500), 1), 0.5, 200, L.GUIDE); else { const y = R(150, 700); B.line(B.w(F, -R(120, 330), y, 2), B.w(F, R(120, 330), y + R(-3, 3), 2), 0.5, 200, L.GUIDE); } }

    part(12);
    for (let i = 0; i < 34; i++) { const z = r() * P, s = R(-0.95, 0.95), x = gx(z) + s * gw(z); steam.push({ p: [x, r() < 0.5 ? ground(x, z) + 4 : R(150, 480), z], r: R(7, 15), a: R(0.5, 0.95), ph: r() }); }
    /* what the long flight turns to look at: where, from how far ahead to how close, how hard */
    const f = UC.stairs, g = wall(f.z + f.w / 2, f.side, 90), h = islands[1], sights = [
      { p: [gx(1480), 306, 1480], a: 10, b: 620, pull: 0.9 }, { p: [tracks[0].X(1960), 226, 1960], a: 60, b: 420, pull: 0.75 }, { p: [gx(h[0]) + h[1] * gw(h[0]), 340, h[0]], a: 40, b: 330, pull: 0.5 },
      { p: [gx(2830) - 0.36 * gw(2830), 330, 2830], a: 60, b: 420, pull: 0.55 }, { p: [gx(3180), 470, 3180], a: 90, b: 330, pull: 0.6 }, { p: [g.o[0], 270, g.o[2]], a: 40, b: 420, pull: 0.62 }, { p: [gx(520), 640, 520], a: 120, b: 620, pull: 0.55 },
    ];
    part(13); for (const f of seals) f(); part(12);
    return { P, N, gx, gw, wayX, wayY, dgx, ground, wall, blocks, decks, tracks, steam, sights, table: B.pack() };
  }

  UC.city = { build, P, N, gx, gw, dgx, wayX, wayY, islands };
}
