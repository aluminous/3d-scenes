//! Whoever flies goes a way that is known beforehand. So it is known, too, which rocks will be in the picture, how near they
//! will be then, and by when each has to be broken as finely as that takes. Before, walls got finer while one was passing them.
//! Whoever goes where they like will do so for some seconds more, as far as anybody can tell.

use crate::lens::{dot, V3};

/// So many seconds of the way ahead are looked at, at most, and so many if it is only a guess.
const AHEAD: f32 = 60.;
const GUESS: usize = 5;
/// Nobody who steers goes faster than so many meters a second. Whoever leaps does, but needs nothing of what lies between.
const FAST: f32 = 90.;
/// What is needed sooner than this comes before what is only a little too coarse.
pub const SOON: f32 = 8.;

/// Where an eye is, and the edges of its picture (`Lens::planes`).
#[derive(Clone, Copy, Debug)]
pub struct Gaze {
    pub eye: V3,
    pub planes: [V3; 4],
}

impl Gaze {
    /// Whether a box reaches into the picture, or comes at least so close to it.
    pub fn catches(&self, middle: V3, half: V3, near: f32) -> bool {
        let far = |n: &V3| (0..3).map(|k| n[k] * (middle[k] - self.eye[k]) + n[k].abs() * half[k]).sum::<f32>();
        self.planes.iter().all(|n| far(n) > -near)
    }
}

/// A way that somebody goes: which second it is, and what they see by any other one, as far as anybody knows.
pub struct Way<'a> {
    pub now: f32,
    pub at: &'a dyn Fn(f32) -> Option<Gaze>,
}

/// A rock that is needed in a certain kind, from one second to another.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Want {
    from: f32,
    to: f32,
    rock: usize,
    kind: usize,
}

/// Somebody who goes where they like: where their eye was in the last picture, how many meters a second it moves, and the next
/// list of what they will need, for so many seconds until now.
#[derive(Default)]
struct Free {
    was: V3,
    speed: V3,
    list: Vec<Want>,
    done: usize,
}

/// All that the next seconds take, in the order in which they take it.
#[derive(Default)]
pub struct Wants {
    all: Vec<Want>,
    /// Which second it is, and the first one that has not been looked at.
    now: f32,
    next: f32,
    free: Option<Free>,
}

impl Wants {
    /// Looks at one more second of the way, if that is known. `seen`: which rocks somebody sees there, and in which kind they
    /// should be. Returns whether there is anything new.
    pub fn look<I: Iterator<Item = (usize, usize)>>(&mut self, way: &Way, seen: impl FnOnce(Gaze) -> I) -> bool {
        (self.now, self.free) = (way.now, None);
        self.all.retain(|w| w.to >= way.now - 1.);
        if !(way.now - 1. ..=way.now + AHEAD).contains(&self.next) {
            if self.next > way.now {
                return false;
            }
            // somebody has leapt ahead
            self.next = way.now;
        }
        let Some(gaze) = (way.at)(self.next) else { return false };
        let before = self.all.len();
        for (rock, kind) in seen(gaze) {
            match self.all.iter_mut().find(|w| (w.rock, w.kind) == (rock, kind)) {
                Some(w) => w.to = self.next,
                None => self.all.push(Want { from: self.next, to: self.next, rock, kind }),
            }
        }
        self.next += 1.;
        self.all.len() > before
    }

    /// The same for somebody who may go anywhere, as if they went on like that: the list is made anew all the time, one second of
    /// it with each call. For it, now is always second 0. `rests`: there is nothing to do as long as nobody moves.
    pub fn guess<I: Iterator<Item = (usize, usize)>>(
        &mut self,
        gaze: &Gaze,
        dt: f32,
        rests: bool,
        seen: impl FnOnce(Gaze) -> I,
    ) -> bool {
        self.now = 0.;
        let Free { was, speed, list, done } =
            self.free.get_or_insert_with(|| Free { was: gaze.eye, ..Free::default() });
        if dt > 0. {
            let to = [0, 1, 2].map(|k| (gaze.eye[k] - was[k]) / dt);
            let share = (1. - (-5. * dt).exp()) * FAST / dot(to, to).sqrt().max(FAST);
            *speed = [0, 1, 2].map(|k| speed[k] + share * (to[k] - speed[k]));
        }
        *was = gaze.eye;
        if rests && dot(*speed, *speed) < 0.1 {
            return false;
        }
        let from = *done as f32;
        for (rock, kind) in seen(Gaze { eye: [0, 1, 2].map(|k| gaze.eye[k] + from * speed[k]), ..*gaze }) {
            if !list.iter().any(|w| (w.rock, w.kind) == (rock, kind)) {
                list.push(Want { from, to: from, rock, kind });
            }
        }
        *done += 1;
        if *done <= GUESS {
            return false;
        }
        *done = 0;
        std::mem::swap(&mut self.all, list);
        let new = self.all.iter().any(|w| !list.iter().any(|b| (b.rock, b.kind) == (w.rock, w.kind)));
        list.clear();
        new
    }

    /// Whether anybody may turn round at any time.
    pub fn free(&self) -> bool {
        self.free.is_some()
    }

