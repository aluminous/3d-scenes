//! Heads. The eyes, brows and lips are painted by the shader at the places given here.

use super::hold;
use super::net::Draft;
use super::paint::{Hard, Look, Paint, Skin, paint};
use super::sheet::{Bead, rod};
use super::solid::{Ball, Cone, Girth, Lathe, Solid, cut, girth, meld, melt, mirror};
use super::who::{Hair, Who};
use super::wrap::{Cap, Ring, Wrap, ring};
use crate::gait::skeleton::{Bone, Side};
use crate::math::{PI, TAU, Vec3, lerp, sat, smooth, v3};

/// The left eye.
const EYE: Vec3 = v3(0.0318, 1.6440, 0.0790);
/// Where the left ear is set on.
const EAR: Vec3 = v3(0.0735, 1.6330, -0.0120);

/// From the chin to the temples.
const SKULL: [Girth; 14] = [
    girth(1.515, 0.006, 0.010, 0.010, 0.046),
    girth(1.528, 0.016, 0.022, 0.022, 0.048),
    girth(1.536, 0.0275, 0.027, 0.034, 0.049),
    girth(1.548, 0.0385, 0.033, 0.048, 0.048),
    girth(1.560, 0.0465, 0.042, 0.060, 0.038),
    girth(1.575, 0.0530, 0.054, 0.078, 0.026),
    girth(1.590, 0.0575, 0.064, 0.092, 0.016),
    girth(1.605, 0.0615, 0.072, 0.098, 0.008),
    girth(1.622, 0.0655, 0.077, 0.100, 0.002),
    girth(1.640, 0.0700, 0.080, 0.101, -0.001),
    girth(1.660, 0.0740, 0.084, 0.102, -0.003),
    girth(1.680, 0.0757, 0.087, 0.101, -0.004),
    girth(1.700, 0.0738, 0.085, 0.096, -0.006),
    girth(1.720, 0.0675, 0.077, 0.086, -0.008),
];

/// A head without hair and ears, as a solid.
pub struct Head {
    low: Lathe,
    crown: Ball,
    chin: Ball,
    cheek: Ball,
    brow: Cone,
    /// The hollow that the eye lies in.
    socket: Ball,
    eye: Ball,
    bridge: Cone,
    tip: Cone,
    /// Beside the tip of the nose.
    wing: Ball,
    upper_lip: Cone,
    lower_lip: Cone,
}

impl Head {
    pub fn new(who: &Who) -> Self {
        let pick = |woman: f64, man: f64| if who.woman { woman } else { man };
        Self {
            low: Lathe::new(&SKULL.map(|row| skull(who, row)), 2.2),
            crown: Ball::new(v3(0., 1.680, -0.0110), v3(pick(0.0732, 0.0757), 0.0825, pick(0.0920, 0.0940))),
            chin: Ball::new(v3(0., 1.5470, 0.0660), v3(pick(0.0140, 0.0185), 0.0120, 0.0155)),
            cheek: Ball::new(v3(0.0435, 1.6210, 0.0400), v3(0.0150, 0.0125, 0.0185)),
            brow: Cone::new(
                v3(0.008, 1.6605, 0.0725),
                v3(0.040, 1.6620, 0.0600),
                pick(0.0075, 0.0098),
                pick(0.0060, 0.0078),
            ),
            socket: Ball::new(v3(0.0335, 1.6460, 0.0985), v3(0.0180, 0.0108, 0.0165)),
            eye: Ball::new(EYE - v3(0., 0., 0.0110), v3(0.0128, 0.0118, 0.0125)),
            bridge: Cone::new(
                v3(0., 1.6490, 0.0790),
                v3(0., 1.6130, pick(0.0935, 0.0950)),
                0.0055,
                pick(0.0076, 0.0086),
            ),
            tip: Cone::new(v3(0., 1.6100, 0.0930), v3(0., 1.6050, 0.0840), 0.0050, 0.0050),
            wing: Ball::new(v3(pick(0.0088, 0.0098), 1.6105, 0.0835), v3(0.0066, 0.0060, 0.0085)),
            upper_lip: Cone::new(v3(0.0035, 1.5842, 0.0805), v3(0.0165, 1.5800, 0.0725), pick(0.0056, 0.0048), 0.0030),
            lower_lip: Cone::new(v3(0., 1.5742, 0.0800), v3(0.0125, 1.5775, 0.0730), pick(0.0064, 0.0056), 0.0034),
        }
    }

