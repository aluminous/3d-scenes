// Whoever is on the move near the camera: cars that follow each other, brake and let people cross,
// buses that pull in at their stops, cyclists, people who walk, wait at the kerb and step round one
// another. A small simulation, kept up only inside a window that travels with the view. Things on
// set routes (flyovers, galleries, boats) are worked out from the clock alone.
import { L, hash, rng, pathX, pathDX, roadY, walkBand, place, open, gardenPath, crossAt, busStop } from './path.js';
import { KIND } from './props.js';
import { FLEET, BIKES } from './cars.js';
import { CLIP, STRIDE_OF, PACE } from './gait.js';
import { dress, ways, ITEM } from './people.js';

const { floor, ceil, abs, min, max, sin, cos, atan, atan2, sqrt, exp, hypot, sign, PI } = Math, TAU = PI * 2, sat = v => min(1, max(0, v)), clamp = (v, a, b) => min(b, max(a, v)), lerp = (a, b, t) => a + (b - a) * t;
const ease = (a, b, x) => { const t = sat((x - a) / (b - a)); return t * t * (3 - 2 * t); }, turn = (a, b, k) => { let d = (b - a) % TAU; if (d > PI) d -= TAU; if (d < -PI) d += TAU; return a + clamp(d, -k, k); };
const mod = (a, n) => a - floor(a / n) * n;
// how far into a tunnel a point is; 0 in the open street
const depth = z => { const i = floor(z / L), t = z - i * L; return open(i) ? 0 : min(open(i - 1) ? t : 1e9, open(i + 1) ? L - t : 1e9); };
for (const f of [...FLEET, ...BIKES]) f.kind = KIND[f.name];
export const REC = 22, BEAM = 8;
const LANE = 1.85, TRACK = 4.48, BAY = 6.55, KERB = 6.35, HALF = 1.8; // metres from the middle of the road; half the width of a crossing
const total = FLEET.reduce((a, f) => a + f.share, 0), vehicle = (h, top = total) => { let k = h * top; for (const f of FLEET) if ((k -= f.share) <= 0) return f; return FLEET[0]; };
const light = total - FLEET.filter(f => f.bus).reduce((a, f) => a + f.share, 0); // buses come last in the list and keep off the flyovers

export class Life {
  constructor(o = {}) { this.data = new Float32Array(REC * 700); this.beams = new Float32Array(BEAM * 48); this.n = this.nb = 0; this.few = o.few || 1; this.at = null; this.R = rng(1); this.cars = { 1: [], '-1': [] }; this.folk = []; this.stops = new Map(); this.debt = {}; this.zebra = new Map(); this.now = this.then = 0; this.me = null; }
  // one line of numbers for the renderer: see renderer.js. People have kinds below zero
  put(kind, items, x, y, z, yaw, size, seed, tall, phase, sky, lamp, show, pitch, mx, my, mz, mp, a = 0, b = 0, c = 0, d = 0) {
    if (show <= .01) return; if ((this.n + 1) * REC > this.data.length) { const o = this.data; this.data = new Float32Array(o.length * 2); this.data.set(o); }
    const D = this.data, C = this.cam; let i = this.n++ * REC; D[i] = kind; D[++i] = items; D[++i] = x - C[0]; D[++i] = y - C[1]; D[++i] = z - C[2]; D[++i] = yaw; D[++i] = size; D[++i] = seed; D[++i] = tall; D[++i] = phase; D[++i] = sky; D[++i] = lamp; D[++i] = show; D[++i] = pitch; D[++i] = mx; D[++i] = my; D[++i] = mz; D[++i] = mp; D[++i] = a; D[++i] = b; D[++i] = c; D[++i] = d;
  }
  // the lamps of a car, at x, y, z, shining the way it is going
  beam(x, y, z, yaw) { if (this.nb * BEAM >= this.beams.length) return; const s = sin(yaw), c = cos(yaw); this.beams.set([x + s * 7.6 - this.cam[0], y - this.cam[1], z + c * 7.6 - this.cam[2], 9.6, 176, 146, 104, 4 + (mod(yaw / TAU, 1)) * .99], this.nb++ * BEAM); }

  // Whoever watches may go on foot. Then they are one more walker among the others: nobody draws them, but everyone makes room
  join(z, side, v0) {
    this.leave(); const m = this.me = { me: true, who: 0, clip: CLIP.walk, items: 0, size: 1, seed: .5, th: 0, side, d: 1, z, u: .5, g: false, v0, v: v0, ph: 0, mix: 0, look: 0, st: 'walk', shown: 1, yaw: null, idle: CLIP.stand, w: 0, vo: 0, off: 0, mo: 0, mz: 0 };
    for (let k = 0; k < 40; k++) { m.z = z + k * .5; m.o = this.line(m); if (!this.folk.some(g => g.shown > .1 && hypot(g.o - m.o, g.z - m.z) < 1.6)) break; } this.folk.push(m);
  }
  leave() { if (this.me) this.folk = this.folk.filter(f => f !== this.me); this.me = null; }
  // where their feet are, and which way the street runs a little further on
  spot() { const m = this.me, dx = pathDX(m.z), n = 1 / hypot(1, dx); return [pathX(m.z) + m.o * n, walkBand(m.z)[2], m.z - m.o * dx * n, atan(pathDX(m.z + 7))]; }

  // eye: on foot, called once everybody has moved, gives the camera its new place
  update(cam, t, dt, W, E, meshes, eye) {
    this.cam = cam; this.t = t; this.dt = dt; this.n = this.nb = 0; const z0 = this.z0 = cam[2], h = E.hour ?? 12, rush = exp(-(((h - 8.6) / 1.3) ** 2)) + exp(-(((h - 17.6) / 1.6) ** 2));
    this.wet = W.rain > .18; this.cold = W.snow > .1 || W.fog > .02 && W.over > .5; this.dark = E.night; this.lamps = E.lamp;
    this.crowd = (this.wet ? .55 : 1) * (1 - .55 * E.night) * (W.storm > .5 ? .6 : 1); this.gap = (30 + 46 * E.night - 9 * rush) / (this.wet ? .95 : 1); this.slip = this.wet || W.snow > .3 ? .86 : 1;
    // somewhere else altogether: start afresh, and let it run for a while unseen so that nobody is caught on a grid
    if (this.at === null || abs(z0 - this.at) > 60) { this.R = rng(floor(z0 / 8) * 31 + 7); this.cars[1].length = this.cars[-1].length = this.folk.length = 0; this.stops.clear(); this.debt = {}; this.edge = null; this.zebra.clear(); this.at = z0; const m = this.me, v = m && m.v0; if (m) { m.v0 = m.v = m.off = 0; m.o = this.line(m); this.folk.push(m); } this.fill(z0); for (let i = 0; i < 90; i++) this.step(.1, z0); if (m) m.v0 = m.v = v; }
    const all = min(dt, .3), n = ceil(all / .05), go = z0 - this.at; this.at = z0; for (let i = n - 1; i >= 0; i--) this.step(all / n, z0 - go * i / n); if (eye) this.cam = eye(); this.show(dt, E); this.routes(t, dt, E, meshes);
  }

