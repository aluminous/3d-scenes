//! Hair, and caps. Hair is a second surface over the scalp whose thickness runs out at the hairline.

use super::head::Head;
use super::hold::{self, Hold, between, on};
use super::net::Draft;
use super::paint::{Extra, Look, Paint, Strands, paint};
use super::sheet::rod;
use super::solid::{Ball, Girth, Lathe, Solid, bell, bumps, girth, meld};
use super::who::{Hair, Who};
use super::wrap::{Cap, Ring, Wrap, ring};
use crate::gait::skeleton::Bone;
use crate::math::{PI, TAU, Vec3, lerp, sat, smooth, v3};

/// Somebody's hair.
pub struct Hairdo<'a> {
    who: &'a Who,
    head: &'a Head,
    paint: Paint,
}

impl<'a> Hairdo<'a> {
    pub fn new(who: &'a Who, head: &'a Head) -> Self {
        let strands = match who.hair {
            _ if who.old => Strands::Gray,
            Hair::Thin => Strands::Gray,
            Hair::Afro | Hair::Curl => Strands::Curly,
            _ => Strands::Smooth,
        };
        Self { who, head, paint: paint(Look::Hair(strands)) }
    }

    pub fn draw(&self, draft: &mut Draft, shade: &dyn Solid) {
        self.draw_scalp(draft, shade);
        match self.who.hair {
            Hair::Bob | Hair::Long => self.draw_falling(draft, shade),
            Hair::Tail => self.draw_tail(draft),
            Hair::Bun => self.draw_bun(draft),
            Hair::Cap => draw_cap(draft, shade),
            _ => {}
        }
    }

    /// How thick the hair is, as a rule.
    fn thickness(&self) -> f64 {
        match self.who.hair {
            Hair::Crop => 0.0045,
            Hair::Side => 0.013,
            Hair::Short => 0.011,
            Hair::Curl => 0.024,
            Hair::Afro => 0.050,
            Hair::Bob => 0.017,
            Hair::Long => 0.015,
            Hair::Tail | Hair::Bun => 0.010,
            Hair::Thin | Hair::Cap => 0.004,
        }
    }

    /// How far a point is above the hairline: 0 on it, and 1 where the hair is as thick as it gets.
    fn above_hairline(&self, p: Vec3) -> f64 {
        let (thin, woman) = (self.who.hair == Hair::Thin, self.who.woman);
        // from the forehead by the temples and over the ears to the neck
        let round = p.x.abs().atan2(p.z);
        let forehead = if thin {
            1.712
        } else if woman {
            1.701
        } else {
            1.706
        };
        let ear = if woman || self.who.hair == Hair::Bob { 1.60 } else { 1.628 };
        let neck = if thin { 1.60 } else { 1.565 };
        let y = lerp(forehead, 1.655, smooth(0.55, 1.05, round));
        let y = lerp(y, ear, smooth(1.05, 1.40, round));
        let y = lerp(y, neck, smooth(1.75, 2.3, round));
        (p.y - y) / 0.016
    }

    /// How far the hair stands out from the scalp.
    fn lift(&self, p: Vec3) -> f64 {
        let up = smooth(1.68, 1.75, p.y);
        let bumpy = || bumps(p * v3(1.6, 1.2, 1.6));
        // a groove in the hair
        let parting = |x: f64, wide: f64| bell((p.x - x) / wide);
        let style = match self.who.hair {
            Hair::Side => {
                let swept = 0.010 * smooth(-0.055, 0.03, p.x) * up * smooth(-0.09, 0.06, p.z);
                swept - 0.007 * parting(-0.036, 0.007) * up
            }
            Hair::Short => 0.004 * bumpy() + 0.004 * up,
            Hair::Curl | Hair::Afro => {
                let deep = if self.who.hair == Hair::Afro { 0.006 } else { 0.0065 };
                let curls = (p.x * 190.).sin() * (p.y * 180. + 1.).sin() * (p.z * 185. + 2.).sin();
                deep * curls + 0.006 * bumpy()
            }
            Hair::Bob | Hair::Long | Hair::Tail | Hair::Bun => {
                let strands = 0.0022 * (p.x.atan2(p.z) * 26. + p.y * 20.).sin();
                let loose = matches!(self.who.hair, Hair::Bob | Hair::Long);
                let groove = if loose { 0.006 * parting(0., 0.006) * smooth(1.69, 1.74, p.y) } else { 0. };
                strands + 0.004 * up - groove
            }
            Hair::Crop | Hair::Thin | Hair::Cap => 0.,
        };
        self.thickness() * (0.55 + 0.65 * up) + style
    }

    fn draw_scalp(&self, draft: &mut Draft, shade: &dyn Solid) {
        let hair = |p: Vec3| {
            let k = self.above_hairline(p);
            let lift = if k > 0. { self.lift(p) * smooth(0., 1., k) } else { 0. };
            // below the hairline it goes into the skin
            self.head.distance(p) - lift + 0.006 * smooth(0.35, -0.6, k)
        };
        let lifts: &[f64] = draft.detail.pick([
            &[
                -0.78, -0.64, -0.5, -0.37, -0.25, -0.14, -0.03, 0.08, 0.19, 0.30, 0.41, 0.53, 0.66, 0.80, 0.95, 1.1,
                1.25, 1.42,
            ],
            &[-0.7, -0.42, -0.18, 0.05, 0.25, 0.45, 0.7, 1.0, 1.35],
            &[-0.6, -0.1, 0.35, 0.8, 1.3],
        ]);
        let rings: Vec<Ring> = lifts.iter().map(|&lift| ring(v3(0., 1.645, -0.006), 0.22).lift(lift)).collect();
        Wrap {
            shade: Some(shade),
            cap: Cap::Last,
            spread: |t| t * TAU - PI / 2.,
            ..Wrap::new(draft.detail.pick([34, 18, 9]), self.paint, &|_| on(Bone::Head))
        }
        .draw(draft, &hair, &rings);
    }

