/* ---------------------------------------------------------------------------
   lettering.js : the draughtsman's own hand
   A single-stroke alphabet, the kind used in title blocks. No two letters come
   out quite the same, and each can be drawn on stroke by stroke.
--------------------------------------------------------------------------- */
/* chance that comes out the same for the same seed (mulberry32) */
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6D2B79F5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/* cap height is 10, y runs up. A stroke that starts with 1 is a curve. */
const G = {
  A: [7, [0, 0, 0, 3.4, 10.2], [0, 3.3, 10, 7, 0], [0, 1.1, 3.2, 6.1, 3.4]],
  B: [6, [0, 0.6, 10, 0.6, 0], [1, 0.4, 9.9, 3, 10, 4.8, 8.6, 4.3, 6.3, 0.7, 4.7], [1, 0.7, 4.8, 4.5, 4.8, 6, 2.6, 4.2, 0.2, 0.4, 0]],
  C: [7.8, [1, 7.6, 8.2, 5.6, 9.9, 3, 9.7, 0.8, 7.4, 0.3, 4.4, 1.7, 1.2, 4.4, -0.1, 7.7, 1.7]],
  D: [7.6, [0, 0.6, 10, 0.6, 0], [1, 0.3, 9.9, 3.4, 9.9, 6.8, 8, 7.6, 4.9, 6.3, 1.6, 3.2, 0.1, 0.3, 0]],
  E: [5.2, [0, 0.6, 10, 0.6, 0], [0, 0.3, 9.9, 5, 10], [0, 0.6, 4, 4.2, 4.1], [0, 0.4, 0, 5.3, 0.1]],
  F: [4.9, [0, 0.6, 10, 0.6, 0], [0, 0.3, 9.9, 5, 10], [0, 0.6, 4.2, 4, 4.3]],
  G: [8, [1, 7.5, 8.4, 5.4, 9.9, 2.8, 9.6, 0.7, 7.2, 0.3, 4.2, 1.8, 1, 4.6, -0.1, 7.5, 1.3], [0, 4.9, 4, 7.7, 4.1, 7.6, 0.4]],
  H: [7.4, [0, 0.5, 10, 0.5, 0], [0, 7, 10, 6.9, 0], [0, 0.5, 3.9, 7, 4.1]],
  I: [1, [0, 0.5, 10, 0.5, 0]],
  J: [4.6, [1, 4.2, 10, 4.2, 3, 3.2, 0.4, 1.2, 0.2, 0.1, 1.6]],
  K: [6.3, [0, 0.6, 10, 0.6, 0], [0, 6, 10, 0.8, 3.7], [0, 2.3, 5.3, 6.4, 0]],
  L: [4.8, [0, 0.6, 10, 0.5, 0, 5, 0.1]],
  M: [8.6, [0, 0.4, 0, 1.2, 10], [0, 1.2, 10, 4.3, 2.2], [0, 4.3, 2.2, 7.5, 10], [0, 7.5, 10, 8.3, 0]],
  N: [7.4, [0, 0.5, 0, 0.5, 10], [0, 0.4, 10, 7, 0], [0, 7, 0, 7, 10]],
  O: [8.6, [1, 4.4, 10, 1.7, 9, 0.2, 5.4, 1.3, 1.6, 4.4, 0, 7.5, 1.3, 8.5, 5, 7, 8.8, 4, 10.1]],
  P: [5.4, [0, 0.6, 10, 0.6, 0], [1, 0.3, 9.9, 3.4, 10, 5.4, 8.2, 4.9, 5.4, 2.8, 4, 0.6, 3.9]],
  Q: [8.9, [1, 4.4, 10, 1.7, 9, 0.2, 5.4, 1.3, 1.6, 4.4, 0, 7.5, 1.3, 8.5, 5, 7, 8.8, 4, 10.1], [0, 5.3, 2.6, 8.9, -0.9]],
  R: [6.1, [0, 0.6, 10, 0.6, 0], [1, 0.3, 9.9, 3.3, 10, 5.2, 8.2, 4.7, 5.5, 2.7, 4.2, 0.6, 4.1], [0, 2.6, 4.2, 6.1, 0]],
  S: [5.3, [1, 4.9, 8.8, 3.4, 10, 1.4, 9.6, 0.6, 7.9, 1.8, 6, 4, 4.4, 5.1, 2.4, 3.9, 0.4, 1.7, 0, 0.1, 1.5]],
  T: [6.4, [0, 0, 9.9, 6.6, 10.1], [0, 3.3, 10, 3.2, 0]],
  U: [7.2, [1, 0.5, 10, 0.5, 4, 1.4, 1, 3.7, 0, 6, 1, 6.9, 4, 6.9, 10]],
  V: [6.9, [0, 0, 10, 3.5, 0], [0, 3.4, 0, 7, 10]],
  W: [10, [0, 0, 10, 2.5, 0], [0, 2.5, 0, 5, 8], [0, 5, 8, 7.6, 0], [0, 7.6, 0, 10, 10]],
  X: [6.7, [0, 0.2, 10, 6.7, 0], [0, 6.6, 10, 0, 0]],
  Y: [6.7, [0, 0, 10, 3.4, 4.4], [0, 6.8, 10, 3.4, 4.4, 3.3, 0]],
  Z: [6.1, [0, 0.3, 9.9, 6, 10], [0, 6, 10, 0, 0], [0, 0, 0, 6.2, 0.1]],
  0: [6.6, [1, 3.4, 10, 0.9, 8.4, 0.2, 5, 1, 1.4, 3.3, 0, 5.7, 1.5, 6.5, 5, 5.6, 8.6, 3, 10.1]],
  1: [2.6, [0, 0.2, 7.8, 2.2, 10, 2.1, 0]],
  2: [5.7, [1, 0.4, 8, 2, 10, 4.4, 9.6, 5, 7.4, 3.4, 4, 0.2, 0], [0, 0.2, 0, 5.8, 0.1]],
  3: [5.4, [1, 0.5, 9, 2.6, 10, 4.6, 8.8, 4.2, 6.4, 2, 5.4], [1, 2, 5.4, 4.8, 4.6, 5.3, 2.2, 3.4, 0.1, 0.2, 1.1]],
  4: [6, [0, 4.4, 0, 4.5, 10, 0, 3, 6.2, 3.1]],
  5: [5.4, [0, 4.9, 10, 1.1, 9.9, 0.7, 5.4], [1, 0.7, 5.4, 3, 6.1, 5.2, 4.4, 4.8, 1.4, 2.6, 0, 0.1, 1]],
  6: [5.6, [1, 4.4, 10, 1.6, 7, 0.3, 3.4, 1.4, 0.4, 3.8, 0.2, 5.4, 2.4, 4.4, 4.8, 2, 4.8, 0.5, 3]],
  7: [5.6, [0, 0, 9.9, 5.8, 10, 2, 0]],
  8: [5.6, [1, 2.8, 5.4, 0.9, 7, 1.2, 9.4, 3.2, 10, 4.9, 8.6, 4.2, 6.2, 1.4, 4.4, 0.3, 2, 1.8, 0.1, 4.2, 0.4, 5.4, 2.4, 4.2, 4.6, 2.6, 5.4]],
  9: [5.6, [1, 5, 7, 3.6, 5, 1.4, 5.2, 0.3, 7.4, 1.6, 9.8, 4, 9.8, 5.2, 7.6, 4.6, 3.6, 1.8, 0]],
  '-': [3.6, [0, 0.2, 4.6, 3.6, 4.7]], '.': [0.8, [0, 0.2, 0.1, 0.6, 0.3]], ',': [1, [0, 0.8, 0.4, 0.1, -1.7]], "'": [0.9, [0, 0.7, 10.2, 0.4, 7.9]],
  ':': [0.8, [0, 0.2, 1.8, 0.6, 2], [0, 0.2, 6, 0.6, 6.2]], '?': [4.8, [1, 0.3, 8.2, 1.6, 9.9, 4, 9.6, 4.8, 7.6, 3.4, 5.4, 2.3, 4.2, 2.2, 2.8], [0, 2, 0.1, 2.4, 0.3]],
  '<': [7, [0, 7, 5, 0.4, 5], [0, 3.2, 8, 0.2, 5, 3.1, 2]], '>': [7, [0, 0, 5, 6.6, 5], [0, 3.8, 8, 6.8, 5, 3.9, 2]], '/': [4, [0, 0, -0.6, 4, 10.6]], '&': [6.6, [1, 6.4, 4, 4.4, 0.8, 2, 0, 0.3, 1.8, 1.6, 4.2, 4, 6.8, 3.8, 9.2, 2.3, 9.9, 1.2, 8.2, 2.8, 5, 6.6, 0]],
};
/* pairs that would leave a hole between them */
const KERN = { AT: -1.6, TA: -1.6, AV: -1.6, VA: -1.6, AY: -1.6, YA: -1.6, AW: -1.2, LT: -1.8, LY: -1.8, TO: -0.7, OT: -0.7, YO: -0.8, FA: -1.4, PA: -1.6, TY: 0.2, RY: -0.5, CI: 0.3 };

