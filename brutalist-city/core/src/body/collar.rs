//! What goes round the neck: collars, hoods and scarves.

use super::hold;
use super::net::Draft;
use super::paint::{Extra, Look, Neck, Paint, Top, paint};
use super::sheet::{Outside, Sheet};
use super::solid::{Ball, Cone, Solid, bell, meld, mirror};
use super::top::{Garment, Trunk};
use super::who::Who;
use super::wrap::{Cap, Ring, Wrap, ring, slope};
use crate::gait::skeleton::Bone;
use crate::math::{PI, TAU, Vec3, sat, v3};

/// One edge or fold of a collar: a ring round the neck.
#[derive(Clone, Copy)]
struct Fold {
    y: f64,
    /// How far it is from the neck.
    out: f64,
    /// How far back it is moved.
    z: f64,
    /// How much lower it is in front.
    tilt: f64,
    rest: Rest,
    /// How far the points of the collar hang down.
    tip: f64,
}

/// How a fold lies on the cloth beneath it.
#[derive(Clone, Copy)]
enum Rest {
    Free,
    /// At least that far above it.
    Above(f64),
    Exactly(f64),
}

const fn fold(y: f64, out: f64, z: f64, tilt: f64) -> Fold {
    Fold { y, out, z, tilt, rest: Rest::Free, tip: 0. }
}

impl Fold {
    const fn above(self, height: f64) -> Self {
        Self { rest: Rest::Above(height), ..self }
    }

    const fn exactly(self, height: f64) -> Self {
        Self { rest: Rest::Exactly(height), ..self }
    }

    const fn tip(self, tip: f64) -> Self {
        Self { tip, ..self }
    }
}

const SHIRT_UNDER_JACKET: [Fold; 3] =
    [fold(1.462, 0.006, 0., 0.020), fold(1.505, 0.003, 0.002, 0.020), fold(1.507, -0.001, 0.002, 0.020)];

const POLO_NECK: [Fold; 4] = [
    fold(1.455, 0.004, 0., 0.018),
    fold(1.500, 0.007, 0., 0.010),
    fold(1.522, 0.003, 0., 0.008),
    fold(1.515, -0.002, 0., 0.008),
];

const JACKET: [Fold; 5] = [
    fold(1.450, 0.034, 0., 0.046).exactly(0.005),
    fold(1.473, 0.024, -0.002, 0.045).above(0.005),
    fold(1.494, 0.014, -0.004, 0.044).above(0.004),
    fold(1.498, 0.009, -0.004, 0.044),
    fold(1.480, 0.006, -0.004, 0.044),
];

const COAT: [Fold; 6] = [
    fold(1.440, 0.056, 0., 0.042).exactly(0.006),
    fold(1.472, 0.040, -0.003, 0.040).above(0.006),
    fold(1.502, 0.027, -0.006, 0.036).above(0.006),
    fold(1.522, 0.022, -0.008, 0.036),
    fold(1.518, 0.014, -0.008, 0.036),
    fold(1.47, 0.012, 0., 0.036),
];

const SHIRT: [Fold; 5] = [
    fold(1.452, 0.003, 0., 0.026),
    fold(1.498, 0.005, 0.002, 0.022),
    fold(1.504, 0.010, 0.002, 0.024).above(0.003),
    fold(1.488, 0.021, 0.002, 0.029).above(0.004).tip(0.008),
    fold(1.468, 0.032, 0.002, 0.034).exactly(0.004).tip(0.026),
];

const KNIT: [Fold; 3] = [fold(1.452, 0.014, 0., 0.016), fold(1.476, 0.008, 0., 0.014), fold(1.482, 0.001, 0., 0.014)];

const TEE: [Fold; 3] = [fold(1.446, 0.016, 0., 0.030), fold(1.456, 0.013, 0., 0.030), fold(1.455, 0.008, 0., 0.030)];

