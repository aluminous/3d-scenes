//! Slow moves of the camera at each place: along a crest, up over the dunes, round a rock. Each is a round trip without a cut
//! or a stop, so it can go on for as long as somebody watches.

use crate::lens::{fit, Stand};
use crate::places::Place;

/// A point on the way, as seen from the viewpoint: how far ahead and to the right it lies, in meters, how many times higher
/// the eye is there, and how far the view turns to the right and up, in degrees.
type Point = [f32; 5];

/// The way through a place.
#[derive(Debug)]
pub struct Way {
    points: &'static [Point],
    /// What the camera keeps in view lies so far ahead of the viewpoint, in meters.
    toward: f32,
    /// Seconds from one point to the next.
    leg: f32,
}

/// In the order of `PLACES`.
static WAYS: [Way; 10] = [
    // up over the first dunes, with the great one always in the middle
    Way {
        points: &[[0., 0., 1., 0., 0.], [30., -50., 3., 0., 0.], [95., -20., 7., 0., 1.], [50., 50., 4., 0., 0.]],
        toward: 480.,
        leg: 18.,
    },
    Way {
        points: &[[0., 0., 1., 0., 0.], [-6., -16., 2.6, 4., 0.], [14., 0., 8., 0., -2.], [8., 16., 3., -4., 0.]],
        toward: 900.,
        leg: 15.,
    },
    Way {
        points: &[[0., 0., 1., 0., 0.], [6., 12., 1.8, 3., 0.], [24., 4., 4.5, 0., -1.], [10., -10., 1.6, -5., 0.]],
        toward: 260.,
        leg: 14.,
    },
    // a flight round the ridges
    Way {
        points: &[
            [0., 0., 1., 0., 0.],
            [60., -70., 0.8, 0., 0.],
            [150., -40., 0.55, 0., 4.],
            [140., 60., 0.7, 0., 2.],
            [50., 70., 0.95, 0., 0.],
        ],
        toward: 420.,
        leg: 17.,
    },
    Way {
        points: &[[0., 0., 1., 0., 0.], [9., 0.5, 1.3, 4., 0.], [18., 0., 2.6, 0., -2.], [8., -2., 1.7, -6., 0.]],
        toward: 300.,
        leg: 14.,
    },
    // low over the ripples
    Way {
        points: &[[0., 0., 1., 0., 0.], [1.6, 0.5, 0.6, 0., 2.], [3.4, 0., 1.8, 0., -3.], [1.6, -0.9, 1.2, -4., 0.]],
        toward: 40.,
        leg: 13.,
    },
    Way {
        points: &[[0., 0., 1., 0., 0.], [3., 5., 1.2, 0., 0.], [8., 1., 1.8, 0., 0.], [3., -5., 1.1, 0., 0.]],
        toward: 34.,
        leg: 14.,
    },
    // the width of a hand
    Way {
        points: &[
            [0., 0., 1., 0., 0.],
            [0.006, 0.012, 1.2, 0., 0.],
            [0.02, 0.004, 1.9, 0., -2.],
            [0.008, -0.012, 1.3, 0., 0.],
        ],
        toward: 0.06,
        leg: 12.,
    },
    Way {
        points: &[[0., 0., 1., 0., 0.], [3., 7., 1.3, 0., 0.], [9., 4., 2.6, 0., 0.], [6., -5., 1.7, 0., 0.]],
        toward: 22.,
        leg: 14.,
    },
    // here it goes on by itself (`flights.rs`)
    Way { points: &[[0., 0., 1., 0., 0.]], toward: 400., leg: 24. },
];

