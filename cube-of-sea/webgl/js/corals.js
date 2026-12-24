// Corals, sponges, anemones, starfish and palms. Each model is about one unit in radius and stands on y = 0.
//
// Their colours are only mixed when they are planted: the red of a corner says how far it is from the colour of the
// body (0) to that of the tips (1), and the green how much light and dark the model has by itself. The four
// numbers for the rig are: how far it sways, its phase, the pattern of the skin (see PATTERN) and how fine that is.

import { clamp, mix, rng, smooth, v3 } from './math.js';
import { noise } from './terrain.js';
import { Shape } from './shape.js';

const { PI, abs, cos, hypot, max, min, sin, sqrt } = Math;

/** Skins that thing-shaders.js knows how to draw on corals. */
export const PATTERN = { knobs: 0, maze: 1, stars: 2, ribs: 3, smooth: 4, leaf: 5, wood: 6 };

const UP = [0, 1, 0];
const paint = (t, shade = 1, open = 1) => [clamp(t), clamp(shade), 0, open];

/** Turns a direction by an angle away from itself, to a side given by another angle. */
function veer(d, tilt, round) {
  const x = v3.norm(v3.cross(abs(d[1]) > 0.9 ? [1, 0, 0] : UP, d)), y = v3.cross(d, x);
  const s = v3.add(v3.mul(x, cos(round)), v3.mul(y, sin(round)));
  return v3.norm(v3.add(v3.mul(d, cos(tilt)), v3.mul(s, sin(tilt))));
}

// ---------------------------------------------------------------- branching corals

/** Staghorn: a thicket of tapering horns with pale tips. */
function staghorn(seed, few, { stems = 8, forks = 2, thick = 0.070, lean = 0.75, tight = 0.55, long = 0.44 } = {}) {
  const m = new Shape(), r = rng(seed);
  const grow = (from, dir, long, wide, level) => {
    const points = [from];
    let p = from, d = dir;
    const steps = 2;
    for (let i = 0; i < steps; i++) {
      d = v3.norm(v3.add(v3.mix(d, UP, 0.20), [0.34 * (r() - 0.5), 0.2 * (r() - 0.5), 0.34 * (r() - 0.5)]));
      p = v3.mad(p, d, long / steps);
      points.push(p);
    }
    const last = level === forks, tip = (t) => (last ? smooth(0.45, 1, t) : 0.10 * level * t);
    m.tube(points, (t) => wide * mix(1, last ? 0.42 : 0.74, t), {
      sides: few ? 4 : 5,
      paint: (t, a, q) => paint(tip(t), 0.75 + 0.25 * t, smooth(-0.1, 0.62, hypot(q[0] * 0.75, q[1]))),
      rig: () => [0, 0, PATTERN.knobs, 1],
    });
    if (last) return;
    const n = level === 0 ? 3 : 2 + (r() < 0.35 ? 1 : 0), turn = r() * 2 * PI;
    for (let i = 0; i < n; i++) grow(p, veer(d, tight * (0.65 + 0.7 * r()), turn + (i / n) * 2 * PI + 0.5 * r()), long * (0.72 + 0.22 * r()), wide * 0.72, level + 1);
    if (!few && level < 2) grow(points[1], veer(dir, 0.9, r() * 2 * PI), long * 0.6, wide * 0.6, max(level + 1, forks - 1));
  };
  for (let i = 0; i < stems; i++) {
    const a = (i / stems) * 2 * PI + r(), l = i ? 0.16 + 0.16 * r() : 0;
    grow([l * cos(a), -0.08, l * sin(a)], v3.norm([cos(a) * lean * (i ? 1 : 0.2), 1, sin(a) * lean * (i ? 1 : 0.2)]), long * (0.9 + 0.3 * r()), thick, min(few && i % 2 ? 1 : 0, forks));
  }
  return m.pack();
}

