//! Floating ice: its shapes, and the physics that makes it bob, tip, drift and knock into things.
//!
//! Models are in units of a floe's radius, with the middle of the slab at y = 0. The iceberg is in block units, with
//! the water at y = 0.

use std::f64::consts::{PI, TAU};
use std::sync::LazyLock;

use crate::boat::Boat;
use crate::ice::{off_shelf, seaward};
use crate::math::{M3, Quat, Rng, V3, clamp01, mix, mix3, smooth, unturn, v3};
use crate::ocean::{COARSE, GRAVITY, HALF, Ocean};
use crate::shape::{Model, Shape, carve, melt};
use crate::terrain::noise;
use crate::world::{Flow, World};

/// v without its height.
pub fn flat(v: V3) -> V3 {
    v3(v.x, 0.0, v.z)
}

// ---------------------------------------------------------------- shapes

/// Thickness at a radius of 1: of the two kinds of floe, and of a lump.
pub const TALL: [f64; 3] = [0.32, 0.44, 1.7];
pub const LUMP: usize = 2;
const WEIGHT: f64 = 0.66; // of the ice, compared to water. Real ice is heavier, but then every wave would wash over it
const SNOW: [f64; 3] = [0.93, 0.96, 0.98];
const BLUE: [f64; 3] = [0.50, 0.80, 0.90];
const DEEP: [f64; 3] = [0.30, 0.66, 0.80];

/// A flat side: the way it faces, and how far out it is.
type Side = (V3, f64);

fn side([x, y, z, r]: [f64; 4]) -> Side {
    (v3(x, y, z).normalize(), r)
}
/// Distance from the surface of what lies within all of some sides, with the edges between them rounded.
fn within(sides: &[Side], p: V3, k: f64) -> f64 {
    sides.iter().fold(-9.0, |d, (n, r)| carve(d, r - n.dot(p), k))
}

/// A slab with a broken outline, a rim that other floes have pushed up, and a foot under the water.
pub async fn floe(seed: u32, tall: f64, cell: f64) -> Model {
    let (mut dice, seed) = (Rng(seed), seed as f64);
    let n = 7 + (dice.next() * 3.0) as usize;
    let around = |i: usize| {
        let (s, c) = ((i as f64 + 0.7 * (dice.next() - 0.5)) / n as f64 * TAU).sin_cos();
        (v3(c, 0.0, s), 0.80 + 0.13 * dice.next())
    };
    let sides: Vec<_> = (0..n).map(around).collect();
    let field = |p: V3| {
        let edge = within(&sides, p, 0.10) + 0.035 * noise(p.x * 3.1 + seed, p.z * 3.1);
        let foot = 0.10 * smooth(0.03, -0.05, p.y) * (1.0 - 0.6 * smooth(-0.05, -0.17, p.y));
        let rim = 0.035 * smooth(-0.30, -0.06, edge) + 0.018 * noise(p.x * 2.3 + 5.0, p.z * 2.3 + seed);
        let (top, under) = (p.y - (tall / 2.0 - 0.03) - rim, -p.y - tall / 2.0 + 0.05 * p.x.hypot(p.z));
        carve(edge - foot, -top.max(under), 0.07)
    };
    let paint = |p: V3, n: V3, open: f64| {
        let (wet, steep) = (smooth(0.09, -0.04, p.y), smooth(0.85, 0.3, n.y));
        let [r, g, b] = mix3(SNOW, mix3(BLUE, DEEP, 0.6 * wet), (0.9 * wet).max(0.55 * steep));
        [r, g, b, 0.45 + 0.55 * open]
    };
    let mut m = Shape::default();
    m.field(field, [v3(-1.12, -tall / 2.0 - 0.07, -1.12), v3(1.12, tall / 2.0 + 0.09, 1.12)], cell, 0.2, paint, |_| [0.0; 4]).await;
    m.pack()
}

