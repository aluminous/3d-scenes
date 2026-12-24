// How people move. A skeleton is taken through whole strides, following the way people have been
// measured to walk: the feet are planted first, and the legs then bent to reach them, so nobody
// slides. The result is a table of bone positions that the vertex shader reads (propshade.js).
// Metres, y up, z forward, x to the person's left. Everybody is 1.76 m tall here and scaled later.
const { sin, cos, acos, sqrt, hypot, min, max, floor, PI } = Math, TAU = PI * 2, DEG = PI / 180;
const lerp = (a, b, t) => a + (b - a) * t, sat = v => min(1, max(0, v)), sm = (a, b, x) => { const t = sat((x - a) / (b - a)); return t * t * (3 - 2 * t); };
const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], sub = (a, b) => add(a, b, -1), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], unit = v => { const l = hypot(v[0], v[1], v[2]) || 1; return [v[0] / l, v[1] / l, v[2] / l]; };
// turns, as x y z w
const qm = (a, b) => [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]];
const qa = (x, y, z, a) => { const s = sin(a / 2); return [x * s, y * s, z * s, cos(a / 2)]; }, qr = (q, v) => { const t = cross(q, v).map(c => c * 2), u = cross(q, t); return [0, 1, 2].map(i => v[i] + q[3] * t[i] + u[i]); };
const qn = q => { const l = hypot(...q); return q.map(v => v / l); }, qmix = (a, b, t) => { const s = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] < 0 ? -1 : 1; return qn(a.map((v, i) => lerp(v, b[i] * s, t))); };
// yaw to the left, bow forward, tip to the left
const turn = (yaw, bow, tip) => qm(qm(qa(0, 1, 0, yaw), qa(1, 0, 0, bow)), qa(0, 0, 1, -tip));
function qf(m) { // from the three columns of a rotation
  const [[a, d, g], [b, e, h], [c, f, i]] = m, t = a + e + i; let q;
  if (t > 0) { const s = sqrt(t + 1) * 2; q = [(h - f) / s, (c - g) / s, (d - b) / s, s / 4]; } else if (a > e && a > i) { const s = sqrt(1 + a - e - i) * 2; q = [s / 4, (b + d) / s, (c + g) / s, (h - f) / s]; }
  else if (e > i) { const s = sqrt(1 + e - a - i) * 2; q = [(b + d) / s, s / 4, (f + h) / s, (c - g) / s]; } else { const s = sqrt(1 + i - a - e) * 2; q = [(c + g) / s, (f + h) / s, s / 4, (d - b) / s]; }
  return qn(q);
}
// the turn that takes direction d0, with p0 to one side of it, to d1 with p1
function aim(d0, p0, d1, p1) {
  const f = (d, p) => { d = unit(d); p = unit(sub(p, d.map(v => v * dot(p, d)))); return [d, p, cross(d, p)]; }, A = f(d0, p0), C = f(d1, p1);
  return qf([0, 1, 2].map(c => [0, 1, 2].map(r => C[0][r] * A[0][c] + C[1][r] * A[1][c] + C[2][r] * A[2][c])));
}

// ------------------------------------------------------------------ the skeleton at rest, arms held a little away from the sides
export const BONES = 23, PHASES = 64;
export const B = { PEL: 0, SPI: 1, CHE: 2, NEC: 3, HEA: 4, LUA: 5, LFA: 6, LHA: 7, RUA: 8, RFA: 9, RHA: 10, LTH: 11, LSH: 12, LFO: 13, LTO: 14, RTH: 15, RSH: 16, RFO: 17, RTO: 18, LC: 19, RC: 20, SF: 21, SB: 22 };
const ARM = 36 * DEG, AD = [sin(ARM), -cos(ARM), 0], UA = .285, FA = .252, SHO = [.168, 1.402, -.016];
export const J = { pel: [0, .965, 0], spi: [0, 1.06, -.008], che: [0, 1.21, -.014], nec: [0, 1.468, -.022], hea: [0, 1.555, -.004], sho: SHO, elb: add(SHO, AD, UA), wri: add(SHO, AD, UA + FA), hip: [.090, .930, 0], kne: [.098, .500, .010], ank: [.104, .072, -.022], ball: [.110, .024, .100], armDir: AD };
const L1 = hypot(...sub(J.hip, J.kne)), L2 = hypot(...sub(J.kne, J.ank)), side = (v, s) => [v[0] * s, v[1], v[2]];

