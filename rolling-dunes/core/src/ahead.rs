//! Whoever flies goes a way that is known beforehand. So it is known, too, which rocks will be in the picture, how near they
//! will be then, and by when each has to be broken as finely as that takes. Before, walls got finer while one was passing them.

use crate::lens::V3;

/// So many seconds of the way ahead are looked at, at most.
const AHEAD: f32 = 60.;
/// What is needed sooner than this comes before anything else.
const SOON: f32 = 8.;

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

/// All that the next seconds take, in the order in which they take it.
#[derive(Default)]
pub struct Wants {
    all: Vec<Want>,
    /// The first second that has not been looked at.
    next: f32,
}

impl Wants {
    /// Looks at one more second of the way, if that is known. `seen`: which rocks somebody sees there, and in which kind they
    /// should be. Returns whether there is anything new.
    pub fn look<I: Iterator<Item = (usize, usize)>>(&mut self, way: &Way, seen: impl FnOnce(Gaze) -> I) -> bool {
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

    /// Which rock will be needed first, and in which kind, that is not `there` yet; and whether that is soon.
    pub fn first(&self, now: f32, there: impl Fn(usize, usize) -> bool) -> Option<(usize, usize, bool)> {
        let w = self.all.iter().find(|w| !there(w.rock, w.kind))?;
        Some((w.rock, w.kind, w.from < now + SOON))
    }

    /// How much has to be done each second for all of it to be there in time. `left`: how much one rock still takes in a kind.
    pub fn rate(&self, now: f32, left: impl Fn(usize, usize) -> f32) -> f32 {
        let mut sum = 0.;
        let each = self.all.iter().map(|w| {
            sum += left(w.rock, w.kind);
            // it may have come into the picture up to a second before
            sum / (w.from - 1. - now).max(0.5)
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

    #[test]
    fn what_comes_first_is_wanted_first() {
        let gaze = |t: f32| Gaze { eye: [t, 0., 0.], planes: [[0.; 3]; 4] };
        // rock 7 is in the picture from second 20 to 30, and rock 3 from second 5 on, ever nearer
        let seen = |g: Gaze| {
            let t = g.eye[0];
            let near = (t >= 5.).then_some((3, if t < 12. { 1 } else { 0 }));
            near.into_iter().chain((20. ..=30.).contains(&t).then_some((7, 2)))
        };
        let mut wants = Wants::default();
        for k in 0..100 {
            wants.look(&Way { now: k as f32 / 60., at: &|t| (t < 40.).then(|| gaze(t)) }, seen);
        }
        assert_eq!(wants.first(0., |_, _| false), Some((3, 1, true)));
        assert_eq!(wants.first(0., |r, k| (r, k) == (3, 1)), Some((3, 0, false)));
        assert_eq!(wants.first(0., |r, _| r == 3), Some((7, 2, false)));
        assert!(wants.keeps(7, 2) && wants.keeps(7, 1) && !wants.keeps(7, 0) && !wants.keeps(4, 0));
        // 8 pieces within 4 seconds are less in a hurry than 88 within 11, and these less than 288 within 19
        assert_eq!(wants.rate(0., |r, k| if r == 7 { 200. } else { [80., 8.][k] }), 288. / 19.);
        assert_eq!(wants.rate(0., |r, k| if r == 7 { 0. } else { [80., 8.][k] }), 88. / 11.);
        // what is over is forgotten, and whoever leaps ahead begins there
        wants.look(&Way { now: 35., at: &|_| None }, seen);
        assert!(!wants.keeps(7, 2) && wants.keeps(3, 0));
        wants.look(&Way { now: 200., at: &|t| Some(gaze(t - 175.)) }, seen);
        assert_eq!(wants.first(200., |_, _| false), Some((3, 0, true)));
    }
}
