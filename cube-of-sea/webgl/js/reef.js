// The coral reef: a reef flat with a small sand cay, spurs of coral that reach out from it, and coral heads that
// stand on white sand. Then everything that grows on it, and the fish and the turtle that live there.

import { clamp, mix, rng, smooth, v3 } from './math.js';
import { HALF } from './ocean.js';
import { hash, heightOf, noise, softMin } from './terrain.js';
import * as sand from './sand.js';
import { Kind, SOLID, STILL, SWIMMER } from './things.js';
import { Garden, corals } from './corals.js';
import { Loner, School, WHO, fish } from './fish.js';
import { JOINTS, Turtle, turtle } from './turtle.js';
import { intoWater } from './reach.js';

export const bed = (x, z) => -4.55 + 0.26 * noise(x * 0.25 + 2, z * 0.25 + 8) + 0.10 * noise(x * 0.7, z * 0.7 + 3);

/** Coral heads on the sand: x, z, radius, height. */
export const HEADS = [
  [2.65, 3.05, 1.25, 1.50], [-0.75, 4.45, 1.00, 1.25], [4.45, -0.35, 1.05, 1.40], [0.75, 1.75, 0.80, 0.85],
  [4.60, 2.10, 0.52, 0.55], [1.15, 4.70, 0.45, 0.42], [-0.35, 2.75, 0.50, 0.50],
];
/** The cay: middle, radius, height. */
export const CAY = { x: -3.35, z: -3.45, r: 1.15, top: 0.40 };

export function ground(x, z) {
  let d = softMin(z + HALF, x + HALF, 3.0) + 0.5 * noise(x * 0.45 + 9, z * 0.45) + 0.16 * noise(x * 1.3, z * 1.3 + 4);
  // Spurs of coral, with grooves of sand between them
  const along = (x - z) * 0.7071;
  const spur = 0.5 + 0.5 * Math.sin(along * 1.75 + 1.6 * noise(along * 0.35, 2.5) + 0.4);
  const out = d - 1.45 - 1.15 * spur;
  const flat = -0.58 - 0.05 * d + 0.13 * noise(x * 0.9 + 3, z * 0.9);
  const slope = -0.72 - 1.55 * out - 0.26 * Math.sin(out * 4.6 + 2.0 * noise(x * 0.5, z * 0.5 + 40)); // with ledges
  const b = bed(x, z);
  let y = -softMin(-softMin(flat, slope, 0.40), -b, 0.8);
  for (const [hx, hz, r, tall] of HEADS) {
    const dx = x - hx, dz = z - hz;
    if (dx * dx + dz * dz > 4 * r * r) continue;
    const q = Math.hypot(dx, dz) / (r * (1 + 0.42 * noise(x * 1.2 + hx, z * 1.2 + hz)));
    y = -softMin(-y, -(b + tall * (1.05 - Math.pow(q, 2.3))), 0.30);
  }
  const c = Math.hypot(x - CAY.x, (z - CAY.z) * 1.1) / (CAY.r * (1 + 0.25 * noise(x * 0.8 + 30, z * 0.8)));
  const cay = CAY.top - 0.62 * c * c;
  return -softMin(-y, -cay, 0.22);
}

/** How much of a place is living reef and not sand. */
export function living(x, z, h) {
  const c = Math.hypot(x - CAY.x, (z - CAY.z) * 1.1) / CAY.r;
  return smooth(0.16, 0.42, h - bed(x, z) + 0.16 * noise(x * 2.1, z * 2.1 + 60)) * smooth(0.95, 1.35, c + 0.3 * noise(x * 1.3 + 5, z * 1.3));
}

