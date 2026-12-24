// Compares the numbers of the Rust generator with those of the original in src/, stage by stage.
//
//   node tools/numbers.mjs <place> <seed> [--run a,b|all] [--skip x,y] [--much 0.6] [--show 3] [--exact] [--libm]
//   node tools/numbers.mjs --case <name>[,<name>]|all
//
// Stages run in the order of STAGES. Those named with --run run in Rust, on top of what the original made of all stages before
// them, so each part can be checked long before the others are done. Without --run, every stage that is ported runs.
// --skip leaves steps out on both sides; steps that are not ported yet (`unported!`) are left out by themselves when a city is laid.
// --libm gives the original the sines, logarithms and powers of the port: a difference that is gone with it was one of the last digit only.
// Needs three.js: set THREE to the path of three.module.js if it is not in tools/node_modules.
import fs from 'fs'; import path from 'path'; import { spawnSync } from 'child_process'; import { pathToFileURL } from 'url'; import { createRequire } from 'module';

const ROOT = path.resolve(import.meta.dirname, '..'), OUT = path.join(ROOT, 'out'); fs.mkdirSync(OUT, { recursive: true });
const args = process.argv.slice(2), opt = (n, d) => { const i = args.indexOf('--' + n); if (i < 0) return d; const v = args.splice(i, 2)[1]; return v; };
const flag = n => args.includes(n) && !!args.splice(args.indexOf(n), 1), strict = flag('--exact'); const libm = flag('--libm') && await import('./libm.mjs'); if (libm) (0, eval)(libm.script); const run = opt('run'), skip = new Set((opt('skip') || '').split(',').filter(Boolean)), much = +opt('much', 1), show = +opt('show', 3), kase = opt('case'), profile = opt('profile', 'quick'), [place = 'river', seedText = '7'] = args, seed = +seedText;
// stage → the original's function that does its work, the stages whose results it needs
const STAGES = { lay: [place === 'river' ? 'buildCity' : 'buildPlace', []], roofs: ['roofIndex', ['lay']], net: ['roadNet', ['lay']], prune: ['pruneTrees', ['net', 'roofs']], marks: ['roadMarks', ['net']], ways: ['walkNet', ['net', 'roofs']], bed: ['bedRoads', ['ways', 'prune']], kit: ['furnish', ['bed']], scenes: ['scenes', ['kit']], lamps: ['lampTexture', ['kit']], heights: ['heightTexture', ['lay']], groves: ['plantTrees', ['kit']], leaves: ['growLeaves', ['kit', 'scenes']], traffic: ['makeTraffic', ['kit']], cars: ['drawTraffic', ['traffic', 'scenes']], people: ['makePeople', ['traffic', 'scenes']], street: ['drawStreet', ['traffic', 'scenes']], water: ['waterMesh', ['lay']], land: ['landMeshes', ['bed']], shore: ['shoreTexture', ['lay']], horizon: ['hillMesh', ['lay']], actors: ['makeActors', ['lay']], shapes: ['', []] };

// ── what the port marks as steps
const files = d => fs.readdirSync(d, { withFileTypes: true }).flatMap(f => f.isDirectory() ? files(path.join(d, f.name)) : f.name.endsWith('.rs') ? [path.join(d, f.name)] : []);
const mine = f => { const p = /places[\\/](\w+)/.exec(f)?.[1]; return kase || !p || p === 'mod' || p === place; };   // steps like R.build have the same name in every place, so they count only in the files of this one
const rust = files(path.join(ROOT, 'gen/src')).map(f => { const t = fs.readFileSync(f, 'utf8'); return mine(f) ? t : t.replace(/"R\.\w+"/g, '""'); }).join('\n').replace(/^\s*\/\/.*$/gm, ''), names = k => new Set([...rust.matchAll(new RegExp(`\\b${k}!\\(\\s*"([^"]+)"`, 'g'))].map(m => m[1]));
const steps = names('step'), blank = names('unported'), main = new Set(Object.values(STAGES).map(s => s[0]));
const wanted = run === 'all' ? Object.keys(STAGES) : run ? run.split(',') : Object.keys(STAGES).filter(s => !blank.has(STAGES[s][0]) && s !== 'shapes'), runs = new Set(wanted); for (const s of runs) if (!STAGES[s]) throw new Error(`no stage "${s}"; there are ${Object.keys(STAGES).join(', ')}`);
if (place === 'river') runs.delete('shore'), runs.delete('land'), runs.delete('bed'); else runs.delete('horizon');

