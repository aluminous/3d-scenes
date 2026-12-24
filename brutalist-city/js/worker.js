import { Builder } from './builder.js';
import { buildChunk, buildFar } from './city.js';
const b = new Builder(120000);
onmessage = async ({ data: { id, far, i, folk } }) => {
  if (folk) { const { crowd } = await import('./body.js'), d = crowd(); postMessage({ folk: d }, d.flat().flatMap(l => [l.verts, l.index.buffer])); return; }
  const r = far ? buildFar(b, i) : buildChunk(b, i);
  postMessage({ id, far, i, ...r }, [r.verts]);
};
