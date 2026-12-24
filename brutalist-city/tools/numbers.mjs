// Compares the numbers of the port with those of the original, before anything is drawn.
//
//   node tools/numbers.mjs write OUT.bin SET[:ARGS] ...      the original's numbers
//   cargo run --profile quick -p native -- numbers OUT.bin SET[:ARGS] ...      the port's
//   node tools/numbers.mjs compare ORIGINAL.bin PORT.bin     exits with 1 if they differ by more than rounding
//
// The sets are in tools/numbers/ and in native/src/numbers/, one file each with the same name. A file of numbers is a row of
// records: the length of a name and the name, 'f' or 'b' for 32-bit floats or bytes, how many, and the numbers.
import fs from 'node:fs';

const [, , what, ...rest] = process.argv;

if (what === 'write') {
  const [out, ...sets] = rest, parts = [];
  const u32 = n => { const b = Buffer.alloc(4); b.writeUInt32LE(n); return b; };
  for (const set of sets) {
    const [name, args = ''] = set.split(':');
    const { default: numbers } = await import(`./numbers/${name}.mjs`);
    for (const [key, list] of numbers(args)) {
      const bytes = list instanceof Uint8Array, data = bytes ? list : Float32Array.from(list), label = Buffer.from(`${name}/${key}`);
      parts.push(u32(label.length), label, Buffer.from(bytes ? 'b' : 'f'), u32(data.length), Buffer.from(data.buffer, data.byteOffset, data.byteLength));
    }
  }
  fs.writeFileSync(out, Buffer.concat(parts));
} else if (what === 'compare') {
  const read = file => {
    const b = fs.readFileSync(file), all = new Map();
    for (let at = 0; at < b.length;) {
      const n = b.readUInt32LE(at), name = b.toString('utf8', at + 4, at + 4 + n), kind = String.fromCharCode(b[at + 4 + n]), count = b.readUInt32LE(at + 5 + n);
      at += 9 + n;
      const size = count * (kind === 'f' ? 4 : 1), copy = Uint8Array.from(b.subarray(at, at + size));
      all.set(name, kind === 'f' ? new Float32Array(copy.buffer) : copy);
      at += size;
    }
    return all;
  };
  const [a, b] = rest.map(read);
  let bad = 0, fine = 0, values = 0;
  for (const name of new Set([...a.keys(), ...b.keys()])) {
    const p = a.get(name), q = b.get(name);
    if (!p || !q) { bad++; console.log(`${name}: only in the ${p ? 'original' : 'port'}`); continue; }
    if (p.length !== q.length) { bad++; console.log(`${name}: ${p.length} numbers in the original, ${q.length} in the port`); continue; }
    let off = 0, most = 0, first = -1;
    for (let i = 0; i < p.length; i++) {
      const d = Math.abs(p[i] - q[i]), same = p instanceof Float32Array ? d <= 2e-5 + 2e-6 * Math.abs(p[i]) || (p[i] !== p[i] && q[i] !== q[i]) : d <= 1;
      if (!same) { off++; if (first < 0) first = i; }
      if (d > most) most = d;
    }
    values += p.length;
    if (off) { bad++; console.log(`${name}: ${off} of ${p.length} differ, at most by ${most.toPrecision(3)}; first at ${first}: ${p[first]} and ${q[first]}`); } else fine++;
  }
  console.log(`${fine} lists the same, ${bad} not; ${values} numbers`);
  process.exitCode = bad ? 1 : 0;
} else console.log('write or compare? See the top of this file.');
