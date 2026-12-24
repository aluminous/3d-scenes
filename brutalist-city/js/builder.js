// A small solid-modelling kit. Everything in the city is quads, 40 bytes per vertex:
//   position f32x3 | normal i8x3 + baked occlusion u8 | face uv in metres + face size f32x4
//   | material, seed, metres below the edge water runs from (x5), building tone u8x4
//   | metres above a hanging edge (x8, 255 none), wall flags, light found indoors (sky, lamps) u8x4
// Indoors, where no rain runs, the two weather numbers hold the distance to the row of ceiling
// lights instead: metres to the side and metres below, both x50.
// the sign over a shop suits its shelves, which the shader fills by the seed of the glass: books and paper, bottles, pots, cloth; the last row is for cafes.
// The numbers are places in the list of words in renderer.js
const TRADES = [[1, 3, 14, 22, 29, 30], [8, 11, 17, 26], [4, 7, 13, 16, 19, 24], [9, 20, 25], [0, 2, 15, 18, 27]];
export const trade = (kind, seed, r) => { const t = TRADES[kind === 5 ? 4 : ((seed * 256) & 255) % 4]; return t[r % t.length]; };
export const M = {
  CAST: 0, BOARD: 1, BOARDH: 2, RIB: 3, SOFFIT: 4, GLASS: 5, METAL: 6, ASPHALT: 7, WATER: 8,
  LAMP: 9, SOIL: 10, PEBBLE: 11, LEAF: 12, GLOW: 13, FAR: 14, SIGN: 15, PAVE: 16, BEACON: 17,
  // things that stand about in numbers, see props.js
  BARK: 18, PAINT: 19, CHROME: 20, TYRE: 21, CARGLASS: 22, HEAD: 23, TAIL: 24, CLOTH: 25, WOOD: 26, SHELL: 27, BUSWIN: 28,
  // ROOF is glass overhead: it keeps the rain out and is never drawn
  ROOF: 29, COLOUR: 30, CARPET: 31, FLOOR: 32, POSTER: 33, WORDS: 34, LAWN: 35, DOWNLIGHT: 36,
  // people: see body.js
  BODY: 37,
  // the inside of cars and buses: see cars.js
  CABIN: 38,
};
// wall flags, read by the concrete shader
export const FL = { SOLID_SIDES: 1, GRILLE: 2, SILL: 4, SHELTER: 8, STAGGER: 16, ROUND: 32, INSIDE: 64, SPILL: 128 };
export const STRIDE = 40, WORDS = STRIDE / 4;

