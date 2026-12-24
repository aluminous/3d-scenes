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

if (what === 'write') await write(...rest);
else if (what === 'compare') compare(...rest.map(read));
else console.log('write or compare? See the top of this file.');

async function write(out, ...sets) {
  const parts = [];
  for (const set of sets) {
    const [name, args = ''] = set.split(':');
    const { default: numbers } = await import(`./numbers/${name}.mjs`);
    for (const [key, list] of numbers(args)) {
      const bytes = list instanceof Uint8Array;
      const data = bytes ? list : Float32Array.from(list);
      const label = Buffer.from(`${name}/${key}`);
      parts.push(u32(label.length), label, Buffer.from(bytes ? 'b' : 'f'), u32(data.length));
      parts.push(Buffer.from(data.buffer, data.byteOffset, data.byteLength));
    }
  }
  fs.writeFileSync(out, Buffer.concat(parts));
}

function u32(n) {
  const four = Buffer.alloc(4);
  four.writeUInt32LE(n);
  return four;
}

// all lists of a file by their names
function read(file) {
  const b = fs.readFileSync(file), all = new Map();
  for (let at = 0; at < b.length;) {
    const n = b.readUInt32LE(at);
    const name = b.toString('utf8', at + 4, at + 4 + n);
    const floats = b[at + 4 + n] === 'f'.charCodeAt(0);
    const size = b.readUInt32LE(at + 5 + n) * (floats ? 4 : 1);
    at += 9 + n;
    const copy = Uint8Array.from(b.subarray(at, at + size));
    all.set(name, floats ? new Float32Array(copy.buffer) : copy);
    at += size;
  }
  return all;
}

function compare(original, port) {
  let bad = 0, fine = 0, values = 0;
  for (const name of new Set([...original.keys(), ...port.keys()])) {
    const p = original.get(name), q = port.get(name);
    values += p?.length ?? 0;
    const wrong = difference(p, q);
    if (wrong) {
      bad++;
      console.log(`${name}: ${wrong}`);
    } else {
      fine++;
    }
  }
  console.log(`${fine} lists the same, ${bad} not; ${values} numbers`);
  process.exitCode = bad ? 1 : 0;
}

// in words, or nothing if two lists are the same but for rounding
function difference(p, q) {
  if (!p || !q) return `only in the ${p ? 'original' : 'port'}`;
  if (p.length !== q.length) return `${p.length} numbers in the original, ${q.length} in the port`;
  const floats = p instanceof Float32Array;
  let off = 0, most = 0, first = -1;
  for (let i = 0; i < p.length; i++) {
    const d = Math.abs(p[i] - q[i]);
    const same = floats ? d <= 2e-5 + 2e-6 * Math.abs(p[i]) || Number.isNaN(p[i]) && Number.isNaN(q[i]) : d <= 1;
    most = Math.max(most, d || 0);
    if (same) continue;
    off++;
    if (first < 0) first = i;
  }
  if (!off) return '';
  return `${off} of ${p.length} differ, at most by ${most.toPrecision(3)}; first at ${first}: ${p[first]} and ${q[first]}`;
}
