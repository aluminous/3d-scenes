// The yacht as a rigid body.
//
// Its bottom is split into patches. Each patch asks the water for the height, slope and current
// under it, and answers with buoyancy and drag. The same forces are handed back to the water as
// pressure, so the boat makes its own waves: a ring when it drops in, a wake when it moves.

import { STERN, LENGTH, chineZ, chineY, keelY, sheer, beam } from './yacht.js';
import { HALF, GRAVITY } from './ocean.js';
import { clamp, mix, smooth, m3, m4, quat, v3 } from './math.js';

export const SCALE = 1.0; // size of the model in the block

const STATIONS = 8;

export class Boat {
  /** ground(x, z): height of the bed. home: where it lies at anchor */
  constructor({ ground, home }) {
    const S = SCALE;
    this.ground = ground;
    this.patches = [];
    const x0 = 0.0, x1 = 0.93;
    const dx = ((x1 - x0) / STATIONS) * LENGTH * S;
    let volume = 0, mx = 0;
    for (let i = 0; i < STATIONS; i++) {
      const s = mix(x0, x1, (i + 0.5) / STATIONS);
      const w = chineZ(s);
      for (const [f, share] of [[-0.64, 0.36], [0, 0.28], [0.64, 0.36]]) {
        const y = mix(keelY(s), chineY(s), Math.abs(f));
        const p = { q: [(STERN + LENGTH * s) * S, y * S, f * w * S], area: dx * 2 * w * S * share, tall: (sheer(s) - y) * S, s, rest: 0, force: 0, x: 0, z: 0, under: 0 };
        const d = Math.max(0, -p.q[1]);
        volume += p.area * d;
        mx += p.area * d * p.q[0];
        this.patches.push(p);
      }
    }
    this.mass = volume; // floats at the painted waterline: mass / density is the volume pushed aside
    this.centre = [mx / volume, 0.13 * S, 0];
    const L = LENGTH * S, B = 0.92 * S;
    this.inertia = [this.mass * (0.37 * B) ** 2, this.mass * (0.27 * L) ** 2, this.mass * (0.27 * L) ** 2];
    // Points that must stay inside the block
    this.bumpers = [[1.52, 0.4, 0], [1.1, 0.3, beam(0.86)], [1.1, 0.3, -beam(0.86)], [0.2, 0.2, 0.47], [0.2, 0.2, -0.47], [-1.8, 0.08, 0.37], [-1.8, 0.08, -0.37]].map((p) => v3.sub(v3.mul(p, S), this.centre));
    for (const p of this.patches) p.r = v3.sub(p.q, this.centre);
    this.out = new Float64Array(6);
    this.home = home;
    this.bow = v3.sub([1.45 * S, 0.1 * S, 0], this.centre);
    this.weather = { wind: [0.6, -0.8], sea: 0 }; // where the wind blows to, and how hard
    this.events = [];
    this.reset();
  }

  reset(x = this.home[0], z = this.home[1], yaw = 0.5) {
    this.pos = [x, this.centre[1], z];
    this.q = quat.axis([0, 1, 0], yaw);
    this.v = [0, 0, 0];
    this.w = [0, 0, 0];
    this.R = m3.fromQuat(this.q);
    this.throttle = 0; // -1..1
    this.rudder = 0; // -1 to port, 1 to starboard
    this.twist = 0; // one engine ahead and one astern: turns on the spot
    this.afloat = 1;
    this.shoal = 0; // 1 once it is well into the shallows
    this.grab = null;
    this.idle = 0;
    for (const p of this.patches) {
      const r = m3.mul(this.R, p.r);
      p.x = x + r[0];
      p.z = z + r[2];
      p.force = p.rest = GRAVITY * p.area * Math.max(0, -p.q[1]);
    }
  }