  // ---------------------------------------------------------------- one step of the simulation
  step(dt, z0) { this.now += dt; this.edges(z0); this.feet(dt); for (const s of [1, -1]) this.wheels(dt, s); }
  reach() { const f = this.few; return { car: [-220, 640 * f], bike: [-110, 230 * f], foot: [-56, 158 * (f < 1 ? .75 : 1)] }; }
  fill(z0) { const w = this.reach().foot, R = this.R, n = (w[1] - w[0]) * .17; for (const s of [1, -1]) for (let i = 0; i < n; i++) this.walker(s, R.p(.5) ? 1 : -1, z0 + R.r(...w), 1); this.edges(z0); }
  // new arrivals at both ends of the window, so that wherever the camera is there are as many as there should be
  edges(z0) {
    const w = this.reach(), R = this.R, first = this.edge == null, go = first ? 0 : z0 - this.edge, sec = first ? 0 : this.now - this.then; this.edge = z0; this.then = this.now;
    for (const s of [1, -1]) for (const k of ['car', 'bike']) {
      const Q = this.cars[s], b = k === 'bike', a = s > 0 ? z0 + w[k][0] : -z0 - w[k][1], c = s > 0 ? z0 + w[k][1] : -z0 - w[k][0], G = () => (b ? R.p(.2) ? R.r(4, 8) : 10 - 62 * Math.log(1 - R() * .97) : R.p(.36) ? R.r(12, 19) : 13 - this.gap * .92 * Math.log(1 - R() * .97));
      for (let i = Q.length; i--;) if (!Q[i].bike !== b && (Q[i].p < a - 14 || Q[i].p > c + 14)) Q.splice(i, 1);
      const key = k + s; let D = this.debt[key]; if (!D) { // a way that is still empty
        D = this.debt[key] = { lo: c, a: G(), b: G() }; const from = a + R() * 20 - 12; let hi = from; while (hi + D.b < c) { const v = this.car(s, b, hi + D.b), H = v.f.L / 2; D.lo = min(D.lo, v.p - H); D.b = G(); hi = v.p + H; }
        D.b -= c - hi; if (from - D.a > a) { const v = this.car(s, b, from - D.a, 1); D.lo = v.p - v.f.L / 2; D.a = G(); } continue;
      }
      // lo is where the last one ends. If the window has left it behind, it comes back in thought, faster than anybody, so that the next one follows at the right distance and nobody appears in the middle
      D.lo += 15 * sec; let hi = -1e9; for (const v of Q) if (!v.bike !== b) { D.lo = min(D.lo, v.p - v.f.L / 2); hi = max(hi, v.p + v.f.L / 2); } D.lo = max(D.lo, a - 20); hi = max(hi, D.lo);
      // whoever flies faster than the traffic, with all its stops, finds new ones ahead. These are slower, or they would soon be gone again
      const gain = s * go - (b ? 5.2 : 9.2) * this.slip * sec; if (gain > 0) { D.b = max(0, D.b - gain); if (D.b === 0 && hi + 12 < c) { const v = this.car(s, b, c); v.v0 = min(v.v0, (s * go / sec - .5) / this.slip); D.b = v.f.L + G(); } }
      while (D.lo - D.a > a) { const v = this.car(s, b, D.lo - D.a, 1); D.lo = v.p - v.f.L / 2; D.a = G(); }
    }
    // people: a steady field of them walks past either end of the window
    const F = this.folk, [a, c] = w.foot; for (let i = F.length; i--;) { const f = F[i].lead || F[i], q = f.z - z0; if (q < a - 6 || q > c + 6 || f.gone && f.shown <= .02) F.splice(i, 1); }
    if (sec > 0) for (const s of [1, -1]) for (const d of [1, -1]) for (const e of [0, 1]) { const over = v => max(0, (e ? 1 : -1) * (go - d * v * sec)), key = 'f' + s + d + e, D = this.debt[key] ||= { q: 0, n: R() }; D.q += (over(1) + over(1.3) + over(1.6)) / 3 * .085; for (let k = 0; D.q > D.n && k < 40; k++) { D.q -= D.n; D.n = -Math.log(1 - R() * .97); this.walker(s, d, z0 + (e ? c : a) + R.r(-.5, .5), 0); } }
    // some of those at the bus stops are waiting for the bus. A stop is kept until it is 6 m outside, like people: if the camera sways, it would otherwise be found again and again, each time with new ones
    for (let i = floor((z0 + a - 6) / L); i <= (z0 + c + 6) / L; i++) for (const S of [1, -1]) { const z = busStop(i, S), key = i * 2 + (S > 0 ? 1 : 0); if (z === null || z < z0 + a - 6 || z > z0 + c + 6) { this.stops.delete(key); continue; } if (this.stops.has(key) || z < z0 + a || z > z0 + c) continue; this.stops.set(key, z); const n = R.i(1, 4); for (let k = 0; k < n; k++) { const f = this.walker(S, 1, z, 2), q = this.slot(key, k); f.shown = 1; f.slot = k; f.o = q[0]; f.z = q[1]; f.mix = 1; f.v = 0; this.queue(f, key); f.yaw = f.face; f.th *= .8; } }
  }

  // the k-th place at a bus stop: a line along the kerb, back from where the front door will be
  slot(key, k) { const z = this.stops.get(key), S = key & 1 ? 1 : -1; return [S * (9.05 + .13 * sin(k * 2.4 + key)), z - S * (1.5 - .92 * k)]; }
  spare(among) { let k = 0; while (this.folk.some(g => !g.lead && g.slot === k && among(g))) k++; return k; }
  queue(f, key) { const S = key & 1 ? 1 : -1, R = this.R; f.st = 'queue'; f.stop = key; f.face = R.p(.55) ? -S * PI / 2 + R.r(-.2, .95) : (S > 0 ? PI : 0) + R.r(-.35, .35); f.idle = R.pick([CLIP.wait, CLIP.stand, CLIP.stand, CLIP.listen]); }