// ── the original
const src = process.env.SRC || path.join(ROOT, 'src'), three = process.env.THREE || createRequire(path.join(ROOT, 'tools/x.js')).resolve('three').replace(/three\.cjs$/, 'three.module.js');
let js = fs.readdirSync(src).filter(f => /^([0-2]|3[0-2]|4)\d?.*\.js$/.test(f)).sort().map(f => fs.readFileSync(path.join(src, f), 'utf8')).join('\n').replace(/^const /gm, 'let ');
if (libm) js = libm.powers(js);
const patch = (a, b) => { if (js.split(a).length !== 2) throw new Error('the original has changed: ' + a); js = js.replace(a, () => b); };
patch('const r = () => { a = (a + 0x6D2B79F5) | 0;', 'const r = () => { __draws++; a = (a + 0x6D2B79F5) | 0;'); patch('return this.n++;', '(this.log ||= []).push(++__corners); return this.n++;'); patch('return { N, kind, L, v, s, tr, ds, ok,', 'return { v0, pr, p2, latT, N, kind, L, v, s, tr, ds, ok,');
const parts = new Set([...skip, ...[...blank].filter(n => !main.has(n) && !/Geometry$/.test(n))]), follow = [...new Set([...steps, ...blank])];
const wrap = follow.map(n => { const [a, b] = n.split('.'); return b === undefined ? `if (typeof ${n} === 'function') ${n} = follow('${n}', ${n});` : a === 'R' ? '' : `if (typeof ${a} === 'object' && typeof ${a}.${b} === 'function') ${a}.${b} = follow('${n}', ${a}.${b});`; }).join('\n') +
  `\nfor (const k in PLACES) { const m = PLACES[k].make; if (m) PLACES[k].make = function (...a) { const R = m.apply(this, a); for (const n of ${JSON.stringify(follow.filter(n => n.startsWith('R.')).map(n => n.slice(2)))}) if (typeof R[n] === 'function') R[n] = follow('R.' + n, R[n]); return R; }; }`;
const cases = fs.readdirSync(path.join(ROOT, 'tools/cases')).filter(f => f.endsWith('.js')).map(f => fs.readFileSync(path.join(ROOT, 'tools/cases', f), 'utf8')).join('\n');
const blanks = path.join(ROOT, 'tools/blanks.js'), harness = fs.readFileSync(path.join(ROOT, 'tools/harness.js'), 'utf8').replace('/*WRAP*/', () => wrap).replace('/*CASES*/', () => cases);
const file = path.join(OUT, `original-${process.pid}.mjs`); fs.writeFileSync(file, `import * as THREE from '${pathToFileURL(three)}';\nlet DEFAULT_SEED = 7, __draws = 0, __corners = 0, __trace = null;\n${js}\n${harness}`);
globalThis.LIGHTS = { day: { sun: [-0.62, 0.56, 0.56] } }; if (fs.existsSync(blanks)) await import(pathToFileURL(blanks));
let round = 0; async function original(runs, left, kase) { const need = new Set(), ask = s => { if (need.has(s)) return; need.add(s); STAGES[s][1].forEach(ask); }; runs.forEach(ask); globalThis.OPTIONS = { place, seed, much: { trees: much, cars: much, people: much, card: much < 1 ? 1.6 : 1 }, skip: left, runs, need, kase }; await import(pathToFileURL(file) + '?' + round++); return globalThis.RESULT; }

