//! A sea turtle: its model, and how it rows about, comes up for air and keeps away from trouble.

use crate::fish::Threat;
use crate::math::{M3, V3, clamp01, ease, mix, mix3, random, smooth, v3};
use crate::shape::{Model, Shape, blade, egg, limb, melt};
use crate::swim::{Bounds, Swimmer, keep_in};
use crate::terrain::noise;
use crate::things::{Joint, Kind};
use crate::world::World;

/// Front flippers, hind flippers and head: the point each turns about, and the axis.
pub const JOINTS: [Joint; 4] = [
    (v3(0.200, -0.010, 0.215), v3(1.0, 0.0, 0.25)),
    (v3(0.200, -0.010, -0.215), v3(1.0, 0.0, -0.25)),
    (v3(-0.30, -0.02, 0.0), V3::Y),
    (v3(0.300, 0.0, 0.0), V3::Z),
];

/// Middles of the horny plates of the shell, on one side.
const PLATES: [[f64; 2]; 17] = [
    [0.255, 0.0], [0.135, 0.0], [0.005, 0.0], [-0.125, 0.0], [-0.240, 0.0], [0.185, 0.135], [0.060, 0.158], [-0.075, 0.150], [-0.200, 0.115],
    [0.300, 0.10], [0.255, 0.215], [0.15, 0.262], [0.03, 0.282], [-0.09, 0.268], [-0.205, 0.222], [-0.300, 0.140], [-0.345, 0.045],
];

/// The nearest of some points to (x, z), its distance, and that of the next one.
fn nearest(points: impl IntoIterator<Item = [f64; 2]>, x: f64, z: f64) -> ([f64; 2], f64, f64) {
    let (mut at, mut one, mut two) = ([0.0; 2], 9.0, 9.0);
    for p in points {
        let d = (x - p[0]).hypot(z - p[1]);
        if d < one {
            (at, one, two) = (p, d, one);
        } else if d < two {
            two = d;
        }
    }
    (at, one, two)
}