/** Fingers: thick upright columns with round ends. */
function fingers(seed, few, { n = 15, tall = 0.95, thick = 0.125 } = {}) {
  const m = new Shape(), r = rng(seed);
  for (let i = 0; i < n; i++) {
    const a = i * 2.4 + 0.5 * r(), l = 0.72 * sqrt((i + 0.3) / n), h = tall * (1.05 - 0.55 * l) * (0.75 + 0.4 * r()), w = thick * (0.85 + 0.35 * r());
    const lean = 0.45 * l, foot = [l * cos(a), -0.1, l * sin(a)];
    const points = [0, 0.3, 0.6, 0.85, 1].map((t) => [foot[0] + lean * t * t * cos(a) * h, foot[1] + h * t, foot[2] + lean * t * t * sin(a) * h]);
    m.tube(points, (t) => w * (0.85 + 0.22 * sin(t * 2.6 + i)) * (t > 0.86 ? sqrt(max(1 - ((t - 0.86) / 0.165) ** 2, 0.05)) : 1), {
      sides: few ? 5 : 7,
      paint: (t, b, q) => paint(smooth(0.55, 1, t), 0.7 + 0.3 * t, smooth(-0.1, 0.55, q[1])),
      rig: () => [0, 0, PATTERN.knobs, 1.5],
    });
  }
  return m.pack();
}

/** Sea fan: a lace of branches in one plane. */
function fan(seed, few) {
  const m = new Shape(), r = rng(seed), levels = few ? 4 : 5;
  const grow = (from, a, long, wide, level) => {
    const points = [from];
    let p = from;
    for (let i = 0; i < 2; i++) {
      a += 0.22 * (r() - 0.5);
      p = [p[0] + sin(a) * long * 0.5, p[1] + cos(a) * long * 0.5, 0.10 * noise(p[0] * 1.4 + seed, p[1] * 1.4)];
      points.push(p);
    }
    m.tube(points, (t) => wide * mix(1, 0.72, t), {
      sides: 3, cap: level === levels, paint: (t) => paint((level + t) / (levels + 1), 0.95), rig: (t, q) => [0.42 * max(q[1], 0) ** 1.5, seed * 0.37, PATTERN.smooth, 1],
    });
    if (level === levels) return;
    const n = level < 2 ? 3 : 2;
    for (let i = 0; i < n; i++) grow(p, a + (n === 3 ? (i - 1) * 0.62 : (i - 0.5) * 0.74) + 0.12 * (r() - 0.5), long * (0.80 + 0.12 * r()), max(wide * 0.70, 0.0085), level + 1);
  };
  grow([0, -0.05, 0], 0, 0.30, 0.038, 0);
  return m.pack();
}

// ---------------------------------------------------------------- solid corals

/** A closed skin round a dome. shape(direction) gives how far out it is. */
function dome(m, shape, nu, nv, { down = 1.95, tint = () => 0, pattern, fine = 1, room = 0.35 }) {
  const at = (u, v) => {
    const a = u * 2 * PI, b = v * down, d = [sin(b) * cos(a), cos(b), sin(b) * sin(a)];
    return v3.mul(d, shape(d));
  };
  m.sheet(at, nu, nv, { paint: (u, v, p) => paint(tint(p), 1, 0.35 + 0.65 * smooth(-0.15, room, p[1])), rig: () => [0, 0, pattern, fine] });
}
/** Brain and star corals: low domes. The pattern is drawn by the skin. */
function brain(seed, few, pattern, fine) {
  const m = new Shape();
  dome(m, (d) => (0.94 + 0.13 * noise(d[0] * 1.5 + seed, d[2] * 1.5 + d[1])) * (1 - 0.24 * d[1] * d[1]), few ? 14 : 22, few ? 6 : 10, { pattern, fine });
  return m.pack();
}
/** Many balls grown together: boulders with a few big lobes, or cauliflowers with many small ones. */
function lobes(seed, few, { n, size, out, fine, squash = 0.85 }) {
  const r = rng(seed), balls = [];
  for (let i = 0; i < n; i++) {
    const y = 1 - 1.15 * ((i + 0.5) / n), a = i * 2.39996 + 0.7 * r(), s = sqrt(max(1 - y * y, 0));
    balls.push([out * s * cos(a), out * y * squash, out * s * sin(a), size * (0.8 + 0.4 * r())]);
  }
  const shape = (d) => {
    let far = out * 0.80;
    for (const [x, y, z, s] of balls) {
      const b = d[0] * x + d[1] * y + d[2] * z, k = b * b - (x * x + y * y + z * z) + s * s;
      if (b > 0 && k > 0) far = max(far, b + sqrt(k));
    }
    return far;
  };
  const m = new Shape(), dense = n > 12 ? 1.5 : 1;
  dome(m, shape, Math.round((few ? 15 : 24) * dense), Math.round((few ? 7 : 11) * dense), {
    pattern: PATTERN.knobs, fine, tint: (p) => (n > 12 ? smooth(out * 0.86, out + size * 0.9, v3.len(p)) : 0.25 * smooth(0.2, 1, p[1])), room: 0.45,
  });
  return m.pack();
}

