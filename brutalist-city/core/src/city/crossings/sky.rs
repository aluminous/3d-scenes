//! Buildings from one side of the avenue to the other, up to three in a row.

use super::Middle;
use crate::builder::Builder;
use crate::city::facade::Facade::{Cluster, Coffer, Hidden, Ribbon};
use crate::city::style::Style;
use crate::city::volume::{Soffit, Volume};
use crate::math::Rng;
use crate::path::{HW, L};

pub fn build(b: &mut Builder, rng: &mut Rng, middle: Middle, style: &Style) {
    const HALF: f64 = HW + 12.;
    const STORY: f64 = 3.6;
    let style = Style { story: STORY, ..*style };
    let mut z = -L * 0.34;
    for _ in 0..rng.int(1, 3) {
        let depth = rng.range(6., 11.);
        let h = f64::from(rng.int(1, 2)) * STORY + 1.2;
        let eye = middle.camera(z + depth / 2.);
        let y = if eye.y < 22. || rng.chance(0.6) {
            eye.y + rng.range(7., 13.)
        } else {
            let below = eye.y - rng.range(8., 12.) - h;
            // too low for the traffic
            if below < 6. { eye.y + 9. } else { below }
        };
        let walls = [rng.pick(&[Ribbon, Coffer, Cluster]), Hidden, rng.pick(&[Ribbon, Coffer, Cluster]), Hidden];
        let volume = Volume::new([-HALF, HALF], [y, y + h], [z, z + depth], walls);
        Volume { soffit: Soffit::Whole, parapet: 0.9, ..volume }.build(b, rng, &style);
        z += depth + rng.range(9., 18.);
        if z > L * 0.3 {
            break;
        }
    }
}
