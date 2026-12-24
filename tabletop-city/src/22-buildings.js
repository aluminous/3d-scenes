// ───────────────────────── buildings ─────────────────────────
const jitter = (rng, c, a = 14) => { const k = rng.range(-a, a); return c.map(v => clamp(Math.round(v + k + rng.range(-4, 4)), 8, 250)); };

function building(city, C, lot, h, D, lod) {
  const { rng } = C, B = city.B, area = polyArea(lot), r = fitRect(lot), rectness = (r.w * r.d) / area, thin = Math.min(r.w, r.d);
  const seed = rng.int(0, 255), tone = rng.chance(0.045) ? rng.int(120, 150) : rng.int(226, 250);     // a few kraft-card buildings
  const pick = (L, pal) => ({ L, tint: jitter(rng, rng.pick(pal)), seed, k: 0, f: 0, tone });
  const roof = { ...pick(LAYER.GRAVEL, PAL.roof), tone: Math.min(250, tone + 4) };
  const top = y => { if (y) city.heightPolys.push([lot, y]); };       // how high the roof came to lie, if anything was built
  if (lod === 2) { top(h); const m = pick(rng.pick([0, 2, 3, 4, 6, 8]), rng.pick([PAL.stone, PAL.concrete, PAL.glass, PAL.stucco])); const k = subdivide(lot, area / 2.2, rng); for (const p of k) { const q = inset(p, 2); if (q.length > 2) B.prism(q, 0, h * rng.range(0.6, 1.2), m, roof); } return; }
  if (lod === 1) {
    const m = pick(rng.pick(D > 0.4 ? [0, 1, 2, 3, 5] : [2, 4, 6, 8, 10]), D > 0.4 ? rng.pick([PAL.glass, PAL.stone, PAL.concrete]) : rng.pick([PAL.stucco, PAL.brick, PAL.stone, PAL.concrete])); const p = inset(lot, rng.range(1, 3)); if (p.length < 3) return; top(h);
    if (h > 60 && rng.chance(0.6)) { const t = h * rng.range(0.25, 0.6), q = scalePoly(p, 0.7); B.prism(p, 0, t, m, roof); B.prism(q, t, h, m, roof); box(B, rng, q, h, m, roof); } else { B.prism(p, 0, h, m, roof); box(B, rng, p, h, m, roof); } return;
  }
  // choose a type from the zone and the proportions of the lot
  let type;
  if (h > 95) type = rng.weighted([['setback', 3], ['glass', 3], ['podium', 3], ['round', thin > 26 ? 1.3 : 0], ['taper', 1.4], ['notch', 1.6]]);
  else if (h > 42) type = rng.weighted([['box', 3], ['podium', 2.2], ['setback', 2], ['balcony', rectness > 0.7 ? 2.4 : 0.3], ['terrace', 1.2], ['round', thin > 22 && rectness > 0.7 ? 0.7 : 0], ['notch', 1.5], ['crane', 0.22]]);
  else if (h > 21) type = rng.weighted([['box', 3.2], ['court', thin > 30 && rectness > 0.72 ? 5 : 0], ['balcony', 1.6], ['terrace', 1], ['notch', 1.2], ['mansard', rectness > 0.72 ? 2 : 0]]);
  else type = rng.weighted([['row', rectness > 0.68 ? 4 : 0], ['mansard', rectness > 0.72 ? 2.4 : 0], ['box', 1.6], ['court', thin > 28 && rectness > 0.72 ? 2 : 0], ['shed', rectness > 0.72 && D < 0.15 ? 0.9 : 0]]);
  if (lot.length < 3) return;
  top(T[type](city, C, lot, h, { r, area, D, seed, tone, pick, roof, rectness, thin }));
}
function box(B, rng, p, y, m, roof) { const r = fitRect(p), w = Math.min(r.w, r.d); if (w > 9) { const a = rng.range(-0.15, 0.15) * r.w, b = rng.range(-0.15, 0.15) * r.d; B.box([r.c[0] + r.u[0] * a - r.u[1] * b, r.c[1] + r.u[1] * a + r.u[0] * b], r.u, r.w * rng.range(0.25, 0.45), r.d * rng.range(0.3, 0.5), y, y + rng.range(2.5, 5), { ...m, L: LAYER.LOUVER, tint: roof.tint }, roof); } }

