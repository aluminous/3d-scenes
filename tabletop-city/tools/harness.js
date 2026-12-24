// Runs the original generator stage by stage and lists all numbers it makes, under the names that gen/src/check.rs uses.
// tools/numbers.mjs puts this file behind the original's own source files, so that everything there can be called here.
const { place, seed, much, skip, runs, kase } = globalThis.OPTIONS, OUT = new Map(), JSONS = {}, TRACE = {}; let __stage = '';

// ── following the original: every function that the port marks as a step is wrapped
const NONE = { joinBridge: () => null, linkBridge: () => null, reserve: () => null, pickStations: () => [], tunnels: () => [], slope: () => false, landMeshes: () => ({ soft: new Buf(), cards: new Builder(1280) }), suspend: () => ({ skip: () => false, c: [0, 0, 0], dir: [0, 0] }), stayed: () => ({ skip: () => false, c: [0, 0, 0], dir: [0, 0] }), rowHouses: () => 0, boxPaint: () => NOTEX([128, 128, 128]), ...globalThis.BLANKS };
const follow = (name, f) => { const out = skip.has(name), none = NONE[name.split('.').pop()] || (() => {}); return function (...a) { __trace?.push([name, __draws, __corners]); return out ? none(...a) : f.apply(this, a); }; };
/*WRAP*/

