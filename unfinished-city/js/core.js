'use strict';
/* ---------------------------------------------------------------------------
   core.js : maths, seeded randomness, noise and small WebGL2 helpers
   Everything hangs off one global, UC.
--------------------------------------------------------------------------- */
const UC = {};
{
  const TAU = Math.PI * 2;
  const clamp = (x, a, b) => (x < a ? a : x > b ? b : x);
  const lerp = (a, b, t) => a + (b - a) * t;
  const smooth = (a, b, x) => { x = clamp((x - a) / (b - a), 0, 1); return x * x * (3 - 2 * x); };
  const mod = (a, n) => ((a % n) + n) % n;

  /* seeded generator (mulberry32) with a few conveniences */
  function rng(seed) {
    let a = seed >>> 0;
    const f = () => {
      a = (a + 0x6D2B79F5) | 0;
      let t = Math.imul(a ^ (a >>> 15), 1 | a);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
    f.seed = (s) => { a = s >>> 0; };
    f.range = (p, q) => p + (q - p) * f();
    f.int = (p, q) => Math.floor(p + (q - p + 1) * f());
    f.pick = (arr) => arr[Math.floor(f() * arr.length)];
    f.chance = (p) => f() < p;
    f.sign = () => (f() < 0.5 ? -1 : 1);
    return f;
  }

  const hash2 = (x, y, s = 0) => {
    let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(s | 0, 1274126177)) | 0;
    h = Math.imul(h ^ (h >>> 13), 1274126177);
    h = Math.imul(h ^ (h >>> 16), 2246822519);
    return ((h ^ (h >>> 13)) >>> 0) / 4294967296;
  };

  /* value noise that repeats every `per` cells, so the city can wrap around */
  function pnoise(x, y, per, s = 0) {
    const xi = Math.floor(x), yi = Math.floor(y);
    let fx = x - xi, fy = y - yi;
    fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy);
    const h = (i, j) => hash2(mod(i, per), mod(j, per), s);
    return lerp(lerp(h(xi, yi), h(xi + 1, yi), fx), lerp(h(xi, yi + 1), h(xi + 1, yi + 1), fx), fy);
  }

  /* --- vectors: plain arrays --- */
  const V = {
    add: (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]],
    sub: (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]],
    mul: (a, s) => [a[0] * s, a[1] * s, a[2] * s],
    mad: (a, b, s) => [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s],
    dot: (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2],
    cross: (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
    len: (a) => Math.hypot(a[0], a[1], a[2]),
    norm: (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; },
    lerp: (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)],
    dist: (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]),
  };

  /* --- column-major 4x4 matrices --- */
  const M = {
    mul(a, b) {
      const o = new Float32Array(16);
      for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) {
        o[c * 4 + r] = a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3];
      }
      return o;
    },
    /* perspective with a vertical lens shift, like the rising front of a view
       camera: looking up or down keeps the towers' verticals upright */
    lens(fovY, aspect, near, far, shiftX, shiftY) {
      const f = 1 / Math.tan(fovY / 2), o = new Float32Array(16);
      o[0] = f / aspect; o[5] = f;
      o[8] = (f / aspect) * shiftX; o[9] = f * shiftY;
      o[10] = (far + near) / (near - far); o[11] = -1;
      o[14] = (2 * far * near) / (near - far);
      return o;
    },
    ortho(l, r, b, t, n, f) {
      const o = new Float32Array(16);
      o[0] = 2 / (r - l); o[5] = 2 / (t - b); o[10] = -2 / (f - n);
      o[12] = -(r + l) / (r - l); o[13] = -(t + b) / (t - b); o[14] = -(f + n) / (f - n); o[15] = 1;
      return o;
    },
    /* rotation-only view: the camera always sits at the origin */
    view(right, up, back) {
      return new Float32Array([right[0], up[0], back[0], 0, right[1], up[1], back[1], 0, right[2], up[2], back[2], 0, 0, 0, 0, 1]);
    },
    planes(m) {
      const p = [], row = (i) => [m[i], m[4 + i], m[8 + i], m[12 + i]], w = row(3);
      for (let i = 0; i < 3; i++) { const r = row(i); p.push(w.map((v, k) => v + r[k]), w.map((v, k) => v - r[k])); }
      return p;
    },
  };

  /* --- WebGL2 --- */
  const G = {
    program(gl, vs, fs, defs = [], later = false) {
      const head = '#version 300 es\n' + defs.map((d) => '#define ' + d + '\n').join('') +
        'precision highp float;precision highp int;precision highp sampler2D;precision highp sampler3D;precision highp sampler2DShadow;precision highp usampler2D;\n';
      const mk = (type, src) => {
        const s = gl.createShader(type);
        gl.shaderSource(s, head + src); gl.compileShader(s);
        return s;
      };
      const p = gl.createProgram(), a = mk(gl.VERTEX_SHADER, vs), b = mk(gl.FRAGMENT_SHADER, fs);
      gl.attachShader(p, a); gl.attachShader(p, b); gl.linkProgram(p);
      const o = { p, a, b, u: {} }; if (!later) G.check(gl, o); return o;
    },
    /* asking for the result makes the browser wait for the compiler, so ask late */
    check(gl, o) {
      const { p, a, b, u } = o;
      if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error('Shader failed: ' + [gl.getShaderInfoLog(a), gl.getShaderInfoLog(b), gl.getProgramInfoLog(p)].join('\n'));
      const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
      for (let i = 0; i < n; i++) { const inf = gl.getActiveUniform(p, i), nm = inf.name.replace(/\[0\]$/, ''); u[nm] = gl.getUniformLocation(p, inf.name); }
    },
    tex(gl, w, h, ifmt, fmt, type, data, opt = {}) {
      const t = gl.createTexture();
      gl.activeTexture(gl.TEXTURE15); /* a scratch unit, so nothing in use is disturbed */
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
      gl.texImage2D(gl.TEXTURE_2D, 0, ifmt, w, h, 0, fmt, type, data || null);
      const f = opt.linear ? gl.LINEAR : gl.NEAREST;
      if (opt.mip) { gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); }
      else gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, f);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, f);
      const wr = opt.repeat ? gl.REPEAT : gl.CLAMP_TO_EDGE;
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, wr); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, wr);
      if (opt.compare) { gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL); }
      return t;
    },
    fbo(gl, colors, depth) {
      const f = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, f);
      colors.forEach((t, i) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, t, 0));
      if (depth) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, depth, 0);
      if (colors.length) gl.drawBuffers(colors.map((_, i) => gl.COLOR_ATTACHMENT0 + i));
      else { gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE); }
      const st = gl.checkFramebufferStatus(gl.FRAMEBUFFER);
      if (st !== gl.FRAMEBUFFER_COMPLETE) throw new Error('Framebuffer incomplete: ' + st);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      return f;
    },
    buffer(gl, data, target, usage) {
      const b = gl.createBuffer(); target = target || gl.ARRAY_BUFFER;
      gl.bindBuffer(target, b); gl.bufferData(target, data, usage || gl.STATIC_DRAW);
      return b;
    },
  };

  Object.assign(UC, { TAU, clamp, lerp, smooth, mod, rng, hash2, pnoise, V, M, G });
}
