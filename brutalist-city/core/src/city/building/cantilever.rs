//! Masses stacked so that every other one juts far out.

use super::Lot;
use crate::builder::{Builder, Face, M};
use crate::city::facade::Facade::{Blind, Cluster, Coffer, Fins, Hidden, Ribbon, Ribs, Slots};
use crate::city::style::Style;
use crate::city::volume::{Soffit, Volume};
use crate::math::{Rng, v3};

/// One of the masses, seen from above.
#[derive(Clone, Copy)]
struct Mass {
    x: [f64; 2],
    z: [f64; 2],
}

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let count = rng.int(3, 5);
    let w = lot.w * rng.range(0.36, 0.5);
    let x = rng.range(-lot.w * 0.2, lot.w * 0.2);
    let mut below = Mass { x: [x - w / 2., x + w / 2.], z: [-lot.d, rng.range(-6., -3.)] };
    let mut y = 0.;
    for i in 0..count {
        let last = i == count - 1;
        let juts_out = i % 2 == 1;
        let h = if juts_out { rng.range(9., 18.) } else { rng.range(14., 30.) };
        let h = if last { h * 1.2 } else { h };
        let mass = if juts_out {
            wider(rng, below, lot)
        } else if i > 0 {
            narrower(rng, below)
        } else {
            below
        };
        let front =
            rng.pick(if juts_out { &[Cluster, Cluster, Ribbon, Coffer] } else { &[Cluster, Slots, Ribs, Fins] });
        let right = rng.pick(&[Cluster, Blind, Slots]);
        let back = if i > 2 { Blind } else { Hidden };
        let left = rng.pick(&[Cluster, Blind, Slots]);
        let volume = Volume {
            parapet: if last || juts_out { 1.4 } else { 0. },
            soffit: if juts_out { Soffit::Whole } else { Soffit::None },
            roof: true,
            ..Volume::new(mass.x, [y, y + h], mass.z, [front, right, back, left])
        };
        volume.build(b, rng, style);
        let overhang = mass.z[1] - below.z[1];
        if juts_out && overhang > 5. {
            let [x0, x1] = below.x;
            for x in [x0 + 1.5, (x0 + x1) / 2., x1 - 1.5] {
                strut(b, rng, x, y, below.z[1], overhang - 1.);
            }
        }
        y += h;
        below = mass;
    }
}

fn wider(rng: &mut Rng, below: Mass, lot: Lot) -> Mass {
    let most = lot.w / 2. + 3.;
    let x0 = (below.x[0] - rng.range(3., 12.)).max(-most);
    let x1 = (below.x[1] + rng.range(3., 12.)).min(most);
    let front = below.z[1] + rng.range(6., 14.);
    Mass { x: [x0, x1], z: [below.z[0], front.min(if lot.set_back { 13. } else { 8. })] }
}

fn narrower(rng: &mut Rng, below: Mass) -> Mass {
    let ([x0, x1], [back, front]) = (below.x, below.z);
    let half = (x1 - x0) * rng.range(0.55, 0.85) / 2.;
    let x = rng.range(x0 + half, x1 - half);
    let front = (front - rng.range(1., 8.)).min(2.).max(back + 9.);
    Mass { x: [x - half, x + half], z: [back, front] }
}

/// A raking bar from the wall at `z` up to the underside at `y`, `reach` meters further out.
fn strut(b: &mut Builder, rng: &mut Rng, x: f64, y: f64, z: f64, reach: f64) {
    const HALF: f64 = 0.7;
    let seed = rng.unit();
    let drop = (reach * 1.4).min(y - 2.);
    let length = reach.hypot(drop);
    let (l, r) = (x - HALF, x + HALF);
    let (foot, head) = ((y - drop, z), (y, z + reach));
    // where its upper face meets the wall and the underside
    let (upper_foot, upper_head) = ((y - drop + 2., z), (y, z + reach - 1.6));
    let at = |x: f64, (y, z): (f64, f64)| v3(x, y, z);
    let under = Face::sized(HALF * 2., length, M::Soffit, seed).e([0., 0.2, 0.2, 0.]);
    let side = Face::sized(1.8, length, M::Board, seed).e([0., 0.3, 0.3, 0.]);
    b.quad([at(l, foot), at(r, foot), at(r, head), at(l, head)], under);
    b.quad([at(r, foot), at(r, upper_foot), at(r, upper_head), at(r, head)], side);
    b.quad([at(l, upper_foot), at(l, foot), at(l, head), at(l, upper_head)], side);
}
