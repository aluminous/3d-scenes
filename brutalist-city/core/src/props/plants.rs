//! Bushes, hedges, ferns, grasses, flowers, creepers and palms for beds and pots.

use super::finish::LEAF_SHADE;
use super::leaves::{self, CARD, Card, Leaf};
use crate::kit::{Detail, Finish, Kit};
use crate::math::{Rng, TAU, Vec3, lerp, unit, v3};

/// A round bush, half a meter high.
pub fn bush(kit: &mut Kit, rng: &mut Rng, detail: Detail) {
    let fine = detail == Detail::Fine;
    kit.rings(&[[-0.05, 0.46], [0.28, 0.50], [0.52, 0.34], [0.62, 0.02]], if fine { 9 } else { 6 }, 0.285, LEAF_SHADE);
    let leaf = if rng.chance(0.5) { Leaf::Plane } else { Leaf::Birch };
    let (cards, scale) = if fine { (96, 1.) } else { (26, 1.9) };
    for _ in 0..cards {
        let way = leaves::any_way(rng, -0.1);
        let facing = leaves::near(rng, way, 0.45);
        let half = rng.range(0.14, 0.22) * scale;
        let right = unit(v3(0., 1., 0.01).cross(facing));
        let card = Card {
            at: leaves::square(way * 0.62 + Vec3::Y * 0.1, right, facing.cross(right), half),
            facing: [unit(way + Vec3::Y * 0.3); 4],
            open: [0.45 + 0.5 * way.y; 4],
            sway: [0.12; 4],
            ..CARD
        };
        leaves::add(kit, rng, leaf, detail, card);
    }
}

/// A clipped hedge, two meters long and a meter high.
pub fn hedge(kit: &mut Kit, rng: &mut Rng, detail: Detail) {
    let shade = Finish { open: [0.3, 0.3, 0.5, 0.5], ..LEAF_SHADE };
    kit.slab([-0.96, 0., -0.32], [0.96, 0.92, 0.32], shade);
    let fine = detail == Detail::Fine;
    let scale = if fine { 1. } else { 1.8 };
    let (top, side, end) = if fine { ([12, 4], [10, 5], [3, 4]) } else { ([6, 2], [5, 2], [2, 2]) };
    // for each face which way it looks, its middle, how far it goes from there to both edges, and how many twigs lie side by
    // side that way: spread evenly, they leave no holes
    let (x, y, z) = (v3(0.95, 0., 0.), v3(0., 0.42, 0.), v3(0., 0., 0.33));
    let faces = [
        (Vec3::Y, v3(0., 0.95, 0.), [x, z], top),
        (v3(0., 0.15, 1.), v3(0., 0.5, 0.35), [x, y], side),
        (v3(0., 0.15, -1.), v3(0., 0.5, -0.35), [x, y], side),
        (v3(1., 0.15, 0.), v3(0.98, 0.5, 0.), [z, y], end),
        (v3(-1., 0.15, 0.), v3(-0.98, 0.5, 0.), [z, y], end),
    ];
    for (way, middle, [along, across], [m, n]) in faces {
        for i in 0..m * n {
            let u = 2. * (f64::from(i % m) + rng.unit()) / f64::from(m) - 1.;
            let v = 2. * (f64::from(i / m) + rng.unit()) / f64::from(n) - 1.;
            let at = middle + along * u + across * v;
            let half = rng.range(0.13, 0.19) * scale;
            let facing = leaves::near(rng, way, 0.4);
            let right = unit(v3(0.01, 1., 0.02).cross(facing));
            let card = Card {
                at: leaves::square(at, right, facing.cross(right), half),
                facing: [unit(way + Vec3::Y * 0.3); 4],
                open: [0.5 + 0.5 * at.y; 4],
                sway: [0.; 4],
                ..CARD
            };
            leaves::add(kit, rng, Leaf::Birch, detail, card);
        }
    }
}

/// A frond or a long leaf that bends over as it goes out from the middle of the plant.
struct Blade<'a> {
    /// Which way it goes.
    angle: f64,
    /// Half its width.
    half: f64,
    /// Points along it from its foot on: how far out, how high, how open to the light, and how far it sways.
    points: &'a [[f64; 4]],
    /// How much more than its slope it turns to the sky.
    lift: f64,
}