// Living crusts that cover the rock in patches: which one is here (0 to 1), and how far in from its edge (0: bare rock).
// They are cut out of a solid pattern, so that they do not run down steep walls in streaks.
function crust(x, y, z, size) {
  const k = 1 / size, w = noise(x * 1.7 * k, z * 1.7 * k + y), u = x * k + 0.5 * w - 0.5, v = y * k + 0.4 * w - 0.5, t = z * k - 0.5 * w - 0.5, i0 = Math.floor(u), j0 = Math.floor(v), k0 = Math.floor(t);
  let id = 0, most = 0;
  for (let n = 0; n < 8; n++) {
    const i = i0 + (n & 1), j = j0 + ((n >> 1) & 1), l = k0 + (n >> 2), a = i + j * 57, b = l + j * 23, c = hash(a, b);
    const m = 1 - Math.hypot(u - i - 0.7 * (hash(a + 37, b + 11) - 0.5), v - j - 0.7 * (hash(a + 71, b + 53) - 0.5), t - l - 0.7 * (hash(a + 5, b + 91) - 0.5)) / (0.40 + 0.48 * c);
    if (m > most) [id, most] = [(c * 7.13) % 1, m];
  }
  return [id, most];
}

export function relief(x, z, h, slope) {
  const reef = living(x, z, h), ridge = 1 - Math.abs(noise(x * 1.7 + 8, z * 1.7)) * 2.4;
  let lumps = 0.10 * ridge * ridge + 0.13 * Math.abs(noise(x * 3.1 + 8, z * 3.1)) + 0.07 * Math.abs(noise(x * 6.6, z * 6.6 + 3)) + 0.035 * noise(x * 13, z * 13);
  if (reef > 0) lumps += 0.065 * Math.sqrt(crust(x, h, z, 0.42)[1]) + 0.035 * Math.sqrt(crust(x + 7, h, z, 0.19)[1]);
  return reef * (lumps - 0.12) + (1 - reef) * 0.8 * sand.relief(x, z, h, slope);
}

// Old coral rock, grown over with algae: ochre, olive, and the pink of the crusts that hold a reef together
const ROCK = [[0.36, 0.30, 0.17], [0.27, 0.27, 0.13], [0.47, 0.41, 0.27], [0.42, 0.25, 0.26], [0.31, 0.29, 0.17], [0.40, 0.31, 0.33]];
const CRUSTS = [[0.40, 0.27, 0.07], [0.21, 0.29, 0.07], [0.31, 0.24, 0.10], [0.50, 0.19, 0.22], [0.24, 0.27, 0.09], [0.46, 0.17, 0.045], [0.27, 0.16, 0.36], [0.45, 0.35, 0.17], [0.10, 0.27, 0.17], [0.34, 0.09, 0.13]];
export function tint(x, z, { h, open }) {
  const reef = living(x, z, h);
  if (!reef) return [0, 0, 0, 0];
  const pick = (n) => {
    const u = clamp((0.5 + n) * ROCK.length, 0, ROCK.length - 1.001), i = Math.floor(u), t = smooth(0.25, 0.75, u - i);
    return ROCK[i].map((v, k) => mix(v, ROCK[i + 1][k], t));
  };
  const a = pick(1.0 * noise(x * 0.8 + 70, z * 0.8)), b = pick(0.9 * noise(x * 2.7, z * 2.7 + 70)), pale = 0.35 * smooth(0.1, 0.5, noise(x * 4.1 + 3, z * 4.1));
  let c = a.map((v, k) => mix(mix(v, b[k], 0.5), [0.62, 0.57, 0.45][k], pale));
  for (const [size, off] of [[0.42, 0], [0.19, 7]]) {
    const [id, inside] = crust(x + off, h, z, size), on = smooth(0, 0.10, inside), rim = 0.16 * smooth(0.22, 0.05, inside); // it grows at the edge, where it is palest
    if (on) c = c.map((v, k) => mix(v, mix(CRUSTS[Math.floor(id * 9.99)][k], 0.85, rim), 0.88 * on));
  }
  return [...c.map((v) => v * mix(0.34, 1.12, open)), reef];
}

// ---------------------------------------------------------------- what grows on it

const { PI, abs, cos, hypot, max, min, random, sin, sqrt } = Math;