  // ---------------------------------------------------------------- vehicles. p: metres along the way they are going, o: metres right of the middle of the road
  car(s, bike, p, behind) {
    const R = this.R, f = bike ? BIKES[0] : vehicle(R()), q = R.r(.88, 1.12), v = { s, f, bike, p: p + (behind ? -1 : 1) * f.L / 2, o: bike ? TRACK + R.r(-.25, .25) : LANE + R.r(-.12, .12), seed: R(), roll: R() * 9, a: 0, dive: 0, dv: 0, lean: 0, steer: 0, head: 0, sig: 0, mix: 0, T: R.r(1.05, 1.75), gap: R.r(1.9, 3.1), who: R(), way: R(), state: 'run', k: 0 };
    if (f.name === 'taxi') v.seed = .1266 + .0098 * v.seed; v.home = v.o; v.v0 = bike ? R.r(4.1, 6.4) : f.v * q; v.v = v.v0 * .9; this.cars[s].push(v); return v;
  }
  // a crossing: people gather at the kerb, go over together, and then the road has its turn
  turnOf(n) { let c = this.zebra.get(n); if (!c) this.zebra.set(n, c = { open: null, shut: -99 }); if (c.open !== null && this.now - c.open > 3.6 && !this.folk.some(f => f.zeb === n && f.st === 'cross' && !f.gone)) { c.shut = this.now; c.open = null; } return c; }
  // the way left to the stop line of the next crossing, if v has to stop there. rear: where the vehicle ahead ends, slow: whether it is standing
  giveWay(v, s, rear, slow) {
    const front = v.p + v.f.L / 2; for (let n = floor((s * v.p - 96) / 128) - 1, e = n + 3; n <= e; n++) {
      const zc = crossAt(n); if (zc === null) continue; const d = s * zc - HALF - 1.3 - front; if (d < -1.2 || d > 75) continue; const o = -s * v.o, c = this.turnOf(n); let must = slow && rear < s * zc + HALF + 1 + v.f.L && rear > s * zc - HALF;
      if (!must) for (const f of this.folk) { if (f.zeb !== n || f.shown < .3) continue; if (f.st === 'wait' && f.w > .35 && (c.open !== null || this.now - c.shut > 13)) must = true; else if (f.st === 'cross') { const k = sign(f.to - f.o) || 1; if (k * (o - f.o) > -1.75) must = true; } if (must) break; }
      if (!must) continue; if (v.v * v.v / (2 * max(.3, d)) > (v.held === n ? 7 : 3.4)) continue; v.held = n; return d;
    }
    return 1e9;
  }
  wheels(dt, s) {
    const Q = this.cars[s]; Q.sort((a, b) => a.p - b.p);
    for (let i = 0; i < Q.length; i++) {
      const v = Q[i], f = v.f; let gap = 1e9, vl = 0, rear = 1e9, hold = 1e9; const front = v.p + f.L / 2;
      for (let j = i + 1; j < Q.length; j++) { const u = Q[j], g = u.p - u.f.L / 2 - front; if (g > 90) break; if (g < -(f.L + u.f.L) / 2) continue; // a bus on its way out goes first, and one that has asked for a while is let out by whoever can stop in comfort
        if (u.f.bus && (u.state === 'out' ? g > -1.2 && u.o > v.o + .5 : u.state === 'ask' && u.w < -1 - 3 * v.seed && g > (v.v < .6 ? .2 : .8 + v.v * .3 + v.v * v.v / 6))) { hold = min(hold, g); continue; }
        if (gap < 1e8) { if (g > 45) break; continue; } if (abs(u.o - v.o) > (f.W + u.f.W) / 2 + (v.bike ? .14 : .32) && !this.cuts(v, u, g)) continue; gap = g; vl = u.v; rear = u.p - u.f.L / 2; if (v.bike && u.bike && v.v0 > u.v + .3 && g < 13 && u.v > 1) { v.pass = 1.6; } }
      let v0 = v.v0 * this.slip; const c = roadY(s * (v.p + 6)) - roadY(s * v.p); if (v.bike) v0 *= c > .15 ? .72 : c < -.15 ? 1.2 : 1;
      // Treiber's rule: keep to the speed one likes, keep the distance that speed asks for
      const A = f.acc, B = 2.3, want = (g, u, s0) => { const x = s0 + max(0, v.v * v.T + v.v * (v.v - u) / (2 * sqrt(A * B))); return (x / max(g, .4)) ** 2; }; let b = gap < 80 ? want(gap, vl, v.gap) : 0; const g = this.giveWay(v, s, rear, vl < 1.6); if (g < 1e8) b = max(b, want(g + 1.1, 0, 1.1)); if (hold < 1e8) b = max(b, want(hold + .4, 0, 1.5));
      if (f.bus) { const e = this.bus(v, s, dt); if (e < 1e8) b = max(b, want(e + 1.0, 0, 1.0)); }
      let a = A * (1 - (v.v / v0) ** 4 - b); a = clamp(a, -6.5, A); v.a += (a - v.a) * min(1, dt * 7); const was = v.v; v.v = max(0, v.v + a * dt); if (v.v < .06 && a < .05) v.v = 0; const d = (was + v.v) / 2 * dt; v.p += d; v.roll += d;
      // where on the road. Cyclists pull out to pass
      let to = v.oT ?? v.home; if (v.bike) { v.pass = max(0, (v.pass || 0) - dt); if (v.pass > 0 && Q.some(u => u !== v && u.bike && u.o > v.o + .1 && u.p - v.p > -2.7 && u.p - v.p < (v.v0 > u.v + .3 ? 13 : 2.7))) v.pass = max(v.pass, .5); to = v.pass > 0 ? 3.86 : v.home + .10 * sin(v.p * .13 + v.seed * 40); v.o += clamp((to - v.o) * 1.2, -.12 * v.v, .12 * v.v) * dt; } else if (f.bus && v.state !== 'run') v.o = to; else v.o += clamp((to - v.o) * .8, -.06 * v.v, .06 * v.v) * dt;
      const z = s * v.p, dx = pathDX(z), k = s * (pathDX(z + 1) - pathDX(z - 1)) / 2 / (1 + dx * dx) ** 1.5, h = d > 1e-4 ? -atan((v.o - (v.was ?? v.o)) / d) : v.head, hd = v.head + (h - v.head) * min(1, dt * 6); v.was = v.o;
      const st = d > .002 ? clamp(f.wb * (k + (hd - v.head) / d * 1.0), -.6, .6) : v.steer; v.steer += (st - v.steer) * min(1, dt * 8); v.head = hd;
      const D = clamp(-v.a * f.dip, -.032, .032) + (v.v > 1 ? .0011 * sin(v.p * 1.9 + v.seed * 60) + .0008 * sin(v.p * 4.7) : 0); v.dv += ((D - v.dive) * 95 - v.dv * 12) * dt; v.dive += v.dv * dt; v.lean += ((v.bike ? clamp(v.v * v.v * k / 9.81 + (h - v.head) * .5, -.3, .3) + .02 * sin(v.roll * 1.28) : clamp(-v.v * v.v * k * .016, -.03, .03)) - v.lean) * min(1, dt * 4);
      v.brake = v.a < -.55 || v.v < .25; if (v.bike) { const m = v.v < .5 && v.a < .2 ? 1 : 0; v.mix = clamp(v.mix + (m ? dt : -dt) * 3.2, 0, 1); }
    }
  }
  // is u, ahead by g though not in line, about to be in the way? A bus on its way out joins the lane; to and from its bay it crosses the cycle track, and whoever is behind on either side of that waits
  cuts(v, u, g) {
    if (u.bike && g > -2 && (v.state === 'in' && v.o < u.o + 1 || v.state === 'out' && v.o > u.o - 1)) return true;
    return v.state === 'out' && u.o < 3 && g > -3 || !!v.bike && u.f.bus && u.state === 'in' && u.o < v.o + 1 && g > -1.5;
  }
  // buses pull in, wait with their doors open, then ask to be let out again. Returns the way left to the stop
  bus(v, s, dt) {
    const front = v.p, H = v.f.L / 2; if (v.state === 'run') {
      if (v.next == null) { for (let i = floor(s * v.p / L), k = 0; k < 3; k++, i += s) { const z = busStop(i, -s); if (z === null) continue; const p = s * z - 1.4; if (p - front > 34 && p - front < 120 && p !== v.done) { if (this.cars[s].some(u => u !== v && u.f.bus && u.next === p && (u.state !== 'run' || u.p > v.p))) { v.done = p; continue; } v.next = p; break; } } if (v.next == null) return 1e9; }
      const e = v.next - front; v.sig = e < 50 ? 4 : 0; if (e < 36) { // over the cycle track only when nobody is on it. One that stands next to its tail does not count: it may be waiting for people at a crossing, and they for this bus to leave the stripes
        if (this.cars[s].some(u => u.bike && u.p > v.p - H - (u.v < .1 ? -2 : 2.4 + u.v * 1.7) && u.p < v.p + H + 3 + max(0, v.v - u.v) * 2)) return max(0, e - 26); v.state = 'in'; v.from = v.o; v.eo = max(e, 12); } return e < 70 ? e : 1e9;
    }
    if (v.state === 'in') { const e = v.next - front; v.oT = lerp(v.from, BAY, ease(v.eo, min(5.5, v.eo * .3), e)); v.sig = 4; if (v.v < .12 && e < .8) { v.state = 'stand'; v.sig = 0; v.off = this.R.i(0, 3); v.top = v.w = 5.4 + 1.25 * v.off + 2.5 * v.seed; v.due = v.top - 1.8; } return e; }
    if (v.state === 'stand') {
      v.w -= dt; const S = -s, key = this.keyAt(s * (v.next + 1.4), S), door = s * (v.p + v.f.door), o = S * (BAY + 1.35);
      const boarding = this.folk.some(f => f.bus && f.stop === key && f.st === 'go' && !f.gone && f.shown > .3); if (boarding) v.w = max(v.w, 1.1);
      if (v.off === 0 && v.w < v.due && v.w > .9) { let f = null; for (const g of this.folk) if (g.st === 'queue' && g.stop === key && !g.bus && (!f || g.slot < f.slot)) f = g; if (f) { f.bus = 1; f.st = 'go'; f.route = [[S * 9.0, door + s * .1], [o, door]]; f.then = 'gone'; f.idle = CLIP.stand; v.due = min(v.due, v.w) - .8; if (v.due < 1) { v.due += 1; v.w += 1; } } }
      if (v.off > 0 && v.w < v.due) { v.off--; v.due -= 1.25; const f = this.walker(S, this.R.p(.5) ? 1 : -1, door, 2); f.shown = 0; f.o = o; f.yaw = S * PI / 2; f.v = .7; f.st = 'go'; f.route = [[S * 9.7, door + s * this.R.r(.5, 2.2)]]; f.then = 'walk'; }
      v.wide = clamp((v.wide || 0) + (v.w > .9 && v.w < v.top - .7 ? dt : -dt) * 1.3, 0, 1); if (v.w < 0 && !boarding) { v.state = 'ask'; v.wide = 0; } return 0;
    }
    if (v.state === 'ask') { v.sig = 2; let free = true; for (const u of this.cars[s]) { if (u === v || u.o > 6 && !(u.f.bus && u.state !== 'stand')) continue; const g = v.p - H - (u.p + u.f.L / 2), past = u.p - u.f.L / 2 - (v.p + H); if (past > 3 + max(0, 3 - u.v)) continue; if (g < (u.v < .15 ? .1 : 1 + u.v * .7 + u.v * u.v / 4)) { free = false; break; } } v.w -= dt; if (free && v.w < -1.2) { v.state = 'out'; v.from = v.p; } return 0; }
    const e = v.p - v.from; v.oT = lerp(BAY, v.home, ease(2.5, 27, e)); v.sig = e < 22 ? 2 : 0; if (e > 27.5) { v.state = 'run'; v.oT = undefined; v.done = v.next; v.next = null; } return 1e9;
  }
  keyAt(z, S) { return floor(z / L) * 2 + (S > 0 ? 1 : 0); }

