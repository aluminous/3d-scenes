//! What cyclists do differently from everybody else on wheels: they keep to their track, and pull out of it to pass
//! others.

use super::traffic::{Car, Leader, others};
use crate::path::road_y;

/// Where they ride while they pass others: meters from the middle of the road.
const PASSING: f64 = 3.86;

impl Car {
    /// Whether they set out to pass the one ahead.
    pub fn notice(&mut self, leader: Option<&Leader>) {
        let passes = |l: &Leader| l.is_bike && self.cruise > l.speed + 0.3 && l.gap < 13. && l.speed > 1.;
        if leader.is_some_and(passes) {
            self.passing = 1.6;
        }
    }

    /// Uphill is slow, downhill is fast.
    pub fn effort(&self) -> f64 {
        let climb = road_y(self.way * (self.along + 6.)) - road_y(self.way * self.along);
        if climb > 0.15 {
            0.72
        } else if climb < -0.15 {
            1.2
        } else {
            1.
        }
    }

    /// Keeps to the track, or beside it to pass others. `cars`: everybody going this way, with this one at place `i`.
    pub fn ride(&mut self, cars: &[Car], i: usize, dt: f64) {
        self.passing = (self.passing - dt).max(0.);
        let is_beside = |u: &Car| {
            let ahead = u.along - self.along;
            let reach = if self.cruise > u.speed + 0.3 { 13. } else { 2.7 };
            u.is_bike() && u.off > self.off + 0.1 && ahead > -2.7 && ahead < reach
        };
        if self.passing > 0. && others(cars, i).any(is_beside) {
            self.passing = self.passing.max(0.5);
        }
        let off =
            if self.passing > 0. { PASSING } else { self.home + 0.10 * (self.along * 0.13 + self.seed * 40.).sin() };
        self.drift(off, 1.2, 0.12, dt);
        let foot_down = if self.speed < 0.5 && self.push < 0.2 { 3.2 } else { -3.2 };
        self.standing = (self.standing + foot_down * dt).clamp(0., 1.);
    }
}