// Colours of the body and of the tips. The first ones are the commonest
const HUES = {
  staghorn: [[[0.36, 0.20, 0.055], [0.80, 0.66, 0.38]], [[0.30, 0.27, 0.05], [0.72, 0.70, 0.28]], [[0.10, 0.16, 0.40], [0.34, 0.52, 0.95]]],
  bush: [[[0.26, 0.07, 0.36], [0.62, 0.32, 0.88]], [[0.58, 0.09, 0.17], [0.98, 0.42, 0.46]], [[0.20, 0.30, 0.05], [0.60, 0.78, 0.18]], [[0.56, 0.25, 0.03], [0.98, 0.64, 0.15]]],
  fingers: [[[0.46, 0.30, 0.05], [0.82, 0.62, 0.18]], [[0.22, 0.27, 0.07], [0.50, 0.60, 0.20]], [[0.32, 0.18, 0.36], [0.62, 0.42, 0.70]]],
  fan: [[[0.42, 0.03, 0.30], [0.78, 0.10, 0.52]], [[0.66, 0.06, 0.02], [0.96, 0.22, 0.05]], [[0.68, 0.40, 0.02], [0.96, 0.72, 0.14]]],
  maze: [[[0.36, 0.25, 0.07], [0.5, 0.4, 0.14]], [[0.20, 0.29, 0.06], [0.36, 0.46, 0.1]], [[0.28, 0.21, 0.09], [0.4, 0.3, 0.14]]],
  stars: [[[0.42, 0.24, 0.07], [0.5, 0.4, 0.14]], [[0.17, 0.27, 0.10], [0.3, 0.5, 0.2]], [[0.42, 0.15, 0.11], [0.6, 0.3, 0.2]]],
  boulder: [[[0.42, 0.33, 0.10], [0.58, 0.48, 0.18]], [[0.25, 0.30, 0.09], [0.42, 0.48, 0.18]], [[0.32, 0.23, 0.38], [0.48, 0.38, 0.54]]],
  cauliflower: [[[0.54, 0.11, 0.18], [0.96, 0.46, 0.50]], [[0.44, 0.31, 0.12], [0.88, 0.72, 0.40]], [[0.36, 0.07, 0.33], [0.80, 0.32, 0.74]], [[0.20, 0.27, 0.05], [0.56, 0.68, 0.22]]],
  table: [[[0.33, 0.22, 0.055], [0.70, 0.54, 0.20]], [[0.19, 0.24, 0.07], [0.46, 0.56, 0.22]], [[0.32, 0.18, 0.14], [0.70, 0.46, 0.36]]],
  lettuce: [[[0.50, 0.15, 0.03], [0.94, 0.44, 0.12]], [[0.17, 0.29, 0.05], [0.46, 0.66, 0.15]], [[0.34, 0.09, 0.28], [0.68, 0.32, 0.66]]],
  pipes: [[[0.82, 0.50, 0.02], [1.00, 0.76, 0.14]], [[0.32, 0.09, 0.56], [0.58, 0.32, 0.84]], [[0.84, 0.22, 0.03], [1.00, 0.46, 0.12]]],
  barrel: [[[0.40, 0.13, 0.10], [0.66, 0.32, 0.24]]],
  anemone: [[[0.46, 0.44, 0.17], [0.96, 0.46, 0.80]]],
  starfish: [[[0.90, 0.24, 0.02], [1.00, 0.50, 0.08]], [[0.03, 0.10, 0.72], [0.12, 0.30, 0.95]], [[0.72, 0.03, 0.04], [0.95, 0.26, 0.15]]],
};
// Sizes from and to, how upright it grows on a slope, its height for a size of 1, how deep it is sunk into the rock, and
// how much it likes each place: the shallow flat, the slope, the coral heads and the sand
const GROWS = {
  table: [0.28, 0.55, 0.95, 0.62, 0, [0.25, 1, 1, 0]],
  staghorn: [0.22, 0.40, 0.75, 1.22, 0.05, [0.4, 1, 1, 0.02]],
  boulder: [0.18, 0.44, 0.15, 0.60, 0.36, [0.8, 1, 0.8, 0.06]],
  maze: [0.18, 0.40, 0.12, 0.50, 0.34, [0.9, 0.9, 1, 0.03]],
  stars: [0.16, 0.36, 0.12, 0.50, 0.34, [0.8, 0.9, 1, 0.03]],
  barrel: [0.26, 0.38, 0.9, 0.85, 0.08, [0, 1, 0.6, 0]],
  lettuce: [0.16, 0.32, 0.6, 0.86, 0.08, [0.5, 1, 1, 0]],
  fan: [0.28, 0.46, 0.75, 1.25, 0.02, [0, 1, 1, 0]],
  fingers: [0.15, 0.30, 0.7, 0.92, 0.05, [0.8, 0.8, 1, 0.02]],
  cauliflower: [0.10, 0.22, 0.5, 0.62, 0.26, [1, 1, 1, 0.02]],
  bush: [0.11, 0.24, 0.65, 0.84, 0.08, [1, 1, 1, 0.01]],
  pipes: [0.15, 0.28, 0.85, 1.08, 0.05, [0, 1, 1, 0]],
  starfish: [0.10, 0.15, 0, 0.19, 0, [0, 0.03, 0.06, 1]],
  anemone: [0.30, 0.34, 0.5, 0.86, 0.04, [0, 1, 1, 1]],
};
// Gardens: what grows together, the biggest first
const GARDENS = [
  ['table', 'staghorn', 'table', 'bush', 'cauliflower', 'lettuce', 'bush', 'cauliflower', 'fingers', 'bush'],
  ['maze', 'boulder', 'stars', 'fan', 'bush', 'cauliflower', 'maze', 'fingers', 'cauliflower', 'bush'],
  ['staghorn', 'staghorn', 'boulder', 'lettuce', 'cauliflower', 'cauliflower', 'bush', 'stars', 'bush'],
  ['fan', 'pipes', 'lettuce', 'stars', 'cauliflower', 'fingers', 'pipes', 'bush', 'cauliflower', 'maze'],
  ['boulder', 'table', 'fingers', 'lettuce', 'bush', 'cauliflower', 'maze', 'cauliflower', 'bush'],
];
const ANEMONE = [3.55, 3.95];