// two bones reaching from a to c, bending towards pole
function reach(a, c, l1, l2, pole) {
  let d = sub(c, a), D = hypot(...d); const m = (l1 + l2) * .9985; if (D > m) { c = add(a, d, m / D); d = sub(c, a); D = m; }
  const u = unit(d), q = (l1 * l1 - l2 * l2 + D * D) / (2 * D), h = sqrt(max(0, l1 * l1 - q * q)), p = unit(sub(pole, u.map(v => v * dot(pole, u)))); return { mid: add(add(a, u, q), p, h), end: c, bend: PI - acos(min(1, max(-1, (l1 * l1 + l2 * l2 - D * D) / (2 * l1 * l2)))) };
}

// Builds the bones from a pose. p: root shift, pelvis and chest and head turns, two feet, two arms
function build(p) {
  const out = new Array(BONES), put = (b, q, bind, now) => { out[b] = [q, sub(now, qr(q, bind))]; };
  const P = add(J.pel, p.at || [0, 0, 0]), qp = p.pel, qc = p.che, qs = qmix(qp, qc, .5), qh = p.hea, qk = qmix(qc, qh, .5);
  put(B.PEL, qp, J.pel, P); const S = add(P, qr(qp, sub(J.spi, J.pel))); put(B.SPI, qs, J.spi, S); const C = add(S, qr(qs, sub(J.che, J.spi))); put(B.CHE, qc, J.che, C);
  const N = add(C, qr(qc, sub(J.nec, J.che))); put(B.NEC, qk, J.nec, N); const H = add(N, qr(qk, sub(J.hea, J.nec))); put(B.HEA, qh, J.hea, H);
  const joint = { head: H, neck: N, chest: C, pelvis: P };
  for (const s of [1, -1]) {
    const l = s > 0, a = l ? p.la : p.ra, f = l ? p.lf : p.rf, [ua, fa, ha, lc] = l ? [B.LUA, B.LFA, B.LHA, B.LC] : [B.RUA, B.RFA, B.RHA, B.RC], [th, sh, fo, to] = l ? [B.LTH, B.LSH, B.LFO, B.LTO] : [B.RTH, B.RSH, B.RFO, B.RTO];
    // arm: either angles (swing forward, away from the side, elbow) or a place for the hand to go
    const o = add(C, qr(qc, sub(side(SHO, s), J.che)), 1), d0 = side(AD, s); if (a.lift) o[1] += a.lift; let E, W, hinge;
    if (a.to) { const r = reach(o, a.to, UA, FA, a.pole || [s * .5, -.8, -.4]); E = r.mid; W = r.end; }
    else { const T = v => { const c = cos(a.f), n = sin(a.f); return qr(qmix(qa(0, 0, 0, 0), qc, .6), [v[0], v[1] * c + v[2] * n, v[2] * c - v[1] * n]); }, u = T([s * sin(a.out), -cos(a.out), 0]); hinge = T(unit([-cos(a.in), -sin(a.out) * s * cos(a.in), s * -sin(a.in)])); E = add(o, u, UA); const c = cos(a.e), n = sin(a.e), k = cross(hinge, u); W = add(E, [0, 1, 2].map(i => u[i] * c + k[i] * n + hinge[i] * dot(hinge, u) * (1 - c)), FA); }
    const du = unit(sub(E, o)), df = unit(sub(W, E)); let fw = sub(df, du.map(v => v * dot(df, du))); if (hypot(...fw) < .05) fw = [0, 0, 1]; const pu = a.to || a.e > .2 ? fw : [0, 0, 1];
    put(ua, aim(d0, [0, 0, 1], du, pu), side(SHO, s), o);
    // the elbow is a hinge: the crook of the arm goes round with the forearm, however far it bends. Half of what the wrist turns, the forearm turns
    const pn = unit(sub(pu, du.map(v => v * dot(pu, du)))), back = pn.map((v, i) => v * dot(df, du) - du[i] * dot(df, pn)); let qf_ = aim(d0, [0, 0, 1], df, back);
    if (a.hand) { const z = qr(a.hand, [0, 0, 1]), h = qr(a.hand, d0), k = sub(z, df.map(v => v * dot(z, df))), t = dot(h, df) > .2 && hypot(...k) > .2 ? Math.atan2(dot(cross(back, k), df), dot(back, k)) : 0; qf_ = qm(qa(df[0], df[1], df[2], t / 2), qf_); }
    put(fa, qf_, side(J.elb, s), E);
    const qw = a.hand || qm(a.wrist || [0, 0, 0, 1], qf_); put(ha, qw, side(J.wri, s), W); out[ha][2] = a.grip ?? .22;
    // whatever hangs from the hand stays upright
    const g = add(side(J.wri, s), d0, .085), G = add(W, qr(qw, sub(g, side(J.wri, s)))); put(lc, a.hang || qa(1, 0, 0, a.f ? a.f * -.25 : 0), g, G);
    // leg
    const h = add(P, qr(qp, sub(side(J.hip, s), J.pel))), toeOut = qa(0, 1, 0, s * (f.out ?? 6 * DEG)), kn = f.pole || qr(toeOut, [s * .02, 0, 1]), r = reach(h, f.at, L1, L2, kn), dt = unit(sub(r.mid, h)), ds = unit(sub(r.end, r.mid));
    put(th, aim(sub(side(J.kne, s), side(J.hip, s)), [0, 0, 1], dt, kn), side(J.hip, s), h); put(sh, aim(sub(side(J.ank, s), side(J.kne, s)), [0, 0, 1], ds, kn), side(J.kne, s), r.mid);
    const qo = f.foot || qm(toeOut, qa(1, 0, 0, -f.pitch)); put(fo, qo, side(J.ank, s), r.end); const b = side(J.ball, s); put(to, f.foot || qm(toeOut, qa(1, 0, 0, -(f.toe ?? f.pitch))), b, add(r.end, qr(qo, sub(b, side(J.ank, s)))));
    joint[l ? 'l' : 'r'] = { hip: h, knee: r.mid, ankle: r.end, bend: r.bend, sho: o, elb: E, wri: W, ask: f.at };
  }
  { const an = q => { const v = qr(q, [0, -1, 0]); return Math.atan2(v[2], -v[1]); }, a = an(out[B.LTH][0]), b = an(out[B.RTH][0]), full = v => v * (.82 + .18 * sat(Math.abs(v) / 1.1)), hem = [0, .935, 0], at = add(P, qr(qp, sub(hem, J.pel))), side_ = qa(0, 1, 0, 0);
    if (p.seat) for (const k of [B.SF, B.SB]) { put(k, qa(1, 0, 0, -(a + b) / 2), hem, at); out[k][2] = 1; } else for (const [k, v] of [[B.SF, max(a, b)], [B.SB, min(a, b)]]) put(k, qmix(qm(qa(1, 0, 0, -full(v)), side_), qp, .15), hem, at); }
  return { out, joint };
}

