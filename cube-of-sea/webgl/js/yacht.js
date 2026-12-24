// A small flybridge motor yacht, built from curves. x points to the bow, y up, z to starboard;
// the waterline is y = 0. One unit is about 5 metres: the hull is 3 units long.

import { clamp, mix, smooth, v3 } from './math.js';

export const PAINT = { hull: 0, house: 1, teak: 2, tan: 3, glass: 4, steel: 5, deck: 6, dark: 7, flag: 8, white: 9 };

// ------------------------------------------------------------------ the lines of the hull
// Shared with the physics, which samples the bottom.

export const STERN = -1.5;
export const LENGTH = 3.0;
/** Half width at the deck edge, s from 0 at the stern to 1 at the bow. */
export const beam = (s) => {
  if (s < 0.42) return 0.465 * (1 - 0.12 * (1 - s / 0.42) ** 2);
  const t = clamp((s - 0.42) / 0.58);
  return 0.465 * Math.pow(Math.max(0, 1 - Math.pow(t, 2.35)), 0.74);
};
export const sheer = (s) => 0.315 + 0.045 * s + 0.15 * s ** 3;
export const chineZ = (s) => beam(s) * (0.92 - 0.44 * s ** 2.4);
export const chineY = (s) => -0.045 + 0.25 * s ** 3.4;
export const keelY = (s) => -0.185 + 0.22 * smooth(0.62, 1.05, s) ** 1.4;
const sheerX = (s) => STERN + LENGTH * s;
const chineX = (s) => STERN + (LENGTH - 0.2) * s;
const keelX = (s) => STERN + (LENGTH - 0.5) * s;

// ------------------------------------------------------------------ mesh building

class Builder {
  constructor() {
    this.p = [];
    this.n = [];
    this.m = [];
    this.i = [];
    this.solid = []; // triangles that count for the distance field
  }

  /** A sheet (u, v) -> point. Normals come from the sheet itself. `flip` turns it inside out. */
  sheet(fn, nu, nv, paint, { flip = false, solid = true, mirror = false } = {}) {
    const base = this.p.length / 3;
    const e = 1e-3;
    for (let j = 0; j <= nv; j++)
      for (let i = 0; i <= nu; i++) {
        const u = i / nu;
        const v = j / nv;
        const p = fn(u, v);
        const du = v3.sub(fn(Math.min(1, u + e), v), fn(Math.max(0, u - e), v));
        const dv = v3.sub(fn(u, Math.min(1, v + e)), fn(u, Math.max(0, v - e)));
        let n = v3.cross(du, dv);
        if (v3.len(n) < 1e-10) {
          // A pinched edge: look a little further in
          const uu = clamp(u, 0.02, 0.98), vv = clamp(v, 0.02, 0.98);
          n = v3.cross(v3.sub(fn(uu + e, vv), fn(uu - e, vv)), v3.sub(fn(uu, vv + e), fn(uu, vv - e)));
        }
        n = v3.norm(n);
        if (flip) n = v3.mul(n, -1);
        this.p.push(...p);
        this.n.push(...n);
        this.m.push(paint);
      }
    for (let j = 0; j < nv; j++)
      for (let i = 0; i < nu; i++) {
        const a = base + j * (nu + 1) + i, b = a + 1, c = a + nu + 1, d = c + 1;
        const t = flip ? [a, c, b, b, c, d] : [a, b, c, b, d, c];
        this.i.push(...t);
        if (solid) this.solid.push(...t);
      }
    if (mirror) this.sheet((u, v) => { const q = fn(u, v); return [q[0], q[1], -q[2]]; }, nu, nv, paint, { flip: !flip, solid });
    return this;
  }

