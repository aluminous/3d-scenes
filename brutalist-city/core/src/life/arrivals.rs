//! New arrivals at both ends of the window, so that wherever the camera is there are as many as there should be.

use super::crowd::Walker;
use super::traffic::{Car, any_vehicle};
use super::{BOTH, Life};
use crate::fleet::{BIKE, FLEET};
use crate::math::*;

/// How far behind the camera and ahead of it everybody is simulated.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reach {
    cars: [f64; 2],
    bikes: [f64; 2],
    people: [f64; 2],
}

impl Reach {
    /// `few`: 1, or less for a shorter reach.
    pub fn new(few: f64) -> Self {
        let fewer_people = if few < 1. { 0.75 } else { 1. };
        Self { cars: [-220., 640. * few], bikes: [-110., 230. * few], people: [-56., 158. * fewer_people] }
    }
}

/// What has to be kept in mind to go on with the arrivals.
#[derive(Clone, Debug, Default)]
pub(super) struct Arrivals {
    /// For each way along the avenue, that of the cars and that of the bicycles.
    rows: [[Option<Row>; 2]; 2],
    due: [Option<Due>; GATES.len()],
    /// Where the window was a step ago, and when.
    last: Option<(f64, f64)>,
}

/// The vehicles that follow each other on one way.
#[derive(Clone, Copy, Debug)]
struct Row {
    rear: End,
    front: End,
}

/// One end of such a row.
#[derive(Clone, Copy, Debug)]
struct End {
    /// The distance to the next one that comes.
    gap: f64,
    /// Whoever has just left the window here goes on in thought, so that the next one follows at the right distance and
    /// nobody appears in the middle.
    ghost: Option<Ghost>,
}

#[derive(Clone, Copy, Debug)]
struct Ghost {
    /// Its end on the side of the window.
    along: f64,
    speed: f64,
}

/// Where people come from: the side of the street, the way they go, and the end of the window.
const GATES: [[f64; 3]; 8] = [
    [1., 1., -1.],
    [1., 1., 1.],
    [1., -1., -1.],
    [1., -1., 1.],
    [-1., 1., -1.],
    [-1., 1., 1.],
    [-1., -1., -1.],
    [-1., -1., 1.],
];

/// Somebody comes in as soon as there is `enough`.
#[derive(Clone, Copy, Debug)]
struct Due {
    so_far: f64,
    enough: f64,
}

/// A random number, mostly around one half and now and then up to 3.5.
fn rarely_much(rng: &mut Rng) -> f64 {
    -(1. - rng.unit() * 0.97).ln()
}

impl Life {
    /// People for a window that is still empty.
    pub(super) fn fill(&mut self, z: f64) {
        let [from, to] = self.reach.people;
        for side in BOTH {
            for _ in 0..((to - from) * 0.17).ceil() as usize {
                let way = if self.rng.chance(0.5) { 1. } else { -1. };
                let at = z + self.rng.range(from, to);
                self.passer_by(side, way, at, 1.);
            }
        }
        self.arrive(z, 0.);
    }

    /// One step of all who come and go. `z`: where the camera is.
    pub(super) fn arrive(&mut self, z: f64, dt: f64) {
        for road in 0..BOTH.len() {
            for is_bike in [false, true] {
                self.vehicles_arrive(road, is_bike, z, dt);
            }
        }
        let [from, to] = self.reach.people.map(|v| z + v);
        let viewer = self.viewer;
        let leaves = |w: &Walker| w.z < from - 6. || w.z > to + 6. || w.is_gone() && w.shown <= 0.02;
        self.crowd.remove(|id, w| viewer != Some(id) && leaves(w));
        self.people_arrive(z);
        self.tend_stops(from, to);
        self.forget_turns(z);
    }

