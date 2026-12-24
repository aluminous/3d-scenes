// The route through the city. Everything here is a pure function of an integer
// chunk index or a distance, so the city is endless and always the same city.
export const L = 64;                       // chunk length in metres along the avenue
export const HW = 19;                      // avenue half width: nothing solid inside this
const TAU = Math.PI * 2;

export function hash(a, b = 0) {
  let h = Math.imul(a | 0, 374761393) ^ Math.imul((b | 0) + 1013, 668265263);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  h = Math.imul(h ^ (h >>> 16), 2246822519);
  return ((h ^ (h >>> 13)) >>> 0) / 4294967296;
}

export function rng(seed) {
  let s = (hash(seed, 77) * 4294967296) >>> 0;
  const f = () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  f.r = (a, b) => a + (b - a) * f();
  f.i = (a, b) => Math.floor(a + (b - a + 1) * f());
  f.p = p => f() < p;
  f.pick = a => a[Math.floor(f() * a.length)];
  return f;
}

export const pathX = z => 92 * Math.sin(z / 318) + 30 * Math.sin(z / 151 + 1.3);
export const pathDX = z => (92 / 318) * Math.cos(z / 318) + (30 / 151) * Math.cos(z / 151 + 1.3);

// Districts run for nine chunks each. The names appear in the interface.
export const DISTRICTS = [
  { id: 'housing', name: 'Housing estate' },
  { id: 'ministry', name: 'Civic quarter' },
  { id: 'monolith', name: 'Tower ward' },
  { id: 'water', name: 'Canalside' },
  { id: 'garden', name: 'Garden quarter' },
];
const RUN = 9;
export function district(i) {
  const d = Math.floor(i / RUN);
  if (d === 0) return 0;
  // never the same district twice running
  const k = n => (n === 0 ? 0 : Math.floor(hash(n, 5) * 5));
  let v = k(d);
  if (v === k(d - 1)) v = (v + 1 + Math.floor(hash(d, 6) * 3)) % 5;
  return v;
}

// The great halls: two chunks of covered street in the middle of some districts
export function hall(i) {
  const d = Math.floor(i / RUN), j = i - d * RUN;
  return (j === 4 || j === 5) && (d === 0 || hash(d, 91) < 0.55) ? j - 3 : 0; // 1 the first half, 2 the second
}
// What lies along the middle of the avenue. Only a street carries traffic
export const place = i => (hall(i) ? 'hall' : { water: 'canal', garden: 'garden' }[DISTRICTS[district(i)].id] || 'street');
export const placeName = i => (hall(i) ? 'The great hall' : DISTRICTS[district(i)].name);