const NS = 'http://www.w3.org/2000/svg';
let serial = 1;

/* returns {w, strokes:[{d, len}]} in units where the cap height is `h` */
function write(text, h, o = {}) {
  const r = rng(o.seed ?? 9000 + 37 * serial++), k = h / 10, strokes = [], slant = o.slant ?? 0.07, loose = o.loose ?? 1, gap = o.gap ?? 2.5; let x = 0, prev = '';
  for (const c of text.toUpperCase()) {
    if (c === ' ') { x += 4.6 + gap; prev = ''; continue; }
    const g = G[c]; if (!g) continue; x += (KERN[prev + c] || 0); const lift = (r() - 0.5) * 0.36 * loose, sz = 1 + (r() - 0.5) * 0.05 * loose;
    for (let i = 1; i < g.length; i++) {
      const s = g[i], P = []; for (let j = 1; j < s.length; j += 2) { const u = (s[j] + (r() - 0.5) * 0.34 * loose) * sz, v = (s[j + 1] + (r() - 0.5) * 0.34 * loose) * sz + lift; P.push([(x + u + v * slant) * k, (11.3 - v) * k]); }
      let d = `M${P[0].map((q) => q.toFixed(2)).join(' ')}`, len = 0;
      for (let j = 0; j < P.length - 1; j++) {
        const a = P[Math.max(0, j - 1)], b = P[j], e = P[j + 1], f = P[Math.min(P.length - 1, j + 2)], l = Math.hypot(e[0] - b[0], e[1] - b[1]); len += l * (s[0] ? 1.06 : 1);
        let q; if (s[0]) q = [b[0] + (e[0] - a[0]) / 6, b[1] + (e[1] - a[1]) / 6, e[0] - (f[0] - b[0]) / 6, e[1] - (f[1] - b[1]) / 6, e[0], e[1]];
        else { const bow = (r() - 0.5) * 0.05 * loose, nx = -(e[1] - b[1]) * bow, ny = (e[0] - b[0]) * bow; q = [b[0] + (e[0] - b[0]) * 0.33 + nx, b[1] + (e[1] - b[1]) * 0.33 + ny, b[0] + (e[0] - b[0]) * 0.67 + nx, b[1] + (e[1] - b[1]) * 0.67 + ny, e[0], e[1]]; }
        d += 'C' + q.map((v) => v.toFixed(2)).join(' ');
      }
      strokes.push({ d, len });
    }
    x += g[0] + gap; prev = c;
  }
  return { w: (x - gap + 1) * k, h: h * 1.36, strokes };
}

