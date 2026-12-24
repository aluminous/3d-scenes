//! A footbridge over the canal, with steps down to the quay on both sides.

use super::Street;
use crate::builder::{Block, Builder, M};
use crate::city::shapes::{ALL, STANDING, on_side, only, paneled};
use crate::kinds::Kind;
use crate::math::{PI, Rng, v3};
use crate::path::L;
use crate::people::leaner;

/// Half its width, half its length without the steps, and the height of the deck.
const HALF: f64 = 1.5;
const REACH: f64 = 10.9;
const DECK: f64 = 1.75;
/// The height of the parapets.
const TOP: f64 = DECK + 1.;

impl Street<'_> {
    /// Seen from the bridge, x runs across the water.
    pub fn footbridge(&self, b: &mut Builder, rng: &mut Rng) {
        // near enough to the middle, and yet on one side: that says which way it is turned
        self.stand(b, 0.01, self.site.z0 + L / 2.);
        let seed = rng.unit();
        let deck = Block { top: Some(M::Pave), bottom: Some(M::Soffit), ..paneled(ALL, 4., 0.5) };
        b.block([-REACH, DECK - 0.5, -HALF], [REACH, DECK, HALF], M::BoardH, seed, deck);
        for side in [-1., 1.] {
            parapet(b, rng, side, seed);
        }
        for side in [-1., 1.] {
            steps(b, side, seed);
        }
        people(b, rng);
        b.pop();
    }
}

/// With plants that hang over the water.
fn parapet(b: &mut Builder, rng: &mut Rng, side: f64, seed: f64) {
    let z = side * HALF;
    b.block([-REACH, DECK, z - 0.12], [REACH, TOP, z + 0.12], M::Board, seed, paneled(STANDING, 4.36, 1.));
    for k in 0..7 {
        if rng.chance(0.6) {
            let at = [-9. + f64::from(k) * 3., TOP, side * (HALF + 0.1)];
            let yaw = if side > 0. { 0. } else { PI };
            b.prop(Kind::Trail, at, yaw, rng.range(0.9, 1.3), rng.unit(), 1.);
        }
    }
}

fn steps(b: &mut Builder, side: f64, seed: f64) {
    const TREAD: f64 = 0.32;
    for k in 0..9 {
        let near = REACH + f64::from(k) * TREAD;
        let [x0, x1] = on_side(side, [near, near + TREAD]);
        let y = DECK - f64::from(k + 1) * (DECK / 10.);
        b.block([x0, 0., -HALF - 0.12], [x1, y, HALF + 0.12], M::Cast, seed, only(STANDING));
    }
}

/// Some cross it both ways, and often two lean on the parapet.
fn people(b: &mut Builder, rng: &mut Rng) {
    let end = REACH - 0.4;
    b.way(true, v3(-end, DECK, 0.45), v3(end, DECK, 0.45), 1.2, 5., rng.unit());
    b.way(true, v3(end, DECK, -0.45), v3(-end, DECK, -0.45), 1.1, 6., rng.unit());
    if rng.chance(0.7) {
        for x in [-2.5, 1.2] {
            leaner(b, rng, [x, DECK, HALF - 0.62], 0.);
        }
    }
}