impl Blade<'_> {
    /// Adds a card for each piece between two points. The light runs smoothly from one to the next.
    fn add(&self, kit: &mut Kit, rng: &mut Rng, leaf: Leaf, detail: Detail) {
        let (sin, cos) = self.angle.sin_cos();
        let last = self.points.len() - 1;
        let at = |[out, y, ..]: [f64; 4], side: f64| {
            v3(cos * out + sin * self.half * side, y, sin * out - cos * self.half * side)
        };
        let facing = |i: usize| {
            let (p, q) = (self.points[i.saturating_sub(1)], self.points[(i + 1).min(last)]);
            let rise = q[1] - p[1];
            unit(v3(-cos * rise, q[0] - p[0] + self.lift, -sin * rise))
        };
        let part = leaves::any_part(rng);
        for i in 0..last {
            let (p, q) = (self.points[i], self.points[i + 1]);
            let card = Card {
                at: [at(p, 1.), at(p, -1.), at(q, -1.), at(q, 1.)],
                facing: [facing(i), facing(i), facing(i + 1), facing(i + 1)],
                uv: leaves::strip(i, last),
                open: [p[2], p[2], q[2], q[2]],
                sway: [p[3], p[3], q[3], q[3]],
                size: 0.4,
            };
            leaves::add_part(kit, part, leaf, detail, card);
        }
    }
}

/// The arc of a frond a meter long: up at first and then over.
const FROND: [[f64; 4]; 5] = [
    [0., 0., 0.3, 0.],
    [0.17, 0.3, 0.6, 0.04],
    [0.42, 0.5, 0.85, 0.12],
    [0.72, 0.55, 0.95, 0.22],
    [1., 0.44, 1., 0.35],
];

pub fn fern(kit: &mut Kit, rng: &mut Rng, detail: Detail) {
    let (fronds, step) = if detail == Detail::Fine { (15, 1) } else { (6, 2) };
    for i in 0..fronds {
        let angle = f64::from(i) / f64::from(fronds) * TAU + rng.range(-0.3, 0.3);
        let l = rng.range(0.5, 0.85);
        let points: Vec<_> =
            FROND.iter().step_by(step).map(|&[out, y, open, sway]| [out * l, 0.05 + y * l, open, sway]).collect();
        Blade { angle, half: l * 0.17, points: &points, lift: 0. }.add(kit, rng, Leaf::Fern, detail);
    }
}

/// The arc of one of the long blades of a palm, a meter out and a meter up. It bends by the same angle at every point.
const ARCH: [[f64; 4]; 9] = [
    [0., 0., 0.35, 0.],
    [0.14, 0.5, 0.55, 0.04],
    [0.3, 0.74, 0.68, 0.08],
    [0.42, 0.84, 0.78, 0.11],
    [0.53, 0.88, 0.85, 0.14],
    [0.63, 0.88, 0.9, 0.17],
    [0.73, 0.85, 0.95, 0.21],
    [0.85, 0.77, 1., 0.26],
    [1., 0.57, 1., 0.32],
];

/// Long arching blades.
pub fn palm(kit: &mut Kit, rng: &mut Rng, detail: Detail) {
    let (blades, step, scale) = if detail == Detail::Fine { (30, 1, 1.) } else { (12, 2, 1.7) };
    for i in 0..blades {
        let angle = f64::from(i) * 2.4 + rng.range(-0.2, 0.2);
        let l = rng.range(0.85, 1.35);
        let up = rng.range(0.55, 1.25);
        let half = rng.range(0.04, 0.06) * scale;
        let points: Vec<_> =
            ARCH.iter().step_by(step).map(|&[out, y, open, sway]| [out * l, 0.1 + y * up, open, sway]).collect();
        Blade { angle, half, points: &points, lift: 0.15 }.add(kit, rng, Leaf::Palm, detail);
    }
}