/** Table coral: a wide thin plate on a foot, open to the light. */
function table(seed, few) {
  const m = new Shape(), nu = few ? 26 : 44, q = seed * 1.7;
  const rim = (a) => 0.93 + 0.10 * sin(2 * a + q) + 0.06 * sin(5 * a + 2 * q) + 0.030 * sin(11 * a + 3 * q) + 0.018 * sin(23 * a);
  const top = (x, z) => 0.46 + 0.13 * (x * x + z * z) + 0.05 * noise(x * 1.7 + q, z * 1.7);
  const at = (u, v, under) => {
    const a = u * 2 * PI, l = max(v, 0.012) * rim(a), x = l * cos(a), z = l * sin(a);
    return [x, top(x, z) - under * (0.034 + 0.30 * (1 - v) ** 4 + 0.03 * (1 - v)), z];
  };
  m.sheet((u, v) => at(u, v, 0), nu, 6, { paint: (u, v) => paint(smooth(0.70, 1, v), 0.86 + 0.14 * v, 1), rig: () => [0, 0, PATTERN.knobs, 2.2] });
  m.sheet((u, v) => at(u, 1.004 * v, 1), nu, 4, { paint: (u, v) => paint(smooth(0.85, 1, v), 0.6, 0.30 + 0.4 * v), rig: () => [0, 0, PATTERN.ribs, 1] });
  m.tube([[0, -0.15, 0], [0.02, 0.1, 0], [0, 0.26, 0.01], [0, 0.40, 0]], (t) => 0.15 + 0.12 * (1 - t) ** 2 + 0.10 * t ** 4, { sides: 7, cap: false, paint: (t) => paint(0, 0.5, 0.35), rig: () => [0, 0, PATTERN.knobs, 1] });
  return m.pack();
}

/** Lettuce coral: thin curled plates, one behind the other. */
function lettuce(seed, few) {
  const m = new Shape(), r = rng(seed), n = few ? 5 : 8;
  for (let i = 0; i < n; i++) {
    const a0 = i * 2.4 + 0.5 * r(), wide = 1.0 + 0.5 * r(), big = 0.62 + 0.42 * (i / n), lift = 0.86 - 0.42 * (i / n), q = r() * 9;
    const at = (u, v) => {
      const a = a0 + (u - 0.5) * 2 * wide, l = 0.08 + big * v * (1 - 0.28 * (2 * u - 1) ** 4) * (1 + 0.05 * sin(u * 21 + q));
      return [l * cos(a), -0.05 + lift * v ** 1.35 * (1 + 0.10 * sin(u * 9 + q)) + 0.055 * v * v * sin(u * 23 + q), l * sin(a)];
    };
    m.sheet(at, few ? 9 : 16, few ? 3 : 5, { paint: (u, v) => paint(smooth(0.55, 1, v), 0.62 + 0.38 * v, 0.35 + 0.65 * v), rig: () => [0, 0, PATTERN.ribs, 1.2] });
  }
  return m.pack();
}