/** Decides where everything stands. Returns a list of { kind, x, z, at, up, size, top, yaw } */
function* plan(land, few) {
  const r = rng(12), out = [], near = new Map(), cell = 0.6, many = few ? 0.6 : 1;
  const normal = (x, z) => v3.norm([land(x - 0.08, z) - land(x + 0.08, z), 0.16, land(x, z - 0.08) - land(x, z + 0.08)]);
  const zone = (x, z, y) => (living(x, z, y) < 0.35 ? 3 : y > -1.15 ? 0 : HEADS.some(([a, b, q]) => hypot(x - a, z - b) < q * 1.05) ? 2 : 1);
  const crowded = (x, z, size, need, kind) => {
    const a = Math.floor(x / cell), b = Math.floor(z / cell);
    for (let j = b - 2; j <= b + 2; j++) for (let i = a - 2; i <= a + 2; i++) for (const o of near.get(i * 100 + j) || [])
      if (hypot(o.x - x, o.z - z) < need * (o.size + size) * (o.kind === 'fan' || kind === 'fan' ? 0.5 : 1)) return true;
    return false;
  };
  /** Plants it if it can grow there. `big` from 0 to 1 */
  const put = (kind, x, z, big, need = 0.66, always = false) => {
    const [from, to, upright, tall, sink, likes] = GROWS[kind], y = land(x, z);
    let size = mix(from, to, big);
    if (max(abs(x), abs(z)) > HALF - size * 0.95) {
      if (max(abs(x), abs(z)) > HALF - from * 0.8) return false;
      size = (HALF - max(abs(x), abs(z))) / 0.95; // smaller, so that it fits in
    }
    size = min(size, (-0.22 - y) / tall);
    if (size < from * 0.6) return false;
    if (!always && (r() > likes[zone(x, z, y)] || hypot(x - CAY.x, z - CAY.z) < CAY.r + size + 0.05 || crowded(x, z, size, need, kind))) return false;
    const n = normal(x, z), up = v3.norm(v3.mix(n, [0, 1, 0], upright)), o = { kind, x, z, at: v3.mad([x, y, z], n, -(sink + 0.02) * size), up, size, top: y + size * tall, yaw: r() * 2 * PI }, key = Math.floor(x / cell) * 100 + Math.floor(z / cell);
    if (!near.has(key)) near.set(key, []);
    near.get(key).push(o);
    out.push(o);
    return true;
  };
  put('anemone', ...ANEMONE, 1, 0, true);
  // Gardens first: along the glass, on the heads, at the brink of the slope, and on the flat
  const spots = [];
  for (const [x, z, q, tall] of HEADS) if (tall > 0.8) for (let i = 0; i < 4; i++) spots.push([x + (i ? 0.62 * q * cos(i * 2.1 + x) : 0), z + (i ? 0.62 * q * sin(i * 2.1 + x) : 0)]);
  for (let i = 0; i < 900 && spots.length < 74 * many; i++) {
    const u = r(), edge = HALF - 0.28 - 0.35 * r(), x = u < 0.22 ? edge : r() * 9.4 - 4.7, z = u >= 0.22 && u < 0.44 ? edge : r() * 9.4 - 4.7, y = land(x, z), at = zone(x, z, y);
    if (at === 3 || (at === 0 && r() < 0.45) || spots.some(([a, b]) => hypot(a - x, b - z) < 0.62)) continue;
    spots.push([x, z]);
  }
  yield;
  for (const [i, [x, z]] of spots.entries()) {
    const list = GARDENS[Math.floor(r() * GARDENS.length)], n = few ? 7 : list.length;
    for (let k = 0; k < n; k++) for (let tries = 0; tries < 7; tries++) {
      const a = r() * 2 * PI, l = (k ? 0.16 + 0.62 * sqrt(k / n) : 0) * (0.6 + 0.7 * r());
      if (put(list[k], x + l * cos(a), z + l * sin(a), r() ** 1.5 * (k < 2 ? 1 : 0.8), 0.60)) break;
    }
    if (i % 12 === 0) yield;
  }
  // Then small ones wherever there is still room, and starfish and a few lone corals on the sand
  const small = ['cauliflower', 'bush', 'fingers', 'stars', 'maze', 'lettuce', 'cauliflower', 'bush'];
  for (let i = 0; i < 1500 * many; i++) put(small[i % small.length], r() * 9.8 - 4.9, r() * 9.8 - 4.9, 0.45 * r(), 0.74);
  for (let i = 0, left = 5; i < 400 && left; i++) if (put('starfish', 1.5 + 3.4 * r(), 1.5 + 3.4 * r(), r(), 1.2)) left--;
  for (const k of ['staghorn', 'boulder', 'fingers', 'maze', 'bush', 'stars']) for (let i = 0; i < 200; i++) if (put(k, r() * 9.8 - 4.9, r() * 9.8 - 4.9, 0.6 * r(), 1.1)) break;
  return out;
}