// ── listing
const put = (name, a) => OUT.set(name, a.slice()), say = (name, v) => { JSONS[name] = v === undefined ? null : JSON.parse(JSON.stringify(v)); };
const putBuf = (name, b, from = [0, 0]) => { if (!b.n) return; const [n0, m0] = from; for (const [k, w] of [['pos', 3], ['nor', 4], ['uv', 2], ['mat', 4], ['col', 4]]) OUT.set(`${name}/${k}`, b[k].slice(n0 * w, b.n * w)); OUT.set(`${name}/idx`, b.idx.slice(m0, b.m)); OUT.set(`${name}/log`, Float64Array.from((b.log || []).slice(n0))); };
const sizes = B => new Map([...B.chunks].map(([k, b]) => [k, [b.n, b.m]])), putBuilder = (name, B, from) => { for (const [k, b] of B.chunks) { const f = from?.get(k) || [0, 0]; if (b.n > f[0]) putBuf(`${name}/${k}`, b, f); } };
// a finished three.js geometry
const putGeo = (name, g) => { for (const k in g.attributes) { const a = g.attributes[k]; if (a.isInstancedBufferAttribute) continue; put(`${name}/${{ position: 'pos', normal: 'nor', aOff: 'off', aMat: 'mat', aCol: 'col' }[k] || k}`, a.array.slice(0, a.count * a.itemSize)); } put(`${name}/idx`, Uint32Array.from(g.index.array.slice(0, g.drawRange.count === Infinity ? undefined : g.drawRange.count))); };
const line = p => ({ p: p.closed ? p.p.slice(0, -1) : p.p, closed: !!p.closed, s: [...p.s] }), or = (v, o) => v === undefined ? o : v, end = e => e ? { t: e.t, k: e.k, zebra: e.z0 === undefined ? null : [e.z0, e.z1] } : null;
// all trees that were ever planted, in that order; the last number tells which were taken out again
const planted = [], treeRows = list => { const now = new Set(list), had = new Set(planted); for (const t of list) if (!had.has(t)) planted.push(t); const a = new Float64Array(planted.length * 7); planted.forEach((t, i) => { for (let k = 0; k < 5; k++) a[i * 7 + k] = t[k]; a[i * 7 + 5] = t[5] ?? NaN; a[i * 7 + 6] = now.has(t) ? 0 : 1; }); return a; };
const cityData = c => ({
  sea: c.sea ?? -5, trains: c.trains || 6, stations: c.stations || [], circles: c.circles || [], beacons: c.beacons || [], beacons2: c.beacons2 || [],
  tops: c.heightPolys.map(h => ({ p: h[0], y: h[1], base: or(h[2], null) })), ponds: (c.ponds || []).map(p => ({ p: [...p], y: or(p.y, null) })), lakes: (c.lakes || []).map(p => ({ p: [...p], y: or(p.y, null) })),
  streets: (c.streets || []).map(s => ({ p: s.p, w: s.w, av: !!s.av, deck: !!s.deck, a: end(s.a), b: end(s.b), u0: s.u0 || 0, one: s.one || 0, off: s.off || 0, brick: !!s.brick, closed: !!s.closed, quay: !!s.quay, trucks: !!s.trucks })),
  walks: (c.walks || []).map(w => ({ p: w.p, w: w.w, kind: w.kind, closed: !!w.closed, bank: w.bank || 0 })), lots: (c.lots || []).map(l => ({ p: l.slice(0, 3), u: l.slice(3, 5), tint: l[5] })),
  views: Object.fromEntries(Object.entries(c.views).map(([k, v]) => [k, view1(v)])), highways: (c.roads || []).map(d => ({ path: line(d.path), lanes: d.lanes, w: d.w, n: d.n })),
  bores: (c.bores || []).map(b => ({ way: b[0] === c.C?.R?.road ? 'Road' : 'Track', i0: b[1], i1: b[2] })), lanes: (c.lanes || []).map(l => ({ kind: l.kind, path: line(l.path), v: l.v, s0: l.s0, scale: l.scale })),
  moored: (c.moored || []).map(m => ({ kind: m[0], x: m[1], z: m[2], angle: m[3], scale: m[4] ?? 1 })), wheel: c.wheel ? { c: c.wheel.c, r: c.wheel.R, u: c.wheel.u, v: c.wheel.v, n: c.wheel.n } : null,
  turbines: (c.turbines || []).map(t => ({ p: t.p, u: t.u })), mills: (c.mills || []).map(t => ({ p: t.p, u: t.u, scale: t.S, v: t.v })),
}), view1 = v => ({ label: v.label, target: v.target, az: v.az, el: v.el, dist: v.dist, was: v.was ? [v.was[0], v.was[1]] : null });
const putCity = (name, c) => { say(`${name}/city`, cityData(c)); put(`${name}/trees`, treeRows(c.trees)); putBuilder(`${name}/B`, c.B); putBuilder(`${name}/G`, c.G); };
const putField = (name, f) => { if (!f) return; put(name, f.a); say(name, [f.x0, f.z0, f.cell, f.nx, f.nz]); };
// facts about a place, and what the original takes where a place does not say
const FACTS = { sink: 2.6, steep: 0.27, palms: 0, treeStep: 11, treeSize: [0.8, 1.5], maxTrees: 26000, streetTrees: 1, woodTone: 1, pineTone: 0, card: 5, cardFar: 2, snow: 1e5, crags: 0, balloons: [], reach: null, suns: null, air: null };
const putContext = (name, c) => { const C = c.C, R = C?.R; if (!C) { say(`${name}/context`, { track: line(c.rail), road: line(c.hway) }); return; }
  say(`${name}/context`, { facts: { ...Object.fromEntries(Object.entries(FACTS).map(([k, v]) => [k, or(R[k], v)])), arches: !!R.arches, homes: !!R.homes, view: [R.view.target, R.view.az, R.view.el, R.view.dist] }, track: R.track ? line(R.track) : null, road: R.road ? line(R.road) : null, flats: C.flats, keep: (C.keep || []).map(k => k.slice(0, 3)), gates: (C.gates || []).map(k => k.slice(0, 3)), paved: C.paved || [] });
  putField(`${name}/d`, C.D); putField(`${name}/t`, C.T); putField(`${name}/built`, C.built); putField(`${name}/ground`, c.land.ground); put(`${name}/drop`, c.land.drop); put(`${name}/mend`, c.land.mend || new Uint8Array(336 * 336));
  C.grids.forEach((g, i) => { put(`${name}/grid${i}/p`, Float64Array.from(g.P.flat())); put(`${name}/grid${i}/h`, Float32Array.from(g.h)); put(`${name}/grid${i}/st`, Int32Array.from(g.st)); put(`${name}/grid${i}/reg`, Int32Array.from(g.reg)); }); };

