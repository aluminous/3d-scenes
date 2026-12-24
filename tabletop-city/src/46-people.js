// ───────────────────────── people ─────────────────────────
// Walkers keep to the right, wait at the kerb for the green man or for a gap, and sometimes stop to look around. Only those near the
// camera are worked out; everybody else stays where they were last seen, and figures shrink away long before they could pop.
const HIP = 0.92, KNEE = 0.5, ARM = 1.4;
// Built facing +x. aMat.y is the part (which colour it takes), aMat.w the limb (how it moves), uv.x the place of its joint.
function personGeometry(fine) {
  return single(b => {
    const m = (part, limb = 0, tone = 246) => ({ L: LAYER.NONE, tint: [255, 255, 255], seed: part, k: 0, f: limb, tone }), B = b.b;
    // stacked oval rings [x, y, z, rx, rz], closed at both ends
    const tube = (R, n, mt, j = 0) => { const i0 = B.n, k = R.length; for (let q = 0; q < k; q++) { const a = R[Math.max(0, q - 1)], c = R[Math.min(k - 1, q + 1)], dy = c[1] - a[1] || 1e-3, sl = -((c[3] + c[4]) - (a[3] + a[4])) / 2 / dy; for (let i = 0; i <= n; i++) { const t = i / n * TAU, x = Math.cos(t), z = Math.sin(t), l = Math.hypot(1, sl); B.v(R[q][0] + x * R[q][3], R[q][1], R[q][2] + z * R[q][4], x / l, sl / l * Math.sign(dy), z / l, j, 0, mt); } } const up = R[k - 1][1] > R[0][1]; for (let q = 0; q < k - 1; q++) for (let i = 0; i < n; i++) { const a = i0 + q * (n + 1) + i, c = a + n + 1; if (up) { B.t(a, c, a + 1); B.t(a + 1, c, c + 1); } else { B.t(a, a + 1, c); B.t(a + 1, c + 1, c); } } };
    const box = (x0, x1, y0, y1, z, w, mt) => b.box([(x0 + x1) / 2, z], [1, 0], x1 - x0, w, y0, y1, mt);
    if (fine) {
      tube([[0, 1.44, 0, 0.05, 0.055], [0.012, 1.51, 0, 0.062, 0.062], [0.018, 1.56, 0, 0.1, 0.085], [0.015, 1.64, 0, 0.115, 0.1], [0.005, 1.73, 0, 0.1, 0.09], [0, 1.77, 0, 0.02, 0.02]], 8, m(3)); tube([[-0.045, 1.55, 0, 0.075, 0.09], [-0.022, 1.64, 0, 0.115, 0.114], [-0.012, 1.74, 0, 0.115, 0.108], [-0.01, 1.795, 0, 0.065, 0.06], [-0.01, 1.8, 0, 0, 0]], 8, m(4));
      tube([[0, 0.9, 0, 0.1, 0.15], [0, 1.0, 0, 0.108, 0.158], [0, 1.1, 0, 0.105, 0.15], [0.01, 1.3, 0, 0.13, 0.19], [0, 1.41, 0, 0.105, 0.2], [0, 1.465, 0, 0.055, 0.075]], 8, m(1)); tube([[0, 0.83, 0, 0.09, 0.14], [0, 0.92, 0, 0.112, 0.162], [0, 0.96, 0, 0.106, 0.156]], 8, m(2));
      for (const s of [-1, 1]) { const o = s < 0 ? 0 : 1, z = s * 0.088; tube([[0, 0.94, z, 0.085, 0.078], [0.005, 0.72, z, 0.076, 0.07], [0.01, 0.48, z, 0.058, 0.055]], 6, m(2, 1 + o)); tube([[0.01, 0.53, z, 0.058, 0.054], [-0.005, 0.34, z, 0.058, 0.052], [0, 0.07, z, 0.043, 0.04]], 6, m(11, 3 + o)); const i0 = B.n; box(-0.075, 0.18, 0, 0.085, z, 0.095, m(5, 3 + o)); for (let i = i0; i < B.n; i++) B.uv[i * 2] = 0;
        const y = s * 0.24; tube([[0, 1.43, y - s * 0.03, 0.03, 0.03], [0, 1.4, y, 0.062, 0.055], [-0.012, 1.12, y + s * 0.012, 0.047, 0.045]], 5, m(1, 5 + o)); tube([[-0.012, 1.13, y + s * 0.012, 0.047, 0.045], [0.05, 0.9, y + s * 0.005, 0.036, 0.034]], 5, m(1, 5 + o)); tube([[0.045, 0.92, y + s * 0.005, 0.034, 0.028], [0.07, 0.83, y, 0.04, 0.026], [0.078, 0.78, y, 0.012, 0.012]], 5, m(3, 5 + o)); }
      tube([[0, 1.02, 0, 0.118, 0.166], [0, 0.8, 0, 0.16, 0.205], [0.005, 0.54, 0, 0.215, 0.245]], 9, m(7)); tube([[-0.17, 1.0, 0, 0, 0], [-0.175, 1.01, 0, 0.07, 0.11], [-0.185, 1.1, 0, 0.105, 0.14], [-0.18, 1.3, 0, 0.095, 0.135], [-0.155, 1.41, 0, 0.055, 0.1], [-0.15, 1.425, 0, 0, 0]], 7, m(8)); tube([[0, 1.705, 0, 0.2, 0.19], [0, 1.72, 0, 0.2, 0.19], [0, 1.722, 0, 0.125, 0.117], [0, 1.82, 0, 0.105, 0.1], [0, 1.83, 0, 0, 0]], 9, m(9)); tube([[-0.075, 1.36, 0, 0.045, 0.1], [-0.06, 1.55, 0, 0.075, 0.112], [-0.03, 1.7, 0, 0.1, 0.108]], 7, m(10));
    } else {
      tube([[0, 1.48, 0, 0.06, 0.06], [0.01, 1.62, 0, 0.12, 0.11], [0, 1.8, 0, 0.06, 0.06]], 4, m(4)); tube([[0.05, 1.5, 0, 0.055, 0.06], [0.06, 1.62, 0, 0.085, 0.085], [0.04, 1.72, 0, 0.04, 0.05]], 4, m(3)); tube([[0, 0.86, 0, 0.1, 0.16], [0, 1.1, 0, 0.12, 0.2], [0, 1.4, 0, 0.13, 0.27], [0, 1.47, 0, 0.05, 0.08]], 5, m(1)); for (const s of [-1, 1]) tube([[0, 0.94, s * 0.088, 0.095, 0.085], [0.02, 0, s * 0.088, 0.085, 0.055]], 4, m(2, s < 0 ? 1 : 2)); tube([[0, 1.02, 0, 0.118, 0.166], [0.005, 0.54, 0, 0.215, 0.245]], 5, m(7));
    }
  });
}
// a dog, drawn large and shown at half the size of its owner so that its legs swing at the same joints
function dogGeometry() {
  return single(b => {
    const m = (part, limb = 0) => ({ L: LAYER.NONE, tint: [255, 255, 255], seed: part, k: 0, f: limb, tone: 244 }), F = (P, W, H, mt) => { for (let i = 0; i < P.length - 1; i++) { const a = P[i], c = P[i + 1], q = (p, s, u) => [p[0], p[1] + u * p[3 + 0], s * p[2]]; for (const [s0, u0, s1, u1] of [[1, -1, 1, 1], [1, 1, -1, 1], [-1, 1, -1, -1], [-1, -1, 1, -1]]) b.quad(q(a, s0, u0), q(c, s0, u0), q(c, s1, u1), q(a, s1, u1), mt, [0, 0, 0, 0]); } const e = P[0], g = P[P.length - 1]; b.quad([e[0], e[1] - e[3], -e[2]], [e[0], e[1] - e[3], e[2]], [e[0], e[1] + e[3], e[2]], [e[0], e[1] + e[3], -e[2]], mt, [0, 0, 0, 0]); b.quad([g[0], g[1] - g[3], g[2]], [g[0], g[1] - g[3], -g[2]], [g[0], g[1] + g[3], -g[2]], [g[0], g[1] + g[3], g[2]], mt, [0, 0, 0, 0]); };
    F([[-0.75, 1.12, 0.1, 0.12], [-0.55, 1.12, 0.17, 0.2], [0.1, 1.1, 0.17, 0.2], [0.5, 1.16, 0.2, 0.26], [0.68, 1.26, 0.13, 0.18]], 0, 0, m(1)); F([[0.6, 1.4, 0.1, 0.16], [0.72, 1.62, 0.13, 0.15], [0.92, 1.62, 0.13, 0.13], [0.98, 1.56, 0.07, 0.08], [1.18, 1.54, 0.06, 0.06]], 0, 0, m(1)); F([[-1.15, 1.5, 0.03, 0.04], [-0.72, 1.18, 0.05, 0.05]], 0, 0, m(1)); for (const s of [-1, 1]) b.box([0.72, s * 0.11], [1, 0], 0.06, 0.09, 1.74, 1.9, m(1));
    for (const [x, s, l] of [[0.46, -1, 1], [0.46, 1, 2], [-0.58, 1, 1], [-0.58, -1, 2]]) { const i0 = b.b.n; b.box([x, s * 0.12], [1, 0], 0.13, 0.11, 0, 1.0, m(1, l)); for (let i = i0; i < b.b.n; i++) b.b.uv[i * 2] = x; }
  });
}
const CLOTH = { top: [[232, 232, 228], [44, 52, 66], [38, 74, 128], [196, 202, 206], [28, 28, 32], [176, 46, 42], [214, 164, 60], [70, 128, 122], [206, 190, 162], [120, 150, 188], [104, 112, 82], [214, 130, 120], [90, 92, 98], [52, 102, 168], [240, 214, 206]], legs: [[52, 66, 94], [34, 36, 42], [74, 92, 122], [150, 134, 108], [92, 94, 98], [40, 46, 60], [196, 188, 170]], dog: [[52, 40, 32], [190, 150, 100], [226, 220, 206], [38, 38, 40], [146, 96, 58]] };