/// A lump that has come off something bigger.
pub async fn chunk(seed: u32) -> Model {
    let mut dice = Rng(seed);
    let sides = [(); 13].map(|_| side([dice.next() - 0.5, (dice.next() - 0.5) * 1.3, dice.next() - 0.5, 0.62 + 0.3 * dice.next()]));
    let paint = |_, n: V3, _| mix3(SNOW, BLUE, 0.35 + 0.4 * smooth(0.4, -0.4, n.y));
    let mut m = Shape::default();
    m.field(|p| within(&sides, p, 0.10).max(p.length() - 1.12), [V3::splat(-1.2), V3::splat(1.2)], 0.12, 0.3, paint, |_| [0.0; 4]).await;
    m.pack()
}

/// The sides of the iceberg: of its peak, of the shoulder round that, and of the keel under water.
static BERG: LazyLock<[Vec<Side>; 3]> = LazyLock::new(|| {
    let peak = [
        [1.0, 0.42, 0.25, 0.56], [-1.0, 0.30, 0.15, 0.62], [0.15, 0.26, 1.0, 0.60], [-0.1, 0.36, -1.0, 0.62], [0.8, 0.55, 0.9, 0.66], [-0.8, 0.45, 0.8, 0.68],
        [0.9, 0.35, -0.7, 0.70], [-0.75, 0.4, -0.8, 0.72], [0.42, 1.0, 0.25, 1.24], [-0.6, 1.0, -0.2, 1.30], [0.0, -1.0, 0.0, 0.9],
    ];
    let shoulder = [
        [1.0, 0.10, 0.1, 1.18], [-1.0, 0.12, 0.2, 1.16], [0.1, 0.12, 1.0, 1.20], [0.0, 0.10, -1.0, 1.14], [0.9, 0.18, 0.8, 1.24], [-0.8, 0.12, 0.9, 1.22],
        [0.8, 0.12, -0.9, 1.26], [-0.9, 0.15, -0.8, 1.20], [0.10, 1.0, 0.13, 0.40], [0.0, -1.0, 0.0, 0.9],
    ];
    let keel = [
        [1.0, 0.10, 0.2, 1.36], [-1.0, 0.05, 0.1, 1.34], [0.1, 0.05, 1.0, 1.36], [0.2, 0.08, -1.0, 1.30], [0.9, -0.1, 0.9, 1.46], [-0.8, -0.05, 0.9, 1.42],
        [0.9, -0.1, -0.8, 1.44], [-0.8, -0.1, -0.9, 1.40], [0.8, -0.62, 0.3, 1.78], [-0.9, -0.55, 0.2, 1.72], [0.1, -0.6, 0.9, 1.76], [0.0, -0.65, -0.9, 1.70],
        [0.5, -1.0, -0.4, 2.65], [-0.45, -1.0, 0.35, 2.75], [0.1, 1.0, 0.0, 0.10],
    ];
    [&peak[..], &shoulder, &keel].map(|sides| sides.iter().copied().map(side).collect())
});

/// Distance from the surface of the iceberg, about its own middle.
pub fn berg_at(p: V3) -> f64 {
    let [peak, shoulder, keel] = &*BERG;
    let V3 { x, y, z } = p;
    let mut d = 9.0;
    if y > -0.7 {
        d = melt(within(peak, p + v3(0.30, 0.0, 0.25), 0.05), within(shoulder, p, 0.06), 0.10);
        d += 0.030 * noise(x * 3.3 + y, z * 3.3 - y) - 0.045 * noise(x * 1.7 + 9.0, y * 1.3 + z * 1.7).max(0.0);
        d += 0.06 * (-(y + 0.02).powi(2) / 0.006).exp(); // worn away at the waterline
    }
    // Under water the swell has rounded it and left hollows like thumb marks
    if y < 0.4 {
        let hollows = 0.055 * noise(x * 1.9 + 3.0, y * 1.6 + z * 1.1).abs() + 0.05 * noise(z * 1.3 + y, x * 1.2 + 7.0);
        d = melt(d, within(keel, p, 0.22) + hollows, 0.12);
    }
    d
}
pub async fn berg(cell: f64) -> Model {
    let paint = |p: V3, n: V3, open: f64| {
        let (wet, steep) = (smooth(0.05, -0.12, p.y), smooth(0.80, 0.25, n.y));
        let band = smooth(0.12, 0.42, noise(p.y * 5.5 + 0.8 * p.x, p.z * 0.5 + p.x * 0.7)); // old layers of clear blue ice
        let c = mix3(SNOW, BLUE, (steep * (0.30 + 0.45 * band)).max(0.7 * wet));
        let [r, g, b] = mix3(c, DEEP, 0.55 * smooth(-0.3, -2.6, p.y) + 0.25 * wet * band);
        [r, g, b, 0.35 + 0.65 * open]
    };
    let mut m = Shape::default();
    m.field(berg_at, [v3(-1.75, -3.35, -1.75), v3(1.75, 1.62, 1.75)], cell, 0.35, paint, |_| [0.0; 4]).await;
    m.pack()
}