// ------------------------------------------------------------------ walking
// a smooth line through [x, y] keys that never overshoots
function keys(K) {
  const n = K.length, d = [], m = []; for (let i = 0; i < n - 1; i++) d.push((K[i + 1][1] - K[i][1]) / (K[i + 1][0] - K[i][0])); m.push(d[0]); for (let i = 1; i < n - 1; i++) m.push(d[i - 1] * d[i] <= 0 ? 0 : 2 * d[i - 1] * d[i] / (d[i - 1] + d[i])); m.push(d[n - 2]);
  return x => { let i = 0; while (i < n - 2 && x > K[i + 1][0]) i++; const h = K[i + 1][0] - K[i][0], t = (x - K[i][0]) / h, u = 1 - t; return K[i][1] * u * u * (1 + 2 * t) + m[i] * h * t * u * u + K[i + 1][1] * t * t * (3 - 2 * t) - m[i + 1] * h * t * t * u; };
}
const PITCH = keys([[0, 20], [.05, 8], [.09, 0], [.36, 0], [.43, -3.5], [.50, -14], [.56, -33], [.62, -57], [.67, -59], [.73, -43], [.80, -17], [.86, 2], [.93, 16], [.98, 21], [1, 20]]);
const TOE = keys([[0, 20], [.05, 8], [.09, 0], [.53, 0], [.58, -10], [.62, -29], [.67, -44], [.73, -38], [.80, -16], [.86, 3], [.93, 18], [.98, 23], [1, 20]]);
// how high the ankle is carried through the swing, as a share of its height when the toes leave the ground
const LIFT = keys([[0, 1], [.16, 1.19], [.30, 1.12], [.47, .84], [.60, .64], [.74, .52], [.88, .455], [1, .45]]), AHEAD = keys([[0, 0], [.21, .215], [.47, .52], [.60, .69], [.74, .87], [.88, .985], [.95, 1.004], [1, 1]]);
const OFF = .62, HEEL = [-.060, -.072], BALL = [.122, -.048], TIP = [-.084, .024], spin = (p, a) => { const c = cos(a), s = sin(a); return [p[0] * c - p[1] * s, p[1] * c + p[0] * s]; };
// where the ankle is, u of a stride after this heel came down. First the foot rocks on the heel, then on the joint of the toes, then on their tips
function foot(c, u) {
  const flat = q => -.022 + c.S * (c.mid - q), k = c.roll ?? 1, stance = q => { const a = PITCH(q) * DEG * k, t = TOE(q) * DEG * k; let z, y; if (q < .09) { const r = spin([-HEEL[0], -HEEL[1]], a); z = flat(q) + HEEL[0] + r[0]; y = r[1]; } else { const r = spin([-BALL[0], -BALL[1]], a), e = q > .53 ? spin(TIP, t) : TIP; z = flat(q) + BALL[0] - TIP[0] + e[0] + r[0]; y = e[1] + r[1]; } return [z, y]; };
  const pitch = PITCH(u) * DEG * k, toe = TOE(u) * DEG * k; if (u <= OFF) { const [z, y] = stance(u); return { z, y, pitch, toe }; }
  const t = (u - OFF) / (1 - OFF), a = stance(OFF), e = stance(0), f = AHEAD(t), h = LIFT(t), end = LIFT(1);
  return { z: lerp(a[0], e[0], f), y: e[1] + (a[1] - e[1]) * (h - end) / (1 - end) + (c.clear ?? 0) * sin(PI * t), pitch, toe };
}
const WALK = { S: 1.46, mid: .256, half: .052, drop: .031, bob: .0215, sway: .021, twist: 5, tip: 4.2, lean: 2.5, arm: 17, mean: -3, e0: 17, e1: 25, out: 9, in: 16, look: 0 };
function walk(o, u) {
  const c = { ...WALK, ...o }, w = TAU * u, f = foot(c, u % 1), g = foot(c, (u + .5) % 1), pel = [c.sway * cos(w - TAU * .30), -c.drop + c.bob * cos(2 * w - TAU * .57), .006 * sin(2 * w)];
  const yaw = -c.twist * DEG * cos(w + .12), tip = -c.tip * DEG * sin(w + .45), br = c.arm * DEG;
  const arm = s => { const v = s > 0 ? w : w + PI, k = c[s > 0 ? 'l' : 'r']; if (typeof k === 'function') return k(v, s, pel); return { f: c.mean * DEG - br * cos(v - .2), e: (c.e0 + c.e1 * (.5 - .5 * cos(v - .42))) * DEG, out: (c.out + 1.5 * cos(v)) * DEG, in: c.in * DEG, ...(k || {}), wrist: qa(1, 0, 0, .06 * sin(v)) }; };
  const F = (s, q) => ({ at: [s * (c.half + J.ank[0] * .0 + .030) + 0, q.y, q.z], pitch: q.pitch, toe: q.toe, out: c.toes ? c.toes * DEG : undefined });
  return build({ at: pel, pel: turn(yaw, 3 * DEG, tip), che: turn(-yaw * .95, (c.lean + .8 * cos(2 * w)) * DEG, -tip * .35), hea: turn(-yaw * .15, (c.look + 1 + .6 * cos(2 * w + 1)) * DEG, -tip * .1), lf: F(1, f), rf: F(-1, g), la: arm(1), ra: arm(-1) });
}

