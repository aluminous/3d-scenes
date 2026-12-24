// ───────────────────────── exact roof heights ─────────────────────────
function roofIndex(city) {
  const K = 24, m = new Map(), none = []; for (const h of city.heightPolys) { let a = 1e9, b = -1e9, c = 1e9, d = -1e9; for (const q of h[0]) { a = Math.min(a, q[0]); b = Math.max(b, q[0]); c = Math.min(c, q[1]); d = Math.max(d, q[1]); } for (let i = Math.floor(a / K); i <= Math.floor(b / K); i++) for (let j = Math.floor(c / K); j <= Math.floor(d / K); j++) { const k = i * 8192 + j, l = m.get(k); if (l) l.push(h); else m.set(k, [h]); } }
  city.solidAt = (x, z) => m.get(Math.floor(x / K) * 8192 + Math.floor(z / K)) || none;
  city.roofAt = (x, z) => { let y = city.C ? Math.max(0, city.C.ground(x, z)) : 0; for (const h of city.solidAt(x, z)) if (h[1] > y && insideAny(h[0], x, z)) y = h[1]; return y; };
  // ponds and basins
  const pools = new Map(); for (const p of city.ponds || []) { const x = p.map(q => q[0]), z = p.map(q => q[1]); for (let i = Math.floor(Math.min(...x) / K); i <= Math.floor(Math.max(...x) / K); i++) for (let j = Math.floor(Math.min(...z) / K); j <= Math.floor(Math.max(...z) / K); j++) { const k = i * 8192 + j; (pools.get(k) || pools.set(k, []).get(k)).push(p); } }
  city.wetAt = (x, y, z) => { for (const p of pools.get(Math.floor(x / K) * 8192 + Math.floor(z / K)) || none) if (Math.abs((p.y || 0.62) - y) < 2.5 && insideAny(p, x, z)) return true; return false; };
  // tops of the tree crowns
  const Q = 10, crowns = new Map(); for (const t of city.trees) { const k = Math.floor(t[0] / Q) * 8192 + Math.floor(t[1] / Q); (crowns.get(k) || crowns.set(k, []).get(k)).push(t); }
  city.crownAt = (x, z) => { let y = 0; const i = Math.floor(x / Q), j = Math.floor(z / Q); for (let u = -1; u < 2; u++) for (let v = -1; v < 2; v++) for (const t of crowns.get((i + u) * 8192 + j + v) || none) if (!t.gone && Math.hypot(t[0] - x, t[1] - z) < 4.4 * t[2]) y = Math.max(y, (t[5] ?? 0.3) + 9.6 * t[2]); return y; };
  // turrets, spires and bridge towers rise above the roofs known so far: take their height from the walls as drawn
  const c6 = 6, hw = 1900, n6 = Math.ceil(2 * hw / c6), hi = new Float32Array(n6 * n6).fill(-1e3), lo = new Float32Array(n6 * n6).fill(1e3), tall = new Float32Array(n6 * n6);
  for (const b of city.B.chunks.values()) { const p = b.pos; for (let i = 0, k = 0; i < b.n; i++, k += 3) { const x = ((p[k] + hw) / c6) | 0, z = ((p[k + 2] + hw + 250) / c6) | 0; if (x < 0 || z < 0 || x >= n6 || z >= n6) continue; const j = x * n6 + z, y = p[k + 1]; if (y > hi[j]) hi[j] = y; if (y < lo[j]) lo[j] = y; } }
  for (let x = 0; x < n6; x++) for (let z = 0; z < n6; z++) { const j = x * n6 + z; if (hi[j] < 12) continue; const X = (x + 0.5) * c6 - hw, Y = (z + 0.5) * c6 - hw - 250; let r = city.roofAt(X, Y); if (hi[j] < r + 7) continue; for (const [u, v] of [[-2.6, -2.6], [2.6, -2.6], [-2.6, 2.6], [2.6, 2.6]]) r = Math.max(r, city.roofAt(X + u, Y + v)); if (hi[j] > r + 7 && lo[j] < r + 8) tall[j] = hi[j]; }
  city.tallAt = (x, z) => { const i = ((x + hw) / c6) | 0, j = ((z + hw + 250) / c6) | 0; return Math.max(city.roofAt(x, z), i >= 0 && j >= 0 && i < n6 && j < n6 ? tall[i * n6 + j] : 0); };
  // the lowest angle from which a spot can be seen from d metres away in direction az
  city.sight = (x, y, z, az, el, d, bare) => { const s = Math.sin(az), c = Math.cos(az), n = Math.ceil(d / 3), top = new Float32Array(n + 1).fill(-9); for (let i = 2; i <= n; i++) { const h = i * 3; let t = top[i - 1]; for (const w of [0, -0.07, 0.07]) t = Math.max(t, (city.tallAt(x + s * h + c * w * h, z + c * h - s * w * h) + 2.5 - y) / h); if (h > 14 && !bare) { const k = city.crownAt(x + s * h, z + c * h); if (k) t = Math.max(t, (k + 0.8 - y) / h); } top[i] = t; } for (let e = el; e < 1.48; e += 0.015) if (Math.tan(e) >= top[Math.min(n, Math.floor(Math.cos(e) * d / 3))]) return e; return 1.48; };
  // how much of the picture (28 degrees high, 16:10) roofs and treetops hide between the camera and the spot
  city.hidden = (p, az, el, d) => {
    const s = Math.sin(az), c = Math.cos(az), ce = Math.cos(el), se = Math.sin(el), T = 0.249, X = p[0] + s * ce * d, Y = p[1] + se * d, Z = p[2] + c * ce * d; let roof = 0, leaf = 0, all = 0;
    for (let i = -3; i <= 3; i++) for (let j = -4; j <= 1; j++) {
      const u = i / 3.4 * T * 1.6, v = (j + 0.4) / 4 * T, dx = -s * ce + c * u - s * se * v, dy = -se + ce * v, dz = -c * ce - s * u - c * se * v, w = 1 - Math.abs(i) * 0.12; all += w; if (dy > -0.05) continue; const end = Math.min((p[1] - Y) / dy, d * 0.94), n = Math.ceil(end / 3.2);
      for (let k = 1; k < n; k++) { const t = end * k / n, x = X + dx * t, y = Y + dy * t, z = Z + dz * t; if (city.tallAt(x, z) + 2.8 > y && t < end * 0.86) { roof += w; break; } const q = city.crownAt(x, z); if (q > y && q - 7 < y) { leaf += w * (1 - 0.6 * t / d); break; } }
    }
    return [roof / all, leaf / all];
  };
  // how much foliage hangs in the way
  city.leaves = (x, y, z, az, el, d) => { const s = Math.sin(az), c = Math.cos(az), t = Math.tan(el); let n = 0; for (let h = 3; h < Math.min(48, d * Math.cos(el)); h += 3) for (const w of [-0.16, 0, 0.16]) { const k = city.crownAt(x + s * h + c * w * h, z + c * h - s * w * h), q = y + t * h; if (k > q && k - 8.5 < q) n += w ? 0.6 : 1; } return n; };
  // of the directions near the present one, the one with the clearest view of a spot
  const wrap = a => Math.atan2(Math.sin(a), Math.cos(a)); city.facing = (p, az, el, d, { top = 0.62, now = null, n = 25, leafy = 0, calm = 0.12 } = {}) => { let best = az, low = 1e9; const cost = a => Math.max(0, city.sight(...p, a, el, d) - Math.max(el, top)) * 2.2 + Math.abs(wrap(a - az)) * calm + (leafy ? city.leaves(...p, a, el, d) * leafy : 0); for (let i = 0; i < n; i++) { const a = az + (i & 1 ? 1 : -1) * ((i + 1) >> 1) * 0.262, c = cost(a); if (c < low - 1e-3) { low = c; best = a; } } return now !== null && cost(now) < low + 0.12 ? now : best; };
}

