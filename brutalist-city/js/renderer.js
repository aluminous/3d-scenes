// The frame: shadows, geometry buffer, occlusion, clouds, lighting, fog, lamps, temporal
// resolve, weather particles, bloom, exposure, print. Plain WebGL2, camera at the origin.
import * as G from './shaders.js';
import * as K from './bake.js';
import { G_VS, G_FS, DEPTH_VS, DEPTH_FS } from './materials.js';
import { P_VS, P_FS, PD_VS, PD_FS, PG_VS } from './propshade.js';
import { F_VS, F_FS, FD_VS, FD_FS } from './folkshade.js';
import { bakeClips } from './gait.js';
import { FOLK } from './people.js';
import { buildProps, INFO } from './props.js';
import { STRIDE } from './builder.js';

export const NEAR = .35, FARZ = 6500;
// surfaces are textured in world space, wrapped where every ground pattern comes round
const MOVE = 22; // numbers to each thing that moves, see life.js
const WRAP = 3072, wrap = z => z - Math.floor(z / WRAP) * WRAP;
const mul = (a, b) => { const o = new Float64Array(16); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) o[c * 4 + r] = a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3]; return o; };
function inv(m) {
  const a = Array.from(m), o = Array.from({ length: 16 }, (_, i) => (i % 5 ? 0 : 1)), at = (M, r, c) => M[c * 4 + r];
  for (let c = 0; c < 4; c++) { let p = c; for (let r = c; r < 4; r++) if (Math.abs(at(a, r, c)) > Math.abs(at(a, p, c))) p = r; for (let k = 0; k < 4; k++) { [a[k * 4 + c], a[k * 4 + p]] = [a[k * 4 + p], a[k * 4 + c]]; [o[k * 4 + c], o[k * 4 + p]] = [o[k * 4 + p], o[k * 4 + c]]; } const d = at(a, c, c); for (let k = 0; k < 4; k++) { a[k * 4 + c] /= d; o[k * 4 + c] /= d; } for (let r = 0; r < 4; r++) if (r !== c) { const f = at(a, r, c); for (let k = 0; k < 4; k++) { a[k * 4 + r] -= f * a[k * 4 + c]; o[k * 4 + r] -= f * o[k * 4 + c]; } } }
  return o;
}
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const norm = a => { const l = Math.hypot(...a); return a.map(v => v / l); };
// blue noise by void and cluster: every cell ranked so that close ranks are never close together
function blue(n, seed) {
  const N = n * n, E = new Float32Array(N), on = new Uint8Array(N), rank = new Uint16Array(N), K = []; let s = seed;
  for (let y = -6; y < 7; y++) for (let x = -6; x < 7; x++) K.push([x, y, Math.exp(-(x * x + y * y) / 5.8)]);
  const put = (i, v) => { const x = i % n, y = i / n | 0; on[i] = v > 0 ? 1 : 0; for (const [a, b, k] of K) E[(y + b + n) % n * n + (x + a + n) % n] += v * k; };
  const pick = (v, g) => { let b = -1, e = Infinity; for (let i = 0; i < N; i++) if (on[i] === v && E[i] * g < e) { e = E[i] * g; b = i; } return b; };
  let c = 0; while (c < N / 10) { s = Math.imul(s, 1664525) + 1013904223 >>> 0; const i = (s >>> 12) % N; if (!on[i]) { put(i, 1); c++; } }
  for (let k = 0; k < N; k++) { const a = pick(1, -1); put(a, -1); const b = pick(0, 1); put(b, 1); if (a === b) break; }
  const on0 = on.slice(), E0 = E.slice(); for (let r = c - 1; r >= 0; r--) { const a = pick(1, -1); put(a, -1); rank[a] = r; }
  on.set(on0); E.set(E0); for (let r = c; r < N; r++) { const b = pick(0, 1); put(b, 1); rank[b] = r; }
  return Uint8Array.from(rank, v => v * 256 / N);
}
const halton = (i, b) => { let f = 1, r = 0; while (i > 0) { f /= b; r += f * (i % b); i = Math.floor(i / b); } return r; };

