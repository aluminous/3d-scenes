//! A great block on two legs, with lamps in its coffered underside.

use super::Middle;
use crate::builder::{BLOCK, Block, Builder, M};
use crate::city::facade::Facade::{Cluster, Coffer, Fins, Ribbon, Ribs};
use crate::city::shapes::{BOTTOM, HANGING, only, paneled};
use crate::city::style::{Style, WARM, bright};
use crate::city::volume::Volume;
use crate::math::Rng;
use crate::path::HW;

/// Half its depth, half the width of the way through, and half the length of the block.
const HALF: f64 = 15.;
const GATE: f64 = HW - 3.;
const REACH: f64 = GATE + 20.;
/// The width of a leg.
const LEG: f64 = 13.;

pub fn build(b: &mut Builder, rng: &mut Rng, middle: Middle, style: &Style) {
    let highest = middle.camera(-16.).y.max(middle.camera(16.).y);
    let y = highest + rng.range(9., 14.);
    let h = rng.range(22., 42.);
    for x0 in [-GATE - LEG, GATE] {
        let walls = [rng.pick(&[Cluster, Ribs]), Cluster, rng.pick(&[Cluster, Ribs]), Cluster];
        let leg = Volume::new([x0, x0 + LEG], [0., y], [2. - HALF, HALF - 2.], walls);
        Volume { parapet: 0., ..leg }.build(b, rng, style);
    }
    let facade = rng.pick(&[Cluster, Coffer, Ribbon, Fins]);
    let block = Volume::new([-REACH, REACH], [y, y + h], [-HALF, HALF], [facade, Cluster, facade, Cluster]);
    Volume { roof: true, parapet: 2., ..block }.build(b, rng, style);
    underside(b, rng, y);
}

fn underside(b: &mut Builder, rng: &mut Rng, y: f64) {
    b.block([-REACH, y, -HALF], [REACH, y + 0.1, HALF], M::Soffit, rng.unit(), paneled(BOTTOM, 4., 4.));
    let beam = Block { t: 0.1, b: Some(0.), ..only(HANGING) };
    for k in 0..15 {
        let x = -REACH + f64::from(k) * 5.;
        b.block([x - 0.25, y - 1.3, -HALF], [x + 0.25, y, HALF], M::Soffit, rng.unit(), beam);
    }
    // not quite as deep as those they cross
    for k in 0..7 {
        let z = -HALF + f64::from(k) * 5.;
        b.block([-REACH, y - 1.28, z - 0.25], [REACH, y, z + 0.25], M::Soffit, rng.unit(), beam);
    }
    for x in [-7.5, 2.5, 12.5] {
        for z in [-7.5, 7.5] {
            let seed = if rng.chance(0.5) { 0.2 } else { 0.5 };
            b.block([x - 1., y - 0.3, z - 0.8], [x + 1., y - 0.1, z + 0.8], M::Lamp, seed, BLOCK);
            if x != 2.5 {
                b.light(x, y - 2., z, bright(WARM, 110.), 26., 0);
            }
        }
    }
}