// plant rooms, tanks, solar panels, gardens, helipads
function rooftop(city, C, p, y, o, tall) {
  const { rng } = C, B = city.B, r = fitRect(inset(p, 1.5).length > 2 ? inset(p, 1.5) : p), { c, u } = r; if (r.w < 6 || r.d < 6) return;
  const at = (a, b) => [c[0] + u[0] * a * r.w - u[1] * b * r.d, c[1] + u[1] * a * r.w + u[0] * b * r.d];
  const plant = { ...o.pick(LAYER.LOUVER, PAL.concrete) }, metal = NOTEX([178, 182, 184], KIND.METAL, 0, 244), core = { ...o.pick(LAYER.STONE, PAL.concrete) };
  const style = rng();
  if (tall && r.w > 17 && r.d > 17 && style < 0.16) { const pad = ngon(...c, 8, 8, 20); B.prism(ngon(...c, 8.6, 8.6, 20), y, y + 2, core); const m = M(LAYER.ASPHALT, TINT.asphalt, 0, KIND.HELIPAD, 0, 236), b = B.b, i0 = b.n; for (const q of pad) b.v(q[0], y + 2.1, q[1], 0, 1, 0, q[0] - c[0], q[1] - c[1], m); for (let i = 1; i < 19; i++) b.t(i0, i0 + i + 1, i0 + i); return; }
  const cw = clamp(r.w * rng.range(0.2, 0.38), 4, 14), cd = clamp(r.d * rng.range(0.25, 0.42), 4, 11), side = rng.range(-0.22, 0.22), ch = rng.range(3, 5.5);
  B.box(at(side, 0), u, cw, cd, y, y + ch, core, o.roof); if (rng.chance(0.5)) B.box(at(side, 0.05), u, cw * 0.5, cd * 0.55, y + ch, y + ch + rng.range(1.2, 3), plant, o.roof);
  const n = rng.int(1, Math.min(7, 1 + Math.floor(o.area / 260)));
  if (style < 0.5) for (let i = 0; i < n; i++) { const a = rng.range(-0.42, 0.42), b = rng.range(-0.4, 0.4); if (Math.abs(a - side) * r.w < cw / 2 + 2.2) continue; B.box(at(a, b), u, rng.range(2, 4), rng.range(1.6, 3), y, y + rng.range(1.2, 2.2), plant, metal); }
  else if (style < 0.64 && !tall) { const a = side > 0 ? -0.3 : 0.3, t = at(a, rng.range(-0.25, 0.25)), wood = NOTEX([142, 104, 74], 0, 0, 236), R = rng.range(1.8, 2.5); for (const [i, j] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) B.beam([t[0] + i * R * 0.6, y, t[1] + j * R * 0.6], [t[0] + i * R * 0.6, y + 3, t[1] + j * R * 0.6], 0.3, metal); B.lathe(t[0], t[1], [[0.1, y + 2.8], [R, y + 2.8], [R, y + 6.4], [R * 1.08, y + 6.4], [0.05, y + 8]], 12, wood); }
  else if (style < 0.78) { const m = NOTEX([34, 48, 84], KIND.SOLAR, 0, 214), s = side > 0 ? -1 : 1; for (let i = 0; i < 3; i++) for (let j = -1; j <= 1; j++) { const a = s * (0.12 + i * 0.13), q = rectPoly(at(a, j * 0.27), u, r.w * 0.1, r.d * 0.22); if (Math.abs(a - side) * r.w < cw / 2 + r.w * 0.06) continue; B.quad([q[3][0], y + 0.5, q[3][1]], [q[2][0], y + 0.5, q[2][1]], [q[1][0], y + 1.6, q[1][1]], [q[0][0], y + 1.6, q[0][1]], m, [0, 0, 4, 3]); } }
  else if (style < 0.9) { const s = side > 0 ? -0.24 : 0.24; B.box(at(s, 0), u, r.w * 0.36, r.d * 0.8, y, y + 0.7, core, M(LAYER.GRASS, TINT.grass, 0, 0, 0, 230)); for (let i = 0; i < 5; i++) { const q = at(s + rng.range(-0.15, 0.15), rng.range(-0.34, 0.34)); city.trees.push([q[0], q[1], rng.range(0.28, 0.45), 0, rng(), y + 0.6]); } }
  if (tall && rng.chance(0.4)) { const t = at(side, 0); B.beam([t[0], y + ch, t[1]], [t[0], y + ch + rng.range(8, 22), t[1]], 0.5, NOTEX([210, 210, 210], KIND.METAL, 0, 248)); }
}
function shopBase(B, p, m, y = 5.6) { B.walls(p, 0.4, y, { ...m, L: LAYER.SHOP }); const o = inset(p, -0.5); const led = { ...m, L: LAYER.STONE, tone: 250 }; const q = grow(p, 0.55); B.walls(q, y - 0.5, y + 0.1, led); B.ring(q, p, y + 0.1, led); B.under(q, y - 0.5, led); return y; }
const grow = (p, d) => { const n = p.length; return p.map((q, i) => { const a = p[(i + n - 1) % n], b = p[(i + 1) % n], N = (s, t) => { const l = Math.hypot(t[0] - s[0], t[1] - s[1]) || 1; return [(t[1] - s[1]) / l, -(t[0] - s[0]) / l]; }, n1 = N(a, q), n2 = N(q, b), c = n1[0] * n2[0] + n1[1] * n2[1], k = d / Math.max(0.35, 1 + c); return [q[0] + (n1[0] + n2[0]) * k, q[1] + (n1[1] + n2[1]) * k]; }); };
function ledge(B, p, y, t, out, m) { const q = grow(p, out), k = { ...m, L: LAYER.STONE, tone: Math.min(252, m.tone + 8) }; B.walls(q, y, y + t, k); B.ring(q, scalePoly(p, 0.985), y + t, k); B.under(q, y, k); }
const midFacade = (o, rng) => rng.weighted([[() => o.pick(LAYER.RIBBON, rng.pick([PAL.white, PAL.concrete, PAL.stone])), 2], [() => o.pick(LAYER.PIERS, rng.pick([PAL.stone, PAL.brick, PAL.white])), 2], [() => o.pick(LAYER.BRICK, PAL.brick), 2.2], [() => o.pick(LAYER.GRID, rng.pick([PAL.concrete, PAL.white, PAL.stone])), 2], [() => o.pick(LAYER.MASONRY, rng.pick([PAL.stone, PAL.stucco])), 2.4], [() => o.pick(LAYER.PANEL, rng.pick([PAL.concrete, PAL.white, PAL.stucco])), 1.3], [() => o.pick(LAYER.GLASS, PAL.glass), 1.1], [() => o.pick(LAYER.ARCH, PAL.stone), 1]])();
const tallFacade = (o, rng) => rng.weighted([[() => o.pick(LAYER.GLASS, PAL.glass), 3], [() => o.pick(LAYER.GLASSDARK, rng.pick([PAL.bronze, PAL.glass])), 2.2], [() => o.pick(LAYER.PIERS, rng.pick([PAL.stone, PAL.white, PAL.concrete])), 2], [() => o.pick(LAYER.GRID, rng.pick([PAL.white, PAL.concrete, PAL.stone])), 1.6], [() => o.pick(LAYER.RIBBON, rng.pick([PAL.white, PAL.concrete])), 1.4]])();