export class Builder {
  constructor(cap = 60000) { this.alloc(cap); this.reset(); }
  alloc(cap) {
    const buf = new ArrayBuffer(cap * STRIDE);
    if (this.u8) new Uint8Array(buf).set(this.u8.subarray(0, this.n * STRIDE));
    this.room = cap; this.buf = buf;
    this.f = new Float32Array(buf); this.i8 = new Int8Array(buf); this.u8 = new Uint8Array(buf);
  }
  reset() {
    this.n = 0; this.stack = []; this.ox = this.oy = this.oz = 0; this.c = 1; this.s = 0;
    this.tone = 128; this.lights = []; this.props = []; this.folk = []; this.ways = []; this.sm = null; this.fl = 0; this.hang = null;
    this.bake = null; this.row = null; this.spill = null;
    this.min = [1e9, 1e9, 1e9]; this.max = [-1e9, -1e9, -1e9]; this.sc = 1;
  }
  // ---- transform: translation plus yaw, which is all a building needs
  push(x, y, z, yaw = 0) {
    this.stack.push([this.ox, this.oy, this.oz, this.c, this.s]);
    const { c, s } = this, cy = Math.cos(yaw), sy = Math.sin(yaw);
    this.ox += x * c + z * s; this.oy += y; this.oz += -x * s + z * c;
    this.c = c * cy - s * sy; this.s = s * cy + c * sy;
  }
  pop() { [this.ox, this.oy, this.oz, this.c, this.s] = this.stack.pop(); }
  light(x, y, z, col, radius, kind = 0) {
    this.lights.push([this.ox + x * this.c + z * this.s, this.oy + y, this.oz - x * this.s + z * this.c, ...col, radius, kind]);
  }
  // stand a prop here: see props.js for the kinds. Indoors it takes the light of the spot
  prop(kind, x, y, z, yaw = 0, size = 1, seed = 0.5, tall = 1) {
    const X = this.ox + x * this.c + z * this.s, Y = this.oy + y, Z = this.oz - x * this.s + z * this.c, l = this.bake ? this.bake(X, Y + 0.9 * size, Z, 0, 1, 0, 1) : [-1, 0];
    this.props.push(kind, X, Y, Z, yaw + Math.atan2(this.s, this.c), size, seed, tall, l[0], l[1]);
  }
  // take away the things and people on the ground between these bounds, where something else stands now, and also the chairs of every table that goes, with whoever sits there. table: the number of its kind
  clear(x0, x1, z0, z1, table) {
    const from = (X, Y, Z) => { const u = X - this.ox, v = Z - this.oz; return [u * this.c - v * this.s, Y - this.oy, u * this.s + v * this.c]; }, between = ([x, y, z]) => y <= 3 && x >= x0 && x <= x1 && z >= z0 && z <= z1;
    const tables = []; for (let k = 0; k < this.props.length; k += 10) if (this.props[k] === table) { const p = from(...this.props.slice(k + 1, k + 4)); if (between(p)) tables.push(p); }
    const stays = (X, Y, Z) => { const p = from(X, Y, Z); return !between(p) && !tables.some(t => p[1] <= 3 && Math.hypot(p[0] - t[0], p[2] - t[2]) < .8); };
    const sift = (list, n, i) => { let to = 0; for (let k = 0; k < list.length; k += n) if (stays(list[k + i], list[k + i + 1], list[k + i + 2])) for (let j = 0; j < n; j++) list[to++] = list[k + j]; list.length = to; };
    sift(this.props, 10, 1); sift(this.folk, 12, 3);
  }
  // somebody who stays here: which figure, what they do, what they have with them (see people.js)
  person(who, clip, items, x, y, z, yaw = 0, size = 1, seed = 0.5, look = 0) {
    const X = this.ox + x * this.c + z * this.s, Y = this.oy + y, Z = this.oz - x * this.s + z * this.c, l = this.bake ? this.bake(X, Y + 0.9 * size, Z, 0, 1, 0, 1) : [-1, 0];
    this.folk.push(who, items, clip, X, Y, Z, yaw + Math.atan2(this.s, this.c), size, seed, look, l[0], l[1]);
  }
  // a route for people (1) or cars (0) between two points: see life.js
  way(type, a, c, v, gap, seed, sky = -1, lamp = 0) {
    const T = ([x, y, z]) => [this.ox + x * this.c + z * this.s, this.oy + y, this.oz - x * this.s + z * this.c]; this.ways.push([type, ...T(a), ...T(c), v, gap, seed, sky, lamp]);
  }
  // ---- the one primitive. p = 12 local coords, counter-clockwise seen from outside.
  // e and a are exposure and occlusion at the four corners, 0..1
  q(p, u0, v0, u1, v1, w, h, mat, seed, e0 = 0, e1 = 0, e2 = e1, e3 = e0, a0 = 1, a1 = 1, a2 = 1, a3 = 1) {
    if (this.n + 4 > this.room) this.alloc(this.room * 2);
    const { f, i8, u8, c, s, ox, oy, oz } = this;
    let ax = p[3] - p[0], ay = p[4] - p[1], az = p[5] - p[2];
    let bx = p[9] - p[0], by = p[10] - p[1], bz = p[11] - p[2];
    if (bx * bx + by * by + bz * bz < 1e-9) { bx = p[6] - p[0]; by = p[7] - p[1]; bz = p[8] - p[2]; }
    else if (ax * ax + ay * ay + az * az < 1e-9) { ax = p[6] - p[0]; ay = p[7] - p[1]; az = p[8] - p[2]; }
    let nx = ay * bz - az * by, ny = az * bx - ax * bz, nz = ax * by - ay * bx;
    const l = 1 / (Math.hypot(nx, ny, nz) || 1); nx *= l; ny *= l; nz *= l;
    const sm = this.sm;
    for (let k = 0; k < 4; k++) {
      const o = (this.n + k) * WORDS, b = o * 4, lx = p[k * 3], lz = p[k * 3 + 2];
      const x = ox + lx * c + lz * s, y = oy + p[k * 3 + 1], z = oz - lx * s + lz * c;
      f[o] = x; f[o + 1] = y; f[o + 2] = z;
      if (x < this.min[0]) this.min[0] = x; if (x > this.max[0]) this.max[0] = x;
      if (y < this.min[1]) this.min[1] = y; if (y > this.max[1]) this.max[1] = y;
      if (z < this.min[2]) this.min[2] = z; if (z > this.max[2]) this.max[2] = z;
      let mx = nx, mz = nz;
      if (sm) { const r = k === 0 || k === 3 ? 0 : 2; mx = sm[r]; mz = sm[r + 1]; }
      const wx = mx * c + mz * s, wz = -mx * s + mz * c;
      i8[b + 12] = Math.round(wx * 127); i8[b + 13] = Math.round(ny * 127); i8[b + 14] = Math.round(wz * 127);
      u8[b + 15] = 127 * (k === 0 ? a0 : k === 1 ? a1 : k === 2 ? a2 : a3);
      f[o + 4] = k === 0 || k === 3 ? u0 : u1; f[o + 5] = k < 2 ? v0 : v1; f[o + 6] = w; f[o + 7] = h;
      u8[b + 32] = mat; u8[b + 33] = (seed * 256) & 255;
      const e = k === 0 ? e0 : k === 1 ? e1 : k === 2 ? e2 : e3; u8[b + 34] = mat === M.GLASS ? 255 * e : 5 * Math.min(51, -7 * Math.log(Math.min(1, Math.max(e, 6.8e-4)))); u8[b + 35] = this.tone;
      u8[b + 36] = this.hang === null ? 255 : Math.min(254, Math.max(0, (p[k * 3 + 1] - this.hang) * 8)); u8[b + 37] = this.fl; u8[b + 38] = u8[b + 39] = 0;
      if (this.bake) {
        const l = this.bake(x, y, z, wx, ny, wz, 0); u8[b + 37] |= FL.INSIDE; u8[b + 38] = 255 * Math.sqrt(Math.min(1, l[0])); u8[b + 39] = 255 * Math.sqrt(Math.min(1, l[1]));
        if (mat !== M.GLASS) { u8[b + 34] = this.row ? Math.min(255, 50 * this.row[k][0]) : 0; u8[b + 36] = this.row ? Math.min(254, Math.max(0, 50 * this.row[k][1])) : 0; }
      } else if (this.spill) { u8[b + 37] |= FL.SPILL; u8[b + 38] = this.spill[0]; u8[b + 39] = 255 * this.spill[k + 1]; }
    }
    this.n += 4;
  }
  // ---- wall frames: viewer outside sees A on the left and B on the right
  frame(ax, az, bx, bz, y0, y1, top = y1) {
    const len = Math.hypot(bx - ax, bz - az) || 1e-6, tx = (bx - ax) / len, tz = (bz - az) / len;
    return { ax, az, tx, tz, nx: -tz, nz: tx, len, y0, h: y1 - y0, top };
  }
  ex(F, v) { return Math.exp(-Math.max(0, F.top - F.y0 - v) / 7); }
  // rectangle in wall coordinates, d metres proud of the wall. mode: real face size, or a
  // virtual panel grid drawn by the shader when pw is given.
  r(F, u0, u1, v0, v1, d, mat, seed, o = {}) {
    if (u1 - u0 < 1e-3 || v1 - v0 < 1e-3) return;
    const P = (u, v) => [F.ax + F.tx * u + F.nx * d, F.y0 + v, F.az + F.tz * u + F.nz * d];
    const p = [...P(u0, v0), ...P(u1, v0), ...P(u1, v1), ...P(u0, v1)];
    const e0 = o.e ?? this.ex(F, v0), e1 = o.e ?? this.ex(F, v1), a0 = o.a0 ?? 1, a1 = o.a1 ?? 1;
    this.on(F, o.fl);
    if (o.pw) this.q(p, u0, v0, u1, v1, -o.pw, -(o.ph || 3.3), mat, seed, e0, e0, e1, e1, a0, a0, a1, a1);
    else this.q(p, 0, 0, u1 - u0, v1 - v0, u1 - u0, v1 - v0, mat, seed, e0, e0, e1, e1, a0, a0, a1, a1);
    this.off();
  }
  // what the weather needs to know about a wall: flags, and the level of a hanging lower edge
  on(F, fl = 0) { this.fl = (F.fl || 0) | fl; this.hang = F.hang ? F.y0 : null; }
  off() { this.fl = 0; this.hang = null; }
  // blank wall with a formwork grid. Each building has its own shutter size, and some lay
  // the panels like bricks. Split where the exposure byte runs out
  blind(F, u0, u1, v0, v1, d, mat, seed, o = {}) {
    const k = this.tone, g = o.pw ? o : { pw: [3.6, 4.8, 6, 2.4][k & 3], ph: [3.3, 2.7, 3.9, 3.3, 1.65][k % 5], fl: k % 7 < 3 ? FL.STAGGER : 0, ...o };
    let v = v0; for (const s of [v1 - 50, v1]) if (s > v + 0.5 || s === v1) { this.r(F, u0, u1, v, s, d, mat, seed, g); v = s; }
  }
  // an opening: four reveals, optionally splayed, ending dep metres back. Returns the inner rect.
  hole(F, u0, u1, v0, v1, dep, o = {}) {
    const mat = o.mat ?? M.CAST, s = o.seed ?? 0.3, d0 = o.d || 0, d1 = d0 - dep;
    const U0 = u0 + (o.su || 0), U1 = u1 - (o.su || 0), V0 = v0 + (o.sb || 0), V1 = v1 - (o.st || 0);
    const P = (u, v, d) => [F.ax + F.tx * u + F.nx * d, F.y0 + v, F.az + F.tz * u + F.nz * d];
    // lit: the kind of window at the back, whose light then falls on the reveals
    const w = u1 - u0, h = v1 - v0, i = o.dark ?? 0.55, e = 0, k = o.lit === undefined || o.lit < 0 ? 0 : o.lit * 42 + 8, far = Math.exp(-dep / 1.1), sp = (a, b, c, d) => { this.spill = k ? [k, a, b, c, d] : null; };
    sp(far, 1, 1, far);
    this.q([...P(u0, v0, d0), ...P(U0, V0, d1), ...P(U0, V1, d1), ...P(u0, v1, d0)], 0, 0, dep, h, dep, h, mat, s, e, 0, 0, e, 1, i, i, 0.9); sp(1, far, far, 1);
    this.q([...P(U1, V0, d1), ...P(u1, v0, d0), ...P(u1, v1, d0), ...P(U1, V1, d1)], 0, 0, dep, h, dep, h, mat, s, 0, e, e, 0, i, 1, 0.9, i); sp(far, far, 1, 1);
    this.q([...P(u0, v0, d0), ...P(u1, v0, d0), ...P(U1, V0, d1), ...P(U0, V0, d1)], 0, 0, w, dep, w, dep, mat, s, 0.9, 0.9, 0.5, 0.5, 1, 1, i, i); sp(1, 1, far, far);
    this.q([...P(U0, V1, d1), ...P(U1, V1, d1), ...P(u1, v1, d0), ...P(u0, v1, d0)], 0, 0, w, dep, w, dep, o.head ?? mat, s, 0, 0, 0.2, 0.2, i * 0.8, i * 0.8, 0.85, 0.85); this.spill = null;
    return [U0, U1, V0, V1, d1];
  }
  // glass. kind: 0 flats, 1 red, 2 office, 3 never lit, 4 shop, 5 cafe
  glass(F, u0, u1, v0, v1, d, seed, kind = 0) { this.r(F, u0, u1, v0, v1, d, M.GLASS, seed, { e: (kind * 42 + 8) / 255, a0: 0.8, a1: 0.7 }); }
  window(F, u0, u1, v0, v1, dep, seed, kind, o = {}) {
    const [a, b, c, d, e] = this.hole(F, u0, u1, v0, v1, dep, { ...o, seed, lit: kind });
    if (kind < 0) this.r(F, a, b, c, d, e, M.GLOW, seed, { e: 0.5, a0: 1, a1: 1 }); else this.glass(F, a, b, c, d, e, seed, kind);
  }
  // ---- solids
  box(x0, y0, z0, x1, y1, z1, mat, seed = 0.5, o = {}) {
    const m = o.mask ?? 63, w = x1 - x0, h = y1 - y0, d = z1 - z0, t = o.t ?? 0.9, b = o.b ?? Math.exp(-h / 7) * t;
    const ab = o.ab ?? 1, vp = o.pw;
    const W = (l, hh) => (vp ? [-vp, -(o.ph || 3.3)] : [l, hh]);
    if (m & 1) this.q([x0, y0, z1, x1, y0, z1, x1, y1, z1, x0, y1, z1], 0, 0, w, h, ...W(w, h), mat, seed, b, b, t, t, ab, ab, 1, 1);
    if (m & 2) this.q([x1, y0, z1, x1, y0, z0, x1, y1, z0, x1, y1, z1], 0, 0, d, h, ...W(d, h), mat, seed + 0.13, b, b, t, t, ab, ab, 1, 1);
    if (m & 4) this.q([x1, y0, z0, x0, y0, z0, x0, y1, z0, x1, y1, z0], 0, 0, w, h, ...W(w, h), mat, seed + 0.29, b, b, t, t, ab, ab, 1, 1);
    if (m & 8) this.q([x0, y0, z0, x0, y0, z1, x0, y1, z1, x0, y1, z0], 0, 0, d, h, ...W(d, h), mat, seed + 0.41, b, b, t, t, ab, ab, 1, 1);
    if (m & 16) this.q([x0, y1, z1, x1, y1, z1, x1, y1, z0, x0, y1, z0], 0, 0, w, d, ...W(w, d), o.top ?? mat, seed + 0.57, 1);
    if (m & 32) this.q([x0, y0, z0, x1, y0, z0, x1, y0, z1, x0, y0, z1], 0, 0, w, d, ...W(w, d), o.bot ?? mat, seed + 0.71, 0, 0, 0, 0, 0.8, 0.8, 0.8, 0.8);
  }
  // polygon side walls; pts ordered so each edge reads left to right from outside
  loft(A, ya, B, yb, mat, seed, o = {}) {
    const n = A.length, k = o.open ? n - 1 : n, ex = y => Math.exp(-Math.max(0, o.top - y) / 7), e0 = o.top === undefined ? o.e0 ?? 0.3 : ex(ya), e1 = o.top === undefined ? o.e1 ?? 0.8 : ex(yb); let u = 0;
    this.fl = (o.fl || 0) | (o.sm || o.pw ? FL.ROUND : 0); this.hang = o.hang ?? null;
    for (let i = 0; i < k; i++) {
      const a = A[i], b = A[(i + 1) % n], c = B[(i + 1) % n], d = B[i], w = Math.hypot(b[0] - a[0], b[1] - a[1]) || Math.hypot(c[0] - d[0], c[1] - d[1]);
      if (w < 1e-4) continue;
      if (o.skip && o.skip(i)) { u += w; continue; }
      const h = Math.hypot(yb - ya, d[0] - a[0], d[1] - a[1]);
      if (o.sm && a[2] !== undefined) this.sm = [a[2], a[3], b[2], b[3]];
      const cont = o.sm || o.pw, U = cont ? u : 0;
      this.q([a[0], ya, a[1], b[0], ya, b[1], c[0], yb, c[1], d[0], yb, d[1]], U, 0, U + w, h, cont ? -(o.pw || 4.8) : w, cont ? -(o.ph || h) : h, mat, seed + (cont ? 0 : i * 0.17),
        e0, e0, e1, e1, o.a0 ?? 1, o.a0 ?? 1, o.a1 ?? 1, o.a1 ?? 1);
      this.sm = null; u += w;
    }
    this.off();
  }
  cap(P, y, up, mat, seed, a = 1, e = 1) {
    const n = P.length, V = i => { const p = P[up ? i : n - 1 - i]; return [p[0], y, p[1]]; };
    for (let i = 1; i < n - 1; i += 2) {
      const p = [...V(0), ...V(i), ...V(i + 1), ...V(Math.min(i + 2, n - 1))];
      const o = this.n; this.q(p, 0, 0, 0, 0, -4.8, -4.8, mat, seed, e, e, e, e, a, a, a, a);
      for (let k = 0; k < 4; k++) { this.f[(o + k) * WORDS + 4] = p[k * 3] + 50; this.f[(o + k) * WORDS + 5] = p[k * 3 + 2] + 50; }
    }
  }
  circle(cx, cz, r, n, a0 = 0, a1 = Math.PI * 2) {
    const o = []; for (let i = 0; i < n; i++) { const a = a0 - (i / n) * (a1 - a0); o.push([cx + Math.cos(a) * r, cz + Math.sin(a) * r, Math.cos(a), Math.sin(a)]); } return o;
  }
  // thin prism between two arbitrary points: branches, cables, handrails
  stick(x0, y0, z0, x1, y1, z1, r0, r1, mat, sides = 3) {
    let dx = x1 - x0, dy = y1 - y0, dz = z1 - z0; const l = Math.hypot(dx, dy, dz) || 1; dx /= l; dy /= l; dz /= l;
    let ux = Math.abs(dy) > 0.9 ? 1 : 0, uy = ux ? 0 : 1, vx = uy * dz, vy = -ux * dz, vz = ux * dy - uy * dx;
    const m = 1 / Math.hypot(vx, vy, vz); vx *= m; vy *= m; vz *= m;
    const wx = dy * vz - dz * vy, wy = dz * vx - dx * vz, wz = dx * vy - dy * vx;
    const R = (i, r) => { const a = (i / sides) * Math.PI * 2, c = Math.cos(a) * r, s = Math.sin(a) * r; return [vx * c + wx * s, vy * c + wy * s, vz * c + wz * s]; };
    for (let i = 0; i < sides; i++) {
      const a = R(i, r0), b = R(i + 1, r0), c = R(i + 1, r1), d = R(i, r1);
      this.q([x0 + a[0], y0 + a[1], z0 + a[2], x0 + b[0], y0 + b[1], z0 + b[2], x1 + c[0], y1 + c[1], z1 + c[2], x1 + d[0], y1 + d[1], z1 + d[2]], 0, 0, r0 * 2, l, r0 * 2, l, mat, 0.4, 0.2, 0.2);
    }
  }
  rail(x0, z0, x1, z1, y, h = 1.05) {
    const l = Math.hypot(x1 - x0, z1 - z0), n = Math.max(1, Math.round(l / 1.9));
    this.stick(x0, y + h, z0, x1, y + h, z1, 0.045, 0.045, M.METAL, 4);
    this.stick(x0, y + h * 0.5, z0, x1, y + h * 0.5, z1, 0.022, 0.022, M.METAL, 3);
    for (let i = 0; i <= n; i++) { const t = i / n, x = x0 + (x1 - x0) * t, z = z0 + (z1 - z0) * t; this.stick(x, y, z, x, y + h, z, 0.03, 0.03, M.METAL, 3); }
  }
  done() {
    // solid faces first, then leaves and roof glass, which most passes leave out or treat apart
    const Q = STRIDE * 4, out = new Uint8Array(this.n * STRIDE), n = this.n / 4, leaf = i => { const m = this.u8[i * Q + 32]; return m === M.LEAF || m === M.ROOF; }; let w = 0, solid = 0;
    for (let i = 0, a = 0; i <= n; i++) if (i === n || leaf(i)) { if (i > a) { out.set(this.u8.subarray(a * Q, i * Q), w); w += (i - a) * Q; } a = i + 1; }
    solid = w / STRIDE;
    for (let i = 0; i < n; i++) if (leaf(i)) { out.set(this.u8.subarray(i * Q, (i + 1) * Q), w); w += Q; }
    return { verts: out.buffer, n: this.n, solid, min: this.min, max: this.max, lights: this.lights, props: Float32Array.from(this.props), folk: Float32Array.from(this.folk), ways: this.ways };
  }
}
