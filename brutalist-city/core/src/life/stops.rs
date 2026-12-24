//! Bus stops: who waits there, and where.

use super::arrivals::MARGIN;
use super::crowd::{Doing, Id, Walker};
use super::{BOTH, Life};
use crate::clips::Clip;
use crate::math::*;
use crate::path::{bus_stop, chunk};

/// A place where buses stop: one side of a chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct StopId(i32);

impl StopId {
    pub fn new(chunk: i32, side: f64) -> Self {
        Self(chunk * 2 + i32::from(side > 0.))
    }

    pub fn side(self) -> f64 {
        if self.0 & 1 == 1 { 1. } else { -1. }
    }
}

/// A stop where people may be waiting, and how far along the street it is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stop {
    pub id: StopId,
    pub z: f64,
}

impl Stop {
    /// Place `slot` of the queue: a line along the curb, back from where the door of the bus will be.
    pub fn place(&self, slot: usize) -> Vec2 {
        let (side, k) = (self.id.side(), slot as f64);
        let off = 9.05 + 0.13 * (k * 2.4 + f64::from(self.id.0)).sin();
        v2(side * off, self.z - side * (1.5 - 0.92 * k))
    }
}

impl Life {
    /// Forgets the stops that are well outside the window from `from` to `to`, and lets some people wait at every new
    /// one.
    pub(super) fn tend_stops(&mut self, from: f64, to: f64) {
        self.stops.retain(|s| s.z >= from - MARGIN && s.z <= to + MARGIN);
        for i in chunk(from)..=chunk(to) {
            for side in BOTH {
                let id = StopId::new(i, side);
                if self.stops.iter().any(|s| s.id == id) {
                    continue;
                }
                if let Some(z) = bus_stop(i, side).filter(|&z| z >= from && z <= to) {
                    let stop = Stop { id, z };
                    self.stops.push(stop);
                    self.start_queue(stop);
                }
            }
        }
    }

    fn start_queue(&mut self, stop: Stop) {
        for slot in 0..self.rng.int(1, 4) as usize {
            let mut w = self.newcomer(stop.id.side(), 1., stop.z);
            let place = stop.place(slot);
            (w.off, w.z) = (place.x, place.y);
            (w.still, w.speed) = (1., 0.);
            w.yaw = Some(self.queue_up(&mut w, stop.id, slot));
            w.rank *= 0.8;
            self.crowd.add(w);
        }
    }

    /// Somebody takes their place in the queue. Returns which way they turn: to the road, or to where the bus comes
    /// from.
    pub(super) fn queue_up(&mut self, w: &mut Walker, stop: StopId, slot: usize) -> f64 {
        let side = stop.side();
        let face = if self.rng.chance(0.55) {
            -side * PI / 2. + self.rng.range(-0.2, 0.95)
        } else {
            (if side > 0. { PI } else { 0. }) + self.rng.range(-0.35, 0.35)
        };
        w.doing = Doing::Queuing { stop, slot, face };
        w.stance = self.rng.pick(&[Clip::Wait, Clip::Stand, Clip::Stand, Clip::Listen]);
        face
    }

    /// The first place that nobody has taken. `taken`: which one somebody has.
    pub(super) fn free_slot(&self, taken: impl Fn(&Walker) -> Option<usize>) -> usize {
        let is_free = |slot: &usize| !self.crowd.leaders().any(|w| taken(w) == Some(*slot));
        (0..).find(is_free).expect("fewer people than places")
    }

    /// Whoever is first in the queue at a stop.
    pub(super) fn first_in_queue(&self, stop: StopId) -> Option<Id> {
        let slot = |id: Id| match self.crowd[id].doing {
            Doing::Queuing { stop: s, slot, .. } if s == stop => Some(slot),
            _ => None,
        };
        self.crowd.ids().filter(|&id| slot(id).is_some()).min_by_key(|&id| slot(id))
    }
}
