// Everything the city is built of. city:FROM..TO are chunks, city:farFROM..TO strips of the skyline. Without arguments, all that is worth comparing.
import { Builder } from '../../js/builder.js';
import { buildChunk, buildFar } from '../../js/city.js';
import { chunk } from './chunk.mjs';

export default function* (args) {
  const b = new Builder(120000);
  for (const part of (args || '-20..260,far-2..40').split(',')) {
    const far = part.startsWith('far'), [from, to] = part.replace('far', '').split('..').map(Number);
    for (let i = from; i < to; i++) yield* chunk(part.replace(/[-\d.]+$/, '') + i, far ? buildFar(b, i) : buildChunk(b, i));
  }
}
