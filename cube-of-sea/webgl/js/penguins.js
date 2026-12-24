// Penguins: they stand about, waddle to the edge, dive in, chase through the water and shoot back out onto the ice.
//
// The model lies as if it swam, head towards +x and back up, one unit from soles to crown. On land the whole bird is
// stood on end; its head, flippers and feet turn on joints.

import { GRAVITY, HALF } from './ocean.js';
import { clamp, ease, mix, smooth, v3 } from './math.js';
import { Shape, ball, blade, blend, egg, limb, melt, torso } from './shape.js';
import { Swimmer, keepIn } from './swim.js';

const { PI, abs, hypot, max, min, sin, cos, random, atan2, sqrt } = Math;

// ---------------------------------------------------------------- model

const HEAD = [0.385, 0.004, 0], SHOULDER = [0.13, 0.02, 0.112], HIP = [-0.455, -0.01, 0];
/** For things.js: left and right flipper, head, feet. */
export const JOINTS = [[SHOULDER, [0.6, 0.8, 0]], [[SHOULDER[0], SHOULDER[1], -SHOULDER[2]], [-0.6, -0.8, 0]], [HEAD, [0, 0, 1]], [HIP, [0, 0, 1]]];

export function* penguin(cell = 0.018) {
  const black = [0.020, 0.024, 0.032], white = [0.86, 0.88, 0.88], orange = [0.90, 0.27, 0.035], m = new Shape();
  const body = torso([
    [-0.475, 0.030, -0.020, 0.030, 0.01], [-0.44, 0.080, -0.085, 0.090, 0], [-0.36, 0.115, -0.140, 0.140, -0.01], [-0.22, 0.135, -0.178, 0.162, -0.02], [-0.06, 0.135, -0.172, 0.156, -0.02],
    [0.08, 0.120, -0.138, 0.130, -0.01], [0.18, 0.096, -0.104, 0.102, 0], [0.27, 0.078, -0.080, 0.082, 0], [0.36, 0.070, -0.070, 0.070, 0], [0.41, 0.030, -0.030, 0.030, 0],
  ]);
  const tail = blade([-0.42, 0.055, 0], [-0.56, 0.115, 0], [0, 0, 1], [[0, 0.05, -0.05, 0.02, 0], [1, 0.018, -0.018, 0.008, 0]]);
  yield* m.field((x, y, z) => melt(body(x, y, z), tail(x, y, z), 0.03), [-0.60, -0.22, -0.20], [0.46, 0.18, 0.20], cell, {
    paint: (x, y, z, nx, ny) => {
      const front = -y + 0.035 - 0.10 * smooth(-0.32, -0.47, x), bib = 0.215 - 1.9 * z * z - x;
      return blend(black, white, smooth(-0.012, 0.012, min(front, bib)));
    },
  });
  yield* m.field((x, y, z) => {
    const a = abs(z);
    let d = egg(x - HEAD[0], y - HEAD[1], z, 0.098, 0.086, 0.079);
    d = melt(d, limb(x, y, z, [0.45, -0.008, 0], [0.580, -0.026, 0], 0.030, 0.0105), 0.035);
    return max(d, -9 + a);
  }, [0.26, -0.11, -0.10], [0.62, 0.11, 0.10], cell * 0.72, {
    rig: () => [3, 1],
    paint: (x, y, z) => {
      const a = abs(z);
      if (x > 0.478) return y > -0.004 - (x - 0.478) * 0.12 && x < 0.55 ? blend(black, orange, 0.25) : orange;
      const eye = hypot(x - 0.413, y - 0.018) + (a < 0.04 ? 1 : 0);
      const patch = smooth(0.034, 0.024, hypot((x - 0.388) * 1.1, (y - 0.052) * 0.9)) * smooth(0.012, 0.022, a) + smooth(0.016, 0.009, abs(x - 0.372)) * smooth(0.062, 0.070, y);
      if (eye < 0.011) return [0.004, 0.004, 0.005];
      return blend(black, white, clamp(max(patch, smooth(0.021, 0.0165, eye))));
    },
  });
  for (const s of [1, -1]) {
    const S = [SHOULDER[0], SHOULDER[1], s * SHOULDER[2]], T = [-0.235, -0.045, s * 0.215];
    const f = blade(S, T, [0, -1, 0], [[0, 0.036, -0.030, 0.020, 0], [0.25, 0.050, -0.044, 0.015, 0], [0.65, 0.044, -0.048, 0.011, 0], [1, 0.012, -0.030, 0.008, 0]]);
    yield* m.field(f, [-0.27, -0.12, min(S[2], T[2]) - 0.05], [0.19, 0.12, max(S[2], T[2]) + 0.05], cell * 0.9, {
      rig: () => [s > 0 ? 1 : 2, 1],
      paint: (x, y, z, nx, ny, nz) => (nz * s > 0 ? blend(black, white, smooth(0.030, 0.042, y - 0.005)) : white),
    });
    yield* m.field((x, y, z) => {
      const web = limb(x, y * 1.9, z, [-0.47, 0, s * 0.070], [-0.575, 0, s * 0.082], 0.030, 0.034);
      let d = max(web, abs(y) - 0.013);
      for (const o of [-0.030, 0, 0.030]) d = melt(d, limb(x, y, z, [-0.48, 0, s * 0.070 + o * 0.4], [-0.600, 0, s * 0.082 + o * 1.25], 0.013, 0.009), 0.015);
      return melt(d, ball(x + 0.455, y, z - s * 0.066, 0.032), 0.02);
    }, [-0.64, -0.05, s > 0 ? 0 : -0.16], [-0.41, 0.05, s > 0 ? 0.16 : 0], cell * 0.8, { rig: () => [4, 1], paint: () => blend(orange, [0.95, 0.45, 0.2], 0.4) });
  }
  return m.pack();
}