  /** Box with rounded edges; `turn` maps local points into the boat. */
  box(c, h, r, paint, { turn = null, solid = true, k = 3, mirror = false } = {}) {
    r = Math.min(r, h[0], h[1], h[2]);
    const base = this.p.length / 3;
    const rings = [];
    for (let a = 0; a < 2; a++) for (let i = 0; i <= k; i++) rings.push([((a + i / k) * Math.PI) / 2, a ? -1 : 1]);
    const spokes = [];
    for (let a = 0; a < 4; a++) for (let i = 0; i <= k; i++) spokes.push([((a + i / k) * Math.PI) / 2, a === 0 || a === 3 ? 1 : -1, a < 2 ? 1 : -1]);
    spokes.push(spokes[0]);
    for (const [t, sy] of rings)
      for (const [f, sx, sz] of spokes) {
        let n = [Math.sin(t) * Math.cos(f), Math.cos(t), Math.sin(t) * Math.sin(f)];
        let q = [n[0] * r + sx * (h[0] - r), n[1] * r + sy * (h[1] - r), n[2] * r + sz * (h[2] - r)];
        if (turn) {
          q = turn(q);
          n = v3.norm(v3.sub(turn(n), turn([0, 0, 0])));
        }
        this.p.push(...v3.add(c, q));
        this.n.push(...n);
        this.m.push(paint);
      }
    const w = spokes.length;
    for (let j = 0; j < rings.length - 1; j++)
      for (let i = 0; i < w - 1; i++) {
        const a = base + j * w + i, b = a + 1, d = a + w, e = d + 1;
        const t = [a, b, d, b, e, d];
        this.i.push(...t);
        if (solid) this.solid.push(...t);
      }
    // The first and last rings end in the four corners of the flat top and bottom
    for (const row of [0, (rings.length - 1) * w]) {
      const [a, b, d, e] = [0, 1, 2, 3].map((q) => base + row + q * (k + 1));
      const t = [a, b, d, a, d, e];
      this.i.push(...t);
      if (solid) this.solid.push(...t);
    }
    if (mirror) {
      const back = turn ? (q) => { const o = turn([q[0], q[1], -q[2]]); return [o[0], o[1], -o[2]]; } : null;
      this.box([c[0], c[1], -c[2]], h, r, paint, { turn: back, solid, k });
    }
    return this;
  }