// ── the file that both sides read and write: length of the header, header, numbers
const KINDS = { Float32Array: 'f32', Float64Array: 'f64', Int32Array: 'i32', Uint32Array: 'u32', Uint16Array: 'u16', Uint8Array: 'u8', Int8Array: 'i8' }, TYPES = Object.fromEntries(Object.entries(KINDS).map(([a, b]) => [b, globalThis[a]]));
function write(f, { arrays, json }) { const list = []; let off = 0; for (const [name, a] of arrays) { list.push([name, KINDS[a.constructor.name], a.length, off]); off += (a.byteLength + 7) & ~7; } const head = Buffer.from(JSON.stringify({ arrays: list, json })), fd = fs.openSync(f, 'w'), n = Buffer.alloc(8), pad = Buffer.alloc(8); n.writeUInt32LE(head.length); fs.writeSync(fd, n); fs.writeSync(fd, head); if (head.length & 7) fs.writeSync(fd, pad, 0, 8 - (head.length & 7)); for (const a of arrays.values()) { fs.writeSync(fd, Buffer.from(a.buffer, a.byteOffset, a.byteLength)); if (a.byteLength & 7) fs.writeSync(fd, pad, 0, 8 - (a.byteLength & 7)); } fs.closeSync(fd); }
function read(f) { const b = fs.readFileSync(f), n = b.readUInt32LE(0), h = JSON.parse(b.subarray(8, 8 + n)), o = 8 + ((n + 7) & ~7), buf = b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength); return { ...h, arrays: new Map(h.arrays.map(([name, t, len, off]) => [name, new TYPES[t](buf, o + off, len)])) }; }