    fn vehicles_arrive(&mut self, road: usize, is_bike: bool, z: f64, dt: f64) {
        let [back, ahead] = if is_bike { self.reach.bikes } else { self.reach.cars };
        let [from, to] = if BOTH[road] > 0. { [z + back, z + ahead] } else { [-z - ahead, -z - back] };
        let mut row = match self.arrivals.rows[road][usize::from(is_bike)] {
            Some(row) => row,
            None => Row { rear: self.new_end(is_bike), front: self.new_end(is_bike) },
        };
        for ghost in [&mut row.rear.ghost, &mut row.front.ghost].into_iter().flatten() {
            ghost.along += ghost.speed * dt;
        }
        self.vehicles_leave(road, is_bike, [from, to], &mut row);
        let [mut rear, mut front] = self.span(road, is_bike, &row).unwrap_or_else(|| {
            let start = from + self.rng.unit() * 20. - 12.;
            [start; 2]
        });
        while front + row.front.gap < to {
            front = self.add_vehicle(road, is_bike, front + row.front.gap, 0.5).front();
            row.front = self.new_end(is_bike);
        }
        while rear - row.rear.gap > from {
            rear = self.add_vehicle(road, is_bike, rear - row.rear.gap, -0.5).rear();
            row.rear = self.new_end(is_bike);
        }
        self.arrivals.rows[road][usize::from(is_bike)] = Some(row);
    }

    fn vehicles_leave(&mut self, road: usize, is_bike: bool, [from, to]: [f64; 2], row: &mut Row) {
        let cars = &mut self.roads[road];
        for i in (0..cars.len()).rev() {
            let car = &cars[i];
            let (end, along) = if car.along < from - 14. {
                (&mut row.rear, car.rear())
            } else if car.along > to + 14. {
                (&mut row.front, car.front())
            } else {
                continue;
            };
            if car.is_bike() == is_bike {
                end.ghost = Some(Ghost { along, speed: car.speed });
                cars.remove(i);
            }
        }
    }

    /// Where a row begins and ends, together with those who have just left it. None if nobody is there at all.
    fn span(&self, road: usize, is_bike: bool, row: &Row) -> Option<[f64; 2]> {
        let cars = || self.roads[road].iter().filter(|car| car.is_bike() == is_bike);
        let [rear, front] = [row.rear, row.front].map(|end| end.ghost.map(|ghost| ghost.along));
        Some([
            cars().map(Car::rear).chain(rear).reduce(f64::min).or(front)?,
            cars().map(Car::front).chain(front).reduce(f64::max).or(rear)?,
        ])
    }

    /// A new one next to `end`. `middle`: 0.5 if that is its rear, -0.5 if it is its front.
    fn add_vehicle(&mut self, road: usize, is_bike: bool, end: f64, middle: f64) -> Car {
        let model = if is_bike { &BIKE } else { any_vehicle(self.rng.unit(), &FLEET) };
        let car = Car::new(&mut self.rng, BOTH[road], model, end + model.length * middle);
        self.roads[road].push(car);
        car
    }

    /// Some follow each other closely, others are far apart.
    fn new_end(&mut self, is_bike: bool) -> End {
        let rng = &mut self.rng;
        let gap = match is_bike {
            true if rng.chance(0.2) => rng.range(4., 8.),
            true => 10. + 62. * rarely_much(rng),
            false if rng.chance(0.36) => rng.range(12., 19.),
            false => 13. + self.day.gap * 0.92 * rarely_much(rng),
        };
        End { gap, ghost: None }
    }

    /// A steady field of people walks past either end of the window.
    fn people_arrive(&mut self, z: f64) {
        let last = self.arrivals.last.replace((z, self.now));
        let Some((last_z, then)) = last.filter(|(last_z, _)| (z - last_z).abs() < 30.) else { return };
        for (i, [side, way, end]) in GATES.into_iter().enumerate() {
            let mut due = match self.arrivals.due[i] {
                Some(due) => due,
                None => Due { so_far: 0., enough: self.rng.unit() },
            };
            // how far the end of the window has moved over the field that comes towards it
            let covered = end * (z - last_z - way * 1.3 * (self.now - then));
            due.so_far += covered.max(0.) * 0.085;
            while due.so_far > due.enough {
                due = Due { so_far: due.so_far - due.enough, enough: rarely_much(&mut self.rng) };
                let edge = self.reach.people[usize::from(end > 0.)];
                let at = z + edge + self.rng.range(-0.5, 0.5);
                self.passer_by(side, way, at, 0.);
            }
            self.arrivals.due[i] = Some(due);
        }
    }
}