/* put lettering in an element. The words themselves stay readable to a
   screen reader through the element's own label. */
export function letter(el, text, h, o = {}) {
  const m = write(text, h, o), svg = document.createElementNS(NS, 'svg'), W = Math.ceil(m.w + 2), H = Math.ceil(m.h);
  svg.setAttribute('viewBox', `-1 0 ${W} ${H}`); svg.setAttribute('width', W); svg.setAttribute('height', H); svg.setAttribute('aria-hidden', 'true'); svg.setAttribute('class', 'hand');
  const wd = (o.weight ?? 0.105) * h, pen = (d, w, a, cls) => { const p = document.createElementNS(NS, 'path'); p.setAttribute('d', d); p.setAttribute('stroke-width', w.toFixed(2)); p.setAttribute('stroke-opacity', a); if (cls) p.setAttribute('class', cls); svg.appendChild(p); return p; };
  let t = o.delay ?? 0; const speed = o.speed ?? 260;
  for (const s of m.strokes) {
    const p = pen(s.d, wd, 0.9);
    if (o.draw) { const T = Math.max(0.05, s.len / speed); p.setAttribute('pathLength', 1); p.style.strokeDasharray = '1 1.2'; p.style.strokeDashoffset = 1.05; p.style.animation = `pen ${T.toFixed(3)}s linear ${t.toFixed(3)}s forwards`; t += T + 0.018; }
  }
  if (o.twice) { const again = write(text, h, { ...o, loose: (o.loose ?? 1) * 1.1, seed: (o.seed ?? 1) + 5 }); for (const s of again.strokes) { const p = pen(s.d, wd * 0.55, 0.42); if (o.draw) { p.setAttribute('pathLength', 1); p.style.strokeDasharray = '1 1.2'; p.style.strokeDashoffset = 1.05; p.style.animation = `pen .5s linear ${t.toFixed(3)}s forwards`; } } }
  el.replaceChildren(svg); return t;
}
