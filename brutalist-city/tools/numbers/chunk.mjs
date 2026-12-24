// Everything in a finished stretch of city or in a thing, as lists of numbers. Out::chunk in native/src/numbers.rs does the same.
export function* chunk(name, r) {
  const v = new Uint8Array(r.verts), f = new Float32Array(r.verts), W = 10, n = r.n, floats = new Float32Array(n * 7), bytes = new Uint8Array(n * 12);
  for (let i = 0; i < n; i++) {
    for (let k = 0; k < 3; k++) floats[i * 7 + k] = f[i * W + k];
    for (let k = 0; k < 4; k++) { floats[i * 7 + 3 + k] = f[i * W + 4 + k]; bytes[i * 12 + k] = v[i * 40 + 12 + k] + (k < 3 ? 128 : 0); }
    for (let k = 0; k < 8; k++) bytes[i * 12 + 4 + k] = v[i * 40 + 32 + k];
  }
  yield [`${name}/floats`, floats]; yield [`${name}/bytes`, bytes]; yield [`${name}/box`, [r.solid, ...r.min, ...r.max]];
  yield [`${name}/lights`, r.lights.flat()]; yield [`${name}/props`, r.props]; yield [`${name}/folk`, r.folk]; yield [`${name}/ways`, r.ways.flat()];
}