const T = {
  box(city, C, lot, h, o) {
    const { rng } = C, B = city.B, p = inset(lot, rng.range(0.3, 1.6)); if (p.length < 3) return; const m = midFacade(o, rng), y = shopBase(B, p, m);
    B.walls(p, y, h, m); if (rng.chance(0.55)) ledge(B, p, h - 1, 1, rng.range(0.6, 1.3), m); if (h > 34 && rng.chance(0.5)) ledge(B, p, y + (h - y) * rng.range(0.2, 0.35), 0.8, 0.6, m); B.roof(p, h, m, o.roof); rooftop(city, C, p, h, o, h > 60); return h;
  },
  notch(city, C, lot, h, o) {                         // two interlocking volumes
    const { rng } = C, B = city.B, p = inset(lot, 1); if (p.length < 3) return; const b = obb(p), t = rng.range(-0.14, 0.14), n = b.w > b.d ? b.u : [-b.u[1], b.u[0]], k = Math.max(b.w, b.d), x = b.c[0] + n[0] * k * t, z = b.c[1] + n[1] * k * t, m = midFacade(o, rng), m2 = rng.chance(0.5) ? m : h > 80 ? tallFacade(o, rng) : midFacade(o, rng);
    const a = tidy(clipHalf(p, x, z, n[0], n[1])), c = tidy(clipHalf(p, x, z, -n[0], -n[1])); const swap = rng.chance(0.5), h2 = h * rng.range(0.55, 0.8); let top = 0; for (const [q, hh, mm] of [[a, swap ? h : h2, m], [c, swap ? h2 : h, m2]]) if (q.length > 2 && polyArea(q) > 50) { const y = shopBase(B, q, mm); B.walls(q, y, hh, mm); B.roof(q, hh, mm, o.roof); rooftop(city, C, q, hh, { ...o, area: o.area / 2 }, hh > 70); top = Math.max(top, hh); } return top;
  },
  setback(city, C, lot, h, o) {
    const { rng } = C, B = city.B; let p = inset(lot, 0.8); if (p.length < 3) return; const deco = rng.chance(0.75), m = deco ? o.pick(rng.pick([LAYER.PIERS, LAYER.PIERS, LAYER.MASONRY, LAYER.BRICK]), rng.pick([PAL.stone, PAL.stone, PAL.brick, PAL.white])) : tallFacade(o, rng);
    const n = h > 110 ? rng.int(3, 5) : h > 60 ? rng.int(2, 4) : 2; let y = shopBase(B, p, m), y1 = h * rng.range(0.28, 0.45);
    for (let i = 0; i < n; i++) { const top = i === n - 1 ? h : y1; B.walls(p, y, top, m); if (i < n - 1) { if (i === 0 && rng.chance(0.4)) { const b = obb(p); for (let q = 0; q < 6; q++) { const a = p[q % p.length], e = p[(q + 1) % p.length], t = rng.range(0.2, 0.8), g = [lerp(lerp(a[0], e[0], t), b.c[0], 0.09), lerp(lerp(a[1], e[1], t), b.c[1], 0.09)]; city.trees.push([...g, 0.32, 0, rng(), top]); } } const q = scalePoly(p, rng.range(0.7, 0.84)); if (Math.sqrt(polyArea(q)) < 9) { h = top; break; } B.roof(p, top, m, o.roof, 1.1, 0.6); p = q; y = top; y1 = lerp(top, h, rng.range(0.4, 0.62)); } }
    if (deco && h > 90 && rng.chance(0.6)) crown(B, rng, p, h, m); else { ledge(B, p, h - 1.2, 1.2, 0.7, m); B.roof(p, h, m, o.roof); rooftop(city, C, p, h, o, true); } return h;
  },
  podium(city, C, lot, h, o) {
    const { rng } = C, B = city.B, p = inset(lot, 0.6); if (p.length < 3) return; const pm = midFacade(o, rng), m = h > 70 ? tallFacade(o, rng) : midFacade(o, rng), ph = rng.range(11, 22), y = shopBase(B, p, pm); B.walls(p, y, ph, pm); B.roof(p, ph, pm, rng.chance(0.35) ? { ...city.mats.mGrass } : o.roof);
    let q = o.rectness > 0.6 ? rectPoly(o.r.c, o.r.u, o.r.w * rng.range(0.6, 0.86), o.r.d * rng.range(0.62, 0.88)) : scalePoly(p, 0.72); if (rng.chance(0.3)) q = chamfer(q, 0.16);
    B.walls(q, ph, h, m); if (rng.chance(0.4)) ledge(B, q, h - 1, 1, 0.8, m); B.roof(q, h, m, o.roof, rng.range(1.2, 4)); rooftop(city, C, q, h, o, true); return h;
  },
  glass(city, C, lot, h, o) {
    const { rng } = C, B = city.B, r = o.r, m = o.pick(rng.pick([LAYER.GLASS, LAYER.GLASS, LAYER.GLASSDARK]), rng.pick([PAL.glass, PAL.glass, PAL.bronze])); let p = rectPoly(r.c, r.u, r.w * 0.92, r.d * 0.92); if (rng.chance(0.5)) p = chamfer(p, rng.range(0.1, 0.24)); const y = 9;
    B.walls(scalePoly(p, 0.94), 0.4, y, { ...m, L: LAYER.SHOP }); B.under(p, y, m); const mid = h * rng.range(0.45, 0.6), band = { ...m, L: LAYER.LOUVER }; B.walls(p, y, mid, m); B.walls(scalePoly(p, 0.97), mid, mid + 3.6, band); B.cap(p, mid, m); B.under(p, mid + 3.6, m); B.walls(p, mid + 3.6, h, m); B.roof(p, h, m, o.roof, rng.range(2, 7), 0.5); rooftop(city, C, p, h, o, true); return h;
  },
  round(city, C, lot, h, o) {
    const { rng } = C, B = city.B, r = o.r, n = 28, k = rng.range(0.44, 0.48); const m = { ...(rng.chance(0.5) ? o.pick(LAYER.RIBBON, PAL.white) : o.pick(LAYER.GLASS, PAL.glass)), round: 1 }, e = Math.min(r.w, r.d * 1.5), rot = Math.atan2(r.u[1], r.u[0]);
    const R = s => ngon(0, 0, e * k * s, Math.min(r.d, e) * k * s, n).map(q => [r.c[0] + q[0] * r.u[0] - q[1] * r.u[1], r.c[1] + q[0] * r.u[1] + q[1] * r.u[0]]); const p = R(1); B.walls(R(0.93), 0.4, 6, { ...m, L: LAYER.SHOP }); B.under(p, 6, m); B.walls(p, 6, h, m);
    if (m.L === LAYER.RIBBON) for (let y = 14; y < h; y += FLOOR[2] * 2) ledge(B, p, y, 0.5, 0.7, m); B.roof(p, h, m, o.roof, 1.6); const q = R(0.62); B.walls(q, h, h + 7, m); B.roof(q, h + 7, m, o.roof); if (h > 80) B.beam([r.c[0], h + 7, r.c[1]], [r.c[0], h + 26, r.c[1]], 0.7, NOTEX([220, 220, 220], KIND.METAL)); return h;
  },
  taper(city, C, lot, h, o) {
    const { rng } = C, B = city.B, r = o.r, m = o.pick(LAYER.GLASS, rng.pick([PAL.glass, PAL.bronze])), p = chamfer(rectPoly(r.c, r.u, r.w * 0.94, r.d * 0.94), 0.12), q = scalePoly(p, rng.range(0.5, 0.7)); B.loft(p, q, 0.4, h, m); B.roof(q, h, m, o.roof, 3); rooftop(city, C, q, h, o, true);
    const lines = { ...o.pick(LAYER.STONE, PAL.white), tone: 250 }; for (let i = 0; i < p.length; i += 1) B.beam([p[i][0], 0.4, p[i][1]], [q[i][0], h + 3, q[i][1]], 0.9, lines); return h;
  },
  balcony(city, C, lot, h, o) {
    const { rng } = C, B = city.B, r = o.r, w = r.w * 0.93, d = Math.min(r.d * 0.9, 24), m = o.pick(LAYER.BALCONY, rng.pick([PAL.stucco, PAL.white, PAL.concrete])), p = rectPoly(r.c, r.u, w, d - 3), y = shopBase(B, p, m, 5.2); B.walls(p, y, h, m);
    const slab = { ...m, L: LAYER.STONE, tone: 250 }, n = Math.round((h - y) / FLOOR[7]), fh = (h - y) / n, v = [-r.u[1], r.u[0]], rail = NOTEX(jitter(rng, rng.pick([[210, 210, 206], [150, 170, 176], [90, 96, 100]])), 0, 0, 242); const bays = Math.max(2, Math.round(w / 11)), solid = rng.chance(0.5);
    for (let i = 1; i < n; i++) for (const s of [-1, 1]) { const yy = y + i * fh; const sl = (c, len) => { B.box(c, r.u, len, 1.7, yy - 0.25, yy, slab); B.box([c[0] + v[0] * s * 0.8, c[1] + v[1] * s * 0.8], r.u, len, 0.14, yy, yy + 1.1, rail); }; const c0 = [r.c[0] + v[0] * s * (d / 2 - 0.7), r.c[1] + v[1] * s * (d / 2 - 0.7)]; if (solid) sl(c0, w * 0.98); else for (let b = 0; b < bays; b++) { const t = ((b + 0.5) / bays - 0.5) * w; sl([c0[0] + r.u[0] * t, c0[1] + r.u[1] * t], w / bays * 0.62); } }
    B.roof(p, h, m, o.roof); rooftop(city, C, p, h, o, false); if (r.d > d + 8) for (let i = 0; i < 5; i++) for (const s of [-1, 1]) { const t = rng.range(-0.45, 0.45) * w, k = d / 2 + rng.range(2.5, Math.max(2.6, (r.d - d) / 2)); city.tree(r.c[0] + r.u[0] * t + v[0] * s * k, r.c[1] + r.u[1] * t + v[1] * s * k, rng.range(0.6, 1)); } return h;
  },
  terrace(city, C, lot, h, o) {
    const { rng } = C, B = city.B, r = o.r, n = rng.int(3, 5), m = o.pick(rng.pick([LAYER.RIBBON, LAYER.GRID, LAYER.BALCONY]), rng.pick([PAL.white, PAL.concrete, PAL.stucco])), s = rng.chance(0.5) ? 1 : -1, green = M(LAYER.GRASS, TINT.grass, 0, 0, 0, 232); let y = 0.4;
    for (let i = 0; i < n; i++) { const w = r.w * 0.96 * (1 - i / n * 0.72), c = [r.c[0] + r.u[0] * s * (r.w * 0.96 - w) / 2, r.c[1] + r.u[1] * s * (r.w * 0.96 - w) / 2], p = rectPoly(c, r.u, w, r.d * 0.94), y1 = h * (i + 1) / n, t = r.w * 0.96 * (0.5 - (i + 0.5) / n * 0.72), free = i < n - 1 ? rectPoly([r.c[0] + r.u[0] * (-s * t), r.c[1] + r.u[1] * (-s * t)], r.u, r.w * 0.96 * 0.72 / n, r.d * 0.94) : p; B.walls(p, y, y1, m); B.roof(free, y1, m, i < n - 1 && rng.chance(0.7) ? green : o.roof, 1, 0.6); if (i < n - 1) for (let k = 0; k < 3; k++) { const b = rng.range(-0.38, 0.38) * r.d; city.trees.push([r.c[0] - s * r.u[0] * t - r.u[1] * b, r.c[1] - s * r.u[1] * t + r.u[0] * b, 0.35, 0, rng(), y1]); } else rooftop(city, C, p, y1, o, false); y = y1; } return h;
  },
  court(city, C, lot, h, o) {                         // perimeter block round a garden
    const { rng } = C, B = city.B, r = o.r, m = o.pick(rng.pick([LAYER.STUCCO, LAYER.MASONRY, LAYER.ARCH, LAYER.BRICK]), rng.pick([PAL.stucco, PAL.stone, PAL.brick])), t = clamp(o.thin * 0.26, 8, 13); h = clamp(h, 15, 30); const p = rectPoly(r.c, r.u, r.w * 0.97, r.d * 0.97), q = rectPoly(r.c, r.u, r.w * 0.97 - 2 * t, r.d * 0.97 - 2 * t), y = shopBase(B, p, m); B.walls(p, y, h, m); B.walls(q, 0.4, h, m, true); ledge(B, p, h - 0.6, 0.6, 0.8, m);
    const pitched = rng.chance(0.72), rt = pitched ? o.pick(rng.chance(0.7) ? LAYER.TILES : LAYER.SEAM, rng.chance(0.7) ? PAL.tiles : PAL.copper) : o.roof;
    if (pitched) { const mid = rectPoly(r.c, r.u, r.w * 0.97 - t, r.d * 0.97 - t), hh = h + t * 0.36, e = grow(p, 0.7); for (let i = 0; i < 4; i++) { const j = (i + 1) % 4, L = Math.hypot(p[j][0] - p[i][0], p[j][1] - p[i][1]) / 4; B.quad([e[j][0], h, e[j][1]], [e[i][0], h, e[i][1]], [mid[i][0], hh, mid[i][1]], [mid[j][0], hh, mid[j][1]], rt, [0, 0, L, t / 8]); B.quad([q[i][0], h, q[i][1]], [q[j][0], h, q[j][1]], [mid[j][0], hh, mid[j][1]], [mid[i][0], hh, mid[i][1]], rt, [0, 0, L, t / 8]); } chimneys(B, rng, mid, hh, m, 5); } else B.ring(p, q, h - 0.02, rt);
    city.G.cap(q, 0.5, city.mats.mGrass); const n = clamp(Math.round(polyArea(q) / 70), 1, 9); for (let i = 0; i < n; i++) { const a = rng.range(-0.4, 0.4) * (r.w - 2 * t), b = rng.range(-0.4, 0.4) * (r.d - 2 * t); city.tree(r.c[0] + r.u[0] * a - r.u[1] * b, r.c[1] + r.u[1] * a + r.u[0] * b, rng.range(0.55, 1)); } return pitched ? h + t * 0.36 : h;
  },
  mansard(city, C, lot, h, o) {
    const { rng } = C, B = city.B, r = o.r, m = o.pick(rng.pick([LAYER.STUCCO, LAYER.ARCH, LAYER.MASONRY]), rng.pick([PAL.stucco, PAL.stone])); h = clamp(h, 12, 34); const p = rectPoly(r.c, r.u, r.w * 0.96, r.d * 0.96), y = shopBase(B, p, m); B.walls(p, y, h, m); ledge(B, p, h - 0.7, 0.7, 0.9, m); const rt = o.pick(rng.chance(0.5) ? LAYER.TILES : LAYER.SEAM, rng.chance(0.5) ? PAL.tiles : PAL.copper), k = Math.min(o.thin * 0.3, 5), q = rectPoly(r.c, r.u, r.w * 0.96 - k, r.d * 0.96 - k), rh = rng.range(3.4, 5.4);
    B.loft(p, q, h, h + rh, rt); const top = hip(B, q, r, h + rh, k, rt); chimneys(B, rng, q, h + rh - 1, m, 4);
    const v = [-r.u[1], r.u[0]]; for (let t = -r.w / 2 + 4; t < r.w / 2 - 3; t += 6) for (const s of [-1, 1]) { const c = [r.c[0] + r.u[0] * t + v[0] * s * (r.d * 0.48 - k * 0.32), r.c[1] + r.u[1] * t + v[1] * s * (r.d * 0.48 - k * 0.32)]; B.box(c, r.u, 2, k * 0.55, h, h + rh * 0.72, { ...m, L: LAYER.STONE }, rt); } return top;
  },
  row(city, C, lot, h, o) {
    const { rng } = C, B = city.B, r = o.r, n = Math.max(1, Math.round(r.w / rng.range(7.5, 10))), w = r.w / n, d = Math.min(r.d * 0.9, 15), v = [-r.u[1], r.u[0]], double = r.d > 32; h = clamp(h, 8, 16); let top = 0;
    for (const s of double ? [-1, 1] : [0]) for (let i = 0; i < n; i++) { const t = (i + 0.5) * w - r.w / 2, off = s * (r.d * 0.49 - d / 2), c = [r.c[0] + r.u[0] * t + v[0] * off, r.c[1] + r.u[1] * t + v[1] * off], hh = h * rng.range(0.85, 1.2), m = { ...o.pick(rng.pick([LAYER.STUCCO, LAYER.BRICK, LAYER.STUCCO]), rng.chance(0.6) ? PAL.stucco : PAL.brick), seed: rng.int(0, 255) }; const p = rectPoly(c, r.u, w * 0.985, d); B.walls(p, 0.4, hh, m); const rt = o.pick(rng.chance(0.8) ? LAYER.TILES : LAYER.SEAM, rng.chance(0.8) ? PAL.tiles : PAL.copper);
      if (rng.chance(0.75)) top = Math.max(top, gable(B, c, rng.chance(0.55) ? r.u : v, rng, w, d, r.u, hh, m, rt)); else { B.roof(p, hh, m, o.roof, 0.9, 0.5); top = Math.max(top, hh); } if (rng.chance(0.6)) B.box([c[0] + v[0] * d * 0.22 + r.u[0] * w * 0.3, c[1] + v[1] * d * 0.22 + r.u[1] * w * 0.3], r.u, 1.2, 1, hh, hh + 4.4, { ...m, L: LAYER.STONE }); }
    if (double) for (let i = 0; i < n; i++) { const t = rng.range(-0.45, 0.45) * r.w, off = rng.range(-0.45, 0.45) * Math.max(0, r.d * 0.98 - 2 * d - 4); city.tree(r.c[0] + r.u[0] * t + v[0] * off, r.c[1] + r.u[1] * t + v[1] * off, rng.range(0.5, 0.9)); }
    return top;
  },
  shed(city, C, lot, h, o) {                          // saw-tooth or barrel-roofed works
    const { rng } = C, B = city.B, r = o.r, m = o.pick(rng.pick([LAYER.LOUVER, LAYER.BRICK]), rng.pick([PAL.concrete, PAL.brick])), w = r.w * 0.94, d = r.d * 0.92, v = [-r.u[1], r.u[0]]; h = rng.range(8, 12); const p = rectPoly(r.c, r.u, w, d); B.walls(p, 0.4, h, m); const rt = o.pick(LAYER.SEAM, PAL.copper), n = Math.max(2, Math.round(w / 10)), pt = (a, b, y) => [r.c[0] + r.u[0] * a + v[0] * b, y, r.c[1] + r.u[1] * a + v[1] * b], g = { ...m, L: LAYER.GLASS, tint: PAL.glass[0] };
    for (let i = 0; i < n; i++) { const a = -w / 2 + i * w / n, b = a + w / n, y = h + 3.4; B.quad(pt(a, -d / 2, h), pt(a, d / 2, h), pt(b, d / 2, y), pt(b, -d / 2, y), rt, [0, 0, d / 4, 2.5]); B.quad(pt(b, -d / 2, h), pt(b, -d / 2, y), pt(b, d / 2, y), pt(b, d / 2, h), g, [0, 0, 4, 1]); for (const s of [-1, 1]) { const T3 = [pt(a, s * d / 2, h), pt(b, s * d / 2, h), pt(b, s * d / 2, y)]; if (s < 0) T3.reverse(); B.quad(T3[0], T3[1], T3[2], T3[2], { ...m, L: LAYER.STONE }, [0, 0, 1, 1], [v[0] * s, 0, v[1] * s]); } } return h + 3.4;
  },
  crane(city, C, lot, h, o) {                         // under construction
    const { rng } = C, B = city.B, r = o.r, p = rectPoly(r.c, r.u, r.w * 0.8, r.d * 0.8), con = { ...o.pick(LAYER.STONE, PAL.concrete), tone: 246 }, n = Math.floor(h / 4.6), v = [-r.u[1], r.u[0]]; const at = (a, b) => [r.c[0] + r.u[0] * a + v[0] * b, r.c[1] + r.u[1] * a + v[1] * b];
    B.box(r.c, r.u, r.w * 0.22, r.d * 0.3, 0.4, n * 4.6 + 7, con); for (let i = 1; i <= n; i++) B.prism(p, i * 4.6 - 0.45, i * 4.6, con, con, true); const nx = Math.max(2, Math.round(r.w * 0.8 / 9)), nz = Math.max(2, Math.round(r.d * 0.8 / 9)); for (let i = 0; i <= nx; i++) for (let j = 0; j <= nz; j++) { const q = at((i / nx - 0.5) * r.w * 0.77, (j / nz - 0.5) * r.d * 0.77); if (i === 0 || j === 0 || i === nx || j === nz) B.box(q, r.u, 0.8, 0.8, 0.4, n * 4.6 + 3.4, con); }
    towerCrane(B, at(-r.w * 0.46, r.d * 0.1), n * 4.6 + 26, rng() * TAU); return n * 4.6 + 3.4;
  }
};
const chamfer = (p, k) => { const o = []; for (let i = 0, n = p.length; i < n; i++) { const a = p[(i + n - 1) % n], b = p[i], c = p[(i + 1) % n]; const l = Math.min(Math.hypot(a[0] - b[0], a[1] - b[1]), Math.hypot(c[0] - b[0], c[1] - b[1])) * k; for (const q of [a, c]) { const d = Math.hypot(q[0] - b[0], q[1] - b[1]); o.push([b[0] + (q[0] - b[0]) / d * l, b[1] + (q[1] - b[1]) / d * l]); } } return o; };
function chimneys(B, rng, p, y, m, n) { for (let i = 0; i < n; i++) { const k = rng.int(0, p.length - 1), a = p[k], b = p[(k + 1) % p.length], t = rng.range(0.1, 0.9), l = Math.hypot(b[0] - a[0], b[1] - a[1]); B.box([lerp(a[0], b[0], t), lerp(a[1], b[1], t)], [(b[0] - a[0]) / l, (b[1] - a[1]) / l], 1.8, 1, y - 1.5, y + 2.2, { ...m, L: LAYER.STONE }); } }
function hip(B, q, r, y, k, m) { const w = Math.hypot(q[1][0] - q[0][0], q[1][1] - q[0][1]), d = Math.hypot(q[2][0] - q[1][0], q[2][1] - q[1][1]), long = w >= d, s = Math.max(0, (long ? w - d : d - w)) / 2, u = long ? r.u : [-r.u[1], r.u[0]], hh = y + Math.min(w, d) * 0.16, a = [r.c[0] - u[0] * s, hh, r.c[1] - u[1] * s], b = [r.c[0] + u[0] * s, hh, r.c[1] + u[1] * s], Q = i => [q[i][0], y, q[i][1]], L = Math.max(w, d) / 4, S = Math.min(w, d) / 8; const o = long ? [0, 1, 2, 3] : [1, 2, 3, 0]; B.quad(Q(o[1]), Q(o[0]), a, b, m, [0, 0, L, S]); B.quad(Q(o[3]), Q(o[2]), b, a, m, [0, 0, L, S]); B.quad(Q(o[2]), Q(o[1]), b, b, m, [0, 0, S * 2, S]); B.quad(Q(o[0]), Q(o[3]), a, a, m, [0, 0, S * 2, S]); return hh; }
function gable(B, c, dir, rng, w, d, u, y, m, rt) {     // ridge runs along `dir`
  const along = Math.abs(dir[0] * u[0] + dir[1] * u[1]) > 0.5, v = [-u[1], u[0]], a = along ? u : v, b = along ? v : [-u[0], -u[1]], La = (along ? w : d) / 2, Lb = (along ? d : w) / 2, H = Lb * 0.72, e = 0.5; const P = (s, t, h) => [c[0] + a[0] * s + b[0] * t, h, c[1] + a[1] * s + b[1] * t];
  for (const s of [1, -1]) { const p = [P(s * La, s * (Lb + e), y - e * 0.72), P(-s * La, s * (Lb + e), y - e * 0.72), P(-s * La, 0, y + H), P(s * La, 0, y + H)]; B.quad(p[1], p[0], p[3], p[2], rt, [0, 0, La / 2, Lb / 3]); const q = [P(s * La, -s * Lb, y), P(s * La, s * Lb, y), P(s * La, 0, y + H)]; B.quad(q[0], q[1], q[2], q[2], { ...m, L: LAYER.STONE }, [0, 0, 1, 1], [a[0] * s, 0, a[1] * s]); B.quad(q[1], q[0], q[2], q[2], { ...m, L: LAYER.STONE }, [0, 0, 1, 1], [a[0] * s, 0, a[1] * s]); }
  return y + H;
}
function crown(B, rng, p, h, m) {
  let y = h, q = p; ledge(B, p, h - 1, 1, 0.8, m); B.cap(p, h, { ...m, L: LAYER.STONE }); for (let i = 0; i < 3; i++) { q = scalePoly(q, 0.76); const t = rng.range(4, 8); B.walls(q, y, y + t, m); ledge(B, q, y + t - 0.7, 0.7, 0.5, m); y += t; B.cap(q, y, { ...m, L: LAYER.STONE }); } const c = centroid(q), top = scalePoly(q, 0.12), rt = { L: LAYER.SEAM, tint: rng.pick(PAL.copper), seed: 0, tone: 246 }, t = rng.range(10, 20); B.loft(scalePoly(q, 0.9), top, y, y + t, rt); B.beam([c[0], y + t - 1, c[1]], [c[0], y + t + rng.range(12, 26), c[1]], 0.6, NOTEX([220, 220, 220], KIND.METAL));
}
function towerCrane(B, c, h, a) {
  const y = NOTEX([232, 176, 44], 0, 0, 236), red = NOTEX([190, 60, 40], 0, FLAG.RED, 236), u = [Math.cos(a), Math.sin(a)], P = (d, yy, s = 0) => [c[0] + u[0] * d - u[1] * s, yy, c[1] + u[1] * d + u[0] * s], w = 0.9; for (const i of [-w, w]) for (const j of [-w, w]) B.beam(P(i, 0.4, j), P(i, h, j), 0.28, y); for (let k = 0; k < h; k += 3.6) for (const s of [-w, w]) { B.beam(P(-w, k, s), P(w, Math.min(h, k + 3.6), s), 0.16, y); B.beam(P(s, k, -w), P(s, Math.min(h, k + 3.6), w), 0.16, y); }
  const R = 44; B.beam(P(-14, h, -0.7), P(R, h, -0.7), 0.3, y); B.beam(P(-14, h, 0.7), P(R, h, 0.7), 0.3, y); B.beam(P(0, h + 1.8), P(R, h + 1.6), 0.26, y); for (let d = 0; d < R; d += 2.6) { B.beam(P(d, h, -0.7), P(d + 1.3, h + 1.7), 0.14, y); B.beam(P(d + 1.3, h + 1.7), P(d + 2.6, h, 0.7), 0.14, y); } B.beam(P(0, h), P(0, h + 7), 0.7, y); B.beam(P(0, h + 7), P(R * 0.7, h + 1.7), 0.12, y); B.beam(P(0, h + 7), P(-13, h), 0.12, y); B.box([P(-12, 0)[0], P(-12, 0)[2]], u, 3.6, 2, h - 2.6, h, NOTEX([140, 140, 140])); B.box([P(1.8, 0)[0], P(1.8, 0)[2]], u, 2, 1.6, h - 2.4, h, red); B.beam(P(R * 0.6, h), P(R * 0.6, h - 16), 0.08, y);
}