// ---------------------------------------------------------------- soft things

/** Anemone: a carpet of swaying tentacles. */
function anemone(seed, few) {
  const m = new Shape(), r = rng(seed), n = few ? 56 : 150;
  dome(m, (d) => 0.56 * (1 - 0.45 * d[1]), 12, 4, { pattern: PATTERN.smooth, tint: () => 0, down: 1.8 });
  for (let i = 0; i < n; i++) {
    const a = i * 2.39996, l = sqrt((i + 0.5) / n), h = 0.50 * (1.05 - 0.25 * l) * (0.8 + 0.4 * r()), p = [0.56 * l * cos(a), 0.29 * (1 - l * l) - 0.02, 0.56 * l * sin(a)], out = 0.10 + 0.95 * l + 0.5 * (r() - 0.5), q = r();
    const points = [0, 0.4, 0.75, 1].map((t) => [p[0] + cos(a) * out * h * t * (1 - 0.25 * t), p[1] + h * t * (1 - 0.55 * l * t), p[2] + sin(a) * out * h * t * (1 - 0.25 * t)]);
    m.tube(points, (t) => 0.044 * (1 - 0.30 * t) + (t > 0.7 ? 0.014 : 0), { sides: few ? 3 : 4, paint: (t) => paint(smooth(0.72, 1, t), 0.72 + 0.28 * t, 0.45 + 0.55 * t), rig: (t) => [0.75 * t * t, q, PATTERN.smooth, 1] });
  }
  return m.pack();
}

/** Tube sponges: open pipes with thick lips. */
function pipes(seed, few, { n = 4, wide = 0.20, tall = 1.15, ribs = 0 } = {}) {
  const m = new Shape(), r = rng(seed);
  // Up the outside, over the lip and down again inside: height, radius, how dark
  const wall = [[0, 0.62, 0.55], [0.12, 0.80, 0.7], [0.45, 0.92, 0.85], [0.82, 1.02, 0.95], [0.97, 1.08, 1], [1.0, 0.98, 1], [0.97, 0.80, 0.55], [0.80, 0.68, 0.16], [0.55, 0.60, 0.04]];
  for (let i = 0; i < n; i++) {
    const a = i * 2.2 + r(), l = n > 1 ? 0.30 + 0.14 * r() : 0, h = tall * (0.62 + 0.5 * r()) * (n > 1 ? 1 : 1.2), w = wide * (0.8 + 0.4 * r()), lean = 0.30 * r(), nv = wall.length - 1;
    const at = (u, v) => {
      const k = min(Math.floor(v * nv), nv - 1), f = v * nv - k, y = mix(wall[k][0], wall[k + 1][0], f), b = u * 2 * PI;
      const s = w * mix(wall[k][1], wall[k + 1][1], f) * (1 + (k < 5 ? ribs * cos(b * 13) : 0) + 0.05 * sin(2 * b + i));
      return [l * cos(a) + lean * y * y * cos(a) * h + s * cos(b), y * h - 0.06, l * sin(a) + lean * y * y * sin(a) * h + s * sin(b)];
    };
    m.sheet(at, ribs ? (few ? 26 : 52) : few ? 7 : 11, nv, { paint: (u, v) => { const k = Math.round(v * nv); return paint(k > 3 && k < 7 ? 0.8 : 0.15, wall[k][2], wall[k][2]); }, rig: () => [0, 0, PATTERN.ribs, 1.6] });
  }
  return m.pack();
}

/** A starfish. */
function starfish(few) {
  const m = new Shape();
  const at = (u, v) => {
    const a = u * 2 * PI, arm = abs(cos(2.5 * a)) ** 1.7, l = v * (0.26 + 0.74 * arm);
    return [l * cos(a), 0.015 + 0.17 * (1 - v ** 2.4) * (1 - 0.55 * v * arm), l * sin(a)];
  };
  m.sheet(at, few ? 30 : 50, few ? 4 : 6, { paint: (u, v) => paint(smooth(0.6, 1, v), 1), rig: () => [0, 0, PATTERN.knobs, 1.8] });
  return m.pack();
}