  // ---------------------------------------------------------------- people on foot. o: metres from the middle of the street, z: along it, d: which way
  walker(side, d, z, there) {
    const R = this.R, r = R(), q = R(), [who, clip, items] = dress(r, q, this.rainsOn(z), this.cold), size = R.r(.945, 1.045) * ([1, 3, 5, 7, 9, 11].includes(who) ? .955 : 1.0), g = place(floor(z / L)) === 'garden' && place(floor((z + d * 70) / L)) === 'garden' && R.p(.45);
    const f = { who, clip, items, q, size, seed: R(), th: R(), side, d, z, u: R(), g, v0: PACE[clip] * sqrt(size) * R.r(.90, 1.10), ph: R(), mix: 0, look: 0, st: 'walk', shown: there, yaw: null, idle: CLIP.stand, w: 0, vo: 0, off: 0, turn: 0, open: 1 };
    f.v = f.v0; f.o = this.line(f); this.folk.push(f);
    // two who belong together, or somebody with a child
    if (there !== 2 && !this.wet && R() < .26) { const c = R() < .2, [w2, c2, i2] = dress(R(), R(), this.wet, this.cold), m = { ...f, who: c ? R.pick(this.cold ? [2, 7, 5] : [2, 3, 4, 5, 4, 11]) : w2, clip: c ? CLIP.easy : c2 === CLIP.phone || c2 === CLIP.brisk ? CLIP.walk : c2, items: c || c2 === CLIP.phone || c2 === CLIP.brisk ? 0 : i2, size: c ? R.r(.62, .80) : R.r(.93, 1.04), seed: R(), ph: R(), lead: f, by: (R.p(.5) ? 1 : -1) * R.r(.56, .66) }; if (f.clip === CLIP.phone || f.clip === CLIP.brisk) { f.clip = CLIP.walk; f.items = 0; } if (f.who === 6 && !c) m.clip = CLIP.old; f.mate = m; f.v0 = min(f.v0, 1.22) * (c ? .86 : 1); if (f.clip === CLIP.old || m.clip === CLIP.old) f.v0 = min(f.v0, .84); m.o += m.by; this.folk.push(m); }
    return f;
  }
  // where somebody would walk if nobody were in the way
  line(f, z = f.z) { const B = walkBand(z, f.side); return f.g ? gardenPath(z) + f.side * (.35 + .8 * f.u) : f.side * (B[0] + (B[1] - B[0]) * (f.d * f.side > 0 ? .52 + .48 * f.u : .48 * f.u)) + .10 * sin(z * .21 + f.seed * 50); }
  // the middle of the way somebody keeps to. Whoever walks there measures from it, outwards, so that a bend or a change of width moves them all alike
  mid(f, z = f.z) { if (f.g) return gardenPath(z); const B = walkBand(z, f.side); return f.side * (B[0] + B[1]) / 2; }
  // Which line to take through the others: a few across the footway are tried, each judged by how far it lies from where one is and would like to be, and by how close it
  // comes to anybody else, who are taken to be where they are heading. Two who walk side by side try that first, and else one behind the other
  steer(f, i, want, lo, hi) {
    const F = this.folk, N = [], m = f.mate, e = m ? (f.g ? 1 : f.side) * f.d * m.by : 0; f.slow = null;
    for (const q of [-1, 1]) for (let j = i + q; j >= 0 && j < F.length; j += q) {
      const g = F[j], dz = (g.z - f.z) * f.d; if (abs(dz) > 6.5) break; if (dz < (m ? -.75 - .9 * (f.file || 0) : -.75) || g === m || g.gone || g.shown < .2 || g.rel === undefined || g.g !== f.g || !g.g && g.side !== f.side) continue;
      const vz = (g.mz || 0) * f.d, cl = f.v0 - vz; if (dz > .75 && (cl < .1 || dz > 4.4 && vz > -.3)) continue; const t = max(0, dz) / max(cl, .3);
      N.push(dz, g.rel, g.aim === undefined ? g.rel : g.rel + clamp(g.aim - g.rel, -.36 * t, .36 * t), (1 - max(0, dz) / 8) * (g.me ? 2.5 : 1), vz < -.3 && dz > .6 ? .30 : 0); if (dz > .05 && dz < 1.1 && abs(g.rel - f.rel) < .44) f.slow = min(f.slow ?? 9, dz < .7 ? vz - .4 : vz);
    }
    const by = (a, b, w) => { const q = abs(a - b), n = w > 1 ? .95 : .74; return q > n ? 0 : ((n - q) * 1.6 + max(0, n - .26 - q) * 7) * w; }; let best = 1e9; const was = f.aim, left = (f.g ? 1 : f.side) * f.d; // whoever comes the other way is passed on the left if there is a choice
    for (let k = 0; k < (m ? 2 : 1); k++) { const x = e * (1 - .8 * k), a = lo - min(0, x), b = max(a, hi - max(0, x));
      for (let q = 0; q <= 10; q++) { const c = a + (b - a) * q / 10; let s = .30 * abs(c - want) + .40 * abs(c - f.rel) + .34 * abs(c - was) + k * .45;
        for (let n = 0; n < N.length && s < best; n += 5) { if (N[n] < .75 && abs(N[n + 1] - f.rel) > .3 && (N[n + 1] - f.rel) * (N[n + 1] - c) < 0) s += 3; if ((c - N[n + 2]) * left < 0) s += N[n + 4]; s += by(N[n + 2], c, N[n + 3]); if (m) s += by(N[n + 2], c + x, N[n + 3]); }
        if (s < best) { best = s; f.aim = c; f.wish = k; } } }
  }
  // may one step out? Only if everything on wheels is far off, has stopped, or is nearly there
  clear(n) { const zc = crossAt(n); for (const s of [1, -1]) for (const v of this.cars[s]) { const d = s * zc - HALF - (v.p + v.f.L / 2); if (d > 60 || d < -2 * HALF - v.f.L - .5) continue; if (d < 0 ? true : v.v > .9 && d / v.v < (v.held === n ? 1.6 : 5.2)) return false; } return true; }
  feet(dt) {
    const F = this.folk, R = this.R, me = this.me; F.sort((a, b) => a.z - b.z);
    for (let i = 0; i < F.length; i++) {
      const f = F[i]; if (f.lead) continue; const by = me && f.z > me.z - 9 && f.z < me.z + 60 && !(f.st === 'go' && f.then === 'walk'); f.shown += clamp((f.gone ? 0 : by ? f.shown > .5 ? 1 : 0 : f.th < this.crowd * (f.st === 'queue' || f.bus ? 1.2 : 1) ? 1 : 0) - f.shown, -2.2 * dt, 2.2 * dt); f.w += dt; if ((f.st === 'walk' && f.mix < .1 || f.open < 1) && !f.me) this.umbrella(f, dt); let to = null, v = f.v0, face = null, look = 0, narrow = false, free = false; f.mid = this.mid(f); f.rel = (f.o - f.mid) * (f.g ? 1 : f.side); if (f.st !== 'walk') f.aim = undefined;
      if (f.st === 'walk') {
        if (f.g && place(floor((f.z + f.d * 9) / L)) !== 'garden') { f.d = -f.d; f.side = -f.side; }
        // the way they will be going in a couple of steps. However they dodge, they stay on the footway, both of them if they are two
        const zn = f.z + f.d * 2.4, B = walkBand(zn, f.side), c = this.mid(f, zn), S = f.g ? 1 : f.side, half = f.g ? 1.3 : (B[1] - B[0]) / 2, lo = f.g ? -half : .12 - half, hi = f.g ? half : half + .1, by = f.mate ? S * f.d * f.mate.by * (1 - .8 * (f.file || 0)) : 0;
        narrow = !f.g && half < .5; free = f.rel > lo - .5; if (f.aim === undefined) { f.aim = f.way = clamp(f.rel, lo, hi); f.think = 0; }
        if ((f.think -= dt) <= 0) { f.think = .12 + .06 * f.seed; this.steer(f, i, S * (this.line(f, zn) - c), lo, hi); } f.way += (f.aim - f.way) * min(1, dt * 4);
        to = [clamp(c + S * clamp(f.way, lo - min(0, by), max(lo - min(0, by), hi - max(0, by))) - f.o, -1.5, 1.5) * .9, f.d * (f.slow === null ? 2.2 : .9)]; if (f.slow !== null) v = min(v, f.slow < -.2 ? .85 : max(.42, f.slow)); // held up: wait behind, or a quick step aside for whoever comes the other way
        if (!f.mate && !f.g && !f.me && f.shown > .5) for (const [key, z] of this.stops) { if ((key & 1 ? 1 : -1) !== f.side || f.seen === key || abs(f.z - z) > 7) continue; f.seen = key; const k = this.spare(g => g.stop === key && !g.bus && (g.st === 'queue' || g.st === 'go')); if (k < 5 && R() < .16) { f.st = 'go'; f.stop = key; f.bus = 0; f.slot = k; f.route = [this.slot(key, k)]; f.then = 'queue'; } }
        const n = floor((f.z - 96 + 64) / 128), zc = f.st !== 'walk' || f.me || f.asked === n ? null : crossAt(n), e = zc === null ? 9 : (zc - f.z) * f.d; if (zc !== null && e > .5 && e < 7 && f.shown > .5) { f.asked = n; if (R() < .12) { f.zeb = n; f.st = 'go'; const k = f.slot = this.spare(g => g !== f && g.zeb === n && g.side === f.side && (g.st === 'go' || g.st === 'wait')); f.route = [[f.side * (KERB + .75 * floor(k / 4)), zc + [-.35, .85, -1.45, 1.75][k % 4] * (f.mate ? 1.1 : 1) + R.r(-.12, .12)]]; f.then = 'wait'; } }
      }
      if (f.st === 'go' || f.st === 'cross') { const q = f.route[0]; to = [q[0] - f.o, q[1] - f.z]; const l = hypot(...to); if (f.st === 'cross') { v *= 1.1; f.to = q[0]; } if (f.route.length < 2 && f.then !== 'walk' && f.then !== 'gone') v = min(v, .35 + l * 1.3); if (l < (f.route.length > 1 || f.then === 'walk' ? .5 : .16)) { f.route.shift(); if (!f.route.length) { if (f.st === 'cross') { f.side = -f.side; f.d = R.p(.5) ? 1 : -1; f.st = 'walk'; f.zeb = null; } else { f.st = f.then; f.w = 0; if (f.then === 'gone') f.gone = 1; if (f.then === 'wait') f.need = R.r(.7, 2.0); if (f.then === 'queue') this.queue(f, f.stop); } } } }
      if (f.st === 'wait') { v = 0; face = -f.side * PI / 2; f.idle = CLIP.stand; look = f.w < .9 ? .95 : f.w < 1.9 ? -.95 : .8 * sin(f.w * 1.1); const c = this.turnOf(f.zeb); if (f.w > f.need && (c.open !== null ? this.now - c.open < 3.6 : this.now - c.shut > 13) && this.clear(f.zeb)) { c.open ??= this.now; f.st = 'cross'; f.route = [[-f.side * KERB, crossAt(f.zeb) + clamp(f.z - crossAt(f.zeb) + R.r(-.4, .4), -1.35, 1.35)]]; f.to = -f.side * KERB; } }
      if (f.st === 'queue') { v = 0; face = f.face; look = .5 * f.side * sin(this.now * .23 + f.seed * 30); }
      if (f.st === 'gone') v = 0;
      // some of those who come towards the viewer look up for a moment
      if (me && f !== me && f.seed < .55 && f.st === 'walk' && f.clip !== CLIP.phone && f.yaw !== null) { const a = me.o - f.o, b = me.z - f.z, r = hypot(a, b), q = mod(atan2(a, b) - f.yaw + PI, TAU) - PI; if (r < 6 && abs(q) < 1.2) look = clamp(q, -.9, .9) * sat((6 - r) * .8); }
      // on the way to a stop or across the road: straight there, but round whoever is in front. Two who walk together count as one wide person
      let off = 0; if (to && !free) {
        const l = hypot(...to) || 1, uo = to[0] / l, uz = to[1] / l, fo = f.mate ? (f.o + f.mate.o) / 2 : f.o, half = q => (q.mate ? .69 - .27 * (q.file || 0) : .39), fw = half(f);
        for (const q of [-1, 1]) for (let j = i + q; j >= 0 && j < F.length; j += q) {
          const g = F[j], dz = g.z - f.z; if (abs(dz) > 6) break; if (g.lead && (g.lead === f || !(g.lead.file > .35)) || g.shown < .2 || g.gone) continue; const need = fw + half(g), dq = (g.mate ? (g.o + g.mate.o) / 2 : g.o) - fo, ahead = dq * uo + dz * uz, across = dq * uz - dz * uo, gv = (g.mo || 0) * uo + (g.mz || 0) * uz;
          const way = (across > 0 || across === 0 && f.side > 0 ? -1 : 1) * sign(uz), miss = -across * sign(uz) * way;
          if (abs(ahead) < .6 && miss < need - .1) off += way * (need - .1 - miss) * 1.1; if (ahead < .05 || ahead > 6 || miss > need) continue;
          if (f.v - gv < .04 && f.v0 - gv < .1) continue; if (ahead > 4.2 && gv > -.3) continue; off += way * (need + .04 - miss) * (1 - ahead / 6.4) * 1.5; if (ahead < 1.0 && miss < need - .32) v = min(v, max(.32, gv));
        }
        to[0] += clamp(off * .3, -.9, .9) * l; // never so far that they turn back, or two pairs could face each other for ever where the one wants to step up to the kerb and the other stands
      }
      if (f.mate) f.file = clamp((f.file || 0) + ((f.st === 'walk' ? f.wish : 0) || narrow ? dt * 1.1 : -dt * .45), 0, 1);
      f.off += (clamp(off, -1.3, 1.3) - f.off) * min(1, dt * 2.4); f.v += clamp(v - f.v, -2.6 * dt, 1.5 * dt);
      const l = to ? hypot(...to) || 1 : 1, mz = to ? to[1] / l * f.v : 0; let mo = to ? to[0] / l * f.v : 0; if (f.me) mo = lerp(f.mo, mo, min(1, dt * 4)); f.o += mo * dt; f.z += mz * dt; f.mo = mo; f.mz = mz; this.stride(f, dt, face ?? (f.v > .12 ? atan2(mo, mz) : null), look);
      const m = f.mate; if (m) { // the other one keeps level, a little to the side
        const c = cos(f.yaw), s = sin(f.yaw), by = (f.st === 'cross' || f.st === 'go' ? sign(m.by) * .52 : m.by) * (1 - .8 * f.file), bk = .05 + .85 * f.file, ko = f.o + c * by - s * bk, kz = f.z - s * by - c * bk, O = m.o, Z = m.z, far = hypot(ko - O, kz - Z), k = min(1, dt * 5, dt * (1.45 * f.v + .5) / max(far, 1e-3)); m.o += (ko - O) * k; m.z += (kz - Z) * k; m.mo = (m.o - O) / dt; m.mz = (m.z - Z) / dt; m.v = hypot(m.mo, m.mz); m.shown = f.shown; m.gone = f.gone; m.st = f.st; m.side = f.side; m.d = f.d; m.g = f.g; m.rel = (m.o - this.mid(m)) * (m.g ? 1 : m.side); m.aim = f.aim === undefined ? undefined : f.aim + (m.g ? 1 : m.side) * c * by; m.zeb = f.zeb; m.to = f.to; m.w = f.w; const chat = sin(this.now * .37 + f.seed * 60), side = sign(m.by);
        f.look = lerp(f.look, face === null ? sat(chat * 2 - .3) * .85 * side : look, min(1, dt * 3)); this.stride(m, dt, face ?? (m.v > .12 ? atan2(f.mo, f.mz) : null), face === null ? -sat(.5 - chat * 2) * .95 * side : look);
      }
    }
  }
  // not in a hall
  rainsOn(z) { return this.wet && place(floor(z / L)) !== 'hall'; }
  // when the rain begins, umbrellas go up one after another, and when it stops or in a hall they are put away again. Nobody does it right in front of the viewer
  umbrella(f, dt) {
    const up = f.clip === CLIP.brolly, want = this.rainsOn(f.z) && f.q < .82; if (up === want) { f.turn = 0; if (f.open < 1) f.open = min(1, f.open + dt * 2); return; }
    f.turn += dt; const D = hypot(f.z - this.cam[2], this.cam[1] - 1.5), away = f.shown < .05; if (!away && !(f.open < 1) && (f.turn < 1.5 + 13 * (f.seed * 17 % 1) || D < (f.turn > 25 ? 10 : 24))) return;
    if (!up) { f.had = [f.clip, f.items, f.v0]; f.clip = CLIP.brolly; f.items = ITEM.brolly; f.v0 = min(f.v0, PACE[CLIP.brolly] * 1.08); f.open = 0; return; }
    f.open = away ? 0 : f.open - dt * 1.8; if (f.open > 0) return; f.open = 1; if (f.had) [f.clip, f.items, f.v0] = f.had; else { [f.clip, f.items] = ways(f.who, f.seed * 7 % 1); f.v0 = PACE[f.clip] * sqrt(f.size) * (.9 + .2 * (f.seed * 23 % 1)); }
  }
  // feet follow the ground covered: as somebody slows down, the stride shortens with them
  stride(f, dt, yaw, look) {
    const S = STRIDE_OF[f.clip] * f.size, still = 1 - ease(.08, .62, f.v / PACE[f.clip] / sqrt(f.size)); f.mix += clamp(still - f.mix, -3.4 * dt, 3.0 * dt); if (f.v > .02) f.ph += f.v * dt / (S * max(.30, 1 - f.mix)); f.ph = mod(f.ph, 1);
    if (f.yaw === null) f.yaw = yaw ?? 0; else if (yaw !== null) f.yaw = turn(f.yaw, yaw, dt * 3.4 * min(1, .25 + abs(sin((yaw - f.yaw) / 2)) * 2.2)); if (!f.mate) f.look += (look - f.look) * min(1, dt * 3.5);
  }