// ── comparing
const near = (a, b, tol) => a === b || (a !== a && b !== b) || (!strict && Math.abs(a - b) <= tol * Math.max(1, Math.abs(a) * 1e-3)), tolOf = n => /\/(nor)$/.test(n) ? 1 : /\/(pos|off)$/.test(n) ? 2e-3 : 1e-3, exact = n => /\/(col|mat|idx|lane|next|outs|kind|st|reg|drop|mend|iC|iD|iCol)$/.test(n), fmt = v => Array.isArray(v) ? '[' + v.map(fmt).join(', ') + ']' : typeof v === 'number' ? String(+v.toFixed(4)) : JSON.stringify(v);
function deep(a, b, at = '', bad = []) { if (bad.length > 400) return bad; if (typeof a === 'number' && typeof b === 'number') { if (!near(a, b, 1e-5)) bad.push([at, a, b]); } else if (a && b && typeof a === 'object' && typeof b === 'object') { if (Array.isArray(a) && a.length !== b.length) bad.push([at + '.length', a.length, b.length]); for (const k of new Set([...Object.keys(a), ...Object.keys(b)])) { if (Array.isArray(a) && (+k >= a.length || +k >= b.length)) continue; deep(a[k], b[k], Array.isArray(a) ? `${at}[${k}]` : `${at}.${k}`, bad); } } else if ((a ?? null) !== (b ?? null)) bad.push([at, a, b]); return bad; }
const WIDTH = { pos: 3, nor: 4, uv: 2, mat: 4, col: 4, off: 3, trees: 7, m: 12, iA: 4, iB: 4, iC: 4, iD: 4, iCol: 4, own: 2, numbers: 18 };
function compare(J, R, stage) {
  const lines = [], of = o => [...o.arrays.keys()].filter(n => n.split('/')[0] === stage && !n.endsWith('/log')), all = [...new Set([...of(J), ...of(R)])]; let good = 0, numbers = 0;
  // the steps both sides went through
  const a = J.trace[stage] || [], b = R.trace?.[stage] || []; let i = 0; while (i < a.length && i < b.length && a[i][0] === b[i][0] && a[i][1] === b[i][1] && a[i][2] === b[i][2]) i++;
  if (i < a.length || i < b.length) { lines.push(`  steps part at number ${i} of ${a.length} (step, random numbers drawn, corners built before it):`); for (let k = Math.max(0, i - 4); k < i; k++) lines.push(`      ${a[k].join(' ')}`); for (let k = i; k < i + 2; k++) lines.push(`    original ${a[k]?.join(' ') ?? '-'}   port ${b[k]?.join(' ') ?? '-'}`); }
  // geometry: the first corner, in the order of building, that is not the same
  const shapes = [...new Set(all.filter(n => /\/(pos|idx)$/.test(n)).map(n => n.replace(/\/\w+$/, '')))], first = [];
  for (const s of shapes) { const g = (o, k) => o.arrays.get(`${s}/${k}`), p = g(J, 'pos'), q = g(R, 'pos'), log = g(J, 'log'); if (!p || !q) { first.push([log?.[0] ?? 0, s, 0, p ? 'missing in the port' : 'only in the port']); continue; }
    let k0 = p.length === q.length ? Infinity : Math.min(p.length, q.length) / 3, w0 = `${p.length / 3} corners, port ${q.length / 3}`; for (const k of ['pos', 'nor', 'off', 'uv', 'mat', 'col']) { const u = g(J, k), v = g(R, k); if (!u || !v) continue; const w = u.length / (p.length / 3), t = exact(`/${k}`) ? 0 : tolOf(`/${k}`); numbers += u.length; for (let i = 0; i < Math.min(u.length, v.length); i++) if (!near(u[i], v[i], t)) { const c = Math.floor(i / w); if (c < k0) { k0 = c; w0 = `${k} ${fmt([...u.slice(c * w, c * w + w)])}, port ${fmt([...v.slice(c * w, c * w + w)])}   at ${fmt([...p.slice(c * 3, c * 3 + 3)])}`; } break; } }
    if (k0 < Infinity) { first.push([log?.[k0] ?? log?.[k0 - 1] ?? k0, s, k0, w0]); continue; } const u = g(J, 'idx'), v = g(R, 'idx'); let t = u && v ? u.findIndex((x, i) => x !== v[i]) : 0; if (u && v && t < 0 && u.length !== v.length) t = Math.min(u.length, v.length); if (t >= 0) first.push([log?.[u?.[t]] ?? 0, s, u?.[t] ?? 0, `triangle ${Math.floor(t / 3)}: ${[...(u || []).slice(t - t % 3, t - t % 3 + 3)]}, port ${[...(v || []).slice(t - t % 3, t - t % 3 + 3)]} (${u?.length} and ${v?.length} indices)`]); else good++; }
  first.sort((x, y) => x[0] - y[0]); if (first.length) { lines.push(`  ${first.length} of ${shapes.length} pieces of geometry differ; the first ones in the order of building:`); for (const [c, s, k, w] of first.slice(0, show)) { let e = null; for (const x of a) { if (x[2] >= c) break; e = x; } lines.push(`    ${s} corner ${k}${e ? ` (built in ${e[0]}, ${e[1]} draws)` : ''}: ${w}`); } }
  for (const n of all.filter(n => !/\/(pos|nor|uv|mat|col|idx|off)$/.test(n) || !shapes.includes(n.replace(/\/\w+$/, '')))) { const u = J.arrays.get(n), v = R.arrays.get(n); if (!u || !v) { lines.push(`  ${n}: ${u ? 'missing in the port' : 'only in the port'}`); continue; } const t = exact(n) ? 0 : tolOf(n); let bad = 0, at = -1; const w = WIDTH[n.split('/').pop()] || 1, cols = new Array(w).fill(0); for (let i = 0; i < Math.min(u.length, v.length); i++) if (!near(u[i], v[i], t)) { cols[i % w]++; if (!bad++) at = i; } numbers += u.length; if (!bad && u.length === v.length) { good++; continue; } const r = Math.floor((at < 0 ? Math.min(u.length, v.length) : at) / w) * w; lines.push(`  ${n}: ${bad} of ${u.length} numbers differ${u.length !== v.length ? `, the port has ${v.length}` : ''}${w > 1 && bad ? ` (by column: ${cols.join(' ')})` : ''}; first in row ${r / w}: ${fmt([...u.slice(r, r + w)])}, port ${fmt([...v.slice(r, r + w)])}`); }
  for (const n of new Set([...Object.keys(J.json), ...Object.keys(R.json)])) { if (n.split('/')[0] !== stage) continue; if (!(n in R.json)) { if (!/\/(context|d|t|built|ground)$/.test(n)) lines.push(`  ${n}: missing in the port`); continue; } const bad = deep(J.json[n], R.json[n]); if (!bad.length) { good++; continue; } lines.push(`  ${n}: ${bad.length > 400 ? 'more than 400' : bad.length} differences`); for (const [at, x, y] of bad.slice(0, show)) lines.push(`      ${at}: ${fmt(x)}, port ${fmt(y)}`); }
  return { lines, good, numbers };
}

