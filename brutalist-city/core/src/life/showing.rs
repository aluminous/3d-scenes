//! What vehicles and people look like at the moment, and how they have moved since the frame before.

use super::Life;
use super::crowd::{Drawn, Id, Walker};
use super::newcomers::ELDER;
use super::records::{OUTSIDE, SIGHT, Sight, lights, pose};
use super::traffic::{Car, Rolled};
use crate::clips::Clip;
use crate::env::Env;
use crate::math::*;
use crate::path::{L, Place, beside, chunk, open, path_dx, place, road_y, walk_band};
use crate::people::{dress, item};

/// Nothing farther into a tunnel than this can be seen.
const TUNNEL: f64 = 44.;
/// People in vehicles are left out farther away than this.
const PASSENGERS: f64 = 46.;

/// How far into a tunnel `z` is: 0 in the open street.
fn depth(z: f64) -> f64 {
    let i = chunk(z);
    if open(i) {
        return 0.;
    }
    let t = z - f64::from(i) * L;
    let behind = if open(i - 1) { t } else { f64::INFINITY };
    let ahead = if open(i + 1) { L - t } else { f64::INFINITY };
    behind.min(ahead)
}

/// A vehicle, and what whoever rides in it needs to know of its place.
struct Ride {
    sight: Sight,
    /// How much the road rises.
    slope: f64,
}

impl Life {
    pub(super) fn show_vehicles(&mut self, z: f64, env: &Env) {
        for road in 0..self.roads.len() {
            for i in 0..self.roads[road].len() {
                let mut car = self.roads[road][i];
                self.show_vehicle(&mut car, z, env);
                self.roads[road][i] = car;
            }
        }
    }

    /// `z`: where the middle of the window is.
    fn show_vehicle(&mut self, car: &mut Car, z: f64, env: &Env) {
        let here = car.way * car.along;
        let depth = depth(here);
        if depth > TUNNEL {
            car.drawn = None;
            return;
        }
        let is_inside = depth > 1.;
        let ground = beside(here, -car.way * car.off);
        let at = v3(ground.x, road_y(here), ground.y);
        let slope = car.way * (road_y(here + 2.) - road_y(here - 2.)) / 4.;
        let turned_back = if car.way < 0. { PI } else { 0. };
        let mut sight = Sight {
            at,
            yaw: path_dx(here).atan() + turned_back + car.heading,
            pitch: slope.atan(),
            seed: car.seed,
            phase: car.rolled,
            light: if is_inside { [0.02, 0.5] } else { OUTSIDE },
            ..SIGHT
        };
        // whatever has jumped has not moved
        if let Some(last) = car.drawn.filter(|last| (at.x - last.at.x).hypot(at.z - last.at.z) < 3.) {
            sight.moved = at - last.at;
            sight.turned = car.rolled - last.meters;
        }
        car.drawn = Some(Rolled { at, meters: car.rolled });

        let lights = car.lights(is_inside || env.lamp > 0.15);
        let vehicle = Sight { pose: [car.steer, car.dive, car.lean, lights], ..sight };
        self.records.thing(car.model.kind, &vehicle);
        let ride = Ride { sight, slope };
        if car.is_bike() {
            self.show_cyclist(car, &ride);
            return;
        }
        let far = PASSENGERS * if car.is_bus() { 1.3 } else { 1. };
        if (at - self.records.eye).length() < far {
            self.show_people_inside(car, &ride, env);
        }
        // headlights light up the street only near the camera
        if env.lamp > 0.2 && here > z - 30. && here < z + 120. {
            let height = if car.is_bus() { 0.8 } else { 0.66 };
            let nose = car.model.length / 2.;
            let (sin, cos) = sight.yaw.sin_cos();
            self.records.beam(at + v3(sin * nose, height, cos * nose), sight.yaw);
        }
    }

    fn show_cyclist(&mut self, car: &mut Car, ride: &Ride) {
        let cold = self.day.cold;
        let (who, items) = *car.dressed.get_or_insert_with(|| {
            let (who, _, items) = dress(car.driver, 0.999, false, cold);
            (who, items & item::PACK)
        });
        let stride = Clip::Ride.stride().0;
        let sight = Sight {
            seed: car.company,
            phase: modulo(car.rolled / stride, 1.),
            turned: ride.sight.turned / stride,
            pose: pose(Clip::Ride, Clip::Halt, car.standing, 0.),
            ..ride.sight
        };
        self.records.person(who, f64::from(items), &sight);
    }

    fn show_people_inside(&mut self, car: &mut Car, ride: &Ride, env: &Env) {
        let cold = self.day.cold;
        let (who, _) = *car.dressed.get_or_insert_with(|| (dress(car.driver, 0.5, false, cold).0, 0));
        // whoever has waited at a crossing looks around
        let look = if car.held_at.is_some() && car.speed < 2. {
            0.5 * (self.now * 0.8 + car.seed * 9.).sin()
        } else {
            (car.steer * 1.4).clamp(-0.5, 0.5)
        };
        let driver = if who == ELDER { 0 } else { who };
        let seat = car.model.seat;
        self.records.person(driver, 0., &car.passenger(ride, Clip::Drive, seat, look, car.driver, 0.97));
        if car.model.company && car.company < 0.42 {
            let who = (car.company * 23.) as usize % 12;
            let seat = [-seat[0], seat[1], seat[2] - 0.02];
            let look = 0.5 * (self.now * 0.3 + car.seed * 40.).sin();
            self.records.person(who, 0., &car.passenger(ride, Clip::Sit, seat, look, car.company, 0.96));
        }
        if car.is_bus() {
            self.show_bus_riders(car, ride, env);
        }
    }