/** A coconut palm. */
function palm(seed, few) {
  const m = new Shape(), r = rng(seed), bend = 0.24 + 0.18 * r(), side = r() * 6;
  const trunk = Array.from({ length: 9 }, (_, i) => { const t = i / 8; return [bend * t * t * cos(side), t - 0.05, bend * t * t * sin(side)]; });
  m.tube(trunk, (t) => 0.040 * (1 - 0.42 * t) + 0.024 * (1 - t) ** 6, { sides: few ? 6 : 8, cap: false, paint: (t) => paint(0, 0.9), rig: (t) => [0.05 * t * t, seed, PATTERN.wood, 1] });
  const crown = trunk[8], n = few ? 9 : 13;
  for (let i = 0; i < n; i++) {
    const a = i * 2.4 + 0.3 * r(), rise = mix(0.95, -0.25, i / n) + 0.15 * r(), long = 0.60 + 0.12 * r(), sag = 0.62 + 0.3 * r();
    const f = [cos(a), 0, sin(a)], s = [-sin(a), 0, cos(a)];
    // A rib that arches over, with a row of leaflets hanging from either side
    const rib = (t) => [crown[0] + f[0] * long * t * (1 - 0.18 * t), crown[1] + long * (rise * t - sag * t * t), crown[2] + f[2] * long * t * (1 - 0.18 * t)];
    const swing = (t) => [0.05 + 0.13 * t * t, seed + i, PATTERN.leaf, 1];
    m.tube([0, 0.25, 0.5, 0.75, 1].map(rib), (t) => 0.0085 * (1 - 0.8 * t), { sides: 3, cap: false, paint: () => paint(1.0, 1), rig: swing });
    const leaves = few ? 9 : 16;
    for (const k of [-1, 1]) for (let j = 0; j < leaves; j++) {
      const t = 0.12 + 0.86 * ((j + 0.5) / leaves), p = rib(t), q = rib(min(t + 0.02, 1)), d = v3.norm(v3.sub(q, p)), l = 0.21 * sin(PI * min(0.16 + 0.84 * t, 0.985)) ** 0.7 + 0.015;
      const o = v3.norm(v3.add(v3.mul(s, k), v3.add(v3.mul(d, 0.65), [0, -0.42 - 0.25 * r(), 0]))), w = v3.mul(d, 0.0145), mid = v3.mad(p, o, l * 0.55), end = v3.add(v3.mad(p, o, l), [0, -0.035 * l * 5, 0]);
      const N = v3.norm(v3.cross(o, d)), g = N[1] < 0 ? v3.mul(N, -1) : N, rg = swing(t), b = m.size, c = paint(0.80 + 0.20 * r(), 0.86 + 0.14 * r(), 0.75);
      for (const [x, y] of [[v3.sub(p, w), 1], [v3.add(p, w), 1], [v3.mad(mid, w, 1), 1], [v3.mad(mid, w, -1), 1], [end, 1]]) m.add(x, g, c, rg);
      m.i.push(b, b + 1, b + 2, b, b + 2, b + 3, b + 3, b + 2, b + 4);
    }
  }
  return m.pack();
}

