// ───────────────────────── traffic ─────────────────────────
// Every vehicle follows the one ahead of it. Before a junction it asks for its turn: that needs a green light, a path that nobody else
// is using, a crossing without people on it, and room to leave on the other side. Nothing ever appears or disappears in view.
const VEHICLE = [[5.4, 2.3, 1], [6.4, 1.9, 0.94], [13.2, 1.25, 0.86], [10, 1.35, 0.86]];   // length, pull, pace of: car, van, bus, lorry
const TICK = 0.1;

function makeTraffic(city, net, share, seed) {
  const T = net, n = T.n, r = makeRng(seed + 5), { len, v: pace, next, gate, lane, J: jun, grp, prio, stage, from, to, cf0, cfN, cfT, cfB, zi, zo, zr, div, outs, out0, outN } = T;
  // ── who drives where at the start
  const start = []; let owed = 0; const mix = t => T.fast[t] ? [[0, 72], [1, 12], [2, 3], [3, 13]] : T.big[t] === 2 ? [[0, 86], [1, 8], [2, 4], [3, 3]] : T.big[t] ? [[0, 88], [1, 9], [2, 0.6], [3, 1.6]] : [[0, 80], [1, 20]];
  for (let t = 0; t < n; t++) { if (!lane[t] || !T.want[t] || (!outN[t] && next[t] < 0)) continue; owed += T.want[t] * len[t] * share; let k = Math.floor(owed), room = Math.floor(len[t] / (T.big[t] ? 9.5 : 8)); k = Math.min(k, room); owed = Math.min(owed - k, 3); for (let i = 0; i < k; i++) { const kind = T.port[t] ? 3 : r.weighted(mix(t)), L = VEHICLE[kind][0], s = len[t] * (i + r.range(0.25, 0.9)) / k; start.push([t, Math.min(len[t] - 0.5, Math.max(s, L * 0.6)), kind]); } }
  const N = start.length, F = m => new Float32Array(m), I = (m, x = -1) => new Int32Array(m).fill(x), tr = I(N), nx = I(N), pr = I(N), p2 = I(N), k1 = I(N), lane0 = I(N), lead = I(N), ahead = I(N), behind = I(N), hc = I(N * 4), hd = F(N * 4), ok = new Uint8Array(N), kind = new Uint8Array(N), brake = new Uint8Array(N), blink = new Int8Array(N), s = F(N), v = F(N), v0 = F(N), ds = F(N), L = F(N), pull = F(N), fac = F(N), wait = F(N), since = F(N), lat = F(N), latT = F(N).fill(9), done = I(N), dwell = F(N), halt = net.stop || F(n);
  // claim: whose turn it is, for each phase of a junction; hold: for whom a place in a lane is kept free
  const first = I(n), last = I(n), out = I(n), count = new Uint16Array(n), pend = new Uint16Array(n), res = F(n), cellCar = new Uint8Array(net.cells + 1), cellPed = new Uint8Array(net.cells + 1), cellZ = I(net.cells + 1), want = new Float64Array(net.zebras.length).fill(-9), held = new Float64Array(net.zebras.length).fill(-9), nj = net.junctions.length, sig = new Uint8Array(nj * 2), claim = I(nj * 2), claimK = I(nj * 2), hold = I(n), due = k => jun[k] * 2 + (grp[k] > 0 ? 1 : 0); net.zebras.forEach((z, i) => cellZ.fill(i, z.cell, z.cell + z.m));
  let time = 0, ticks = 0;

  // ── signals: state 2 green, 1 amber, 0 red, for the main road and for the side road
  const signals = t => { for (let j = 0; j < nj; j++) { const g = net.junctions[j]; if (!g.sig) continue; const p = (((t - g.off) % CYCLE) + CYCLE) % CYCLE, b = g.ga + AMBER + CLEAR; sig[j * 2] = p < g.ga ? 2 : p < g.ga + AMBER ? 1 : 0; sig[j * 2 + 1] = p < b ? 0 : p < b + g.gb ? 2 : p < b + g.gb + AMBER ? 1 : 0; } };

  // ── the way ahead
  const choose = c => {
    const t = tr[c], m = outN[t]; if (!m) { nx[c] = next[t]; return; } let sum = 0, pick = -1; const big = kind[c] > 1;
    for (let i = 0; i < m; i++) { const k = outs[out0[t] + i], q = to[k], tn = T.turn[k]; let w = tn === 0 ? 1 : tn === 1 ? 0.42 : tn === -1 ? 0.34 : 0.02; if (T.dead[q]) w = 1e-6; else { const want = T.want[q] * len[q] * share; const f = (want + 0.5) / (count[q] + 0.5); w *= clamp(f < 1 ? f * f : f, 0.02, 3); if (big) w *= (T.big[q] === 2 ? 1 : T.big[q] ? 0.12 : 0.002) * (tn === 1 ? 0.15 : 1); } sum += w; if (r() * sum < w) pick = k; } nx[c] = pick;
  };
  const enter = (c, t) => { const o = first[t]; ahead[c] = o; behind[c] = -1; if (o >= 0) behind[o] = c; else last[t] = c; first[t] = c; count[t]++; tr[c] = t; };
  const leave = c => { const t = tr[c], a = ahead[c], b = behind[c]; if (a >= 0) behind[a] = b; else last[t] = b; if (b >= 0) ahead[b] = a; else first[t] = a; count[t]--; };
  start.sort((a, b) => a[0] - b[0] || b[1] - a[1]); start.forEach(([t, x, k], c) => { kind[c] = k; L[c] = VEHICLE[k][0]; pull[c] = VEHICLE[k][1] * r.range(0.9, 1.1); fac[c] = VEHICLE[k][2] * r.range(0.9, 1.1); s[c] = x; v[c] = pace[t] * 0.8; since[c] = 1e4; enter(c, t); choose(c); });

  // ── junction rules
  const cells = (code, k) => { const i = code >> 6, j = i + (code & 63); for (let q = i; q <= j; q++) cellCar[q] += k; };
  // a crossing stays reserved for c until it has gone another x metres
  const keep = (c, code, x) => { cells(code, 1); for (let i = c * 4, e = i + 4; i < e; i++) if (hc[i] < 0 || i === e - 1) { if (hc[i] >= 0) cells(hc[i], -1); hc[i] = code; hd[i] = x; return; } }, drop = (c, code) => { for (let i = c * 4 + 3; i >= c * 4; i--) if (hc[i] === code) { cells(code, -1); hc[i] = -1; return; } };
  const people = (code, c) => { const i = code >> 6, j = i + (code & 63), z = cellZ[i], Z = net.zebras[z], a = Math.max(Z.cell, i - 2), b = Math.min(Z.cell + Z.m - 1, j + 2); for (let q = a; q <= b; q++) if (cellPed[q]) return true; if (time - want[z] < 0.35) { if (Z.sig || wait[c] < 5) return true; held[z] = time; } return false; };
  const tail = k => { const o = out[k]; if (o < 0) return 1e9; if (pr[o] === k) return len[k] + s[o] - L[o]; if (p2[o] === k) return len[k] + len[pr[o]] + s[o] - L[o]; return 1e9; };
  // the last one that left lane t for another way stands inside the junction, where c could not get past it: then c does not drive in either, for others may need that room before anybody can move on
  const heldUp = (c, k, t) => { const w = out[t]; return w >= 0 && w !== c && lane0[w] === t && k1[w] !== k && v[w] < 0.3 && since[w] - L[w] < div[k1[w]]; };
  function grant(c, K, D) {
    const j = jun[K], g = grp[K]; if (g >= 0 && sig[j * 2 + g] !== 2) return false; const q = to[K];
    if (stage[K] === 0) { const o = first[q], h = hold[q], room = (o < 0 ? len[q] : s[o] - L[o] + Math.min(18, v[o] * 1.5)) - res[q] - (h >= 0 && h !== c && wait[h] > 22 && nx[h] >= 0 && to[nx[h]] === q ? L[h] + 2 : 0); if (room < Math.min(L[c] + 1.5, len[q] - 0.5)) return false; }
    const J2 = due(K), h1 = claim[J2], ck = stage[K] > 0 || h1 < 0 || h1 === c || (g >= 0 && wait[h1] < 44 && to[claimK[J2]] !== q) ? -1 : claimK[J2], mine = (stage[K] ? !net.junctions[j].sig && wait[c] > 12 : h1 === c && (g < 0 || wait[c] > 44)) ? 9 : prio[K];   // once it is its turn, the others hold back
    const left = stage[K] === 0 && T.turn[K] < 0, stuck = stage[K] > 0 && wait[c] > 60;   // whoever still gets stuck goes past others that stand still as well
    for (let i = cf0[K], e = i + cfN[K]; i < e; i++) {
      const k = cfT[i], B = cfB[i]; if (pend[k] || k === ck) return false; const o = first[k]; if ((o >= 0 && s[o] - L[o] < B && !(stuck && wait[o] > 30)) || tail(k) < B) return false;
      if (left && T.turn[k] < 0 && stage[k] && count[k - 1] + pend[k - 1]) return false;   // two that turn left must not meet inside if they cannot pass each other: another one waits there for the second stage of its way
      // give way to a vehicle with priority that is about to arrive
      if (prio[k] > mine && stage[k] === 0) { let a = last[from[k]]; for (let h = 0; h < 2 && a >= 0; h++, a = behind[a]) { if (v[a] < 0.6 && wait[a] > 1.5) break; if (nx[a] === k && (grp[k] < 0 || sig[j * 2 + grp[k]] === 2) && len[from[k]] - s[a] < 7 + Math.max(v[a], 3) * 3.4) return false; } }
    }
    if (zi[K] >= 0 && people(zi[K], c)) return false; if (zo[K] >= 0 && people(zo[K], c)) return false;
    pend[K]++; if (stage[K] === 0) res[q] += L[c] + 2; if (zi[K] >= 0) keep(c, zi[K], D + zr[K] + L[c] + (T.turn[K] ? 1.5 : 0)); if (zo[K] >= 0) keep(c, zo[K], D + len[K] + (next[K] >= 0 && !lane[next[K]] ? len[next[K]] : 0) + L[c]); if (claim[J2] === c) claim[J2] = -1; if (hold[q] === c) hold[q] = -1; return true;
  }
  const revoke = c => { let k = nx[c]; res[to[k]] -= L[c] + 2; for (let i = 0; i < ok[c]; i++) { pend[k]--; if (zi[k] >= 0) drop(c, zi[k]); if (zo[k] >= 0) drop(c, zo[k]); k = next[k]; } ok[c] = 0; };

  function tick() {
    time += TICK; ticks++; signals(time);
    for (let c = 0; c < N; c++) {
      const t = tr[c], sp = v[c], x = s[c], d = len[t] - x, o = ahead[c]; let gap = 1e9, lv = 0, lim = pace[t] * fac[c]; if (o >= 0) { gap = s[o] - L[o] - x; lv = v[o]; }
      const look = sp * sp / 4.2 + sp * 1.6 + 14;
      if (d < look) {
        let k = nx[c]; if (k < 0) { choose(c); k = nx[c]; }
        const near = d < sp * sp / 5 + sp * 0.6 + 5, gated = k >= 0 && gate[k];
        if (gated) {
          if (ok[c] && grp[k] >= 0 && sig[jun[k] * 2 + grp[k]] !== 2 && (d > sp * sp / 6 + 0.6 || (sp < 2 && sig[jun[k] * 2 + grp[k]] === 0))) revoke(c);
          if (!ok[c] && near && (o < 0 || ok[o]) && !heldUp(c, k, t) && grant(c, k, d)) ok[c] = 1;
          if (!ok[c] && near) { if (d + 1.6 < gap) { gap = d + 1.6; lv = 0; } }
        }
        // the one that has just left the lane: its rear may still be in the way, even if it goes elsewhere
        if (o < 0 && k >= 0 && lane[t]) { const w = out[t]; if (w >= 0 && w !== c && lane0[w] === t) { const b = since[w] - L[w]; if (b < (k1[w] === k ? 0 : div[k1[w]]) && d + b < gap) { gap = d + b; lv = v[w]; } } }
        if (o < 0 && k >= 0 && (ok[c] || !gated)) {
          let D = d, q = k; for (let h = 0; h < 5; h++) {
            const vt = pace[q] * fac[c], m = Math.sqrt(vt * vt + 4.4 * Math.max(0, D - 0.5)); if (m < lim) lim = m; const f = first[q]; if (f >= 0 && f !== c) { const g = D + s[f] - L[f]; if (g < gap) { gap = g; lv = v[f]; } break; }
            D += len[q]; if (lane[q] || D > look + 8) break; const q2 = next[q]; if (gate[q2] && stage[q2] > 0 && h === 0) { if (ok[c] === 1 && near && gated && grant(c, q2, D)) ok[c] = 2; if (ok[c] < 2) { if (D + 1.6 < gap) { gap = D + 1.6; lv = 0; } break; } } q = q2;
          }
        }
      }
      if (!lane[t] && lead[c] >= 0) { const w = lead[c], b = since[w] - L[w]; if (lane0[w] !== lane0[c] || k1[w] === k1[c] || b >= div[k1[w]]) lead[c] = -1; else if (b - since[c] < gap) { gap = b - since[c]; lv = v[w]; } }
      // buses call at the stops along the outer lane
      if (kind[c] === 2 && halt[t] > 0 && done[c] !== t) { const g = halt[t] - x; if (g < -1) done[c] = t; else if (g < look) { if (g + 1.6 < gap) { gap = g + 1.6; lv = 0; } if (sp < 0.2 && g < 3) { dwell[c] += TICK; if (dwell[c] > 9) { dwell[c] = 0; done[c] = t; } } } }
      // follow: free acceleration, less what is needed to keep a safe distance
      const A = pull[c], u = sp / lim; let a = sp > lim ? Math.max(-3.4, (lim - sp) * 1.8) : A * (1 - u * u * u * u); if (gap < 160) { const w = 2.2 + Math.max(0, sp * 1.05 + sp * (sp - lv) / (2 * Math.sqrt(A * 2.8))), q = w / Math.max(gap, 0.15); a -= A * q * q; } a = Math.max(-8, a);
      let e = sp + a * TICK, m; if (e < 0) { m = a < 0 ? sp * sp / (-2 * a) : 0; e = 0; } else m = (sp + e) / 2 * TICK; if (m > gap - 0.25) { m = Math.max(0, gap - 0.25); e = Math.min(e, m / TICK); } if (e < 0.05 && gap < 3.2) { e = 0; m = Math.min(m, 0.004); }
      v0[c] = sp; v[c] = e; ds[c] = m; s[c] = x + m; since[c] += m; brake[c] = (brake[c] ? a < -0.4 || (e < 0.8 && gap < 8) : a < -0.7 || (e < 0.4 && gap < 6)) ? 1 : 0; latT[c] += TICK;
      // waiting: after a while it is this one's turn. At a signal that holds against others bound for the same lane, and against everyone, with a place kept
      // free for it, once it has missed a whole green. In the end it goes another way.
      if (e < 0.5 && gap < 9 && o < 0) { wait[c] += TICK; const k = nx[c]; if (k >= 0 && gate[k] && !ok[c] && d < 9) {
        const j = due(k), q = to[k], f = first[q], w = wait[c], p = grp[k] < 0 ? 22 : 100;
        if ((f < 0 ? len[q] : s[f] - L[f]) - res[q] < Math.min(L[c] + 1.5, len[q] - 0.5)) { if (claim[j] === c) claim[j] = -1; if (w > 22 && (hold[q] < 0 || wait[hold[q]] < w)) hold[q] = c; } else if (w > 7 && (claim[j] < 0 || claim[j] === c || wait[claim[j]] < w - 1)) { claim[j] = c; claimK[j] = k; }
        if (w > p && outN[t] > 1 && lane[t] && (w - p) % 15 < TICK) { if (claim[j] === c) claim[j] = -1; choose(c); }
      } } else if (e > 1.5) { if (wait[c] > 7 && nx[c] >= 0 && jun[nx[c]] >= 0 && claim[due(nx[c])] === c) claim[due(nx[c])] = -1; wait[c] = 0; }
      // overtaking: into the next lane when there is clearly more room
      if ((c + ticks) % 16 === 0 && lane[t] && !ok[c] && latT[c] > 3 && x > L[c] + 3 && d > 26 && sp > 2.5 && o >= 0 && gap < 12 + sp * 1.7 && lv < pace[t] * fac[c] * 0.86) for (const u of [T.left[t], T.right[t]]) {
        if (u < 0) continue; const y = beside(t, s[c], u); let f = first[u], b = -1; while (f >= 0 && s[f] <= y) { b = f; f = ahead[f]; } const g1 = f < 0 ? 1e9 : s[f] - L[f] - y, g2 = b < 0 ? 1e9 : y - L[c] - s[b]; if (g1 < Math.max(gap + 7, 5 + sp * 0.8) || g2 < 5 + Math.max(0, v[b < 0 ? c : b] - sp) * 2.5 + v[b < 0 ? c : b] * 0.45) continue;
        leave(c); ahead[c] = f; behind[c] = b; if (f >= 0) behind[f] = c; else last[u] = c; if (b >= 0) ahead[b] = c; else first[u] = c; count[u]++; tr[c] = u; s[c] = y; pr[c] = p2[c] = -1; lane0[c] = -1; lat[c] = (u === T.left[t] ? 1 : -1) * T.apart[t]; latT[c] = 0; choose(c); break;
      }
      for (let i = c * 4, q = i + 4; i < q; i++) if (hc[i] >= 0 && (hd[i] -= ds[c]) <= 0) { cells(hc[i], -1); hc[i] = -1; }
      while (s[c] >= len[tr[c]]) {
        const u = tr[c], k = nx[c]; if (k < 0 || (gate[k] && !ok[c])) { s[c] = len[u] - 0.01; v[c] = 0; break; } leave(c); if (lane[u]) { const w = out[u]; lead[c] = w >= 0 && w !== c && lane0[w] === u ? w : -1; } out[u] = c; s[c] -= len[u]; p2[c] = pr[c]; pr[c] = u; if (T.wrap[u]) { pr[c] = p2[c] = -1; since[c] = 1e4; }
        if (gate[k]) { ok[c]--; pend[k]--; } if (lane[u]) { if (!lane[k]) { lane0[c] = u; k1[c] = k; since[c] = s[c]; } } else if (lane[k] && gate[u]) res[k] = Math.max(0, res[k] - L[c] - 2); enter(c, k); if (lane[k]) { nx[c] = -1; choose(c); wait[c] = 0; } else nx[c] = next[k];
      }
      const tn = nx[c] >= 0 && lane[tr[c]] && len[tr[c]] - s[c] < 42 ? T.turn[nx[c]] : lane[tr[c]] ? 0 : T.turn[tr[c]]; blink[c] = Math.abs(tn) === 1 ? tn : latT[c] < 1.6 && lat[c] ? (lat[c] > 0 ? -1 : 1) : 0;
    }
  }

  // ── where a vehicle is: two points along its path, a little behind the simulation so that the motion is even
  const pts = T.pts, p0 = T.p0, seg = T.m, look = (t, x, o, k) => { const u = clamp(x / len[t], 0, 1) * seg[t], i = Math.min(seg[t] - 1, Math.floor(u)), f = u - i, a = (p0[t] + i) * 6, b = a + 6; o[k] = pts[a] + (pts[b] - pts[a]) * f; o[k + 1] = pts[a + 1] + (pts[b + 1] - pts[a + 1]) * f; o[k + 2] = pts[a + 2] + (pts[b + 2] - pts[a + 2]) * f; o[k + 3] = pts[a + 3] + (pts[b + 3] - pts[a + 3]) * f; o[k + 4] = pts[a + 5] + (pts[b + 5] - pts[a + 5]) * f; };
  // the spot of lane u beside the one x metres along lane t
  const two = new Float64Array(10), beside = (t, x, u) => { const y = x * len[u] / len[t]; look(t, x, two, 0); look(u, y, two, 5); return y + (two[0] - two[5]) * two[8] + (two[2] - two[7]) * two[9]; };
  // point on the path of c that lies `back` behind its front bumper; f is the share of the current tick that has passed
  const at = (c, back, f, o, k) => { const a = v0[c], b = v[c], g = a + b > 1e-4 ? (a * f + (b - a) * f * f / 2) / ((a + b) / 2) : f; let t = tr[c], x = s[c] - ds[c] * (1 - g) - back; if (x < 0 && pr[c] >= 0) { t = pr[c]; x += len[t]; if (x < 0 && p2[c] >= 0) { t = p2[c]; x += len[t]; } } if (x >= 0) look(t, x, o, k); else { look(t, 0, o, k); o[k] += o[k + 3] * x; o[k + 2] += o[k + 4] * x; } if (lat[c]) { const w = lat[c] * (1 - smooth(0, 2.7, latT[c] - TICK * (1 - f) + (back < 2 ? 0.28 : 0))); o[k] -= o[k + 4] * w; o[k + 2] += o[k + 3] * w; } };
  let left = 0; signals(0); for (let i = 0; i < 150; i++) tick();
  return { N, kind, L, v, s, tr, ds, ok, wait, brake, blink, cellCar, cellPed, want, held, sig, at, T, first, count, get time() { return time; }, tick, jun, nx, lat,
    step(dt) { left += dt; while (left >= TICK) { tick(); left -= TICK; } this.f = left / TICK; this.now = time - TICK + left; }, f: 0, now: 0 };
}