function* planted(land, quality) {
  const few = quality === 'low', many = quality === 'high' ? yield* corals(false) : null, less = yield* corals(true);
  const garden = new Garden(), r = rng(5), list = yield* plan(land, few);
  list.sort((a, b) => b.x + b.z - a.x - a.z); // the nearest first, seen from the usual side: they save the work of drawing what they hide
  for (const p of list) {
    const near = HALF - max(p.x, p.z) < 2.4 && p.size > (p.kind === 'staghorn' ? 0.27 : 0.17); // plainer ones will do for small and distant ones
    const models = near && many ? many[p.kind] : (p.size < 0.165 && less[`tiny${p.kind}`]) || less[p.kind], hues = HUES[p.kind], [body, tips] = hues[Math.floor(r() ** 1.5 * hues.length)], shade = () => 0.82 + 0.36 * r();
    const tone = [shade(), shade(), shade()], dye = (c) => c.map((v, k) => v * tone[k]);
    // Fans stand across the view, everything else as it likes
    garden.plant(models[Math.floor(r() * models.length)], { at: p.at, up: p.up, yaw: p.kind === 'fan' ? -PI / 4 + 0.9 * (r() - 0.5) : p.yaw, size: p.size, body: dye(body), tips: dye(tips), dark: mix(0.8, 1, r()) });
  }
  const palms = new Garden(), trees = (many || less).palm, up = (a, b) => v3.norm([a, 1, b]);
  [[-3.5, -3.6, 1.30, 0.10, 0.16, 0, 0.4], [-3.05, -3.75, 1.02, 0.20, -0.10, 1, 2.2], [-3.75, -3.15, 0.84, -0.18, 0.14, 1, 4.6]].forEach(([x, z, size, a, b, k, yaw]) =>
    palms.plant(trees[k], { at: [x, land(x, z), z], up: up(a, b), yaw, size, body: [0.30, 0.22, 0.14], tips: [0.085, 0.235, 0.018] }));
  for (let i = 0; i < 9; i++) { // and shrubs at their feet
    const a = i * 2.4 + r(), l = 0.12 + 0.30 * sqrt(i / 9), x = -3.42 + l * cos(a) * 1.3, z = -3.52 + l * sin(a);
    palms.plant(less.lettuce[i % 2], { at: [x, land(x, z) - 0.01, z], yaw: r() * 6, size: 0.075 + 0.06 * r(), body: [0.05, 0.15, 0.015], tips: [0.16, 0.34, 0.05] });
  }
  return { list, corals: yield* garden.grow(), palms: yield* palms.grow() };
}

