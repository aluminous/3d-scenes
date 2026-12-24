//! People who walk along the galleries, and up and down the stairs.

use super::decks::{DECKS, STAIR, STEPS};
use super::{EDGE, FLOOR, Hall, LEVEL};
use crate::builder::{Builder, Way};
use crate::math::{Rng, Vec3, v3};

pub fn walkers(b: &mut Builder, rng: &mut Rng, hall: &Hall) {
    for side in [1., -1.] {
        for story in 0..3 {
            for [from, to] in [[1., 32.], [32., 63.]] {
                gallery(b, rng, hall, side, story, [hall.z0 + from, hall.z0 + to]);
            }
        }
    }
    for deck in DECKS.iter().filter(|deck| deck.stair.is_some() && hall.holds(deck.z[0])) {
        hall.stand(b, [0., 0., deck.z[0] - STAIR], 0.);
        // that much before the first step the line up begins to run along the treads, and nobody sinks into them
        let start = -0.9 * STAIR / f64::from(STEPS);
        for (x, up) in [(1.2, true), (-1.2, false)] {
            let (foot, top) = (v3(x, FLOOR, start), v3(x, LEVEL[0], start + STAIR));
            let (from, to) = if up { (foot, top) } else { (top, foot) };
            b.way(true, from, to, 0.62, 4.2, rng.unit());
            if let Some(way) = b.ways.last_mut() {
                way.light = [0.35, 0.3];
            }
        }
        b.pop();
    }
}

fn gallery(b: &mut Builder, rng: &mut Rng, hall: &Hall, side: f64, story: usize, z: [f64; 2]) {
    let ahead = rng.chance(0.5);
    let o = side * (EDGE[story] + 2. + rng.range(0., 1.2));
    let y = LEVEL[story];
    let light = b.bake.as_ref().map_or([-1., 0.], |bake| bake(hall.point(o, y + 1., z[0] + 9.), Vec3::Y, true));
    let pace = Pace { speed: rng.range(0.9, 1.3), gap: 10., seed: rng.unit() };
    route(b, z.map(|z| hall.point(o, y, z)), ahead, pace, light);
}

struct Pace {
    speed: f64,
    /// Meters between one and the next.
    gap: f64,
    seed: f64,
}

/// From the first point to the second if they walk `ahead`, or else back.
fn route(b: &mut Builder, [a, c]: [Vec3; 2], ahead: bool, pace: Pace, light: [f64; 2]) {
    let [from, to] = if ahead { [a, c] } else { [c, a] }.map(<[f64; 3]>::from);
    let Pace { speed, gap, seed } = pace;
    b.ways.push(Way { feet: 1., from, to, speed, gap, seed, light });
}