function makePeople(city, net, X, share, seed, V = walkNet(city, net), folk = [], list = {}) {
  const { W } = V, r = makeRng(seed + 303), D = city.C ? city.C.dens : city.dens, Z = net.zebras, now = () => X.time;
  // ── the lines and gates as flat arrays
  const f32 = n => new Float32Array(n), i32 = (n, v = 0) => new Int32Array(n).fill(v), nw = W.length, nv = W.reduce((s, w) => s + w.p.length, 0), P = f32(nv * 3), Mx = f32(nv * 2), S = f32(nv), v0 = i32(nw), v1 = i32(nw), len = f32(nw), half = f32(nw), closed = new Uint8Array(nw), g0 = i32(nw), g1 = i32(nw), box = f32(nw * 4), live = new Uint8Array(nw), wish = f32(nw), gates = []; let k = 0;
  W.forEach((w, i) => { v0[i] = k; let a = 1e9, b = -1e9, c = 1e9, d = -1e9; w.p.forEach((p, j) => { P.set(p, k * 3); Mx.set(w.m[j], k * 2); S[k++] = w.s[j]; a = Math.min(a, p[0]); b = Math.max(b, p[0]); c = Math.min(c, p[2]); d = Math.max(d, p[2]); }); v1[i] = k - 1; len[i] = w.len; half[i] = w.w; closed[i] = w.closed ? 1 : 0; box.set([(a + b) / 2, w.p[0][1], (c + d) / 2, Math.hypot(b - a, d - c) / 2 + 3], i * 4); g0[i] = gates.length; for (const g of w.gates) { g.id = gates.length; gates.push(g); } g1[i] = gates.length; });
  // ── how many people each line has
  const start = []; let want = 0; const per = W.map(w => { let d = 0; const m = Math.max(1, Math.round(w.len / 40)); for (let i = 0; i < m; i++) { const q = w.p[Math.floor((i + 0.5) / m * (w.p.length - 1))]; d += D(q[0], q[2]) / m; } const q = w.p[w.p.length >> 1], far = lerp(1, 0.4, smooth(850, 1650, V.radius(q[0], q[2]))); return far * (w.kind === 'block' ? 0.024 + 0.40 * d ** 1.25 : w.kind === 'lane' ? 0.085 : w.kind === 'quay' ? 0.05 + 0.075 * w.w * (0.3 + d) : w.kind === 'park' ? 0.07 + 0.06 * d : w.kind === 'plaza' ? 0.2 : w.kind === 'deck' ? 0.07 : 0.03); }); W.forEach((w, i) => want += per[i] * w.len);
  const cut = Math.min(1, 26000 / want) * share; let owed = 0; W.forEach((w, i) => { owed += per[i] * w.len * cut; wish[i] = per[i] * w.len * cut; const n = Math.floor(owed); owed -= n; for (let q = 0; q < n; q++) start.push(i); });
  const N = start.length, wk = i32(N), ix = i32(N), seg = i32(N), ng = i32(N), gt = i32(N, -1), cell = i32(N, -1), cool = i32(N, -1), s = f32(N), dg = f32(N), lf = f32(N), pace = f32(N), rest = f32(N), u = f32(N), way = f32(N * 12), ln = f32(N * 3), coolT = f32(N), react = f32(N), x = f32(N), y = f32(N), z = f32(N), hx = f32(N), hz = f32(N), ph = f32(N), gait = f32(N), size = f32(N), lat = f32(N), dir = new Int8Array(N), mode = new Uint8Array(N), kind = new Uint8Array(N), look = new Uint16Array(N), lists = W.map(() => []), T = f32(5);
  const LOOK = 2048, top = new Uint8Array(LOOK * 4), leg = new Uint8Array(LOOK * 4); for (let i = 0; i < LOOK; i++) { const hot = r() ; top.set([...r.pick(CLOTH.top), Math.floor(r() ** 1.5 * 255)], i * 4); const skirt = r.chance(0.2), pack = r.chance(0.17), hat = r.chance(0.1), long = r.chance(0.34), bare = r.chance(0.22); leg.set([...r.pick(CLOTH.legs), r.int(0, 7) + skirt * 8 + pack * 16 + hat * 32 + long * 64 + (bare || (skirt && hot < 0.7)) * 128], i * 4); }

  // point on a line: position, and the direction in which its length runs
  const at = (w, d, lat, a) => { let i = seg[a]; if (i < v0[w] || i >= v1[w]) i = v0[w]; while (i > v0[w] && d < S[i]) i--; while (i < v1[w] - 1 && d > S[i + 1]) i++; seg[a] = i; const q = i * 3, e = q + 3, l = S[i + 1] - S[i] || 1, f = clamp((d - S[i]) / l, 0, 1), m = i * 2; T[0] = P[q] + (P[e] - P[q]) * f + lat * (Mx[m] + (Mx[m + 2] - Mx[m]) * f); T[1] = P[q + 1] + (P[e + 1] - P[q + 1]) * f; T[2] = P[q + 2] + (P[e + 2] - P[q + 2]) * f + lat * (Mx[m + 1] + (Mx[m + 3] - Mx[m + 1]) * f); T[3] = (P[e] - P[q]) / l; T[4] = (P[e + 2] - P[q + 2]) / l; };
  // the next gate ahead, or the end of an open line
  const aim = (a, d) => { ahead(a, d); const L = len[wk[a]]; if (closed[wk[a]] && dg[a] < 1e5) { if (dg[a] < -L / 2) dg[a] += L; else if (dg[a] > L) dg[a] -= L; } };
  const ahead = (a, d) => { const w = wk[a], A = g0[w], B = g1[w]; ng[a] = -1; if (dir[a] > 0) { for (let g = A; g < B; g++) if (gates[g].s > d + 0.01) { ng[a] = g; dg[a] = gates[g].s - s[a]; return; } if (closed[w] && B > A) { ng[a] = A; dg[a] = gates[A].s + len[w] - s[a]; return; } dg[a] = closed[w] ? 1e6 : len[w] - s[a]; } else { for (let g = B - 1; g >= A; g--) if (gates[g].s < d - 0.01) { ng[a] = g; dg[a] = s[a] - gates[g].s; return; } if (closed[w] && B > A) { ng[a] = B - 1; dg[a] = s[a] + len[w] - gates[B - 1].s; return; } dg[a] = closed[w] ? 1e6 : s[a]; } };
  const enter = (a, w) => { wk[a] = w; ix[a] = lists[w].length; lists[w].push(a); }, leave = a => { const l = lists[wk[a]], b = l.pop(); if (b !== a) { l[ix[a]] = b; ix[b] = ix[a]; } };
  // how far from the middle of a line a group likes to walk; larger ones keep closer to it, or some of them would walk in the walls of the houses
  const WIDE = [0.34, 0.63, 0.6, 0.9, 0.52], aside = (a, w) => Math.max(0, half[w] - (WIDE[kind[a]] - WIDE[0])) * lf[a];
  start.forEach((w, a) => { enter(a, w); s[a] = r() * len[w]; dir[a] = r.chance(0.5) ? 1 : -1; lf[a] = r.range(0.12, 1); pace[a] = r.range(1.1, 1.62); size[a] = 1.1 * r.range(0.94, 1.05); ph[a] = r() * TAU; gait[a] = pace[a] / 1.32; look[a] = r.int(0, LOOK - 1); react[a] = r.range(0.2, 1.7); const q = r(); kind[a] = q < 0.6 ? 0 : q < 0.85 ? 1 : q < 0.92 ? 2 : q < 0.96 ? 3 : 4; if (kind[a]) pace[a] *= 0.88; if (kind[a] === 4 && W[w].kind === 'block' && r.chance(0.6)) kind[a] = 0; lat[a] = dir[a] * aside(a, w); at(w, s[a], lat[a], a); x[a] = T[0]; y[a] = T[1]; z[a] = T[2]; hx[a] = T[3] * dir[a]; hz[a] = T[4] * dir[a]; aim(a, s[a]); });
  const figures = start.reduce((n, _, a) => n + [1, 2, 2, 3, 1][kind[a]], 0);

  // ── what stands in the way along each line: how far on, how far to the side, how wide, how long; people step aside in time
  const found = W.map(() => []), stands = (x, y, z, wide, long) => { let k = -1; for (let i = 0; i < 2; i++) { const b = V.nearest(x, y, z, 4.6, k); if (!b) return; k = b.w; if (b.d < half[k] + wide + 1.2) found[k].push([b.s, b.e * b.d, wide, long]); } };
  for (const [k, wide, long] of [['lamp', 0.12, 0.12], ['banner', 0.12, 0.12], ['post', 0.12, 0.12], ['mast', 0.16, 0.16], ['mastL', 0.16, 0.16], ['stand', 0.1, 0.1], ['bench', 0.45, 0.95], ['cafe', 1.1, 1.1], ['stop', 0.75, 2.1], ['kiosk', 1.6, 1.6]]) for (const o of list[k] || []) stands(o.x, o.y + 0.05, o.z, wide, long); for (const t of city.trees) stands(t[0], (t[5] ?? 0.3) + 0.2, t[1], 0.27 * t[2], 0.27 * t[2]);
  const t0 = i32(nw), t1 = i32(nw), TH = f32(found.reduce((n, l) => n + l.length, 0) * 4); { let n = 0; found.forEach((l, i) => { l.sort((a, b) => a[0] - b[0]); t0[i] = n; for (const v of l) TH.set(v, n++ * 4); t1[i] = n; }); }
  const dodge = (a, w, want) => {
    let lo = t0[w], hi = t1[w]; if (lo === hi) return want; const q = s[a], d = dir[a]; while (lo < hi) { const m = (lo + hi) >> 1; if (TH[m * 4] < q - 4.6) lo = m + 1; else hi = m; }
    // the first free spot to one side
    const side = (x, k) => { for (let n = 0; n < 5; n++) { let hit = false; for (let i = lo * 4, e = t1[w] * 4; i < e && TH[i] < q + 4.6; i += 4) { const o = (TH[i] - q) * d, r = TH[i + 2] + WIDE[kind[a]], l = TH[i + 3]; if (o < l + 2.4 && o > -l - 0.3 && Math.abs(x - TH[i + 1]) < r - 1e-3) { x = TH[i + 1] + k * r; hit = true; } } if (!hit) break; } return x; };
    const up = side(want, 1); if (up === want) return want; const dn = side(want, -1), near = up - want < want - dn ? up : dn, other = near === up ? dn : up, x = Math.abs(near) <= half[w] || Math.abs(near) <= Math.abs(other) ? near : other; return Math.abs(x) > half[w] + 1.2 ? want : x;
  };

  // ── crossing the street
  const free = (z0, side, m) => { const q = Z[z0]; for (let i = 0; i < m; i++) if (X.cellCar[q.cell + (side < 0 ? i : q.m - 1 - i)]) return false; return true; };
  const allowed = (a, g, need) => {
    const q = Z[g.z], J = net.junctions[q.J], t = now(); if (q.sig) { const p = (((t - J.off) % CYCLE) + CYCLE) % CYCLE, from = q.g ? 0 : J.ga + AMBER + CLEAR, long = q.g ? J.ga : J.gb, e = p - from, f = e > CYCLE - 1.5 ? e - CYCLE : e < -CYCLE + 1.5 ? e + CYCLE : e; if (f > -1.2 && f < 2.4) X.want[g.z] = t; return e > react[a] && e < long && long - e + 3.4 > need && free(g.z, g.side, 1); }
    X.want[g.z] = t; return t - X.held[g.z] > 4 && free(g.z, g.side, q.m);
  };
  const begin = (a, g) => {                             // lay the way through a gate: here, kerb, far kerb, there
    const w = wk[a], v = g.to, o = a * 12; at(w, g.s, lat[a], a); const x0 = T[0], y0 = T[1], z0 = T[2], tx = T[3] * dir[a], tz = T[4] * dir[a]; way[o] = x0; way[o + 1] = y0; way[o + 2] = z0; let cx, cz; seg[a] = -1; at(v, g.ts, 0, a); if (g.z >= 0) { const q = Z[g.z]; cx = -g.side * q.d[0]; cz = -g.side * q.d[1]; } else { cx = T[0] - x0; cz = T[2] - z0; const l = Math.hypot(cx, cz); if (l < 1.5) { cx = tx; cz = tz; } else { cx /= l; cz /= l; } }
    const f = T[3] * cx + T[4] * cz, d = !closed[v] && g.ts < 0.5 ? 1 : !closed[v] && g.ts > len[v] - 0.5 ? -1 : f > 0.35 ? 1 : f < -0.35 ? -1 : r.chance(0.5) ? 1 : -1; seg[a] = -1; at(v, g.ts, d * aside(a, v), a); way[o + 9] = T[0]; way[o + 10] = T[1]; way[o + 11] = T[2];
    if (g.z >= 0) { const q = Z[g.z], lz = (0.12 + 0.88 * lf[a]) * (q.deep - 0.4), road = b => W[b].kind === 'lane' || W[b].kind === 'deck', back = b => road(b) ? -0.95 : 0.4, h1 = q.half + back(w) + (road(w) ? 0 : r() * 1.5), h2 = q.half + back(v), px = q.x - cz * lz, pz = q.z + cx * lz; way[o + 3] = px - cx * h1; way[o + 4] = W[w].kind === 'deck' ? q.y + 0.05 : y0; way[o + 5] = pz - cz * h1; way[o + 6] = px + cx * h2; way[o + 7] = W[v].kind === 'deck' ? q.y + 0.05 : T[1]; way[o + 8] = pz + cz * h2; } else for (let i = 0; i < 3; i++) { way[o + 3 + i] = way[o + i]; way[o + 6 + i] = way[o + 9 + i]; }
    for (let i = 0; i < 3; i++) { const p = o + i * 3; ln[a * 3 + i] = Math.hypot(way[p + 3] - way[p], way[p + 5] - way[p + 2]); } u[a] = 0; mode[a] = 1; gt[a] = g.id; dirNext[a] = d;
  }, dirNext = new Int8Array(N);
  const arrive = a => { const g = gates[gt[a]]; if (cell[a] >= 0) { X.cellPed[cell[a]]--; cell[a] = -1; } leave(a); enter(a, g.to); s[a] = g.ts; dir[a] = dirNext[a]; lat[a] = dir[a] * aside(a, g.to); mode[a] = 0; cool[a] = g.mate; coolT[a] = now() + 30; gt[a] = -1; seg[a] = -1; aim(a, s[a]); };
  const choose = (a, g) => { if (!live[g.to] || (g.id === cool[a] && now() < coolT[a])) return false; let p = g.p; if (g.z >= 0) { const q = Z[g.z], c = -g.side * (q.d[0] * T[3] + q.d[1] * T[4]) * dir[a]; p = c > 0.5 ? 0.52 : c > -0.4 ? 0.27 : 0.03; } return r() < p * clamp((wish[g.to] + 1) / (lists[g.to].length + 1), 0.3, 2); };

  // ── one step in time for one walker
  // a part of the turn towards a direction; an about-turn goes by way of the side, or those beside the first would change places at once
  const turn = (a, ax, az, f) => { const px = hx[a], pz = hz[a]; if (px * ax + pz * az < 0) { const k = px * az - pz * ax < 0 ? -1 : 1; ax = -pz * k; az = px * k; } const nx = px + (ax - px) * f, nz = pz + (az - pz) * f, l = Math.hypot(nx, nz) || 1; hx[a] = nx / l; hz[a] = nz / l; };
  const step = (a, dt) => {
    const w = wk[a]; let tx, ty, tz, still = false;
    if (!mode[a]) {
      if (rest[a] > 0) { rest[a] -= dt; still = true; } else {
        const m = pace[a] * dt; lat[a] += clamp(dodge(a, w, dir[a] * aside(a, w)) - lat[a], -m * 0.8, m * 0.8); s[a] += dir[a] * m; dg[a] -= m; if (r() < dt * (kind[a] === 4 ? 0.03 : W[w].kind === 'quay' ? 0.012 : 0.006)) rest[a] = r.range(2, W[w].kind === 'quay' ? 16 : 8);
        for (let i = 0; i < 4 && dg[a] <= 0; i++) { const g = ng[a] >= 0 ? gates[ng[a]] : null; if (!g) { dir[a] = -dir[a]; s[a] = clamp(s[a], 0, len[w]); aim(a, s[a]); break; } const e = g.s; at(w, e, 0, a); if (choose(a, g)) { begin(a, g); break; } if (closed[w]) { if (s[a] >= len[w]) s[a] -= len[w]; else if (s[a] < 0) s[a] += len[w]; } aim(a, e); if (!closed[w] && ng[a] < 0 && dg[a] <= 0) { dir[a] = -dir[a]; s[a] = clamp(s[a], 0, len[w]); aim(a, s[a]); break; } }
        if (closed[w]) { if (s[a] >= len[w]) s[a] -= len[w]; else if (s[a] < 0) s[a] += len[w]; }
      }
      if (!mode[a]) { at(w, s[a], lat[a], a); tx = T[0]; ty = T[1]; tz = T[2]; }
    }
    if (mode[a]) {
      const g = gates[gt[a]], o = a * 12, l = a * 3, a1 = ln[l], a2 = a1 + ln[l + 1], a3 = a2 + ln[l + 2]; let v = pace[a], d = u[a];
      if (g.z >= 0 && mode[a] === 1) { if (d >= a1 - 0.01) { const q = Z[g.z], J = net.junctions[q.J], vc = Math.min(2.3, Math.max(v * 1.1, q.sig ? ln[l + 1] / ((q.g ? J.ga : J.gb) + 1.2) : 0)); if (allowed(a, g, ln[l + 1] / vc)) { mode[a] = 2; way[o + 1] = vc; } else { v = 0; still = true; } } else if (d + v * dt > a1) v = (a1 - d) / dt; } else if (mode[a] === 2) v = d < a2 ? way[o + 1] : v;
      let e = d + v * dt; if (mode[a] === 2) { const q = Z[g.z], c = e - a1 - (ln[l + 1] - 2 * q.half) / 2, j = c > 0 && c < 2 * q.half && e < a2 ? q.cell + (g.side < 0 ? Math.min(q.m - 1, Math.floor(c / q.size)) : Math.max(0, q.m - 1 - Math.floor(c / q.size))) : -1; if (j !== cell[a]) { const j2 = j + (g.side < 0 ? 1 : -1); if (j >= 0 && (X.cellCar[j] || (j2 >= q.cell && j2 < q.cell + q.m && X.cellCar[j2]))) { e = d; still = true; } else { if (cell[a] >= 0) X.cellPed[cell[a]]--; if (j >= 0) X.cellPed[j]++; cell[a] = j; } } }
      u[a] = e; if (e >= a3) { const g2 = g; tx = way[o + 9]; ty = way[o + 10]; tz = way[o + 11]; arrive(a); void g2; } else { const i = e < a1 ? 0 : e < a2 ? 1 : 2, b = i === 0 ? 0 : i === 1 ? a1 : a2, f = (e - b) / (ln[l + i] || 1), q = o + i * 3; tx = way[q] + (way[q + 3] - way[q]) * f; tz = way[q + 2] + (way[q + 5] - way[q + 2]) * f; ty = i !== 1 || g.z < 0 ? lerp(way[q + 1], way[q + 4], f) : cell[a] >= 0 ? Z[g.z].y + 0.05 : f < 0.5 ? way[o + 4] : way[o + 7]; }
    }
    // the figure follows its place with a little inertia, which rounds every corner; it may hurry, but it never leaps
    const px = x[a], pz = z[a], f = Math.min(1 - Math.exp(-dt / 0.2), 3 * dt / (Math.hypot(tx - px, tz - pz) || 1)); x[a] += (tx - px) * f; z[a] += (tz - pz) * f; y[a] += (ty - y[a]) * (1 - Math.exp(-dt / 0.07)); const dx = x[a] - px, dz = z[a] - pz, l = Math.hypot(dx, dz), v = l / dt, e = 1 - Math.exp(-dt / 0.13);
    if (still && v < 0.25) { let ax = hx[a], az = hz[a]; if (mode[a]) { const g = gates[gt[a]], q = Z[g.z]; ax = -g.side * q.d[0]; az = -g.side * q.d[1]; } else if (rest[a] > 0) { const i = a & 1 ? 1 : -1; at(w, s[a], 0, a); ax = -T[4] * i; az = T[3] * i; } turn(a, ax, az, e * 0.4); } else if (v > 0.2) turn(a, dx / l, dz / l, e);
    ph[a] += l * 4.05 / size[a]; if (ph[a] > 1000) ph[a] -= 150 * TAU; gait[a] += (Math.min(1.25, v / 1.32) - gait[a]) * e;
  };

  // ── drawing
  const mesh = (geo, n) => { const g = new THREE.InstancedBufferGeometry(); for (const a in geo.attributes) g.setAttribute(a, geo.attributes[a]); g.setIndex(geo.index); g.boundingSphere = geo.boundingSphere; const put = (T, n1, norm) => { const a = new THREE.InstancedBufferAttribute(new T(n * n1), n1, norm); a.setUsage(THREE.DynamicDrawUsage); return a; }; g.setAttribute('iA', put(Float32Array, 4)); g.setAttribute('iB', put(Float32Array, 4)); g.setAttribute('iC', put(Uint8Array, 4, true)); g.setAttribute('iD', put(Uint8Array, 4, true)); g.instanceCount = 0; return { g, n, i: 0, A: g.attributes.iA.array, B: g.attributes.iB.array, C: g.attributes.iC.array, D: g.attributes.iD.array }; };
  const F = new THREE.Frustum(), M4 = new THREE.Matrix4(), acc = f32(nw), active = [], shown = []; let sets = null, tickN = 0, reach = 0; const woke = [1e9, 0, 0];
  const figure = (m, px, py, pz, sz, ax, az, phase, gt, l) => { if (m.i >= m.n) return; const i = m.i++ * 4, l4 = l * 4; m.A[i] = px; m.A[i + 1] = py; m.A[i + 2] = pz; m.A[i + 3] = sz; m.B[i] = ax; m.B[i + 1] = az; m.B[i + 2] = phase; m.B[i + 3] = gt; for (let q = 0; q < 4; q++) { m.C[i + q] = top[l4 + q]; m.D[i + q] = leg[l4 + q]; } };
  const draw = (a, e, pl) => {
    const px = x[a], py = y[a], pz = z[a], d2 = (px - e.x) ** 2 + (py - e.y) ** 2 + (pz - e.z) ** 2; if (d2 > reach * reach) return; for (const q of pl) if (q.normal.x * px + q.normal.y * (py + 1) + q.normal.z * pz + q.constant < -2.5) return;
    const d = Math.sqrt(d2), near = d < sets.near, m = near && sets.fine.i < sets.fine.n - 3 ? sets.fine : sets.plain, l = Math.hypot(hx[a], hz[a]) || 1, ax = hx[a] / l, az = hz[a] / l, k = size[a] * smooth(reach, reach * 0.72, d), t = kind[a], L = look[a], put = (side, on, sc, q, ps) => figure(m, px - az * side + ax * on, py, pz + ax * side + az * on, k * sc, ax, az, ph[a] * ps + q, gait[a], (L + q * 677) % LOOK);
    if (t === 0) put(0, 0, 1, 0, 1); else if (t === 1) { put(-0.36, 0, 1, 0, 1); put(0.36, 0.06, 0.95, 1, 1.04); } else if (t === 2) { put(-0.3, 0, 1, 0, 1); put(0.34, 0.08, 0.64, 2, 1.5); } else if (t === 3) { put(-0.62, 0, 1, 0, 1); put(0.02, -0.12, 0.96, 1, 1.02); put(0.64, 0.05, 1.02, 3, 0.98); } else { put(-0.1, 0, 1, 0, 1); if (d < 260 && sets.dog.i < sets.dog.n) { const c = CLOTH.dog[L % 5], i = sets.dog.i * 4; figure(sets.dog, px - az * 0.5 + ax * 0.75, py, pz + ax * 0.5 + az * 0.75, k * (0.34 + (L % 7) * 0.022), ax, az, ph[a] * 2.2, gait[a] * 1.1, 0); sets.dog.C.set(c, i); } }
  };
  return {
    N, W, V, figures: figures + folk.length, lists, step, live, mode, cell, x, y, z, s, wk, gates, active, wish, kind, gt, u, rest,
    build(mats, group) { const add = (geo, n) => { const m = mesh(geo, n); m.mesh = new THREE.Mesh(m.g, mats.walker); m.mesh.frustumCulled = false; m.mesh.userData = { depth: mats.walkerD, mover: true }; group.add(m.mesh); return m; }; sets = { near: 125, fine: add(personGeometry(true), 900), plain: add(personGeometry(false), 9000), dog: add(dogGeometry(), 60) }; },
    // wake the lines near the camera and let the others rest
    wake(e, far) { reach = far; active.length = 0; for (let w = 0; w < nw; w++) { const b = w * 4, d = Math.hypot(box[b] - e.x, box[b + 1] - e.y, box[b + 2] - e.z), on = d < far + box[b + 3] + (live[w] ? 40 : 0); if (on) { if (!live[w]) { live[w] = 1; acc[w] = 0; } active.push(w); } else if (live[w]) { live[w] = 0; const l = lists[w]; for (let i = l.length - 1; i >= 0; i--) if (mode[l[i]]) { const a = l[i]; arrive(a); at(wk[a], s[a], lat[a], a); x[a] = T[0]; y[a] = T[1]; z[a] = T[2]; } } } },
    update(cam, dt) {
      const e = cam.position; if (tickN++ % 12 === 0 || Math.abs(e.x - woke[0]) + Math.abs(e.y - woke[1]) + Math.abs(e.z - woke[2]) > 50) { woke[0] = e.x; woke[1] = e.y; woke[2] = e.z; this.wake(e, 800 * 0.2493 / Math.tan(cam.fov * Math.PI / 360)); } if (sets) for (const k of ['fine', 'plain', 'dog']) sets[k].i = 0; M4.multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse); F.setFromProjectionMatrix(M4); const pl = F.planes.slice(0, 4);
      shown.length = 0; for (const w of active) {
        const l = lists[w], b = w * 4, d = Math.hypot(box[b] - e.x, box[b + 1] - e.y, box[b + 2] - e.z) - box[b + 3]; let seen = d < reach; if (seen) for (const q of pl) if (q.normal.x * box[b] + q.normal.y * box[b + 1] + q.normal.z * box[b + 2] + q.constant < -box[b + 3] - 32) { seen = false; break; }   // 32 m: how far those on a crossing get away from the line they come from
        const every = !seen ? 6 : d < 190 ? 1 : d < 420 ? 2 : 4; acc[w] += dt; if ((tickN + w) % every === 0 && acc[w] > 0) { const t = Math.min(acc[w], 0.25); acc[w] = 0; for (let i = l.length - 1; i >= 0; i--) step(l[i], t); } if (seen && sets) shown.push(w);
      }
      // only now that all have moved, or those who change to a line that was listed before would be missing
      for (const w of shown) for (const a of lists[w]) draw(a, e, pl);
      // those who sit or stand about
      if (sets) for (const o of folk) { const px = o[0], py = o[1], pz = o[2], d = Math.hypot(px - e.x, py - e.y, pz - e.z), far = Math.min(reach, 420); if (d > far) continue; let out = false; for (const q of pl) if (q.normal.x * px + q.normal.y * (py + 1) + q.normal.z * pz + q.constant < -2.5) { out = true; break; } if (!out) figure(d < sets.near && sets.fine.i < sets.fine.n - 3 ? sets.fine : sets.plain, px, py, pz, o[7] * smooth(far, far * 0.72, d), o[3], o[4], 0, o[5], o[6]); }
      if (sets) for (const k of ['fine', 'plain', 'dog']) { const m = sets[k]; m.g.instanceCount = m.i; m.mesh.visible = m.i > 0; if (m.i) for (const n of ['iA', 'iB', 'iC', 'iD']) { const q = m.g.attributes[n]; q.clearUpdateRanges(); q.addUpdateRange(0, m.i * 4); q.needsUpdate = true; } }
    }
  };
}
