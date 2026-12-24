//! Crossings: people gather at the curb, go over together, and then the road has its turn.

use super::Life;
use super::crowd::{Doing, Walker};
use super::traffic::{Car, Leader};
use crate::math::round;
use crate::path::cross_at;

/// Where crossing number 0 is, and how far it is from one to the next: see [`cross_at`].
const FIRST: f64 = 95.8;
const APART: f64 = 128.;
/// Half the width of the stripes, and how far before them cars stop.
const HALF: f64 = 1.8;
const SHORT: f64 = 1.3;
/// From this far on drivers look at a crossing.
const LOOK_AHEAD: f64 = 75.;
/// Seconds that people have to step out, and that cars have to themselves afterwards.
const WALK: f64 = 3.6;
const DRIVE: f64 = 13.;

/// Whose turn it is at a crossing.
#[derive(Clone, Copy, Debug)]
pub(super) struct Turn {
    crossing: i32,
    /// Since when people have been going over, if they are.
    open: Option<f64>,
    /// When it became the turn of the cars.
    shut: f64,
}

impl Turn {
    /// Whether one may step out, as far as the turns go.
    fn is_inviting(&self, now: f64) -> bool {
        self.open.map_or(now - self.shut > DRIVE, |since| now - since < WALK)
    }

    /// Whether cars have to wait for those at the curb.
    fn is_theirs(&self, now: f64) -> bool {
        self.open.is_some() || now - self.shut > DRIVE
    }
}

impl Life {
    /// Whose turn it is at crossing `n`. As soon as somebody looks when all are across, it is that of the cars.
    fn turn(&mut self, n: i32) -> &mut Turn {
        let i = self.turns.iter().position(|t| t.crossing == n).unwrap_or_else(|| {
            self.turns.push(Turn { crossing: n, open: None, shut: -99. });
            self.turns.len() - 1
        });
        let goes_over = |w: &Walker| matches!(w.doing, Doing::Crossing { crossing, .. } if crossing == n);
        let is_over = self.turns[i].open.is_some_and(|since| self.now - since > WALK);
        if is_over && !self.crowd.iter().any(goes_over) {
            self.turns[i] = Turn { crossing: n, open: None, shut: self.now };
        }
        &mut self.turns[i]
    }

    /// Forgets the crossings that are far from `z`.
    pub(super) fn forget_turns(&mut self, z: f64) {
        self.turns.retain(|t| (t.crossing - nearest_crossing(z)).abs() < 8);
    }

    /// Somebody at the curb looks whether they may cross at `z` now. If they do so, others may follow.
    pub(super) fn may_cross(&mut self, n: i32, z: f64, is_ready: bool) -> bool {
        let now = self.now;
        let goes = self.turn(n).is_inviting(now) && is_ready && self.road_is_clear(n, z);
        if goes {
            self.turn(n).open.get_or_insert(now);
        }
        goes
    }

    /// Everything on wheels has to be far off, to have stopped or to be past.
    fn road_is_clear(&self, n: i32, z: f64) -> bool {
        self.roads.iter().flatten().all(|car| {
            let left = car.way * z - HALF - car.front();
            if car.is_at_stop() || left > 60. || left < -2. * HALF - car.model.length - 0.5 {
                return true;
            }
            // whoever brakes for somebody already may be closer
            let seconds = if car.held_at == Some(n) { 1.6 } else { 5.2 };
            left >= 0. && (car.speed <= 0.9 || left / car.speed >= seconds)
        })
    }

    /// The way left to the stop line of the next crossing, if this car has to wait there.
    pub(super) fn give_way(&mut self, car: &mut Car, leader: Option<&Leader>) -> Option<f64> {
        let n = car.next_crossing();
        let line = car.way * cross_at(n)?;
        let left = line - HALF - SHORT - car.front();
        if left > LOOK_AHEAD {
            return None;
        }
        let now = self.now;
        let is_theirs = self.turn(n).is_theirs(now);
        // nobody stops on the stripes
        let is_full = leader
            .is_some_and(|l| l.speed < 1.6 && l.rear < line + HALF + 1. + car.model.length && l.rear > line - HALF);
        let off = -car.way * car.off;
        if !is_full && !self.crowd.iter().any(|w| w.shown >= 0.3 && is_in_the_way(w, n, off, is_theirs)) {
            return None;
        }
        // too late to brake, unless one is braking already
        let hardest = if car.held_at == Some(n) { 7. } else { 3.4 };
        if car.speed * car.speed / (2. * left.max(0.3)) > hardest {
            return None;
        }
        car.held_at = Some(n);
        Some(left)
    }
}

impl Car {
    /// The first crossing whose stop line is still ahead, or has just been passed by a little.
    fn next_crossing(&self) -> i32 {
        let z = self.way * (self.front() + HALF + SHORT - 1.2);
        let n = (z - FIRST) / APART;
        (if self.way > 0. { n.ceil() } else { n.floor() }) as i32
    }
}

/// The number of the crossing closest to `z`.
pub(super) fn nearest_crossing(z: f64) -> i32 {
    round((z - FIRST) / APART) as i32
}

/// Whether somebody at crossing `n` makes a car wait that drives `off` meters from the middle of the street.
fn is_in_the_way(w: &Walker, n: i32, off: f64, is_theirs: bool) -> bool {
    match w.doing {
        Doing::AtCurb { crossing, waited, .. } => crossing == n && waited > 0.35 && is_theirs,
        Doing::Crossing { crossing, to } => {
            let ahead = if to.x < w.off { w.off - off } else { off - w.off };
            crossing == n && ahead > -1.75
        }
        _ => false,
    }
}