// ---------------------------------------------------------------- motion

/// Points where a floe asks the water for its height, in radii: the middle, and a ring of six around it.
const SPOTS: [[f64; 2]; 7] = {
    let (x, z) = (RING / 2.0, RING * 0.866_025_403_784_438_6);
    [[0.0, 0.0], [RING, 0.0], [x, z], [-x, z], [-RING, 0.0], [-x, -z], [x, -z]]
};
const RING: f64 = 0.68;
const SMALL: f64 = 0.3; // smaller ones have just the one in the middle

/// A floe or a lump of ice: a rigid body in the water. Time is in seconds, water weighs 1.
pub struct Floe {
    /// Its number. Lumps come and go, but no other ever gets the same one.
    pub id: usize,
    /// Which shape it has, see TALL.
    pub kind: usize,
    pub r: f64,
    tall: f64,
    area: f64,
    mass: f64,
    heave: f64, // its mass on the way up and down
    inertia: V3,
    /// Where the current takes it.
    pub home: [f64; 2],
    pub age: f64,

    pub pos: V3,
    pub v: V3,
    pub w: V3,
    q: Quat,
    /// Attitude. The columns are its axes; y points up out of it.
    pub axes: M3,
    wet: f64,    // how much of it is in the water, 0 to 1
    aloft: bool, // still falling
    force: f64,  // of the water, upwards
    rest: f64,   // the slowly varying part of that
}

impl Floe {
    /// Lies still in the water at a point.
    pub fn new(id: usize, kind: usize, r: f64, home: [f64; 2], yaw: f64) -> Self {
        let (tall, area) = (TALL[kind] * r, PI * r * r * 0.86);
        let mass = WEIGHT * area * tall;
        // The water that has to move along with it counts too
        let (heave, tip) = (mass + 0.9 * r.powi(3), mass * r * r / 4.0 + 0.22 * r.powi(5));
        let (pos, q) = (v3(home[0], tall * (0.5 - WEIGHT), home[1]), Quat::from_rotation_y(yaw));
        Floe {
            id, kind, r, tall, area, mass, heave, inertia: v3(tip, mass * r * r / 2.0, tip), home, age: 0.0,
            pos, v: V3::ZERO, w: V3::ZERO, q, axes: M3::from_quat(q), wet: 0.0, aloft: false, force: GRAVITY * mass, rest: GRAVITY * mass,
        }
    }

    /// It melts, and floats all the same.
    pub fn shrink(&mut self, by: f64) {
        let k = 1.0 - by / self.r;
        (self.r, self.tall, self.area) = (self.r * k, self.tall * k, self.area * k * k);
        (self.mass, self.heave) = (self.mass * k.powi(3), self.heave * k.powi(3));
        self.inertia *= k.powi(5);
    }
    /// A point on its top, given in radii from its middle.
    pub fn top(&self, [u, v]: [f64; 2]) -> V3 {
        self.pos + self.axes * v3(u * self.r, self.tall / 2.0, v * self.r)
    }
    /// The other way about: where on it is this point?
    pub fn local(&self, x: f64, z: f64) -> [f64; 2] {
        let (d, up) = (v3(x - self.pos.x, 0.0, z - self.pos.z), self.axes.y_axis);
        let q = unturn(&self.axes, d - V3::Y * (d.dot(up) / up.y.max(0.3))) / self.r;
        [q.x, q.z]
    }
    /// The angle between it and the level.
    pub fn tilt(&self) -> f64 {
        self.axes.y_axis.y.clamp(-1.0, 1.0).acos()
    }