const QUILTED: [Fold; 5] = [
    fold(1.450, 0.034, 0., 0.012),
    fold(1.485, 0.036, 0., 0.010),
    fold(1.515, 0.026, 0., 0.008),
    fold(1.535, 0.014, 0., 0.006),
    fold(1.515, 0.006, 0., 0.006),
];

/// A scarf that is stuffed into a coat.
const SCARF: [Fold; 5] = [
    fold(1.440, 0.034 * 0.55, 0., 0.034),
    fold(1.462, 0.046 * 0.55, 0., 0.032),
    fold(1.492, 0.044 * 0.55, 0., 0.028),
    fold(1.520, 0.030 * 0.55, 0., 0.022),
    fold(1.530, 0.012, 0., 0.020),
];

/// How a collar is open in front.
#[derive(Clone, Copy)]
enum Opening {
    Closed,
    /// So far to either side, in radians.
    Gap(f64),
    /// As far as the lapels.
    Lapels,
}

/// Collars for somebody.
pub struct Collar<'a> {
    who: &'a Who,
    top: &'a Garment,
    /// Of the neck.
    radius: f64,
}

impl<'a> Collar<'a> {
    pub fn new(who: &'a Who, top: &'a Garment) -> Self {
        Self { who, top, radius: if who.woman { 0.054 } else { 0.062 } }
    }

    pub fn draw(&self, draft: &mut Draft, shade: &dyn Solid) {
        let own = Paint { look: Look::Top(self.top.kind), tag: 2 };
        match self.top.kind {
            Top::Jacket => {
                if self.who.polo_neck {
                    self.draw_band(draft, &POLO_NECK, paint(Look::Shirt(Neck::Polo)), Opening::Closed, 1.);
                } else {
                    self.draw_band(draft, &SHIRT_UNDER_JACKET, paint(Look::Shirt(Neck::Collar)), Opening::Closed, 1.);
                }
                self.draw_band(draft, &JACKET, own, Opening::Lapels, 0.8);
            }
            Top::Coat | Top::Trench => self.draw_band(draft, &COAT, own, Opening::Lapels, 0.8),
            Top::Shirt => self.draw_band(draft, &SHIRT, own, Opening::Gap(0.10), 0.55),
            Top::Knit => self.draw_band(draft, &KNIT, own, Opening::Closed, 1.),
            Top::Tee if draft.detail.is_fine() => self.draw_band(draft, &TEE, own, Opening::Closed, 1.),
            Top::Quilted => self.draw_band(draft, &QUILTED, own, Opening::Closed, 1.),
            Top::Hood => draw_hood(draft, shade),
            Top::Tee | Top::Dress => {}
        }
        if self.who.scarf {
            self.draw_band(draft, &SCARF, paint(Look::Extra(Extra::Scarf)), Opening::Closed, 1.);
            if !draft.detail.is_coarse() {
                draw_scarf_end(draft);
            }
        }
    }

    /// `even`: 1 spreads the points evenly, less puts more of them near the opening.
    fn draw_band(&self, draft: &mut Draft, folds: &[Fold], paint: Paint, opening: Opening, even: f64) {
        let count = draft.detail.pick([22, 13, 6]);
        let row = |fold: &Fold| {
            let gap = self.gap(fold, opening);
            let point = |j: usize| {
                let t = j as f64 / count as f64;
                self.lay(fold, gap, t + (even - 1.) * (t * TAU).sin() / TAU)
            };
            (0..=count).map(point).collect()
        };
        let rows: Vec<Vec<Vec3>> = folds.iter().map(row).collect();
        Sheet {
            outside: Outside::AwayFrom(&|p| v3(0., p.y - 0.004, -0.02)),
            open: Some(&|p| 0.55 + 0.45 * sat((p.y - 1.45) / 0.05)),
            ..Sheet::new(paint, &hold::collar)
        }
        .draw(draft, &rows);
    }