  /** Round bar along a list of points. */
  bar(points, r, paint, { sides = 6, mirror = false, closed = false } = {}) {
    const base = this.p.length / 3;
    const n = points.length;
    let side = null;
    for (let i = 0; i < n; i++) {
      const a = points[closed ? (i - 1 + n) % n : Math.max(0, i - 1)];
      const b = points[closed ? (i + 1) % n : Math.min(n - 1, i + 1)];
      const t = v3.norm(v3.sub(b, a));
      if (!side) side = Math.abs(t[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0];
      const x = v3.norm(v3.cross(side, t));
      const y = v3.cross(t, x);
      side = y;
      for (let j = 0; j <= sides; j++) {
        const f = (j / sides) * 2 * Math.PI;
        const d = v3.add(v3.mul(x, Math.cos(f)), v3.mul(y, Math.sin(f)));
        this.p.push(...v3.mad(points[i], d, r));
        this.n.push(...d);
        this.m.push(paint);
      }
    }
    const last = closed ? n : n - 1;
    for (let i = 0; i < last; i++)
      for (let j = 0; j < sides; j++) {
        const a = base + i * (sides + 1) + j, b = a + 1;
        const c = base + ((i + 1) % n) * (sides + 1) + j, d = c + 1;
        this.i.push(a, c, b, b, c, d);
      }
    if (mirror) this.bar(points.map((q) => [q[0], q[1], -q[2]]), r, paint, { sides, closed });
    return this;
  }
}

const curve = (f, n, a = 0, b = 1) => Array.from({ length: n + 1 }, (_, i) => f(mix(a, b, i / n)));
/** Rotation about z (pitch), about a pivot at the origin of the part. */
const pitch = (a) => {
  const c = Math.cos(a), s = Math.sin(a);
  return ([x, y, z]) => [x * c - y * s, x * s + y * c, z];
};

export function buildYacht() {
  const B = new Builder();
  const P = PAINT;
  const at = (x) => clamp((x - STERN) / LENGTH);

  // Hull: bottom, then topsides that flare towards the bow
  B.sheet((s, v) => [mix(keelX(s), chineX(s), v), mix(keelY(s), chineY(s), v) - 0.012 * Math.sin(v * Math.PI), chineZ(s) * v], 56, 6, P.hull, { mirror: true });
  const topside = (s, v) => {
    const e = 0.72 + 1.35 * s * s;
    return [mix(chineX(s), sheerX(s), v ** (1 + 0.5 * s)), mix(chineY(s), sheer(s), v), mix(chineZ(s), beam(s), v ** e)];
  };
  B.sheet(topside, 64, 14, P.hull, { mirror: true });
  // Transom
  B.sheet((u, v) => {
    const z = (u * 2 - 1);
    const y = v < 0.35 ? mix(keelY(0), chineY(0), v / 0.35) : mix(chineY(0), sheer(0), (v - 0.35) / 0.65);
    const w = v < 0.35 ? chineZ(0) * (v / 0.35) : mix(chineZ(0), beam(0), ((v - 0.35) / 0.65) ** 0.72);
    return [STERN, y, z * w];
  }, 8, 20, P.hull, { flip: true });

  // Deck edge: a rounded cap, then the inside of the low bulwark
  const CAP = 0.03;
  const DROP = 0.045;
  const inner = (s) => Math.max(0, beam(s) - CAP);
  B.sheet((s, v) => [sheerX(s), sheer(s) + 0.007 * Math.sin(v * Math.PI), mix(beam(s), inner(s), v)], 64, 3, P.hull, { mirror: true });
  B.sheet((s, v) => [sheerX(s), sheer(s) - DROP * v, inner(s)], 64, 1, P.hull, { mirror: true });
  B.bar(curve((s) => [sheerX(s) + 0.004, sheer(s) - 0.035, beam(s) - 0.002 + 0.006 * (1 - s)], 56, 0, 0.998), 0.009, P.dark, { mirror: true });

  const deckY = (x) => sheer(at(x)) - DROP;
  // Main deck from the cockpit forward: teak side decks and foredeck
  const FRONT = -0.6;
  B.sheet((u, v) => {
    const x = mix(FRONT, 1.485, u);
    return [x, deckY(x) + 0.012 * (1 - (2 * v - 1) ** 2), (1 - 2 * v) * inner(at(x))];
  }, 40, 10, P.teak);
  // Cockpit: sunken teak floor, white walls
  const FLOOR = 0.15;
  B.sheet((u, v) => { const x = mix(-1.46, FRONT, u); return [x, FLOOR, (1 - 2 * v) * (inner(at(x)) - 0.03)]; }, 8, 4, P.teak);
  B.sheet((u, v) => { const x = mix(-1.46, FRONT, u); return [x, mix(FLOOR, sheer(at(x)) - 0.005, v), inner(at(x)) - 0.03 * (1 - v)]; }, 10, 2, P.deck, { mirror: true });
  B.sheet((u, v) => [FRONT, mix(FLOOR, deckY(FRONT), v), (2 * u - 1) * inner(at(FRONT))], 4, 1, P.deck, { flip: false });
  B.sheet((u, v) => [-1.46, mix(FLOOR, sheer(0), v), (1 - 2 * u) * inner(0)], 4, 1, P.deck);
  B.box([-1.48, sheer(0) + 0.0, 0], [0.022, 0.012, 0.4], 0.01, P.hull);
  // Sofa across the stern, table, steps
  B.box([-1.365, FLOOR + 0.045, 0], [0.075, 0.045, 0.29], 0.015, P.white);
  B.box([-1.365, FLOOR + 0.105, -0.145], [0.075, 0.022, 0.14], 0.02, P.tan);
  B.box([-1.365, FLOOR + 0.105, 0.145], [0.075, 0.022, 0.14], 0.02, P.tan);
  B.box([-1.435, FLOOR + 0.165, -0.145], [0.02, 0.055, 0.138], 0.018, P.tan, { turn: pitch(0.16) });
  B.box([-1.435, FLOOR + 0.165, 0.145], [0.02, 0.055, 0.138], 0.018, P.tan, { turn: pitch(0.16) });
  B.box([-1.12, FLOOR + 0.125, 0], [0.085, 0.009, 0.15], 0.009, P.teak);
  B.bar([[-1.12, FLOOR, 0], [-1.12, FLOOR + 0.12, 0]], 0.014, P.steel);

  // Swim platform
  B.box([-1.64, 0.062, 0], [0.16, 0.018, 0.37], 0.016, P.white);
  B.box([-1.645, 0.0815, 0], [0.14, 0.0035, 0.345], 0.0035, P.teak);
  B.bar([[-1.79, 0.06, 0.12], [-1.81, 0.0, 0.12], [-1.81, -0.12, 0.12]], 0.006, P.steel);
  B.bar([[-1.79, 0.06, 0.2], [-1.81, 0.0, 0.2], [-1.81, -0.12, 0.2]], 0.006, P.steel);

  // Deckhouse: one loft from the aft doors to the foot of the windscreen
  const HX0 = -0.62;
  const HX1 = 0.8;
  const ROOF = 0.775;
  const houseTop = (x) => {
    const k = clamp((x - 0.14) / (HX1 - 0.14));
    return mix(ROOF - 0.012 * k, deckY(x) + 0.012, k ** 1.28);
  };
  const houseW = (x) => 0.345 * Math.pow(clamp(1 - Math.pow(clamp((x + 0.1) / (HX1 + 0.105)), 3.2)), 0.55);
  const house = (u, v) => {
    const x = mix(HX0, HX1, u ** 0.9);
    const y0 = deckY(x) - 0.01;
    const y1 = houseTop(x);
    const w0 = houseW(x);
    const lean = 0.80 + 0.12 * smooth(0.1, HX1, x);
    const w1 = w0 * lean;
    const r = Math.min(0.055, (y1 - y0) * 0.45, w1 * 0.5);
    // Round the section: side, corner, roof
    const side = Math.hypot(w0 - w1, y1 - r - y0);
    const roof = w1 - r;
    const arc = (r * Math.PI) / 2;
    const total = side + arc + roof;
    const t = Math.abs(2 * v - 1) * total; // 0 at the ridge
    const sgn = v < 0.5 ? 1 : -1;
    let y, z;
    if (t < roof) {
      z = t;
      y = y1 + 0.012 * (1 - (t / Math.max(roof, 1e-4)) ** 2) * (1 - clamp((x - 0.2) / 0.4));
    } else if (t < roof + arc) {
      const a = (t - roof) / Math.max(r, 1e-5);
      z = roof + r * Math.sin(a);
      y = y1 - r + r * Math.cos(a);
    } else {
      const k = (t - roof - arc) / Math.max(side, 1e-5);
      z = mix(w1, w0, k);
      y = mix(y1 - r, y0, k);
    }
    return [x, y, sgn * z];
  };
  B.sheet(house, 54, 44, P.house, { flip: false });
  // Glass doors to the cockpit
  B.sheet((u, v) => {
    const y = mix(FLOOR, ROOF - 0.01, v);
    const w = y < deckY(HX0) ? 0.33 : mix(houseW(HX0), houseW(HX0) * 0.8, (y - deckY(HX0)) / (ROOF - deckY(HX0)));
    return [HX0, y, (2 * u - 1) * w];
  }, 2, 14, P.glass);
  for (const z of [-0.3, -0.1, 0.1, 0.3]) B.bar([[HX0 - 0.004, FLOOR, z], [HX0 - 0.004, ROOF - 0.02, z * 0.86]], 0.008, P.white);

  // Flybridge deck, reaching out over the cockpit
  const slab = (x0, x1, w, y, h, paint, tip = 0.12) => {
    const wide = (x) => w * Math.pow(clamp(1 - Math.pow(Math.abs((x - (x0 + x1) / 2) / ((x1 - x0) / 2)), 5)), tip);
    const across = (u, v, yy) => { const x = mix(x0, x1, u); return [x, yy, (1 - 2 * v) * wide(x)]; };
    B.sheet((u, v) => across(u, v, y + h), 26, 6, paint);
    B.sheet((u, v) => across(u, v, y), 26, 6, P.white, { flip: true });
    B.sheet((u, v) => { const q = across(u, 0, 0); return [q[0], y + h * v, q[2]]; }, 26, 1, P.white, { mirror: true });
  };
  slab(-1.16, 0.2, 0.33, ROOF - 0.008, 0.034, P.teak);
  B.bar([[-1.08, sheer(at(-1.08)), 0.375], [-0.98, ROOF, 0.27]], 0.013, P.white, { mirror: true, sides: 8 });
  // Coaming around the flybridge, taller and raked at the front
  const FY = ROOF + 0.026;
  const rim = (t) => { // plan curve: 0 at the aft port corner, 1 at the aft starboard corner
    const a = mix(-1, 1, t);
    const q = Math.abs(a);
    const sg = Math.sign(a) || 1;
    const x = q > 0.42 ? mix(0.13, -0.66, (q - 0.42) / 0.58) : 0.13 + 0.1 * Math.cos((q / 0.42) * Math.PI / 2);
    const z = q > 0.42 ? mix(0.285, 0.3, (q - 0.42) / 0.58) : 0.285 * Math.sin((q / 0.42) * Math.PI / 2);
    return { x, z: z * sg, h: mix(0.115, 0.06, smooth(0.35, 1, q)) };
  };
  B.sheet((u, v) => { const r = rim(u); const o = 0.03 * v; return [r.x - o * 1.4, FY + r.h * v, r.z * (1 - 0.06 * v)]; }, 60, 3, P.house, { flip: true });
  B.sheet((u, v) => { const r = rim(u); return [r.x - 0.042 - 0.02 * (r.x > 0 ? 1 : 0), FY + r.h * v, r.z * 0.88]; }, 60, 2, P.white);
  B.sheet((u, v) => { const r = rim(u); return [mix(r.x - 0.042, r.x - 0.042 - 0.02 * (r.x > 0 ? 1 : 0), v), FY + r.h, r.z * mix(0.94, 0.88, v)]; }, 60, 1, P.white);
  // Smoked screen on top of it
  B.sheet((u, v) => { const r = rim(mix(0.17, 0.83, u)); const tall = 0.085 * smooth(0, 0.16, u) * smooth(1, 0.84, u) + 0.004; return [r.x - 0.05 - 0.075 * v, FY + r.h + tall * v, r.z * (0.92 - 0.05 * v)]; }, 40, 3, P.glass, { solid: false });
  B.sheet((u, v) => { const r = rim(mix(0.17, 0.83, u)); const tall = 0.085 * smooth(0, 0.16, u) * smooth(1, 0.84, u) + 0.004; return [r.x - 0.054 - 0.075 * v, FY + r.h + tall * v, r.z * (0.91 - 0.05 * v)]; }, 40, 3, P.glass, { flip: true, solid: false });
  // Helm, seats, sun lounge
  B.box([-0.01, FY + 0.062, 0.1], [0.045, 0.062, 0.1], 0.02, P.white, { turn: pitch(0.2) });
  B.bar(curve((t) => [-0.075 - 0.012 * Math.cos(t * 6.2832), FY + 0.125 + 0.026 * Math.sin(t * 6.2832), 0.1 + 0.036 * Math.cos(t * 6.2832)], 16), 0.0045, P.dark, { closed: true });
  B.box([-0.2, FY + 0.05, 0.1], [0.05, 0.018, 0.09], 0.016, P.tan);
  B.box([-0.2, FY + 0.018, 0.1], [0.04, 0.02, 0.07], 0.008, P.white);
  B.box([-0.25, FY + 0.105, 0.1], [0.016, 0.05, 0.09], 0.015, P.tan, { turn: pitch(0.14) });
  B.box([-0.2, FY + 0.03, -0.17], [0.2, 0.03, 0.07], 0.012, P.white);
  B.box([-0.2, FY + 0.072, -0.16], [0.195, 0.017, 0.062], 0.016, P.tan);
  B.box([-0.2, FY + 0.115, -0.235], [0.195, 0.045, 0.016], 0.015, P.tan);
  B.box([-0.55, FY + 0.03, 0], [0.07, 0.03, 0.22], 0.012, P.white);
  B.box([-0.55, FY + 0.072, 0.11], [0.066, 0.017, 0.105], 0.016, P.tan);
  B.box([-0.55, FY + 0.072, -0.11], [0.066, 0.017, 0.105], 0.016, P.tan);
  B.box([-0.38, FY + 0.09, 0.04], [0.06, 0.007, 0.08], 0.006, P.teak);
  B.bar([[-0.38, FY, 0.04], [-0.38, FY + 0.09, 0.04]], 0.01, P.steel);
  // Rail around the after end
  const railAft = [[-0.66, FY + 0.06, 0.3], [-0.72, FY + 0.1, 0.305], [-1.02, FY + 0.1, 0.3], [-1.1, FY + 0.1, 0.24], [-1.12, FY + 0.1, 0]];
  B.bar(railAft, 0.006, P.steel, { mirror: true });
  for (const [x, z] of [[-0.8, 0.303], [-0.95, 0.302], [-1.09, 0.25], [-1.12, 0.09]]) B.bar([[x, FY, z], [x, FY + 0.1, z]], 0.005, P.steel, { mirror: true });

  // Hardtop on raked struts, with radar and aerials
  const TOP = 1.155;
  const tw = (x) => 0.29 * Math.pow(clamp(1 - Math.pow(Math.abs((x + 0.32) / 0.4), 4)), 0.22);
  B.sheet((u, v) => { const x = mix(-0.72, 0.08, u); return [x, TOP + 0.03 + 0.022 * (1 - (2 * v - 1) ** 2) * (1 - ((x + 0.32) / 0.4) ** 2), (1 - 2 * v) * tw(x)]; }, 28, 12, P.white);
  B.sheet((u, v) => { const x = mix(-0.72, 0.08, u); return [x, TOP, (1 - 2 * v) * tw(x) * 0.97]; }, 28, 4, P.white, { flip: true });
  B.sheet((u, v) => { const x = mix(-0.72, 0.08, u); return [x, TOP + 0.03 * v, tw(x) * mix(0.97, 1, Math.sin(v * 1.57))]; }, 28, 3, P.white, { mirror: true });
  B.bar([[-0.02, FY + 0.1, 0.265], [-0.1, TOP + 0.005, 0.235]], 0.011, P.white, { mirror: true, sides: 8 });
  B.bar([[-0.72, FY + 0.04, 0.285], [-0.58, TOP + 0.005, 0.24]], 0.013, P.white, { mirror: true, sides: 8 });
  B.box([-0.4, TOP + 0.077, 0], [0.062, 0.026, 0.062], 0.026, P.white, { k: 5 });
  B.bar([[-0.56, TOP + 0.03, 0.12], [-0.64, TOP + 0.38, 0.13]], 0.0035, P.white);
  B.bar([[-0.56, TOP + 0.03, -0.12], [-0.64, TOP + 0.32, -0.13]], 0.0035, P.white);

  // Foredeck: sun pads, hatch, windlass
  const fd = (x) => deckY(x) + 0.012;
  const fall = Math.atan2(fd(1.12) - fd(0.82), 0.3);
  for (const z of [-0.088, 0.088]) {
    B.box([0.955, fd(0.955) + 0.026, z], [0.135, 0.02, 0.08], 0.018, P.tan, { turn: pitch(fall) });
    B.box([0.835, fd(0.835) + 0.056, z], [0.032, 0.018, 0.078], 0.017, P.tan, { turn: pitch(fall + 0.35) });
  }
  B.box([1.19, fd(1.19) + 0.006, 0], [0.045, 0.008, 0.045], 0.007, P.glass, { turn: pitch(fall) });
  B.box([1.34, fd(1.34) + 0.016, 0], [0.028, 0.016, 0.018], 0.012, P.steel, { turn: pitch(fall) });
  B.bar([[1.36, fd(1.36) + 0.016, 0], [1.5, sheer(1) + 0.014, 0], [1.525, sheer(1) - 0.02, 0]], 0.008, P.steel);

  // Bow rail
  const rail = (s, h) => [sheerX(s) - 0.012 - 0.012 * s, sheer(s) + h, Math.max(0, beam(s) - 0.016)];
  const start = 0.6;
  const top = [rail(start - 0.035, 0.006), ...curve((s) => rail(s, 0.125), 30, start, 0.9985)];
  B.bar(top, 0.0062, P.steel, { mirror: true });
  B.bar(curve((s) => rail(s, 0.065), 30, start + 0.01, 0.9985), 0.0032, P.steel, { mirror: true });
  for (let i = 0; i <= 6; i++) {
    const s = mix(start + 0.05, 0.985, i / 6);
    B.bar([rail(s, 0), rail(s, 0.125)], 0.0048, P.steel, { mirror: true });
  }
  // Cleats and stern flag
  for (const s of [0.08, 0.47, 0.9]) B.bar([[sheerX(s) - 0.03, sheer(s) + 0.016, beam(s) - 0.018], [sheerX(s) + 0.03, sheer(s) + 0.016, beam(s) - 0.018 - 0.01 * s]], 0.006, P.steel, { mirror: true });
  B.bar([[-1.49, sheer(0), 0.2], [-1.6, sheer(0) + 0.27, 0.2]], 0.005, P.steel);
  const flag = (u, v) => [-1.603 - 0.2 * u + 0.036 * v, sheer(0) + 0.265 - 0.11 * v - 0.06 * u * u, 0.2 + 0.028 * Math.sin(u * 6) * u];
  B.sheet(flag, 14, 5, P.flag, { solid: false });
  B.sheet(flag, 14, 5, P.flag, { flip: true, solid: false });

  // Wind every triangle the way its normals point
  for (const list of [B.i, B.solid])
    for (let t = 0; t < list.length; t += 3) {
      const [a, b, c] = [list[t] * 3, list[t + 1] * 3, list[t + 2] * 3];
      const u = [0, 1, 2].map((k) => B.p[b + k] - B.p[a + k]);
      const w = [0, 1, 2].map((k) => B.p[c + k] - B.p[a + k]);
      const n = [0, 1, 2].map((k) => B.n[a + k] + B.n[b + k] + B.n[c + k]);
      if (v3.dot(v3.cross(u, w), n) < 0) [list[t + 1], list[t + 2]] = [list[t + 2], list[t + 1]];
    }

  return {
    position: new Float32Array(B.p),
    normal: new Float32Array(B.n),
    paint: new Float32Array(B.m),
    index: new Uint32Array(B.i),
    solid: new Uint32Array(B.solid),
  };
}

// ------------------------------------------------------------------ distance field

/** Signed distance to the solid parts on a grid: exact near the surface, spread outwards from there. */
export function bakeField(mesh, cell = 0.034) {
  const min = [-1.9, -0.29, -0.6];
  const dim = [Math.ceil(3.54 / cell), Math.ceil(1.62 / cell), Math.ceil(1.2 / cell)];
  const size = dim.map((d) => d * cell);
  const [nx, ny, nz] = dim;
  const n = nx * ny * nz;
  const dist = new Float32Array(n).fill(1e9);
  const near = new Float32Array(n * 3);
  const P = mesh.position;
  const band = 2.3 * cell;
  const cellAt = (v, k) => (v - min[k]) / cell - 0.5; // texel centres
  for (let t = 0; t < mesh.solid.length; t += 3) {
    const a = mesh.solid[t] * 3, b = mesh.solid[t + 1] * 3, c = mesh.solid[t + 2] * 3;
    const lo = [0, 0, 0], hi = [0, 0, 0];
    for (let k = 0; k < 3; k++) {
      lo[k] = Math.max(0, Math.ceil(cellAt(Math.min(P[a + k], P[b + k], P[c + k]) - band, k)));
      hi[k] = Math.min(dim[k] - 1, Math.floor(cellAt(Math.max(P[a + k], P[b + k], P[c + k]) + band, k)));
    }
    for (let z = lo[2]; z <= hi[2]; z++)
      for (let y = lo[1]; y <= hi[1]; y++)
        for (let x = lo[0]; x <= hi[0]; x++) {
          const px = min[0] + (x + 0.5) * cell, py = min[1] + (y + 0.5) * cell, pz = min[2] + (z + 0.5) * cell;
          const q = closest(P, a, b, c, px, py, pz);
          const d = (q[0] - px) ** 2 + (q[1] - py) ** 2 + (q[2] - pz) ** 2;
          const i = (z * ny + y) * nx + x;
          if (d < dist[i]) {
            dist[i] = d;
            near[i * 3] = q[0];
            near[i * 3 + 1] = q[1];
            near[i * 3 + 2] = q[2];
          }
        }
  }
  // Hand the nearest point on from cell to cell, sweeping both ways
  const pass = (dir) => {
    const go = (len) => (dir > 0 ? [0, len, 1] : [len - 1, -1, -1]);
    const [z0, z1, zs] = go(nz), [y0, y1, ys] = go(ny), [x0, x1, xs] = go(nx);
    for (let z = z0; z !== z1; z += zs)
      for (let y = y0; y !== y1; y += ys)
        for (let x = x0; x !== x1; x += xs) {
          const i = (z * ny + y) * nx + x;
          const px = min[0] + (x + 0.5) * cell, py = min[1] + (y + 0.5) * cell, pz = min[2] + (z + 0.5) * cell;
          const look = (j) => {
            if (dist[j] > 1e8) return;
            const d = (near[j * 3] - px) ** 2 + (near[j * 3 + 1] - py) ** 2 + (near[j * 3 + 2] - pz) ** 2;
            if (d < dist[i]) {
              dist[i] = d;
              near[i * 3] = near[j * 3];
              near[i * 3 + 1] = near[j * 3 + 1];
              near[i * 3 + 2] = near[j * 3 + 2];
            }
          };
          if (x - xs >= 0 && x - xs < nx) look(i - xs);
          if (y - ys >= 0 && y - ys < ny) look(i - ys * nx);
          if (z - zs >= 0 && z - zs < nz) look(i - zs * nx * ny);
        }
  };
  for (let k = 0; k < 2; k++) {
    pass(1);
    pass(-1);
  }
  // Whatever the outside air cannot reach is inside
  const wall = (0.72 * cell) ** 2;
  const out = new Uint8Array(n);
  const queue = [0];
  out[0] = 1;
  while (queue.length) {
    const i = queue.pop();
    const x = i % nx, y = Math.floor(i / nx) % ny, z = Math.floor(i / (nx * ny));
    const visit = (ok, j) => {
      if (ok && !out[j] && dist[j] > wall) {
        out[j] = 1;
        queue.push(j);
      }
    };
    visit(x > 0, i - 1);
    visit(x < nx - 1, i + 1);
    visit(y > 0, i - nx);
    visit(y < ny - 1, i + nx);
    visit(z > 0, i - nx * ny);
    visit(z < nz - 1, i + nx * ny);
  }
  const data = new Float32Array(n);
  for (let i = 0; i < n; i++) data[i] = (out[i] || dist[i] <= wall ? 1 : -1) * Math.sqrt(dist[i]) - 0.009;
  return { data, dim, min, size };
}

/** Closest point on triangle abc to p. */
function closest(P, a, b, c, px, py, pz) {
  const ax = P[a], ay = P[a + 1], az = P[a + 2];
  const abx = P[b] - ax, aby = P[b + 1] - ay, abz = P[b + 2] - az;
  const acx = P[c] - ax, acy = P[c + 1] - ay, acz = P[c + 2] - az;
  const apx = px - ax, apy = py - ay, apz = pz - az;
  const d1 = abx * apx + aby * apy + abz * apz, d2 = acx * apx + acy * apy + acz * apz;
  if (d1 <= 0 && d2 <= 0) return [ax, ay, az];
  const bpx = apx - abx, bpy = apy - aby, bpz = apz - abz;
  const d3 = abx * bpx + aby * bpy + abz * bpz, d4 = acx * bpx + acy * bpy + acz * bpz;
  if (d3 >= 0 && d4 <= d3) return [P[b], P[b + 1], P[b + 2]];
  const vc = d1 * d4 - d3 * d2;
  if (vc <= 0 && d1 >= 0 && d3 <= 0) {
    const v = d1 / (d1 - d3 || 1e-12);
    return [ax + abx * v, ay + aby * v, az + abz * v];
  }
  const cpx = apx - acx, cpy = apy - acy, cpz = apz - acz;
  const d5 = abx * cpx + aby * cpy + abz * cpz, d6 = acx * cpx + acy * cpy + acz * cpz;
  if (d6 >= 0 && d5 <= d6) return [P[c], P[c + 1], P[c + 2]];
  const vb = d5 * d2 - d1 * d6;
  if (vb <= 0 && d2 >= 0 && d6 <= 0) {
    const w = d2 / (d2 - d6 || 1e-12);
    return [ax + acx * w, ay + acy * w, az + acz * w];
  }
  const va = d3 * d6 - d5 * d4;
  if (va <= 0 && d4 - d3 >= 0 && d5 - d6 >= 0) {
    const w = (d4 - d3) / (d4 - d3 + (d5 - d6) || 1e-12);
    return [ax + abx + (acx - abx) * w, ay + aby + (acy - aby) * w, az + abz + (acz - abz) * w];
  }
  const k = 1 / (va + vb + vc || 1e-12);
  const v = vb * k, w = vc * k;
  return [ax + abx * v + acx * w, ay + aby * v + acy * w, az + abz * v + acz * w];
}