// ───────────────────────── where people walk ─────────────────────────
// Pavements, promenades, paths and bridge sides are lines with a little width. "Gates" lead from one line to another:
// over a zebra crossing, or straight across where two lines meet.
function walkNet(city, net) {
  const radius = net.radius, K = 24, R = 1750, key = (x, z) => Math.floor(x / K) * 8192 + Math.floor(z / K), put = (m, x0, x1, z0, z1, v) => { for (let i = Math.floor(x0 / K); i <= Math.floor(x1 / K); i++) for (let j = Math.floor(z0 / K); j <= Math.floor(z1 / K); j++) { const k = i * 8192 + j, l = m.get(k); if (l) l.push(v); else m.set(k, [v]); } };
  if (!city.roofAt) roofIndex(city); const road = new Map(), express = new Map(), none = [], list = (city.walks || []).slice();
  // both sides of every bridge that has room for it
  for (const s of city.streets || []) { if (s.deck && s.w >= 6.5 && radius(s.p[0][0], s.p[0][2]) < R) { const P = new Path(s.p); for (const e of [-1, 1]) { const p = [], a = Math.min(17, bridgeEnd(P.len) + 2.5); for (let i = 0; i <= 24; i++) { const d = lerp(a, P.len - a, i / 24), q = P.at(d), t = P.dir(d), l = Math.hypot(t[0], t[2]) || 1, o = e * (s.w - 0.95); p.push([q[0] - t[2] / l * o, q[1] + 0.36, q[2] + t[0] / l * o]); } list.push({ p, w: 0.4, kind: 'deck' }); } } for (let i = 1; i < s.p.length; i++) { const a = s.p[i - 1], b = s.p[i], m = s.w + 1; put(road, Math.min(a[0], b[0]) - m, Math.max(a[0], b[0]) + m, Math.min(a[2], b[2]) - m, Math.max(a[2], b[2]) + m, [a, b, s.w]); } }
  // lorries pass below people on a bridge over an expressway, and nobody walks through its deck
  for (const h of city.roads || []) for (let i = 1; i < h.path.p.length; i++) { const a = h.path.p[i - 1], b = h.path.p[i], m = 13.5; put(express, Math.min(a[0], b[0]) - m, Math.max(a[0], b[0]) + m, Math.min(a[2], b[2]) - m, Math.max(a[2], b[2]) + m, [a, b, 12.5]); }
  const off = (x, z, a, b) => { const ex = b[0] - a[0], ez = b[2] - a[2], t = clamp(((x - a[0]) * ex + (z - a[2]) * ez) / (ex * ex + ez * ez || 1), 0, 1); return [Math.hypot(x - a[0] - ex * t, z - a[2] - ez * t), t]; };
  const built = (x, y, z) => { for (const h of city.solidAt(x, z)) if (h[1] > y + 1.6 && insideAny(h[0], x, z)) return true; return false; }, onRoad = (x, y, z, m = road, room = 2.6) => { for (const s of m.get(key(x, z)) || none) { const [d, t] = off(x, z, s[0], s[1]); if (d < s[2] + 0.2 && Math.abs(lerp(s[0][1], s[1][1], t) - y) < room) return true; } return false; };

  // ── keep the stretches that are free, and cut lines where a building or a road is in the way
  const W = []; for (const w of list) {
    let p = w.p; if (p.length < 2 || radius(p[0][0], p[0][2]) > R + 250) continue; const strict = w.kind === 'quay' || w.kind === 'park' || w.kind === 'plaza' || w.kind === 'link', bad = (x, y, z) => built(x, y, z) || onRoad(x, y, z, express, 4.5) || (strict && (onRoad(x, y, z) || city.wetAt(x, y, z))), q = []; const n = w.closed ? p.length : p.length - 1; let free = true;
    for (let i = 0; i < n; i++) { const a = p[i], b = p[(i + 1) % p.length], l = hyp(a, b), m = Math.max(1, Math.ceil(l / (w.kind === 'park' ? 1.8 : 5))); for (let k = 0; k < m; k++) { const c = a.map((v, j) => lerp(v, b[j], k / m)), t = bad(...c); if (t) free = false; q.push([c, t, k === 0]); } } if (!w.closed) { const c = p[n], t = bad(...c); if (t) free = false; q.push([c, t, true]); }
    const add = (P, closed) => { const o = P.filter((v, i) => !i || hyp(v, P[i - 1]) > 0.3); if (closed && hyp(o[0], o[o.length - 1]) < 0.3) o.pop(); let len = 0; for (let i = 1; i < o.length; i++) len += hyp(o[i], o[i - 1]); if (o.length > 1 && len > (w.kind === 'link' ? 5 : 11)) W.push({ p: o, closed, w: w.w, kind: w.kind, bank: w.bank || 0 }); };
    if (free) { add(q.filter(v => v[2]).map(v => v[0]), !!w.closed); continue; } let s = 0; if (w.closed) { s = q.findIndex(v => v[1]); } let run = []; for (let i = 0; i <= q.length; i++) { const v = q[(i + s) % q.length]; if (i === q.length || v[1]) { if (run.length > 1) add(run.filter((v, i, a) => v[2] || i === 0 || i === a.length - 1).map(v => v[0]), false); run = []; } else run.push(v); }
  }

  // ── lengths, and the direction in which each corner widens
  const segs = new Map(); W.forEach((w, id) => {
    const p = w.closed ? [...w.p, w.p[0]] : w.p, n = p.length - 1, N = (a, b) => { const l = hyp(a, b) || 1; return [-(b[2] - a[2]) / l, (b[0] - a[0]) / l]; }; w.p = p; w.s = [0]; for (let i = 1; i <= n; i++) w.s.push(w.s[i - 1] + hyp(p[i], p[i - 1])); w.len = w.s[n]; w.gates = []; w.id = id;
    w.m = p.map((_, i) => { const a = i ? N(p[i - 1], p[i]) : w.closed ? N(p[n - 1], p[n]) : N(p[0], p[1]), b = i < n ? N(p[i], p[i + 1]) : w.closed ? N(p[0], p[1]) : a, k = 1 / Math.max(0.42, 1 + a[0] * b[0] + a[1] * b[1]); return [(a[0] + b[0]) * k, (a[1] + b[1]) * k]; });
    for (let i = 1; i <= n; i++) { const a = p[i - 1], b = p[i]; put(segs, Math.min(a[0], b[0]) - 9, Math.max(a[0], b[0]) + 9, Math.min(a[2], b[2]) - 9, Math.max(a[2], b[2]) + 9, [id, i]); }
  });
  const nearest = (x, y, z, max, skip = -1, fits = null) => { let best = null; for (const [id, i] of segs.get(key(x, z)) || none) { if (id === skip || (fits && !fits(W[id]))) continue; const w = W[id], a = w.p[i - 1], b = w.p[i], [d, t] = off(x, z, a, b); if (d < (best ? best.d : max) && Math.abs(lerp(a[1], b[1], t) - y) < 2) best = { d, e: (b[0] - a[0]) * (z - a[2]) < (b[2] - a[2]) * (x - a[0]) ? -1 : 1, w: id, s: lerp(w.s[i - 1], w.s[i], t), x: lerp(a[0], b[0], t), y: lerp(a[1], b[1], t), z: lerp(a[2], b[2], t) }; } return best; };
  const pairs = [], link = (a, b, z, side, p = 0.35) => { const g = { s: a.s, to: b.w, ts: b.s, z, side, p }, h = { s: b.s, to: a.w, ts: a.s, z, side: -side, p }; W[a.w].gates.push(g); W[b.w].gates.push(h); pairs.push([g, h]); };

  // ── zebra crossings
  const lost = []; const tight = (a, b) => { for (const [p, q] of [[a, b], [b, a]]) for (const k of [-1, 0, 1]) { const x = p.x + p.d[0] * p.half * k - q.x, z = p.z + p.d[1] * p.half * k - q.z, u = x * q.d[0] + z * q.d[1]; if (Math.abs(u) < q.half + 0.6 && Math.abs(x * q.d[1] - z * q.d[0]) < q.deep + p.deep) return true; } return false; };
  net.zebras.forEach((z, i) => { if (radius(z.x, z.z) > R) return; for (let k = i - 1; k >= 0 && net.zebras[k].J === z.J; k--) if (tight(z, net.zebras[k])) { lost.push(i); return; } const e = [-1, 1].map(k => nearest(z.x + z.d[0] * k * (z.half + 1.2), z.y + 0.3, z.z + z.d[1] * k * (z.half + 1.2), 7.5)); if (e[0] && e[1] && !(e[0].w === e[1].w && Math.abs(e[0].s - e[1].s) < z.half)) { link(e[0], e[1], i, -1); z.open = 1; } else lost.push(i); });
  // lanes that run across a street beside a zebra crossing, or end in the middle of the street: there everybody turns aside to the crossing
  net.zebras.forEach((z, i) => { if (!z.open) return; const e = [-1, 1].map(k => { const a = k * z.half * 0.7; return nearest(z.x - z.o[0] * 4.5 + z.d[0] * a, z.y, z.z - z.o[1] * 4.5 + z.d[1] * a, 1.5, -1, w => w.kind === 'lane' && !w.closed); }); if (e[0] && e[1]) link(e[0], e[1], i, -1, 9); });
  // ── ends of open lines, and lines that cross
  const clear = (a, b) => { const l = hyp([a.x, 0, a.z], [b.x, 0, b.z]); for (let d = 0.8; d < l - 0.5; d += 0.9) { const t = d / l, x = lerp(a.x, b.x, t), y = lerp(a.y, b.y, t), z = lerp(a.z, b.z, t); if (built(x, y, z) || onRoad(x, y, z)) return false; } return true; };
  for (const w of W) if (!w.closed) for (const [p, s] of [[w.p[0], 0], [w.p[w.p.length - 1], w.len]]) { const a = { w: w.id, s, x: p[0], y: p[1], z: p[2] }, b = nearest(...p, 9, w.id); if (b && !w.gates.some(g => g.p > 1 && Math.abs(g.s - s) < 8) && (w.kind === 'lane' || W[b.w].kind === 'lane' || w.kind === 'deck' || clear(a, b))) link(a, b, -1, 1, 0.8); }
  const seen = new Set(); for (const l of segs.values()) for (let i = 0; i < l.length; i++) for (let j = i + 1; j < l.length; j++) { const [a, m] = l[i], [b, n] = l[j]; if (a === b || (W[a].kind === 'block' && W[b].kind === 'block') || (W[a].closed && W[b].closed)) continue; const x = crossing(W[a].p[m - 1], W[a].p[m], W[b].p[n - 1], W[b].p[n]); if (!x) continue; const s = lerp(W[a].s[m - 1], W[a].s[m], x[0]), t = lerp(W[b].s[n - 1], W[b].s[n], x[1]), k = `${Math.min(a, b)},${Math.max(a, b)},${Math.round((a < b ? s : t) / 3)}`; if (seen.has(k) || Math.abs(lerp(W[a].p[m - 1][1], W[a].p[m][1], x[0]) - lerp(W[b].p[n - 1][1], W[b].p[n][1], x[1])) > 1) continue; seen.add(k); link({ w: a, s }, { w: b, s: t }, -1, 1, 0.3); }
  { let id = 0; for (const w of W) { w.gates.sort((a, b) => a.s - b.s); for (const g of w.gates) g.id = id++; } for (const [g, h] of pairs) { g.mate = h.id; h.mate = g.id; } }
  return { W, lost, nearest, built, onRoad, radius };
}