    /// How far a fold is open in front, to either side, in radians.
    fn gap(&self, fold: &Fold, opening: Opening) -> f64 {
        match opening {
            Opening::Closed => 0.,
            Opening::Gap(gap) => gap,
            Opening::Lapels => {
                // the ends lie lower the smaller the gap is, and the gap is smaller farther down
                let mut gap = 0.7_f64;
                for _ in 0..6 {
                    let half = self.half_opening(fold.y - fold.tilt * gap.cos());
                    gap = (half / (self.radius + fold.out)).min(0.985).asin();
                }
                gap
            }
        }
    }

    /// How far each lapel is from the middle at some height. The shader paints the shirt between them by the same rule.
    fn half_opening(&self, y: f64) -> f64 {
        let lapel = match self.top.kind {
            Top::Jacket => (y - 1.105) * 0.245,
            Top::Coat => (y - 1.235) * 0.40,
            _ => (y - 1.215) * 0.34,
        };
        lapel.min(0.0625 + (y - 1.36) * 0.05) + 0.001
    }

    /// Where a point of a fold is that lies the share `t` of the way round from one end to the other.
    fn lay(&self, fold: &Fold, gap: f64, t: f64) -> Vec3 {
        let round = TAU - 2. * gap;
        let (sin, cos) = (PI / 2. + gap + round * t).sin_cos();
        let radius = self.radius + fold.out;
        let tip = fold.tip * bell(round * t.min(1. - t) / 0.30);
        let p = v3(cos * radius, fold.y - fold.tilt * sin - tip, fold.z - 0.020 + sin * radius * 0.98);
        match fold.rest {
            Rest::Free => p,
            Rest::Above(height) => self.lift(p, height, false),
            Rest::Exactly(height) => self.lift(p, height, true),
        }
    }

    /// Moves a point until it is so far above the cloth. A higher one is moved only if it has to lie `exactly` there.
    fn lift(&self, mut p: Vec3, height: f64, exactly: bool) -> Vec3 {
        let cloth = Trunk(self.top);
        for _ in 0..5 {
            let above = cloth.distance(p);
            if above >= height && !exactly {
                break;
            }
            p += slope(&cloth, p) * (height - above);
        }
        p
    }
}

/// A hood that lies on the back.
fn draw_hood(draft: &mut Draft, shade: &dyn Solid) {
    let back = Cone::new(v3(0.045, 1.462, -0.060), v3(-0.045, 1.462, -0.060), 0.040, 0.040);
    let side = Cone::new(v3(0.045, 1.462, -0.058), v3(0.060, 1.440, 0.012), 0.036, 0.020);
    let bag = Ball::new(v3(0., 1.430, -0.085), v3(0.062, 0.050, 0.034));
    let hood = |p: Vec3| {
        let [back, side, bag] = [back.distance(p), side.distance(mirror(p)), bag.distance(p)];
        meld(0.03, meld(0.03, back, side), bag)
    };
    let lifts: &[f64] =
        if draft.detail.is_fine() { &[-1.3, -0.8, -0.35, 0., 0.35, 0.8, 1.3] } else { &[-1., -0.2, 0.6, 1.3] };
    let rings: Vec<Ring> = lifts.iter().map(|&lift| ring(v3(0., 1.445, -0.072), 0.14).lift(lift)).collect();
    let around = draft.detail.pick([20, 12, 7]);
    Wrap {
        shade: Some(shade),
        cap: Cap::Last,
        ..Wrap::new(around, paint(Look::Top(Top::Hood)), &|_| hold::on(Bone::Chest))
    }
    .draw(draft, &hood, &rings);
}

/// The end of a scarf, which hangs down in front.
fn draw_scarf_end(draft: &mut Draft) {
    let line = [[1.468, 0.100], [1.40, 0.136], [1.32, 0.160], [1.23, 0.166], [1.15, 0.160]];
    let rows = line.map(|[y, z]| [-0.028, 0.004, 0.036].map(|x| v3(x, y, z - x * x * 5.)).to_vec());
    Sheet {
        outside: Outside::Toward(Vec3::Z),
        ..Sheet::new(paint(Look::Extra(Extra::Scarf)), &|_| hold::on(Bone::Chest))
    }
    .draw(draft, &rows);
}