  // ---------------------------------------------------------------- what all this looks like at the moment
  show(dt, E) {
    const z0 = this.z0, far = 46;
    for (const s of [1, -1]) for (const v of this.cars[s]) {
      const z = s * v.p, d = depth(z); if (d > 44) { v.X = null; continue; } const f = v.f, dx = pathDX(z), n = 1 / hypot(1, dx), o = -s * v.o, x = pathX(z) + o * n, zz = z - o * dx * n, y = roadY(z), sl = s * (roadY(z + 2) - roadY(z - 2)) / 4, yaw = atan(dx) + (s < 0 ? PI : 0) + v.head, c = cos(yaw), sn = sin(yaw), J = v.X != null && hypot(x - v.X, zz - v.Z) < 3, mx = J ? x - v.X : 0, my = J ? y - v.Y : 0, mz = J ? zz - v.Z : 0, mr = J ? v.roll - v.R : 0; v.X = x; v.Y = y; v.Z = zz; v.R = v.roll;
      const sky = d > 1 ? .02 : -1, lamp = d > 1 ? .5 : 0, D = hypot(x - this.cam[0], y - this.cam[1], zz - this.cam[2]), pitch = atan(sl), on = (v.brake ? 1 : 0) + v.sig + (f.bus && (E.lamp > .15 || d > 1) ? 8 : 0) + (v.wide || 0) * .98;
      this.put(f.kind, 0, x, y, zz, yaw, 1, v.seed, 1, v.roll, sky, lamp, 1, pitch, mx, my, mz, mr, v.steer, v.dive, v.lean, on);
      // whoever sits inside, as long as one can see them
      const put = (who, a, b, mix, X, Y, Z, turnd, look, ph, mp, seed, size = 1) => { const q = X * v.lean, Yy = Y - Z * (v.dive + sl * -1) - q; this.put(-1 - who, 0, x + X * c + Z * sn, y + Yy, zz - X * sn + Z * c, yaw + turnd, size, seed, 1, ph, sky, lamp, 1, 0, mx, my, mz, mp, a, b, mix, look); };
      if (v.bike) { const [who, , it] = v.dr ||= dress(v.who, .999, 0, this.cold); this.put(-1 - who, it & 8, x, y, zz, yaw, 1, v.way, 1, mod(v.roll / STRIDE_OF[CLIP.ride], 1), sky, lamp, 1, pitch, mx, my, mz, mr / STRIDE_OF[CLIP.ride], CLIP.ride, CLIP.halt, v.mix, 0); }
      else if (D < far * (f.bus ? 1.3 : 1)) {
        const [who] = v.dr ||= dress(v.who, .5, 0, this.cold); put(who === 6 ? 0 : who, 0, CLIP.drive, 1, ...f.seat, 0, v.held != null && v.v < 2 ? .5 * sin(this.now * .8 + v.seed * 9) : clamp(v.steer * 1.4, -.5, .5), 0, 0, v.who, .97);
        if (f.with && v.way < .42) put(floor(v.way * 23) % 12, 0, CLIP.sit, 1, -f.seat[0], f.seat[1], f.seat[2] - .02, 0, .5 * sin(this.now * .3 + v.seed * 40), 0, 0, v.way, .96);
        if (f.rows) f.rows.forEach(([X, Y, Z], i) => { const h = hash(i + 7, v.seed * 1e6 | 0); if (h < .46 - .22 * this.dark) put(floor(h * 991) % 12, 0, h * 77 % 1 < .4 ? CLIP.bow : CLIP.sit, 1, X, Y, Z, 0, 1.1 * sin(this.now * .11 + h * 90) * sign(X), 0, 0, h * 7 % 1, .97); });
      }
      if (!v.bike && E.lamp > .2 && z > z0 - 30 && z < z0 + 120) this.beam(x + sn * f.L / 2, y + (f.bus ? .8 : .66), zz + c * f.L / 2, yaw);
    }
    let hall = null, hz = 1e9; for (const f of this.folk) {
      if (f.me) continue;
      const z = f.z, dx = pathDX(z), n = 1 / hypot(1, dx), x = pathX(z) + f.o * n, zz = z - f.o * dx * n, i = floor(z / L), pl = place(i), B = walkBand(z), u = abs(f.o), y = f.g && pl === 'garden' ? .1 : pl === 'street' && u < 8.2 ? .17 * sat((u - 5.45) / .75) : B[2], yaw = atan(dx) + f.yaw, J = f.X != null && hypot(x - f.X, zz - f.Z) < 1.5, mx = J ? x - f.X : 0, mz = J ? zz - f.Z : 0, my = J ? y - f.Y : 0; let mp = J ? f.ph - f.P : 0; if (mp < -.5) mp += 1; f.X = x; f.Y = y; f.Z = zz; f.P = f.ph;
      if (f.shown < .02) continue; let I = null; if (pl === 'hall') { if (abs(z - hz) > 1.5) { hall = this.indoors(z); hz = z; } I = hall; }
      this.put(-1 - f.who, f.items + (f.open < 1 ? .99 * (1 - max(0, f.open)) : 0), x, y, zz, yaw, f.size, f.seed, .985 + .05 * (f.seed * 313 % 1), f.ph, I ? I[0] : -1, I ? I[1] : 0, this.me ? f.shown * sat((hypot(x - this.cam[0], zz - this.cam[2]) - .36) * 4) : f.shown, 0, mx, my, mz, mp, f.clip, f.clip === CLIP.brolly ? CLIP.read : f.idle, f.mix, f.look); // of the ways to stand only one keeps the hand up, and the umbrella over the head
    }
  }