    /// The head without its face.
    fn bald(&self, p: Vec3, far: f64) -> f64 {
        let up = smooth(1.660, 1.690, p.y);
        if up <= 0. {
            self.low.at(p, far)
        } else if up >= 1. {
            self.crown.at(p, far)
        } else {
            lerp(self.low.distance(p), self.crown.distance(p), up)
        }
    }

    /// Adds the face. `d`: how far the point is outside of the head without it. `is_near`: whether a part has to be asked.
    fn with_face(&self, p: Vec3, mut d: f64, is_near: impl Fn(&Zone, Vec3, f64) -> bool) -> f64 {
        let q = mirror(p);
        if is_near(&CHEEK, q, d) {
            d = meld(0.022, d, self.cheek.distance(q));
        }
        if is_near(&CHIN, q, d) {
            d = meld(0.022, d, self.chin.distance(q));
        }
        if is_near(&EYES, q, d) {
            d = meld(0.012, d, self.brow.distance(q));
            d = cut(0.012, d, |far| self.socket.at(q, far));
            d = meld(0.0035, d, self.eye.distance(q));
        }
        if is_near(&NOSE, q, d) {
            d = meld(0.010, d, meld(0.006, self.bridge.distance(q), self.tip.distance(q)));
            d = meld(0.010, d, self.wing.distance(q));
        }
        if is_near(&MOUTH, q, d) {
            d = meld(0.0045, d, self.upper_lip.distance(q));
            d = meld(0.0045, d, self.lower_lip.distance(q));
        }
        d
    }
}

impl Solid for Head {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        /// More than the nose sticks out.
        const HIGHEST: f64 = 0.04;
        let d = self.bald(p, far + HIGHEST);
        if d < far + HIGHEST { self.with_face(p, d, Zone::is_near) } else { far }
    }
}

/// Where a part of the face makes any difference, on the left side. Elsewhere it need not be asked, which saves time.
/// If a part is moved or made bigger, its zone has to follow; the test at the end tells.
struct Zone {
    middle: Vec3,
    /// How far it reaches along the skin.
    reach: f64,
}

const CHEEK: Zone = Zone { middle: v3(0.0435, 1.6210, 0.0400), reach: 0.042 };
const CHIN: Zone = Zone { middle: v3(0., 1.5470, 0.0660), reach: 0.043 };
const EYES: Zone = Zone { middle: v3(0.029, 1.6530, 0.0780), reach: 0.042 };
const NOSE: Zone = Zone { middle: v3(0.004, 1.6270, 0.0870), reach: 0.039 };
const MOUTH: Zone = Zone { middle: v3(0.007, 1.5790, 0.0770), reach: 0.019 };

impl Zone {
    /// `d`: how far the point is outside of the rest of the head. Off the skin, a zone reaches farther.
    fn is_near(&self, q: Vec3, d: f64) -> bool {
        let reach = self.reach + 1.4 * d.abs();
        q.distance_squared(self.middle) < reach * reach
    }
}

