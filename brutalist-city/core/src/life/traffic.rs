//! Everything on wheels. Each driver likes a certain speed and a certain distance, and watches whoever is ahead.

use super::Life;
use super::buses::{Service, Stage};
use super::crowd::settle;
use crate::fleet::{FLEET, Vehicle};
use crate::kinds::Kind;
use crate::math::*;
use crate::path::path_dx;

/// Meters from the middle of the road to the middle of a lane and of the cycle track.
const LANE: f64 = 1.85;
const TRACK: f64 = 4.48;

/// A car, a bus or a bicycle.
#[derive(Clone, Copy, Debug)]
pub(super) struct Car {
    pub model: &'static Vehicle,
    /// Which way along the avenue: 1 or -1.
    pub way: f64,
    /// Meters along the way it is going, and to the right of the middle of the road. Both are those of its middle.
    pub along: f64,
    pub off: f64,
    /// Where in its lane it likes to be, and where it was a step ago.
    pub home: f64,
    last_off: Option<f64>,

    /// Meters a second, on an empty road and just now.
    pub cruise: f64,
    pub speed: f64,
    /// How fast it gets faster, without jumps.
    pub push: f64,
    /// How many seconds, and at least how many meters it keeps from the next.
    headway: f64,
    gap: f64,
    /// Meters since the beginning.
    pub rolled: f64,

    /// Where it is heading, as an angle from that of the road, and how far the front wheels are turned.
    pub heading: f64,
    pub steer: f64,
    /// How far the nose is down, how fast that changes, and how far it leans to the side.
    pub dive: f64,
    dive_speed: f64,
    pub lean: f64,
    pub brakes: bool,

    /// Random numbers from 0 to 1 that stay with it: for color and small things, for the driver, and for company.
    pub seed: f64,
    pub driver: f64,
    pub company: f64,
    /// The figure at the wheel or in the saddle and what they have with them, as soon as somebody could see them.
    pub dressed: Option<(usize, u8)>,

    /// The last crossing it had to wait at.
    pub held_at: Option<i32>,
    /// Bicycles: for how many seconds more they stay out to pass, and how much they stand with a foot on the ground.
    pub passing: f64,
    pub standing: f64,
    /// Buses: how far they are with their stops.
    pub service: Service,

    pub drawn: Option<Rolled>,
}

/// Where a vehicle was drawn in the frame before, and how far it had rolled.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rolled {
    pub at: Vec3,
    pub meters: f64,
}

/// Whoever is ahead in the same lane.
#[derive(Clone, Copy, Debug)]
pub(super) struct Leader {
    /// Meters between the two.
    pub gap: f64,
    pub speed: f64,
    /// Where it ends.
    pub rear: f64,
    pub is_bike: bool,
}

