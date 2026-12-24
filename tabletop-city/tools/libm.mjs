// The port's sines, logarithms, powers and the like for the original, so that both sides get the same last digit; every browser rounds its
// own a little differently. Some choices of the original hang on that digit, such as the longer of two equal sides of a block.
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..');
const built = spawnSync('cargo', ['build', '-q', '--release', '-p', 'maths', '--target', 'wasm32-unknown-unknown'], { cwd: root, stdio: 'inherit' });
if (built.status) throw new Error('the maths functions could not be built');
const wasm = readFileSync(join(process.env.CARGO_TARGET_DIR || join(root, 'target'), 'wasm32-unknown-unknown/release/maths.wasm')).toString('base64');
/** Puts the functions in place of the browser's: the text of a script for a page. */
export const script = `{
  const bytes = Uint8Array.from(atob('${wasm}'), c => c.charCodeAt(0)), all = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
  for (const name in all) if (name.startsWith('same_')) Math[name.slice(5)] = all[name];
}`;

// The operator ** does not go through Math.pow: writes `a ** b` as a call of it. Squares are exact anyway and stay.
export const powers = js => {
  const OPEN = { ')': '(', ']': '[' }, SHUT = { '(': ')', '[': ']' }, word = c => /[\w$.]/.test(c);
  const over = (i, step, pair) => { for (let depth = 0; ; i += step) { const c = js[i]; if (c in pair) depth++; else if (Object.values(pair).includes(c)) depth--; if (!depth) return i + step; } };   // past a bracket and what is in it
  for (let k = 0; (k = js.indexOf(' ** ', k)) >= 0;) {
    let a = k - 1, b = k + 4; while (js[a] in OPEN || word(js[a])) a = js[a] in OPEN ? over(a, -1, OPEN) : a - 1; if (js[b] === '-') b++; while (js[b] in SHUT || word(js[b])) b = js[b] in SHUT ? over(b, 1, SHUT) : b + 1;
    const exponent = js.slice(k + 4, b); if (exponent === '2') { k = b; continue; } js = `${js.slice(0, a + 1)}Math.pow(${js.slice(a + 1, k)}, ${exponent})${js.slice(b)}`; k = a + 1;
  }
  return js;
};