/// The girth of somebody's skull: women have a smaller jaw, and old people a broader one.
fn skull(who: &Who, row: Girth) -> Girth {
    let Girth { y, side, front, back, middle } = row;
    let jaw = smooth(1.63, 1.55, y);
    if who.woman {
        let brow = smooth(1.64, 1.66, y) * smooth(1.70, 1.67, y);
        let front = front - 0.0030 * jaw - 0.0015 * brow;
        girth(y, side * (0.965 - 0.11 * jaw), front, back * 0.975, middle)
    } else if who.old {
        girth(y, side * (1. + 0.02 * jaw), front, back, middle)
    } else {
        row
    }
}

/// The head and the neck beneath it.
pub struct Skull {
    pub head: Head,
    neck: Cone,
    /// The muscle from behind the ear to the collarbone.
    muscle: Cone,
}

impl Skull {
    pub fn new(who: &Who) -> Self {
        let (low, high) = if who.woman { (0.049, 0.046) } else { (0.058, 0.055) };
        Self {
            head: Head::new(who),
            neck: Cone::new(v3(0., 1.42, -0.028), v3(0., 1.585, -0.012), low, high),
            muscle: Cone::new(v3(0.030, 1.565, -0.030), v3(0.018, 1.445, 0.018), 0.018, 0.013),
        }
    }

    /// The face and the scalp. The rays lie closer together in front.
    pub fn draw_face(&self, draft: &mut Draft, who: &Who, shade: &dyn Solid) {
        let lifts: &[f64] = draft.detail.pick([
            &[
                -1.08, -0.92, -0.78, -0.66, -0.55, -0.46, -0.385, -0.325, -0.265, -0.21, -0.155, -0.10, -0.045, 0.01,
                0.065, 0.13, 0.20, 0.29, 0.40, 0.53, 0.68, 0.85, 1.04, 1.25, 1.45,
            ],
            &[-1.0, -0.72, -0.48, -0.33, -0.20, -0.07, 0.05, 0.20, 0.42, 0.72, 1.08, 1.42],
            &[-0.95, -0.45, -0.1, 0.3, 0.8, 1.35],
        ]);
        let rings: Vec<Ring> = lifts.iter().map(|&lift| ring(v3(0., 1.640, 0.002), 0.15).lift(lift)).collect();
        let skin = match who {
            Who { beard: true, .. } => Skin::Beard,
            Who { woman: true, .. } => Skin::Woman,
            _ => Skin::Man,
        };
        // the painter leaves the scalp alone beneath a cap; else it has the color of the hair, or shows through it
        let tag = match who.hair {
            Hair::Cap => 1,
            Hair::Thin => 3,
            _ => 2,
        };
        let around = draft.detail.pick([38, 20, 10]);
        Wrap {
            shade: Some(shade),
            spread: |t| t * TAU - 0.70 * (t * TAU).sin() + PI / 2.,
            cap: Cap::Last,
            ..Wrap::new(around, Paint { look: Look::Skin(skin), tag }, &|_| hold::on(Bone::Head))
        }
        .draw(draft, self, &rings);
    }
}

impl Solid for Skull {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        if p.y > 1.66 {
            // the neck ends below this height
            return self.head.at(p, far);
        }
        let q = mirror(p);
        let neck = |far| melt(0.02, far, |far| self.neck.at(q, far), |far| self.muscle.at(q, far));
        melt(0.016, far, neck, |far| self.head.at(p, far))
    }
}

