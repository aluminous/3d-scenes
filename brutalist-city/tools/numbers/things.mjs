// Every small thing at every level of detail, how far each level reaches, and the tables of vehicles.
import { INFO, KINDS, KIND, buildProps } from '../../js/props.js';
import { FLEET, BIKES, PARKED } from '../../js/cars.js';
import { BIKE } from '../../js/gait.js';
import { chunk } from './chunk.mjs';

// a kind that comes in one variant only goes without its number in kinds.rs
const name = kind => (/0$/.test(kind) && KIND[kind.replace(/0$/, '1')] === undefined ? kind.slice(0, -1) : kind);
const vehicle = f => [KIND[f.name], f.share, f.L, f.W, f.wb, f.v, f.acc, f.dip, ...f.seat, f.with ? 1 : 0];

export default function* () {
  const all = buildProps();
  for (const [k, kind] of KINDS.entries()) {
    yield [`${name(kind)}/info`, [k, INFO[k].shade, ...INFO[k].reach]];
    for (const [level, m] of all[k].entries()) {
      const at = `${name(kind)}/${level}`; yield* chunk(at, m); yield [`${at}/clear and radius`, [m.clear, m.r]];
      // what a face is made of and what moves it have to be right to the number, so they come once more as floats: material, part, joint, hub
      const v = new Uint8Array(m.verts), codes = []; for (let i = 0; i < m.n; i++) for (const b of [32, 33, 36, 37, 38, 39]) codes.push(v[i * 40 + b]); yield [`${at}/codes`, codes];
    }
  }
  yield ['fleet', FLEET.flatMap(vehicle)]; yield ['bikes', BIKES.flatMap(vehicle)]; yield ['parked', PARKED.map(kind => KIND[kind])];
  const bus = FLEET.find(f => f.bus); yield ['bus seats', bus.rows.flat()]; yield ['bus door', [bus.door]];
  yield ['bicycle', [...BIKE.bb, BIKE.crank, ...BIKE.saddle, ...BIKE.grip]];
}
