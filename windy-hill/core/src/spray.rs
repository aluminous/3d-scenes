//! Where the swell runs against rock, water flies up: at the foot of the cliff and of the stacks, just when one of the lines of surf that
//! `coast.wgsl` draws comes in there. `spray.wgsl` lets it fly.

use crate::camera::Frustum;
use crate::land::SEA;
use crate::math::*;
use crate::textures::{Lookup, Shore};

/// Gouts and drops in a burst.
pub const DROPS: u32 = 128;
/// Lines of surf in a second. `coast.wgsl` has the same.
const SURF: f64 = 0.13;
/// Metres between two spots at the foot of the rock.
const GAP: f64 = 5.;
/// Where the swell comes from (x and z), and how far it has to run to rise.
const SWELL: [f64; 2] = [0.51, -0.86];
const RUN: f64 = 60.;
/// Metres that a burst flies up at most.
const HIGHEST: f64 = 32.;

/// Where water may fly up.
struct Spot {
    at: [f64; 2],
    /// The way out to the water.
    out: [f64; 2],
    /// How freely the swell comes in, 0 to 1.
    open: f64,
}

pub struct Spray {
    spots: Vec<Spot>,
    noise: Lookup,
}

/// Where, and seconds since it went up; the way out to the water, how high it flies, its chance.
pub type Burst = [f32; 8];

/// How freely the swell comes in at a place, 0 to 1.
fn open(shore: &Shore, x: f64, z: f64) -> f64 {
    let run = |turn: f64| {
        let (s, c) = turn.sin_cos();
        let mut run = 3.;
        while run < RUN {
            let gap = shore.at(x + (SWELL[0] * c - SWELL[1] * s) * run, z + (SWELL[0] * s + SWELL[1] * c) * run);
            if gap < 1. {
                break;
            }
            run += gap;
        }
        run.min(RUN) / RUN
    };
    [-0.6, -0.3, 0., 0.3, 0.6].map(run).iter().sum::<f64>() / 5.
}

impl Spray {
    pub fn new(shore: &Shore, noise: Lookup) -> Self {
        let mut spots: Vec<Spot> = Vec::new();
        for (j, i) in (1..shore.height - 1).flat_map(|j| (1..shore.width - 1).map(move |i| (j, i))) {
            let [x, z] = Shore::place(i, j);
            let gap = shore.at(x, z);
            let out = [shore.at(x + 2., z) - shore.at(x - 2., z), shore.at(x, z + 2.) - shore.at(x, z - 2.)];
            let steep = hypot(out[0], out[1]);
            if gap == 0. || gap > 3. || steep < 1. {
                continue;
            }
            let out = out.map(|v| v / steep);
            let at = [x - out[0] * gap, z - out[1] * gap];
            if spots.iter().all(|s| hypot(s.at[0] - at[0], s.at[1] - at[1]) >= GAP) {
                spots.push(Spot { at, out, open: open(shore, at[0] + out[0] * 2., at[1] + out[1] * 2.) });
            }
        }
        Self { spots, noise }
    }

    /// Counts the lines of surf that have come in at a place. `coast.wgsl` draws them where this is a whole number.
    fn surf(&self, x: f64, z: f64, time: f64) -> f64 {
        time * SURF + self.noise.at(x / 27. + time * 0.004, z / 27. + time * 0.004, 2) * 1.5
    }

    /// What is in the air at this time and can be seen from there. `pixel`: how wide one is a metre away.
    pub fn at(&self, time: f64, wind: f64, frustum: &Frustum, from: V3, pixel: f64) -> Vec<Burst> {
        let mut bursts = Vec::new();
        for (i, Spot { at: [x, z], out, open }) in self.spots.iter().enumerate() {
            let at = [*x, SEA, *z];
            if !frustum.ball(at, HIGHEST * 1.5) {
                continue;
            }
            let n = self.surf(*x, *z, time).floor();
            // it breaks on a stretch of the shore, not here and there
            let hard = sstep(0.38, 0.62, self.noise.at(x / 90. + n * 0.37, z / 90. + n * 0.21, 0));
            let chance = hash(i as i32, n as i32, 7);
            let high = (14. + 10. * open) * (0.3 + wind) * hard * (0.5 + 1.1 * chance * chance);
            let high = high.min(HIGHEST);
            if high < (len(sub(at, from)) * pixel * 6.).max(1.) {
                continue;
            }
            // the lines come in now faster, now slower, but water flies by the clock: when did this one arrive?
            let (mut age, mut step) = (0., 4.);
            while step > 0.002 {
                if self.surf(*x, *z, time - age - step) >= n {
                    age += step;
                }
                step /= 2.;
            }
            if age < high.sqrt() + 0.6 && frustum.ball(at, high * 1.5) {
                bursts.push([*x, SEA, *z, age, out[0], out[1], high, chance * 1000.].map(|v| v as f32));
            }
        }
        bursts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Eye;
    use crate::textures::{noise_tile, shore};
    use crate::world::World;

    #[test]
    fn water_flies_by_the_clock() {
        let spray = Spray::new(&shore(&World::new().places), noise_tile());
        // the whole coast from high above
        let at = [500., 3000., 0.];
        let eye = Eye { at, right: [1., 0., 0.], up: [0., 0., -1.], ahead: [0., -1., 0.], height: 1., aspect: 1. };
        let coast = Frustum::new(&mul4(&eye.projection(), &eye.view()));
        let at = |frame: i32| spray.at(f64::from(frame) / 30., 1., &coast, eye.at, 0.);
        let (mut before, mut all, mut off) = (at(0), 0, 0);
        for frame in 1..900 {
            let now = at(frame);
            for b in &now {
                if let Some(a) = before.iter().find(|a| (a[0], a[2], a[7]) == (b[0], b[2], b[7])) {
                    all += 1;
                    off += i32::from((b[3] - a[3] - 1. / 30.).abs() > 0.01);
                }
            }
            before = now;
        }
        assert!(all > 1000 && off * 100 < all, "{off} of {all}");
    }
}
