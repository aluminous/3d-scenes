'use strict';
/* ---------------------------------------------------------------------------
   materials.js : the draughtsman's materials, made in code at load
     paper    the tooth that graphite catches on, plus slow wobble fields
     strokes  a tile of individual pencil strokes, each with its own number
     mist     a small repeating block of 3D noise
     cast     the crowd: scribbled figures seen from behind
     green    scribbled bushes and trees
     signs    stencilled numbers for piers and platforms
--------------------------------------------------------------------------- */
{
  const { rng, clamp, lerp, G } = UC;

  /* spread values evenly over 0..1 so a threshold at t inks exactly t of them */
  function equalise(a, bins = 4096) {
    let lo = Infinity, hi = -Infinity;
    for (let i = 0; i < a.length; i++) { if (a[i] < lo) lo = a[i]; if (a[i] > hi) hi = a[i]; }
    const h = new Float64Array(bins + 1), k = (bins - 1) / (hi - lo || 1);
    for (let i = 0; i < a.length; i++) h[((a[i] - lo) * k | 0) + 1]++;
    for (let i = 1; i <= bins; i++) h[i] += h[i - 1];
    const n = a.length;
    for (let i = 0; i < n; i++) { const x = (a[i] - lo) * k, j = x | 0; a[i] = lerp(h[j], h[Math.min(j + 1, bins)], x - j) / n; }
    return a;
  }

  /* box blur that wraps at the edges, run a few times it is close to gaussian */
  function blurWrap(src, n, r, passes = 2) {
    let a = src, b = new Float32Array(n * n);
    const w = 1 / (2 * r + 1);
    for (let p = 0; p < passes; p++) {
      for (let y = 0; y < n; y++) {
        let s = 0; for (let k = -r; k <= r; k++) s += a[y * n + ((k + n) % n)];
        for (let x = 0; x < n; x++) { b[y * n + x] = s * w; s += a[y * n + ((x + r + 1) % n)] - a[y * n + ((x - r + n) % n)]; }
      }
      const c = p === 0 ? new Float32Array(n * n) : a;
      for (let x = 0; x < n; x++) {
        let s = 0; for (let k = -r; k <= r; k++) s += b[((k + n) % n) * n + x];
        for (let y = 0; y < n; y++) { c[y * n + x] = s * w; s += b[((y + r + 1) % n) * n + x] - b[((y - r + n) % n) * n + x]; }
      }
      a = c;
    }
    return a;
  }

  const white = (n, r) => { const a = new Float32Array(n * n); for (let i = 0; i < a.length; i++) a[i] = r(); return a; };

  function paper(gl) {
    const n = 512, r = rng(11), o = new Uint8Array(n * n * 4);
    const fine = white(n, r), t0 = blurWrap(white(n, r), n, 1, 1), t1 = blurWrap(white(n, r), n, 1, 2), t2 = blurWrap(white(n, r), n, 5, 2);
    const h = new Float32Array(n * n);
    const sd = (a) => { let m = 0, s = 0; for (const v of a) m += v; m /= a.length; for (const v of a) s += (v - m) * (v - m); return [m, Math.sqrt(s / a.length) || 1]; };
    const [m0, s0] = sd(t0), [m1, s1] = sd(t1), [m2, s2] = sd(t2);
    for (let i = 0; i < h.length; i++) h[i] = 0.62 * (t0[i] - m0) / s0 + 0.2 * (t1[i] - m1) / s1 + 0.16 * (t2[i] - m2) / s2 + 2.9 * (fine[i] - 0.5);
    equalise(h);
    const mottle = equalise(blurWrap(white(n, r), n, 26, 3));
    const wx = equalise(blurWrap(white(n, r), n, 15, 3)), wy = equalise(blurWrap(white(n, r), n, 15, 3));
    for (let i = 0; i < h.length; i++) { o[i * 4] = h[i] * 255; o[i * 4 + 1] = mottle[i] * 255; o[i * 4 + 2] = wx[i] * 255; o[i * 4 + 3] = wy[i] * 255; }
    return G.tex(gl, n, n, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, o, { linear: true, repeat: true });
  }

  /* One tile of pencil strokes running up the page. `s` is how strongly the
     pencil touched, `id` is a number shared by every pixel of one stroke, so
     the shader can add or lift whole strokes instead of fading a pattern. */
  function strokeLayer(n, r, count, lenLo, lenHi, width, tilt) {
    const s = new Float32Array(n * n), id = new Float32Array(n * n), top = new Float32Array(n * n);
    for (let q = 0; q < count; q++) {
      const x0 = r() * n, y0 = r() * n, L = r.range(lenLo, lenHi), press = 0.35 + 0.65 * r(), num = r();
      const lean = (r() - 0.5) * tilt, bow = (r() - 0.5) * 5, w = width * r.range(0.7, 1.35), wob = r() * 9;
      for (let k = 0; k < L; k++) {
        const t = k / L;
        const env = Math.min(1, t * 9) * Math.pow(1 - t, 0.55) * (0.78 + 0.22 * Math.sin(k * 0.11 + wob * 3));
        const cx = x0 + lean * k + bow * t * (1 - t) * 4 + 0.35 * Math.sin(k * 0.05 + wob);
        const y = ((y0 + k) % n + n) % n | 0, R = Math.ceil(w * 2);
        for (let d = -R; d <= R; d++) {
          const px = Math.round(cx) + d, f = px - cx, a = press * env * Math.exp(-(f * f) / (w * w));
          if (a < 0.02) continue;
          const i = y * n + ((px % n) + n) % n;
          s[i] = 1 - (1 - s[i]) * (1 - a * 0.85);
          if (a > top[i]) { top[i] = a; id[i] = num; }
        }
      }
    }
    for (let i = 0; i < s.length; i++) s[i] += r() * 0.02;
    return { s: equalise(s), id };
  }

  function strokes(gl) {
    const n = 512, r = rng(29), o = new Uint8Array(n * n * 4);
    const a = strokeLayer(n, r, 1500, 90, 260, 1.05, 0.035), b = strokeLayer(n, r, 760, 70, 200, 1.35, 0.09);
    for (let i = 0; i < n * n; i++) { o[i * 4] = a.s[i] * 255; o[i * 4 + 1] = a.id[i] * 255; o[i * 4 + 2] = b.s[i] * 255; o[i * 4 + 3] = b.id[i] * 255; }
    return G.tex(gl, n, n, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, o, { linear: true, repeat: true });
  }

  function mist(gl) {
    const n = 48, r = rng(5), o = new Uint8Array(n * n * n), acc = new Float32Array(n * n * n);
    for (const [cells, amp] of [[3, 1], [6, 0.55], [12, 0.3], [24, 0.14]]) {
      const lat = new Float32Array(cells ** 3); for (let i = 0; i < lat.length; i++) lat[i] = r();
      const at = (x, y, z) => lat[(z % cells) * cells * cells + (y % cells) * cells + (x % cells)];
      const ax = []; for (let i = 0; i < n; i++) { const p = i / n * cells, j = Math.floor(p), f = p - j; ax.push([j, f * f * (3 - 2 * f)]); }
      let q = 0;
      for (let z = 0; z < n; z++) for (let y = 0; y < n; y++) for (let x = 0; x < n; x++, q++) {
        const [i, u] = ax[x], [j, v] = ax[y], [k, w] = ax[z];
        const c = (a) => lerp(lerp(at(i, j, a), at(i + 1, j, a), u), lerp(at(i, j + 1, a), at(i + 1, j + 1, a), u), v);
        acc[q] += amp * lerp(c(k), c(k + 1), w);
      }
    }
    equalise(acc);
    for (let i = 0; i < acc.length; i++) o[i] = acc[i] * 255;
    const t = gl.createTexture();
    gl.activeTexture(gl.TEXTURE15);
    gl.bindTexture(gl.TEXTURE_3D, t);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.texImage3D(gl.TEXTURE_3D, 0, gl.R8, n, n, n, 0, gl.RED, gl.UNSIGNED_BYTE, o);
    for (const w of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T, gl.TEXTURE_WRAP_R]) gl.texParameteri(gl.TEXTURE_3D, w, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    return t;
  }

  /* --- drawings made on a 2D canvas: red = ink, green = silhouette --- */
  const pad = (w, h) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const x = c.getContext('2d', { willReadFrequently: true }); x.lineCap = x.lineJoin = 'round'; return x; };

  function pack(gl, ink, mask, w, h, halo = mask) {
    const a = ink.getImageData(0, 0, w, h).data, b = mask.getImageData(0, 0, w, h).data, c = halo.getImageData(0, 0, w, h).data, o = new Uint8Array(w * h * 4);
    for (let i = 0; i < o.length; i += 4) { o[i] = a[i]; o[i + 1] = b[i]; o[i + 2] = c[i]; o[i + 3] = 255; }
    const t = G.tex(gl, w, h, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, o, { linear: true, mip: true });
    const ext = gl.getExtension('EXT_texture_filter_anisotropic');
    if (ext) gl.texParameterf(gl.TEXTURE_2D, ext.TEXTURE_MAX_ANISOTROPY_EXT, 4);
    return t;
  }

  /* People, seen from behind, feet at 0 and crown near 1. Each is a handful of
     closed outlines through a few points; `lift` raises one heel for walking. */
  const BODY = {
    coat: [[-0.03, 0.868], [-0.085, 0.846], [-0.12, 0.8], [-0.134, 0.7], [-0.14, 0.585], [-0.127, 0.48], [-0.11, 0.445], [-0.119, 0.34], [-0.126, 0.215], [-0.06, 0.2], [-0.004, 0.212], [0.002, 0.3], [0.008, 0.21], [0.07, 0.198], [0.121, 0.212], [0.116, 0.34], [0.107, 0.45], [0.126, 0.485], [0.138, 0.585], [0.13, 0.7], [0.115, 0.8], [0.082, 0.846], [0.03, 0.868]],
    cloak: [[0.004, 0.988], [-0.04, 0.968], [-0.06, 0.918], [-0.056, 0.872], [-0.1, 0.836], [-0.13, 0.76], [-0.142, 0.62], [-0.147, 0.45], [-0.16, 0.25], [-0.172, 0.06], [-0.1, 0.026], [-0.03, 0.038], [0.05, 0.022], [0.12, 0.034], [0.166, 0.062], [0.153, 0.26], [0.144, 0.46], [0.14, 0.62], [0.13, 0.76], [0.1, 0.836], [0.056, 0.872], [0.06, 0.918], [0.044, 0.968]],
    jacket: [[-0.03, 0.868], [-0.085, 0.85], [-0.122, 0.808], [-0.138, 0.71], [-0.152, 0.605], [-0.122, 0.515], [-0.102, 0.468], [-0.05, 0.452], [0, 0.458], [0.05, 0.45], [0.1, 0.468], [0.12, 0.515], [0.15, 0.605], [0.138, 0.71], [0.12, 0.808], [0.085, 0.85], [0.03, 0.868]],
    flare: [[-0.026, 0.856], [-0.072, 0.836], [-0.098, 0.79], [-0.1, 0.7], [-0.078, 0.6], [-0.096, 0.5], [-0.126, 0.37], [-0.144, 0.27], [-0.07, 0.25], [0, 0.262], [0.08, 0.248], [0.141, 0.272], [0.124, 0.38], [0.096, 0.5], [0.078, 0.6], [0.1, 0.7], [0.098, 0.79], [0.072, 0.836], [0.026, 0.856]],
    arm: [[-0.096, 0.8], [-0.126, 0.71], [-0.133, 0.59], [-0.124, 0.47], [-0.112, 0.452], [-0.106, 0.48], [-0.11, 0.59], [-0.098, 0.7]],
    pack: [[-0.08, 0.862], [-0.09, 0.7], [-0.085, 0.5], [0, 0.486], [0.085, 0.5], [0.09, 0.7], [0.08, 0.862], [0, 0.878]],
    heavy: [[-0.046, 0.888], [-0.1, 0.856], [-0.144, 0.8], [-0.158, 0.7], [-0.172, 0.625], [-0.146, 0.572], [-0.116, 0.556], [-0.12, 0.44], [-0.126, 0.316], [0, 0.302], [0.126, 0.316], [0.12, 0.44], [0.116, 0.556], [0.146, 0.572], [0.172, 0.625], [0.158, 0.7], [0.144, 0.8], [0.1, 0.856], [0.046, 0.888]],
    robe: [[-0.09, 0.6], [-0.106, 0.4], [-0.122, 0.2], [-0.132, 0.03], [-0.05, 0.012], [0.05, 0.018], [0.13, 0.03], [0.121, 0.2], [0.106, 0.4], [0.09, 0.6]],
    cape: [[-0.028, 0.864], [-0.096, 0.832], [-0.138, 0.74], [-0.15, 0.6], [-0.08, 0.562], [0, 0.58], [0.08, 0.558], [0.15, 0.6], [0.138, 0.74], [0.096, 0.832], [0.028, 0.864]],
    small: [[-0.034, 0.79], [-0.1, 0.765], [-0.13, 0.68], [-0.138, 0.52], [-0.11, 0.42], [0, 0.402], [0.11, 0.42], [0.138, 0.52], [0.13, 0.68], [0.1, 0.765], [0.034, 0.79]],
  };
  const legs = (top, w, lift) => {
    const k = lift ? 0.055 : 0;
    return [[[-w, top], [-w * 0.98, top * 0.7], [-w * 0.84, top * 0.38], [-w * 0.78, 0.05], [-w - 0.004, 0.014], [-w * 0.62, 0.004], [-w * 0.36, 0.012], [-w * 0.3, 0.06], [-w * 0.24, top * 0.4], [-0.004, top * 0.85], [0, top]],
      [[0, top], [0.008, top * 0.85], [w * 0.26, top * 0.42], [w * 0.36, 0.06 + k], [w * 0.38, 0.014 + k], [w * 0.7, 0.004 + k], [w * 1.02, 0.014 + k], [w * 0.86, 0.06 + k], [w * 0.88, top * 0.4], [w * 0.98, top * 0.7], [w, top]]];
  };

  function figure(ink, mask, halo, x, y, h, r, kind, lift) {
    const X = (u) => x + u * h, Y = (v) => y - v * h, j = (a) => (r() - 0.5) * a, lean = j(0.03), tilt = j(0.05), parts = [];
    const pt = (q, k = 0.004) => [X(q[0] * (1 + tilt * (q[1] > 0.5 ? 1 : 0)) + lean * q[1] * 0.5 + j(k)), Y(q[1] + j(k))];
    const shape = (pts, dark) => { /* closed curve through the points */
      const q = pts.map((a) => pt(a)), n = q.length, p = new Path2D(); p.moveTo(...q[0]);
      for (let i = 0; i < n; i++) { const a = q[(i + n - 1) % n], b = q[i], c = q[(i + 1) % n], d = q[(i + 2) % n], t = 0.15; p.bezierCurveTo(b[0] + (c[0] - a[0]) * t, b[1] + (c[1] - a[1]) * t, c[0] - (d[0] - b[0]) * t, c[1] - (d[1] - b[1]) * t, c[0], c[1]); }
      p.closePath(); parts.push([p, dark, Math.min(...pts.map((a) => a[0])), Math.max(...pts.map((a) => a[0])), Math.min(...pts.map((a) => a[1])), Math.max(...pts.map((a) => a[1]))]);
    };
    const oval = (cx, cy, rx, ry, dark) => shape(Array.from({ length: 10 }, (_, i) => { const a = i / 10 * Math.PI * 2; return [cx + Math.cos(a) * rx, cy + Math.sin(a) * ry]; }), dark);
    const flip = (p) => p.map((q) => [-q[0], q[1]]).reverse(), neck = () => shape([[-0.026, 0.9], [-0.03, 0.845], [0.03, 0.845], [0.026, 0.9]], 0.62), hx = j(0.014);
    const head = (cy = 0.932, dark = 0.88) => { neck(); oval(hx, cy, 0.039, 0.05, dark); };
    if (kind === 0) { for (const l of legs(0.26, 0.078, lift)) shape(l, 0.98); head(); shape(BODY.coat, 0.88); }
    else if (kind === 1) { shape([[-0.07, 0.06], [-0.075, 0.004], [-0.015, 0.002], [-0.01, 0.06]], 1); shape([[0.02, 0.06], [0.022, 0.006 + (lift ? 0.03 : 0)], [0.08, 0.004 + (lift ? 0.03 : 0)], [0.08, 0.06]], 1); shape(BODY.cloak, 0.9); }
    else if (kind === 2) { for (const l of legs(0.5, 0.098, lift)) shape(l, 0.93); head(0.932, 0.95); shape(BODY.jacket, 0.82); }
    else if (kind === 3) { for (const l of legs(0.29, 0.062, lift)) shape(l, 0.97); neck(); oval(hx, 0.922, 0.037, 0.047, 0.95); oval(hx + 0.004, 0.972, 0.02, 0.018, 0.95); shape(BODY.arm, 0.84); shape(flip(BODY.arm), 0.84); shape(BODY.flare, 0.76); shape([[0.098, 0.47], [0.168, 0.468], [0.172, 0.352], [0.1, 0.35]], 1); }
    else if (kind === 4) { for (const l of legs(0.48, 0.088, lift)) shape(l, 0.92); shape([[-0.06, 0.83], [-0.118, 0.78], [-0.132, 0.62], [-0.118, 0.48], [0, 0.44], [0.118, 0.48], [0.132, 0.62], [0.118, 0.78], [0.06, 0.83]], 0.82); oval(hx, 0.94, 0.038, 0.044, 0.9); shape(BODY.pack, 0.95); oval(0, 0.884, 0.098, 0.027, 0.86); }
    else if (kind === 5) { for (const l of legs(0.36, 0.1, lift)) shape(l, 0.98); oval(hx, 0.94, 0.041, 0.047, 0.92); shape(BODY.heavy, 0.9); shape([[-0.044, 0.95], [-0.04, 0.985], [0.04, 0.985], [0.045, 0.95]], 1); }
    else if (kind === 6) { shape(BODY.robe, 0.84); shape([[-0.05, 0.04], [-0.05, 0.002], [0.04, 0.002], [0.045, 0.04]], 1); neck(); oval(hx, 0.92, 0.036, 0.04, 0.85); shape(BODY.cape, 0.92); oval(hx, 0.942, 0.092, 0.017, 1); shape([[-0.04 + hx, 0.945], [-0.034 + hx, 0.99], [0.034 + hx, 0.99], [0.04 + hx, 0.945]], 0.95); }
    else { for (const l of legs(0.42, 0.082, lift)) shape(l, 0.9); oval(hx, 0.88, 0.062, 0.078, 0.92); shape(BODY.small, 0.8); }

    const lw = Math.max(1, h / 230);
    /* how far a point is from the figure, for the paper left round it */
    halo.globalCompositeOperation = 'lighten';
    for (let i = 0; i < 9; i++) { const g = Math.round((i + 1) / 10 * 255); halo.strokeStyle = `rgb(${g},${g},${g})`; halo.lineWidth = h * 0.09 * (1 - i / 9) + 1; for (const [p] of parts) halo.stroke(p); }
    halo.fillStyle = '#fff'; for (const [p] of parts) halo.fill(p); halo.globalCompositeOperation = 'source-over';
    for (const [p, dark, x0, x1, y0, y1] of parts) {
      mask.fillStyle = mask.strokeStyle = '#fff'; mask.lineWidth = lw; mask.fill(p); mask.stroke(p);
      ink.save(); ink.clip(p); const g = Math.round(dark * 200); ink.fillStyle = `rgb(${g},${g},${g})`; ink.fillRect(X(-0.3), Y(1.05), h * 0.6, h * 1.1);
      /* cloth hangs, so the strokes do too: light catches the left of every
         form, the right is worked over again and again */
      const w = x1 - x0, n = Math.round((24 + h * 0.2) * Math.sqrt(w * (y1 - y0) / 0.16));
      for (let i = 0; i < n; i++) {
        const t = r(), u = x0 + w * t, v0 = lerp(y0, y1, 0.25 + 0.8 * r()), l = Math.min(v0 - y0 + 0.02, r.range(0.05, 0.3)), lit = t < 0.4 && r() < 0.62 - t;
        ink.strokeStyle = lit ? `rgba(70,70,70,${0.16 + 0.3 * r()})` : `rgba(255,255,255,${(0.1 + 0.4 * r()) * (0.35 + 0.8 * t)})`; ink.lineWidth = lw * r.range(0.6, lit ? 1.7 : 2.3);
        const c = (u / 0.16) * 0.03; ink.beginPath(); ink.moveTo(X(u - c * 0.4), Y(v0)); ink.quadraticCurveTo(X(u + j(0.012)), Y(v0 - l * 0.5), X(u + c + j(0.012)), Y(v0 - l)); ink.stroke();
      }
      ink.restore();
      ink.strokeStyle = 'rgba(255,255,255,.96)'; ink.lineWidth = lw * 1.15; ink.stroke(p);
      ink.save(); ink.translate(j(lw * 2.4), j(lw * 2.4)); ink.strokeStyle = 'rgba(255,255,255,.4)'; ink.lineWidth = lw * 0.8; ink.stroke(p); ink.restore();
    }
  }

  function cast(gl) {
    const W = 1024, H = 1024, ink = pad(W, H), mask = pad(W, H), halo = pad(W, H), r = rng(77);
    halo.fillStyle = halo.strokeStyle = '#fff'; /* the breath of paper left round each of them */
    /* two rows of eight for the crowd: standing, then mid-step */
    for (let row = 0; row < 2; row++) for (let i = 0; i < 8; i++) figure(ink, mask, halo, i * 128 + 64, row * 256 + 246, i === 7 ? 176 : 236, r, i, row);
    /* four large ones for the foreground */
    [1, 5, 6, 0].forEach((k, i) => figure(ink, mask, halo, i * 256 + 128, 512 + 500, 474 - i * 7, r, k, 0));
    for (const g of [ink, mask, halo]) { g.globalCompositeOperation = 'destination-over'; g.fillStyle = '#000'; g.fillRect(0, 0, W, H); }
    return pack(gl, ink, mask, W, H, halo);
  }

  function green(gl) {
    const W = 1024, H = 512, ink = pad(W, H), mask = pad(W, H), r = rng(91);
    const lump = (x, y, R) => {
      /* an irregular round of leaves: bare paper on top, scribble below */
      const p = new Path2D(), n = 11, a0 = r() * 6;
      for (let i = 0; i <= n; i++) {
        const a = a0 + i / n * Math.PI * 2, q = R * (0.86 + 0.2 * (i === n ? 0 : r())), b = a - Math.PI / n, c = R * 1.16;
        if (!i) p.moveTo(x + Math.cos(a) * q, y + Math.sin(a) * q); else p.quadraticCurveTo(x + Math.cos(b) * c, y + Math.sin(b) * c, x + Math.cos(a) * q, y + Math.sin(a) * q);
      }
      p.closePath();
      mask.fillStyle = '#fff'; mask.fill(p);
      ink.save(); ink.clip(p);
      ink.fillStyle = '#000'; ink.fillRect(x - R * 2, y - R * 2, R * 4, R * 4);
      const gr = ink.createLinearGradient(x - R * 0.7, y - R, x + R * 0.6, y + R);
      gr.addColorStop(0, 'rgba(255,255,255,.06)'); gr.addColorStop(0.45, 'rgba(255,255,255,.3)'); gr.addColorStop(1, 'rgba(255,255,255,.86)');
      ink.fillStyle = gr; ink.fillRect(x - R * 2, y - R * 2, R * 4, R * 4);
      for (let i = 0; i < 26; i++) {
        const u = x + (r() - 0.35) * R * 1.9, v = y + (r() - 0.25) * R * 1.9, q = R * r.range(0.1, 0.26);
        ink.strokeStyle = `rgba(255,255,255,${0.25 + 0.6 * r()})`; ink.lineWidth = r.range(0.8, 2);
        ink.beginPath(); ink.arc(u, v, q, r() * 6, r() * 6 + 3.4); ink.stroke();
      }
      ink.restore();
      ink.strokeStyle = 'rgba(255,255,255,.92)'; ink.lineWidth = 1.7; ink.stroke(p);
    };
    for (let c = 0; c < 4; c++) { /* bushes */
      const x0 = c * 256;
      for (let i = 0; i < 30; i++) {
        const t = i / 29, u = (r() - 0.5), R = r.range(20, 34) * (1 - 0.35 * Math.abs(u) * 2);
        const top = 200 * (1 - Math.pow(Math.abs(u) * 2, 2.4)) * r.range(0.55, 1);
        lump(x0 + 128 + u * 196, clamp(248 - top * (1 - t * 0.85), R + 6, 254 - R * 1.16), R);
      }
    }
    for (let c = 0; c < 4; c++) { /* trees */
      const x0 = c * 256 + 128, base = 508, crown = r.range(120, 150);
      ink.strokeStyle = mask.strokeStyle = 'rgba(255,255,255,.95)';
      for (let i = 0; i < 6; i++) {
        const a = (i / 5 - 0.5) * 1.5 + (r() - 0.5) * 0.3, L = r.range(80, 120);
        for (const g of [ink, mask]) { g.lineWidth = 7 - i * 0.4; g.beginPath(); g.moveTo(x0 + (i - 2.5) * 1.5, base); g.quadraticCurveTo(x0, base - 70, x0 + Math.sin(a) * L, base - 84 - Math.cos(a) * L * 0.7); g.stroke(); }
      }
      for (let i = 0; i < 34; i++) {
        const t = i / 33, a = r() * Math.PI * 2, q = Math.sqrt(r()), R = r.range(18, 32);
        lump(x0 + Math.cos(a) * q * 88, base - 84 - crown * 0.5 + Math.sin(a) * q * crown * 0.48 + t * 14, R);
      }
    }
    ink.globalCompositeOperation = mask.globalCompositeOperation = 'destination-over';
    ink.fillStyle = mask.fillStyle = '#000'; ink.fillRect(0, 0, W, H); mask.fillRect(0, 0, W, H);
    return pack(gl, ink, mask, W, H);
  }

  function signs(gl) {
    const W = 1024, H = 256, ink = pad(W, H), r = rng(3);
    ink.fillStyle = '#000'; ink.fillRect(0, 0, W, H); ink.fillStyle = ink.strokeStyle = '#fff'; ink.textAlign = 'center'; ink.textBaseline = 'middle';
    const words = ['07', 'IX', 'N4', '12', 'A', '39', 'S', '88', 'K2', 'VI', '5', '61', 'E', '20', 'T', '03'];
    words.forEach((w, i) => {
      const x = (i % 8) * 128 + 64, y = (i >> 3) * 128 + 66;
      ink.font = `700 ${w.length > 1 ? 96 : 112}px "Arial Narrow", "Helvetica Neue", Arial, sans-serif`;
      ink.fillText(w, x, y, 104);
      ink.globalCompositeOperation = 'destination-out'; ink.lineWidth = 5; /* stencil bridges and wear */
      ink.beginPath(); ink.moveTo(x - 60, y + 4); ink.lineTo(x + 60, y - 2); ink.stroke();
      ink.lineWidth = 2; for (let k = 0; k < 14; k++) { const u = x + (r() - 0.5) * 110, v = y + (r() - 0.5) * 100; ink.beginPath(); ink.moveTo(u, v); ink.lineTo(u + r() * 16, v - r() * 22); ink.stroke(); }
      ink.globalCompositeOperation = 'source-over';
    });
    ink.globalCompositeOperation = 'destination-over'; ink.fillStyle = '#000'; ink.fillRect(0, 0, W, H);
    return pack(gl, ink, ink, W, H);
  }

  UC.materials = (gl) => ({ paper: paper(gl), strokes: strokes(gl), mist: mist(gl), cast: cast(gl), green: green(gl), signs: signs(gl) });
  UC.equalise = equalise; UC.blurWrap = blurWrap;
}