/// One unit from beak to tail, nose towards +x.
pub async fn build(cell: f64) -> Model {
    let front = [[0.0, 0.050, -0.050, 0.030, 0.0], [0.25, 0.062, -0.052, 0.021, 0.0], [0.55, 0.052, -0.050, 0.014, 0.004], [0.85, 0.022, -0.036, 0.010, 0.0], [1.0, -0.004, -0.020, 0.007, -0.006]];
    let front = blade(v3(0.215, -0.012, 0.19), v3(0.055, -0.030, 0.585), v3(1.0, 0.0, 0.35), &front);
    let hind = [[0.0, 0.036, -0.036, 0.022, 0.0], [0.5, 0.046, -0.050, 0.014, 0.0], [0.85, 0.030, -0.045, 0.010, 0.0], [1.0, 0.006, -0.026, 0.007, 0.0]];
    let hind = blade(v3(-0.255, -0.022, 0.13), v3(-0.420, -0.030, 0.265), v3(1.0, 0.0, 0.8), &hind);
    let shell = |p: V3| {
        // A heart-shaped dome with a sharp rim
        let l = clamp01((0.335 - p.x) / 0.70);
        let wide = 0.300 * (0.86 + 0.34 * smooth(0.0, 0.35, l) - 0.62 * l * l);
        egg(v3(p.x + 0.015, p.y + 0.035, p.z * (0.30 / wide.max(0.05))), v3(0.355, if p.y > -0.035 { 0.170 } else { 0.075 }, 0.300))
    };
    let half = |p: V3| v3(p.x, p.y, p.z.abs()); // both sides are alike
    let f = |p: V3| {
        let p = half(p);
        let head = melt(egg(p - v3(0.425, 0.012, 0.0), v3(0.088, 0.060, 0.056)), limb(p, v3(0.26, -0.02, 0.0), v3(0.40, 0.004, 0.0), 0.062, 0.046), 0.03);
        let mut d = melt(shell(p) * 0.85, head, 0.014);
        if p.z > 0.08 {
            d = melt(d, front(p).min(hind(p)), 0.012);
        }
        d.min(limb(p, v3(-0.33, -0.04, 0.0), v3(-0.43, -0.045, 0.0), 0.026, 0.006))
    };
    // The number of the joint that moves it, and how much of the turn it takes part in
    let rig = |p: V3| {
        let q = half(p);
        let (joint, part) = if shell(q) < 0.004 {
            (0.0, 0.0)
        } else if front(q) < 0.006 && p.x > -0.05 {
            (if p.z > 0.0 { 1.0 } else { 2.0 }, smooth(0.20, 0.30, q.z))
        } else if p.x < -0.2 {
            (3.0, smooth(-0.24, -0.34, p.x))
        } else {
            (if p.x > 0.30 { 4.0 } else { 0.0 }, smooth(0.30, 0.38, p.x))
        };
        [joint, part, 0.0, 0.0]
    };
    let (skin, pale) = ([0.24, 0.26, 0.13], [0.72, 0.68, 0.44]);
    let (brown, amber) = ([0.23, 0.115, 0.035], [0.62, 0.36, 0.10]);
    let (cream, seam) = ([0.80, 0.72, 0.46], [0.62, 0.55, 0.30]);
    let paint = |p: V3, n: V3, _open: f64| {
        let q = half(p);
        if shell(q) < 0.006 {
            if n.y < -0.05 {
                return mix3(cream, amber, 0.25 * smooth(0.0, 0.4, noise(p.x * 9.0, p.z * 9.0)));
            }
            // Rays of amber across every plate, and pale seams between them
            let ([x, z], one, two) = nearest(PLATES, q.x, q.z);
            let ray = 0.5 + 0.5 * ((q.z - z).atan2(q.x - x) * 7.0 + 9.0 * noise(q.x * 7.0 + 4.0, q.z * 7.0)).sin();
            let c = mix3(brown, amber, clamp01(0.75 * ray * smooth(0.005, 0.05, one) + 0.1));
            return mix3(c, seam, smooth(0.018, 0.004, two - one) * 0.85);
        }
        // Dark scales with pale edges
        const K: f64 = 0.036;
        let scales = (0..9).map(|k| {
            let (i, j) = ((p.x / K).floor() + (k / 3) as f64 - 1.0, (p.z / K).floor() + (k % 3) as f64 - 1.0);
            [(i + 0.5 + 0.7 * noise(i * 0.71 + 3.3, j * 0.93)) * K, (j + 0.5 + 0.7 * noise(i * 0.57, j * 0.83 + 7.7)) * K]
        });
        let (_, one, two) = nearest(scales, p.x, p.z);
        let c = mix3(pale, skin, smooth(0.001, 0.009, two - one));
        let c = if n.y < -0.2 { mix3(c, cream, 0.75) } else { c };
        let eye = v3(q.x - 0.452, (q.y - 0.022) * 1.1, q.z - 0.046).length();
        mix3(c, [0.012; 3], smooth(0.020, 0.013, eye))
    };
    let mut m = Shape::default();
    m.field(f, [v3(-0.47, -0.16, -0.66), v3(0.55, 0.17, 0.66)], cell, 0.05, paint, rig).await;
    m.pack()
}

pub struct Turtle {
    size: f64,
    /// Its middle.
    pub pos: V3,
    fwd: V3,
    up: V3,
    body: Swimmer,
    spots: &'static [V3],
    next: usize, // of the spots
    time: f64,
    row: f64, // where the flippers are in their stroke
    effort: f64,
    nod: f64,
    air: f64,    // seconds until it needs to breathe
    breath: f64, // and since its nose came out
    fear: f64,
}

impl Turtle {
    /// spots: places that it goes to, in no particular order
    pub fn new(size: f64, spots: &'static [V3]) -> Self {
        let body = Swimmer::new(size, 0.9, spots[0], v3(-0.6, 0.0, 0.8));
        Turtle { size, pos: body.pos, fwd: body.dir, up: V3::Y, body, spots, next: 1, time: 0.0, row: 0.0, effort: 0.5, nod: 0.0, air: 16.0 + 8.0 * random(), breath: 0.0, fear: 0.0 }
    }

