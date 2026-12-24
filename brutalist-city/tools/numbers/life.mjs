// Everything that moves, at several places, hours and kinds of weather, from the air and on foot.
import { Life, REC, BEAM } from '../../js/life.js';
import { environment, WEATHER } from '../../js/env.js';
import { camAt, hash, L } from '../../js/path.js';

// the parts of a visit: when each begins, where if not where the last one ended, and on which side of the street if on foot
const fly = z => [[0, z, null]], walk = z => [[0, z, null], [5, null, 1], [60, null, null], [75, null, -1]];
const jump = [[0, 38, -1], [20, 4290, null], [40, 2905, 1], [60, 735, null], [80, 640, 1], [100, 262, null], [120, 300, null]];

// name, parts, meters a second in the air, hour, weather, weather from 20 to 60 s, how few, seconds
const SCENES = [
  ['street', fly(60), 0, 11, 'clear', 'clear', 1, 160],
  ['crossing', fly(80), 0, 17.6, 'clear', 'rain', 1, 160],
  ['stops', fly(640), 0, 8.6, 'clear', 'clear', 1, 200],
  ['stops in the rain', fly(740), 0, 20, 'haze', 'rain', 1, 200],
  ['hall', fly(230), .7, 14, 'overcast', 'storm', 1, 100],
  ['canal', fly(4290), 0, 19, 'haze', 'fog', 1, 60],
  ['garden', fly(2905), 0, 12, 'clear', 'clear', 1, 120],
  ['flight', fly(60), 12, 16.5, 'clear', 'rain', 1, 300],
  ['flight at night', fly(900), 12, 22.5, 'storm', 'clear', 1, 120],
  ['fast flight in the snow', fly(1500), 60, 7, 'snow', 'snow', .6, 100],
  ['on foot', walk(60), 12, 11, 'clear', 'clear', 1, 200],
  ['on foot at the stops', walk(650), 12, 17, 'clear', 'rain', 1, 200],
  ['on foot in the garden', walk(2905), 3, 13, 'clear', 'clear', .6, 120],
  ['from place to place', jump, 5, 10.6, 'clear', 'rain', 1, 140],
];

// made-up set routes: two flyovers and two ways for people in every stretch
const stretch = i => ({ z0: i * L, ways: [
  [0, -66, 7.2, 20, 66, 7.2, 20, 9, 21, hash(i, 1), -1, 0],
  [0, 66, 7.2, 24, -66, 8.4, 30, 7.5, 17, hash(i, 2), -1, 0],
  [1, 14, 4.5, 3, 14, 4.5, 61, 1.1, 8, hash(i, 3), .3, .6],
  [1, -13, 1, 30, -20, 5, 40, .9, 3, hash(i, 4), -1, 0],
] });

function* play([name, parts, speed, start, first, then, few, seconds]) {
  const life = new Life({ few }), w = { ...WEATHER[first] }; let list = [], piece = 0, z = 0, eye = null, part = null;
  for (let frame = 0, t = 0; t < seconds; frame++) {
    const dt = [1 / 60, 1 / 30, .05, .13][frame % 4], to = WEATHER[t > 20 && t < 60 ? then : first]; t += dt;
    for (const k in to) if (typeof to[k] === 'number') w[k] += (to[k] - w[k]) * (1 - Math.exp(-dt / 2));
    const now = parts.findLast(p => t >= p[0]);
    if (now !== part) { part = now; if (life.me) z = life.me.z; life.leave(); z = part[1] ?? z; if (part[2]) life.join(z, part[2], 1.35); eye = null; }
    if (life.me) life.me.v0 = t % 40 < 20 ? 1.35 : t % 40 < 30 ? 2.6 : 0; else z += speed * dt;
    const p = camAt(z), hour = (start + t / 300) % 24, E = environment(hour, w), near = []; E.hour = hour;
    for (let i = Math.floor(z / L) - 3; i < Math.floor(z / L) + 9; i++) near.push(stretch(i));
    const head = () => { const [x, y, z] = life.spot(); return eye = [x, y + 1.66, z]; };
    life.update(eye || [p.x, p.y, p.z], t, dt, w, E, near, life.me ? head : null);
    if (frame % 9 === 0) {
      list.push(life.n, life.nb); for (const v of life.data.subarray(0, life.n * REC)) list.push(v); for (const v of life.beams.subarray(0, life.nb * BEAM)) list.push(v);
      if (life.me) list.push(...life.spot(), life.me.v, life.me.ph, life.me.mo, life.me.mz);
    }
    if (Math.floor(t / 20) > piece) { yield [`${name}, from ${piece * 20} s`, list]; list = []; piece++; }
  }
}

// args: the name of one scene, or nothing for all
export default function* (args) { for (const s of SCENES) if (!args || s[0] === args) yield* play(s); }
