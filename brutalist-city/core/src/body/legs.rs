//! Hips and legs, in trousers or bare, and skirts.

use super::build;
use super::hold;
use super::net::Draft;
use super::paint::{Legs, Look, Paint, Shoes, Skin, Top};
use super::solid::{Ball, Cone, Girth, Lathe, Solid, bell, bumps, girth, melt, mirror, wave};
use super::who::{Cut, Who};
use super::wrap::{Cap, Ring, Wrap, ring};
use crate::gait::skeleton::{Side, joint};
use crate::math::{Vec3, lerp, sat, smooth, v3};

/// Hips and legs as a solid.
pub struct Lower {
    /// What is worn above, and the height of its lower edge.
    top: Top,
    hem: f64,
    /// The height of the lower edge of what hangs over the legs, the top or a skirt.
    rim: f64,
    skirt: bool,
    boots: bool,
    hips: Lathe,
    thigh: Cone,
    shin: Cone,
    wear: Wear,
}

enum Wear {
    Bare { calf: Ball, foot: Cone },
    Trousers(Legs),
}

impl Lower {
    pub fn new(who: &Who) -> Self {
        let hem = Cut::of(who).hem;
        // how far the cloth is from the hips, and how wide the legs are at the knee and at the ankle
        let (thick, knee, ankle) = match who.trousers {
            Some(Legs::Pressed) => (0.012, 0.068, 0.061),
            Some(Legs::Jeans) => (0.008, 0.060, 0.050),
            Some(_) => (0.014, 0.084, 0.100),
            None => (0., 0.053, 0.034),
        };
        let mut hips = build::trunk(who, |_| thick);
        hips.retain(|row| row.y < 1.10);
        let (thigh, shin, wear) = match who.trousers {
            Some(kind) => {
                let radius = if who.woman { 0.092 } else { 0.088 } * who.girth + thick;
                let thigh = Cone::new(v3(joint::HIP.x + 0.002, 0.90, -0.004), joint::KNEE, radius, knee);
                let shin = Cone::new(joint::KNEE, v3(joint::ANKLE.x, 0.05, -0.012), knee, ankle);
                (thigh, shin, Wear::Trousers(kind))
            }
            None => {
                let thigh = Cone::new(v3(joint::HIP.x, 0.90, 0.), joint::KNEE, 0.088 * who.girth, knee);
                let shin = Cone::new(joint::KNEE, v3(joint::ANKLE.x, 0.10, -0.018), 0.050, ankle);
                let calf = Ball::new(v3(0.099, 0.345, -0.016), v3(0.052, 0.115, 0.054));
                let (heel, toes) = (v3(joint::ANKLE.x, 0.068, -0.020), v3(joint::ANKLE.x + 0.005, 0.036, 0.070));
                (thigh, shin, Wear::Bare { calf, foot: Cone::new(heel, toes, 0.0335, 0.0270) })
            }
        };
        Self {
            top: who.top,
            hem,
            rim: if who.skirt { 0.52 } else { hem },
            skirt: who.skirt,
            boots: who.shoes == Shoes::Boots,
            hips: Lathe::new(&hips, 2.3),
            thigh,
            shin,
            wear,
        }
    }

    /// Folds of trousers: where they break over the shoe, behind the knee, across the lap, and the crease down the
    /// front. `q`: a point on the left.
    fn folds(&self, p: Vec3, kind: Legs) -> f64 {
        let y = p.y;
        // measured from the middle of the leg
        let x = p.x.abs() - lerp(joint::ANKLE.x, joint::KNEE.x, sat((y - 0.07) / 0.43));
        let front = smooth(-0.01, 0.05, p.z);
        let shoe = wave(0.0055 * smooth(0.20, 0.085, y) * (0.35 + 0.65 * front), || y * 128. + x * 26.);
        let knee = wave(0.0022 * bell((y - 0.495) / 0.055) * (1.1 - front), || y * 92. - 1.);
        let lap = wave(0.0022 * bell((y - 0.845) / 0.06) * front, || y * 85. + x.abs() * 95.);
        let own = match kind {
            Legs::Pressed => 0.0050 * bell(x / 0.010) * smooth(0.90, 0.75, y),
            Legs::Loose => wave(0.0060 * smooth(0.75, 0.2, y), || p.z.atan2(x) * 5. + 1.),
            _ => 0.,
        };
        shoe + knee + lap + 0.0028 * bumps(v3(p.x, y * 0.7, p.z)) + own
    }