// ---------------------------------------------------------------- behaviour

const STAND = 0.49, LIE = 0.15; // height of its middle over the ice, in lengths, upright and on its belly
const UP = [0, 1, 0];
const turnTo = (a, b, most) => a + clamp(atan2(sin(b - a), cos(b - a)), -most, most);

/**
 * One bird. `ice` is where it stands: anything with
 *   at(p) => { pos, up } for a place p, room(p) => how far it is from the edge, out(p) => the way to the nearest edge,
 *   spot() => a place to stand on, steep => how much it tips, place(x, z) => p, and motion.
 */
/** Keeps a point within the glass. Says whether it had to. */
function inside(pos, room) {
  const far = max(abs(pos[0]), abs(pos[2])) > HALF - room;
  if (far) for (const k of [0, 2]) pos[k] = clamp(pos[k], room - HALF, HALF - room);
  return far;
}

export class Penguin {
  constructor(ice, p) {
    this.size = 0.40 + 0.06 * random();
    this.ice = ice;
    this.p = p;
    this.yaw = random() * 2 * PI;
    this.prone = 0; // 0 upright, 1 on its belly or swimming
    this.mode = 'stand';
    this.wait = 1 + 9 * random();
    this.step = 0;
    this.gait = 0;
    this.nod = 0;
    this.flap = 0.2;
    this.wings = random() * 6;
    this.v = [0, 0, 0];
    this.body = null;
    const { pos } = ice.at(p);
    this.pos = v3.mad(pos, UP, STAND * this.size);
    this.fwd = [cos(this.yaw), 0, sin(this.yaw)];
    this.up = UP;
  }
  get wet() {
    return this.mode === 'swim' || this.mode === 'back' || this.mode === 'leap';
  }

  /** Something frightens it: off the ice, by the shortest way. */
  scare(after = 0.4 * random()) {
    if (this.wet || this.mode === 'air') return;
    this.fear = after;
  }

  live(world, dt, flock) {
    if (this.mode !== 'stand') this.look = undefined;
    this.wait -= dt;
    this.wings += dt * (this.wet ? 7 + 4 * clamp(this.body.speed - 1) : 5);
    if (this.fear !== undefined && (this.fear -= dt) < 0) {
      this.fear = undefined;
      if (this.mode === 'stand' || this.mode === 'walk') {
        this.mode = 'walk';
        this.haste = 2.4;
        this.goal = null;
      }
    }
    if (this.wet) this.#swim(world, dt, flock);
    else if (this.mode === 'air') this.#fly(world, dt, flock);
    else this.#land(world, dt, flock);
  }

  // ------------------------------------------------ on the ice