  // ---------------------------------------------------------------- set routes that some chunks bring with them, and boats
  stroller(h, x, y, z, yaw, v, t, dt, sky, lamp, slope, mx, my, mz) { const [who, clip, items] = dress(h, h * 997 % 1, sky < 0 && this.wet, this.cold), size = .95 + .09 * (h * 313 % 1), S = STRIDE_OF[clip] * size; this.put(-1 - who, items, x, y, z, yaw, size, h * 61 % 1, 1, mod(v * t / S + h * 40, 1), sky, lamp, 1, slope, mx, my, mz, v * dt / S, clip, CLIP.stand, 0, .5 * sin(t * .3 + h * 90)); }
  routes(t, dt, E, meshes) {
    const z0 = this.z0; for (const m of meshes) {
      if (!m.ways || !m.ways.length || m.z0 > z0 + 460 || m.z0 < z0 - 140) continue;
      for (const [type, x0, y0, za, x1, y1, zb, v, S, seed, sky, lamp] of m.ways) {
        const ax = x1 - x0, ay = y1 - y0, az = zb - za, len = hypot(ax, ay, az), yaw = atan2(ax, az), sx = sin(yaw), cz = cos(yaw), far = m.z0 + za - z0;
        if (type === 0) {
          const n = floor(len / S); for (let k = 0; k < n; k++) {
            if (hash(k + seed * 1000, 37) > .74) continue; const q = ((k + hash(k, seed * 100 | 0) * .5) * S + v * t) % (n * S), r = q / len, x = x0 + ax * r, y = y0 + ay * r, z = m.z0 + za + az * r;
            this.put(vehicle(hash(k + seed * 333, 7), light).kind, 0, x, y, z, yaw, 1, hash(k + seed * 555, 9), 1, q, -1, 0, sat(min(q, len - q) / 5), 0, ax / len * v * dt, 0, az / len * v * dt, v * dt); if (E.lamp > .2) this.beam(x + sx * 2.2, y + .66, z + cz * 2.2, yaw);
          }
        } else if (far < 170 && far > -90) { // people stroll to the end, turn about and come back
          const R = .32, P = 2 * len + TAU * R, n = max(1, floor(P / S)); for (let k = 0; k < n; k++) {
            if (hash(k + seed * 1000, 37) > .60) continue; const q = ((k + hash(k, seed * 100 | 0) * .6) * P / n + v * t) % P, half = P / 2, u = q % half, back = q >= half, a = max(0, u - len) / R; let r = min(u, len) / len, turned = a, e = sin(a) * R, f = -cos(a) * R;
            if (back) { r = 1 - r; turned += PI; e = -e; f = -f; } const w = yaw + turned, up = a > 0 ? 0 : (back ? -1 : 1) * ay / len;
            this.stroller(hash(k + seed * 777, 5), x0 + ax * r + sx * e + cz * f, y0 + ay * r, m.z0 + za + az * r + cz * e - sx * f, w, v, t, dt, sky, lamp, up * sat(max(0, min(u, len - u)) / .6), sin(w) * v * dt, up * v * dt, cos(w) * v * dt);
          }
        }
      }
    }
    for (const s of [1, -1]) { const S = 150, v = 1.7, m = s * v * t; for (let k = floor((z0 - 60 - m) / S); k <= ceil((z0 + 330 - m) / S); k++) { const z = k * S + m + 40 * hash(k, 43); const i = floor(z / L), q = z - i * L; if (place(i) !== 'canal') continue; const end = min(place(i - 1) === 'canal' ? 99 : q, place(i + 1) === 'canal' ? 99 : L - q) - 16, dx = pathDX(z), n = 1 / hypot(1, dx); if (end < 0 || hash(k, 47 + s) > .7) continue; this.put(KIND.boat, 0, pathX(z) - s * 3.4 * n, -1.62 + .03 * sin(t * .8 + k), z + s * 3.4 * dx * n, atan(dx) + (s < 0 ? PI : 0), 1, hash(k, 53 + s), 1, 0, -1, 0, sat(end / 5), .004 * sin(t * .7 + k), dx * s * v * dt, 0, s * v * dt, 0); } }
  }
  // light in a hall, brighter towards the open ends
  indoors(z) { let i = floor(z / L), a = i, b = i; while (place(a - 1) === 'hall') a--; while (place(b + 1) === 'hall') b++; const e = exp(-min(z - a * L, (b + 1) * L - z) / 9); return [.34 + .42 * e, .55]; }
}
