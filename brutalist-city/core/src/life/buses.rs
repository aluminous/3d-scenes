//! Buses pull in at their stops, wait with open doors, and ask to be let out again.

use super::Life;
use super::crowd::{Doing, Id, Walker};
use super::records::lights;
use super::stops::StopId;
use super::traffic::{Car, others};
use crate::clips::Clip;
use crate::fleet::bus::DOOR;
use crate::math::*;
use crate::path::{bus_stop, chunk};

/// Meters from the middle of the road to that of the bay where buses stand.
const BAY: f64 = 6.55;
/// A bus stands this far short of the sign, so that its door is near the queue.
const SHORT: f64 = 1.4;

/// What only buses have to keep in mind.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Service {
    pub stage: Stage,
    /// Where it has to stop next, and where it did so last or found another bus: meters along its way.
    next: Option<f64>,
    done: Option<f64>,
    /// Meters from the middle of the road, while it is not on its lane.
    pub off: Option<f64>,
    /// One of the [`lights`], or none.
    pub signal: u8,
    /// How far the doors are open, 0 to 1.
    pub doors: f64,
}

/// How far a bus is with its stop. Everything else on wheels is always on the road.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Stage {
    #[default]
    Running,
    /// Goes over to the bay. That began `off` meters from the middle of the road and `start` meters before the stop.
    PullingIn {
        off: f64,
        start: f64,
    },
    Standing(Stay),
    /// Has wanted to go on for this many seconds.
    Asking {
        waited: f64,
    },
    /// Goes back to its lane since it stood at `start`.
    PullingOut {
        start: f64,
    },
}

/// How a bus spends its time at a stop, in seconds before it wants to go on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stay {
    whole: f64,
    left: f64,
    /// When the next person gets off, or on once all are off.
    next: f64,
    /// How many still want to get off.
    leaving: i32,
}

impl Life {
    /// One step of a bus on its line. `i`: its place among those that go the same way. Returns the way left to where
    /// it has to stop.
    pub(super) fn serve(&mut self, car: &mut Car, i: usize, dt: f64) -> Option<f64> {
        match car.service.stage {
            Stage::Running => car.approach(self.road(car.way), i),
            Stage::PullingIn { off, start } => {
                let left = car.pull_in(off, start);
                if car.speed < 0.12 && left < 0.8 {
                    self.open_doors(car);
                }
                Some(left)
            }
            Stage::Standing(stay) => {
                self.stand(car, stay, dt);
                Some(0.)
            }
            Stage::Asking { waited } => {
                car.ask(self.road(car.way), i, waited + dt);
                Some(0.)
            }
            Stage::PullingOut { start } => {
                car.pull_out(start);
                None
            }
        }
    }

    fn open_doors(&mut self, car: &mut Car) {
        let leaving = self.rng.int(0, 3);
        let whole = 5.4 + 1.25 * f64::from(leaving) + 2.5 * car.seed;
        car.service.signal = 0;
        car.service.stage = Stage::Standing(Stay { whole, left: whole, next: whole - 1.8, leaving });
    }

    /// People get off, and then those who wait get on, one after another.
    fn stand(&mut self, car: &mut Car, mut stay: Stay, dt: f64) {
        stay.left -= dt;
        let stop = StopId::new(chunk(car.way * (car.next_stop() + SHORT)), -car.way);
        let door = v2(-car.way * (BAY + 1.35), car.way * (car.along + DOOR));
        let boards = |w: &Walker| matches!(w.doing, Doing::Boarding { stop: s, .. } if s == stop) && w.shown > 0.3;
        let someone_boards = self.crowd.iter().any(boards);
        if someone_boards {
            stay.left = stay.left.max(1.1);
        }
        if stay.left < stay.next {
            if stay.leaving > 0 {
                stay.leaving -= 1;
                stay.next -= 1.25;
                self.alight(door, car.way);
            } else if stay.left > 0.9
                && let Some(id) = self.first_in_queue(stop)
            {
                self.board(id, stop, door, car.way);
                stay.next = stay.left - 0.8;
                if stay.next < 1. {
                    // wait a little longer for the next one
                    stay.next += 1.;
                    stay.left += 1.;
                }
            }
        }
        let opening = if stay.left > 0.9 && stay.left < stay.whole - 0.7 { 1.3 } else { -1.3 };
        car.service.doors = (car.service.doors + opening * dt).clamp(0., 1.);
        car.service.stage = Stage::Standing(stay);
        if stay.left < 0. && !someone_boards {
            car.service.doors = 0.;
            car.service.stage = Stage::Asking { waited: -stay.left };
        }
    }