    /// Pushes it at a point given in radii, with a force for each unit of its mass.
    pub fn press(&mut self, [u, v]: [f64; 2], force: V3, dt: f64) {
        let force = force * self.mass;
        self.v += force / v3(self.mass, self.heave, self.mass) * dt;
        self.w += (self.axes * v3(u * self.r, 0.0, v * self.r)).cross(force) / self.inertia * dt;
    }

    pub fn step(&mut self, world: &mut World, dt: f64) {
        let Floe { r, tall, area, mass, pos, v, w, axes, .. } = *self;
        let spots = if r > SMALL { &SPOTS[..] } else { &SPOTS[..1] };
        let share = 1.0 / spots.len() as f64;
        let (mut up, mut wet, mut sea) = (0.0, 0.0, 0.0);
        let (mut current, mut slope, mut torque) = (V3::ZERO, V3::ZERO, V3::ZERO);
        for &[a, b] in spots {
            let arm = axes * v3(a * r, 0.0, b * r);
            let at = pos + arm;
            let [flow_x, flow_z, rise, height] = water(&world.flow, at.x, at.z);
            let deep = (height - (at.y - tall / 2.0)).clamp(0.0, tall);
            let under = clamp01(deep / (0.25 * tall));
            let sink = (v + w.cross(arm)).y - rise;
            let f = area * share * (GRAVITY * deep - under * (1.5 + 1.6 * sink.abs()) * sink);
            up += f;
            wet += under * share;
            sea += height * share;
            current += v3(flow_x, 0.0, flow_z) * share;
            slope += v3(a, 0.0, b) * height;
            torque += arm.cross(V3::Y * f);
        }
        self.aloft = pos.y > sea + 0.6;

        // It slides down the slope of a plane fitted through the heights, the water drags it along, and a gentle
        // current brings it home
        let slope = axes * slope / (3.0 * RING * RING * r);
        let past = current - flat(v);
        let drag = wet * (0.30 * area + 2.0 * r * WEIGHT * tall * (0.4 + 1.1 * past.length()));
        let home = v3(self.home[0] - pos.x, 0.0, self.home[1] - pos.z);
        let far = home.length();
        let along = (world.gravity * mass - slope * (GRAVITY * mass * wet) + past * drag) / (1.25 * mass) + home * (0.035 * far.min(1.5) / far.max(0.01) * wet);
        self.v += flat(along) * dt;
        self.v.y += (mass * world.gravity.y + up) / if wet > 0.0 { self.heave } else { mass } * dt;

        let upright = axes.y_axis.cross(V3::Y); // the turn that would bring it level
        if r > SMALL {
            // It never turns over: the bottom is the heavier side
            let lean = (self.tilt() - 0.45).max(0.0);
            self.w += (torque / self.inertia + upright.normalize_or_zero() * (lean * 60.0)) * dt;
        } else {
            // Small ones just follow the water, and tumble in the air
            self.w += (upright * 6.0 - flat(w) * 5.0) * (wet * dt);
        }
        self.w *= V3::ONE - v3(0.5, 0.7, 0.5) * (wet * dt);

        // How hard it lands in the water
        let hit = if self.wet <= 0.0 && wet > 0.0 { -self.v.y } else { 0.0 };
        self.wet = wet;
        self.pos += self.v * dt;
        let h = self.w * (0.5 * dt);
        self.q = (self.q + Quat::from_xyzw(h.x, h.y, h.z, 0.0) * self.q).normalize();
        self.axes = M3::from_quat(self.q);
        self.force = up.max(0.0);
        self.rest += (self.force - self.rest) * (dt / 0.6).min(1.0);
        let V3 { x, y, z } = self.pos;
        if hit > 0.7 {
            let power = clamp01(hit * 0.25);
            world.ocean.drop(x, z, r.max(0.14), 0.05 + 0.12 * power);
            world.spray.crown(v3(x, world.height_at(x, z), z), 0.15 + 0.5 * power * (r * 3.0).min(1.0), r * 0.7, V3::ZERO);
            world.splash(x, z, r + 0.15, 0.3 + 0.5 * power);
        }
        if !self.pos.is_finite() || y.abs() > 9.0 {
            *self = Floe { age: self.age, ..Floe::new(self.id, self.kind, r, self.home, 0.0) };
        }
    }