// ------------------------------------------------------------------ standing, sitting, driving, riding
const flat = (s, x, z, out = 9) => ({ at: [s * x, J.ank[1], z - .022], pitch: 0, out: out * DEG }), hang = (f, e, out = 9, i = 18) => ({ f: f * DEG, e: e * DEG, out: out * DEG, in: i * DEG });
// weight goes slowly from one leg to the other and back; somebody breathes
function stand(o, u) {
  const w = TAU * u, k = sin(w) * .8 + .2 * sin(2 * w + 1), br = sin(w * 3) * .5 + .5, lean = (o.lean ?? 1) + br * .5, pel = turn(.05 * sin(w + 1), .03, .055 * k), P = [.028 * k, -.0015 - .006 * k * k, -.004];
  return build({ at: P, pel, che: turn((o.yaw || 0) * sin(w * 2) - .04 * sin(w + .6), lean * DEG, -.045 * k), hea: turn((o.glance ?? .22) * sin(w + 2) + .06 * sin(3 * w), ((o.look || 0) + 1.5 * sin(2 * w)) * DEG, .03 * sin(w)), lf: flat(1, .115 + (o.wide || 0), .03 + (o.step || 0)), rf: flat(-1, .105 + (o.wide || 0), -.04), la: o.l ? o.l(w) : hang(1 + 2 * k, 13 + 3 * br), ra: o.r ? o.r(w) : hang(-1 - 2 * k, 15 + 3 * br) });
}
// seat: height of the hip joints above the ground. Feet go where they are put
function sit(o, u) {
  const w = TAU * u, br = sin(w * 3), back = (o.back ?? 8) * DEG, y = o.seat ?? .545, a = [0, y - J.hip[1], o.z ?? -.03], b = o.feet || [[.12, .40], [.11, .36]];
  const L = (s, [x, z, h = 0, p = 0, out = 7]) => ({ at: [s * x, J.ank[1] + h, z - .022], pitch: p * DEG, out: out * DEG });
  return build({ seat: 1, at: a, pel: turn(0, -(o.tilt ?? 12) * DEG, .01 * sin(w)), che: turn((o.turn || 0) * DEG + .03 * sin(w), -back + .008 * br, .015 * sin(w + 1)), hea: turn((o.turn || 0) * DEG * .5 + (o.glance ?? .25) * sin(w + 1.3) + .05 * sin(3 * w), ((o.look || 0) + 2 * sin(2 * w)) * DEG, 0), lf: o.lf || L(1, b[0]), rf: o.rf || L(-1, b[1]), la: o.l(w), ra: o.r(w) });
}
const go = (x, y, z, e = {}) => ({ to: [x, y, z], ...e }), palm = (yaw, bow, tip) => turn(yaw * DEG, bow * DEG, tip * DEG);
// at ten to three on the wheel of cars.js: along the rim, thumbs up
const wheel = (s, w) => go(s * .178, .902 + s * .004 * sin(w), .308, { pole: [s * .6, -.8, -.1], grip: 2.2, hand: (s > 0 ? heldL : held)([s * .20, -.35, .92], [s * -.95, -.30, .10]) });
const pocket = s => (v, _, p) => ({ grip: .3, to: [s * .185 + p[0], .965 + p[1], .045 + p[2] + .01 * sin(v)], pole: [s * .9, -.1, -.5] });
// how the right hand is held: which way the fingers point and which way the palm looks
const held = (f, n) => aim([-AD[0], AD[1], 0], [-AD[1], -AD[0], 0], f, n), heldL = (f, n) => aim([AD[0], AD[1], 0], [AD[1], -AD[0], 0], f, n);
const phone = (x = .02) => v => ({ grip: .45, to: [-.085 + x, 1.185 + .004 * sin(2 * v), .270], pole: [-.55, -.8, -.1], hand: held([.30, .62, .62], [.30, .55, -.75]) });
const strap = s => (v, _, p) => ({ grip: 2.1, to: [s * .292 + p[0] * .6, 1.258 + p[1], .080], pole: [s * .45, -.75, -.6], hand: (s > 0 ? heldL : held)([s * -.95, .16, -.22], [s * -.20, -.10, -.97]) });
const brolly = v => ({ grip: 2.4, to: [-.165, 1.180 + .005 * sin(2 * v), .185], pole: [-.6, -.8, -.25], hand: held([.32, .02, .95], [.95, 0, -.32]), hang: [0, 0, 0, 1] });