  /** The attitude after turning on for dt seconds. */
  #turned(dt) {
    const { q, w } = this, h = 0.5 * dt;
    const d = quat.mul([w[0] * h, w[1] * h, w[2] * h, 0], q);
    return quat.norm([q[0] + d[0], q[1] + d[1], q[2] + d[2], q[3] + d[3]]);
  }

  /** Model space to block space, `ahead` seconds after the last step. */
  matrix(ahead = 0) {
    const R = ahead ? m3.fromQuat(this.#turned(ahead)) : this.R, S = SCALE, c = this.centre;
    const t = v3.sub(v3.mad(this.pos, this.v, ahead), m3.mul(R, c));
    const m = m4.rigid(R, t);
    for (let i = 0; i < 11; i++) m[i] *= S;
    return m;
  }
  toBlock(q) {
    return v3.add(this.pos, m3.mul(this.R, v3.sub(v3.mul(q, SCALE), this.centre)));
  }
  get forward() {
    return [this.R[0], this.R[1], this.R[2]];
  }
  get speed() {
    return v3.dot(this.v, this.forward);
  }

  /** Feels the water and moves. Call before the water clears its pressure for the step. */
  feel(ocean, dt, gravity, still) {
    const { mass, R, pos, v, w, out, ground } = this;
    const F = v3.mul(gravity, mass);
    const T = [0, 0, 0];
    const push = (r, fx, fy, fz) => {
      F[0] += fx; F[1] += fy; F[2] += fz;
      T[0] += r[1] * fz - r[2] * fy;
      T[1] += r[2] * fx - r[0] * fz;
      T[2] += r[0] * fy - r[1] * fx;
    };
    const f = [R[0], 0, R[2]]; // heading, flat
    const fl = Math.hypot(f[0], f[2]) || 1;
    f[0] /= fl; f[2] /= fl;
    const g = v3.len(gravity);
    let afloat = 0, aground = false, held = 0;
    for (const p of this.patches) {
      const r = m3.mul(R, p.r);
      const x = pos[0] + r[0], y = pos[1] + r[1], z = pos[2] + r[2];
      p.x = x; p.z = z;
      const vx = v[0] + w[1] * r[2] - w[2] * r[1];
      const vy = v[1] + w[2] * r[0] - w[0] * r[2];
      const vz = v[2] + w[0] * r[1] - w[1] * r[0];
      ocean.sample(clamp(x, -HALF, HALF), clamp(z, -HALF, HALF), out);
      const deep = out[0] - y;
      let up = 0;
      if (deep > 0) {
        const d = Math.min(deep, p.tall);
        const wet = Math.min(1, deep / 0.09);
        afloat += p.area * wet;
        const lift = g * p.area * d;
        const rx = vx - out[4], ry = vy - out[1], rz = vz - out[5];
        const along = rx * f[0] + rz * f[2];
        const sx = rx - along * f[0], sz = rz - along * f[2];
        const slip = Math.hypot(sx, sz);
        const cAlong = p.area * wet * (0.03 + 0.032 * Math.abs(along));
        const cSide = p.area * wet * (0.55 + 1.7 * slip) * (0.4 + d * 2.2);
        const cUp = p.area * wet * (1.1 + 2.2 * Math.abs(ry));
        // Moving water also lifts a planing hull, mostly under its forward half
        const plane = 0.05 * p.area * wet * Math.max(0, along) ** 2 * smoothPlane(p.s);
        up = lift - cUp * ry + plane;
        push(r, -lift * out[2] - cAlong * along * f[0] - cSide * sx, up, -lift * out[3] - cAlong * along * f[2] - cSide * sz);
        if (p.under <= 0 && ry < -1.0) this.events.push({ x, y: out[0], z, hit: -ry * p.area * 2, vx: vx * 0.6, vz: vz * 0.6 });
      }
      p.under = deep;
      p.force = Math.max(0, up);
      p.rest += (p.force - p.rest) * Math.min(1, dt / 0.4);
      // Running aground
      const bed = ground(clamp(x, -HALF, HALF), clamp(z, -HALF, HALF));
      if (y < bed) {
        const n = Math.min(bed - y, 0.4) * 160 * p.area - Math.min(0, vy) * 6 * p.area;
        push([r[0] * 0.3, 0, r[2] * 0.3], 0, n, 0); // sand gives way under the higher side, so it hardly tips the hull
        push([r[0], 0, r[2]], -vx * 5 * p.area, 0, -vz * 5 * p.area); // level with the centre, so that it does not trip
        aground = true;
      }
    }
    this.afloat = afloat;
    this.idle = this.throttle || this.twist || this.grab || !still ? 0 : this.idle + dt;

    // Propellers and rudder
    if (this.throttle || this.twist) {
      const bite = Math.min(1, Math.max(0, this.patches[1].under) / 0.1);
      const r = m3.mul(R, v3.sub([-1.38 * SCALE, -0.16 * SCALE, 0], this.centre));
      const side = [-f[2], 0, f[0]];
      const thrust = this.throttle * 2.5 * mass * bite;
      const steer = this.rudder * mass * (1.1 * Math.abs(this.throttle) + 0.42 * this.speed) * bite;
      push(r, thrust * f[0] - steer * side[0], 0.0, thrust * f[2] - steer * side[2]);
      T[1] -= this.twist * 3.4 * mass * bite;
    }
    // Ballast. Gentle at small angles, where the hull rights itself, and firm once it lies well over.
    // It turns the yacht as briskly end over end as over its side, so it is worked out as a turning rate.
    let righting = [0, 0, 0];
    if (afloat > 0 || aground) {
      const up = v3.mul(gravity, -1 / g);
      const top = [R[3], R[4], R[5]];
      let axis = v3.cross(top, up);
      const upright = v3.dot(top, up) > 0, sin = v3.len(axis);
      if (!upright && sin < 0.3) axis = [R[0], R[1], R[2]]; // upside down: roll out of it
      const lean = upright ? sin : 1;
      // Over the shallows it stands firmer, or the water would trip it as it slides off sideways
      const k = Math.min(1, Math.max(aground ? 1 : 0, afloat / 0.6)) * ((2 + 32 * this.shoal) * lean + 45 * Math.max(0, lean - 0.42));
      righting = m3.tmul(R, v3.mul(v3.norm(axis), k));
    }
    // At anchor, once it is left alone. In light airs it just comes back to its spot; in a blow the
    // wind pushes on the topsides and the line holds the bow, so it swings round to face the waves.
    if (this.idle > 1.5) {
      const { wind, sea } = this.weather;
      const on = mass * Math.min(1, (this.idle - 1.5) / 3);
      const swing = smooth(0.3, 0.6, sea);
      const r = v3.mul(m3.mul(R, this.bow), swing);
      r[1] = 0; // level with the centre, or a line on a raised bow would haul it upright
      const k = on * (0.10 + 1.3 * sea * sea), c = on * 0.6 * sea;
      const x = this.home[0] - wind[0] * 1.6 * swing - pos[0] - r[0];
      const z = this.home[1] - wind[1] * 1.6 * swing - pos[2] - r[2];
      push(r, x * k - (v[0] + w[1] * r[2]) * c, 0, z * k - (v[2] - w[1] * r[0]) * c);
      F[0] += wind[0] * on * 0.5 * swing;
      F[2] += wind[1] * on * 0.5 * swing;
    }
    // A hand holding it
    if (this.grab) {
      const { at, to } = this.grab;
      const r = m3.mul(R, at);
      const c = v3.add(pos, r);
      const u = [v[0] + w[1] * r[2] - w[2] * r[1], v[1] + w[2] * r[0] - w[0] * r[2], v[2] + w[0] * r[1] - w[1] * r[0]];
      const a = [0, 1, 2].map((k) => clamp((to[k] - c[k]) * 34 - u[k] * 7.5, -46, 46) * mass);
      push(r, a[0], a[1], a[2]);
      held = 1;
    }
    // The glass keeps it in, and shallow water sends it back out before it can climb the beach
    const draft = 0.5 + 0.4 * this.weather.sea;
    this.shoal = 0;
    const e = 0.25, home = v3.norm([this.home[0] - pos[0], 0, this.home[1] - pos[2]]);
    /** Down the slope at a point, and h times as hard towards home. */
    const down = (x, z, h) => v3.norm([ground(x - e, z) - ground(x + e, z) + home[0] * h, 0, ground(x, z - e) - ground(x, z + e) + home[2] * h]);
    for (const b of this.bumpers) {
      const r = m3.mul(R, b);
      const x = clamp(pos[0] + r[0], -HALF, HALF), z = clamp(pos[2] + r[2], -HALF, HALF);
      const short = (afloat || aground) && !this.grab ? draft + ground(x, z) : 0;
      if (short > 0) {
        this.shoal = Math.max(this.shoal, Math.min(1, short / 0.3));
        // High and dry it all goes one way, or it would never get off a flat shelf
        const n = afloat < 0.5 ? down(clamp(pos[0], -HALF, HALF), clamp(pos[2], -HALF, HALF), 0.12) : v3.mad(down(x, z, 0), home, 0.5);
        const out = (v[0] + w[1] * r[2]) * n[0] + (v[2] - w[1] * r[0]) * n[2]; // it slides out at an easy pace
        push([r[0], 0, r[2]], ...v3.mul(n, (Math.min(short, 0.6) * 40 * clamp(1 - out / 0.9) + Math.max(0, -out) * 5) * mass));
      }
      for (const k of [0, 2]) {
        const c = pos[k] + r[k];
        const over = Math.abs(c) - (HALF - 0.08);
        if (over > 0) {
          const sg = Math.sign(c);
          const vk = k ? v[2] + w[0] * r[1] - w[1] * r[0] : v[0] + w[1] * r[2] - w[2] * r[1];
          const n = -sg * (over * 60 + Math.max(0, vk * sg) * 5) * mass;
          push([r[0], 0, r[2]], k ? 0 : n, 0, k ? n : 0); // level with the centre, so that it does not trip
        }
      }
    }

    // Integrate; rotation in the boat's own axes
    for (let k = 0; k < 3; k++) v[k] += (F[k] / mass) * dt;
    const TL = m3.tmul(R, T), WL = m3.tmul(R, w), I = this.inertia;
    const L = [I[0] * WL[0], I[1] * WL[1], I[2] * WL[2]];
    const gyro = v3.cross(WL, L);
    for (let k = 0; k < 3; k++) TL[k] = (TL[k] - gyro[k]) / I[k] + righting[k];
    TL[0] -= WL[0] * (1.2 + 2.2 * Math.abs(WL[0])) * Math.min(1, afloat); // bilge keels
    if (held) {
      // The hand keeps it more or less level
      const up = m3.tmul(R, v3.mul(gravity, -1 / g)); // seen from the boat
      TL[0] += 110 * up[2] - 15 * WL[0];
      TL[1] -= 5 * WL[1];
      TL[2] += -110 * up[0] - 15 * WL[2];
    }
    for (let k = 0; k < 3; k++) WL[k] = (WL[k] + TL[k] * dt) * (1 - 0.25 * dt);
    this.w = m3.mul(R, WL);
    const sp = v3.len(v);
    if (sp > 9) this.v = v3.mul(v, 9 / sp);
    const sw = v3.len(this.w);
    if (sw > 9) this.w = v3.mul(this.w, 9 / sw);
    for (let k = 0; k < 3; k++) pos[k] += this.v[k] * dt;
    this.q = this.#turned(dt);
    this.R = m3.fromQuat(this.q);
    if (!pos.every(Number.isFinite) || Math.abs(pos[1]) > 12) this.reset();
  }

  /** Presses on the water with the forces that were just felt. */
  press(ocean) {
    for (const p of this.patches) if (p.force > 1e-5 || p.rest > 1e-5) ocean.float(p.x, p.z, 0.25, p.force, p.rest);
  }
}

const smoothPlane = (s) => clamp((s - 0.2) / 0.5) * 1.6;
