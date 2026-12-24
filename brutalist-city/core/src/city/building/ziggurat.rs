//! Stepped housing. It recedes from the street in terraces or leans over it.

use super::Lot;
use super::details::{Fin, leaning_fin};
use crate::builder::{BLOCK, Block, Builder, M, Wall, flag};
use crate::city::facade::Facade::{Blind, Hidden, Loggia, Ribbon, Shops};
use crate::city::facade::panels;
use crate::city::planting::plant;
use crate::city::shapes::{BOTTOM, TOP, paneled};
use crate::city::style::Style;
use crate::city::volume::{Volume, soffit};
use crate::kinds::{Kind, Plant};
use crate::math::{Rng, round, v2};

const FLOOR: f64 = 3.5;
/// The height of the parapet round the ground floor of those that recede.
const PARAPET: f64 = 1.;

/// What both kinds have in common.
struct Steps {
    x: [f64; 2],
    /// The height of the ground floor.
    base: f64,
    floors: i32,
    /// How far each floor stands back from the next.
    step: f64,
    bays: i32,
    /// The width of a bay.
    w: f64,
    /// Whether it leans over the street, so that every floor shelters the one below.
    leans: bool,
}

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let x = [-lot.w / 2., lot.w / 2.];
    let bays = round(lot.w / 6.4) as i32;
    let w = lot.w / f64::from(bays);
    if rng.chance(0.4) {
        let steps = Steps { x, base: 9., floors: rng.int(4, 6), step: rng.range(1.4, 2.2), bays, w, leans: true };
        steps.leaning(b, rng, lot, style);
    } else {
        let steps = Steps { x, base: 4.5, floors: rng.int(6, 9), step: rng.range(2.2, 3.), bays, w, leans: false };
        steps.receding(b, rng, lot, style);
    }
}

impl Steps {
    fn leaning(&self, b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
        let [x0, x1] = self.x;
        let foot = -f64::from(self.floors) * self.step - 1.;
        let ground =
            Volume::new([x0 + 8., x1 - 8.], [0., self.base], [-lot.d, foot - 3.], [Ribbon, Blind, Hidden, Blind]);
        Volume { parapet: 0., ..ground }.build(b, rng, &Style { story: self.base, ..*style });
        for x in self.every(2, 0.7) {
            let fin = Fin { x, half: 0.65, y: [0., self.base], z: [foot - 4., foot + 1.5], depth: 4. };
            leaning_fin(b, rng, fin);
        }
        for j in 0..self.floors {
            let y = self.base + f64::from(j) * FLOOR;
            let front = -f64::from(self.floors - 1 - j) * self.step;
            self.floor(b, rng, lot, y, front, style);
            let seed = rng.unit();
            if j == 0 {
                soffit(b, rng, self.x, y, [back(lot, front), front]);
            } else {
                let under = paneled(BOTTOM, self.w, self.step);
                b.block([x0, y, front - self.step], [x1, y + 0.1, front], M::Soffit, seed, under);
            }
        }
        self.roof(b, rng, lot, 0., style);
    }

    fn receding(&self, b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
        let ground = Volume::new(self.x, [0., self.base], [-lot.d, 0.], [Shops, Blind, Hidden, Blind]);
        Volume { parapet: PARAPET, ..ground }.build(b, rng, &Style { story: 1.5, ..*style });
        for j in 0..self.floors {
            let y = self.base + f64::from(j) * FLOOR;
            let front = -f64::from(j + 1) * self.step;
            self.floor(b, rng, lot, y, front, style);
            self.terrace(b, rng, y + FLOOR, front);
        }
        let depth = f64::from(self.floors) * self.step;
        self.roof(b, rng, lot, -depth - self.step, style);
        // cross walls carry the slope down to the ground
        for x in self.every(3, 0.3) {
            let fin = Fin { x, half: 0.28, y: [self.base, self.top() - 0.02], z: [0.4, 0.4 - depth], depth: 1.4 };
            leaning_fin(b, rng, fin);
        }
    }

    fn top(&self) -> f64 {
        self.base + f64::from(self.floors) * FLOOR
    }

    /// Where the walls between the bays are, leaving some out. The outer ones stand `inset` inside the ends.
    fn every(&self, bays: usize, inset: f64) -> impl Iterator<Item = f64> {
        let ([x0, x1], w) = (self.x, self.w);
        (0..=self.bays).step_by(bays).map(move |i| (x0 + f64::from(i) * w).clamp(x0 + inset, x1 - inset))
    }

    /// The front of one floor and its two sides.
    fn floor(&self, b: &mut Builder, rng: &mut Rng, lot: Lot, y: f64, front: f64, style: &Style) {
        let ([x0, x1], back) = (self.x, back(lot, front));
        let top = y + FLOOR;
        let (facade, flags) = if self.leans { (Ribbon, flag::SHELTER) } else { (Loggia, 0) };
        // the parapet round the ground floor covers the first meter
        let foot = if self.leans || y > self.base { 0. } else { PARAPET };
        let wall = Wall { flags, ..Wall::new(v2(x0, front), v2(x1, front), y, top, top + 1.) };
        facade.fill(b, rng, &wall, &Style { story: FLOOR, bay: Some(self.w), green: 0.16, ..*style });
        for (from, to) in [(v2(x1, front), v2(x1, back)), (v2(x0, back), v2(x0, front))] {
            let side = Wall::new(from, to, y, top, top);
            b.rect(&side, [0., side.len, foot, FLOOR], 0., M::Board, rng.unit(), panels(4., FLOOR));
        }
    }

    /// The floor of a terrace at height `y`, and a long planter behind its edge.
    fn terrace(&self, b: &mut Builder, rng: &mut Rng, y: f64, front: f64) {
        const MIX: [Plant; 5] = [Plant::Bush, Plant::Bush, Plant::Fern, Plant::Flowers, Plant::Grass];
        let ([x0, x1], w) = (self.x, self.w);
        let next = front - self.step;
        b.block([x0, y - 0.2, next - 0.2], [x1, y, front], M::Pave, rng.unit(), paneled(TOP, 3., 3.));
        let planter = Block { panel: Some([w, 1.1]), ..BLOCK };
        b.block([x0 + 0.04, y - 0.2, front - 0.9], [x1 - 0.04, y + 0.9, front + 0.25], M::BoardH, rng.unit(), planter);
        for i in 0..self.bays {
            if !rng.chance(0.72) {
                continue;
            }
            let x = x0 + (f64::from(i) + 0.5) * w;
            for side in [-1., 0., 1.] {
                let kind = rng.pick(&MIX);
                let size = rng.range(0.75, 1.15);
                plant(b, rng, kind, [x + side * w * 0.3, y + 0.72, front - 0.35], size);
            }
            for side in [-0.5, 0.5] {
                if rng.chance(0.7) {
                    let at = [x + side * w * 0.45, y + 0.9, front + 0.2];
                    b.prop(Kind::Trail, at, 0., rng.range(0.9, 1.4), rng.unit(), 1.);
                }
            }
        }
    }

    fn roof(&self, b: &mut Builder, rng: &mut Rng, lot: Lot, front: f64, style: &Style) {
        let top = self.top();
        let roof = Volume::new(self.x, [top, top + 0.5], [back(lot, front), front], [Blind; 4]);
        Volume { roof: true, ..roof }.build(b, rng, style);
    }
}

/// How far back a floor reaches whose front is at `front`.
fn back(lot: Lot, front: f64) -> f64 {
    (front - 8.).min(-lot.d)
}