// ── cameras to look from
const eyesOf = list => list.map(v => { const cam = new THREE.PerspectiveCamera(28 + 17 * (1 - smooth(0.2, 0.46, v.el)) * smooth(480, 1000, v.dist), 1.6, 12, 13000), c = Math.cos(v.el); cam.position.set(v.target[0] + Math.sin(v.az) * c * v.dist, v.target[1] + Math.sin(v.el) * v.dist, v.target[2] + Math.cos(v.az) * c * v.dist); cam.lookAt(...v.target); cam.updateMatrixWorld(); return cam; });
const eyeData = cam => { const F = new THREE.Frustum().setFromProjectionMatrix(new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse)), d = cam.getWorldDirection(new THREE.Vector3()); return { p: cam.position.toArray(), dir: d.toArray(), fov: cam.fov, planes: F.planes.slice(0, 4).map(q => [...q.normal.toArray(), q.constant]) }; };
const mats = new Proxy({}, { get: () => null }), pile = [], group = { add(...o) { pile.push(...o); } };
const putThings = (name, m) => { const g = m.geometry || m, n = g.instanceCount; for (const [k, w] of [['iA', 4], ['iB', 4], ['iCol', 4], ['iC', 4], ['iD', 4]]) if (g.attributes[k]) put(`${name}/${k}`, g.attributes[k].array.slice(0, n * w)); };
const putPlaced = (name, m, n = m.count) => { put(`${name}/m`, rows(m.instanceMatrix.array, n)); }, rows = (a, n) => { const o = new Float32Array(n * 12); for (let i = 0; i < n; i++) for (let r = 0; r < 3; r++) for (let c = 0; c < 4; c++) o[i * 12 + r * 4 + c] = a[i * 16 + c * 4 + r]; return o; };