export class Renderer {
  constructor(canvas, q) {
    const gl = this.gl = canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'high-performance', preserveDrawingBuffer: !!q.preserve });
    if (!gl) throw new Error('webgl2');
    if (!gl.getExtension('EXT_color_buffer_float') && !gl.getExtension('EXT_color_buffer_half_float')) throw new Error('float targets');
    gl.getExtension('OES_texture_float_linear'); this.aniso = gl.getExtension('EXT_texture_filter_anisotropic');
    this.canvas = canvas; this.q = q; this.frame = 0; this.meshes = new Map(); this.casc = [22, 72, 235, 640].map(r => ({ r, age: 1e9 }));
    this.vao0 = gl.createVertexArray(); this.progs = {}; this.reset = 1; this.topC = null;
    gl.disable(gl.DITHER);
    const n = 120000, ix = new Uint32Array(n * 6); for (let i = 0; i < n; i++) { const o = i * 4; ix.set([o, o + 1, o + 2, o, o + 2, o + 3], i * 6); }
    this.ibo = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.ibo); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, ix, gl.STATIC_DRAW);
    this.lampBuf = gl.createBuffer(); this.lampVAO = gl.createVertexArray(); gl.bindVertexArray(this.lampVAO); gl.bindBuffer(gl.ARRAY_BUFFER, this.lampBuf); gl.bufferData(gl.ARRAY_BUFFER, 400 * 32, gl.DYNAMIC_DRAW);
    for (let i = 0; i < 2; i++) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 4, gl.FLOAT, false, 32, i * 16); gl.vertexAttribDivisor(i, 1); } gl.bindVertexArray(null);
    this.lampData = new Float32Array(400 * 8);
  }
  // compile everything up front, yielding so the page can show progress
  async init(step) {
    const g = G, sh = this.q.shadow, F = K.FSQ;
    const list = { plank: [F, K.BAKE_PLANK], cast: [F, K.BAKE_CAST], grunge: [F, K.BAKE_GRUNGE], stone: [F, K.BAKE_STONE], turf: [F, K.BAKE_TURF], tar: [F, K.BAKE_TAR], slope: [F, K.SLOPE], leaf: [F, K.BAKE_LEAF], prop: [P_VS, P_FS], pdepth: [PD_VS, PD_FS], folk: [F_VS, F_FS], fdepth: [FD_VS, FD_FS], pane: [PG_VS, g.GLASS_FS(sh * 2)], cloudn: [F, K.BAKE_CLOUD], geo: [G_VS, G_FS], depth: [DEPTH_VS, DEPTH_FS], sky: [F, g.SKY_FS], pano: [F, g.PANO_FS], irr: [F, g.IRR_FS], ao: [F, g.AO_FS], aob: [F, g.AOB_FS], cloud: [F, g.CLOUD_FS], light: [F, g.LIGHT_FS(sh * 2)], fog: [F, g.FOG_FS(sh * 2)], comp: [F, g.COMP_FS], lamp: [g.LAMP_VS, g.LAMP_FS], taa: [F, g.TAA_FS], rain: [g.RAIN_VS, g.RAIN_FS], bird: [g.BIRD_VS, g.BIRD_FS], down: [F, g.DOWN_FS], up: [F, g.UP_FS], expo: [F, g.EXPO_FS], final: [F, g.FINAL_FS] };
    const gl = this.gl, names = Object.keys(list), S = {};
    for (const n of names) { const p = gl.createProgram(); const s = list[n].map((src, i) => { const s = gl.createShader(i ? gl.FRAGMENT_SHADER : gl.VERTEX_SHADER); gl.shaderSource(s, src); gl.compileShader(s); gl.attachShader(p, s); return s; }); gl.linkProgram(p); S[n] = [p, s]; }
    const ext = gl.getExtension('KHR_parallel_shader_compile');
    for (let k = 0; k < names.length; k++) {
      const [p, s] = S[names[k]];
      if (ext) while (!gl.getProgramParameter(p, ext.COMPLETION_STATUS_KHR)) await new Promise(r => setTimeout(r, 15));
      if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(names[k] + ': ' + (gl.getShaderInfoLog(s[0]) || '') + (gl.getShaderInfoLog(s[1]) || '') + (gl.getProgramInfoLog(p) || ''));
      const u = {}; for (let i = 0, n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i < n; i++) { const a = gl.getActiveUniform(p, i), nm = a.name.replace('[0]', ''); u[nm] = { l: gl.getUniformLocation(p, a.name), t: a.type, n: a.size }; }
      this.progs[names[k]] = { p, u }; step((k + 1) / names.length); await new Promise(r => setTimeout(r));
    }
    this.bake(); this.fixed(); this.things();
  }
  tex(w, h, fi, o = {}) {
    const gl = this.gl, t = gl.createTexture(), [i, f, ty] = { rgba8: [gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE], hdr: [gl.RGBA16F, gl.RGBA, gl.HALF_FLOAT], vel: [gl.RG16F, gl.RG, gl.HALF_FLOAT], depth: [gl.DEPTH_COMPONENT24, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT] }[fi];
    gl.bindTexture(gl.TEXTURE_2D, t); const lv = o.mips ? Math.floor(Math.log2(Math.max(w, h))) + 1 : 1; gl.texStorage2D(gl.TEXTURE_2D, lv, i, w, h);
    const fl = o.near || fi === 'depth' && !o.cmp ? gl.NEAREST : gl.LINEAR; gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, fl); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, o.mips ? gl.LINEAR_MIPMAP_LINEAR : fl);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, o.rep || o.repX ? gl.REPEAT : gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, o.rep ? gl.REPEAT : gl.CLAMP_TO_EDGE);
    if (o.cmp) { gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL); }
    if (o.aniso && this.aniso) gl.texParameterf(gl.TEXTURE_2D, this.aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(o.aniso, gl.getParameter(this.aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT)));
    return { t, w, h, mips: !!o.mips };
  }
  fbo(cols, dep) {
    const gl = this.gl, f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f);
    cols.forEach((c, i) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, c.t, 0)); if (dep) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, dep.t, 0);
    if (cols.length) gl.drawBuffers(cols.map((_, i) => gl.COLOR_ATTACHMENT0 + i)); else { gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE); }
    const s = gl.checkFramebufferStatus(gl.FRAMEBUFFER); if (s !== gl.FRAMEBUFFER_COMPLETE) throw new Error('framebuffer ' + s);
    const a = cols[0] || dep; return { f, w: a.w, h: a.h, t: cols[0], cols, dep };
  }
  rt(w, h, fi, o) { return this.fbo([this.tex(Math.max(1, w | 0), Math.max(1, h | 0), fi, o)]); }
  free(r) { if (!r) return; for (const c of r.cols) this.gl.deleteTexture(c.t); if (r.dep) this.gl.deleteTexture(r.dep.t); this.gl.deleteFramebuffer(r.f); }
  use(n, u) { const p = this.progs[n]; this.cur = p; this.unit = 0; this.gl.useProgram(p.p); if (u) this.set(u); return p; }
  set(u) {
    const gl = this.gl, U = this.cur.u;
    for (const k in u) {
      const a = U[k]; if (!a) continue; const v = u[k];
      switch (a.t) {
        case gl.SAMPLER_2D_ARRAY: gl.activeTexture(gl.TEXTURE0 + this.unit); gl.bindTexture(gl.TEXTURE_2D_ARRAY, v.t); gl.uniform1i(a.l, this.unit++); break;
        case gl.SAMPLER_2D: case gl.SAMPLER_2D_SHADOW: gl.activeTexture(gl.TEXTURE0 + this.unit); gl.bindTexture(gl.TEXTURE_2D, (v.t && v.t.t) || v.t); gl.uniform1i(a.l, this.unit++); break;
        case gl.FLOAT: gl.uniform1f(a.l, v); break; case gl.INT: gl.uniform1i(a.l, v); break;
        case gl.FLOAT_VEC2: gl.uniform2f(a.l, v[0], v[1]); break; case gl.FLOAT_VEC3: gl.uniform3f(a.l, v[0], v[1], v[2]); break; case gl.FLOAT_VEC4: gl.uniform4f(a.l, v[0], v[1], v[2], v[3]); break;
        case gl.FLOAT_MAT4: gl.uniformMatrix4fv(a.l, false, v instanceof Float32Array ? v : new Float32Array(v)); break;
      }
    }
  }
  to(r) { const gl = this.gl; gl.bindFramebuffer(gl.FRAMEBUFFER, r ? r.f : null); gl.viewport(0, 0, r ? r.w : this.canvas.width, r ? r.h : this.canvas.height); }
  fsq() { this.gl.bindVertexArray(this.vao0); this.gl.drawArrays(this.gl.TRIANGLES, 0, 3); }
  pass(n, r, u) { this.to(r); this.use(n, u); this.fsq(); }
  mip(t) { const gl = this.gl; gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, t.t); gl.generateMipmap(gl.TEXTURE_2D); }

  bake() {
    const gl = this.gl, max = this.aniso ? gl.getParameter(this.aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT) : 1; gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE); gl.disable(gl.BLEND);
    const flat = (n, s) => { const r = this.rt(s, s, 'rgba8', { mips: 1, rep: 1, aniso: 12 }); this.pass(n, r, {}); this.mip(r.t); gl.deleteFramebuffer(r.f); return r.t; };
    // relief is painted as a height first, then turned into slopes. m = size in metres, R = steepest slope kept
    const relief = (n, s, m, R) => { const h = this.rt(s, s, 'hdr', { near: 1 }), r = this.rt(s, s, 'rgba8', { mips: 1, rep: 1, aniso: 12 }); this.pass(n, h, {}); this.pass('slope', r, { uT: { t: h.t }, uM: [m, m], uR: R, uClampX: 0 }); this.mip(r.t); this.free(h); gl.deleteFramebuffer(r.f); return r.t; };
    this.T = { cast: relief('cast', 1024, 3, .55), stone: relief('stone', 1024, 1.5, 1.4), turf: relief('turf', 1024, 1.5, 1.4), tar: relief('tar', 1024, 1.2, 1.1), grunge: flat('grunge', 1024), cloudn: flat('cloudn', 512) };
    { // sixteen planks, one per layer so that they never bleed into each other
      const w = 128, h = 1024, n = 16, t = gl.createTexture(), A = gl.TEXTURE_2D_ARRAY, s = this.rt(w, h, 'hdr', { near: 1 }), f = gl.createFramebuffer(); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(A, t); gl.texStorage3D(A, 11, gl.RGBA8, w, h, n);
      gl.texParameteri(A, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(A, gl.TEXTURE_MAG_FILTER, gl.LINEAR); gl.texParameteri(A, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(A, gl.TEXTURE_WRAP_T, gl.REPEAT); if (this.aniso) gl.texParameterf(A, this.aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(12, max));
      for (let i = 0; i < n; i++) { this.pass('plank', s, { uL: i }); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t, 0, i); gl.viewport(0, 0, w, h); this.use('slope', { uT: { t: s.t }, uM: [.14, 3], uR: .6, uClampX: 1 }); this.fsq(); }
      gl.bindTexture(A, t); gl.generateMipmap(A); this.free(s); gl.deleteFramebuffer(f); this.T.plank = t;
    }
    { // foliage
      const n = 512, t = gl.createTexture(), A = gl.TEXTURE_2D_ARRAY, f = gl.createFramebuffer(); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(A, t); gl.texStorage3D(A, 10, gl.RGBA8, n, n, K.LEAF_LAYERS);
      gl.texParameteri(A, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(A, k, gl.CLAMP_TO_EDGE); if (this.aniso) gl.texParameterf(A, this.aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(4, max));
      for (let i = 0; i < K.LEAF_LAYERS; i++) { gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t, 0, i); gl.viewport(0, 0, n, n); this.use('leaf', { uL: i }); this.fsq(); }
      gl.bindTexture(A, t); gl.generateMipmap(A); gl.deleteFramebuffer(f); this.T.leaf = t;
    }
    { // plain random numbers: the source of everything larger than half a metre
      const n = 512, a = new Uint8Array(n * n * 4); let s = 0x9e3779b9; for (let i = 0; i < a.length; i++) { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; a[i] = s >>> 11; }
      const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, n, n); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, n, n, gl.RGBA, gl.UNSIGNED_BYTE, a); for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.REPEAT]]) gl.texParameteri(gl.TEXTURE_2D, k, v); this.T.wn = { t };
    }
    { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.R8, 64, 64); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 64, 64, gl.RED, gl.UNSIGNED_BYTE, blue(64, 7)); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST); this.T.bn = { t }; }
    // stencil digits for block numbers
    const c = document.createElement('canvas'); c.width = 1280; c.height = 256; const x = c.getContext('2d'); x.fillStyle = '#000'; x.fillRect(0, 0, 1280, 256); x.fillStyle = '#fff'; x.font = '900 250px "Arial Black", "Helvetica Neue", Arial, sans-serif'; x.textAlign = 'center'; x.textBaseline = 'middle';
    for (let i = 0; i < 10; i++) { x.save(); x.beginPath(); x.rect(i * 128, 0, 128, 256); x.clip(); x.translate(i * 128 + 64, 138); x.scale(.68, 1); x.fillText(i, 0, 0); x.restore(); } x.fillStyle = '#000'; for (let i = 0; i < 10; i++) x.fillRect(i * 128 + 58, 0, 10, 256);
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, c); gl.generateMipmap(gl.TEXTURE_2D); this.T.digits = { t };
    this.T.words = { t: this.words() }; this.T.glyph = { t: this.glyphs() };
  }
  // letters and figures for number plates, buses and taxis, all in one row
  glyphs() {
    const gl = this.gl, S = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789', c = document.createElement('canvas'); c.width = 37 * 48; c.height = 72; const x = c.getContext('2d'); x.fillStyle = '#000'; x.fillRect(0, 0, c.width, 72); x.fillStyle = '#fff'; x.font = '700 78px "Arial Narrow", "Helvetica Neue", Arial, sans-serif'; x.textAlign = 'center'; x.textBaseline = 'middle';
    [...S].forEach((s, i) => { const m = Math.min(1, 36 / x.measureText(s).width); x.save(); x.translate(i * 48 + 24, 39); x.scale(m, 1); x.fillText(s, 0, 0); x.restore(); }); const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, c); gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE); return t;
  }
  // shop signs, two to a row
  words() {
    const gl = this.gl, W = ['CAFÉ', 'BOOKSHOP', 'BAKERY', 'RECORDS', 'FLOWERS', 'CINEMA', 'LIBRARY', 'GALLERY', 'PHARMACY', 'TAILOR', 'CYCLES', 'GROCER', 'THEATRE', 'POTTERY', 'PRINT ROOM', 'ICE CREAM', 'HARDWARE', 'BARBER', 'TEA ROOM', 'STUDIO', 'WORKSHOP', 'MARKET', 'NEWSAGENT', 'SWIMMING BATH', 'CERAMICS', 'FURNITURE', 'CHEESE', 'WINE BAR', 'OPTICIAN', 'STATIONER', 'MUSIC SCHOOL', 'DANCE HALL'];
    const c = document.createElement('canvas'); c.width = c.height = 1024; const x = c.getContext('2d'); x.fillStyle = '#000'; x.fillRect(0, 0, 1024, 1024); x.fillStyle = '#fff'; x.textBaseline = 'middle'; x.textAlign = 'center';
    W.forEach((w, i) => { x.font = (i % 3 === 2 ? '600' : '800') + ' 47px "Helvetica Neue", Arial, sans-serif'; if ('letterSpacing' in x) x.letterSpacing = (i % 3 === 1 ? 9 : 3) + 'px'; const m = Math.min(1, 440 / x.measureText(w).width); x.save(); x.translate((i % 2) * 512 + 256, (i >> 1) * 64 + 34); x.scale(m, m); x.fillText(w, 0, 0); x.restore(); });
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, c); gl.generateMipmap(gl.TEXTURE_2D); if (this.aniso) gl.texParameterf(gl.TEXTURE_2D, this.aniso.TEXTURE_MAX_ANISOTROPY_EXT, 4); return t;
  }

  // ---------------------------------------------------------------- things in numbers, see props.js
  // An instance is twenty numbers, five to a line in the shaders: place and yaw; size, seed, height, turn of the
  // wheels or part of a stride; light from sky and lamps, share shown, pitch; what has moved since the last frame; four more by kind
  level(vb, at, ib, first, n, clear = 0) {
    const gl = this.gl, v = gl.createVertexArray(); gl.bindVertexArray(v); gl.bindBuffer(gl.ARRAY_BUFFER, vb); this.layout(at); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bindBuffer(gl.ARRAY_BUFFER, this.pib);
    for (let a = 5; a < 10; a++) { gl.enableVertexAttribArray(a); gl.vertexAttribDivisor(a, 1); } gl.bindVertexArray(null); return { v, n, first, clear, a: new Float32Array(20 * 16), c: 0 };
  }
  things() {
    const gl = this.gl, all = buildProps(); let n = 0, o = 0; for (const k of all) for (const l of k) n += l.n; const data = new Uint8Array(n * STRIDE);
    this.pvb = gl.createBuffer(); this.pib = gl.createBuffer(); this.I = new Float32Array(20); this.pd = new Float32Array(20 * 4096); this.folk = [];
    this.kinds = all.map((lods, i) => ({ ...INFO[i], r: lods[0].r, lods: lods.map(l => { data.set(new Uint8Array(l.verts), o); const v = this.level(this.pvb, o, this.ibo, 0, l.clear / 4 * 6, (l.n - l.clear) / 4 * 6); o += l.n * STRIDE; return v; }) }));
    gl.bindBuffer(gl.ARRAY_BUFFER, this.pvb); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    const c = bakeClips(), t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, c.w, c.h); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, c.w, c.h, gl.RGBA, gl.FLOAT, c.data);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v); this.T.pose = { t };
  }
  // people, once the worker has made them: figures first, then the things they carry
  people(d) {
    const gl = this.gl, vb = gl.createBuffer(), ib = gl.createBuffer(); let nv = 0, ni = 0; for (const k of d) for (const l of k) { nv += l.n; ni += l.index.length; } const V = new Uint8Array(nv * STRIDE), X = new Uint32Array(ni); let o = 0, q = 0;
    this.folk = d.map((lods, i) => ({ ...FOLK[i], r: 1.35, lods: lods.map(l => { V.set(new Uint8Array(l.verts), o); X.set(l.index, q); const v = this.level(vb, o, ib, q * 4, l.index.length); o += l.n * STRIDE; q += l.index.length; return v; }) }));
    gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, V, gl.STATIC_DRAW); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, X, gl.STATIC_DRAW);
  }
  put(l, show) { const i = l.c++ * 20; if (i + 20 > l.a.length) { const a = new Float32Array(l.a.length * 2); a.set(l.a); l.a = a; } l.a.set(this.I, i); l.a[i + 10] = show; }
  // choose a level of detail by distance. Near the change both are drawn, sharing out the pixels between them
  choose(K, d, bias, show) {
    const n = K.lods.length, D = d * this.far; let j = 0; while (j < n && D > K.reach[j]) j++; if (j === n) return;
    if (bias >= 0) { this.put(K.lods[Math.min(n - 1, Math.max(j, bias))], 1); return; }
    const f = (D / K.reach[j] - .9) * 10; let s = show; if (f > 0) { s = Math.min(s, 1 - f); if (j < n - 1 && show >= 1) this.put(K.lods[j + 1], -Math.max(s, .001)); }
    if (s > .004) this.put(K.lods[j], s);
  }
  // somebody and what they have with them
  figure(who, items, d, bias, show) { const F = this.folk; if (!F.length) return; this.choose(F[who], d, bias, show); const away = items % 1; for (let k = 12, n = items | 0; n; n >>= 1, k++) if (n & 1) this.choose(F[k], d, bias, k === 16 ? show * (1 - away) : show); } // items is a set of bits, and its fraction how far the umbrella has been put away
  thing(p, q, x, y, z) { const I = this.I; I.fill(0); I[0] = x; I[1] = y; I[2] = z; I[3] = p[q + 4]; I[4] = p[q + 5]; I[5] = p[q + 6]; I[6] = p[q + 7]; I[8] = p[q + 8]; I[9] = p[q + 9]; I[19] = 32; }
  someone(p, q, x, y, z) { const I = this.I; I.fill(0); I[0] = x; I[1] = y; I[2] = z; I[3] = p[q + 6]; I[4] = p[q + 7]; I[5] = p[q + 8]; I[6] = .96 + .07 * (p[q + 8] * 313 % 1); I[8] = p[q + 10]; I[9] = p[q + 11]; I[17] = p[q + 2]; I[18] = 1; I[19] = p[q + 9]; }
  // panes: a list that takes note of whatever has clear glass, for later
  flush(kinds, panes) {
    const gl = this.gl; let n = 0; for (const k of kinds) for (const l of k.lods) n += l.c; if (!n) return 0; if (this.pd.length < n * 20) this.pd = new Float32Array(n * 40);
    let o = 0; for (const k of kinds) for (const l of k.lods) if (l.c) { this.pd.set(l.a.subarray(0, l.c * 20), o * 20); if (panes && l.clear) panes.push([l, l.a.slice(0, l.c * 20), l.c]); l.o = o; o += l.c; }
    gl.bindBuffer(gl.ARRAY_BUFFER, this.pib); gl.bufferData(gl.ARRAY_BUFFER, this.pd, gl.STREAM_DRAW, 0, n * 20); let tri = 0;
    for (const k of kinds) for (const l of k.lods) if (l.c) { gl.bindVertexArray(l.v); for (let a = 0; a < 5; a++) gl.vertexAttribPointer(5 + a, 4, gl.FLOAT, false, 80, l.o * 80 + a * 16); gl.drawElementsInstanced(gl.TRIANGLES, l.n, gl.UNSIGNED_INT, l.first, l.c); tri += l.n / 3 * l.c; l.c = 0; }
    return tri;
  }
  glass(panes, u) {
    const gl = this.gl; let n = 0; for (const p of panes) { p.push(n); n += p[2]; } if (!n) return; if (this.pd.length < n * 20) this.pd = new Float32Array(n * 40); for (const [, a, , o] of panes) this.pd.set(a, o * 20);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.pib); gl.bufferData(gl.ARRAY_BUFFER, this.pd, gl.STREAM_DRAW, 0, n * 20); this.to(this.gc); gl.enable(gl.DEPTH_TEST); gl.depthMask(false); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); this.use('pane', u);
    for (const [l, , c, o] of panes) { gl.bindVertexArray(l.v); for (let a = 0; a < 5; a++) gl.vertexAttribPointer(5 + a, 4, gl.FLOAT, false, 80, o * 80 + a * 16); gl.drawElementsInstanced(gl.TRIANGLES, l.clear, gl.UNSIGNED_INT, l.first + l.n * 4, c); }
    gl.disable(gl.BLEND); gl.depthMask(true); gl.disable(gl.DEPTH_TEST);
  }
  fixed() {
    const s = this.q.shadow; this.shadow = this.fbo([], this.tex(s * 2, s * 2, 'depth', { cmp: 1 })); this.top = this.fbo([], this.tex(1024, 1024, 'depth'));
    this.sky = this.rt(256, 96, 'hdr', { repX: 1 }); this.pano = this.rt(256, 128, 'hdr', { mips: 1, repX: 1 }); this.irr = this.rt(32, 16, 'hdr', { repX: 1 });
    this.ex = [0, 1].map(() => { const r = this.rt(1, 1, 'hdr', { near: 1 }); this.gl.clearColor(0, 0, 0, 1); this.gl.clear(this.gl.COLOR_BUFFER_BIT); return r; });
  }
  resize(w, h) {
    const gl = this.gl; w = Math.max(16, w & ~1); h = Math.max(16, h & ~1); if (this.w === w && this.h === h) return; this.w = w; this.h = h;
    for (const r of this.dyn || []) this.free(r);
    const H = [w >> 1, h >> 1], D = this.dyn = [];
    const add = r => (D.push(r), r);
    this.g = add(this.fbo([this.tex(w, h, 'rgba8', { near: 1 }), this.tex(w, h, 'hdr', { near: 1 }), this.tex(w, h, 'hdr', { near: 1 }), this.tex(w, h, 'vel', { near: 1 })], this.tex(w, h, 'depth')));
    this.ao1 = add(this.rt(...H, 'hdr', { near: 1 })); this.ao2 = add(this.rt(...H, 'hdr')); this.cl = add(this.rt(...H, 'hdr')); this.fg = add(this.rt(...H, 'hdr', { near: 1 }));
    this.c1 = add(this.rt(w, h, 'hdr', { near: 1 })); this.c2 = add(this.rt(w, h, 'hdr', { near: 1 })); if (this.gc) gl.deleteFramebuffer(this.gc.f); this.gc = this.fbo([this.c2.t], this.g.dep); this.hist = [add(this.rt(w, h, 'hdr')), add(this.rt(w, h, 'hdr'))]; this.pr = add(this.rt(w, h, 'hdr'));
    this.bl = []; let a = H[0], b = H[1]; for (let i = 0; i < 6 && b > 6; i++) { this.bl.push(add(this.rt(a, b, 'hdr'))); a >>= 1; b >>= 1; }
    this.reset = 1;
  }

  // ---------------------------------------------------------------- meshes
  layout(o) {
    const gl = this.gl; for (const [i, n, t, norm, at] of [[0, 3, gl.FLOAT, false, 0], [1, 4, gl.BYTE, true, 12], [2, 4, gl.FLOAT, false, 16], [3, 4, gl.UNSIGNED_BYTE, false, 32], [4, 4, gl.UNSIGNED_BYTE, false, 36]]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, t, norm, STRIDE, o + at); }
  }
  add(key, z0, r) {
    const gl = this.gl, v = gl.createVertexArray(), b = gl.createBuffer(); gl.bindVertexArray(v); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, r.verts, gl.STATIC_DRAW); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.ibo);
    this.layout(0); gl.bindVertexArray(null);
    this.meshes.set(key, { v, b, n: (r.n / 4) * 6, solid: (r.solid / 4) * 6, z0, min: r.min, max: r.max, lights: r.lights, props: r.props, folk: r.folk, ways: r.ways, far: key[0] === 'f', fade: 0 }); this.topDirty = 1;
  }
  drop(key) { const m = this.meshes.get(key); if (m) { this.gl.deleteBuffer(m.b); this.gl.deleteVertexArray(m.v); this.meshes.delete(key); } }
  // solid: leave out the glass roofs, which only the map from above needs, to keep the rain off
  draw(vis, extra, solid) {
    const gl = this.gl, U = this.cur.u;
    for (const m of vis) { gl.uniform3f(U.uOff.l, -this.cam[0], -this.cam[1], m.z0 - this.cam[2]); if (extra) { gl.uniform1f(U.uFade.l, m.fade); gl.uniform1f(U.uZ.l, wrap(m.z0)); } gl.bindVertexArray(m.v); gl.drawElements(gl.TRIANGLES, solid ? m.solid : m.n, gl.UNSIGNED_INT, 0); }
  }

  // ---------------------------------------------------------------- one frame
  render(s) {
    const gl = this.gl, { cam, fwd, up, fov, env: E, w: W, time, dt } = s, T = this.T, f = this.frame++; this.cam = cam;
    const w = this.w, h = this.h, asp = this.canvas.width / this.canvas.height, mv = s.movers; this.far = (fov / .98) * (this.q.lod || 1);
    // view and projection, camera at the origin
    const r = norm(cross(fwd, up)), u = cross(r, fwd), t = 1 / Math.tan(fov / 2), jit = [halton(f % 16 + 1, 2) - .5, halton(f % 16 + 1, 3) - .5];
    const view = [r[0], u[0], -fwd[0], 0, r[1], u[1], -fwd[1], 0, r[2], u[2], -fwd[2], 0, 0, 0, 0, 1];
    const P = [t / asp, 0, 0, 0, 0, t, 0, 0, 0, 0, -(FARZ + NEAR) / (FARZ - NEAR), -1, 0, 0, -2 * FARZ * NEAR / (FARZ - NEAR), 0];
    const VP = mul(P, view), Pj = [...P]; Pj[8] += jit[0] * 2 / w; Pj[9] += jit[1] * 2 / h; const VPj = mul(Pj, view), iVP = inv(VPj);
    if (!this.prevVP) { this.prevVP = VP; this.prevCam = [...cam]; }
    const camD = [cam[0] - this.prevCam[0], cam[1] - this.prevCam[1], cam[2] - this.prevCam[2]]; if (Math.hypot(...camD) > 40) this.reset = 1;
    const cm = [cam[0], cam[1], wrap(cam[2])];
    const windOff = [time * .0009 * (.5 + W.wind), time * .0005];
    // culling
    const pl = [0, 1, 2, 3].map(i => { const a = i >> 1, sg = i & 1 ? -1 : 1; return [0, 1, 2, 3].map(c => VP[c * 4 + 3] + sg * VP[c * 4 + a]); }); pl.push([0, 1, 2, 3].map(c => VP[c * 4 + 3] + VP[c * 4 + 2]));
    const vis = []; for (const m of this.meshes.values()) {
      m.fade = Math.min(1, m.fade + dt * (m.far ? 2 : .9)); const lo = [m.min[0] - cam[0], m.min[1] - cam[1], m.min[2] + m.z0 - cam[2]], hi = [m.max[0] - cam[0], m.max[1] - cam[1], m.max[2] + m.z0 - cam[2]];
      let ok = true; for (const p of pl) if (p[0] * (p[0] > 0 ? hi[0] : lo[0]) + p[1] * (p[1] > 0 ? hi[1] : lo[1]) + p[2] * (p[2] > 0 ? hi[2] : lo[2]) + p[3] < 0) { ok = false; break; }
      m.d = Math.max(0, lo[2], -hi[2]) + (m.far ? 1e4 : 0); if (ok) vis.push(m);
    } vis.sort((a, b) => a.d - b.d);

    gl.disable(gl.BLEND); gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.depthFunc(gl.LEQUAL);
    // cascades. The big ones are redrawn less often and carried along in between
    const L = E.L, lit = Math.max(...E.lightCol) > 1e-4, sz = this.q.shadow;
    if (lit) {
      const lx = norm(cross(Math.abs(L[1]) > .98 ? [1, 0, 0] : [0, 1, 0], L)), ly = cross(L, lx); this.to(this.shadow); gl.enable(gl.SCISSOR_TEST); gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.6, 4); gl.disable(gl.CULL_FACE); this.use('depth');
      this.casc.forEach((c, i) => {
        c.age++; const every = [1, 2, 5, 11][i] * (this.q.lazy || 1), turned = !c.L || dot(c.L, L) < .99999; if (!(c.age >= every || this.reset || (turned && c.age > 1))) return; c.age = 0; c.L = [...L];
        const tx = c.r * 2 / sz, C = [0, 1, 2].map(k => cam[k] + fwd[k] * c.r * (i ? .72 : .6)), a = Math.round(dot(C, lx) / tx) * tx, b = Math.round(dot(C, ly) / tx) * tx, d = dot(C, L); Object.assign(c, { lx, ly, a, b, d, tx });
        const M = this.casM(c, cam); gl.viewport((i % 2) * sz, (i >> 1) * sz, sz, sz); gl.scissor((i % 2) * sz, (i >> 1) * sz, sz, sz); gl.clear(gl.DEPTH_BUFFER_BIT); this.set({ uVP: M });
        const list = []; for (const m of this.meshes.values()) { if (m.far) continue; const q = [0, 1, 2].map(k => (m.min[k] + m.max[k]) / 2 + (k === 2 ? m.z0 : 0)), R = Math.hypot(m.max[0] - m.min[0], m.max[1] - m.min[1], m.max[2] - m.min[2]) / 2; if (Math.hypot(dot(q, lx) - a, dot(q, ly) - b) < c.r * 1.42 + R) list.push(m); } this.draw(list, false, true);
        const ax = dot(cam, lx) - a, ay = dot(cam, ly) - b, near = (x, y, z, R) => Math.abs(x * lx[0] + y * lx[1] + z * lx[2] + ax) < c.r + R && Math.abs(x * ly[0] + y * ly[1] + z * ly[2] + ay) < c.r + R;
        for (const m of list) {
          const p = m.props, e = m.folk; for (let q = 0; q < p.length; q += 10) { const K = this.kinds[p[q]]; if (K.shade <= i) continue; const x = p[q + 1] - cam[0], y = p[q + 2] - cam[1], z = p[q + 3] + m.z0 - cam[2]; if (near(x, y, z, K.r * p[q + 5])) { this.thing(p, q, x, y, z); this.choose(K, Math.hypot(x, y, z), i ? i > 1 ? 2 : 1 : 0, 1); } }
          if (i < 2) for (let q = 0; q < e.length; q += 12) { const x = e[q + 3] - cam[0], y = e[q + 4] - cam[1], z = e[q + 5] + m.z0 - cam[2]; if (near(x, y, z, 2)) { this.someone(e, q, x, y, z); this.figure(e[q], e[q + 1], Math.hypot(x, y, z), i ? 2 : 1, 1); } }
        }
        for (let q = 0; q < s.nmove * MOVE; q += MOVE) { const k = mv[q], K = k < 0 ? null : this.kinds[k]; if (K ? K.shade <= i : i > 1) continue; const x = mv[q + 2], y = mv[q + 3], z = mv[q + 4]; if (!near(x, y, z, K ? K.r : 2)) continue; this.I.set(mv.subarray(q + 2, q + MOVE)); const d = Math.hypot(x, y, z); if (K) this.choose(K, d, i ? 1 : 0, 1); else this.figure(-1 - k, mv[q + 1], d, i ? 2 : 1, 1); }
        this.use('pdepth', { uVP: M, uTime: time, uWind: .4 + W.wind, uLeaf: { t: T.leaf } }); this.flush(this.kinds); if (i < 2) { this.use('fdepth', { uVP: M, uTime: time, uPose: { t: T.pose } }); this.flush(this.folk); } this.use('depth');
      }); gl.disable(gl.SCISSOR_TEST); gl.disable(gl.POLYGON_OFFSET_FILL);
    }
    const cas = new Float32Array(64), casT = this.casc.map(c => c.tx || 1); this.casc.forEach((c, i) => { if (!c.L) return; const M = this.casM(c, cam), B = [.25, 0, 0, 0, 0, .25, 0, 0, 0, 0, .5, 0, .25 + (i % 2) * .5, .25 + (i >> 1) * .5, .5, 1]; cas.set(mul(B, M), i * 16); });
    // the city from above
    const TS = 640; if (!this.topC || this.topDirty || Math.abs(cam[2] - this.topZ) > 12 || this.reset) {
      const q = TS / 1024; this.topC = [Math.round((cam[0] + fwd[0] * 190) / q) * q, Math.round((cam[2] + fwd[2] * 190) / q) * q]; this.topZ = cam[2]; this.topDirty = 0;
      const k = 2 / TS, cx = this.topC[0] - cam[0], cz = this.topC[1] - cam[2], y = 420 - cam[1]; this.to(this.top); gl.clear(gl.DEPTH_BUFFER_BIT); gl.disable(gl.CULL_FACE); this.use('depth', { uVP: [k, 0, 0, 0, 0, 0, -2 / 440, 0, 0, k, 0, 0, -cx * k, -cz * k, y * 2 / 440 - 1, 1] }); this.draw([...this.meshes.values()].filter(m => !m.far), false, false);
    }
    const topM = [this.topC[0] - cam[0], this.topC[1] - cam[2], TS, cam[1]];

    // geometry buffer
    const CA = [0, 1, 2, 3].map(i => gl.COLOR_ATTACHMENT0 + i); this.to(this.g); gl.drawBuffers(CA); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.drawBuffers([CA[0], CA[1], CA[2], gl.NONE]); gl.enable(gl.CULL_FACE); gl.cullFace(gl.BACK);
    // depth first, so that the heavy surface shader runs about once per pixel. Chunks still dissolving in are left out
    if (this.q.pre !== false) { gl.colorMask(false, false, false, false); this.use('depth', { uVP: VPj }); this.draw(vis.filter(m => m.fade >= 1), false, true); gl.colorMask(true, true, true, true); }
    this.use('geo', { uVP: VPj, uTime: time, uWind: .4 + W.wind, uPlank: { t: T.plank }, uCast: { t: T.cast }, uGrunge: { t: T.grunge }, uStone: { t: T.stone }, uTurf: { t: T.turf }, uTar: { t: T.tar }, uGlyph: { t: T.glyph }, uWN: { t: T.wn }, uDigits: { t: T.digits }, uWords: { t: T.words }, uFrame: f, uLit: E.lit, uLamp: E.lamp, uWinI: E.winI, uGlow: E.glow, uShop: E.shop, uLampIn: E.lampIn, uSnow: s.snowed || 0 }); this.draw(vis, true, true);
    // trees, plants, furniture, then whatever moves, which also writes down its motion
    {
      const nr = pl.map(p => Math.hypot(p[0], p[1], p[2])), out = (x, y, z, R) => { for (let i = 0; i < 5; i++) { const p = pl[i]; if (p[0] * x + p[1] * y + p[2] * z + p[3] < -R * nr[i]) return true; } return false; };
      const u = { uVP: VPj, uVPn: VP, uPrevVP: this.prevVP, uCamD: camD, uCam: cm, uTime: time, uDT: dt, uWind: .4 + W.wind, uLeaf: { t: T.leaf }, uGrunge: { t: T.grunge }, uWN: { t: T.wn }, uPose: { t: T.pose }, uWords: { t: T.words }, uGlyph: { t: T.glyph }, uFrame: f, uLit: E.lit, uLamp: E.lamp, uWinI: E.winI, uLampIn: E.lampIn };
      for (const m of vis) {
        if (m.far) continue; const p = m.props, e = m.folk; for (let q = 0; q < p.length; q += 10) { const K = this.kinds[p[q]], x = p[q + 1] - cam[0], y = p[q + 2] - cam[1], z = p[q + 3] + m.z0 - cam[2]; if (!out(x, y + 1, z, K.r * p[q + 5] + 1)) { this.thing(p, q, x, y, z); this.choose(K, Math.hypot(x, y, z), -1, m.fade); } }
        for (let q = 0; q < e.length; q += 12) { const x = e[q + 3] - cam[0], y = e[q + 4] - cam[1], z = e[q + 5] + m.z0 - cam[2]; if (!out(x, y + 1, z, 1.6)) { this.someone(e, q, x, y, z); this.figure(e[q], e[q + 1], Math.hypot(x, y, z), -1, m.fade); } }
      }
      gl.disable(gl.CULL_FACE); this.use('prop', u); this.panes = []; this.tris = this.flush(this.kinds, this.panes);
      for (let q = 0; q < s.nmove * MOVE; q += MOVE) { const k = mv[q], K = k < 0 ? null : this.kinds[k], x = mv[q + 2], y = mv[q + 3], z = mv[q + 4]; if (out(x, y + 1, z, K ? K.r + 1 : 1.6)) continue; this.I.set(mv.subarray(q + 2, q + MOVE)); const d = Math.hypot(x, y, z), show = mv[q + 12]; if (K) this.choose(K, d, -1, show); else this.figure(-1 - k, mv[q + 1], d, -1, show); }
      gl.drawBuffers(CA); this.tris += this.flush(this.kinds, this.panes); this.use('folk', u); this.tris += this.flush(this.folk); gl.drawBuffers([CA[0], CA[1], CA[2], gl.NONE]);
    }
    gl.disable(gl.CULL_FACE);
    if (s.birds && W.rain < .3 && E.night < .5) { this.use('bird', { uVP: VPj, uOff: s.birds.map((v, i) => v - cam[i]), uTime: time }); gl.bindVertexArray(this.vao0); gl.drawArrays(gl.TRIANGLES, 0, 6 * 46); }
    gl.disable(gl.DEPTH_TEST);

    // sky tables
    const sky = { uSkyLUT: { t: this.sky.t }, uCloudT: { t: T.cloudn }, uSun: E.sun[1] < -.05 ? E.moon : E.sun, uSunE: E.sunE, uMoon: E.moon, uCov: E.cov, uTime: time, uFlash: s.flash, uFlashDir: s.flashDir, uNight: E.night, uCloudDark: W.dark, uCloudSun: E.cloudSun, uCloudAmb: E.cloudAmb, uWindOff: windOff };
    this.pass('sky', this.sky, { uSun: E.sun, uMoon: E.moon, uNightCol: E.nightCol, uTint: E.tint, uMie: W.mie, uOver: W.over, uNight: E.night, uSunI: E.sunI, uWash: E.wash, uCool: E.cool, uPale: E.pale, uOverCol: E.over });
    if (f % 3 === 0 || this.reset || s.flash > .02) { this.pass('pano', this.pano, { ...sky, uGround: E.ground }); this.mip(this.pano.t); this.pass('irr', this.irr, { uPano: { t: this.pano.t } }); }
    const geo = { uDepth: { t: this.g.dep }, uInvVP: iVP, uVPj: VPj, uCam: cm, uRes: [w, h], uNF: [NEAR, FARZ], uFrame: f, uBN: { t: T.bn } }, shad = { uShadow: { t: this.shadow.dep }, uCas: cas, uCasT: casT, uTop: { t: this.top.dep }, uTopM: topM };
    this.pass('ao', this.ao1, { ...geo, uG1: { t: this.g.cols[1] } }); this.pass('aob', this.ao2, { uT: { t: this.ao1.t } });
    this.pass('cloud', this.cl, { ...geo, ...sky, uSteps: this.q.clouds });
    const hist = this.hist[f & 1], out = this.hist[(f + 1) & 1], fog = [W.fog, W.fogH, W.haze, E.scat];
    this.pass('light', this.c1, { ...geo, ...sky, ...shad, uSun: E.sun, uG0: { t: this.g.cols[0] }, uG1: { t: this.g.cols[1] }, uG2: { t: this.g.cols[2] }, uAO: { t: this.ao2.t }, uClouds: { t: this.cl.t }, uPano: { t: this.pano.t }, uIrr: { t: this.irr.t }, uHist: { t: hist.t }, uWN: { t: T.wn }, uLightDir: L, uLightCol: E.lightCol, uGround: E.ground, uPrevVP: this.prevVP, uCamD: camD, uReset: this.reset, uAmbK: E.ambK, uCool: E.cool * .85, uLampIn: E.lampIn, uWet: W.wet, uRain: W.rain, uSnow: s.snowed, uStars: E.stars, uDisc: E.disc, uCShadow: Math.min(1, W.cov * 1.5) * (1 - W.over) * .75, uFog: fog, uFogTint: E.fogTint });
    this.pass('fog', this.fg, { ...geo, ...sky, ...shad, uSun: E.sun, uLightDir: L, uLightCol: E.lightCol, uFog: fog, uFogTint: E.fogTint });
    this.pass('comp', this.c2, { ...geo, uC: { t: this.c1.t }, uFogT: { t: this.fg.t } });
    this.glass(this.panes, { ...geo, ...shad, uVP: VPj, uTime: time, uWind: 0, uPano: { t: this.pano.t }, uIrr: { t: this.irr.t }, uLightDir: L, uLightCol: E.lightCol, uLampIn: E.lampIn, uCool: E.cool * .85, uRain: W.rain, uFog: fog });
    // lamps, glowing recesses, beacons
    let n = 0; const D = this.lampData, R2 = this.q.lampRange; for (const m of this.meshes.values()) {
      if (m.far || m.min[2] + m.z0 - cam[2] > R2 || m.max[2] + m.z0 - cam[2] < -30) continue;
      for (const l of m.lights) { const x = l[0] - cam[0], y = l[1] - cam[1], z = l[2] + m.z0 - cam[2], R = l[6], k = l[7], d = x * x + y * y + z * z; if (d > R2 * R2 || n >= this.q.lamps) continue; // the rest is kept for headlights
        let b = k === 1 ? E.glow * .55 * (.3 + .7 * E.lamp) : k === 2 ? E.lamp * Math.max(0, Math.sin(time * 2.2 + l[0])) : E.lamp; b *= Math.min(1, (R2 - Math.sqrt(d)) / 60) * m.fade; if (b < .01) continue;
        let ok = true; for (const p of pl) if (p[0] * x + p[1] * y + p[2] * z + p[3] < -R * Math.hypot(p[0], p[1], p[2])) { ok = false; break; } if (!ok) continue; D.set([x, y, z, R, l[3] * b * .19, l[4] * b * .19, l[5] * b * .19, k], n * 8); n++; } }
    if (E.lamp > .2) for (let q = 0; q < s.nbeam * 8 && n < 400; q += 8) { const b = s.beams, x = b[q], y = b[q + 1], z = b[q + 2], R = b[q + 3], k = E.lamp * .19; let ok = x * x + y * y + z * z < 1.4e4; for (const p of pl) if (ok && p[0] * x + p[1] * y + p[2] * z + p[3] < -R * Math.hypot(p[0], p[1], p[2])) ok = false; if (ok) { D.set([x, y, z, R, b[q + 4] * k, b[q + 5] * k, b[q + 6] * k, b[q + 7]], n * 8); n++; } }
    if (n) { gl.bindBuffer(gl.ARRAY_BUFFER, this.lampBuf); gl.bufferSubData(gl.ARRAY_BUFFER, 0, D, 0, n * 8); this.to(this.c2); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.enable(gl.CULL_FACE); gl.cullFace(gl.FRONT); this.use('lamp', { ...geo, uG0: { t: this.g.cols[0] }, uG1: { t: this.g.cols[1] }, uFog: fog, uGlowK: 1 }); gl.bindVertexArray(this.lampVAO); gl.drawArraysInstanced(gl.TRIANGLES, 0, 36, n); gl.disable(gl.CULL_FACE); gl.disable(gl.BLEND); }
    this.lampCount = n;
    this.pass('taa', out, { ...geo, uVel: { t: this.g.cols[3] }, uC: { t: this.c2.t }, uHist: { t: hist.t }, uPrevVP: this.prevVP, uCamD: camD, uReset: this.reset, uJit: jit });
    // falling weather goes on after the resolve so it never smears
    this.to(this.pr); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); const wet = W.rain > .02, sn = W.snow > .02;
    if (wet || sn) { gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); const base = E.over.map((v, i) => v * (sn ? 1.7 : 1.5) + E.cloudAmb[i] * .4 + .03 * E.lamp * [1, .7, .45][i] + s.flash * 1.5), cnt = Math.round((sn ? 9000 * W.snow : 8000 * W.rain) * this.q.rain); this.use('rain', { ...geo, uCam: cm, uTop: { t: this.top.dep }, uTopM: topM, uVel: s.vel, uTime: time % 4000, uSnowy: sn ? 1 : 0, uCount: cnt, uWindV: [W.wind * 1.6, W.wind * -1.1], uCol: base }); gl.bindVertexArray(this.vao0); gl.drawArrays(gl.TRIANGLES, 0, cnt * 6); gl.disable(gl.BLEND); }
    // bloom and print
    let src = out; this.bl.forEach((b, i) => { this.pass('down', b, { uT: { t: src.t }, uFirst: i ? 0 : 1 }); src = b; });
    this.pass('expo', this.ex[f & 1], { uT: { t: this.bl[Math.min(2, this.bl.length - 1)].t }, uP: { t: this.ex[(f + 1) & 1].t }, uA: this.reset ? 1 : Math.min(1, dt * 1.6) });
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); for (let i = this.bl.length - 1; i > 0; i--) this.pass('up', this.bl[i - 1], { uT: { t: this.bl[i].t }, uK: .9 }); gl.disable(gl.BLEND);
    this.pass('final', null, { uT: { t: out.t }, uB: { t: this.bl[0].t }, uE: { t: this.ex[f & 1].t }, uP: { t: this.pr.t }, uShTint: E.sh, uHiTint: E.hi, uBias: E.bias * (s.gain || 1), uSat: E.sat, uCon: E.con, uBloom: E.bloom * .36, uTime: time % 100, uVig: .62, uOut: [this.canvas.width, this.canvas.height] });
    this.prevVP = VP; this.prevCam = [...cam]; this.reset = 0;
  }
  casM(c, cam) {
    // light clip space for camera-relative points; casters reach 760 m towards the sun
    const { lx, ly, L, r, a, b, d } = c, D = 2 * r + 860, k = 1 / r, q = 2 / D; const z0 = d - dot(cam, L);
    return [lx[0] * k, ly[0] * k, -L[0] * q, 0, lx[1] * k, ly[1] * k, -L[1] * q, 0, lx[2] * k, ly[2] * k, -L[2] * q, 0, (dot(cam, lx) - a) * k, (dot(cam, ly) - b) * k, (z0 + r + 760) * q - 1, 1];
  }
}
