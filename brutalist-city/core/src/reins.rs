//! What a hand does with the camera beyond turning it: its lens, a step to the side, and the pace along the avenue. The route
//! itself stays as it is, because it threads bridges and halls.

use controls::Moves;

/// How far the view turns, in radians, when a hand drags over the shorter side of the picture.
pub const TURN: f64 = 2.4;
/// Seconds that it takes from standing still to the fastest pace.
const PICKING_UP: f64 = 4.;
/// How much faster it goes in a hurry.
const HURRY: f64 = 2.;
/// How much wider and closer than usual the lens can get.
const LENS: [f64; 2] = [0.7, 2.5];

/// A thumb on a stick never goes quite straight: what is little beside the other direction is not meant.
fn meant(it: f32, other: f32) -> f64 {
    if it.abs() < 0.35 * other.abs() { 0. } else { f64::from(it) }
}

#[derive(Clone, Copy, Debug)]
pub struct Reins {
    /// How far to the right, from -1 to 1 of the room there is, how fast it goes there, and how fast it should.
    side: f64,
    slide: f64,
    wanted_slide: f64,
    /// How much closer everything looks, and how much closer it should.
    closer: f64,
    wanted_closer: f64,
    hurry: bool,
    pause: bool,
}

impl Default for Reins {
    fn default() -> Self {
        Self { side: 0., slide: 0., wanted_slide: 0., closer: 1., wanted_closer: 1., hurry: false, pause: false }
    }
}

impl Reins {
    pub fn take(&mut self, moves: &Moves) {
        let [right, ahead] = moves.walk;
        self.wanted_slide = meant(right, ahead);
        self.hurry = moves.run != 0 && ahead == 0.;
        self.pause = moves.pause != 0;
        self.wanted_closer = (self.wanted_closer * f64::from(moves.zoom)).clamp(LENS[0], LENS[1]);
    }

    /// Eases everything towards where it should be.
    pub fn follow(&mut self, dt: f64) {
        self.slide += (self.wanted_slide - self.slide) * (1. - (-dt * 8.).exp());
        self.side = (self.side + self.slide * dt * 1.2).clamp(-1., 1.);
        self.closer *= (self.wanted_closer / self.closer).powf(1. - (-dt * 10.).exp());
    }

    /// Everything stands still, but one can look around.
    pub fn paused(&self) -> bool {
        self.pause
    }

    pub fn side(&self) -> f64 {
        self.side
    }

    pub fn closer(&self) -> f64 {
        self.closer
    }

    /// What the lens makes of the usual angle from the lower to the upper edge of the picture.
    pub fn angle(&self, usual: f64) -> f64 {
        if self.closer == 1. { usual } else { 2. * ((usual / 2.).tan() / self.closer).atan() }
    }

    /// The pace while a hand asks for more haste, `most` at most.
    pub fn hurried(&self, pace: f64, most: f64) -> f64 {
        if self.hurry { (pace * HURRY).min(most) } else { pace }
    }
}

/// The pace after `dt` seconds in which a hand asked for more or less of it. It stays where it is let go. `speed`: how fast it
/// really goes just now, as somebody who hurries already does not want to slow down first.
pub fn paced(pace: f64, speed: f64, most: f64, moves: &Moves, dt: f64) -> f64 {
    let ahead = meant(moves.walk[1], moves.walk[0]);
    if ahead == 0. {
        return pace;
    }
    let (from, haste) = match moves.run != 0 {
        true if ahead > 0. => (pace.max(speed), HURRY),
        true => (pace, HURRY),
        false => (pace, 1.),
    };
    (from + ahead * haste * most / PICKING_UP * dt).clamp(0., most)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1. / 60.;

    fn walk(right: f32, ahead: f32, run: u32) -> Moves {
        Moves { on: 1, walk: [right, ahead], run, ..Default::default() }
    }

    #[test]
    fn the_pace_stays_where_it_is_let_go() {
        let held = |mut pace: f64, moves: Moves, seconds: f64| {
            for _ in 0..(seconds / DT) as usize {
                pace = paced(pace, pace, 60., &moves, DT);
            }
            pace
        };
        let faster = held(12., walk(0., 1., 0), 1.);
        assert!((faster - 27.).abs() < 0.5, "{faster}");
        assert_eq!(held(faster, walk(0., 0., 0), 5.), faster);
        assert_eq!(held(faster, walk(0., -1., 0), 9.), 0., "it stops and does not go back");
        assert_eq!(held(12., walk(0., 1., 1), 9.), 60.);
        assert_eq!(held(12., walk(1., 0.2, 1), 1.), 12., "a thumb that goes to the side changes nothing");
    }

    #[test]
    fn a_hurry_passes() {
        let mut reins = Reins::default();
        reins.take(&walk(0., 0., 1));
        assert_eq!((reins.hurried(12., 60.), reins.hurried(50., 60.), reins.hurried(0., 60.)), (24., 60., 0.));
        // whoever hurries and then asks for more does not get slower
        assert!(paced(12., 24., 60., &walk(0., 1., 1), DT) > 24.);
        reins.take(&walk(0., 0., 0));
        assert_eq!(reins.hurried(12., 60.), 12.);
    }

    #[test]
    fn a_step_aside_has_an_end_and_is_kept() {
        let mut reins = Reins::default();
        reins.take(&walk(1., 0., 0));
        (0..300).for_each(|_| reins.follow(DT));
        assert_eq!(reins.side(), 1.);
        reins.take(&walk(-1., 0., 0));
        (0..30).for_each(|_| reins.follow(DT));
        reins.take(&walk(0., 0., 0));
        (0..60).for_each(|_| reins.follow(DT));
        let side = reins.side();
        assert!((0.1..0.9).contains(&side), "{side}");
        (0..300).for_each(|_| reins.follow(DT));
        assert!((reins.side() - side).abs() < 0.01);
    }

    #[test]
    fn the_lens_has_limits_and_is_exactly_as_usual_until_touched() {
        let mut reins = Reins::default();
        reins.take(&Moves::default());
        reins.follow(DT);
        assert_eq!(reins.angle(0.98), 0.98);
        for (zoom, closer) in [(1.5, LENS[1]), (0.5, LENS[0])] {
            for _ in 0..200 {
                reins.take(&Moves { zoom, ..Default::default() });
                reins.follow(DT);
            }
            assert!((reins.closer() - closer).abs() < 1e-3);
            assert!(((0.49_f64).tan() / (reins.angle(0.98) / 2.).tan() - closer).abs() < 1e-3);
        }
    }
}