/// An ear, tilted back and standing a little away from the head.
pub fn draw_ear(draft: &mut Draft, side: Side) {
    let shell = Ball::new(Vec3::ZERO, v3(0.0085, 0.0315, 0.0185));
    let lobe = Ball::new(v3(0.001, -0.0230, 0.0050), v3(0.0068, 0.0110, 0.0095));
    let bowl = Ball::new(v3(0.0110, 0.0030, 0.0010), v3(0.0085, 0.0215, 0.0110));
    let ((away_sin, away_cos), (back_sin, back_cos)) = (0.42_f64.sin_cos(), 0.20_f64.sin_cos());
    let ear = |p: Vec3| {
        let p = mirror(p) - EAR;
        let (x, z) = (p.x * away_cos + p.z * away_sin, p.z * away_cos - p.x * away_sin);
        let p = v3(x, p.y * back_cos - z * back_sin, z * back_cos + p.y * back_sin);
        let shell = |far| melt(0.006, far, |far| shell.at(p, far), |far| lobe.at(p, far));
        cut(0.004, shell(f64::INFINITY), |far| bowl.at(p, far))
    };
    let level = |&h: &f64| {
        let lobe = if h < -0.018 { v3(0.001, 0., 0.003) } else { Vec3::ZERO };
        ring(side.place(EAR + v3(0.001, h * 0.98, -h * 0.20) + lobe), 0.03)
    };
    let heights: &[f64] = if draft.detail.is_fine() {
        &[-0.034, -0.030, -0.020, -0.008, 0.004, 0.016, 0.026, 0.032]
    } else {
        &[-0.030, -0.012, 0.012, 0.031]
    };
    let rings: Vec<Ring> = heights.iter().map(level).collect();
    let around = if draft.detail.is_fine() { 12 } else { 7 };
    Wrap { cap: Cap::Both, ..Wrap::new(around, paint(Look::Skin(Skin::Ear)), &|_| hold::on(Bone::Head)) }
        .draw(draft, &ear, &rings);
}

pub fn draw_glasses(draft: &mut Draft) {
    let glasses = paint(Look::Hard(Hard::Glasses));
    let head = |_| hold::on(Bone::Head);
    for side in Side::BOTH {
        let rim: Vec<Bead> = (0..=12).map(|i| (side.place(rim(f64::from(i) / 12. * TAU)), 0.0015)).collect();
        rod(draft, &rim, 4, glasses, &head, &[]);
        let arm = [
            (v3(0.0520, 1.648, 0.0880), 0.0014),
            (v3(0.0765, 1.652, 0.040), 0.0014),
            (v3(0.079, 1.648, -0.012), 0.0013),
        ];
        rod(draft, &arm.map(|(at, radius)| (side.place(at), radius)), 3, glasses, &head, &[]);
        if side == Side::Left {
            let bridge = [v3(-0.0115, 1.6465, 0.0985), v3(0., 1.6495, 0.1000), v3(0.0115, 1.6465, 0.0985)];
            rod(draft, &bridge.map(|at| (at, 0.0014)), 3, glasses, &head, &[]);
        }
    }
}

/// The rim of the left glass, which has soft corners and is bent round the face.
fn rim(angle: f64) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    let soft = |v: f64| v.signum() * v.abs().powf(0.8);
    let back = 0.012 * sat((EYE.x + 0.0205 * cos - 0.02) / 0.05);
    v3(EYE.x + 0.0205 * soft(cos), EYE.y - 0.001 + 0.0155 * soft(sin), 0.0965 - back)
}

#[cfg(test)]
mod tests {
    use super::super::who::WHO;
    use super::*;

    /// All parts of the face are asked where they matter.
    #[test]
    fn nothing_is_left_out() {
        const FAR: f64 = 0.018;
        let [man, woman, old_man] = [WHO[0], WHO[1], WHO[6]];
        for head in [man, woman, old_man].iter().map(Head::new) {
            for i in 0..150_000 {
                // spread evenly in a box round the left half of the face
                let [x, y, z] = [0.8191725134, 0.6710436067, 0.5497004779].map(|step| (f64::from(i) * step).fract());
                let p = v3(0.13 * x, 1.46 + 0.28 * y, -0.05 + 0.25 * z);
                let everything = head.with_face(p, head.bald(p, f64::INFINITY), |_, _, _| true);
                let (d, near) = (head.distance(p), head.at(p, FAR));
                assert!((d - everything).abs() < 1e-9, "{p}: {d}, {everything}");
                assert!(if everything < FAR { near == d } else { near >= FAR }, "{p}: {near}, {everything}");
            }
        }
    }
}
