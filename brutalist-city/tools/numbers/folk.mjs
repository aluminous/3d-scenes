// How people move, and the nets of everybody and of everything they carry, at every level of detail.
import { bakeClips, REST, J, BIKE, STRIDE_OF, PACE, LAST } from '../../js/gait.js';
import { crowd } from '../../js/body.js';

export default function* () {
  const { w, h, data } = bakeClips();
  yield ['poses', [w, h, ...data]];
  yield ['rest', [...REST.flat(), ...J.armDir]];
  yield ['bicycle', [0, ...BIKE.bb, BIKE.crank, 0, ...BIKE.saddle, ...BIKE.grip]];
  yield ['clips', STRIDE_OF.flatMap((s, i) => [s, PACE[i], LAST[i]])];
  for (const [i, levels] of crowd().entries()) for (const [q, { verts, n, index }] of levels.entries()) {
    // a vertex has ten words: the fourth and the last two hold bytes, all others are floats
    const f = new Float32Array(verts), b = new Uint8Array(verts), floats = [], bytes = new Uint8Array(n * 12);
    for (let v = 0; v < n; v++) {
      const at = v * 10; floats.push(...f.subarray(at, at + 3), ...f.subarray(at + 4, at + 8));
      bytes.set([...b.subarray(at * 4 + 12, at * 4 + 16), ...b.subarray(at * 4 + 32, at * 4 + 40)], v * 12);
      for (let c = 0; c < 3; c++) bytes[v * 12 + c] += 128;
    }
    yield [`${i}/${q}/floats`, floats]; yield [`${i}/${q}/bytes`, bytes]; yield [`${i}/${q}/index`, index];
  }
}