    /// Somebody from the queue goes to the door.
    fn board(&mut self, id: Id, stop: StopId, door: Vec2, way: f64) {
        let curb = v2(-way * 9., door.y + way * 0.1);
        let w = &mut self.crowd[id];
        w.doing = Doing::Boarding { stop, curb: Some(curb), door };
        w.stance = Clip::Stand;
    }

    /// Somebody new appears in the door and goes to the footway.
    fn alight(&mut self, door: Vec2, way: f64) {
        let side = -way;
        let onward = if self.rng.chance(0.5) { 1. } else { -1. };
        let mut w = self.newcomer(side, onward, door.y);
        w.shown = 0.;
        w.off = door.x;
        w.yaw = Some(side * PI / 2.);
        w.speed = 0.7;
        w.doing = Doing::Alighting { to: v2(side * 9.7, door.y + way * self.rng.range(0.5, 2.2)) };
        self.crowd.add(w);
    }
}

impl Car {
    fn next_stop(&self) -> f64 {
        self.service.next.unwrap_or(self.along)
    }

    /// Looks for the next stop, slows down before it, and begins to pull in as soon as nobody is on the cycle track.
    fn approach(&mut self, cars: &[Car], i: usize) -> Option<f64> {
        if self.service.next.is_none() {
            self.find_stop(cars, i);
        }
        let left = self.service.next? - self.along;
        self.service.signal = if left < 50. { lights::RIGHT } else { 0 };
        if left < 36. {
            let is_beside = |u: &Car| {
                // One that stands next to its tail does not count. It may be waiting for people at a crossing, and they
                // for this bus to leave the stripes.
                let behind = if u.speed < 0.1 { -2. } else { 2.4 + u.speed * 1.7 };
                let ahead = 3. + (self.speed - u.speed).max(0.) * 2.;
                u.is_bike() && u.along > self.rear() - behind && u.along < self.front() + ahead
            };
            if others(cars, i).any(is_beside) {
                return Some((left - 26.).max(0.));
            }
            self.service.stage = Stage::PullingIn { off: self.off, start: left.max(12.) };
        }
        (left < 70.).then_some(left)
    }

    /// The next stop that is not too near and that no other bus is bound for.
    fn find_stop(&mut self, cars: &[Car], i: usize) {
        let here = chunk(self.way * self.along);
        for k in 0..3 {
            let Some(z) = bus_stop(here + k * self.way as i32, -self.way) else { continue };
            let stop = self.way * z - SHORT;
            let left = stop - self.along;
            if left <= 34. || left >= 120. || self.service.done == Some(stop) {
                continue;
            }
            let is_taken = others(cars, i)
                .any(|u| u.service.next == Some(stop) && (u.service.stage != Stage::Running || u.along > self.along));
            if is_taken {
                self.service.done = Some(stop);
            } else {
                self.service.next = Some(stop);
                return;
            }
        }
    }

    /// Returns the way left.
    fn pull_in(&mut self, off: f64, start: f64) -> f64 {
        let left = self.next_stop() - self.along;
        self.service.off = Some(lerp(off, BAY, smooth(start, (start * 0.3).min(5.5), left)));
        self.service.signal = lights::RIGHT;
        left
    }

    /// Signals to get out, and goes as soon as nobody comes close from behind.
    fn ask(&mut self, cars: &[Car], i: usize, waited: f64) {
        self.service.signal = lights::LEFT;
        let blocks = |u: &Car| {
            let stands_aside = u.off > 6. && !(u.is_bus() && !matches!(u.service.stage, Stage::Standing(_)));
            let past = u.rear() - self.front();
            if stands_aside || past > 3. + (3. - u.speed).max(0.) {
                return false;
            }
            let v = u.speed;
            let room = if v < 0.15 { 0.1 } else { 1. + v * 0.7 + v * v / 4. };
            self.rear() - u.front() < room
        };
        let is_free = !others(cars, i).any(blocks);
        self.service.stage =
            if is_free && waited > 1.2 { Stage::PullingOut { start: self.along } } else { Stage::Asking { waited } };
    }

    fn pull_out(&mut self, start: f64) {
        let meters = self.along - start;
        self.service.off = Some(lerp(BAY, self.home, smooth(2.5, 27., meters)));
        self.service.signal = if meters < 22. { lights::LEFT } else { 0 };
        if meters > 27.5 {
            self.service = Service { done: self.service.next, signal: self.service.signal, ..Service::default() };
        }
    }
}