    /// Which rock will be needed first, and in which kind, that is not `there` yet; and in how many seconds.
    pub fn first(&self, there: impl Fn(usize, usize) -> bool) -> Option<(usize, usize, f32)> {
        let w = self.all.iter().find(|w| !there(w.rock, w.kind))?;
        Some((w.rock, w.kind, w.from - self.now))
    }

    /// How much has to be done each second for all of it to be there in time. `left`: how much one rock still takes in a kind.
    pub fn rate(&self, left: impl Fn(usize, usize) -> f32) -> f32 {
        let mut sum = 0.;
        let each = self.all.iter().map(|w| {
            sum += left(w.rock, w.kind);
            // it may have come into the picture up to a second before
            sum / (w.from - 1. - self.now).max(0.5)
        });
        each.fold(0., f32::max)
    }

    /// Whether this rock will still be needed in this kind, or in one that this can stand in for.
    pub fn keeps(&self, rock: usize, kind: usize) -> bool {
        self.all.iter().any(|w| w.rock == rock && w.kind <= kind + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gaze(x: f32) -> Gaze {
        Gaze { eye: [x, 0., 0.], planes: [[0.; 3]; 4] }
    }

    #[test]
    fn what_comes_first_is_wanted_first() {
        // rock 7 is in the picture from second 20 to 30, and rock 3 from second 5 on, ever nearer
        let seen = |g: Gaze| {
            let t = g.eye[0];
            let near = (t >= 5.).then_some((3, if t < 12. { 1 } else { 0 }));
            near.into_iter().chain((20. ..=30.).contains(&t).then_some((7, 2)))
        };
        let mut wants = Wants::default();
        for _ in 0..100 {
            wants.look(&Way { now: 0., at: &|t| (t < 40.).then(|| gaze(t)) }, seen);
        }
        assert!(!wants.free());
        assert_eq!(wants.first(|_, _| false), Some((3, 1, 5.)));
        assert_eq!(wants.first(|r, k| (r, k) == (3, 1)), Some((3, 0, 12.)));
        assert_eq!(wants.first(|r, _| r == 3), Some((7, 2, 20.)));
        assert!(wants.keeps(7, 2) && wants.keeps(7, 1) && !wants.keeps(7, 0) && !wants.keeps(4, 0));
        // 8 pieces within 4 seconds are less in a hurry than 88 within 11, and these less than 288 within 19
        assert_eq!(wants.rate(|r, k| if r == 7 { 200. } else { [80., 8.][k] }), 288. / 19.);
        assert_eq!(wants.rate(|r, k| if r == 7 { 0. } else { [80., 8.][k] }), 88. / 11.);
        // what is over is forgotten, and whoever leaps ahead begins there
        wants.look(&Way { now: 35., at: &|_| None }, seen);
        assert!(!wants.keeps(7, 2) && wants.keeps(3, 0));
        wants.look(&Way { now: 200., at: &|t| Some(gaze(t - 175.)) }, seen);
        assert_eq!(wants.first(|_, _| false), Some((3, 0, 0.)));
    }

    /// Nobody knows where somebody goes who steers, but for some seconds it will be on and on.
    #[test]
    fn a_way_that_nobody_knows_is_guessed() {
        // from 100 m on rock 3 has to be finer. Rock 7 is in the picture from 180 m on, and rock 9 from 300 m on
        let seen = |g: Gaze| {
            let x = g.eye[0];
            let far = [(180., (7, 2)), (300., (9, 0))].into_iter().filter(move |(from, _)| x >= *from);
            std::iter::once((3, usize::from(x < 100.))).chain(far.map(|f| f.1))
        };
        let mut wants = Wants::default();
        let mut goes = |from: f32, speed: f32, seconds: f32, rests: bool| {
            const STEP: f32 = 1. / 60.;
            let mut new = 0;
            for k in 0..(seconds / STEP) as usize {
                new += usize::from(wants.guess(&gaze(from + k as f32 * STEP * speed), STEP, rests, seen));
            }
            let mut there = vec![];
            while let Some((rock, kind, wait)) =
                wants.first(|r, k| there.iter().any(|t: &(_, _, _)| (t.0, t.1) == (r, k)))
            {
                there.push((rock, kind, wait));
            }
            assert!(wants.free());
            (there, new)
        };
        // whoever stands needs what they see, and whoever goes 40 m a second to 80 m needs what they see up to 280 m
        assert_eq!(goes(0., 0., 1., false), (vec![(3, 1, 0.)], 1));
        assert_eq!(goes(0., 40., 2., false).0, [(3, 1, 0.), (3, 0, 1.), (7, 2, 3.)]);
        // then they stop there, and look at nothing any more. But they still may go on
        assert_eq!(goes(80., 0., 3., true).0, [(3, 1, 0.)]);
        assert_eq!(goes(80., 0., 3., true), (vec![(3, 1, 0.)], 0));
        assert_eq!(goes(80., 40., 1., true).0, [(3, 0, 0.), (7, 2, 2.), (9, 0, 5.)]);
        // whoever is somewhere else all at once does not go there
        let (there, _) = goes(-1000., 0., 0.2, false);
        assert_eq!(there, [(3, 1, 0.)]);
    }
}