/** Builds one or more of each model. */
export function* corals(few) {
  const out = {};
  const make = function* (name, list) {
    out[name] = [];
    for (const f of list) {
      out[name].push(f());
      yield;
    }
  };
  yield* make('staghorn', [3, 11, 24].map((s) => () => staghorn(s, few)));
  yield* make('bush', [5, 17].map((s) => () => staghorn(s, few, { stems: 13, forks: 1, thick: 0.062, lean: 1.0, tight: 0.62, long: 0.50 })));
  yield* make('tinybush', [7, 19].map((s) => () => staghorn(s, true, { stems: 9, forks: 0, thick: 0.075, lean: 1.0, long: 0.95 })));
  yield* make('fingers', [2, 9].map((s) => () => fingers(s, few)));
  yield* make('fan', [1, 4, 7].map((s) => () => fan(s, few)));
  yield* make('maze', [1, 6].map((s) => () => brain(s, few, PATTERN.maze, 1)));
  yield* make('stars', [3, 8].map((s) => () => brain(s, few, PATTERN.stars, 2.1)));
  yield* make('boulder', [4, 12].map((s) => () => lobes(s, few, { n: 7, size: 0.50, out: 0.52, fine: 1.9 })));
  yield* make('cauliflower', [6, 21, 33].map((s) => () => lobes(s, few, { n: 34, size: 0.20, out: 0.80, fine: 1.7 })));
  yield* make('tinycauliflower', [6, 21].map((s) => () => lobes(s, true, { n: 12, size: 0.34, out: 0.66, fine: 1.7 })));
  yield* make('table', [1, 5, 8].map((s) => () => table(s, few)));
  yield* make('lettuce', [2, 13].map((s) => () => lettuce(s, few)));
  yield* make('anemone', [1].map((s) => () => anemone(s, few)));
  yield* make('pipes', [3, 10].map((s) => () => pipes(s, few)));
  yield* make('barrel', [2].map((s) => () => pipes(s, few, { n: 1, wide: 0.52, tall: 0.95, ribs: 0.055 })));
  yield* make('starfish', [() => starfish(few)]);
  yield* make('palm', [3, 8].map((s) => () => palm(s, few)));
  return out;
}

// ---------------------------------------------------------------- planting

/** One big mesh that copies of the models are planted in. */
export class Garden {
  constructor() {
    this.parts = [];
    this.corners = this.count = 0;
  }
  /** at: where it stands. up: the way it grows. yaw: turn about that. colours: of the body and of the tips. rig: gives its own four numbers */
  plant(model, { at, up = UP, yaw = 0, size = 1, tall = 1, body, tips = body, dark = 1 }) {
    this.parts.push({ model, at, up, yaw, size, tall, body, tips, dark, first: this.corners });
    this.corners += model.position.length / 3;
    this.count += model.index.length;
  }
  *grow() {
    const n = this.corners, position = new Float32Array(n * 3), normal = new Float32Array(n * 3), colour = new Uint8Array(n * 4), rig = new Float32Array(n * 4), index = new Uint32Array(this.count);
    let o = 0, busy = 0;
    for (const { model, at, up, yaw, size, tall, body, tips, dark, first } of this.parts) {
      const z0 = v3.norm(v3.cross([cos(yaw), 0, sin(yaw)], up)), x0 = v3.cross(up, z0), m = model.position.length / 3, { position: P, normal: N, paint: C, rig: R } = model;
      for (let i = 0; i < m; i++) {
        const j = i * 3, k = i * 4, a = (first + i) * 3, b = (first + i) * 4;
        const x = P[j] * size, y = P[j + 1] * size * tall, z = P[j + 2] * size, nx = N[j], ny = N[j + 1] / tall, nz = N[j + 2], l = 1 / hypot(nx, ny, nz);
        for (let c = 0; c < 3; c++) {
          position[a + c] = at[c] + x0[c] * x + up[c] * y + z0[c] * z;
          normal[a + c] = (x0[c] * nx + up[c] * ny + z0[c] * nz) * l;
        }
        const t = (C[k] / 255) ** 2, s = (C[k + 1] / 255) ** 2 * dark;
        for (let c = 0; c < 3; c++) colour[b + c] = 255 * sqrt(clamp(mix(body[c], tips[c], t) * s));
        colour[b + 3] = C[k + 3];
        rig[b] = R[k] * size;
        rig[b + 1] = R[k + 1] + at[0];
        rig[b + 2] = R[k + 2];
        rig[b + 3] = R[k + 3];
      }
      for (const i of model.index) index[o++] = first + i;
      if ((busy += m) > 4000) {
        busy = 0;
        yield;
      }
    }
    this.parts = [];
    return { position, normal, paint: colour, rig, index };
  }
}