/// A card that stands on the ground at `x`, `z`, turned by `yaw`. `tilt` is how far its top leans over, for each meter up.
fn upright([x, z]: [f64; 2], yaw: f64, half: f64, height: f64, tilt: f64) -> Card {
    let (sin, cos) = yaw.sin_cos();
    let (foot, right) = (v3(x, 0., z), v3(cos * half, 0., sin * half));
    let top = foot + v3(-sin * tilt * height, height, cos * tilt * height);
    Card {
        at: [foot - right, foot + right, top + right, top - right],
        facing: [unit(v3(-sin * tilt, 0.9, cos * tilt)); 4],
        ..CARD
    }
}

/// Tall ornamental grass.
pub fn grass(kit: &mut Kit, rng: &mut Rng, detail: Detail) {
    for i in 0..if detail == Detail::Fine { 9 } else { 4 } {
        let yaw = f64::from(i) * 1.1 + rng.range(-0.4, 0.4);
        let r = rng.unit() * 0.22;
        let (sin, cos) = (yaw * 3.).sin_cos();
        let card =
            upright([cos * r, sin * r], yaw, rng.range(0.34, 0.5), rng.range(0.75, 1.15), rng.range(-0.25, 0.25));
        leaves::add(kit, rng, Leaf::Grass, detail, Card { sway: [0., 0., 0.75, 0.75], ..card });
    }
}

pub fn flowers(kit: &mut Kit, rng: &mut Rng, detail: Detail) {
    for _ in 0..if detail == Detail::Fine { 16 } else { 6 } {
        let (sin, cos) = (rng.unit() * TAU).sin_cos();
        let r = rng.unit().sqrt() * 0.5;
        let yaw = rng.unit() * TAU / 2.;
        let card = upright([cos * r, sin * r], yaw, 0.3, rng.range(0.38, 0.58), rng.range(-0.3, 0.3));
        leaves::add(kit, rng, Leaf::Flowers, detail, Card { sway: [0., 0., 0.25, 0.25], ..card });
    }
}

/// A creeper that hangs over an edge. The edge runs along x, and it falls down on the side of +z.
pub fn creeper(kit: &mut Kit, rng: &mut Rng, detail: Detail) {
    let fine = detail == Detail::Fine;
    let curtains = if fine { 9 } else { 4 };
    for i in 0..curtains {
        let x = lerp(-0.8, 0.8, f64::from(i) / f64::from(curtains - 1)) + rng.range(-0.1, 0.1);
        let half = rng.range(0.3, 0.46);
        let drop = rng.range(0.5, 1.35);
        let z = rng.range(0.03, 0.14);
        let aside = rng.range(-0.12, 0.12);
        let (low, high) = (v3(x + aside, -drop, z + 0.03), v3(x, 0., z + 0.02));
        let right = Vec3::X * half;
        let card = Card {
            at: [low + right, low - right, high - right, high + right],
            facing: [unit(v3(rng.range(-0.2, 0.2), 0.35, 1.)); 4],
            open: [0.95, 0.95, 0.8, 0.8],
            sway: [0.25, 0.25, 0., 0.],
            size: 0.4,
            ..CARD
        };
        leaves::add(kit, rng, Leaf::Creeper, detail, card);
    }
    // the leaves along the edge
    let (cards, scale) = if fine { (22, 1.) } else { (7, 1.6) };
    for _ in 0..cards {
        let (sin, cos) = (rng.unit() * TAU).sin_cos();
        let half = rng.range(0.13, 0.22) * scale;
        let middle = v3(rng.range(-0.9, 0.9), rng.range(0.02, 0.26), rng.range(-0.16, 0.12));
        let facing = unit(v3(rng.unit() - 0.5, rng.range(0.2, 1.), rng.range(-0.3, 0.8)));
        let right = unit(v3(cos, 0.2, sin).cross(facing));
        let card = Card {
            at: leaves::square(middle, right, facing.cross(right), half),
            facing: [unit(v3(facing.x * 0.5, 1., facing.z * 0.6 + 0.2)); 4],
            open: [0.55 + middle.y * 1.6; 4],
            ..CARD
        };
        leaves::add(kit, rng, Leaf::Plane, detail, card);
    }
}