// Where the avenue is given over to water, lawn or a hall, the road dips and runs on beneath
export const DIP = 6.6, open = i => place(i) === 'street';
const slope = u => { u = Math.min(1, Math.max(0, u)); const e = 0.16, k = 1 / (1 - e); return u < e ? k * u * u / (2 * e) : u > 1 - e ? 1 - k * (1 - u) * (1 - u) / (2 * e) : k * (u - e / 2); };
export function roadY(z) {
  const i = Math.floor(z / L), t = z / L - i; if (!open(i)) return -DIP;
  return -DIP * Math.max(open(i + 1) ? 0 : slope((t - 0.06) / 0.94), open(i - 1) ? 0 : slope((0.94 - t) / 0.94));
}
// the path through the gardens, as metres from the centre line
export const gardenPath = z => 5.5 * Math.sin(z / 31) + 2.6 * Math.sin(z / 13.7 + 2);
// where people walk: [nearest, farthest] from the centre line, and the height of the ground
const BAND = { street: [9.9, 11.7, 0.165], canal: [12.55, 14.2, 0.155], hall: [6.25, 8.3, 0.17], garden: [9.9, 11.7, 0.105] }, ROUND = [14.25, 15.6, 0.155], GATE = [10.6, 11.75, 0.16];
// the water ends this many metres before a hall, whose doors open on a small forecourt
export const FORE = 6
const ease = u => { u = Math.min(1, Math.max(0, u)); return u * u * (3 - 2 * u); }, blend = (a, b, k) => (k <= 0 ? a : k >= 1 ? b : [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2]]);
// a footbridge over the canal: its steps come down on the quay, and the way along the water leads round them
export const bridged = i => place(i) === 'canal' && (i & 1) === 1 && !crossing(i);
// From one kind of place to the next, d metres past the join. The change comes where there is room for it: inside a hall, behind the planter
// that closes the street; before a canal, whose end is a wall; and between those two across the forecourt
function join(p, q, d) {
  const a = BAND[p], b = BAND[q]; if (p === q) return a; let w;
  if (p === 'canal' && q === 'hall') w = d < 0 ? blend(a, GATE, ease((d + 5.6) / 3.2)) : blend(GATE, b, ease((d - 1.6) / 9.4));
  else if (p === 'hall' && q === 'canal') w = d > 0 ? blend(GATE, b, ease((d - 2.4) / 3.2)) : blend(a, GATE, ease((d + 11) / 9.4));
  else w = blend(a, b, q === 'hall' ? ease((d - 2.2) / 8.8) : p === 'hall' ? ease((d + 11) / 8.8) : q === 'canal' ? ease((d + 8.5) / 6.3) : p === 'canal' ? ease((d - 2.2) / 6.3) : 0);
  return [w[0], w[1], a[2] + (b[2] - a[2]) * ease(d + 0.5)];
}
// how much further out there is still room on side s: in a street or a garden unless a raised walkway or a row of ribs brings the trees closer, and along the water just there, up to the pillars
const SPARE = new Map(), spare = (i, s) => { const k = i * 2 + (s > 0 ? 1 : 0); let v = SPARE.get(k); if (v === undefined) { const p = place(i), c = crossing(i), up = walkway(i) === s; v = p === 'hall' || c === 'ribs' ? 0 : p === 'canal' ? (up && c !== 'oculus' && c !== 'portal' ? 1 : 0) : up ? 0 : 0.65; if (SPARE.size > 3000) SPARE.clear(); SPARE.set(k, v); } return v; };
export function walkBand(z, s = 0) {
  const i = Math.floor(z / L), t = z - i * L, w = t < 12 ? join(place(i - 1), place(i), t) : t > L - 12 ? join(place(i), place(i + 1), t - L) : bridged(i) ? blend(BAND.canal, ROUND, ease((9 - Math.abs(t - L / 2)) / 6.6)) : BAND[place(i)];
  const more = s ? spare(i, s) : 0; if (!more) return w; let k = 1, p = place(i); for (const q of [-1, 1]) if (!spare(i + q, s) || place(i + q) !== p) k = Math.min(k, ease(((q < 0 ? t : L - t) - (p !== 'canal' && place(i + q) === 'canal' ? 8.5 : p === 'canal' && place(i + q) === 'hall' ? 9 : 0.8)) / 5));
  return k ? [w[0], Math.max(w[1], Math.min(w[1] + more * k, p === 'canal' ? 15.6 : 99)), w[2]] : w;
}