// The bicycle these legs belong to is in props.js: saddle, pedals and grips have to agree with it
export const BIKE = { bb: [.285, -.05], crank: .165, saddle: [.955, -.235], grip: [.24, 1.045, .345] };
// palms on the grips, fingers over the front of them
const bars = s => { const G = BIKE.grip; return go(s * (G[0] - .012), G[1] + .058, G[2] - .092, { pole: [s * .75, -.65, -.25], grip: 2.0, hand: (s > 0 ? heldL : held)([s * .15, -.35, .92], [0, -.93, -.36]) }); };
function ride(o, u) {
  const w = TAU * u, hip = [0, BIKE.saddle[0] + .052 - J.hip[1], BIKE.saddle[1] + .03]; const leg = s => { const a = w + (s > 0 ? 0 : PI), y = BIKE.bb[0] + BIKE.crank * cos(a), z = BIKE.bb[1] + BIKE.crank * sin(a), p = -(10 + 12 * sin(a - .9)) * DEG, r = spin([-.105, .075], p); return { at: [s * .105, y + r[1] + .012, z + r[0]], pitch: p, toe: p, out: 0, pole: [s * .06, .1, 1] }; };
  if (o.halt) { const p = { at: [.035, -.075, .06], pel: turn(0, .18, .05), che: turn(0, .42, 0), hea: turn(.2 * sin(w), .02, 0), lf: { at: [.21, J.ank[1], .02], pitch: 0, out: .1, pole: [.1, 0, 1] }, rf: { at: [-.105, BIKE.bb[0] + .13, BIKE.bb[1] + .06], pitch: -.1, toe: -.1, out: 0 } }; return build({ ...p, la: bars(1), ra: bars(-1) }); }
  return build({ at: hip, pel: turn(.03 * cos(w), .34, .03 * cos(w)), che: turn(0, .50, .012 * cos(w)), hea: turn(0, .10, 0), lf: leg(1), rf: leg(-1), la: bars(1), ra: bars(-1) });
}

