// Simplifies the scanned models to what a forest can afford and writes ../assets/models.json.
// Each vertex is 8 whole numbers: x, y, z in millimetres, normal x, y, z times 127, u, v times 4096.
// Rocks use only part of their texture sheet: that part becomes one cell of the bark atlas, and boxes.json says where it was.
import fs from 'node:fs';
import {MeshoptSimplifier as Simplifier} from 'meshoptimizer';

const HERE = import.meta.dirname, WORK = HERE + '/work/';
await Simplifier.ready;

function load(name, mesh) {
  const gltf = JSON.parse(fs.readFileSync(`${WORK}${name}/m.gltf`));
  const bin = fs.readFileSync(`${WORK}${name}/${gltf.buffers[0].uri}`);
  const prim = gltf.meshes[mesh].primitives[0];
  const read = i => {
    const a = gltf.accessors[i], view = gltf.bufferViews[a.bufferView];
    const n = {SCALAR: 1, VEC2: 2, VEC3: 3}[a.type], start = (view.byteOffset || 0) + (a.byteOffset || 0);
    const [size, get] = {5126: [4, 'readFloatLE'], 5123: [2, 'readUInt16LE'], 5125: [4, 'readUInt32LE']}[a.componentType];
    const stride = view.byteStride || n * size, out = new Float64Array(a.count * n);
    for (let k = 0; k < a.count; k++) for (let j = 0; j < n; j++) out[k * n + j] = bin[get](start + k * stride + j * size);
    return out;
  };
  return {
    p: Float32Array.from(read(prim.attributes.POSITION)), n: Float32Array.from(read(prim.attributes.NORMAL)),
    uv: Float32Array.from(read(prim.attributes.TEXCOORD_0)), index: Uint32Array.from(read(prim.indices)),
  };
}

// Stretches the used part of the texture sheet over the whole cell and returns [x, y, size] of that part.
function ownCell({uv}) {
  const lo = [9, 9], hi = [-9, -9];
  uv.forEach((v, i) => { lo[i % 2] = Math.min(lo[i % 2], v); hi[i % 2] = Math.max(hi[i % 2], v); });
  const size = Math.max(hi[0] - lo[0], hi[1] - lo[1]);
  uv.forEach((v, i) => { uv[i] = (v - lo[i % 2]) / size; });
  return [...lo, size];
}

const models = {}, boxes = {};
function add(name, m, triangles, place) {
  const count = m.p.length / 3, look = new Float32Array(count * 5);
  for (let i = 0; i < count; i++) look.set([...m.n.subarray(i * 3, i * 3 + 3), ...m.uv.subarray(i * 2, i * 2 + 2)], i * 5);
  const [index] = Simplifier.simplifyWithAttributes(m.index, m.p, 3, look, 5, [.25, .25, .25, .6, .6], null, triangles * 3, 1, []);
  const seen = new Map(), v = [], out = [];
  for (const i of index) {
    if (!seen.has(i)) {
      seen.set(i, seen.size);
      v.push(...place([...m.p.subarray(i * 3, i * 3 + 3)]).map(x => Math.round(x * 1000)), ...[...m.n.subarray(i * 3, i * 3 + 3)].map(x => Math.round(x * 127)),
        Math.round(m.uv[i * 2] * 4096), Math.round((1 - m.uv[i * 2 + 1]) * 4096));
    }
    out.push(seen.get(i));
  }
  models[name] = {v, i: out};
  console.log(`${name}: ${m.index.length / 3} -> ${out.length / 3} triangles, ${seen.size} vertices`);
}
const scale = (s, up = 0) => p => [p[0] * s, p[1] * s + up, p[2] * s];

add('fern0', load('fern_02', 0), 1500, scale(1.7));
add('fern1', load('fern_02', 1), 1400, scale(1.8));
for (const [name, mesh, triangles, size] of [['rock0', 0, 1300, .8], ['rock1', 3, 1300, 1], ['rock2', 4, 1400, .9]]) {
  const m = load('rock_moss_set_01', mesh);
  boxes[name] = ownCell(m);
  add(name, m, triangles, scale(size));
}
add('log', load('dead_tree_trunk', 0), 2200, scale(2.1));
add('stump', load('tree_stump_01', 0), 2600, scale(1.35, .12));

{ // the lakeshore boulder, two metres wide and standing on the ground, near and far
  const m = load('namaqualand_boulder_05', 0), lo = [9, 9, 9], hi = [-9, -9, -9];
  boxes.boulder = ownCell(m);
  m.p.forEach((v, i) => { lo[i % 3] = Math.min(lo[i % 3], v); hi[i % 3] = Math.max(hi[i % 3], v); });
  const k = 2 / (hi[0] - lo[0]), middle = [(lo[0] + hi[0]) / 2, lo[1], (lo[2] + hi[2]) / 2];
  for (const [name, triangles] of [['boulder', 1500], ['boulderlo', 140]]) add(name, m, triangles, p => p.map((x, j) => (x - middle[j]) * k));
}

fs.writeFileSync(WORK + 'boxes.json', JSON.stringify(boxes));
fs.writeFileSync(HERE + '/../assets/models.json', '{\n' + Object.entries(models).map(([k, m]) => `"${k}":${JSON.stringify(m)}`).join(',\n') + '\n}\n');