// ── the stages, in the order in which the page runs them
const S = {}, HEARD = {}, STAGES = {
  lay() { const c = S.c = place === 'river' ? buildCity(seed, {}) : buildPlace(place, seed); putCity('lay', c); putContext('lay', c);
    // later stages ask for the density of the town: note what they ask and what they hear
    const heard = JSONS.dens = [], d = c.dens || c.C.dens, f = (x, z) => { const v = d.call(c.C?.R, x, z); heard.push([x, z, v]); return v; }; if (c.dens) c.dens = f; if (c.C) c.C.dens = f; if (c.R) c.R.dens = f;
    // and the same for open country: x, z, slope, answer
    for (const k of ['hill', 'wood', 'field']) { const R = c.R, ask = R?.[k]; if (!ask) continue; const l = HEARD[k] = []; R[k] = (...a) => { const v = ask.apply(R, a); l.push(a[0], a[1], k === 'hill' ? 0 : a[3], v); return v; }; } },
  roofs() { const c = S.c; roofIndex(c); const r = makeRng(99), n = 20000, a = [0, 1, 2, 3].map(() => new Float64Array(n)), s = []; for (let i = 0; i < n; i++) { const x = r.range(-1800, 1800), z = r.range(-2000, 1500); a[0][i] = c.roofAt(x, z); a[1][i] = c.tallAt(x, z); a[2][i] = c.crownAt(x, z); a[3][i] = c.wetAt(x, r.range(-1, 3), z) ? 1 : 0; } ['roof', 'tall', 'crown', 'wet'].forEach((k, i) => put(`roofs/${k}`, a[i]));
    for (let i = 0; i < 60; i++) { const x = r.range(-1300, 1300), z = r.range(-1500, 1100), p = [x, c.roofAt(x, z) + 1, z], az = r.range(-3, 3), el = r.range(0.15, 0.8), d = r.range(60, 500); s.push([c.sight(...p, az, el, d), c.sight(...p, az, el, d, true), ...c.hidden(p, az, el, d), c.facing(p, az, el, d), c.facing(p, az, el, d, { leafy: 0.3 }), c.facing(p, az, el, d, { top: 0.4, now: az + 0.3, n: 13, calm: 0.05 })]); } say('roofs/sight', s); },
  net() { const N = S.N = S.c.net = roadNet(S.c); say('net/n', [N.n, N.cells]); for (const [k, r] of Object.entries(NET)) put(`net/${r}`, N[k]); put('net/pts', N.pts); const arms = [], id = new Map(), num = new Map(N.edges.map((e, i) => [e, i])); for (const J of N.junctions) for (const a of J.arms) { id.set(a, arms.length); arms.push(a); }
    say('net/arms', arms.map(a => ({ edge: num.get(a.e), end: a.end, w: a.w, o: a.o, p: a.p.slice(0, 3), t: a.t, k: a.k, zebra: a.z1 === undefined ? null : [a.z0, a.z1], ds: a.ds, g: a.g, z: a.z >= 0 ? a.z : null, fresh: !!a.fresh, plain: !!a.plain })));
    say('net/junctions', N.junctions.map(J => ({ x: J.x, y: J.y, z: J.z, r: J.r, arms: J.arms.map(a => id.get(a)), sig: !!J.sig, off: J.off, ga: J.ga, gb: J.gb, even: !!J.even, ways: J.ways })));
    say('net/zebras', N.zebras.map(z => ({ x: z.x, y: z.y, z: z.z, d: z.d, o: z.o, half: z.half, deep: z.deep, cell: z.cell, m: z.m, size: z.size, junction: z.J, sig: !!z.sig, g: z.g, arm: id.get(z.arm), av: !!z.av })));
    say('net/edges', N.edges.map(e => ({ p: e.p, c: e.c, len: e.len, w: e.w, av: !!e.av, deck: !!e.deck, one: e.one || 0, off: e.off || 0, brick: !!e.brick, quay: !!e.quay, trucks: !!e.trucks, ring: !!e.loop, u0: (e.u0 || 0) + (e.l0 || 0), mid: e.mid, lanes: e.lanes, ja: or(id.get(e.ja), null), jb: or(id.get(e.jb), null) }))); },
  prune() { pruneTrees(S.c, S.N); put('prune/trees', treeRows(S.c.trees)); },
  marks() { const f = sizes(S.c.G); roadMarks(S.c, S.N); putBuilder('marks/G', S.c.G, f); },
  ways() { const V = S.V = walkNet(S.c, S.N); say('ways/lost', V.lost); say('ways/open', S.N.zebras.map(z => !!z.open)); say('ways/w', V.W.map(w => ({ p: w.p, s: w.s, len: w.len, closed: !!w.closed, w: w.w, kind: w.kind, bank: w.bank, m: w.m, gates: w.gates.map(g => ({ s: g.s, to: g.to, ts: g.ts, z: g.z < 0 ? null : g.z, side: g.side, p: g.p, id: g.id, mate: g.mate })) }))); },
  bed() { bedRoads(S.c, S.N, S.V, much.card); const b = S.c.land?.bed; if (b) { put('bed/soft', b.soft); put('bed/card', b.card); } put('bed/trees', treeRows(S.c.trees)); },
  kit() { const f = [sizes(S.c.B), sizes(S.c.G)], K = S.K = furnish(S.c, S.N, S.V, seed); say('kit/kinds', Object.keys(K.list)); for (const k in K.list) { const L = K.list[k]; put(`kit/${k}`, Float64Array.from(L.flatMap(o => [o.x, o.y, o.z, ...o.h, o.size, ...(o.col || [-1, -1, -1]), ...(o.more ? [o.more.j, o.more.g, o.more.from, o.more.go, o.more.end] : [-1, -1, -1, -1, -1])]))); }
    put('kit/folk', Float64Array.from(K.folk.flat())); put('kit/halts', Float32Array.from(S.N.stop || [])); put('kit/trees', treeRows(S.c.trees)); putBuilder('kit/B', S.c.B, f[0]); putBuilder('kit/G', S.c.G, f[1]); },
  scenes() { const n = S.near = scenes(S.c, S.N, S.K); say('scenes/list', Object.fromEntries(Object.entries(n).map(([k, v]) => [k, view1(v)]))); },
  lamps() { const t = lampTexture(S.K, S.N); put('lamps/data', t.image.data); say('lamps/size', t.image.width); },
  heights() { U.tHm.value = null; heightTexture(S.c); const d = U.tHm.value.image.data, r = makeRng(98), a = new Float64Array(20000); for (let i = 0; i < a.length; i++) a[i] = S.c.heightAt(r.range(-3000, 3000), r.range(-3500, 2600)); put('heights/half', d); put('heights/at', a); say('heights/frame', U.uHm.value.toArray()); },
  groves() { const l = plantTrees(S.c, mats, group, much.trees); say('groves/n', S.c.treeCount); say('groves/list', l.map(m => ({ kind: m.geometry.attributes.iTree.array[1], n: m.count }))); l.forEach((m, i) => { putPlaced(`groves/${i}`, m); put(`groves/${i}/own`, m.geometry.attributes.iTree.array); }); },
  leaves() { const L = growLeaves(S.c, mats, group, much.trees); S.eyes.forEach((e, i) => { L.update(e); L.sets.forEach((s, k) => { if (!s) return; const n = s.m.visible ? s.m.count : 0; say(`leaves/${i}/${k}/n`, n); if (n) { putPlaced(`leaves/${i}/${k}`, s.m); put(`leaves/${i}/${k}/own`, s.a.array.slice(0, n * 2)); } }); }); },
  traffic() { const X = S.X = makeTraffic(S.c, S.N, much.cars, seed); const all = n => { for (const [k, r] of [['kind', 'kind'], ['L', 'l'], ['v', 'v'], ['tr', 'tr'], ['s', 's'], ['brake', 'brake'], ['blink', 'blink'], ['wait', 'wait'], ['cellCar', 'cell_car'], ['cellPed', 'cell_ped'], ['want', 'want'], ['held', 'held'], ['sig', 'sig'], ['v0', 'v0'], ['ds', 'ds'], ['pr', 'was0'], ['p2', 'was1'], ['lat', 'lat'], ['latT', 'lat_t']]) put(`traffic/${n}/${r}`, X[k]); say(`traffic/${n}/time`, [X.time, X.f, X.now]); }; all(0);
    if (runs.has('traffic')) { for (let i = 1; i <= 3; i++) { for (let k = 0; k < 600; k++) X.step(1 / 30); all(i); } const o = [], a = []; for (let c = 0; c < X.N; c++) for (const b of [0.6, X.L[c] * 0.8]) { X.at(c, b, X.f, a, 0); o.push(...a); } put('traffic/at', Float64Array.from(o)); } },
  cars() { const D = drawTraffic(S.c, S.X, mats, group); S.eyes.forEach((e, i) => { D.update(e); D.sets.forEach((m, k) => m && m.geometry.instanceCount && putThings(`cars/${i}/${k}`, m)); }); },
  people() { const P = S.P = makePeople(S.c, S.N, S.X, much.people, seed, S.V, S.K.folk, S.K.list); P.build(mats, group); say('people/n', [P.N, P.figures]); const made = pile.slice(-3).map(m => m.geometry); S.eyes.forEach((e, i) => { for (let k = 0; k < 90; k++) { if (runs.has('traffic')) S.X.step(1 / 30); P.update(e, 1 / 30); if (k === 0 || k === 89) ['fine', 'plain', 'dog'].forEach((n, j) => made[j].instanceCount && putThings(`people/${i}/${k}/${n}`, made[j])); } }); },
  street() { const D = drawStreet(S.c, S.K, mats, group, S.X); say('street/parked', D.parked);
    // each view twice: as it is, and with other lights while the camera stands still
    const { sig } = S.X, was = sig.slice(), { junctions } = S.N, off = junctions.map(J => J.off); S.eyes.forEach((e, i) => { for (const name of [i, `${i}still`]) { D.update(e); D.sets.forEach(s => s.mesh.forEach((m, k) => m && m.geometry.instanceCount && putThings(`street/${name}/${s.kind}/${k}`, m))); sig.forEach((v, k) => { sig[k] = (v + 1) % 3; }); junctions.forEach(J => { J.off += 17; }); } }); sig.set(was); junctions.forEach((J, k) => { J.off = off[k]; }); },
  water() { putGeo('water', waterMesh(S.c, mats).geometry); },
  land() { if (S.c.land) { const { soft, cards } = landMeshes(S.c, much.card); putBuf('land/soft', soft); putBuilder('land/cards', cards); } },
  shore() { if (S.c.shore) { const t = shoreTexture(S.c); put('shore/half', t.image.data); say('shore/size', [t.image.width, t.image.height]); } },
  horizon() { if (!S.c.land) putGeo('horizon', hillMesh(S.c, mats).geometry); },
  actors() { pile.length = 0; const A = makeActors(S.c, mats, group); const list = pile.slice(); for (const t of [0, 10, 137.5]) { A.update(t); list.forEach((m, i) => { if (m.matrixAutoUpdate) m.updateMatrix(); if (m.isInstancedMesh) putPlaced(`actors/${t}/${i}`, m); else put(`actors/${t}/${i}/m`, rows(m.matrix.elements, 1)); }); put(`actors/${t}/boats`, Float32Array.from(U.uBoats.value.flatMap(b => b.toArray()))); } list.forEach((m, i) => putGeo(`actors/shape${i}`, m.geometry)); },
  shapes() { for (let k = 0; k < VKIND; k++) for (const f of [true, false]) putGeo(`shapes/vehicle${k}${f ? 'fine' : 'plain'}`, vehicleGeometry(k, f)); for (const f of [true, false]) putGeo(`shapes/person${f ? 'fine' : 'plain'}`, personGeometry(f)); putGeo('shapes/dog', dogGeometry()); for (let k = 0; k < 3; k++) { putGeo(`shapes/leaf${k}`, leafGeometry(k, 5 + k)); for (const d of [2, 1]) putGeo(`shapes/tree${k}detail${d}`, treeGeometry(d, k, 5 + k)); } for (let k = 0; k < VESSELS; k++) { const g = boatGeometry(k); if (g) putGeo(`shapes/vessel${k}`, g); }
    for (const k of ['mast', 'mastL', 'stand', 'lamp', 'banner', 'lantern', 'post', 'bench', 'cafe', 'stop', 'kiosk', 'bike']) for (const f of [true, false]) { const g = propGeometry(k, f); if (g) putGeo(`shapes/${k}${f ? 'fine' : 'plain'}`, g); } },
};
const NET = { p0: 'p0', m: 'm', len: 'len', v: 'v', lane: 'lane', outs: 'outs', out0: 'out0', outN: 'out_n', next: 'next', gate: 'gate', from: 'from', to: 'to', J: 'jun', grp: 'grp', prio: 'prio', turn: 'turn', cf0: 'cf0', cfN: 'cf_n', cfT: 'cf_t', cfB: 'cf_b', zi: 'zi', zo: 'zo', zr: 'zr', div: 'div', left: 'left', right: 'right', tight: 'tight', want: 'want', stage: 'stage', big: 'big', fast: 'fast', port: 'port', wrap: 'wrap', apart: 'apart', dead: 'dead' };