// stride: metres covered in one round of the table; the walker's own pace follows from it. pace: metres a second at which the clip looks right
const lap = s => w => go(s * .10, .655, .235 + .004 * sin(w * 3), { pole: [s * .8, -.4, -.45], wrist: qa(1, 0, 0, .15) });
export const CLIPS = {
  walk: { make: u => walk({}, u), S: 1.46, pace: 1.38 },
  brisk: { make: u => walk({ S: 1.62, mid: .254, drop: .040, bob: .026, twist: 6, lean: 4.5, arm: 24, e0: 24, e1: 32, sway: .017 }, u), S: 1.62, pace: 1.68 },
  easy: { make: u => walk({ S: 1.34, mid: .260, half: .036, drop: .024, bob: .018, sway: .024, twist: 6.5, tip: 6, lean: 1.5, arm: 14, e0: 14, e1: 20, out: 8, toes: 4 }, u), S: 1.34, pace: 1.24 },
  pockets: { make: u => walk({ S: 1.32, mid: .260, drop: .024, bob: .017, twist: 4, lean: 3, l: pocket(1), r: pocket(-1) }, u), S: 1.32, pace: 1.18 },
  carry: { make: u => walk({ S: 1.42, tip: 3.6, l: { f: 1 * DEG, e: 5 * DEG, out: 7 * DEG, in: .1, grip: 2.3 } }, u), S: 1.42, pace: 1.32 },
  phone: { make: u => walk({ S: 1.18, mid: .264, drop: .020, bob: .014, twist: 3.5, arm: 9, look: 24, r: phone() }, u), S: 1.18, pace: .98 },
  strap: { make: u => walk({ S: 1.36, half: .040, drop: .026, sway: .022, twist: 5.5, tip: 5, arm: 15, l: strap(1) }, u), S: 1.36, pace: 1.28 },
  brolly: { make: u => walk({ S: 1.36, drop: .026, lean: 4, r: brolly }, u), S: 1.36, pace: 1.32 },
  old: { make: u => walk({ S: 1.02, mid: .270, half: .070, drop: .024, bob: .010, sway: .030, twist: 3, tip: 2.5, lean: 9, look: 4, arm: 8, e0: 26, e1: 8, roll: .72, clear: .008 }, u), S: 1.02, pace: .82 },
  stand: { make: u => stand({}, u), T: 9 },
  wait: { make: u => stand({ glance: .55, l: w => ({ ...hang(4, 18), ...pocket(1)(w, 1, [.028 * sin(w), -.014, 0]) }), step: .05 }, u), T: 8 },
  talk: { make: u => stand({ glance: .12, lean: 2, yaw: .05, r: w => go(-.17 - .06 * sin(w * 4), 1.13 + .07 * sin(w * 5 + 1) * sm(-.4, .5, sin(w)), .27 + .05 * sin(w * 4 + 2), { pole: [-.5, -.85, -.1] }), l: w => hang(4 + 6 * sm(0, 1, sin(w + 2)), 24 + 30 * sm(.2, .9, sin(w + 2))) }, u), T: 7 },
  listen: { make: u => stand({ glance: .10, look: 3, l: w => go(.030, .955 + .003 * sin(3 * w), .150, { pole: [.8, -.5, -.5] }), r: w => go(-.040, .945 + .003 * sin(3 * w), .165, { pole: [-.8, -.5, -.5] }) }, u), T: 8 },
  sip: { make: u => stand({ glance: .30, look: 0, l: w => ({ ...hang(4, 18), ...pocket(1)(w, 1, [.028 * sin(w), -.004, 0]) }), r: w => { const k = sm(.62, .9, sin(w + .6)); return go(lerp(-.115, -.050, k), lerp(1.120, 1.440, k), lerp(.270, .185, k), { pole: [-.8, -.6, -.1], grip: .5, hand: held([lerp(.45, .72, k), lerp(.10, .32, k), .78], [.72, lerp(-.10, .10, k), -.60]) }); } }, u), T: 10 },
  rest: { make: u => stand({ lean: 17, look: 6, glance: .35, step: -.02, l: w => go(.045, 1.130, .400, { pole: [.95, -.15, -.2] }), r: w => go(-.060, 1.135, .385, { pole: [-.95, -.15, -.2] }) }, u), T: 11 },
  read: { make: u => stand({ glance: .05, look: 26, r: phone(), l: w => hang(3, 16 + 2 * sin(w)) }, u), T: 9 },
  sit: { make: u => sit({ l: lap(1), r: lap(-1) }, u), T: 9 },
  cross: { make: u => sit({ back: 4, tilt: 8, turn: 5, rf: { at: [-.13, J.ank[1], .39], pitch: 0, out: .12 }, lf: { at: [-.17, .40, .52], pitch: -.45, toe: -.45, out: -.05, pole: [.15, .55, 1] }, l: w => go(.075, .745, .285, { pole: [.85, -.4, -.35] }), r: w => go(-.03, .775, .305 + .004 * sin(w * 3), { pole: [-.85, -.4, -.35] }) }, u), T: 10 },
  lean: { make: u => sit({ back: -24, tilt: 2, look: 14, feet: [[.17, .36], [.16, .30]], l: () => go(.075, .73, .41, { pole: [.9, -.3, -.2] }), r: () => go(-.075, .735, .42, { pole: [-.9, -.3, -.2] }) }, u), T: 9 },
  table: { make: u => sit({ back: -7, tilt: 6, glance: .35, l: w => go(.20, .775, .33, { pole: [.8, -.5, -.3] }), r: w => { const k = sm(.55, .85, sin(w)); return go(lerp(-.16, -.045, k), lerp(.80, 1.30, k), lerp(.35, .20, k), { pole: [-.85, -.45, -.2] }); } }, u), T: 11 },
  // reading something held on the lap
  bow: { make: u => sit({ back: -3, tilt: 7, look: 25, glance: .04, l: w => go(.065, .800 + .003 * sin(w * 3), .270, { pole: [.85, -.5, -.35], grip: .7 }), r: w => go(-.065, .800 + .003 * sin(w * 3), .270, { pole: [-.85, -.5, -.35], grip: .7 }) }, u), T: 12 },
  // hands on the wheel of cars.js, feet to the pedals
  drive: { make: u => sit({ back: 17, tilt: 20, glance: .16, look: 0, z: 0, feet: [[.10, .60, .06, 24, 5], [.13, .56, .05, 20, 8]], l: w => wheel(1, w), r: w => wheel(-1, w) }, u), T: 12 },
  ride: { make: u => ride({}, u), S: 4.9, pace: 5 },
  halt: { make: u => ride({ halt: 1 }, u), T: 9 },
};
export const CLIP = Object.fromEntries(Object.keys(CLIPS).map((n, i) => [n, i])), STRIDE_OF = Object.values(CLIPS).map(c => c.S || 0), PACE = Object.values(CLIPS).map(c => c.pace || 0), LAST = Object.values(CLIPS).map(c => c.T || 0);
export const pose = (name, u) => CLIPS[name].make(u);
export const REST = (() => { const l = v => v, r = v => [-v[0], v[1], v[2]], g = add(J.wri, AD, .085), o = []; o[B.PEL] = J.pel; o[B.SPI] = J.spi; o[B.CHE] = J.che; o[B.NEC] = J.nec; o[B.HEA] = J.hea; o[B.SF] = o[B.SB] = [0, .935, 0]; for (const [k, f] of [['L', l], ['R', r]]) { o[B[k + 'UA']] = f(J.sho); o[B[k + 'FA']] = f(J.elb); o[B[k + 'HA']] = f(J.wri); o[B[k + 'TH']] = f(J.hip); o[B[k + 'SH']] = f(J.kne); o[B[k + 'FO']] = f(J.ank); o[B[k + 'TO']] = f(J.ball); o[B[k + 'C']] = f(g); } return o; })();

// one row for the turn of every bone of every clip and one for where its joint is, a stride from left to right
export function bakeClips() {
  const names = Object.keys(CLIPS), H = names.length * BONES * 2, d = new Float32Array(PHASES * H * 4);
  names.forEach((n, c) => { const last = []; for (let f = 0; f < PHASES; f++) { const { out } = CLIPS[n].make(f / PHASES); out.forEach(([q, t], b) => { const l = last[b]; if (l && l[0] * q[0] + l[1] * q[1] + l[2] * q[2] + l[3] * q[3] < 0) q = q.map(v => -v); last[b] = q; const r = (c * BONES + b) * 2; d.set(q, (r * PHASES + f) * 4); const x = add(t, qr(q, REST[b])); d.set([x[0], x[1], x[2], out[b][2] || 0], ((r + 1) * PHASES + f) * 4); }); } });
  return { w: PHASES, h: H, data: d };
}