    /// Hands its push to the water, so that it makes waves of its own.
    pub fn weigh(&self, ocean: &mut Ocean) {
        if self.r > SMALL {
            ocean.float(self.pos.x, self.pos.z, self.r * 0.55, self.force, self.rest);
        }
    }
    fn body(&mut self) -> Body<'_> {
        Body { pos: &mut self.pos, v: &mut self.v, mass: self.mass }
    }
}

/// The water at a point, off the coarse map: its speed along x and z, how fast it rises, and its height.
fn water(flow: &Flow, x: f64, z: f64) -> [f64; 4] {
    let at = |v: f64| ((v + HALF) / (2.0 * HALF) * COARSE as f64 - 0.5).clamp(0.0, COARSE as f64 - 1.001);
    let (u, v) = (at(x), at(z));
    let (i, j) = (u as usize, v as usize);
    let (a, b) = (u - i as f64, v - j as f64);
    let [near, far] = [j, j + 1].map(|j| [i, i + 1].map(|i| flow.0[j * COARSE + i].map(f64::from)));
    std::array::from_fn(|k| mix(mix(near[0][k], near[1][k], a), mix(far[0][k], far[1][k], a), b))
}

/// The iceberg: so heavy that it only sways a little with the swell.
pub struct Berg {
    home: V3,
    r: f64,
    pub pos: V3,
    pub v: V3,
    pub axes: M3,
    /// How far it leans towards x and z, and how fast that changes.
    lean: [f64; 2],
    rate: [f64; 2],
}

impl Berg {
    pub fn new([x, z]: [f64; 2], r: f64) -> Self {
        let home = v3(x, 0.0, z);
        Berg { home, r, pos: home, v: V3::ZERO, axes: M3::IDENTITY, lean: [0.0; 2], rate: [0.0; 2] }
    }
    pub fn step(&mut self, flow: &Flow, dt: f64) {
        let r = self.r * 0.8;
        let [e, w, s, n] = [V3::X, V3::NEG_X, V3::Z, V3::NEG_Z].map(|out| flow.height(self.pos.x + out.x * r, self.pos.z + out.z * r));
        let spring = |x: f64, to: f64, v: f64| (3.2 * (to - x) - 1.1 * v) * dt;
        let up = self.v.y + spring(self.pos.y, 0.45 * (n + s + e + w) * 0.25, self.v.y);
        self.v = V3::Y * up;
        self.pos = self.home + V3::Y * (self.pos.y + up * dt);
        for (k, slope) in [(e - w) / (2.0 * r), (s - n) / (2.0 * r)].into_iter().enumerate() {
            self.rate[k] += spring(self.lean[k], (0.35 * slope).clamp(-0.12, 0.12), self.rate[k]);
            self.lean[k] += self.rate[k] * dt;
        }
        let up = v3(-self.lean[0], 1.0, -self.lean[1]).normalize();
        let x = v3(up.y, -up.x, 0.0).normalize();
        self.axes = M3::from_cols(x, up, x.cross(up));
    }
    fn body(&mut self) -> Body<'_> {
        Body { pos: &mut self.pos, v: &mut self.v, mass: 1e3 } // it does not give way
    }
}

// ---------------------------------------------------------------- knocks