// ── small cases: one function at a time, on level ground far from the sea. See tools/cases/
const CASES = {};
/*CASES*/
function runCase(name) {
  const rng = makeRng(seed + 100), B = new Builder(640), G = new Builder(1280), c = { place: 'case', seed, B, G, trees: [], roads: [], lanes: [], moored: [], movers: [], views: {}, heightPolys: [], wheel: null, sea: -5, streets: [], walks: [] };
  c.mats = { mAsph: M(LAYER.ASPHALT, TINT.asphalt, 0, 0, 0, 205), mWalk: M(LAYER.PAVERS, TINT.walk, 0, 0, 0, 238), mGrass: M(LAYER.GRASS, TINT.grass, 0, 0, 0, 226), mQuay: M(LAYER.STONE, TINT.quay, 3, 0, 0, 236) }; c.tree = (x, z, s = 1, kind = 0, y) => c.trees.push(y === undefined ? [x, z, s, kind, rng()] : [x, z, s, kind, rng(), y]);
  const box = [-4352, -4752, 2176, 5, 5], C = { rng, R: {}, D: new Field(...box, 300), T: new Field(...box, 0), E: () => 0, shores: [], radius: (x, z) => Math.hypot(x, (z + 250) * 0.92), dens: () => 0.6, hway: NOLINE, rail: NOLINE, ground: () => 0, front: () => 1, overWater: () => false, blocked: () => false, onQuay: () => false, inBuilt: () => false, grids: [], sea: -5, flats: [], keep: [], gates: [] }; c.C = C;
  const out = { put: (k, a) => put(`case/${k}`, a), say: (k, v) => say(`case/${k}`, v), buf: (k, b) => putBuf(`case/${k}`, b), geo: (k, g) => putGeo(`case/${k}`, g) }; CASES[name](c, C, out); putCity('case', c);
}

// ── run
const start = s => { __stage = s; __draws = __corners = 0; __trace = TRACE[s] = []; };
if (kase) { start('case'); runCase(kase); } else for (const s in STAGES) {
  if (!globalThis.OPTIONS.need.has(s)) continue; if (s === 'leaves' || !S.eyes && ['cars', 'people', 'street'].includes(s)) { const c = S.c, v = c.views, l = Object.values(v).slice(0, 2).concat(Object.values(S.near || {})); l.push({ target: [100, 0, -200], az: 0.7, el: 1.2, dist: 260 }, { target: v.downtown ? v.downtown.target.map((q, i) => i === 1 ? 5 : q) : [0, 0, 0], az: -0.5, el: 0.5, dist: 120 }); S.eyes = eyesOf(l); JSONS.eyes = S.eyes.map(eyeData); }
  start(s); STAGES[s]();
}
for (const k in HEARD) put(`heard/${k}`, Float64Array.from(HEARD[k]));
globalThis.RESULT = { arrays: OUT, json: JSONS, trace: TRACE, cases: Object.keys(CASES) };
