//! The way a slide takes through the air.

use crate::math::*;

/// A place on it, and which way it goes on there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub at: V3,
    pub way: V3,
}

/// One step for every tile of the way.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub steps: Vec<Step>,
    /// Which way it goes on at its end: to the right from `-z`, and up.
    turn: f64,
    up: f64,
}

/// How much of a bend it takes to go into it, and as much to get out again.
const SOFT: f64 = 0.22;

impl Track {
    pub fn new(at: V3, turn: f64, up: f64) -> Self {
        Self { steps: vec![Step { at, way: ahead(turn, up) }], turn, up }
    }
    /// Goes on for so many tiles. Meanwhile it turns `by` to the right, and to the height `up`.
    pub fn on(&mut self, long: i32, by: f64, up: f64) -> &mut Self {
        let (turn, was) = (self.turn, self.up);
        // how far a bend has turned that begins and ends softly
        let bent = |x: f64| {
            let part = |x: f64| x * x / (2. * SOFT);
            let whole = match x {
                x if x < SOFT => part(x),
                x if x > 1. - SOFT => 1. - SOFT - part(1. - x),
                x => x - SOFT / 2.,
            };
            whole / (1. - SOFT)
        };
        let way = |x: f64| ahead(turn + by * bent(x), mix(was, up, sstep(0., 1., x)));
        for i in 0..long {
            const FINE: i32 = 4;
            let mut at = self.end().at;
            for k in 0..FINE {
                let x = (f64::from(i) + (f64::from(k) + 0.5) / f64::from(FINE)) / f64::from(long);
                at = add(at, mul(way(x), 1. / f64::from(FINE)));
            }
            self.steps.push(Step { at, way: way(f64::from(i + 1) / f64::from(long)) });
        }
        (self.turn, self.up) = (turn + by, up);
        self
    }
    /// The narrowest bend of a piece like this.
    pub fn radius(long: i32, by: f64) -> f64 {
        f64::from(long) * (1. - SOFT) / by.abs()
    }
    pub fn end(&self) -> Step {
        self.steps[self.steps.len() - 1]
    }
    pub fn long(&self) -> f64 {
        (self.steps.len() - 1) as f64
    }
    /// The same way in the other direction.
    pub fn back(&self) -> Self {
        let steps: Vec<_> = self.steps.iter().rev().map(|s| Step { at: s.at, way: mul(s.way, -1.) }).collect();
        let [turn, up] = turns(steps[steps.len() - 1].way);
        Self { steps, turn, up }
    }
    /// The same way somewhere else.
    pub fn moved(&self, at: impl Fn(V3) -> V3, way: impl Fn(V3) -> V3) -> Self {
        let steps: Vec<_> = self.steps.iter().map(|s| Step { at: at(s.at), way: way(s.way) }).collect();
        let [turn, up] = turns(steps[steps.len() - 1].way);
        Self { steps, turn, up }
    }
    /// How far a curve from one step to another strays from the way between them.
    pub fn strays(&self, from: usize, to: usize) -> f64 {
        let (a, b) = (self.steps[from], self.steps[to]);
        let part = |i: usize| (i - from) as f64 / (to - from) as f64;
        let far = |i| len(sub(curve([a.at, b.at], [a.way, b.way], part(i)), self.steps[i].at));
        (from + 1..to).map(far).fold(0., f64::max)
    }
    /// The same way so many tiles farther along `x`.
    pub fn aside(&self, by: f64) -> Self {
        self.moved(|p| add(p, [by, 0., 0.]), |w| w)
    }
    /// The place `s` tiles along it. Beyond its ends it goes on straight.
    pub fn at(&self, s: f64) -> Step {
        let last = self.steps.len() - 1;
        let i = clamp(s.floor(), 0., last.max(1) as f64 - 1.) as usize;
        let (a, b) = (self.steps[i], self.steps[(i + 1).min(last)]);
        let t = s - i as f64;
        if t < 0. {
            return Step { at: add(a.at, mul(a.way, t)), way: a.way };
        }
        if t > 1. {
            return Step { at: add(b.at, mul(b.way, t - 1.)), way: b.way };
        }
        Step { at: curve([a.at, b.at], [a.way, b.way], t), way: norm(lerp(a.way, b.way, t)) }
    }
}

/// From one place to another. It leaves along the first of two ways and arrives along the other one.
pub fn curve([a, b]: [V3; 2], [from, to]: [V3; 2], t: f64) -> V3 {
    let long = len(sub(b, a));
    let (t2, t3) = (t * t, t * t * t);
    let ways = add(mul(from, (t3 - 2. * t2 + t) * long), mul(to, (t3 - t2) * long));
    add(add(mul(a, 2. * t3 - 3. * t2 + 1.), mul(b, 3. * t2 - 2. * t3)), ways)
}

/// To the right and up for whoever goes this way. It never goes straight up or down.
pub fn sides(way: V3) -> [V3; 2] {
    let right = norm(cross(way, [0., 1., 0.]));
    [right, cross(right, way)]
}

/// The steepness for which `make` ends at this height, if there is one between `least` and `most`.
pub fn ending_at(height: f64, [mut least, mut most]: [f64; 2], make: impl Fn(f64) -> Track) -> Track {
    for _ in 0..24 {
        let mid = (least + most) / 2.;
        if make(mid).end().at[1] < height {
            least = mid;
        } else {
            most = mid;
        }
    }
    make((least + most) / 2.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_turn_ends_above_where_it_began() {
        let make = |up: f64| {
            let mut t = Track::new([5., 7., 9.], 0.3, 0.16);
            t.on(100, TAU, up).on(20, 0., up);
            t
        };
        let t = ending_at(30., [0.05, 1.], make);
        assert!((t.end().at[1] - 30.).abs() < 0.01, "{:?}", t.end());
        assert_eq!(t.long(), 120.);
        // no step is longer than a tile, and it never bends more than it says
        let least = Track::radius(100, TAU);
        for i in 1..t.steps.len() {
            let (a, b) = (t.steps[i - 1], t.steps[i]);
            assert!((len(sub(a.at, b.at)) - 1.).abs() < 0.01);
            assert!(dot(a.way, b.way).min(1.).acos() < 1.25 / least, "{i}");
            // half a step is on the way, too
            let mid = t.at(i as f64 - 0.5);
            assert!((len(sub(mid.at, a.at)) - 0.5).abs() < 0.01);
        }
        let back = t.back();
        assert_eq!(back.at(0.).at, t.end().at);
        assert!(len(sub(back.at(back.long() + 3.).at, add([5., 7., 9.], mul(ahead(0.3, 0.16), -3.)))) < 1e-9);
    }
}