// ── both sides
const build = spawnSync('cargo', ['build', '--quiet', '--profile', profile, '-p', 'tabletop-gen', '--features', 'tools', '--bin', 'numbers'], { cwd: ROOT, stdio: 'inherit' }); if (build.status) process.exit(1);
const target = process.env.CARGO_TARGET_DIR || path.join(ROOT, 'target'); let differ = 0;
async function both(runs, kase) {
  const left = kase || runs.has('lay') ? parts : skip, t0 = performance.now(), J = await original(runs, left, kase); J.json.much = globalThis.OPTIONS.much; const t1 = performance.now(), given = path.join(OUT, `given-${process.pid}.bin`), made = path.join(OUT, `made-${process.pid}.bin`); write(given, J);
  const r = spawnSync(path.join(target, profile, 'numbers'), [place, String(seed), given, made, '--skip', [...skip].join(','), ...(kase ? ['--case', kase] : ['--run', [...runs].join(',')])], { stdio: 'inherit' }); if (r.status) { console.log(`${kase || place + ' ' + seed}: the port stopped (${r.signal || r.status})`); differ++; return; } const R = read(made), t2 = performance.now(); fs.rmSync(given); fs.rmSync(made);
  const gone = R.missing.filter(n => !left.has(n)); console.log(`${kase ? 'case ' + kase : `${place} ${seed}, stages ${[...runs].join(' ')}`}   (original ${(t1 - t0).toFixed(0)} ms, port ${(t2 - t1).toFixed(0)} ms with files)${left.size ? `\n  left out: ${[...left].join(' ')}` : ''}${gone.length ? `\n  not ported, but not left out of the original: ${gone.join(' ')}` : ''}`);
  for (const s of kase ? ['case'] : runs) { const { lines, good, numbers } = compare(J, R, s), n = (J.trace[s] || []).length; if (lines.length) differ++; console.log(`${lines.length ? 'DIFFERS' : 'same   '} ${s}: ${numbers.toLocaleString('en')} numbers, ${n} steps${R.time?.[s] !== undefined ? `, port ${R.time[s].toFixed(1)} ms` : ''}${lines.length ? `, ${good} lists the same` : ''}`); lines.forEach(l => console.log(l)); }
}
if (kase) { const all = (await original(new Set(), skip)).cases; for (const k of kase === 'all' ? all : kase.split(',')) await both(new Set(), k); }
else if (runs.has('lay') && parts.size) { await both(new Set(['lay'])); runs.delete('lay'); if (runs.size) await both(runs); }   // with steps left out, the later stages start from the original's city
else await both(runs);
fs.rmSync(file); process.exit(differ ? 1 : 0);