    /// Some of the seats of a bus are taken, fewer at night.
    fn show_bus_riders(&mut self, car: &Car, ride: &Ride, env: &Env) {
        let bus = (car.seed * 1e6) as i32;
        for (i, &seat) in (7..).zip(&self.seats) {
            let h = hash(i, bus);
            if h >= 0.46 - 0.22 * env.night {
                continue;
            }
            let who = (h * 991.) as usize % 12;
            let sits = if (h * 77.).fract() < 0.4 { Clip::Bow } else { Clip::Sit };
            // they look out of the window
            let look = 1.1 * (self.now * 0.11 + h * 90.).sin() * seat[0].signum();
            self.records.person(who, 0., &car.passenger(ride, sits, seat, look, (h * 7.).fract(), 0.97));
        }
    }

    pub(super) fn show_people(&mut self) {
        let mut hall = None;
        for i in 0..self.crowd.len() {
            let id = self.crowd.at(i);
            if self.viewer != Some(id) {
                self.show_walker(id, &mut hall);
            }
        }
    }

    /// `hall`: the light at the last place in a hall that was looked at.
    fn show_walker(&mut self, id: Id, hall: &mut Option<HallLight>) {
        let w = self.crowd[id];
        let ground = beside(w.z, w.off);
        let place = place(chunk(w.z));
        let at = v3(ground.x, w.height(place), ground.y);
        self.crowd[id].drawn = Some(Drawn { at, phase: w.phase });
        if w.shown < 0.02 {
            return;
        }
        let mut sight = Sight {
            at,
            yaw: path_dx(w.z).atan() + w.yaw.unwrap_or(0.),
            size: w.size,
            seed: w.seed,
            tall: 0.985 + 0.05 * (w.seed * 313.).fract(),
            phase: w.phase,
            shown: w.shown,
            pose: pose(w.clip, w.stands_how(), w.still, w.look),
            ..SIGHT
        };
        if place == Place::Hall {
            let known = hall.filter(|h| (w.z - h.z).abs() <= 1.5);
            sight.light = hall.insert(known.unwrap_or_else(|| HallLight::at(w.z))).light;
        }
        if self.viewer.is_some() {
            // nobody walks through the camera
            let away = (at.x - self.records.eye.x).hypot(at.z - self.records.eye.z);
            sight.shown *= sat((away - 0.36) * 4.);
        }
        if let Some(last) = w.drawn.filter(|last| (at.x - last.at.x).hypot(at.z - last.at.z) < 1.5) {
            sight.moved = at - last.at;
            sight.turned = w.phase - last.phase;
            if sight.turned < -0.5 {
                sight.turned += 1.;
            }
        }
        let closed = if w.umbrella.open < 1. { 0.99 * (1. - w.umbrella.open.max(0.)) } else { 0. };
        self.records.person(w.who, f64::from(w.items) + closed, &sight);
    }
}

impl Car {
    /// The [`lights`] that are on, and how far the doors are open as a fraction.
    fn lights(&self, is_dark: bool) -> f64 {
        let brakes = if self.brakes { lights::BRAKES } else { 0 };
        let saloon = if self.is_bus() && is_dark { lights::SALOON } else { 0 };
        f64::from(brakes | self.service.signal | saloon) + self.service.doors * 0.98
    }

    /// Somebody who sits in it. `seat`: to the left, up, ahead.
    fn passenger(&self, ride: &Ride, sits: Clip, [x, y, z]: [f64; 3], look: f64, seed: f64, size: f64) -> Sight {
        let (sin, cos) = ride.sight.yaw.sin_cos();
        let y = y - z * (self.dive - ride.slope) - x * self.lean;
        Sight {
            at: ride.sight.at + v3(x * cos + z * sin, y, -x * sin + z * cos),
            size,
            seed,
            pitch: 0.,
            phase: 0.,
            turned: 0.,
            pose: pose(Clip::Walk, sits, 1., look),
            ..ride.sight
        }
    }
}

impl Walker {
    /// Height of the ground under their feet.
    fn height(&self, place: Place) -> f64 {
        let off = self.off.abs();
        match place {
            Place::Garden if self.garden => 0.1,
            // up from the road over the curb
            Place::Street if off < 8.2 => 0.17 * sat((off - 5.45) / 0.75),
            _ => walk_band(self.z, 0.).y,
        }
    }

    /// Of all ways to stand only one keeps the hand up, and with it an umbrella over the head.
    fn stands_how(&self) -> Clip {
        if self.clip == Clip::Brolly { Clip::Read } else { self.stance }
    }
}

/// Light in a hall at `z`, from the sky and from the lamps.
#[derive(Clone, Copy)]
struct HallLight {
    z: f64,
    light: [f64; 2],
}

impl HallLight {
    /// Brighter towards the open ends.
    fn at(z: f64) -> Self {
        let (mut first, mut last) = (chunk(z), chunk(z));
        while place(first - 1) == Place::Hall {
            first -= 1;
        }
        while place(last + 1) == Place::Hall {
            last += 1;
        }
        let to_the_end = (z - f64::from(first) * L).min(f64::from(last + 1) * L - z);
        Self { z, light: [0.34 + 0.42 * (-to_the_end / 9.).exp(), 0.55] }
    }
}
