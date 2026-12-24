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

/// People and bus stops are kept until they are this far outside: if the camera sways, a stop at the end of the window
/// would otherwise be found again and again, each time with new people.
pub(super) const MARGIN: f64 = 6.;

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
    /// Where the last one ends. If the window has left it behind, it comes back in thought, so that the next one follows
    /// at the right distance and nobody appears in the middle.
    rear: f64,
    /// The distance that the next one keeps that comes from behind.
    behind: f64,
    /// How many more meters the camera has to gain on the traffic until it finds the next one ahead.
    ahead: f64,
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
        self.arrive(z);
    }

    /// One step of all who come and go. `z`: where the camera is.
    pub(super) fn arrive(&mut self, z: f64) {
        let (last_z, then) = self.arrivals.last.replace((z, self.now)).unwrap_or((z, self.now));
        let (meters, seconds) = (z - last_z, self.now - then);
        for road in 0..BOTH.len() {
            for is_bike in [false, true] {
                self.vehicles_arrive(road, is_bike, z, meters, seconds);
            }
        }
        let [from, to] = self.reach.people.map(|v| z + v);
        let viewer = self.viewer;
        let leaves = |w: &Walker| w.z < from - MARGIN || w.z > to + MARGIN || w.is_gone() && w.shown <= 0.02;
        self.crowd.remove(|id, w| viewer != Some(id) && leaves(w));
        if seconds > 0. {
            self.people_arrive(z, meters, seconds);
        }
        self.tend_stops(from, to);
        self.forget_turns(z);
    }

    /// Vehicles come and go at both ends of the window, which has moved by so many `meters` in so many `seconds`.
    fn vehicles_arrive(&mut self, road: usize, is_bike: bool, z: f64, meters: f64, seconds: f64) {
        let way = BOTH[road];
        let [back, ahead] = if is_bike { self.reach.bikes } else { self.reach.cars };
        let [from, to] = if way > 0. { [z + back, z + ahead] } else { [-z - ahead, -z - back] };
        let stays = |car: &Car| car.along >= from - 14. && car.along <= to + 14.;
        self.roads[road].retain(|car| car.is_bike() != is_bike || stays(car));
        let Some(mut row) = self.arrivals.rows[road][usize::from(is_bike)] else {
            return self.line_up(road, is_bike, [from, to]);
        };
        let cars = || self.roads[road].iter().filter(|car| car.is_bike() == is_bike);
        // 15 m/s: faster than anybody
        row.rear = cars().map(Car::rear).fold(row.rear + 15. * seconds, f64::min).max(from - 20.);
        let front = cars().map(Car::front).fold(row.rear, f64::max);

        // the speed of the traffic as a whole, with all its stops
        let usual = if is_bike { 5.2 } else { 9.2 } * self.day.grip;
        let gained = way * meters - usual * seconds;
        if gained > 0. {
            row.ahead = (row.ahead - gained).max(0.);
            if row.ahead == 0. && front + 12. < to {
                let mut car = self.new_vehicle(road, is_bike, to, 0.5);
                // slower than the camera, or it would soon be gone again
                car.cruise = car.cruise.min((way * meters / seconds - 0.5) / self.day.grip);
                self.roads[road].push(car);
                row.ahead = car.model.length + self.new_gap(is_bike);
            }
        }
        while row.rear - row.behind > from {
            let car = self.new_vehicle(road, is_bike, row.rear - row.behind, -0.5);
            self.roads[road].push(car);
            row.rear = car.rear();
            row.behind = self.new_gap(is_bike);
        }
        self.arrivals.rows[road][usize::from(is_bike)] = Some(row);
    }

    /// Vehicles for a way that is still empty.
    fn line_up(&mut self, road: usize, is_bike: bool, [from, to]: [f64; 2]) {
        let mut row = Row { rear: to, behind: self.new_gap(is_bike), ahead: self.new_gap(is_bike) };
        let start = from + self.rng.unit() * 20. - 12.;
        let mut front = start;
        while front + row.ahead < to {
            let car = self.new_vehicle(road, is_bike, front + row.ahead, 0.5);
            self.roads[road].push(car);
            row.rear = row.rear.min(car.rear());
            front = car.front();
            row.ahead = self.new_gap(is_bike);
        }
        row.ahead -= to - front;
        if start - row.behind > from {
            let car = self.new_vehicle(road, is_bike, start - row.behind, -0.5);
            self.roads[road].push(car);
            row.rear = car.rear();
            row.behind = self.new_gap(is_bike);
        }
        self.arrivals.rows[road][usize::from(is_bike)] = Some(row);
    }

    /// A new one next to `end`. `middle`: 0.5 if that is its rear, -0.5 if it is its front.
    fn new_vehicle(&mut self, road: usize, is_bike: bool, end: f64, middle: f64) -> Car {
        let model = if is_bike { &BIKE } else { any_vehicle(self.rng.unit(), &FLEET) };
        Car::new(&mut self.rng, BOTH[road], model, end + model.length * middle)
    }

    /// Some follow each other closely, others are far apart.
    fn new_gap(&mut self, is_bike: bool) -> f64 {
        let rng = &mut self.rng;
        match is_bike {
            true if rng.chance(0.2) => rng.range(4., 8.),
            true => 10. + 62. * rarely_much(rng),
            false if rng.chance(0.36) => rng.range(12., 19.),
            false => 13. + self.day.gap * 0.92 * rarely_much(rng),
        }
    }

    /// A steady field of people walks past either end of the window, which has moved by so many `meters` in so many
    /// `seconds`.
    fn people_arrive(&mut self, z: f64, meters: f64, seconds: f64) {
        for (i, [side, way, end]) in GATES.into_iter().enumerate() {
            let mut due = match self.arrivals.due[i] {
                Some(due) => due,
                None => Due { so_far: 0., enough: self.rng.unit() },
            };
            // how far the end of the window has moved over those who come towards it. Some are slow and some are fast
            let covered = |pace: f64| (end * (meters - way * pace * seconds)).max(0.);
            due.so_far += (covered(1.) + covered(1.3) + covered(1.6)) / 3. * 0.085;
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