// ---------------------------------------------------------------- who lives there

const SPOTS = [[1.3, -1.25, 3.6], [3.6, -1.7, 1.2], [2.6, -1.1, -1.4], [0.3, -0.95, -0.6], [-1.0, -1.3, 1.4], [-0.4, -1.9, 3.5]];

class Reef {
  constructor({ corals, palms, bodies, turtle }, list, land, few) {
    this.kinds = [
      new Kind(corals, { rig: STILL, skin: 2, gloss: [0.18, 0.42, 0.22], over: false }),
      new Kind(palms, { rig: STILL, skin: 2, gloss: [0.30, 0.38, 0.45], under: false }),
      ...['slim', 'disc', 'stout'].map((k) => new Kind(bodies[k], { rig: SWIMMER, skin: 6, most: 96, gloss: [0.8, 0.26, 0.10], wave: [3.4, 1] })),
      new Kind(turtle, { rig: SOLID, joints: JOINTS, gloss: [0.5, 0.35, 0] }),
    ];
    // The height of the ground with everything that stands on it, so that nobody swims through a coral
    const n = (this.n = 100), cover = (this.cover = new Float32Array(n * n)), cell = (2 * HALF) / n;
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) cover[j * n + i] = land((i + 0.5) * cell - HALF, (j + 0.5) * cell - HALF);
    for (const { kind, x, z, size, top } of list) {
      if (kind === 'anemone') continue;
      const c = Math.ceil(size / cell), a = Math.floor((x + HALF) / cell), b = Math.floor((z + HALF) / cell);
      for (let j = max(0, b - c); j <= min(n - 1, b + c); j++) for (let i = max(0, a - c); i <= min(n - 1, a + c); i++)
        if (hypot((i + 0.5) * cell - HALF - x, (j + 0.5) * cell - HALF - z) < size) cover[j * n + i] = max(cover[j * n + i], top);
    }
    this.land = (x, z) => cover[clamp(Math.floor((z + HALF) / cell), 0, n - 1) * n + clamp(Math.floor((x + HALF) / cell), 0, n - 1)];
    this.rock = land;
    this.few = few;
    // Good places to nibble: just above the corals nearest to the open water
    this.spots = list.filter((o) => o.top < -0.9 && o.kind !== 'anemone' && o.kind !== 'starfish').map(({ x, z, top }) => [clamp(x, -4.6, 4.6), top + 0.16, clamp(z, -4.6, 4.6)]);
    this.home = list.find((o) => o.kind === 'anemone').at;
    this.reset();
  }

  reset() {
    const { few, home, spots } = this, n = few ? 0.6 : 1, some = (test) => { const l = spots.filter(test); return l.length > 3 ? l : spots; };
    this.schools = [
      new School({ who: WHO.chromis, n: Math.round(38 * n), size: 0.23, span: 0.95, goal: (t) => [0.9 + 1.9 * sin(t * 0.11), -1.75 + 0.4 * sin(t * 0.17), 1.5 + 1.9 * cos(t * 0.093)] }),
      new School({ who: WHO.anthias, n: Math.round(30 * n), size: 0.20, span: 0.75, speed: 0.26, goal: (t) => [2.7 + 0.7 * sin(t * 0.21), -2.15 + 0.2 * sin(t * 0.31), 3.0 + 0.7 * cos(t * 0.17)] }),
      new School({ who: WHO.sergeant, n: Math.round(12 * n), size: 0.24, span: 0.70, speed: 0.30, goal: (t) => [-1.2 + 0.7 * sin(t * 0.10), -1.05, 2.2 + 1.8 * cos(t * 0.08)] }),
    ];
    const front = some(([x, , z]) => max(x, z) > 2.2), all = some(() => true);
    const pair = (who, size, n, where, how) => Array.from({ length: n }, () => new Loner(who, size, where, how));
    this.loners = [
      ...pair(WHO.butterfly, 0.25, 2, front, { stay: 4 }), ...pair(WHO.blue, 0.28, 2, front, { speed: 0.42 }), ...pair(WHO.yellow, 0.22, few ? 2 : 4, front, { speed: 0.40, stay: 2 }),
      ...pair(WHO.parrot, 0.46, few ? 1 : 2, all, { speed: 0.46, stay: 5, nibble: 0.9 }),
      ...pair(WHO.clown, 0.15, 3, [[0.10, 0.36, 0.06], [-0.12, 0.33, 0.10], [0.02, 0.44, -0.10], [0.16, 0.30, 0.15]].map((d) => v3.add(home, d)), { speed: 0.22, stay: 1.2, nibble: 0.2 }),
    ];
    this.turtle = new Turtle(0.86, SPOTS);
    this.frights = [];
  }

  live(world, dt) {
    const threats = [...world.fingers.values()].map((f) => ({ at: [f.x, -0.25, f.z], reach: 1.9 }));
    const { boat } = world;
    if (abs(boat.v[1]) > 1.6 && boat.pos[1] < 0.6) threats.push({ at: boat.pos, reach: 2.8 }); // it was dropped
    this.frights = this.frights.filter((f) => (f.left -= dt) > 0);
    threats.push(...this.frights);
    const cell = (v) => clamp(Math.floor((v + HALF) * 3.2), 0, 31), place = { land: this.land, rock: this.rock, level: (x, z) => world.flow[(cell(z) * 32 + cell(x)) * 4 + 3] };
    const m = Math.ceil(dt * 60 - 1e-6), h = dt / m;
    for (let i = 0; i < m; i++) {
      for (const s of this.schools) s.live(h, threats, place);
      for (const f of this.loners) f.live(h, threats, place);
      this.turtle.live(world, h, threats, this.land);
    }
  }

  show(world, ahead) {
    const [, , slim, disc, stout, turtle] = this.kinds;
    slim.count = disc.count = stout.count = 0;
    const draw = (kind, f) => f.show(kind, kind.count++, ahead);
    for (const s of this.schools) for (const f of s.fish) draw(slim, f);
    for (const f of this.loners) draw(f.who === WHO.clown || f.who === WHO.parrot ? stout : disc, f);
    turtle.count = 1;
    this.turtle.show(turtle, 0, ahead);
  }

  /** The fish or the turtle that a ray points at. */
  find(world, ray) {
    const bent = intoWater(ray);
    if (!bent) return null;
    const { ro, rd } = bent;
    let best = null, near = 1e9;
    const look = (pos, reach, found) => {
      const t = v3.dot(v3.sub(pos, ro), rd);
      if (t > 0 && t < near && v3.len(v3.sub(v3.mad(ro, rd, t), pos)) < reach) [best, near] = [found, t];
    };
    look(this.turtle.pos, 0.36, { turtle: this.turtle });
    for (const f of [...this.schools.flatMap((s) => s.fish), ...this.loners]) look(f.pos, 0.06 + f.size * 0.4, { fish: f });
    return best;
  }
  poke(world, { turtle, fish }) {
    if (turtle) turtle.scare();
    else this.frights.push({ at: [...fish.pos], reach: 1.5, left: 0.35 });
  }
}

/** Builds everything, with a pause now and then, see work.js. */
export function* fill(place, quality) {
  const few = quality === 'low', land = place.baked ? heightOf(place.baked) : place.ground, { list, ...grown } = yield* planted(land, quality), bodies = {};
  for (const k of ['slim', 'disc', 'stout']) {
    bodies[k] = fish(k, few);
    yield;
  }
  return new Reef({ ...grown, bodies, turtle: yield* turtle(few ? 0.024 : 0.0165) }, list, land, few);
}
