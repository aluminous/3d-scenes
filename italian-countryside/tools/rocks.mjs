// Simplifies the scanned rocks to several degrees and writes ../assets/rocks.bin.
//
// Whole numbers, low byte first: how many meshes; then for each mesh the number of vertices and of indices, its lower corner
// and its size as 6 floats, the vertices (x y z within the box and a spare as 4 x 16 bit, normal and a spare as 4 x 8 bit, u v
// as 2 x 16 bit) and the indices as 16 bit each, filled up to a multiple of 4 bytes.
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

const parts = [];
function add(label, m, triangles) {
  const count = m.p.length / 3, look = new Float32Array(count * 5);
  for (let i = 0; i < count; i++) look.set([...m.n.subarray(i * 3, i * 3 + 3), ...m.uv.subarray(i * 2, i * 2 + 2)], i * 5);
  const [index] = Simplifier.simplifyWithAttributes(m.index, m.p, 3, look, 5, [.25, .25, .25, .5, .5], null, triangles * 3, 1, []);
  const seen = new Map(), order = [];
  const out = Array.from(index, i => {
    if (!seen.has(i)) { seen.set(i, order.length); order.push(i); }
    return seen.get(i);
  });
  const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9];
  for (const i of order) for (let j = 0; j < 3; j++) { lo[j] = Math.min(lo[j], m.p[i * 3 + j]); hi[j] = Math.max(hi[j], m.p[i * 3 + j]); }
  const size = hi.map((v, j) => v - lo[j]);
  const b = Buffer.alloc(32 + order.length * 16 + Math.ceil(out.length / 2) * 4);
  b.writeUInt32LE(order.length, 0); b.writeUInt32LE(out.length, 4);
  for (let j = 0; j < 3; j++) { b.writeFloatLE(lo[j], 8 + j * 4); b.writeFloatLE(size[j], 20 + j * 4); }
  order.forEach((i, k) => {
    const at = 32 + k * 16;
    for (let j = 0; j < 3; j++) b.writeUInt16LE(Math.round((m.p[i * 3 + j] - lo[j]) / size[j] * 65535), at + j * 2);
    for (let j = 0; j < 3; j++) b.writeInt8(Math.max(-127, Math.min(127, Math.round(m.n[i * 3 + j] * 127))), at + 8 + j);
    const wrap = v => Math.max(0, Math.min(65535, Math.round(v * 65535)));
    b.writeUInt16LE(wrap(m.uv[i * 2]), at + 12); b.writeUInt16LE(wrap(m.uv[i * 2 + 1]), at + 14);
  });
  out.forEach((v, k) => b.writeUInt16LE(v, 32 + order.length * 16 + k * 2));
  parts.push(b);
  console.log(`${label}: ${m.index.length / 3} -> ${out.length / 3} triangles, ${order.length} vertices, box ${lo.map(v => v.toFixed(2))} + ${size.map(v => v.toFixed(2))}, uv ${Math.min(...m.uv).toFixed(2)}..${Math.max(...m.uv).toFixed(2)}`);
}

for (const name of ['rock_face_01', 'rock_face_02']) for (const triangles of [6000, 1600, 360]) add(name, load(name, 0), triangles);
for (const mesh of [0, 1, 2, 3, 4, 5]) for (const triangles of [4900, 1400, 300]) add('rock_moss_set_01 ' + mesh, load('rock_moss_set_01', mesh), triangles);
const head = Buffer.alloc(4);
head.writeUInt32LE(parts.length);
fs.writeFileSync(HERE + '/../assets/rocks.bin', Buffer.concat([head, ...parts]));
console.log(fs.statSync(HERE + '/../assets/rocks.bin').size >> 10, 'KB');