    /// How far a leg stays inside of what covers it: the top, boots or a skirt.
    fn tucked(&self, y: f64) -> f64 {
        match self.wear {
            Wear::Bare { .. } => 0.040 * smooth(self.rim + 0.04, 0.80, y),
            Wear::Trousers(_) => {
                let boot = if self.boots { 0.014 * smooth(0.33, 0.30, y) } else { 0. };
                0.020 * smooth(self.hem + 0.004, self.hem + 0.045, y) + boot
            }
        }
    }

    /// The part of the trousers that joins the legs.
    pub fn draw_seat(&self, draft: &mut Draft, shade: &dyn Solid) {
        let Wear::Trousers(kind) = self.wear else { return };
        let level = |y: f64| ring(v3(0., y, -0.006), 0.3);
        let rings: Vec<Ring> =
            draft.detail.some(&[1.035, 1.0, 0.96, 0.92, 0.88, 0.85]).into_iter().map(level).collect();
        Wrap {
            shade: Some(shade),
            cap: if draft.detail.is_fine() { Cap::Last } else { Cap::None },
            ..Wrap::new(draft.detail.pick([24, 14, 8]), self.paint(Look::Legs(kind)), &hold::leg)
        }
        .draw(draft, self, &rings);
    }

    pub fn draw_skirt(&self, draft: &mut Draft, shade: &dyn Solid) {
        if !self.skirt {
            return;
        }
        let shape = Lathe::new(&SKIRT, 2.1);
        let pleated = |p: Vec3| {
            let pleats = 0.0075 * (p.z.atan2(p.x) * 13. + p.y * 2.).sin() * smooth(0.86, 0.6, p.y);
            shape.distance(p) - pleats + 0.016 * smooth(self.hem - 0.002, self.hem + 0.03, p.y)
        };
        let level = |y: f64| ring(v3(0., y, 0.), 0.4);
        let mut rings = Vec::new();
        if draft.detail.is_fine() {
            rings.push(level(0.535).inset(0.008));
        }
        let heights = [0.52, 0.56, 0.62, 0.68, 0.74, 0.80, 0.86, 0.92, 0.97, 1.02, 1.06];
        rings.extend(draft.detail.some(&heights).into_iter().map(level));
        let around = draft.detail.pick([34, 18, 9]);
        Wrap { shade: Some(shade), ..Wrap::new(around, self.paint(Look::Legs(Legs::Skirt)), &hold::skirt) }
            .draw(draft, &pleated, &rings);
    }

    pub fn draw_leg(&self, draft: &mut Draft, side: Side, shade: &dyn Solid) {
        let at = |y: f64| ring(side.place(leg_line(y)), 0.17);
        let mut rings: Vec<Ring> = self.leg_heights(draft).into_iter().map(at).collect();
        let around = draft.detail.pick([15, 10, 6]);
        let wrap = match self.wear {
            Wear::Bare { .. } => Wrap::new(around, self.paint(Look::Skin(Skin::Limb)), &hold::bare_leg),
            Wear::Trousers(kind) => {
                if draft.detail.is_fine() {
                    let low = self.ankle(kind);
                    let inside = |up: f64| ring(side.place(leg_line(low)) + v3(0., up, 0.), 0.17);
                    rings.extend([inside(0.001).inset(0.005), inside(0.014).inset(0.012)]);
                }
                Wrap::new(around, self.paint(Look::Legs(kind)), &hold::leg)
            }
        };
        Wrap { shade: Some(shade), half: true, x: side.place(Vec3::X), ..wrap }.draw(draft, self, &rings);
    }

