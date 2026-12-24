//! Shoes, and the shafts of boots.

use super::hold::{self, between};
use super::net::Draft;
use super::paint::{Look, Shoes, paint};
use super::solid::{Ball, Cone, Solid, meld};
use super::wrap::{Cap, Ring, Wrap, ring};
use crate::gait::skeleton::{Side, joint};
use crate::math::{Vec3, lerp, sat, smooth, v3};

/// A left shoe. Its solid is measured from its own middle line.
pub struct Shoe {
    kind: Shoes,
    /// How thick the sole is.
    sole: f64,
    toes: Ball,
    instep: Cone,
    /// The back of a shoe that is cut higher than a slipper.
    heel: Option<(Ball, Cone)>,
}

impl Shoe {
    pub fn new(kind: Shoes) -> Self {
        let sole = match kind {
            Shoes::Trainers => 0.030,
            Shoes::Flat => 0.010,
            Shoes::Leather | Shoes::Boots => 0.021,
        };
        if kind == Shoes::Flat {
            return Self {
                kind,
                sole,
                toes: Ball::new(v3(0., 0.022, 0.095), v3(0.0415, 0.027, 0.088)),
                instep: Cone::new(v3(0., 0.027, -0.048), v3(0., 0.029, 0.030), 0.033, 0.036),
                heel: None,
            };
        }
        let (high, wide) = if kind == Shoes::Boots { (0.20, 0.048) } else { (0.105, 0.041) };
        let toes = if kind == Shoes::Trainers { 0.038 } else { 0.034 };
        Self {
            kind,
            sole,
            toes: Ball::new(v3(0., 0.030, 0.095), v3(0.0425, toes, 0.090)),
            instep: Cone::new(v3(0., 0.050, -0.040), v3(0., 0.062, 0.020), 0.036, 0.036),
            heel: Some((
                Ball::new(v3(0., 0.040, -0.050), v3(0.0365, 0.042, 0.034)),
                Cone::new(v3(0., 0.07, -0.030), v3(0., high, -0.030), 0.040, wide),
            )),
        }
    }

    /// How far a point is outside the left shoe.
    fn outside(&self, p: Vec3) -> f64 {
        let p = v3(p.x - middle(p.z), p.y, p.z);
        let k = if self.kind == Shoes::Flat { 0.016 } else { 0.022 };
        let mut upper = meld(k, self.toes.distance(p), self.instep.distance(p));
        if let Some((heel, shaft)) = &self.heel {
            upper = meld(k, meld(k, upper, heel.distance(p)), shaft.distance(p));
        }
        // it is narrower than the solids it is made of
        let upper = upper + p.x * p.x * 1.5;

        let edge = if self.kind == Shoes::Trainers { 0.0035 } else { 0.0015 };
        let ends = (p.z - 0.188).max(-0.088 - p.z);
        let sole = (p.x.abs() - half_width(p.z) - edge).max(ends).max(p.y - self.sole);
        let arch = match self.kind {
            Shoes::Leather | Shoes::Boots => 0.010 * smooth(-0.045, -0.030, p.z) * smooth(0.055, 0.02, p.z),
            Shoes::Trainers | Shoes::Flat => 0.,
        };
        upper.min(sole).max(arch - p.y)
    }

    pub fn draw(&self, draft: &mut Draft, side: Side) {
        let lengths: &[f64] = draft.detail.pick([
            &[-0.086, -0.078, -0.060, -0.040, -0.018, 0.006, 0.032, 0.060, 0.088, 0.115, 0.140, 0.160, 0.174, 0.182],
            &[-0.085, -0.05, 0., 0.05, 0.10, 0.15, 0.180],
            &[-0.084, 0., 0.10, 0.18],
        ]);
        let above = match self.kind {
            Shoes::Flat => 0.001,
            Shoes::Trainers => 0.002,
            Shoes::Leather | Shoes::Boots => 0.006,
        };
        let rings: Vec<Ring> =
            lengths.iter().map(|&z| ring(side.place(v3(middle(z), self.sole * 0.55 + above, z)), 0.085)).collect();
        let around = draft.detail.pick([14, 9, 6]);
        Wrap { z: Vec3::Y, cap: Cap::Both, ..Wrap::new(around, paint(Look::Shoes(self.kind)), &hold::foot) }.draw(
            draft,
            &|p| self.outside(side.place(p)),
            &rings,
        );
        if self.kind == Shoes::Boots {
            self.draw_shaft(draft, side);
        }
    }

    fn draw_shaft(&self, draft: &mut Draft, side: Side) {
        let shape = Cone::new(v3(0., 0.08, -0.026), v3(0., 0.34, -0.010), 0.050, 0.070);
        // it follows the leg
        let middle = |y: f64| lerp(joint::ANKLE.x, joint::KNEE.x, sat((y - 0.07) / 0.43));
        let shaft = |p: Vec3| shape.distance(v3(p.x.abs() - middle(p.y), p.y, p.z));
        let level = |&y: &f64| {
            let x = lerp(joint::ANKLE.x, joint::KNEE.x, (y - 0.07) / 0.43);
            ring(side.place(v3(x, y, lerp(-0.026, -0.012, y / 0.34))), 0.09)
        };
        let heights: &[f64] = draft.detail.pick([&[0.08, 0.12, 0.17, 0.23, 0.28, 0.30], &[0.09, 0.30], &[0.06, 0.30]]);
        let rings: Vec<Ring> = heights.iter().map(level).collect();
        let limbs = side.limbs();
        let hold = |p: Vec3| between(limbs.foot, limbs.shin, smooth(0.08, 0.15, p.y));
        let around = draft.detail.pick([13, 9, 6]);
        Wrap { x: side.place(Vec3::X), ..Wrap::new(around, paint(Look::Shoes(self.kind)), &hold) }
            .draw(draft, &shaft, &rings);
    }
}

/// How far to the side the middle of the left shoe is.
fn middle(z: f64) -> f64 {
    joint::ANKLE.x + 0.006 + 0.006 * sat(z / 0.15)
}

/// How far the sole reaches from there.
fn half_width(z: f64) -> f64 {
    let toes = ((z - 0.108) / 0.082).max(0.);
    let heel = ((-0.055 - z) / 0.036).max(0.);
    let round = (1. - toes * toes).max(0.02).sqrt() * (1. - heel * heel).max(0.1).sqrt();
    lerp(0.0335, 0.0445, smooth(-0.06, 0.09, z)) * round
}