/// One of `fleet`, the common ones more often. `r` is a random number.
pub(super) fn any_vehicle(r: f64, fleet: &'static [Vehicle]) -> &'static Vehicle {
    let mut left = r * fleet.iter().map(|v| v.share).sum::<f64>();
    let is_it = |v: &&Vehicle| {
        left -= v.share;
        left <= 0.
    };
    fleet.iter().find(is_it).unwrap_or(&fleet[0])
}

impl Car {
    /// A new one with its middle at `along`.
    pub fn new(rng: &mut Rng, way: f64, model: &'static Vehicle, along: f64) -> Self {
        let is_bike = model.kind == Kind::Bike;
        let eager = rng.range(0.88, 1.12);
        let home = if is_bike { TRACK + rng.range(-0.25, 0.25) } else { LANE + rng.range(-0.12, 0.12) };
        let seed = rng.unit();
        let rolled = rng.unit() * 9.;
        let (headway, gap) = (rng.range(1.05, 1.75), rng.range(1.9, 3.1));
        let (driver, company) = (rng.unit(), rng.unit());
        let cruise = if is_bike { rng.range(4.1, 6.4) } else { model.speed * eager };
        Self {
            model,
            way,
            along,
            off: home,
            home,
            last_off: None,
            cruise,
            speed: cruise * 0.9,
            push: 0.,
            headway,
            gap,
            rolled,
            heading: 0.,
            steer: 0.,
            dive: 0.,
            dive_speed: 0.,
            lean: 0.,
            brakes: false,
            // all taxis have about the same color
            seed: if model.kind == Kind::Taxi { 0.1266 + 0.0098 * seed } else { seed },
            driver,
            company,
            dressed: None,
            held_at: None,
            passing: 0.,
            standing: 0.,
            service: Service::default(),
            drawn: None,
        }
    }

    pub fn is_bike(&self) -> bool {
        self.model.kind == Kind::Bike
    }

    pub fn is_bus(&self) -> bool {
        self.model.kind == Kind::Bus
    }

    pub fn front(&self) -> f64 {
        self.along + self.model.length / 2.
    }

    pub fn rear(&self) -> f64 {
        self.along - self.model.length / 2.
    }
}

/// What a driver has to watch.
#[derive(Clone, Copy, Debug, Default)]
struct Ahead {
    leader: Option<Leader>,
    /// How far ahead the bus is that wants to be let out.
    bus: Option<f64>,
}

impl Car {
    /// `others`: those that are ahead, the nearest first.
    fn look_ahead(&self, others: &[Car]) -> Ahead {
        let mut ahead = Ahead::default();
        for u in others {
            let gap = u.rear() - self.front();
            if gap > 90. {
                break;
            }
            if self.lets_out(u, gap) {
                ahead.bus = Some(ahead.bus.map_or(gap, |g| g.min(gap)));
            } else if ahead.leader.is_some() {
                // further on, only a bus could still matter
                if gap > 45. {
                    break;
                }
            } else if self.is_in_line_with(u) || self.is_cut_off_by(u, gap) {
                let is_bike = u.is_bike();
                ahead.leader = Some(Leader { gap, speed: u.speed, rear: u.rear(), is_bike });
            }
        }
        ahead
    }

    fn is_in_line_with(&self, u: &Car) -> bool {
        let room = if self.is_bike() { 0.14 } else { 0.32 };
        (u.off - self.off).abs() <= (self.model.width + u.model.width) / 2. + room
    }

    /// A bus on its way out goes first, and one that has asked for a while is let out by whoever can stop in comfort.
    fn lets_out(&self, bus: &Car, gap: f64) -> bool {
        match bus.service.stage {
            Stage::PullingOut { .. } => gap > -1.2 && bus.off > self.off + 0.5,
            Stage::Asking { waited } => {
                let v = self.speed;
                let comfort = if v < 0.6 { 0.2 } else { 0.8 + v * 0.3 + v * v / 6. };
                waited > 1. + 3. * self.seed && gap > comfort
            }
            _ => false,
        }
    }

    /// Whether `u`, ahead by `gap` though not in line, is about to be in the way. A bus on its way out joins the lane.
    /// To and from its bay it crosses the cycle track, and whoever is behind on either side of that waits.
    fn is_cut_off_by(&self, u: &Car, gap: f64) -> bool {
        let crosses_track = match self.service.stage {
            Stage::PullingIn { .. } => self.off < u.off + 1.,
            Stage::PullingOut { .. } => self.off > u.off - 1.,
            _ => false,
        };
        if u.is_bike() && gap > -2. && crosses_track {
            return true;
        }
        let joins_lane = matches!(self.service.stage, Stage::PullingOut { .. }) && u.off < 3. && gap > -3.;
        let bus_pulls_in = matches!(u.service.stage, Stage::PullingIn { .. }) && u.off < self.off + 1. && gap > -1.5;
        joins_lane || self.is_bike() && bus_pulls_in
    }

    /// How hard something ahead makes one brake, by the Intelligent Driver Model: keep the distance that the speed
    /// asks for. It is `gap` meters away and moves at `speed`. `least`: the distance to keep when standing.
    fn pressure(&self, gap: f64, speed: f64, least: f64) -> f64 {
        const COMFORT: f64 = 2.3;
        let v = self.speed;
        let closing = v * (v - speed) / (2. * (self.model.acc * COMFORT).sqrt());
        ((least + (v * self.headway + closing).max(0.)) / gap.max(0.4)).powi(2)
    }

    /// Speeds up or slows down and moves on. `top`: the speed it would like, `pressure`: what is against that. Returns
    /// the meters it has come.
    fn roll(&mut self, top: f64, pressure: f64, dt: f64) -> f64 {
        let best = self.model.acc;
        let push = (best * (1. - (self.speed / top).powi(4) - pressure)).clamp(-6.5, best);
        self.push += (push - self.push) * (dt * 7.).min(1.);
        let before = self.speed;
        self.speed = (before + push * dt).max(0.);
        if self.speed < 0.06 && push < 0.05 {
            self.speed = 0.;
        }
        let meters = (before + self.speed) / 2. * dt;
        self.along += meters;
        self.rolled += meters;
        self.brakes = self.push < -0.55 || self.speed < 0.25;
        meters
    }

    /// Goes over to `off` as fast as its speed allows.
    pub fn drift(&mut self, off: f64, eager: f64, most: f64, dt: f64) {
        let most = most * self.speed;
        self.off += ((off - self.off) * eager).clamp(-most, most) * dt;
    }

    /// Turns with the road and with its own way across it, after `meters` of the way.
    fn turn(&mut self, meters: f64, dt: f64) {
        let z = self.way * self.along;
        let slope = path_dx(z);
        let bend = self.way * (path_dx(z + 1.) - path_dx(z - 1.)) / 2. / (1. + slope * slope).powf(1.5);
        let aside = self.off - self.last_off.replace(self.off).unwrap_or(self.off);
        let course = if meters > 1e-4 { -(aside / meters).atan() } else { self.heading };
        let heading = lerp(self.heading, course, (dt * 6.).min(1.));
        let steer = if meters > 0.002 {
            (self.model.wheelbase * (bend + (heading - self.heading) / meters)).clamp(-0.6, 0.6)
        } else {
            self.steer
        };
        self.steer += (steer - self.steer) * (dt * 8.).min(1.);
        self.heading = heading;

        let pull = self.speed * self.speed * bend;
        let lean = if self.is_bike() {
            (pull / 9.81 + (course - heading) * 0.5).clamp(-0.3, 0.3) + 0.02 * (self.rolled * 1.28).sin()
        } else {
            (-pull * 0.016).clamp(-0.03, 0.03)
        };
        self.lean += (lean - self.lean) * (dt * 4.).min(1.);
    }

    /// The body nods on its springs.
    fn nod(&mut self, dt: f64) {
        let bumps = if self.speed > 1. {
            0.0011 * (self.along * 1.9 + self.seed * 60.).sin() + 0.0008 * (self.along * 4.7).sin()
        } else {
            0.
        };
        let dive = (-self.push * self.model.dip).clamp(-0.032, 0.032) + bumps;
        self.dive_speed += ((dive - self.dive) * 95. - self.dive_speed * 12.) * dt;
        self.dive += self.dive_speed * dt;
    }
}

impl Life {
    /// Everything that goes one way moves on.
    pub(super) fn drive(&mut self, road: usize, dt: f64) {
        settle(&mut self.roads[road], |car| car.along);
        for i in 0..self.roads[road].len() {
            let mut car = self.roads[road][i];
            let ahead = car.look_ahead(&self.roads[road][i + 1..]);
            let pressure = self.pressure_on(&mut car, i, &ahead, dt);
            if car.is_bike() {
                car.notice(ahead.leader.as_ref());
            }
            let top = car.cruise * self.day.grip * if car.is_bike() { car.effort() } else { 1. };
            let meters = car.roll(top, pressure, dt);
            if car.is_bike() {
                car.ride(&self.roads[road], i, dt);
            } else if car.service.stage != Stage::Running {
                car.off = car.service.off.unwrap_or(car.home);
            } else {
                car.drift(car.home, 0.8, 0.06, dt);
            }
            car.turn(meters, dt);
            car.nod(dt);
            self.roads[road][i] = car;
        }
    }

    /// The hardest of all that makes this car brake.
    fn pressure_on(&mut self, car: &mut Car, i: usize, ahead: &Ahead, dt: f64) -> f64 {
        let mut most = match &ahead.leader {
            Some(l) if l.gap < 80. => car.pressure(l.gap, l.speed, car.gap),
            _ => 0.,
        };
        if let Some(left) = self.give_way(car, ahead.leader.as_ref()) {
            most = most.max(car.pressure(left + 1.1, 0., 1.1));
        }
        if let Some(gap) = ahead.bus {
            most = most.max(car.pressure(gap + 0.4, 0., 1.5));
        }
        if car.is_bus()
            && let Some(left) = self.serve(car, i, dt)
        {
            most = most.max(car.pressure(left + 1., 0., 1.));
        }
        most
    }
}

/// All but the one at place `i`.
pub(super) fn others(cars: &[Car], i: usize) -> impl Iterator<Item = &Car> {
    cars[..i].iter().chain(&cars[i + 1..])
}

/// Everything but buses, which keep off the flyovers.
pub(super) fn all_but_buses() -> &'static [Vehicle] {
    FLEET.split_last().expect("a fleet").1
}
