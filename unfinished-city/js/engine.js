'use strict';
/* ---------------------------------------------------------------------------
   engine.js : draws one sheet per frame
     surfaces -> occlusion -> haze -> ink (lines, crowd) -> page
   The city is a tile that repeats in x and z, so you can fly for ever. It is
   kept in groups of 64 faces or strokes, and a group is drawn only when it is
   in view, big enough for a pencil to hold, and not hidden behind another.
--------------------------------------------------------------------------- */
{
  const { G, M, V, clamp, mod, encSize, TAU, MANY } = UC;
  const UNIT = { uDepth: 0, uG0: 1, uG1: 2, uAO: 3, uMist: 4, uInk: 5, uPaper: 6, uGobo: 7, uNoise: 8, uSh0: 9, uSh1: 10, uStrokes: 11, uSigns: 12, uGreen: 13, uCast: 14, uTile: 16, uCity: 17, uShut: 18 };
  const FAR = 7600, NEAR = 0.8, SH = 2048, L_POLY = UC.L.POLY, TILE = 16, OCT = 65535 / 16, SLICE = 800;

  /* the greatest of every square and its eight neighbours */
  const around = (a, b, t, w, h) => {
    for (let y = 0, i = 0; y < h; y++) for (let x = 0; x < w; x++, i++) { let m = a[i]; if (x && a[i - 1] > m) m = a[i - 1]; if (x < w - 1 && a[i + 1] > m) m = a[i + 1]; t[i] = m; }
    for (let i = 0, n = w * h; i < n; i++) { let m = t[i]; if (i >= w && t[i - w] > m) m = t[i - w]; if (i < n - w && t[i + w] > m) m = t[i + w]; b[i] = m; }
    return b;
  };

  /* What an earlier frame knew about distance, square by square, with the eye it
     was seen by. A box that lies behind the farthest thing in every square it
     touches cannot be seen. As the eye moves on, whatever hides things counts
     for less near its edges, and the nearer it stands the sooner. */
  class Veil {
    constructor(a, w, h, W, H, eye) {
      const n = w * h, u = new Uint16Array(a.buffer, 0, n * 2); this.w = w; this.h = h; this.W = W; this.H = H; this.eye = eye;
      this.far = new Uint16Array(n); this.near = new Uint16Array(n); this.code = new Uint16Array(n); this.good = 0; let odd = 0;
      for (let i = 0; i < n; i++) { const p = u[i * 2] || 65535, q = u[i * 2 + 1]; this.far[i] = p; this.near[i] = q; if (p < 65535) this.good++; if (q > p + 600) odd++; }
      /* some browsers blank or scramble what a page reads back: the nearest thing then turns out farther than the farthest, and nothing here can be believed */
      if (odd * 50 > n) { this.far.fill(65535); this.good = 0; }
    }
    from(eye) {
      const { far, near, code, w, h, W, H } = this, e = this.eye, m = e.vp, n = far.length; this.turned = off(eye, e);
      /* how far something one metre away slides across the page: now, and by the next frame */
      const x = eye.x - e.x, y = eye.y - e.y, z = eye.z - e.z, [p, q, r] = eye.go, slide = (x, y, z) => [(m[0] * x + m[4] * y + m[8] * z) * W / 2, (m[1] * x + m[5] * y + m[9] * z) * H / 2, m[3] * x + m[7] * y + m[11] * z];
      const [a0, a1, a2] = slide(x, y, z), [b0, b1, b2] = slide(x + p, y + q, z + r);
      /* and how much of it has come in from the left, below, the right and above */
      const comes = (x, y, z) => [-x - W / 2 * z, -y - H / 2 * z, x - W / 2 * z, y - H / 2 * z], c = comes(b0, b1, b2); this.come = comes(a0, a1, a2).map((d, i) => Math.max(d, c[i], 0));
      if (Math.max(Math.abs(a0), Math.abs(a1), Math.abs(a2), Math.abs(b0), Math.abs(b1), Math.abs(b2)) < 1e-3) { code.set(far); return this; }
      const t = this.t || (this.t = new Uint16Array(n)), f = this.f || (this.f = [0, 1, 2].map(() => new Uint16Array(n))), k = OCT / 2; let good = 0;
      if (!this.wide) { this.wide = true; around(far, f[0], t, w, h); around(f[0], f[1], t, w, h); around(f[1], f[2], t, w, h); }
      for (let j = 0, i = 0; j < h; j++) for (let l = 0; l < w; l++, i++) {
        const u = (l + 0.5) * TILE - W / 2, v = (j + 0.5) * TILE - H / 2, ax = a0 - u * a2, ay = a1 - v * a2, bx = b0 - u * b2, by = b1 - v * b2, c = near[i] - Math.log2(Math.max(ax * ax + ay * ay, bx * bx + by * by, 1e-6)) * k;
        if ((code[i] = c >= -OCT ? far[i] : c >= -4 * OCT ? f[0][i] : c >= -5 * OCT ? f[1][i] : c >= -5.58 * OCT ? f[2][i] : 65535) < 65535) good++;
      }
      return good * 5 > this.good ? this : null; /* seen from too far away to be of any use */
    }
    /* corners relative to the eye that saw this */
    hides(x0, y0, z0, x1, y1, z1) {
      const m = this.eye.vp, F0 = m[3], F1 = m[7], F2 = m[11], w = F0 * (F0 > 0 ? x0 : x1) + F1 * (F1 > 0 ? y0 : y1) + F2 * (F2 > 0 ? z0 : z1), edge = w * (0.994 - 1.5 * this.eye.pixA) - 0.7; if (!(edge > 1)) return false;
      const ax = m[0] * x0, bx = m[0] * x1, ay = m[4] * y0 + m[12], by = m[4] * y1 + m[12], az = m[8] * z0, bz = m[8] * z1, cx = m[1] * x0, dx = m[1] * x1, cy = m[5] * y0 + m[13], dy = m[5] * y1 + m[13], cz = m[9] * z0, dz = m[9] * z1;
      const ex = F0 * x0, fx = F0 * x1, ey = F1 * y0, fy = F1 * y1, ez = F2 * z0, fz = F2 * z1; let u0 = 1e9, u1 = -1e9, v0 = 1e9, v1 = -1e9;
      for (let k = 0; k < 8; k++) {
        const i = k & 1, j = k & 2, l = k & 4, q = 1 / ((i ? fx : ex) + (j ? fy : ey) + (l ? fz : ez)), u = ((i ? bx : ax) + (j ? by : ay) + (l ? bz : az)) * q, v = ((i ? dx : cx) + (j ? dy : cy) + (l ? dz : cz)) * q;
        if (u < u0) u0 = u; if (u > u1) u1 = u; if (v < v0) v0 = v; if (v > v1) v1 = v;
      }
      /* a part of it that was off the page may have come into view. What stood before it may have ended just beyond the edge as well; that would cost
         more to follow up than the few pixels it is ever seen in are worth */
      const come = this.come, most = (4 - this.turned) * edge; if ((u0 < -1 && come[0] > most) || (v0 < -1 && come[1] > most) || (u1 > 1 && come[2] > most) || (v1 > 1 && come[3] > most)) return false;
      const w_ = this.w, h_ = this.h, sx = this.W / 2, sy = this.H / 2, code = this.code, c = Math.log2(edge) * OCT;
      let a = Math.floor(((u0 + 1) * sx - 3) / TILE), b = Math.floor(((u1 + 1) * sx + 3) / TILE), y = Math.floor(((v0 + 1) * sy - 3) / TILE), e = Math.floor(((v1 + 1) * sy + 3) / TILE);
      if (a < 0) a = 0; if (y < 0) y = 0; if (b >= w_) b = w_ - 1; if (e >= h_) e = h_ - 1;
      for (; y <= e; y++) for (let i = y * w_ + a, n = y * w_ + b; i <= n; i++) if (code[i] >= c) return false;
      return true;
    }
  }
  /* scratch room for gather() */
  let gx = new Int8Array(4096), gz = new Int8Array(4096), gf = new Uint32Array(4096), gk = new Uint8Array(4096); const pq = new Float64Array(24), pc = new Float64Array(8), pi = new Uint8Array(24), po = new Uint8Array(24);
  const more = () => { [gx, gz, gf, gk] = [gx, gz, gf, gk].map((a) => { const b = new a.constructor(a.length * 2); b.set(a); return b; }); };
  /* how far the page has turned between two looks, in pixels */
  const off = (a, b) => Math.max(V.dist(a.F, b.F), V.dist(a.U, b.U)) * a.focal + Math.abs(a.focal / a.H - b.focal / b.H) * a.H + Math.abs(a.focal / a.W - b.focal / b.W) * a.W;

  const gl_done = (gl, p, ext) => gl.getProgramParameter(p.p, ext.COMPLETION_STATUS_KHR);

  class Engine {
    /* programs compile while the city is being built; `ready` says when */
    constructor(canvas, lazy = false) {
      const gl = this.gl = canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'high-performance' });
      if (!gl) throw new Error('no-webgl2');
      this.canvas = canvas;
      this.par = gl.getExtension('KHR_parallel_shader_compile');
      /* every corner of a face agrees, so take whichever costs the machine nothing (Metal and Direct3D prefer the first) */
      const pv = gl.getExtension('WEBGL_provoking_vertex'); if (pv) pv.provokingVertexWEBGL(pv.FIRST_VERTEX_CONVENTION_WEBGL);
      const s = UC.glsl, mk = (v, f, d) => G.program(gl, v, f, d, true);
      this.pr = {
        surf: mk(s.SURFACE_VS, s.SURFACE_FS), surfI: mk(s.SURFACE_VS, s.SURFACE_FS, ['INST']), shadow: mk(s.SHADOW_VS, s.SHADOW_FS),
        green: mk(s.GREEN_VS, s.GREEN_FS), line: mk(s.LINE_VS, s.LINE_FS), lineI: mk(s.LINE_VS, s.LINE_FS, ['INST']), people: mk(s.PEOPLE_VS, s.PEOPLE_FS),
        gobo: mk(s.GOBO_VS, s.GOBO_FS), tile: mk(s.FULL_VS, s.TILE_FS), shut: mk(s.FULL_VS, s.SHUT_FS), ao: mk(s.FULL_VS, s.AO_FS), mist: mk(s.FULL_VS, s.MIST_FS), page: mk(s.FULL_VS, s.PAGE_FS),
      };
      if (!lazy) { this.finish(); this.materials(); }
    }
    ready() { if (this.par) for (const k in this.pr) if (!gl_done(this.gl, this.pr[k], this.par)) return false; return true; }
    finish() { const gl = this.gl; for (const k in this.pr) { const p = this.pr[k]; G.check(gl, p); gl.useProgram(p.p); for (const n in p.u) if (n in UNIT) gl.uniform1i(p.u[n], UNIT[n]); p.k = Object.keys(p.u).filter((n) => !(n in UNIT)); } }
    materials() {
      const gl = this.gl, m = this.mat = UC.materials(gl);
      this.empty = gl.createVertexArray();
      const four = new Uint16Array(MANY * 6); for (let i = 0; i < MANY; i++) four.set([0, 1, 2, 0, 2, 3].map((k) => i * 4 + k), i * 6);
      this.fours = G.buffer(gl, four, gl.ELEMENT_ARRAY_BUFFER); this.list = { face: this.fresh(), line: this.fresh(), people: this.fresh(), green: this.fresh() };
      this.bind(6, m.paper); this.bind(11, m.strokes); this.bind(12, m.signs); this.bind(13, m.green); this.bind(14, m.cast);
      gl.activeTexture(gl.TEXTURE8); gl.bindTexture(gl.TEXTURE_3D, m.mist);
      const map = () => { const t = G.tex(gl, SH, SH, gl.DEPTH_COMPONENT24, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT, null, { linear: true, compare: true }); return { t, f: G.fbo(gl, [], t) }; };
      this.sh = [420, 1900].map((R, i) => { const s = { R, i, ...map(), at: null, m: null, late: false, l: this.fresh() }; this.bind(9 + i, s.t); return s; }); this.spare = map(); this.job = null;
      this.puff = new Float32Array(96); this.puffA = new Float32Array(24); this.models = []; this.stats = {}; this.beat = 0; this.veil = null; this.look = null;
      this.air = [1 / 430, 1 / 5200]; this.sun = V.norm([-0.62, 0.78, 0.34]); this.night = 0; this.haze = 1; this.wob = 1; this.guide = 0.5; this.margin = [0, 0, 0, 0]; this.rule = 1; this.lod = 1; /* above 1 leaves out more small things */
    }
    bind(u, t) { const gl = this.gl; gl.activeTexture(gl.TEXTURE0 + u); gl.bindTexture(gl.TEXTURE_2D, t); }

    /* --- the city --- */
    load({ table, rows, kinds }, period) {
      const gl = this.gl, t = this.city = gl.createTexture(); this.P = period; this.kinds = kinds;
      this.bind(17, t); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32UI, 2048, rows);
      for (let y = 0; y < rows; y += 128) gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, y, 2048, Math.min(128, rows - y), gl.RGBA_INTEGER, gl.UNSIGNED_INT, table, y * 8192);
      const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; /* the room one whole tile takes up */
      for (const k in kinds) { const q = kinds[k]; q.seen = new Uint8Array(q.n * 49); q.tick = 0; for (let i = 0; i < q.n; i = q.skip[i]) for (let a = 0; a < 3; a++) { lo[a] = Math.min(lo[a], q.box[i * 6 + a]); hi[a] = Math.max(hi[a], q.box[i * 6 + 3 + a]); } }
      this.all = [...lo, ...hi]; for (const s of this.sh) s.at = null;
    }

    /* the groups to draw: for each, which copy of the tile it is in and where in the table it starts */
    fresh() {
      const gl = this.gl, l = { n: 0, near: 0, b: [0, 0], at: -9, f: new Float32Array(0), vb: gl.createBuffer(), va: gl.createVertexArray() };
      gl.bindVertexArray(l.va); gl.bindBuffer(gl.ARRAY_BUFFER, l.vb); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 12, 0); gl.vertexAttribDivisor(0, 1); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.fours); gl.bindVertexArray(null); return l;
    }

    /* Walk the tree of one kind, once for every copy of the tile that shows, and
       list the groups worth drawing, nearest first (far: judged by where they end,
       which leaves the least painted over; asis: strokes, which lie over each other,
       keep one order for good). q: the eye, the planes that bound the
       view, and the smallest thing that counts one metre away. */
    gather(l, t, q) {
      const { box: B, big, skip, leaf, seen, first, each } = t, end = q.casts ? t.casts : t.n, { eye, least, veil, far, asis } = q, P = this.P, bx = Math.floor(eye.x / P), bz = Math.floor(eye.z / P), np = q.planes.length;
      const [F0, F1, F2] = q.ahead, f0 = F0 > 0 ? 0 : 3, f1 = F1 > 0 ? 1 : 4, f2 = F2 > 0 ? 2 : 5, tick = t.tick = (t.tick + (q.casts ? 0 : veil ? 1 : 8)) & 255; let n = 0;
      q.planes.forEach((p, i) => { for (let a = 0; a < 3; a++) { pq[i * 3 + a] = p[a]; pi[i * 3 + a] = p[a] > 0 ? a + 3 : a; po[i * 3 + a] = p[a] > 0 ? a : a + 3; } });
      for (let i = -3; i <= 3; i++) for (let j = -3; j <= 3; j++) {
        const ox = (bx + i) * P - eye.x, oz = (bz + j) * P - eye.z, oy = -eye.y, A = this.all; let out = false;
        for (let k = 0; k < np; k++) { const p = q.planes[k]; pc[k] = p[3] + p[0] * ox + p[1] * oy + p[2] * oz; if (pq[k * 3] * A[pi[k * 3]] + pq[k * 3 + 1] * A[pi[k * 3 + 1]] + pq[k * 3 + 2] * A[pi[k * 3 + 2]] + pc[k] < 0) out = true; } if (out) continue;
        const cw = F0 * ox + F1 * oy + F2 * oz, so = ((i + 3) * 7 + j + 3) * t.n, vx = veil ? eye.x - veil.eye.x + ox : 0, vy = veil ? oy + eye.y - veil.eye.y : 0, vz = veil ? eye.z - veil.eye.z + oz : 0; let inside = 0;
        walk: for (let a = 0; a < end;) {
          const b = a * 6, w = F0 * B[b + f0] + F1 * B[b + f1] + F2 * B[b + f2] + cw;
          if (w > 0 && big[a] < least * w) { a = skip[a]; continue; }
          if (a >= inside) { /* once a branch is wholly in view, so is everything on it */
            let all = true; for (let k = 0; k < np; k++) {
              const o = k * 3, p0 = pq[o], p1 = pq[o + 1], p2 = pq[o + 2], c = pc[k]; if (p0 * B[b + pi[o]] + p1 * B[b + pi[o + 1]] + p2 * B[b + pi[o + 2]] + c < 0) { a = skip[a]; continue walk; }
              if (all && p0 * B[b + po[o]] + p1 * B[b + po[o + 1]] + p2 * B[b + po[o + 2]] + c < 0) all = false;
            } if (all) inside = skip[a];
          }
          /* what could be seen a moment ago is taken on trust for a few frames */
          if (veil && w > 1) { const s = so + a, e = (seen[s] - tick) & 255; if (!seen[s] || e < 1 || e > 7) { if (veil.hides(B[b] + vx, B[b + 1] + vy, B[b + 2] + vz, B[b + 3] + vx, B[b + 4] + vy, B[b + 5] + vz)) { a = skip[a]; continue; } seen[s] = ((tick + 3 + (a & 3)) & 255) || 1; } }
          if (leaf[a] >= 0) { if (n === gk.length) more(); const s = asis ? 0 : far ? w + Math.abs(F0) * (B[b + 3] - B[b]) + Math.abs(F1) * (B[b + 4] - B[b + 1]) + Math.abs(F2) * (B[b + 5] - B[b + 2]) : w; gx[n] = i; gz[n] = j; gf[n] = first + leaf[a] * each; gk[n++] = s < 1 ? 0 : Math.min(255, Math.log2(s) * 19.7); }
          a++;
        }
      }
      const from = new Uint32Array(257); for (let i = 0; i < n; i++) from[gk[i] + 1]++; for (let i = 0; i < 256; i++) from[i + 1] += from[i];
      l.near = from[Math.min(256, q.close > 1 ? Math.floor(Math.log2(q.close) * 19.7) + 1 : 1)]; if (l.f.length < n * 3) l.f = new Float32Array(Math.ceil(n * 1.4) * 3); const f = l.f;
      for (let i = 0; i < n; i++) { const o = from[gk[i]]++ * 3; f[o] = gx[i]; f[o + 1] = gz[i]; f[o + 2] = gf[i]; }
      l.n = n; l.b = [bx, bz]; l.at = this.beat; l.blind = !veil; const gl = this.gl; gl.bindBuffer(gl.ARRAY_BUFFER, l.vb); gl.bufferData(gl.ARRAY_BUFFER, f, gl.DYNAMIC_DRAW, 0, n * 3); return l;
    }
    draw(p, l, eye, n = l.n, from = 0) {
      if (n <= 0) return; const gl = this.gl; gl.uniform3f(p.u.uOrg, l.b[0] * this.P - eye.x, -eye.y, l.b[1] * this.P - eye.z); gl.bindVertexArray(l.va);
      if (from || l.from) { gl.bindBuffer(gl.ARRAY_BUFFER, l.vb); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 12, from * 12); l.from = from; }
      gl.drawElementsInstanced(gl.TRIANGLES, MANY * 6, gl.UNSIGNED_SHORT, 0, n);
    }

    /* a moving thing: one mesh, many places */
    model(c, max) {
      const gl = this.gl, m = { max, count: 0, data: new Float32Array(max * 8), ni: c.ix.length, nl: c.nl * 6, r: Math.hypot(...[0, 1, 2].map((i) => Math.max(-c.lo[i], c.hi[i]))) };
      m.ib = G.buffer(gl, m.data.byteLength, gl.ARRAY_BUFFER, gl.DYNAMIC_DRAW);
      const attr = (loc, n, type, norm, st, off, div) => { gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, n, type, norm, st, off); if (div) gl.vertexAttribDivisor(loc, div); };
      const places = () => { gl.bindBuffer(gl.ARRAY_BUFFER, m.ib); attr(4, 4, gl.FLOAT, false, 32, 0, 1); attr(5, 4, gl.FLOAT, false, 32, 16, 1); };
      m.surf = gl.createVertexArray(); gl.bindVertexArray(m.surf); G.buffer(gl, c.vb);
      attr(0, 3, gl.FLOAT, false, 28, 0); attr(1, 2, gl.FLOAT, false, 28, 12); attr(2, 4, gl.BYTE, true, 28, 20); attr(3, 4, gl.UNSIGNED_BYTE, false, 28, 24); places(); G.buffer(gl, c.ix, gl.ELEMENT_ARRAY_BUFFER);
      const q = new ArrayBuffer(c.nl * 128), qf = new Float32Array(q), qu = new Uint32Array(q), su = new Uint32Array(c.lb.buffer), ix = new Uint32Array(c.nl * 6);
      for (let i = 0; i < c.nl; i++) { for (let k = 0; k < 4; k++) { const d = (i * 4 + k) * 8; for (let j = 0; j < 7; j++) qu[d + j] = su[i * 7 + j]; qf[d + 7] = k; } ix.set([0, 1, 2, 2, 1, 3].map((k) => i * 4 + k), i * 6); }
      m.line = gl.createVertexArray(); gl.bindVertexArray(m.line); G.buffer(gl, q);
      attr(0, 3, gl.FLOAT, false, 32, 0); attr(1, 3, gl.FLOAT, false, 32, 12); attr(2, 4, gl.UNSIGNED_BYTE, true, 32, 24); attr(3, 1, gl.FLOAT, false, 32, 28); places(); G.buffer(gl, ix, gl.ELEMENT_ARRAY_BUFFER);
      gl.bindVertexArray(null); this.models.push(m); return m;
    }

    /* birds are two pen strokes each, in a small table of their own that is rewritten every frame */
    birds(max) {
      const gl = this.gl, u = new Uint32Array(2048 * 4), f = new Float32Array(u.buffer), c = new Uint8Array(u.buffer), b = { n: 0, max, u, f, t: gl.createTexture(), l: this.fresh() };
      for (let i = 0; i < max; i++) c.set([230, (i * 53) % 255, encSize(3), L_POLY], i * 32 + 24);
      b.line = (i, x, y, z, X, Y, Z) => { if (i < max) { const o = i * 8; f[o] = x; f[o + 1] = y; f[o + 2] = z; f[o + 3] = X; f[o + 4] = Y; f[o + 5] = Z; } };
      this.bind(17, b.t); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32UI, 2048, 1); this.bind(17, this.city);
      const g = Math.ceil(max / MANY), a = new Float32Array(g * 3); for (let i = 0; i < g; i++) a[i * 3 + 2] = i * MANY * 2; gl.bindBuffer(gl.ARRAY_BUFFER, b.l.vb); gl.bufferData(gl.ARRAY_BUFFER, a, gl.STATIC_DRAW); this.bird = b;
    }

    /* light falling between towers nobody can see: broad bands that lie along
       the sun's bearing, so they land on walls as raking diagonals */
    setSun(az, el) {
      const gl = this.gl, n = 512, r = UC.rng(4242), k = n / this.P, was = this.sun;
      this.sun = V.norm([Math.sin(az) * Math.cos(el), Math.sin(el), Math.cos(az) * Math.cos(el)]);
      if (!this.gobo) {
        this.gobo = G.tex(gl, n, n, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, null, { linear: true, repeat: true }); this.bind(7, this.gobo);
        const b = this.bars = { f: new Float32Array(74 * 2 * 9 * 7), fb: G.fbo(gl, [this.gobo]), vb: gl.createBuffer(), va: gl.createVertexArray() }; gl.bindVertexArray(b.va); gl.bindBuffer(gl.ARRAY_BUFFER, b.vb);
        for (const [i, c, o] of [[0, 4, 0], [1, 3, 16]]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, c, gl.FLOAT, false, 28, o); gl.vertexAttribDivisor(i, 1); }
      }
      const { f, fb, vb, va } = this.bars, dir = Math.atan2(-this.sun[2], -this.sun[0]); let m = 0;
      for (let i = 0; i < 74; i++) {
        const px = r() * n, py = r() * n, L = r.range(240, 1150) * k, w = r.range(36, 150) * k, a = dir + (r() - 0.5) * 0.05, tone = r.chance(0.72) ? 0 : 90 / 255, c = Math.cos(a), s = Math.sin(a);
        for (let u = -1; u <= 1; u++) for (let v = -1; v <= 1; v++) {
          const x = px + u * n, y = py + v * n; f.set([x, y, c, s, L, w, tone], m); m += 7;
          if (i % 3 === 0) { f.set([x + c * L + s * w * 0.275, y + s * L - c * w * 0.275, c, s, L * 0.16, w * 0.45, tone], m); m += 7; }
        }
      }
      gl.bindVertexArray(va); gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, f, gl.STREAM_DRAW, 0, m); gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.viewport(0, 0, n, n); gl.clearColor(1, 1, 1, 1); gl.clear(gl.COLOR_BUFFER_BIT);
      gl.disable(gl.DEPTH_TEST); gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); gl.useProgram(this.pr.gobo.p); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, m / 7); gl.disable(gl.BLEND); gl.bindVertexArray(null);
      /* a sun that creeps can keep its old shadows until the new ones are ready */
      for (const s of this.sh) if (V.dot(was, this.sun) > 0.995) s.late = true; else s.at = null;
    }

    /* --- render targets --- */
    resize(w, h, px) {
      w = Math.max(2, Math.round(w)); h = Math.max(2, Math.round(h)); this.px = px;
      if (this.W === w && this.H === h) return;
      const gl = this.gl; this.W = w; this.H = h; this.canvas.width = w; this.canvas.height = h;
      if (this.t) { for (const k in this.t) gl.deleteTexture(this.t[k]); for (const k in this.f) gl.deleteFramebuffer(this.f[k]); }
      const rgba = (a, b, o) => G.tex(gl, a, b, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, null, o);
      this.aw = Math.ceil(w / 2); this.ah = Math.ceil(h / 2); this.mw = Math.ceil(w / (4 * Math.max(1, px * 0.75))); this.mh = Math.ceil(h / (4 * Math.max(1, px * 0.75)));
      const t = this.t = { depth: G.tex(gl, w, h, gl.DEPTH_COMPONENT24, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT, null), g0: rgba(w, h), g1: rgba(w, h), ao: rgba(this.aw, this.ah, { linear: true }), mist: rgba(this.mw, this.mh), ink: rgba(w, h), tile: rgba(this.tw = Math.ceil(w / TILE), this.th = Math.ceil(h / TILE)), shut: rgba(this.tw, this.th) };
      this.f = { g: G.fbo(gl, [t.g0, t.g1], t.depth), ao: G.fbo(gl, [t.ao]), mist: G.fbo(gl, [t.mist]), ink: G.fbo(gl, [t.ink]), tile: G.fbo(gl, [t.tile]), shut: G.fbo(gl, [t.shut]) };
      /* the crowd sorts itself out in a depth buffer of its own */
      if (!this.rb) this.rb = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, this.rb); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h);
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.f.ink); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, this.rb);
      [t.depth, t.g0, t.g1, t.ao, t.mist, t.ink].forEach((x, i) => this.bind(i, x)); this.bind(16, t.tile); this.bind(18, t.shut);
    }

    /* Ask how far away things are in every square of this frame. As with probe()
       nothing waits for the answer; it comes to veiled() a frame or two later. */
    ask(eye) {
      if (this.asked) return; const gl = this.gl, { tw: w, th: h } = this, b = G.buffer(gl, w * h * 4, gl.PIXEL_PACK_BUFFER, gl.STREAM_READ);
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.f.tile); gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, 0); gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      this.asked = { b, s: gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0), w, h, W: this.W, H: this.H, eye };
    }
    veiled(eye) {
      const gl = this.gl, q = this.asked;
      if (q && gl.clientWaitSync(q.s, 0, 0) !== gl.TIMEOUT_EXPIRED) {
        const a = new Uint8Array(q.w * q.h * 4); gl.bindBuffer(gl.PIXEL_PACK_BUFFER, q.b); gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, a); gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null); gl.deleteBuffer(q.b); gl.deleteSync(q.s);
        this.asked = null; this.veil = new Veil(a, q.w, q.h, q.W, q.H, q.eye);
      }
      return this.veil && !this.seeAll ? this.veil.from(eye) : null;
    }

    /* How far to the nearest thing inside a window of the page? The answer comes
       back a frame or two late, so nothing has to wait for it. */
    probe(u, v, r) {
      const gl = this.gl, w = clamp(Math.round(this.mw * r * 2), 2, 64), h = clamp(Math.round(this.mh * r * 2), 2, 64), P = this.pk || (this.pk = { b: null, a: new Uint8Array(64 * 64 * 4), n: 0, s: null, d: 1e4 });
      if (P.s) {
        if (gl.clientWaitSync(P.s, 0, 0) === gl.TIMEOUT_EXPIRED) return P.d;
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER, P.b); gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, P.a, 0, P.n * 4); gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null); gl.deleteBuffer(P.b); gl.deleteSync(P.s); P.s = null;
        const z = []; for (let i = 0; i < P.n; i++) z.push((P.a[i * 4 + 2] + P.a[i * 4 + 3] / 255) / 255); z.sort((a, b) => a - b); P.d = Math.pow(2, z[Math.floor(P.n * 0.03)] * 16);
      }
      const x = clamp(Math.round(u * this.mw - w / 2), 0, Math.max(0, this.mw - w)), y = clamp(Math.round(v * this.mh - h / 2), 0, Math.max(0, this.mh - h)); P.n = w * h;
      P.b = G.buffer(gl, P.n * 4, gl.PIXEL_PACK_BUFFER, gl.STREAM_READ); gl.bindFramebuffer(gl.FRAMEBUFFER, this.f.mist); gl.bindBuffer(gl.PIXEL_PACK_BUFFER, P.b); gl.readPixels(x, y, w, h, gl.RGBA, gl.UNSIGNED_BYTE, 0); gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      P.s = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0); gl.flush(); return P.d;
    }

    /* where the canyon runs to, in reference pixels, for the underdrawing */
    vanish(cam, shift, th, asp, turn) {
      const a = (this.heading ?? cam.yaw) - cam.yaw, x = -Math.sin(a), z = Math.cos(a); if (z < 0.12 || cam.roll) return [-1e4, 0];
      const f = z * Math.cos(turn), u = -z * Math.sin(turn); /* a level ray, seen in the camera's frame */
      return [(x / f / (th * asp) * 0.5 + 0.5) * this.W / this.px, ((u / f - shift) / th * 0.5 + 0.5) * this.H / this.px];
    }

    set(p, o) {
      const gl = this.gl; gl.useProgram(p.p);
      for (const k of p.k) {
        const u = p.u[k], v = o[k]; if (v === undefined) continue;
        if (typeof v === 'number') gl.uniform1f(u, v);
        else if (k === 'uPuff') gl.uniform4fv(u, v); else if (k === 'uPuffA') gl.uniform1fv(u, v);
        else if (v.length === 2) gl.uniform2fv(u, v); else if (v.length === 3) gl.uniform3fv(u, v); else if (v.length === 4) gl.uniform4fv(u, v); else gl.uniformMatrix4fv(u, false, v);
      }
      return p;
    }

    /* --- shadows ---
       Two maps, near and far, that follow the eye in steps. A new far map is drawn
       a slice at a time into a spare one, which takes its place when it is done. */
    get busy() { return !!this.job || this.sh.some((s) => s.late); }
    aim(s, cam, fwd) {
      const L = this.sun, X = V.norm(V.cross([0, 1, 0], L)), Y = V.cross(L, X), c = this.ahead(s, cam, fwd), st = 2 * s.R / SH, snap = (a) => Math.round(V.dot(a, c) / st) * st;
      const ctr = V.add(V.add(V.mul(X, snap(X)), V.mul(Y, snap(Y))), V.mul(L, V.dot(L, c))), Z = 2600, rel = V.sub(ctr, [cam.x, cam.y, cam.z]);
      const m = new Float32Array([X[0] / s.R, Y[0] / s.R, -L[0] / Z, 0, X[1] / s.R, Y[1] / s.R, -L[1] / Z, 0, X[2] / s.R, Y[2] / s.R, -L[2] / Z, 0, -V.dot(X, rel) / s.R, -V.dot(Y, rel) / s.R, V.dot(L, rel) / Z, 1]);
      const eye = { x: cam.x, y: cam.y, z: cam.z }, l = this.gather(s.l, this.kinds.face, { eye, planes: M.planes(m), ahead: [0, 0, 0], least: 0, casts: true }); s.late = false;
      return { s, m, c, eye, sun: L, l, done: 0 };
    }
    ahead(s, cam, fwd) { return [cam.x + fwd[0] * s.R * 0.62, cam.y + fwd[1] * s.R * 0.4, cam.z + fwd[2] * s.R * 0.62]; }
    cast(j, map, n) { /* the next n groups of a map */
      const gl = this.gl; gl.bindFramebuffer(gl.FRAMEBUFFER, map.f); gl.viewport(0, 0, SH, SH); gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.depthFunc(gl.LEQUAL); if (!j.done) gl.clear(gl.DEPTH_BUFFER_BIT);
      gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.6, 3); n = Math.min(n, j.l.n - j.done); this.draw(this.set(this.pr.shadow, { uVP: j.m, uSun: j.sun, uPeriod: this.P }), j.l, j.eye, n, j.done); gl.disable(gl.POLYGON_OFFSET_FILL); j.done += n; this.stats.cast += n * MANY * 2;
      if (j.done < j.l.n) return false; const s = j.s; s.m = j.m; s.c = j.c; s.at = [j.eye.x, j.eye.y, j.eye.z]; return true;
    }
    shadows(cam, fwd) {
      const [a, b] = this.sh, far = (s, k) => s.late || V.dist(this.ahead(s, cam, fwd), s.c) > s.R * k;
      if (!a.at || !b.at) { this.job = null; for (const s of this.sh) this.cast(this.aim(s, cam, fwd), s, 1e9); return; }
      if (far(a, 0.1)) { this.cast(this.aim(a, cam, fwd), a, 1e9); if (!b.late && !this.job) return; } /* one a frame is plenty */
      if (!this.job && far(b, 0.16)) this.job = this.aim(b, cam, fwd);
      if (this.job && this.cast(this.job, this.spare, SLICE)) { const { t, f } = b; b.t = this.spare.t; b.f = this.spare.f; this.spare = { t, f }; this.bind(10, b.t); this.job = null; }
    }

    /* leave out every moving thing that is off the page or behind something */
    show(m, q) {
      const d = m.data, v = q.veil; let n = 0;
      next: for (let i = 0; i < m.count; i++) {
        const o = i * 8, x = d[o], y = d[o + 1], z = d[o + 2], r = m.r * d[o + 3];
        for (const p of q.planes) if (p[0] * x + p[1] * y + p[2] * z + p[3] + r * Math.hypot(p[0], p[1], p[2]) < 0) continue next;
        if (v) { const a = x + q.eye.x - v.eye.x, b = y + q.eye.y - v.eye.y, c = z + q.eye.z - v.eye.z; if (v.hides(a - r, b - r, c - r, a + r, b + r, c + r)) continue; }
        if (n !== i) d.copyWithin(n * 8, o, o + 8); n++;
      }
      m.count = n; return n > 0;
    }

    frame(cam, o) {
      const gl = this.gl, { W, H, px } = this, asp = W / H;
      /* split the tilt between turning the head and shifting the lens */
      const turn = cam.pitch * 0.34, shift = Math.tan(cam.pitch - turn), th = Math.tan(cam.fov / 2);
      const cy = Math.cos(cam.yaw), sy = Math.sin(cam.yaw), cp = Math.cos(turn), sp = Math.sin(turn), cr = Math.cos(cam.roll || 0), sr = Math.sin(cam.roll || 0);
      const F = [sy * cp, sp, cy * cp]; let R = [-cy, 0, sy], U = V.cross(R, F);
      if (sr) { const a = V.add(V.mul(R, cr), V.mul(U, sr)), b = V.add(V.mul(U, cr), V.mul(R, -sr)); R = a; U = b; }
      const proj = M.lens(cam.fov, asp, NEAR, FAR, 0, shift), vp = M.mul(proj, M.view(R, U, V.mul(F, -1)));
      const pixA = 2 * th / (H / px), P = this.P, camP = [mod(cam.x, P), cam.y, mod(cam.z, P)];
      const boil = this.boil ? Math.floor(o.time * 7) % 5 : 0;
      const st = this.stats; st.cast = 0; this.beat++; this.shadows(cam, [sy, Math.sin(cam.pitch), cy]);
      const smAt = (s) => { const d = [cam.x - s.at[0], cam.y - s.at[1], cam.z - s.at[2]], m = s.m.slice(); for (let r = 0; r < 3; r++) m[12 + r] += m[r] * d[0] + m[4 + r] * d[1] + m[8 + r] * d[2]; return m; };
      const all = {
        uVP: vp, uRes: [W, H], uPx: px, uPixA: pixA, uNF: [NEAR, FAR], uTime: o.time, uBoil: boil, uDraw: o.draw ?? 9, uCam: camP, uSun: this.sun, uPeriod: P,
        uAir: [this.air[0], this.air[1], cam.y], uHaze: this.haze, uWob: this.wob, uNight: this.night, uGuide: this.guide, uDbg: o.debug || 0, uFrame: this.margin, uRule: this.rule, uLod: this.lod, uVan: this.vanish(cam, shift, th, asp, turn),
        uRF: V.add(F, V.mul(U, shift)), uRR: V.mul(R, th * asp), uRU: V.mul(U, th), uMRes: [this.mw, this.mh], uSM0: smAt(this.sh[0]), uSM1: smAt(this.sh[1]), uPuff: this.puff, uPuffA: this.puffA,
      };
      /* what is there to see? The lists last two frames, made in turn, unless the page moves fast */
      const last = this.look, eye = this.look = { x: cam.x, y: cam.y, z: cam.z, F, U, vp: Float64Array.from(vp), pixA, focal: H / 2 / th, H, W, lod: this.lod, step: 0, go: [0, 0, 0] }; if (last) { eye.go = [cam.x - last.x, cam.y - last.y, cam.z - last.z]; eye.step = Math.hypot(...eye.go); }
      const slow = last && last.H === H && last.lod === this.lod && eye.step < 0.5 && off(eye, last) < 10, row = (i, k, g = 1) => [0, 4, 8, 12].map((c) => vp[c + 3] * g + k * vp[c + i]);
      const q = { eye, ahead: [vp[3], vp[7], vp[11]], veil: this.veiled(eye), planes: [row(0, 1, 1.04), row(0, -1, 1.04), row(1, 1, 1.04), row(1, -1, 1.04), row(2, -1)] };
      const L = this.list, K = this.kinds, due = (l, turn) => !slow || this.beat - l.at > 1 || (l.blind && q.veil) || (this.beat & 1) === turn;
      if (due(L.face, 0)) this.gather(L.face, K.face, { ...q, least: 1.3 * this.lod * pixA, far: true });
      if (due(L.line, 1)) this.gather(L.line, K.line, { ...q, least: 4.99 * this.lod * pixA, asis: true });
      if (due(L.people, 1)) this.gather(L.people, K.people, { ...q, least: 2.19 * pixA, close: 0.25 / pixA });
      if (due(L.green, 0)) this.gather(L.green, K.green, { ...q, least: 2.99 * pixA });
      const mv = this.models.filter((m) => m.count && this.show(m, q));
      st.tris = L.face.n * MANY * 2 + mv.reduce((a, m) => a + m.count * m.ni / 3, 0); st.lines = L.line.n * MANY + mv.reduce((a, m) => a + m.count * m.nl / 6, 0); st.groups = L.face.n + L.line.n + L.people.n + L.green.n;

      /* surfaces */
      gl.disable(gl.BLEND); gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.depthFunc(gl.LEQUAL);
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.f.g); gl.viewport(0, 0, W, H); gl.clearColor(0.5, 0.5, 0, 0.5); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.clearBufferfv(gl.COLOR, 1, [0.5, 0.5, 0, 0]);
      let p = this.set(this.pr.surf, all); this.draw(p, L.face, eye);
      if (mv.length) {
        p = this.set(this.pr.surfI, all);
        for (const m of mv) { gl.bindBuffer(gl.ARRAY_BUFFER, m.ib); gl.bufferSubData(gl.ARRAY_BUFFER, 0, m.data, 0, m.count * 8); gl.bindVertexArray(m.surf); gl.drawElementsInstanced(gl.TRIANGLES, m.ni, gl.UNSIGNED_INT, 0, m.count); }
      }
      p = this.set(this.pr.green, all); this.draw(p, L.green, eye);

      /* occlusion, haze */
      gl.disable(gl.DEPTH_TEST); gl.bindVertexArray(this.empty);
      const full = (prog, f, w, h) => { gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.viewport(0, 0, w, h); if (f) gl.clear(gl.COLOR_BUFFER_BIT); this.set(prog, all); gl.drawArrays(gl.TRIANGLES, 0, 3); };
      full(this.pr.tile, this.f.tile, this.tw, this.th); if (!slow || this.beat & 1 || !this.veil) this.ask(eye); full(this.pr.shut, this.f.shut, this.tw, this.th);
      full(this.pr.ao, this.f.ao, this.aw, this.ah); full(this.pr.mist, this.f.mist, this.mw, this.mh);

      /* ink: strokes that cross get darker, never lighter; the crowd goes over them */
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.f.ink); gl.viewport(0, 0, W, H); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      p = this.set(this.pr.line, all); this.draw(p, L.line, eye);
      const bd = this.bird; if (bd && bd.n) {
        const k = Math.min(bd.n, bd.max), g = Math.ceil(k / MANY); for (let i = k; i < g * MANY; i++) bd.f.fill(0, i * 8, i * 8 + 6);
        this.bind(17, bd.t); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, g * MANY * 2, 1, gl.RGBA_INTEGER, gl.UNSIGNED_INT, bd.u); gl.uniform3f(p.u.uOrg, 0, 0, 0); gl.bindVertexArray(bd.l.va); gl.drawElementsInstanced(gl.TRIANGLES, MANY * 6, gl.UNSIGNED_SHORT, 0, g); this.bind(17, this.city);
      }
      if (mv.length) { this.set(this.pr.lineI, all); for (const m of mv) { gl.bindVertexArray(m.line); gl.drawElementsInstanced(gl.TRIANGLES, m.nl, gl.UNSIGNED_INT, 0, m.count); } }
      p = this.set(this.pr.people, all); gl.uniform1f(p.u.uShade, 1); this.draw(p, L.people, eye, L.people.near);
      gl.uniform1f(p.u.uShade, 0); gl.enable(gl.DEPTH_TEST); this.draw(p, L.people, eye); gl.invalidateFramebuffer(gl.FRAMEBUFFER, [gl.DEPTH_ATTACHMENT]);
      gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST);

      /* the page */
      gl.bindVertexArray(this.empty); full(this.pr.page, null, W, H);
    }
  }
  UC.Engine = Engine;
}