    /// What falls round the back and the sides, open at the face.
    fn draw_falling(&self, draft: &mut Draft, shade: &dyn Solid) {
        let long = self.who.hair == Hair::Long;
        let (low, rows): (f64, &[Girth]) = if long { (1.335, &LONG) } else { (1.535, &BOB) };
        let shape = Lathe::new(rows, 2.1);
        let hair = |p: Vec3| {
            let face = p.z - 0.020 - 0.02 * smooth(1.60, 1.68, p.y);
            let strands = 0.0030 * (p.x.atan2(-p.z) * 24. + p.y * 9.).sin();
            shape.distance(p).max(face) - strands - 0.0035 * bumps(p)
        };
        let ups: &[f64] = if draft.detail.is_fine() {
            &[0.004, 0.03, 0.06, 0.09, 0.12, 0.16, 0.20, 0.25, 0.30, 0.35]
        } else if !long {
            &[0.004, 0.08, 0.16]
        } else {
            draft.detail.pick([&[], &[0.004, 0.08, 0.17, 0.27, 0.36], &[0.004, 0.2, 0.36]])
        };
        let back = if long { -0.075 } else { -0.035 };
        let level = |&up: &f64| ring(v3(0., low + up, lerp(back, -0.028, sat(up / 0.2))), 0.14);
        let rings: Vec<Ring> = ups.iter().map(level).filter(|r| r.from.y < 1.70).collect();
        let around = draft.detail.pick([24, 14, 8]);
        Wrap { shade: Some(shade), cap: Cap::Both, ..Wrap::new(around, self.paint, &falling) }
            .draw(draft, &hair, &rings);
    }

    fn draw_tail(&self, draft: &mut Draft) {
        let tail = [
            (v3(0., 1.695, -0.086), 0.010),
            (v3(0., 1.698, -0.112), 0.013),
            (v3(0., 1.688, -0.128), 0.020),
            (v3(0., 1.645, -0.137), 0.0225),
            (v3(0., 1.585, -0.134), 0.0195),
            (v3(0., 1.525, -0.124), 0.0125),
            (v3(0., 1.480, -0.117), 0.003),
        ];
        rod(draft, &tail, draft.detail.pick([9, 6, 4]), self.paint, &falling, &[]);
    }

    fn draw_bun(&self, draft: &mut Draft) {
        let middle = v3(0., 1.738, -0.086);
        let lifts: &[f64] =
            if draft.detail.is_fine() { &[-1.4, -0.8, -0.25, 0.25, 0.8, 1.4] } else { &[-1.2, 0., 1.2] };
        let rings: Vec<Ring> = lifts.iter().map(|&lift| ring(middle, 0.05).lift(lift)).collect();
        Wrap::new(draft.detail.pick([12, 8, 5]), self.paint, &|_| on(Bone::Head)).draw(
            draft,
            &Ball::new(middle, v3(0.035, 0.033, 0.033)),
            &rings,
        );
    }
}

/// Which bones carry hair that falls down: at the shoulders the chest does.
fn falling(p: Vec3) -> Hold {
    if p.y > 1.52 { on(Bone::Head) } else { between(Bone::Head, Bone::Chest, smooth(1.52, 1.40, p.y)) }
}

/// The outlines of hair that falls, from its ends to the crown.
const BOB: [Girth; 5] = [
    girth(1.535, 0.086, 0.03, 0.062, -0.028),
    girth(1.585, 0.094, 0.040, 0.062, -0.026),
    girth(1.60, 0.0935, 0.050, 0.074, -0.024),
    girth(1.68, 0.088, 0.045, 0.088, -0.016),
    girth(1.72, 0.070, 0.03, 0.076, -0.014),
];
const LONG: [Girth; 7] = [
    girth(1.335, 0.078, 0.03, 0.036, -0.072),
    girth(1.385, 0.094, 0.040, 0.062, -0.055),
    girth(1.47, 0.100, 0.046, 0.084, -0.052),
    girth(1.54, 0.100, 0.050, 0.086, -0.040),
    girth(1.60, 0.0935, 0.050, 0.074, -0.024),
    girth(1.68, 0.088, 0.045, 0.088, -0.016),
    girth(1.72, 0.070, 0.03, 0.076, -0.014),
];

/// A flat cap with a peak.
fn draw_cap(draft: &mut Draft, shade: &dyn Solid) {
    let crown = Ball::new(v3(0., 1.702, -0.010), v3(0.0890, 0.0765, 0.1090));
    let peak = Ball::new(v3(0., 1.692, 0.062), v3(0.070, 0.018, 0.066));
    let cap = |p: Vec3| {
        let whole = meld(0.018, crown.distance(p), peak.distance(p));
        // it is open below, and sits lower behind
        whole.max(1.682 - p.y + 0.10 * (-p.z).max(0.))
    };
    let lifts: &[f64] =
        if draft.detail.is_fine() { &[-0.18, -0.06, 0.06, 0.2, 0.4, 0.65, 0.95, 1.3] } else { &[-0.12, 0.1, 0.5, 1.1] };
    let rings: Vec<Ring> = lifts.iter().map(|&lift| ring(v3(0., 1.700, 0.006), 0.18).lift(lift)).collect();
    let around = draft.detail.pick([26, 14, 8]);
    Wrap {
        shade: Some(shade),
        cap: Cap::Last,
        ..Wrap::new(around, paint(Look::Extra(Extra::Cap)), &|_| hold::on(Bone::Head))
    }
    .draw(draft, &cap, &rings);
}
