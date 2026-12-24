// The plan of the avenue. plan:FROM..TO, in chunks.
import * as P from '../../js/path.js';

export default function* (args) {
  const [from, to] = (args || '-30..400').split('..').map(Number), chunks = [], sides = [], points = [];
  const districts = { housing: 0, ministry: 1, monolith: 2, water: 3, garden: 4 }, places = { street: 0, canal: 1, hall: 2, garden: 3 };
  const crossings = { sky: 0, road: 1, ribs: 2, portal: 3, oculus: 4 };
  for (let i = from; i < to; i++) {
    chunks.push(districts[P.DISTRICTS[P.district(i)].id], places[P.place(i)], P.hall(i), crossings[P.crossing(i)] ?? -1, P.walkway(i), +P.level(i), +P.bridged(i), P.crossAt(i) ?? -1);
    for (const s of [-1, 1]) sides.push(P.busStop(i, s) ?? -1);
    for (let k = 0; k < 40; k++) {
      const z = (i + k / 40) * P.L, e = P.camAt(z);
      points.push(P.pathX(z), P.pathDX(z), P.roadY(z), P.gardenPath(z), e.x, e.y, e.z, e.off, e.pitch, e.yaw, e.heading);
      for (const s of [-1, 0, 1]) points.push(...P.walkBand(z, s));
    }
  }
  const R = P.rng(12345), chance = [];
  for (let i = 0; i < 300; i++) chance.push(R(), R.r(-3, 5), R.i(2, 9), +R.p(.3), R.pick([1, 2, 3, 4, 5]), P.hash(i, i * 7 - 90), P.hash(-i * 77, 3));
  yield* Object.entries({ chance, chunks, sides, points });
}
