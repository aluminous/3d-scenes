'use strict';
/* ---------------------------------------------------------------------------
   landmarks.js : the places you would fly across the city to see
   Each takes the kit K of building helpers that city.js puts together.
--------------------------------------------------------------------------- */
{
  const { clamp, lerp, smooth, mod, V, T, L, TAU } = UC;

  /* parts of the canyon that ordinary bridges must leave alone:
     [z, half length, from height, to height] */
  UC.keepClear = [[1480, 74, 0, 3000], [1300, 130, 176, 470], [2830, 78, 0, 3000], [3180, 96, 350, 3000], [540, 430, 560, 3000], [2060, 120, 180, 268], [3790, 60, 0, 200]];
  /* and where the walls must stand tall enough to carry something */
  UC.needTall = [[2830, 60], [3180, 70], [150, 40]];
  UC.stairs = { z: 3700, w: 190, side: 1 };

  /* The Gate: a ring you fly through */
  const gate = (K) => {
    const { B, r, R, gx, gw, dgx, lineUp, scatter, dangle, plant } = K, z = 1480, Ro = gw(z) * 1.1, Ri = Ro - 30, F = B.frame(gx(z), 306, z, Math.atan2(dgx(z), 1)); B.at(gx(z), z);
    const sec = [[Ri, -11], [Ri, 11], [Ri + 7, 17], [Ro - 7, 17], [Ro, 11], [Ro, -11], [Ro - 7, -17], [Ri + 7, -17], [Ri, -11]], n = 96, ring = (S, a0, a1, m, o) => { const P = []; for (let i = 0; i <= m; i++) { const a = lerp(a0, a1, i / m); for (const s of S) P.push(B.w(F, Math.sin(a) * s[0], Math.cos(a) * s[0], s[1])); } B.grid(P, m + 1, S.length, o); };
    ring(sec, 0, TAU, n, { closedI: true, size: 260, types: [T.UNDER, T.PLAIN, T.PANELS, T.HULL, T.HULL, T.HULL, T.PANELS, T.PLAIN], tone: 124, lineK: (k) => (k < 8 ? [k < 2 ? 0.95 : 0.8, 200] : 0) });
    for (let i = 0; i < 24; i++) { /* clamps round the rim, every third one a machine */
      const a = (i + 0.5) / 24 * TAU, w = i % 3 ? 0.03 : 0.055, e = i % 3 ? 2 : 5; if (Math.abs(Math.sin(a)) * Ro > gw(z) * 1.02 && i % 3) continue;
      const S = [[Ri - e * 0.6, -13 - e], [Ri - e * 0.6, 13 + e], [Ri + 6, 19 + e], [Ro - 6, 19 + e], [Ro + e, 13 + e], [Ro + e, -13 - e], [Ro - 6, -19 - e], [Ri + 6, -19 - e], [Ri - e * 0.6, -13 - e]];
      ring(S, a - w, a + w, 2, { size: 40, types: Array(8).fill(i % 3 ? T.WHITE : T.LOUVRE), tone: i % 3 ? 126 : 146, lineK: (k) => (k < 8 ? [0.6, 26] : 0), lineI: (q) => (q !== 1 ? [0.75, 50, L.CORNER] : 0) });
      for (const s of [-1, 1]) { const P = [], O = S.map((p) => p.slice()); for (const p of O) P.push(B.w(F, Math.sin(a + s * w) * p[0], Math.cos(a + s * w) * p[0], p[1])); B.open({ type: T.PANELS, tone: 134 }, 30); const nn = V.norm(V.cross(V.sub(P[1], P[0]), V.sub(P[3], P[0]))), st = P.map((p, q) => B.vx(p, O[q][0], O[q][1], nn)); for (let q = 1; q < 7; q++) B.tri(st[0], st[q], st[q + 1]); B.shut(); }
    }
    for (let i = 0; i < 180; i++) { const a = i / 180 * TAU, p = Ri + 15, s = [-1, 1]; for (const q of s) if (i % 8) { const c = B.w(F, Math.sin(a) * p, Math.cos(a) * p, q * 17.4), t = [Math.sin(a), Math.cos(a)]; const u = B.w(F, Math.sin(a) * (p + 3), Math.cos(a) * (p + 3), q * 17.4); B.line(c, u, 0.75, 7, L.POLY); } }
    /* the threshold: a square slung across the lower inside of the ring */
    const y = -Ri * 0.8, hx = Math.sqrt(Ri * Ri - y * y) + 6; B.box(F, -hx, hx, y - 3.4, y, -21, 21, { type: T.WHITE, cap: T.DECK, base: T.UNDER, tone: 124, lw: 0.9, ls: 160 });
    for (const s of [-1, 1]) { const e = [B.w(F, -hx + 9, y, s * 20.4), B.w(F, hx - 9, y, s * 20.4)]; B.rail(e, 1.3, 2.3); lineUp(e, 1, s > 0 ? -1.2 : 1.2); lineUp(e, 0.7, s > 0 ? -3.4 : 3.4); }
    scatter(F, -hx + 14, hx - 14, -17, 17, y, 70); for (let i = -3; i <= 3; i++) K.tree(B.w(F, i * hx * 0.24, y, 0), R(8, 12)); for (let i = 0; i < 12; i++) dangle(B.w(F, R(-hx, hx) * 0.8, y - 3, R(-18, 18)), R(5, 40)); for (let i = 0; i < 3; i++) plant(F, R(-0.6, 0.6) * hx, y - 3, 0, R(9, 14));
  };

  /* The Approach: a long ramp down to the Gate, and the people already on it */
  const approach = (K) => {
    const { B, r, R, gx, gw, sweep, road, roadTypes, roadLines, furnish, ground, tree, someone, lamp } = K, z0 = 1128, z1 = 1462, hw = 9.5, Ri = gw(1480) * 1.1 - 30, y1 = 306 - Ri * 0.8;
    const A = [gx(z0) + 0.7 * gw(z0), 262, z0], C = [gx(z1) + 0.12 * gw(z1), y1, z1]; B.at(gx(1300), 1300); const d = (s) => 4.4 + 3 * Math.sin(Math.PI * s);
    const D = sweep(A, C, 60, road(hw, d, 0.5), { types: roadTypes, lineK: roadLines, bow: (s) => 24 * Math.sin(Math.PI * 2 * s) * (1 - s * 0.4), arc: (s) => 9 * Math.sin(Math.PI * s), size: 160 });
    furnish(D, hw, { crowd: 0.8, green: 0, lamps: true, depth: d, junk: 0.5 }); K.seal(D, 0, hw, d(0)); K.approach = D; UC.approach = D;
    for (let i = 1; i < 7; i++) { const s = i / 7, p = D.at(s, 0, -d(s)), q = D.across(s), F = B.frame(p[0], 0, p[2], Math.atan2(q[0], q[2])), y = ground(p[0], p[2]) - 8; B.box(F, -2.6, 2.6, y, p[1] - 12, -4.4, 4.4, { type: T.RIBS, tone: 124, lw: 0.75, ls: 90 }); B.prism(F, [[-2.6, -4.4], [2.6, -4.4], [2.6, 4.4], [-2.6, 4.4]], p[1] - 12, p[1] + 1, { top: [[-7, -4.4], [7, -4.4], [7, 4.4], [-7, 4.4]], type: T.PLAIN, lw: 0.65, cap: null }); }
    for (let i = 0; i < 110; i++) { const s = 0.12 + 0.86 * Math.pow(r(), 0.8), w = K.stroll(D, s); for (let k = r.int(1, 4); k--;) { const p = D.at(s, R(-0.8, 0.8) * hw); someone([p[0] + R(-1, 1), p[1], p[2] + R(-1, 1)], w[0], 0.7, w[1], w[2]); } }
    /* pylons with long banners, marching down the wall side */
    for (let i = 0; i < 9; i++) {
      const s = 0.085 + i * 0.104, q = D.across(s), c = D.at(s, hw + 2.1, 0), F = B.frame(c[0], c[1], c[2], Math.atan2(q[2], -q[0]) + Math.PI), h = 41, y0 = 11, w = 5.2, e = -1.2; /* F looks back up the ramp; -x reaches out over it */
      B.box(F, -1.9, 1.9, -9, 2.2, -1.9, 1.9, { type: T.PLAIN, tone: 126, lw: 0.7, ls: 60 }); B.prism(F, [[-1.25, -1.25], [1.25, -1.25], [1.25, 1.25], [-1.25, 1.25]], 2.2, h, { top: [[-0.8, -0.8], [0.8, -0.8], [0.8, 0.8], [-0.8, 0.8]], type: T.WHITE, tone: 128, lw: 0.8, ls: 120 });
      const dirx = V.dot([F.c, 0, -F.s], q) > 0 ? -1 : 1, X = (x) => dirx * x; B.beam(B.w(F, X(-1.6), h - 2, 0), B.w(F, X(w + 2.6), h - 2, 0), 0.7, 0.8, { tone: 134, lw: 0.65, ls: 40 }); B.beam(B.w(F, 0, h - 9, 0), B.w(F, X(w * 0.8), h - 2.4, 0), 0.4, 0.4, { tone: 140, lw: 0.5 });
      const m = 9, P = []; for (let j = 0; j <= m; j++) for (let k = 0; k <= 8; k++) { const t = j / m, u = k / 8, x = 1.7 + w * u, y = lerp(y0 + (1 - Math.abs(2 * u - 1)) * 3.4, h - 2.5, t), z = Math.sin(u * 7 + i * 1.7) * 0.34 * (1 - t * 0.6) + Math.sin(t * 5 + i) * 0.5 * (1 - t); P.push(B.w(F, X(x), y, z)); }
      B.grid(P, m + 1, 9, { type: T.CLOTH, tone: 128, seed: 60 + i % 3, size: 60, smoothI: true, smoothK: true, swap: true, lineK: (k) => (k === 0 || k === 8 ? [0.8, 60] : 0), lineI: (j) => (j === 0 || j === m ? [0.8, 40] : 0) });
      lamp(D.at(s, hw - 1.3, 0), 4);
    }
    /* leave the near end clear for whoever is looking */
    { const q = B.k.people, e = D.at(0.03, 0), keep = []; for (let i = 0; i < q.length; i += 8) if (Math.hypot(q[i] - B.sx - e[0], q[i + 2] - B.sz - e[2]) > 9.5 || Math.abs(q[i + 1] - e[1]) > 4) for (let j = 0; j < 8; j++) keep.push(q[i + j]); B.k.people = keep; }
    /* five who have stopped to look */
    for (const [s, a, k] of [[0.0535, 4.3, 9], [0.0560, 2.9, 8], [0.0690, -1.7, 10], [0.0715, -2.8, 11], [0.0725, -3.9, 8]]) B.person(D.at(s, a, 0), k, 0, 0);
  };

  /* The Falls: a two-tier aqueduct that has sprung a river */
  const falls = (K) => {
    const { B, r, R, gx, sweep, road, roadTypes, roadLines, furnish, ends, dangle } = K, z = 2830, y = 566, hw = 13, H = 50; B.at(gx(z), z); const [a, b] = ends(z, y);
    const D = sweep(a, b, 20, road(hw, () => 5, 0.8), { types: roadTypes, lineK: roadLines, size: 120 }); furnish(D, hw, { crowd: 0.7, green: 0.5, depth: () => 5, junk: 0.2 });
    const E = sweep([a[0], y - H, a[2]], [b[0], y - H, b[2]], 20, road(hw * 0.86, () => 4, 0.8), { types: roadTypes, lineK: roadLines, size: 120 }); furnish(E, hw * 0.86, { crowd: 0.6, lamps: false, depth: () => 4, junk: 0.8 });
    /* the arcade between the tiers */
    const n = Math.round(D.len / 27); for (let i = 0; i < n; i++) for (const s of [-1, 1]) {
      const m = 12, P = [], S = [], s0 = i / n, w = 1 / n, pier = 0.14; for (let q = 0; q <= m; q++) { const t = q / m, x = lerp(pier, 1 - pier, t), arc = Math.sin(Math.PI * t) ** 0.62 * (H - 17); P.push(D.at(s0 + x * w, s * hw * 0.82, -4.8), D.at(s0 + x * w, s * hw * 0.82, -H + 0.1 + (H - 16 - (H - 17)) + arc)); S.push(D.at(s0 + x * w, s * hw * 0.82, -H + 1.1 + arc), D.at(s0 + x * w, s * hw * 0.5, -H + 1.1 + arc)); }
      B.grid(P, m + 1, 2, { type: T.SHARDS, tone: 118, smoothI: false, size: 40, lineK: (k) => (k ? [0.8, 40] : 0) }); B.grid(S, m + 1, 2, { type: T.PLAIN, tone: 136, size: 30, lineK: (k) => (k ? [0.5, 16] : 0) });
      for (const e of [0, 1 - pier]) { const A = D.at(s0 + (e + 0) * w, s * hw * 0.66, 0), C = D.at(s0 + (e + pier) * w, s * hw * 0.66, 0), mid = V.lerp(A, C, 0.5), q = D.across(s0), G = B.frame(mid[0], y, mid[2], Math.atan2(q[0], q[2])); B.box(G, -pier * w * D.len / 2, pier * w * D.len / 2, -H, -4.6, -hw * 0.17, hw * 0.17, { type: T.SHARDS, tone: 118, lw: 0.6, ls: 40 }); }
    }
    /* water: many strands side by side, some thrown further than others, and threads that find the arches below */
    const strand = (c, w, out, ph, top, long, tone) => { /* centre and width along the deck in metres */
      const cols = Math.max(2, Math.round(w / 3.4)), rows = 30, P = [], drop = (top + 4) * long;
      for (let i = 0; i <= cols; i++) for (let k = 0; k <= rows; k++) {
        const t = k / rows, e = i / cols - 0.5, wide = w * (1 - 0.24 * smooth(0, 0.1, t) + 0.5 * t * long + 0.07 * Math.sin(t * 23 + ph)) * (long < 1 ? 1 - 0.8 * smooth(0.55, 1, t) : 1);
        P.push(D.at((c + e * wide + (Math.sin(t * 7 + ph) - Math.sin(ph)) * 1.7 * t) / D.len, -(hw + 0.5 + out + 13 * (1 - Math.exp(-t * long * 8)) + Math.cos(e * Math.PI) * w * 0.05 + Math.sin(i * 1.9 + ph) * 1.1 * t), top - y + 0.7 - Math.pow(t, 1.3) * drop));
      }
      B.grid(P, cols + 1, rows + 1, { type: T.FALL, tone, smoothK: true, size: 200, cast: false, edge: false, seed: Math.round(ph * 10) });
      for (const i of [0, cols]) for (let k = 1; k < rows; k++) if (r() < 0.62) { const a = P[i * (rows + 1) + k], q = P[i * (rows + 1) + k + 1]; B.line(a, q, R(0.35, 0.8), 60, L.POLY); }
      for (let i = 0; i < w * 1.6 * long; i++) { const e = r() < 0.5 ? 0 : cols, t = Math.pow(r(), 0.7), k = Math.min(rows - 1, Math.floor(t * rows)), a = P[e * (rows + 1) + k], o = (e ? 1 : -1) * (0.6 + 6 * r() * t), q = D.across(0.3), h = R(2, 9) * (0.6 + t); B.line([a[0] - q[2] * o, a[1], a[2] + q[0] * o], [a[0] - q[2] * o, a[1] - h, a[2] + q[0] * o], R(0.3, 0.55), 12); } /* spray */
    };
    const M = 0.31 * D.len; for (const [c, w, out, ph] of [[-34, 15, 0.8, 1.3], [-22, 20, 2.6, 4.1], [-5, 25, 0.4, 2.2], [13, 19, 3, 5.6], [27, 14, 0.9, 0.4], [38.5, 5, 0.2, 3.3], [-46, 4, 0.2, 2.9]]) strand(M + c, w, out, ph, y, 1, 104);
    for (const [c, w, ph, long] of [[62, 6, 1.1, 1], [89, 3.4, 2.4, 0.62], [97, 1.8, 3.9, 0.45], [116, 4.6, 5.2, 0.8]]) strand(M + c, w, -1.6, ph, y - H + 3.4, long, 108);
    const p = D.at(0.31, -(hw + 16), 0), q = D.across(0.31); for (const [dx, dy, dz, w, s] of [[0, 8, 0, 50, 1], [-34, 16, 12, 40, 0.85], [36, 14, 14, 42, 0.85], [0, 30, 30, 46, 0.6], [-6, 72, 6, 48, 0.42], [8, 130, 4, 46, 0.22]]) K.steam.push({ p: [p[0] - q[2] * dx - q[0] * dz, dy, p[2] + q[0] * dx - q[2] * dz], r: w, a: s, still: true });
  };

  /* The Hanging Quarter: houses that were built downwards */
  const hanging = (K) => {
    const { B, r, R, gx, pick, sweep, furnish, ends, dangle, lineUp, mast, tree, wayX } = K, z = 3180, y = 640, hw = 25, h = 34; B.at(gx(z), z); const [a, b] = ends(z, y, 24), d = (s) => h + 40 * Math.pow(Math.abs(2 * s - 1), 3);
    const sec = (s) => { const D = d(s); return [[-hw + 0.9, 0], [-hw + 0.9, 1.1], [-hw - 1.6, 1.1], [-hw - 1.6, -3.4], [-hw, -4], [-hw, -h + 7], [-hw * 0.72, -D], [hw * 0.72, -D], [hw, -h + 7], [hw, -4], [hw + 1.6, -3.4], [hw + 1.6, 1.1], [hw - 0.9, 1.1], [hw - 0.9, 0], [-hw + 0.9, 0]]; };
    const D = sweep(a, b, 28, sec, { types: [T.WHITE, T.WHITE, T.WHITE, T.PLAIN, T.WINDOWS, T.HULL, T.UNDER, T.HULL, T.WINDOWS, T.PLAIN, T.WHITE, T.WHITE, T.WHITE, T.DECK], size: 200, lineK: (k) => ({ 2: [0.95, 260], 11: [0.95, 260], 3: [0.75, 100], 10: [0.75, 100], 5: [0.75, 120], 8: [0.75, 120], 6: [0.65, 80], 7: [0.65, 80] }[k] || 0) }); furnish(D, hw, { crowd: 0.6, green: 1, depth: d, junk: 0.2 });
    for (let i = 0; i < 9; i++) { const s = R(0.1, 0.9), F = B.frame(...D.at(s, R(-0.45, 0.45) * hw), Math.atan2(D.across(s)[0], D.across(s)[2])), w = R(9, 22); B.box(F, -w / 2, w / 2, 0, R(8, 40), -6, 6, { type: pick([T.WINDOWS, T.FLOORS, T.GLASS]), lw: 0.65 }); } for (let i = 0; i < 9; i++) tree(D.at(R(0.05, 0.95), R(-0.7, 0.7) * hw), R(7, 13));
    const spots = [[0.16, 150, 15], [0.29, 222, 21], [0.43, 168, 17], [0.565, 248, 23], [0.7, 178, 18], [0.83, 206, 20]];
    spots.forEach(([s, len, w], i) => {
      const c = D.at(s, (i % 2 ? 1 : -1) * 5, -h + 1), F = B.frame(c[0], c[1], c[2], Math.atan2(D.across(s)[0], D.across(s)[2]) + (i % 3) * 0.2), round = i % 3 === 1; let Y = 0, q = w; const n = 5 + (i % 3);
      for (let k = 0; k < n; k++) {
        const t = len * (0.3 - 0.035 * k) * R(0.7, 1.1), nx = q * R(0.7, 0.86), last = k === n - 1; if (round) B.lathe(F, [[q, Y], [q * 0.97, Y - t + 6], [nx, Y - t]], 0, TAU, 22, { type: pick([T.WINDOWS, T.RIBS, T.FLOORS]), tone: 128, lw: 0.7, ls: 60 });
        else { B.box(F, -q, q, Y - t, Y, -q * 0.9, q * 0.9, { type: pick([T.WINDOWS, T.PANELS, T.FLOORS, T.WINDOWS]), side: pick([T.WINDOWS, T.PANELS]), base: T.UNDER, tone: 126, lw: 0.75, ls: 90 }); if (r() < 0.6) B.box(F, q, q + 5, Y - t * 0.8, Y - t * 0.3, -q * 0.5, q * 0.4, { type: T.PANELS, tone: 132, lw: 0.6 }); }
        const o = q + R(3.5, 7), yb = Y - t + R(4, 12); const e = []; for (let j = 0; j <= 20; j++) { const A = j / 20 * TAU, cs = Math.cos(A), sn = Math.sin(A), g = round ? 1 : Math.min(1.414, 1 / Math.max(Math.abs(cs), Math.abs(sn))); e.push([cs * o * g, sn * o * g * (round ? 1 : 0.92)]); }
        const P = []; for (const p of e) for (const [m, u] of [[0.6, 0], [1, 0], [1, 1.2], [1.03, 1.2], [1.03, -1.4], [0.7, -4.5]]) P.push(B.w(F, p[0] * m, yb + u, p[1] * m)); B.grid(P, 21, 6, { closedI: true, smoothI: round, types: [T.DECK, T.WHITE, T.WHITE, T.WHITE, T.HULL], tone: 124, size: 26, lineK: (k2) => (k2 === 3 ? [0.8, 44] : k2 === 4 ? [0.6, 20] : 0) });
        const E = e.map((p) => B.w(F, p[0] * 0.97, yb, p[1] * 0.97)); B.rail(E); lineUp(E, 0.7, 1); Y -= t; q = last ? q : nx;
      }
      B.lathe(F, [[q, Y], [q * 0.6, Y - 9], [q * 0.2, Y - 14], [0.5, Y - 15]], 0, TAU, 14, { type: T.HULL, tone: 134, lw: 0.6 }); const tip = B.w(F, 0, Y - 15, 0); B.line(tip, [tip[0], tip[1] - R(16, 44), tip[2]], 0.75, 30, L.POLY); for (let k = 0; k < 4; k++) dangle(B.w(F, R(-1, 1) * w, -len * 0.5, R(-1, 1) * w), R(20, 70));
      if (i) { const p = spots[i - 1], A = D.at(p[0], (i % 2 ? -1 : 1) * 5, -h - 70 - i * 9), C = D.at(s, (i % 2 ? 1 : -1) * 5, -h - 66 - i * 9), S = K.sweep(A, C, 6, K.road(2.6, () => 1.7, 0.7), { types: K.roadTypes, lineK: K.roadLines, size: 26 }); furnish(S, 2.6, { crowd: 0.7, lamps: false, junk: 0, depth: () => 2 }); }
    });
  };

  /* The Terminus: a glazed vault over the slow line */
  const terminus = (K) => {
    const { B, r, R, tracks, someone, lineUp, lamp } = K, t = tracks[0], z0 = 1960, z1 = 2160, n = 20; B.at(t.X(2060), 2060);
    const at = (z, a, y) => { const g = (t.X(z + 1) - t.X(z - 1)) / 2, q = Math.hypot(1, g); return [t.X(z) + a / q, t.y(z) + y, z - a * g / q]; }, Z = (i) => lerp(z0, z1, i / n);
    for (const s of [-1, 1]) {
      const S = [[8.7, 1.5], [24, 1.5], [24, 2.6], [24.8, 2.6], [24.8, -1.2], [17, -7.5], [8.7, -4.2], [8.7, 1.5]], P = []; for (let i = 0; i <= n; i++) for (const p of S) P.push(at(Z(i), s * p[0], p[1]));
      B.grid(P, n + 1, S.length, { types: [T.DECK, T.WHITE, T.WHITE, T.WHITE, T.HULL, T.HULL, T.WHITE], tone: 124, size: 100, lineK: (k) => [k === 3 || k === 4 ? 0.85 : 0.6, k === 2 || k === 1 ? 4 : 60], lineI: (i) => (i === 0 || i === n ? [0.8, 30, L.CORNER] : 0) });
      const e = [], g = []; for (let i = 0; i <= n; i++) { e.push(at(Z(i), s * 23.6, 1.5)); g.push(at(Z(i), s * 10, 1.5)); } B.rail(e.map((p) => [p[0], p[1] + 0.9, p[2]]), 0.7, 2.4); lineUp(e, 0.6, s * 1.2); lineUp(g, 1.25, -s * 0.8); lineUp(g, 0.9, -s * 2.4);
      for (let i = 0; i < 190; i++) { const z = R(z0 + 4, z1 - 4); someone(at(z, s * R(10.5, 22), 1.5), (r() < 0.5 ? 0 : Math.PI) + Math.atan2(t.X(z + 1) - t.X(z - 1), 2), 0.55, Math.min(z - z0, z1 - z)); }
      for (let i = 1; i < n; i += 3) { const p = at(Z(i), s * 16, 1.5); B.box(B.frame(p[0], p[1], p[2], 0), -2.4, 2.4, 0, 3.2, -4, 4, { type: T.GLASS, cap: T.WHITE, lw: 0.6 }); lamp(at(Z(i) + 9, s * 13, 1.5), 5.5); }
      for (let i = 0; i <= n; i += 5) { const p = at(Z(i), s * 14, -6), y = K.ground(p[0], p[2]) - 6; B.beam([p[0], y, p[2]], p, 4, 5, { tone: 126, lw: 0.7 }); }
    }
    const arc = (a) => [Math.cos(a) * 24.4, 1.5 + 23 * Math.pow(Math.max(0, Math.sin(a)), 0.86)], m = 18, G = []; for (let i = 0; i <= n; i++) for (let k = 0; k <= m; k++) { const p = arc(lerp(0.36, Math.PI - 0.36, k / m)); G.push(at(Z(i), p[0], p[1])); }
    B.grid(G, n + 1, m + 1, { type: T.GLASS, tone: 108, smoothK: true, size: 100, cast: false, edge: true, lineK: (k) => (k % 6 === 0 ? [0.55, 24] : 0) });
    for (let i = 0; i <= n * 2; i++) { const big = i % 4 === 0, z = lerp(z0, z1, i / (n * 2)), P = []; for (let k = 0; k <= 26; k++) { const p = arc(Math.PI * k / 26); for (const [q, w] of [[0, -1], [0, 1], [1, 1], [1, -1], [0, -1]]) { const o = (big ? 2 : 1.1) * q, l = Math.hypot(p[0], p[1]); P.push(at(z + w * (big ? 0.9 : 0.4), p[0] * (1 + o / l), p[1] + (p[1] - 1.5) / l * o)); } } B.grid(P, 27, 5, { type: T.WHITE, tone: 122, size: big ? 34 : 14, closedK: true, lineK: (k) => (k < 4 ? [big ? 0.75 : 0.55, big ? 30 : 9] : 0) }); }
    for (const z of [z0 - 1.4, z1 + 1.4]) { const c = at(z, 0, 19.4), A = z < 2000 ? Math.PI : 0, F = B.frame(c[0], c[1], c[2], A); B.lathe({ o: c, c: 1, s: 0, yaw: 0 }, [[0, 0]], 0, 1, 1, { lw: 0 }); const P = []; for (let i = 0; i <= 26; i++) { const a = i / 26 * TAU; for (const q of [0.02, 3, 3.3]) P.push(B.w(F, Math.cos(a) * q, Math.sin(a) * q, 0.6)); } B.grid(P, 27, 3, { type: T.WHITE, size: 9, lineK: (k) => (k ? [0.85, 14] : 0) }); B.line(B.w(F, 0, 0, 0.7), B.w(F, 0.9, 1.9, 0.7), 0.95, 6, L.POLY); B.line(B.w(F, 0, 0, 0.7), B.w(F, -2.2, 0.8, 0.7), 0.95, 6, L.POLY); }
  };

  /* The Spar: a street in the air, moored to the first island */
  const spar = (K) => {
    const { B, r, R, gx, gw, pick, plant, dangle, lineUp, mast } = K, i0 = K.islands[0], A = [gx(120) - gw(120) * 1.02, 604, 120], C = [gx(i0[0]) + i0[1] * gw(i0[0]) - 8, 704, i0[0] - 20], n = 44, dir = V.norm(V.sub(C, A)), q = V.norm([dir[2], 0, -dir[0]]), len = V.dist(A, C); B.at(gx(500), 500);
    const w = (s) => 21 + 5 * Math.sin(s * 9) * smooth(0, 0.2, s) + (s > 0.44 && s < 0.6 ? 7 : 0), S = (s) => { const W = w(s); return [[-W, 5], [-W + 5, 12], [W - 5, 12], [W, 5], [W * 0.94, -7], [W * 0.52, -20], [-W * 0.52, -20], [-W * 0.94, -7], [-W, 5]]; }, P = [];
    const at = (s, a, y) => { const p = V.lerp(A, C, s); return [p[0] + q[0] * a, p[1] + y + 34 * 4 * s * (1 - s) * 0.6, p[2] + q[2] * a]; };
    for (let i = 0; i <= n; i++) for (const p of S(i / n)) P.push(at(i / n, p[0], p[1])); B.grid(P, n + 1, 9, { size: 420, types: [T.WHITE, T.DECK, T.WHITE, T.WINDOWS, T.HULL, T.UNDER, T.HULL, T.WINDOWS], tone: 126, lineK: (k) => (k < 8 ? [k === 0 || k === 3 ? 0.95 : 0.8, 300] : 0), lineI: (i) => (i % 4 === 0 ? [0.6, 50] : 0) });
    for (let i = 0; i < 26; i++) { const s = (i + 0.5) / 26, W = w(s), F = B.frame(...at(s, 0, 0), Math.atan2(dir[0], dir[2])); const l = len / 26 * R(0.4, 0.8);
      if (i % 2) B.extr(F, [[-l / 2, -20], [l / 2, -20], [l / 2 - 3, -25 - (i % 5)], [-l / 2 + 3, -25 - (i % 5)]], -W * 0.4, W * 0.4, { type: T.LOUVRE, tone: 150, slope: T.LOUVRE, lw: 0.75, ls: 60 }); else plant(F, R(-0.3, 0.3) * W, -20, 0, R(9, 16));
      for (const k of [-1, 1]) if (r() < 0.5) B.box(F, k > 0 ? W * 0.9 : -W * 0.9 - 4, k > 0 ? W * 0.9 + 4 : -W * 0.9, -9, 2, -l / 2, l / 2, { type: pick([T.PANELS, T.LOUVRE, T.WINDOWS]), tone: 134, lw: 0.65 }); if (r() < 0.6) dangle(at(s, R(-0.6, 0.6) * W, -20), R(10, 90)); }
    for (const k of [-1, 1]) { const e = Array.from({ length: 30 }, (_, i) => at(i / 29, k * (w(i / 29) - 6), 12)); B.rail(e); lineUp(e, 0.6, k * 1.2); } for (let i = 0; i < 5; i++) { const s = R(0.08, 0.92), F = B.frame(...at(s, R(-6, 6), 12), Math.atan2(dir[0], dir[2])); B.box(F, -6, 6, 0, R(10, 30), -9, 9, { type: pick([T.WINDOWS, T.GLASS, T.FLOORS]), lw: 0.65 }); if (r() < 0.5) mast(F, 0, 20, 0, 40); }
    for (const [s, k] of [[0.27, -1], [0.34, 1], [0.7, -1]]) { const p = at(s, k * w(s) * 0.7, -10), W = K.wall(p[2] + 30, k, 6); B.beam(p, [W.o[0], p[1] - 90, W.o[2]], 7, 9, { type: T.PANELS, tone: 128, lw: 0.8 }); }
  };

  /* The Helix: a ramp wound about the second island */
  const helix = (K) => {
    const { B, R, gx, gw, lineUp } = K, [z, k] = K.islands[1], c = [gx(z) + k * gw(z), 0, z], q0 = 55, n = 260, turns = 6.5, P = [], O = []; B.at(c[0], c[2]);
    const S = [[-5, 0], [4.4, 0], [4.4, 1.2], [5.2, 1.2], [5.2, -1.4], [-1, -5], [-5, -3], [-5, 0]]; for (let i = 0; i <= n; i++) { const t = i / n, a = t * turns * TAU, y = 118 + 560 * t; for (const s of S) P.push([c[0] + Math.sin(a) * (q0 + s[0]), y + s[1], c[2] + Math.cos(a) * (q0 + s[0])]); O.push([c[0] + Math.sin(a) * (q0 + 4), y, c[2] + Math.cos(a) * (q0 + 4)]); }
    B.grid(P, n + 1, S.length, { types: [T.DECK, T.WHITE, T.WHITE, T.WHITE, T.HULL, T.HULL, T.PLAIN], size: 160, tone: 122, lineK: (j) => ({ 3: [0.9, 120], 4: [0.75, 50], 5: [0.5, 20], 1: [0.35, 4] }[j] || 0) }); B.rail(O); lineUp(O, 0.75, -1.2); lineUp(O, 0.5, -3.6);
    for (let i = 0; i < n; i += 10) { const a = i / n * turns * TAU, y = 118 + 560 * i / n; B.beam([c[0] + Math.sin(a) * 30, y - 16, c[2] + Math.cos(a) * 30], [c[0] + Math.sin(a) * (q0 + 1), y - 4.4, c[2] + Math.cos(a) * (q0 + 1)], 1.8, 2.4, { lw: 0.55, tone: 130 }); }
  };

  /* The Span: a street begun from the crown of the second island and not yet finished */
  const span = (K) => {
    const { B, r, R, gx, gw, sweep, road, roadTypes, roadLines, lineUp, someone, dangle } = K, [z0, k0] = K.islands[1], o = [gx(z0) + k0 * gw(z0), 0, z0], yaw = -0.06, H = 1246, hw = 6.6, dir = [Math.sin(yaw), 0, Math.cos(yaw)], len = 168;
    const p0 = V.mad([o[0], H, o[2]], dir, 26), p1 = V.add(V.mad(p0, dir, len), [0, 5, 0]), d = (s) => 2.5 + 15 * Math.pow(1 - s, 2.4); B.at(o[0], z0 + 110);
    const D = UC.span = sweep(p0, p1, 34, road(hw, d, 0.55), { types: roadTypes, lineK: roadLines, size: 150 }), F = B.frame(p1[0], p1[1], p1[2], yaw);
    B.box(B.frame(o[0], 0, o[2], yaw), -24, 24, 1236, H, -24, 30, { type: T.PANELS, cap: T.DECK, tone: 122, lw: 0.8, ls: 200 });
    for (const s of [-1, 1]) { const e = Array.from({ length: 41 }, (_, i) => D.at(i / 40 * 0.9, s * (hw - 0.45), 0)); B.rail(e.map((p) => [p[0], p[1] + 0.9, p[2]]), 0.7, 2.4, 0.5); lineUp(e.slice(0, 26), 0.5, s * 1.1); for (let i = 0; i < 6; i++) dangle(D.at(R(0.3, 0.98), s * hw * R(0.5, 0.95), -2.4), R(4, 40)); }
    /* where the paving ends: girders of every length, and the bars that would have held the next pour */
    for (let i = 0; i < 6; i++) { const x = -hw * 0.86 + i * hw * 0.344, l = [9.5, 5.2, 12.4, 7.2, 14.5, 4.2][i]; for (const [w, h, y] of [[1, 0.16, -0.75], [0.2, 1.1, -1.35], [1, 0.16, -2]]) B.beam(B.w(F, x, y, -3), B.w(F, x, y, l), w, h, { tone: 134, lw: 0.6, ls: 60 }); }
    for (const [z, a, b] of [[2.6, -0.92, 0.92], [5, -0.56, 0.6], [8.6, 0.1, 0.6]]) B.beam(B.w(F, a * hw, -1.3, z), B.w(F, b * hw, -1.3, z), 0.7, 0.8, { tone: 130, lw: 0.55, ls: 40 });
    for (let i = 0; i < 44; i++) { const x = R(-1, 1) * hw * 0.96, y = r() < 0.6 ? -0.25 : -1.5, l = R(0.7, 3.4), a = B.w(F, x, y, -0.4), b = B.w(F, x + R(-0.06, 0.06), y + R(-0.05, 0.1), l * 0.6), c = B.w(F, x + R(-0.4, 0.4), y + R(-0.5, 0.7) * l * 0.3, l); B.line(a, b, 0.7, 11, L.POLY); B.line(b, c, 0.7, 11, L.POLY); }
    for (const [x, z, w, l, a] of [[-3.1, 1.6, 0.9, 7, 0.04], [-2, 1.2, 0.8, 6, -0.05], [2.2, 2.6, 0.9, 8, 0.03]]) B.box(B.sub(F, x, -0.62, z, a), -w / 2, w / 2, 0, 0.14, -2.4, l - 2.4, { type: T.WHITE, lw: 0.5, ls: 14 });
    /* stays, gathered at the mast */
    const top = [o[0], H + 138, o[2]]; B.beam([o[0], H - 2, o[2]], top, 3.4, 3.4, { tone: 122, lw: 0.8, ls: 160 });
    for (const s of [-1, 1]) for (let i = 0; i < 7; i++) B.line(D.at(0.24 + i * 0.112, s * (hw + 0.1), 0.6), [top[0], top[1] - i * 3 - 2, top[2]], 0.75, 60, L.CABLE);
    for (const s of [-1, 1]) for (let i = 0; i < 6; i++) B.line(V.mad([o[0] + dir[2] * s * 20, H - 40 - i * 7, o[2] - dir[0] * s * 20], dir, -30), [top[0], top[1] - i * 4 - 2, top[2]], 0.6, 60, L.CABLE);
    /* a derrick holding the next girder out over the drop */
    const G = B.sub(F, -4.3, 0, -9, 0.32), P = (x, y, z) => B.w(G, x, y, z), foot = P(0, 0, 0), head = P(0, 11.5, -0.8), tip = P(0, 13.6, 21); B.box(G, -1.7, 1.7, 0, 0.8, -4.4, 1.6, { type: T.PANELS, tone: 140, lw: 0.6 }); B.box(G, -1.1, 1.1, 0.8, 2.6, -4.2, -2.2, { type: T.LOUVRE, tone: 150, lw: 0.6 });
    for (const x of [-1.4, 1.4]) B.beam(P(x, 0.8, 0), head, 0.42, 0.42, { tone: 160, lw: 0.6 }); B.beam(P(0, 0.8, -4), head, 0.36, 0.36, { tone: 160, lw: 0.55 });
    const J = (u, a, b) => { const p = V.lerp(P(0, 1.4, 0.6), tip, u), q = 1.05 * (1 - Math.abs(u - 0.45) * 1.25); return V.add(p, [G.c * a * q, b * q, -G.s * a * q]); }; for (const [a, b] of [[-0.7, -0.4], [0.7, -0.4], [0, 0.8]]) for (let i = 0; i < 12; i++) B.beam(J(i / 12, a, b), J((i + 1) / 12, a, b), 0.26, 0.26, { tone: 165, lw: 0.5, cast: false });
    for (let i = 0; i < 12; i++) for (const [a, b] of [[[-0.7, -0.4], [0, 0.8]], [[0.7, -0.4], [0, 0.8]], [[-0.7, -0.4], [0.7, -0.4]]]) B.line(J(i / 12, ...(i % 2 ? a : b)), J((i + 1) / 12, ...(i % 2 ? b : a)), 0.6, 16, L.POLY);
    for (const q of [-0.3, 0.3]) B.line(V.add(head, [q, 0, 0]), V.add(tip, [q * 0.5, 0, 0]), 0.6, 30, L.POLY); B.line(head, P(0, 0.9, -9), 0.6, 30, L.POLY);
    const hook = V.add(tip, [0, -9.5, 0]); B.line(tip, hook, 0.75, 34, L.CABLE); const g0 = V.add(hook, [-5.2, -3.4, 1.4]), g1 = V.add(hook, [5.2, -3.1, -1.4]); B.line(hook, V.lerp(g0, g1, 0.14), 0.6, 26, L.POLY); B.line(hook, V.lerp(g0, g1, 0.86), 0.6, 26, L.POLY); for (const [w, h, y] of [[0.9, 0.16, 0.5], [0.2, 1, 0], [0.9, 0.16, -0.5]]) B.beam(V.add(g0, [0, y, 0]), V.add(g1, [0, y, 0]), w, h, { tone: 160, lw: 0.6, cast: false });
    B.line(V.lerp(g0, g1, 0.96), B.w(F, 1.4, 0.9, -2.6), 0.4, 24, L.CABLE); /* the tag line, held by the man at the edge */
    for (let i = 0; i < 9; i++) { const x = R(-0.8, 0.8) * hw, z = -R(14, 44); B.box(B.sub(F, x, 0, z, R(-0.3, 0.3)), -R(0.5, 1), R(0.5, 1), 0, R(0.4, 1.3), -R(0.7, 2.4), R(0.7, 2.4), { type: r() < 0.5 ? T.WHITE : T.PANELS, tone: 140, lw: 0.5 }); }
    /* the rest of it exists only as setting-out lines */
    const go = (s, a, y) => { const q = V.mad(p1, dir, s); return [q[0] + dir[2] * a, q[1] + y - Math.pow(s / 420, 2) * 26, q[2] - dir[0] * a]; }, far = 420;
    for (const [a, y, w] of [[-hw, 1.1, 0.72], [hw, 1.1, 0.72], [-hw * 0.55, -2.6, 0.5], [hw * 0.55, -2.6, 0.5], [0, 0, 0.4]]) for (let i = 0; i < 14; i++) { const u = far * Math.pow(i / 14, 1.5), v = far * Math.pow((i + (a ? 1.02 : 0.6)) / 14, 1.5); B.at(...[0, 2].map((j) => go(u, a, y)[j])); B.line(go(u, a, y), go(v, a, y), w * (1 - i / 26), 110, 0); }
    for (let i = 1; i < 11; i++) { const s = far * Math.pow(i / 11, 1.4), e = 1.8 + 3 * r(); B.at(...[0, 2].map((j) => go(s, 0, 0)[j])); B.line(go(s, -hw - e, 1.1), go(s, hw + e, 1.1), 0.55, 70, 0); B.line(go(s, -hw, 1.1), go(s, -hw * 0.55, -2.6), 0.45, 50, 0); B.line(go(s, hw, 1.1), go(s, hw * 0.55, -2.6), 0.45, 50, 0); B.line(go(s, -hw * 0.55, -2.6), go(s, hw * 0.55, -2.6), 0.45, 50, 0); if (i % 3 === 0) { for (const a of [-3.4, 3.4]) B.line(go(s, a, 6), go(s, a, -R(260, 460)), 0.5, 160, 0); } }
    B.at(o[0], z0 + 110); B.person(D.at(0.928, 2.6, 0), 10, 0, 0); B.person(D.at(0.978, 0.6, 0), 5, 0, 0); B.person(D.at(0.9, -5.2, 0), 2, 1, 0); B.person(D.at(0.893, -4.1, 0), 4, 2, 0); for (let i = 0; i < 16; i++) someone(D.at(R(0.05, 0.72), R(-0.7, 0.7) * hw), yaw, 0.6);
  };

  /* giants on the skyline, seen mostly as pale shapes behind everything */
  const giants = (K) => {
    const { B, r, R, pick, mast, gx } = K, o = { cast: false, tone: 118, lw: 0.85 }, spot = (dx, z, f) => { const x = gx(z) + dx; B.at(x, z); f(B.frame(x, 0, z, R(-0.5, 0.5))); };
    spot(760, 640, (F) => { let q = 215, y = 60; const pr = []; for (let i = 0; i < 13; i++) { const h = 172 - i * 8; pr.push([q, y], [q * 0.955, y + h * 0.82], [q * 1.03, y + h * 0.86], [q * 1.03, y + h * 0.95], [q * 0.93, y + h]); y += h; q *= 0.875; } pr.push([q * 0.4, y + 40], [0, y + 60]); B.lathe(F, pr, 0, TAU, 40, { ...o, type: T.FLOORS, ls: 200 }); mast(F, 0, y + 40, 0, 260); });
    spot(-880, 1580, (F) => { for (const s of [-1, 1]) B.prism(F, [[s * 190, -58], [s * 88, -58], [s * 88, 58], [s * 190, 58]], 60, (x, z) => 1840 + s * 60 - z * 0.7, { ...o, top: [[s * 74, -30], [s * 26, -30], [s * 26, 30], [s * 74, 30]], type: s > 0 ? T.SHARDS : T.RIBS, ls: 900 }); for (const [y, w] of [[520, 124], [940, 90], [1360, 58]]) B.box(F, -w, w, y, y + 44, -34, 34, { ...o, type: T.WINDOWS, base: T.UNDER, ls: 300 }); });
    spot(980, 2380, (F) => { B.lathe(F, [[66, 60], [42, 260], [36, 900], [60, 1090], [250, 1196], [262, 1206], [262, 1228], [246, 1234], [150, 1250], [130, 1330], [70, 1396], [0, 1416]], 0, TAU, 52, { ...o, types: [T.RIBS, T.RIBS, T.HULL, T.HULL, T.WHITE, T.WINDOWS, T.WHITE, T.ROOF, T.WINDOWS, T.GLASS, T.GLASS], ls: 500 }); mast(F, 0, 1400, 0, 300); });
    spot(-820, 3060, (F) => { const P = [], n = 44; for (let i = 0; i <= n; i++) { const t = i / n * 2 - 1, x = t * 460, y = 1560 * (1 - Math.pow(Math.abs(t), 2.3)) + 40, a = Math.atan2(-1560 * 2.3 * Math.pow(Math.abs(t), 1.3) * Math.sign(t), 460), q = lerp(34, 74, Math.abs(t)), nx = -Math.sin(a), ny = Math.cos(a); for (const [u, v] of [[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]]) P.push(B.w(F, x + nx * u * q, y + ny * u * q, v * q * 0.7)); } B.grid(P, n + 1, 5, { ...o, type: T.WINDOWS, types: [T.PANELS, T.WINDOWS, T.PANELS, T.WINDOWS], closedK: true, size: 1200, lineK: (k) => (k < 4 ? [0.85, 800] : 0) }); });
    spot(860, 3700, (F) => { const n = 30, P = []; for (let i = 0; i <= n; i++) { const t = i / n, q = 104 * (1 - 0.62 * t), a = t * 2.1, y = 60 + 1900 * t; for (let k = 0; k <= 4; k++) { const b = a + k * Math.PI / 2 + Math.PI / 4; P.push(B.w(F, Math.cos(b) * q * 1.4, y, Math.sin(b) * q * 1.4)); } } B.grid(P, n + 1, 5, { ...o, type: T.FLOORS, closedK: true, swap: true, size: 1200, lineK: (k) => (k < 4 ? [0.85, 900] : 0), lineI: (i) => (i % 5 === 0 ? [0.6, 170, L.CORNER] : 0) }); mast(F, 0, 1960, 0, 200); });
  };

  /* towers the artist set out in construction lines and never came back to */
  const unfinished = (K) => {
    const { B, r, R, gx, gw, dgx } = K; for (let i = 0; i < 46; i++) {
      const z = r() * K.P, x = gx(z) + r.sign() * (gw(z) * 1.2 + R(200, 1500)), F = B.frame(x, 0, z, Math.round(r() * 4) * Math.PI / 2 + R(-0.2, 0.2)), a = R(34, 74), b = R(34, 74), H = R(700, 1500), e = R(20, 80); B.at(x, z);
      const go = (p, q) => B.line(B.w(F, ...p), B.w(F, ...q), R(0.5, 0.8), 260, L.GUIDE); for (const s of [-1, 1]) for (const t of [-1, 1]) go([s * a, 60, t * b], [s * a, H + e, t * b]);
      const m = r.int(3, 7); for (let k = 1; k <= m; k++) { const y = 60 + (H - 60) * k / m; for (const s of [-1, 1]) { go([-a - e, y, s * b], [a + e, y, s * b]); go([s * a, y, -b - e], [s * a, y, b + e]); } } go([-a, H, -b], [a, H, b]); go([a, H, -b], [-a, H, b]);
    }
  };

  UC.landmarks = [spar, gate, approach, terminus, helix, falls, hanging, giants, unfinished, span];

  /* the monumental stair takes the place of one block of the canyon wall */
  UC.stairBlock = (K, F, w, H) => {
    const { B, r, R, someone, lineUp, tree } = K, flights = 7, y0 = 118, rise = (H - y0) / flights, run = 27, land = 9, a = w / 2 - 14; let z = 26, y = y0; const slope = [];
    for (let i = 0; i < flights; i++) {
      B.extr(F, [[z, y], [z - run, y + rise], [z - run, y - 30], [z, y - 30]], -a, a, { type: T.STEPS, types: [T.STEPS, T.PLAIN, T.PLAIN, T.PLAIN], lw: 0.7, ls: 120, tone: 120 }); slope.push([z, y, z - run, y + rise]); z -= run; y += rise;
      B.box(F, -a, a, y - 8, y, z - land, z, { type: T.WHITE, cap: T.DECK, tone: 122, lw: 0.55, ls: 80 });
      for (let k = 0; k < 60; k++) someone(B.w(F, R(-a + 4, a - 4), y, z - R(1, land - 1)), r() * TAU, 0.3, 0); for (const s of [-1, 1]) { tree(B.w(F, s * a * 0.42, y, z - land / 2), R(7, 10)); B.box(F, s * a * 0.42 - 3, s * a * 0.42 + 3, y, y + 1.1, z - land + 1.5, z - 1.5, { type: T.WHITE, lw: 0.5 }); } z -= land;
    }
    for (const [z0, ya, z1, yb] of slope) for (let k = 0; k < 92; k++) { const t = r(), x = (r() + r() - 1) * (a - 4); for (let j = r.int(1, 4); j--;) { const u = clamp(t + R(-0.04, 0.04), 0, 1); someone(B.w(F, x + R(-1.6, 1.6), lerp(ya, yb, u) + 0.15, lerp(z0, z1, u)), 0, 0); } }
    const top = z; for (const s of [-1, 1]) { const pr = [[30, y0 - 60], [30, y0 + 9], [top, y + 12], [top, y0 - 60]]; B.extr(B.sub(F, s * (a + 6), 0, 0), pr, -6.5, 6.5, { type: T.PLAIN, slope: T.WHITE, ends: T.SHARDS, tone: 116, lw: 0.9, ls: 300 }); for (let i = 0; i < 6; i++) { const t = i / 5.5, G = B.sub(F, s * (a + 6), lerp(y0 + 9, y + 12, t), lerp(30, top, t)); B.box(G, -4, 4, -8, 7, -4, 4, { type: T.SHARDS, lw: 0.7 }); B.lathe(B.sub(G, 0, 7, 0), [[2.6, 0], [1.4, 3], [1.7, 9], [3, 13], [2.4, 17], [0, 18.6]], 0, TAU, 12, { type: T.PLAIN, tone: 132, lw: 0.6 }); } }
    B.box(F, -a - 12, a + 12, -40, y, top - 60, top, { type: T.PANELS, cap: T.DECK, lw: 0.8 });
    for (let i = 0; i < 9; i++) { const x = lerp(-a + 6, a - 6, i / 8); B.lathe(B.sub(F, x, y, top - 14), [[4.6, 0], [4.6, 3], [3.5, 5], [3.1, 58], [4.8, 63], [4.8, 67]], 0, TAU, 16, { type: T.RIBS, tone: 116, lw: 0.55 }); } B.extr(F, [[top - 5, y + 67], [top - 5, y + 82], [top - 40, y + 82], [top - 40, y + 67]], -a - 6, a + 6, { type: T.PANELS, slope: T.UNDER, tone: 118, lw: 0.9, ls: 200 }); B.box(F, -a, a, y, y + 67, top - 60, top - 38, { type: T.DARK, lw: 0.5 });
    B.extr(B.sub(F, 0, 0, top - 22.5, Math.PI / 2), [[-a - 6, y + 82], [a + 6, y + 82], [0, y + 108]], -17.5, 17.5, { type: T.PLAIN, slope: T.PLAIN, lw: 0.6 }); B.r(); B.r(); B.r();
  };
}