    /// The heights of the rings round a leg.
    fn leg_heights(&self, draft: &Draft) -> Vec<f64> {
        const BARE: [f64; 16] =
            [0.80, 0.70, 0.60, 0.55, 0.50, 0.45, 0.39, 0.33, 0.26, 0.19, 0.14, 0.11, 0.09, 0.07, 0.05, 0.035];
        const TROUSERS: [f64; 19] = [
            0.90, 0.85, 0.80, 0.74, 0.68, 0.62, 0.57, 0.53, 0.495, 0.46, 0.42, 0.36, 0.30, 0.245, 0.205, 0.175, 0.145,
            0.115, 0.085,
        ];
        match self.wear {
            Wear::Bare { .. } => {
                // there is little to see of them inside a skirt
                let seen = draft.detail.some(&BARE).into_iter().filter(|&y| y < self.rim + 0.02);
                [0.80, self.rim + 0.04].into_iter().chain(seen).collect()
            }
            Wear::Trousers(kind) => {
                let low = self.ankle(kind);
                let heights: Vec<f64> = TROUSERS.into_iter().chain([low]).filter(|&y| y >= low).collect();
                draft.detail.some(&heights)
            }
        }
    }

    /// The height of the lower edge of trousers.
    fn ankle(&self, kind: Legs) -> f64 {
        match kind {
            _ if self.boots => 0.24,
            Legs::Loose => 0.034,
            _ => 0.046,
        }
    }

    /// The painter has to know which top is worn above.
    fn paint(&self, look: Look) -> Paint {
        Paint { look, tag: self.top as u8 }
    }
}

impl Solid for Lower {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        /// More than any fold stands out.
        const DEEPEST: f64 = 0.02;
        let q = mirror(p);
        let tucked = self.tucked(p.y);
        let hips = |far| self.hips.at(q, far);
        let leg = |k, far| melt(k, far, |far| self.shin.at(q, far), |far| self.thigh.at(q, far));
        let wide = far + DEEPEST - tucked;
        let smooth = tucked
            + match &self.wear {
                Wear::Trousers(_) => melt(0.05, wide, |far| leg(0.05, far), hips),
                Wear::Bare { calf, foot } => {
                    let leg = |far| melt(0.03, far, |far| leg(0.03, far), |far| calf.at(q, far));
                    let leg = |far| melt(0.03, far, leg, |far| foot.at(q, far));
                    melt(0.05, wide, leg, hips)
                }
            };
        match self.wear {
            Wear::Trousers(kind) if smooth < far + DEEPEST => smooth - self.folds(p, kind),
            _ => smooth,
        }
    }
}

/// A knee-length skirt, from its hem up.
const SKIRT: [Girth; 7] = [
    girth(0.48, 0.199, 0.180, 0.186, 0.),
    girth(0.52, 0.196, 0.172, 0.178, 0.),
    girth(0.66, 0.190, 0.158, 0.166, 0.),
    girth(0.80, 0.184, 0.134, 0.150, -0.004),
    girth(0.92, 0.182, 0.114, 0.134, -0.004),
    girth(1.03, 0.146, 0.100, 0.100, 0.),
    girth(1.08, 0.136, 0.096, 0.092, 0.),
];

/// Where the middle of the left leg is at this height.
fn leg_line(y: f64) -> Vec3 {
    let x = if y > joint::KNEE.y {
        lerp(joint::KNEE.x, joint::HIP.x, sat((y - joint::KNEE.y) / 0.43))
    } else {
        lerp(joint::ANKLE.x, joint::KNEE.x, sat((y - 0.07) / 0.43))
    };
    let z =
        if y > 0.5 { lerp(0.010, -0.002, sat((y - 0.5) / 0.4)) } else { lerp(-0.016, 0.010, sat((y - 0.07) / 0.43)) };
    v3(x, y, z)
}