  #land(world, dt, flock) {
    const { ice, size } = this, here = ice.at(this.p);
    let speed = 0;
    // On a floe that tips it loses its footing
    const slope = hypot(here.up[0], here.up[2]);
    if (slope > 0.24 && this.mode !== 'slide') {
      this.mode = 'slide';
      this.v = [0, 0, 0];
    }
    if (this.mode === 'stand') {
      if (this.wait < 0) {
        const swimming = flock.all.filter((o) => o.wet).length;
        if (random() < 0.45 && swimming < flock.all.length * 0.45) {
          this.goal = null; // to the edge
          this.haste = 1;
          this.mode = 'walk';
        } else if (random() < 0.7) {
          this.goal = ice.spot();
          this.haste = 1;
          this.mode = 'walk';
        } else this.look = this.yaw + (random() - 0.5) * 2.6;
        this.wait = 3 + 9 * random();
      }
      if (this.look !== undefined) this.yaw = turnTo(this.yaw, this.look, 1.6 * dt);
    }
    if (this.mode === 'walk') {
      const from = here.pos;
      let to;
      if (this.goal) {
        const g = ice.at(this.goal).pos;
        to = [g[0] - from[0], 0, g[2] - from[2]];
        if (hypot(to[0], to[2]) < 0.07 || this.wait < -9) {
          this.mode = 'stand';
          this.wait = 2 + 8 * random();
        }
      } else {
        to = ice.out(this.p);
        const room = ice.room(this.p);
        if (room < 0.10 || (this.haste > 1 && room < 0.18)) {
          // Hop in, head first
          const f = v3.norm([to[0], 0, to[2]]), run = this.haste > 1 ? 1.9 : 1.5;
          this.v = v3.add(ice.motion, [f[0] * run, 1.35 + 0.4 * random(), f[2] * run]);
          this.fwd = f;
          this.mode = 'air';
          this.target = null;
          this.wait = 0;
          return;
        }
      }
      this.yaw = turnTo(this.yaw, atan2(to[2], to[0]), (this.haste > 1 ? 9 : 3.2) * dt);
      const off = abs(turnTo(0, atan2(to[2], to[0]) - this.yaw, 9));
      speed = 0.27 * this.haste * clamp(1.2 - off);
    }
    if (this.mode === 'slide') {
      // Down the slope on its belly, with the brakes on once the ground is level again
      const g = world.gravity, u = here.up, down = v3.mad(g, u, -v3.dot(g, u)), v = this.v;
      const fast = v3.len(v), brake = slope > 0.10 ? 0.25 : 2.4;
      for (let k = 0; k < 3; k++) v[k] += down[k] * dt * (slope > 0.10 ? 0.8 : 0) - (fast > 0.01 ? (v[k] / fast) * min(brake * dt, fast) : 0);
      if (fast > 0.15) this.yaw = turnTo(this.yaw, atan2(v[2], v[0]), 5 * dt);
      const next = v3.mad(here.pos, v, dt);
      this.p = ice.place(next[0], next[2]);
      if (ice.room(this.p) < 0.03) {
        this.v = v3.add(ice.motion, v);
        this.fwd = v3.norm([cos(this.yaw), -0.1, sin(this.yaw)]);
        this.mode = 'air';
        this.target = null;
        return;
      }
      if (fast < 0.06 && slope < 0.12) {
        this.mode = 'stand';
        this.wait = 1.5 + 3 * random();
      }
    } else {
      // Nobody likes to be stepped on
      let next = [here.pos[0] + cos(this.yaw) * speed * dt, 0, here.pos[2] + sin(this.yaw) * speed * dt];
      for (const o of flock.all) {
        if (o === this || o.wet || o.ice !== ice) continue;
        const dx = this.pos[0] - o.pos[0], dz = this.pos[2] - o.pos[2], d = hypot(dx, dz);
        if (d < 0.21 && d > 1e-3) next = [next[0] + (dx / d) * (0.21 - d) * 4 * dt, 0, next[2] + (dz / d) * (0.21 - d) * 4 * dt];
      }
      const p = ice.place(next[0], next[2]);
      if (ice.room(p) > (this.goal ? 0.05 : 0.02)) this.p = p;
      else if (this.goal) this.goal = null, (this.mode = 'stand');
    }
    const now = ice.at(this.p);
    this.step += (speed * dt) / (0.17 * size) * 2 * PI * 0.5;
    this.gait = mix(this.gait, clamp(speed / 0.2), ease(dt, 0.15));
    const lying = this.mode === 'slide' ? 1 : 0;
    this.prone = mix(this.prone, lying, ease(dt, lying ? 0.12 : 0.32));
    const sway = 0.15 * this.gait * sin(this.step) * (1 - this.prone);
    const u = v3.norm(v3.mix(UP, now.up, this.prone));
    this.fwd = v3.norm(v3.mad([cos(this.yaw), 0, sin(this.yaw)], u, -(cos(this.yaw) * u[0] + sin(this.yaw) * u[2])));
    this.up = v3.norm(v3.mad(u, v3.cross(this.fwd, u), sway));
    this.pos = v3.mad(now.pos, this.up, mix(STAND, LIE, smooth(0, 1, this.prone)) * size);
    this.nod = mix(this.nod, this.mode === 'stand' ? 0.35 * sin(this.wings * 0.13 + this.size * 90) : -0.15, ease(dt, 0.4));
    const shake = this.mode === 'stand' && sin(this.wings * 0.11 + this.size * 300) > 0.96;
    this.flap = mix(this.flap, lying ? 0.9 : shake ? 1.0 + 0.5 * sin(this.wings * 4) : 0.16 + (this.haste > 1 ? 0.5 : 0.24) * this.gait, ease(dt, 0.1));
  }

  // ------------------------------------------------ in the air

  #fly(world, dt, flock) {
    const { v, pos, size } = this;
    for (let k = 0; k < 3; k++) {
      v[k] += world.gravity[k] * dt;
      pos[k] += v[k] * dt;
    }
    if (inside(pos, 0.1)) for (const k of [0, 2]) v[k] *= -0.4;
    const f = v3.norm(v), k = ease(dt, 0.09);
    this.fwd = v3.norm(v3.mix(this.fwd, [f[0], this.target ? max(f[1], -0.35) : f[1], f[2]], k));
    this.up = v3.norm(v3.mad(UP, this.fwd, -this.fwd[1]));
    this.prone = mix(this.prone, 1, ease(dt, 0.10));
    this.flap = mix(this.flap, 0.75, k);
    if (v[1] < 0) {
      let on = flock.under(pos, size);
      if (this.target && !on) {
        const { ice } = this.target, p = ice.place(pos[0], pos[2]);
        if (ice.room(p) > 0.02 && pos[1] < ice.at(p).pos[1] + LIE * size) on = { ice, p };
      }
      if (on) {
        // Down on its belly, and it slides on for a bit
        this.ice = on.ice;
        this.p = on.p;
        this.yaw = atan2(v[2], v[0]);
        this.v = [v[0] * 0.8, 0, v[2] * 0.8];
        this.mode = 'slide';
        this.target = null;
        return;
      }
    }
    const h = world.heightAt(pos[0], pos[2]);
    if (v[1] < 0 && pos[1] + this.fwd[1] * size * 0.4 < h - 0.02) {
      if (world.ground(pos[0], pos[2]) > h - 0.1) { // missed: there is ice here after all
        this.v = [0, 0, 0];
        this.ice = flock.shelf;
        this.p = flock.shelf.nearest(pos[0], pos[2]);
        this.mode = 'stand';
        return;
      }
      const speed = v3.len(v);
      world.ocean.drop(pos[0], pos[2], 0.10, 0.05);
      world.spray.crown(pos[0], h, pos[2], 0.10 + 0.05 * min(speed, 3), 0.06, v[0] * 0.2, v[2] * 0.2);
      world.splash(pos[0], pos[2], 0.17, 0.45);
      this.body = new Swimmer({ size, pos: v3.mad(pos, this.fwd, size * 0.5), dir: v3.norm([this.fwd[0], clamp(this.fwd[1], -0.8, -0.4), this.fwd[2]]), radius: 0.26 });
      this.pace = this.body.speed = min(speed, 2.6);
      this.mode = 'swim';
      this.stay = 9 + 16 * random();
      this.target = null;
    }
  }

  // ------------------------------------------------ in the water

  #swim(world, dt, flock) {
    const { body, size } = this, { pos } = body;
    this.stay -= dt;
    let want, pace;
    if (this.mode === 'swim') {
      if (this.stay < 0) this.#choose(flock);
      const lead = flock.goal(this);
      want = v3.sub(lead, pos);
      const far = v3.len(want);
      want = v3.mad(v3.mul(want, 1 / max(far, 0.5)), body.dir, 0.6);
      for (const o of flock.all) {
        if (o === this || !o.wet) continue;
        const d = v3.sub(pos, o.body.pos), l = v3.len(d);
        if (l < 0.4) want = v3.mad(want, d, ((0.4 - l) * 5) / max(l, 0.08));
      }
      pace = clamp(0.7 + 0.8 * far, 0.8, 2.1);
    } else if (this.mode === 'back') {
      // To a point under the water from where it can shoot up to its landing place
      const t = this.#landing(), from = v3.mad([t.pos[0], -1.05, t.pos[2]], t.in, -1.15 - t.fly);
      want = v3.sub(from, pos);
      const far = v3.len(want);
      want = v3.mul(want, 1 / max(far, 0.01));
      pace = clamp(1 + far, 1.2, 2.4);
      if (far < 0.28) {
        this.mode = 'leap';
        this.stay = 2;
      } else if (this.stay < -14) this.#choose(flock);
    } else {
      const t = this.#landing(), out = v3.mad([t.pos[0], 0.1, t.pos[2]], t.in, -t.fly);
      want = v3.norm(v3.sub(out, pos));
      want = v3.norm(v3.mix(want, v3.norm([t.in[0] * t.flat, t.rise, t.in[2] * t.flat]), smooth(-0.7, -0.15, pos[1])));
      pace = 4;
      if (this.stay < 0) this.mode = 'back';
    }
    if (this.mode !== 'leap') want = keepIn(body, flock.clear(pos, v3.norm(want), world), { wall: 4.75, reach: 0.8, look: 0.25, top: -0.12, bottom: world.ground });
    this.pace = mix(this.pace ?? body.speed, pace, ease(dt, this.mode === 'leap' ? 0.16 : 0.35));
    body.swim(dt, want, this.pace, this.mode === 'leap' ? 0.18 : 0.26, 0.6);
    inside(pos, 0.06);
    this.fwd = body.dir;
    this.up = body.back();
    this.pos = v3.mad(pos, body.dir, -size * 0.5);
    this.prone = 1;
    this.nod = mix(this.nod, 0, ease(dt, 0.2));
    this.flap = 1.15 + 0.62 * sin(this.wings * 1.6) * clamp(this.pace);
    const h = world.heightAt(pos[0], pos[2]);
    if (pos[1] > h + 0.03) {
      this.v = v3.mul(body.dir, this.pace);
      if (this.mode === 'leap') {
        // Aim well: it always makes it
        const t = this.#landing(), up = t.rise, top = t.pos[1] + LIE * size, fall = this.pos[1] + (up * up) / (2 * GRAVITY) - top;
        const time = up / GRAVITY + sqrt((2 * max(fall, 0.02)) / GRAVITY);
        this.v = [(t.pos[0] - this.pos[0]) / time, up, (t.pos[2] - this.pos[2]) / time];
        const l = hypot(this.v[0], this.v[2]);
        if (l > 2.4) for (const k of [0, 2]) this.v[k] *= 2.4 / l;
      } else this.target = null;
      this.mode = 'air';
      world.spray.crown(pos[0], h, pos[2], 0.10, 0.05, this.v[0] * 0.3, this.v[2] * 0.3);
      world.splash(pos[0], pos[2], 0.14, 0.3);
      this.haste = 1;
    }
  }
  /** Picks a place to get out. */
  #choose(flock) {
    const t = flock.perch(this);
    this.stay = 0;
    if (!t) return void (this.stay = 3);
    this.target = t;
    this.mode = 'back';
  }
  /** Where it means to land by now, which way that is from the water, and what it takes to get up there. */
  #landing() {
    const { ice, p, from } = this.target, { pos } = ice.at(p), into = from ?? v3.mul(ice.out(p), -1), l = hypot(into[0], into[2]) || 1;
    const high = max(pos[1], 0) + 0.20, rise = sqrt(2 * GRAVITY * high), time = rise / GRAVITY + sqrt((2 * 0.16) / GRAVITY), flat = 1.6;
    return { pos, in: [into[0] / l, 0, into[2] / l], rise, flat, fly: flat * time };
  }

  // ------------------------------------------------ drawing

  /** Hands its pose to copy i of the model. */
  show(kind, i, ahead) {
    const a = (this.prone * PI) / 2, c = cos(a), s = sin(a), { up, fwd, size } = this;
    const X = v3.add(v3.mul(up, c), v3.mul(fwd, s)), Y = v3.add(v3.mul(fwd, -c), v3.mul(up, s)), Z = v3.cross(X, Y);
    const p = this.wet ? v3.mad(this.pos, fwd, this.body.speed * ahead) : this.mode === 'air' ? v3.mad(this.pos, this.v, ahead) : this.pos;
    kind.solid(i, [...X, ...Y, ...Z], p, size, this.flap, this.flap, -(PI / 2) * (1 - this.prone) + this.nod * (1 - this.prone), (PI / 2) * (1 - smooth(0.2, 0.9, this.prone)));
  }
}