impl Way {
    pub fn of(place: usize) -> &'static Self {
        &WAYS[place.min(WAYS.len() - 1)]
    }

    /// How long the round trip takes, in seconds.
    pub fn long(&self) -> f32 {
        self.points.len() as f32 * self.leg
    }

    /// Where we are after so many seconds, on a smooth curve through all points.
    fn at(&self, time: f32) -> Point {
        let n = self.points.len();
        let t = (time / self.leg).rem_euclid(n as f32);
        let (i, t) = (t as usize, t.fract());
        let w = [
            ((-0.5 * t + 1.) * t - 0.5) * t,
            (1.5 * t - 2.5) * t * t + 1.,
            ((-1.5 * t + 2.) * t + 0.5) * t,
            (0.5 * t - 0.5) * t * t,
        ];
        std::array::from_fn(|k| (0..4).map(|j| w[j] * self.points[(i + n - 1 + j) % n][k]).sum())
    }

    /// The same as somebody who stands and looks. `size`: of the picture.
    pub fn stand(&self, p: &Place, time: f32, size: [f32; 2]) -> Stand {
        let [ahead, right, high, turn, pitch] = self.at(time);
        let (s, c) = p.to.to_radians().sin_cos();
        let up = p.up * high.max(0.3);
        // whatever moves us, what we look at stays in the middle
        let round = right.atan2(self.toward - ahead).to_degrees();
        let down = ((up - p.up) / self.toward).atan().to_degrees();
        Stand {
            at: [ahead * c + right * s, ahead * s - right * c],
            up,
            to: p.to + round - turn,
            pitch: fit(p.pitch - down + pitch, size),
        }
    }
}

/// How the camera moves by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Moves {
    #[default]
    Not,
    /// Through the place where we are, for ever.
    Here,
    /// Through one place after the other.
    Tour,
}

/// So long a tour stays at a place, in legs of its way, and so many seconds it takes to go dark and to get light again.
const STAY: f32 = 2.;
const FADE: f32 = 1.1;

/// The film that runs.
#[derive(Default)]
pub struct Film {
    pub moves: Moves,
    time: f32,
    /// What comes now has not been seen yet.
    dark: bool,
}

impl Film {
    /// Begins at the viewpoint.
    pub fn start(&mut self, moves: Moves) {
        *self = Self { moves, ..Default::default() };
    }

    /// Lets time pass at this place. Whether it is time to go to the next one: then `enter` has to follow.
    pub fn step(&mut self, place: usize, dt: f32) -> bool {
        self.time += dt;
        self.moves == Moves::Tour && self.time > Way::of(place).leg * STAY
    }

    /// We are at another place, whose way begins now.
    pub fn enter(&mut self) {
        (self.time, self.dark) = (0., self.moves == Moves::Tour);
    }

    /// Where the camera is now.
    pub fn stand(&self, p: &Place, place: usize, size: [f32; 2]) -> Stand {
        Way::of(place).stand(p, self.time, size)
    }

    /// How much light to show.
    pub fn light(&self, place: usize) -> f32 {
        if self.moves != Moves::Tour {
            return 1.;
        }
        let comes = if self.dark { self.time / FADE } else { 1. };
        let goes = (Way::of(place).leg * STAY - self.time) / FADE;
        let t = comes.min(goes).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::PLACES;

    /// Each way begins at the viewpoint, and goes on without a jolt for ever.
    #[test]
    fn ways_are_smooth() {
        let size = [400., 860.];
        for (i, p) in PLACES.iter().enumerate() {
            let way = Way::of(i);
            let first = way.stand(p, 0., size);
            assert!(first.at == [0.; 2] && (first.up - p.up).abs() < 1e-4 && first.to == p.to, "{}: {first:?}", p.name);
            let step = 1. / 30.;
            let at = |k: i32| way.stand(p, k as f32 * step, size);
            for k in 0..(way.long() * 2. / step) as i32 {
                let [a, b, c] = [at(k), at(k + 1), at(k + 2)];
                let jolt = |f: fn(&Stand) -> f32| (f(&a) - 2. * f(&b) + f(&c)).abs() / step / step;
                let speed = (b.at[0] - a.at[0]).hypot(b.at[1] - a.at[1]) / step;
                assert!(speed < 0.25 * way.toward.sqrt() * way.toward.sqrt().min(4.), "{}: {speed} m/s", p.name);
                assert!(jolt(|s| s.to) < 6. && jolt(|s| s.pitch) < 6., "{} jolts after {} s", p.name, k as f32 * step);
            }
        }
    }
}