// a raised walkway follows one side for whole runs of chunks
export const walkway = n => { const id = DISTRICTS[district(n)].id; return hall(n) || id === 'garden' || id === 'monolith' || hash(Math.floor(n / 3), 31) >= 0.45 ? 0 : hash(Math.floor(n / 3), 32) < 0.5 ? 1 : -1; };
// level street from end to end, without a ramp
export const level = i => open(i) && open(i - 1) && open(i + 1);
// where people cross: one band of stripes every 128 metres, where the street is level. n counts them; null if there is none
export const ZEBRA = 95.8, crossAt = n => (level(2 * n + 1) ? 128 * n + ZEBRA : null);
// Structures that span the avenue. The camera threads them.
export function crossing(i) {
  if (i < 2 || hall(i - 1) || hall(i) || hall(i + 1)) return null;
  const want = n => hash(n, 11) < 0.5;
  if (!want(i) || (want(i - 1) && !(i % 2))) return null;
  const by = {
    housing: ['sky', 'sky', 'road', 'ribs'],
    ministry: ['sky', 'portal', 'oculus', 'ribs'],
    monolith: ['portal', 'oculus', 'road', 'portal'],
    water: ['sky', 'ribs', 'road', 'oculus'],
    garden: ['sky', 'oculus', 'ribs', 'portal'],
  }[DISTRICTS[district(i)].id];
  return by[Math.floor(hash(i, 12) * by.length)];
}

// how far from the middle of a chunk the legs of such a structure keep the pavement busy
export const LEGS = { portal: 17, oculus: 6, road: 11 };
// where buses could stop on one side of chunk i, as a distance along the path; well away from the crossings, and never behind a pillar
const want = (i, side) => hash(i * 2 + (side > 0 ? 1 : 0), 57), STOPS = new Map();
function place4bus(i, side) {
  if (!level(i) || walkway(i) === side || want(i, side) >= 0.72) return null;
  const z = 8 * (i & 1 ? 7 : 2 + Math.floor(hash(i, 58) * 4)) + 4, legs = LEGS[crossing(i)]; return legs && Math.abs(z - L / 2) < legs + 4.5 ? null : i * L + z;
}
// and where they do: of two places close to each other only one is used
export function busStop(i, side) {
  const k = i * 2 + (side > 0 ? 1 : 0); let z = STOPS.get(k); if (z !== undefined) return z; z = place4bus(i, side);
  if (z !== null) for (const q of [-2, -1, 1, 2]) if (want(i + q, side) < want(i, side) && place4bus(i + q, side) !== null) { z = null; break; }
  if (STOPS.size > 3000) STOPS.clear(); STOPS.set(k, z); return z;
}

// Camera keys, one per chunk centre.
const LOW = [9, 10, 7.5, 7, 6.5], HIGH = [34, 30, 24, 26, 20];
function key(i) {
  // through a hall the camera keeps to the middle, over the lower bridge and under the upper one
  if (hall(i)) return { y: 8.1, x: (hash(i, 22) - 0.5) * 2, pitch: -0.05, yaw: (hash(i, 24) - 0.5) * 0.16 };
  const d = district(i), by = hall(i - 1) || hall(i + 1);
  const h = by ? hash(i, 21) * 0.2 : hash(i, 21) ** 1.4;
  const y = LOW[d] + (HIGH[d] - LOW[d]) * h * h * (3 - 2 * h);
  if (by) return { y: Math.min(y, 11), x: (hash(i, 22) - 0.5) * 7, pitch: 0.02, yaw: (hash(i, 24) - 0.5) * 0.3 };
  const up = d === 2 ? 0.15 : d === 4 ? 0.03 : 0.01;
  return {
    y,
    x: (hash(i, 22) - 0.5) * 13,
    pitch: up + (hash(i, 23) - 0.45) * 0.16 - (y - 16) * 0.0035,
    yaw: (hash(i, 24) - 0.5) * 0.62,
  };
}
const cr = (a, b, c, d, t) => 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t * t * t);

export function camAt(z) {
  const f = z / L - 0.5, i = Math.floor(f), t = f - i;
  const a = key(i - 1), b = key(i), c = key(i + 1), d = key(i + 2);
  const m = k => cr(a[k], b[k], c[k], d[k], t);
  const off = m('x'), sl = pathDX(z), n = 1 / Math.hypot(1, sl);
  return { x: pathX(z) + off * n, y: Math.max(5.6, m('y')), z: z - off * sl * n, off, pitch: m('pitch'), yaw: m('yaw'), heading: Math.atan(sl) };
}

export { TAU };