    /// Sends it far away.
    pub fn scare(&mut self) {
        self.fear = 1.6;
        let far = self.spots.iter().map(|p| (p.x - self.pos.x).hypot(p.z - self.pos.z) * (0.7 + 0.3 * random()));
        self.next = far.enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |(i, _)| i);
    }

    /// land(x, z) gives the height of the ground with everything that grows on it.
    pub fn live(&mut self, world: &mut World, dt: f64, threats: &[Threat], land: impl Fn(f64, f64) -> f64) {
        self.time += dt;
        self.air -= dt;
        self.fear = (self.fear - dt * 0.5).max(0.0);
        let (p, there, n) = (self.body.pos, self.spots[self.next], self.spots.len());
        if (there.x - p.x).hypot(there.z - p.z) < 0.8 {
            self.next = (self.next + 1 + (random() * (n - 1) as f64) as usize) % n;
        }
        let mut away = V3::ZERO;
        for t in threats {
            let d = p - t.at;
            let k = clamp01(1.2 - d.length() / (0.8 * t.reach));
            self.fear = self.fear.max(k);
            away += d.normalize_or_zero() * (2.2 * k);
        }
        let (rising, level, afraid) = (self.air < 0.0, world.height_at(p.x, p.z), self.fear.min(1.0));
        let way = (self.spots[self.next] - p).normalize_or_zero();
        let climb = if rising { ((level - 0.02 - p.y) * 1.4).clamp(-0.3, 0.6) } else { (way.y + away.y * 0.5).clamp(-0.5, 0.35) };
        let within = Bounds { wall: 4.35, reach: 1.1, look: 0.75, top: if rising { 1.0 } else { -0.62 } };
        let want = keep_in(&self.body, v3(way.x + away.x, climb, way.z + away.z).normalize_or_zero(), within, |x, z| land(x, z) - 0.45);
        let speed = (0.26 + 0.16 * self.row.sin().max(0.0)) * (1.0 + 1.6 * afraid) * if rising && p.y > level - 0.15 { 0.6 } else { 1.0 };
        self.body.swim(dt, want, mix(self.body.speed, speed, ease(dt, 0.35)), 0.9 / (1.0 + 0.6 * afraid), 0.7);

        let (p, dir) = (self.body.pos, self.body.dir);
        if rising && p.y > level - 0.07 {
            // Its nose is out: it breathes
            let before = self.breath;
            self.breath += dt;
            if before <= 0.5 && self.breath > 0.5 {
                world.splash(p.x, p.z, 0.22, 0.35);
                for _ in 0..9 {
                    let at = v3(p.x + 0.03 * random(), level + 0.03, p.z + 0.03 * random());
                    let v = v3(0.3 * (random() - 0.5) + dir.x * 0.3, 0.7 + 0.6 * random(), 0.3 * (random() - 0.5) + dir.z * 0.3);
                    world.spray.mist(at, v, 0.05 + 0.03 * random(), 0.5);
                }
            }
            if self.breath > 2.4 {
                self.air = 24.0 + 20.0 * random();
                self.breath = 0.0;
            }
        }
        if p.y > level - 0.02 {
            self.body.pos.y = mix(p.y, level - 0.02, ease(dt, 0.1));
        }
        self.effort = mix(self.effort, clamp01(0.45 + 0.5 * self.fear + if dir.y > 0.1 { 0.3 } else { 0.0 }), ease(dt, 0.6));
        self.row += dt * (1.6 + 3.4 * self.effort);
        let k = ease(dt, 0.25);
        self.fwd = self.fwd.lerp(dir, k).normalize_or_zero();
        self.up = self.up.lerp(self.body.back(), k).reject_from_normalized(self.fwd).normalize_or_zero();
        self.nod = mix(self.nod, if rising { 0.30 } else { 0.10 * (self.time * 0.6).sin() }, k);
        self.pos = self.body.pos - self.fwd * (0.5 * self.size);
    }

    /// Adds it to its kind.
    pub fn show(&self, kind: &mut Kind, ahead: f64) {
        let s = self.row.sin();
        let lift = 0.10 + (0.35 + 0.42 * self.effort) * if s > 0.0 { s.powf(0.8) } else { -0.85 * (-s).powf(1.2) };
        let turn = M3::from_cols(self.fwd, self.up, self.fwd.cross(self.up));
        let pos = self.pos + self.fwd * (self.body.speed * ahead);
        kind.solid(&turn, pos, V3::splat(self.size), [-lift, lift, 0.35 * (self.row * 0.5 + 1.0).sin(), self.nod], [0.0; 4]);
    }
}