/// Something that others can push away.
struct Body<'a> {
    pos: &'a mut V3,
    v: &'a mut V3,
    mass: f64,
}

/// Two round things that overlap by `over` along the flat direction n (from a to b) push each other away and lose a
/// little speed. What has come down on top of the other slides off. Returns how fast they ran into each other.
fn part(a: Body, b: Body, n: V3, over: f64) -> f64 {
    let hit = (*a.v - *b.v).dot(n).max(0.0);
    let share = b.mass / (a.mass + b.mass);
    for (o, share) in [(a, -share), (b, 1.0 - share)] {
        *o.pos += n * ((over * 0.4).min(0.02) * share);
        *o.v += n * (hit * share * 1.25);
    }
    hit
}

/// The yacht and something round that is nearer than `room` to its keel push each other away. A knock off the middle
/// turns the yacht as well: by `turn`, and at most by `most`. Returns which way and how hard the other one is hit.
fn bump(boat: &mut Boat, other: Body, room: f64, turn: f64, most: f64) -> V3 {
    let forward = flat(boat.forward()).normalize_or_zero();
    let way = flat(*other.pos - boat.pos);
    let along = way.dot(forward).clamp(-1.4, 1.3); // the nearest spot of the keel
    let way = way - forward * along;
    let over = room - way.length();
    if over <= 0.0 {
        return V3::ZERO;
    }
    let n = way.normalize_or_zero();
    let hit = part(Body { pos: &mut boat.pos, v: &mut boat.v, mass: boat.mass }, other, n, over);
    boat.w.y += (along * n.cross(boat.forward()).y * hit * turn).clamp(-most, most);
    n * hit
}

/// Keeps floes from running into each other, the glass, the shelf, the iceberg and the yacht.
pub fn collide(boat: &mut Boat, floes: &mut [Floe], berg: &mut Berg) {
    for i in 0..floes.len() {
        let [a, others @ ..] = &mut floes[i..] else { break };
        if a.aloft {
            continue;
        }
        let r = a.r * 0.93;
        for b in others {
            let way = flat(b.pos - a.pos);
            let over = r + b.r * 0.93 - way.length();
            if over > 0.0 && !b.aloft {
                let n = way.normalize_or_zero();
                let slip = 0.4 * (b.v - a.v).dot(v3(-n.z, 0.0, n.x));
                part(a.body(), b.body(), n, over);
                a.w.y -= (slip / a.r).clamp(-1.0, 1.0) * 0.1;
                b.w.y -= (slip / b.r).clamp(-1.0, 1.0) * 0.1;
            }
        }
        let off = off_shelf(a.pos.x, a.pos.z) - r * 0.95;
        if off < 0.0 {
            let n = seaward(a.pos.x, a.pos.z);
            a.pos -= n * (off.max(-0.3) * 0.3);
            a.v -= n * (a.v.dot(n).min(0.0) * 1.25);
        }
        let way = flat(a.pos - berg.pos);
        let over = r + berg.r - way.length();
        if over > 0.0 {
            part(berg.body(), a.body(), way.normalize_or_zero(), over);
        }
        if (boat.pos.y - a.pos.y).abs() < 0.8 {
            let push = bump(boat, a.body(), r + 0.40, 0.5, 0.4);
            a.w += V3::Y.cross(push) * 0.35;
        }
    }
    // The glass comes last, so that a crowd cannot push anything through it
    for f in floes.iter_mut().filter(|f| !f.aloft) {
        for k in [0, 2] {
            let (over, s) = (f.pos[k].abs() + f.r * 0.93 + 0.03 - HALF, f.pos[k].signum());
            if over > 0.0 {
                f.pos[k] -= s * (over * 0.5).max(over - 0.06);
                if f.v[k] * s > 0.0 {
                    f.v[k] *= -0.25;
                }
            }
        }
    }
    if boat.pos.y < 1.2 {
        let room = berg.r + 0.36;
        bump(boat, berg.body(), room, 0.8, 0.6);
    }
}
