//! Trees, trains, balloons, the big wheel, and the water: shapes that are not part of the city's own geometry, and
//! where the moving ones are at a given time.

mod lights;
mod shapes;
mod skyline;
mod trees;
mod water;

use bytemuck::{Pod, Zeroable};

use crate::draw::*;
use crate::places::islands;
use crate::prelude::*;
use crate::river::River;
use crate::ships::{size, vessel, VESSELS};

pub use lights::*;
pub use skyline::*;
pub use trees::*;
pub use water::*;

/// Everything that moves on its own course: trains, boats, balloons, the wheel, cabins, planes, turbines and mills.
#[derive(Default)]
pub struct Actors {
    pub sets: Vec<Crowd<Placed>>,
    /// the wakes of the first eight boats
    pub wakes: [Wake; 8],
    /// what moves the things of each set
    courses: Vec<Course>,
    /// all boats under way
    fleet: Vec<Boat>,
}
#[derive(Clone, Copy, Debug)]
enum Course {
    /// first and last cars of the trains
    TrainEnds,
    TrainMiddles,
    /// boats of this kind
    Boats(u8),
    /// these of the balloons
    Balloons(&'static [usize]),
    Wheel,
    Gondolas,
    /// cabins on this one of the ropes
    Rope(usize),
    /// planes of this kind
    Planes(usize),
    Sails,
    Blades,
    /// they stay where they are
    Still,
}

impl Actors {
    pub fn new(city: &City, cx: &Ctx) -> Self {
        const WHITE: Mat = plain([240.0, 238.0, 232.0]).tone(252.0);
        const BLUE: Mat = plain([30.0, 120.0, 200.0]).flag(flag::BLUE).tone(236.0);
        const RED: Mat = plain([206.0, 66.0, 48.0]).tone(250.0);
        const YELLOW: Mat = plain([238.0, 184.0, 60.0]);
        let mut all = Self::default();
        if cx.track.is_some() {
            all.add(shapes::railway_car(true), city.trains * 2, Course::TrainEnds);
            all.add(shapes::railway_car(false), city.trains * (CARS - 2), Course::TrainMiddles);
        }
        all.fleet.extend(boats(city, cx, 0.0));
        for kind in 0..VESSELS {
            let n = all.fleet.iter().filter(|b| b.kind == kind).count();
            if n > 0 {
                all.add(vessel(kind), n, Course::Boats(kind));
            }
        }
        all.add(shapes::balloon(&WHITE, &BLUE), 3, Course::Balloons(&[0, 2, 4]));
        all.add(shapes::balloon(&RED, &YELLOW), 2, Course::Balloons(&[1, 3]));
        if let Some(w) = &city.wheel {
            all.add(shapes::big_wheel(w.r), 1, Course::Wheel);
            all.add(shapes::gondola(), w.n, Course::Gondolas);
        }
        for kind in 0..VESSELS {
            let list: Vec<_> = city.moored.iter().filter(|b| b.kind == kind).map(|b| moored(b, city.sea)).collect();
            if !list.is_empty() {
                let set = all.add(vessel(kind), list.len(), Course::Still);
                set.list = list;
            }
        }
        for (i, rope) in city.cables.iter().enumerate() {
            all.add(shapes::rope_cabin(), rope.cabins, Course::Rope(i));
        }
        if let Some(port) = &city.airport {
            for kind in 0..2 {
                all.add(islands::plane(kind), port.count(kind), Course::Planes(kind));
            }
        }
        if !city.mills.is_empty() {
            all.add(shapes::sails(), city.mills.len(), Course::Sails);
        }
        if !city.turbines.is_empty() {
            all.add(shapes::blades(), city.turbines.len(), Course::Blades);
        }
        all
    }
    /// Whether the things of a set stay where they are. A wheel only turns.
    pub fn stay(&self, set: usize) -> bool {
        matches!(self.courses.get(set), Some(Course::Still | Course::Wheel))
    }
    fn add(&mut self, mesh: Buf, max: usize, course: Course) -> &mut Crowd<Placed> {
        self.courses.push(course);
        self.sets.push(Crowd::new(mesh, max));
        let last = self.sets.len() - 1;
        &mut self.sets[last]
    }
    /// Puts everything where it is after t seconds.
    pub fn update(&mut self, city: &City, cx: &Ctx, t: f64) {
        self.fleet.clear();
        self.fleet.extend(boats(city, cx, t));
        for (wake, b) in self.wakes.iter_mut().zip(&self.fleet) {
            *wake = b.wake();
        }
        for (set, course) in self.sets.iter_mut().zip(&self.courses) {
            if matches!(course, Course::Still) {
                continue;
            }
            set.restart();
            place(set, *course, city, cx, &self.fleet, t);
        }
    }
}
/// Fills an empty set with its things as they are after t seconds.
fn place(set: &mut Crowd<Placed>, course: Course, city: &City, cx: &Ctx, fleet: &[Boat], t: f64) {
    let put = |p| set.put(p);
    match course {
        Course::Still => {}
        Course::TrainEnds => cars(city, cx, [0, CARS - 1].into_iter(), t).for_each(put),
        Course::TrainMiddles => cars(city, cx, 1..CARS - 1, t).for_each(put),
        Course::Boats(kind) => {
            let ours = fleet.iter().filter(|b| b.kind == kind);
            ours.map(|b| Placed::along(b.p, b.d, b.scale, 0.0)).for_each(put);
        }
        Course::Balloons(which) => {
            let all = if cx.facts.balloons.is_empty() { &BALLOONS[..] } else { &cx.facts.balloons };
            which.iter().filter_map(|&i| Some(drifting(all.get(i)?, i as f64, t))).for_each(put);
        }
        Course::Wheel => city.wheel.iter().map(|w| wheel_at(w, t)).for_each(put),
        Course::Gondolas => {
            city.wheel.iter().flat_map(|w| (0..w.n).map(move |i| gondola_at(w, i, t))).for_each(put);
        }
        Course::Rope(i) => {
            let rope = city.cables.get(i).into_iter();
            rope.flat_map(|r| (0..r.cabins).map(move |k| cabin_at(r, k, t))).for_each(put);
        }
        Course::Planes(kind) => city.airport.iter().flat_map(|port| port.planes(kind, t)).for_each(put),
        Course::Sails => {
            let mills = city.mills.iter().enumerate();
            mills.map(|(i, m)| in_wind(m.p, m.u, 0.04, m.scale, t * m.v + i as f64)).for_each(put);
        }
        Course::Blades => {
            let turbines = city.turbines.iter().enumerate();
            turbines.map(|(i, m)| in_wind(m.p, m.u, 0.03, 1.0, t * 0.9 + i as f64 * 1.7)).for_each(put);
        }
    }
}
/// Sails or blades that look along u, tilted up a little, and have turned by an angle.
fn in_wind(p: P3, u: P2, tilt: f64, scale: f64, angle: f64) -> Placed {
    Placed::along(p, [u[0], tilt, u[1]], scale, angle)
}
/// Cabin k of a ropeway; it hangs level however steep the rope is.
fn cabin_at(rope: &Cable, k: usize, t: f64) -> Placed {
    let s = k as f64 / rope.cabins as f64 * rope.path.len + t * rope.speed;
    let d = rope.path.dir(s);
    Placed::along(rope.path.at(s), [d[0], 0.0, d[2]], 1.0, 0.0)
}

/// Cars of a train, and its speed.
const CARS: usize = 8;
const SPEED: f64 = 19.0;

/// The cars with these numbers of all trains.
fn cars<'a>(
    city: &'a City,
    cx: &'a Ctx,
    which: impl Iterator<Item = usize> + Clone + 'a,
    t: f64,
) -> impl Iterator<Item = Placed> + 'a {
    (0..city.trains).flat_map(move |k| which.clone().filter_map(move |i| car(city, cx, k, i, t)))
}
/// Car i of train k. Every other train goes against the direction of the track.
fn car(city: &City, cx: &Ctx, k: usize, i: usize, t: f64) -> Option<Placed> {
    let track = cx.track.as_ref()?;
    let way = if k % 2 == 1 { -1.0 } else { 1.0 };
    let (share, run) = (k as f64 / city.trains as f64, way * t * SPEED);
    let head = if track.closed {
        share * track.len + run
    } else {
        // a train leaves the track wholly at one end before it comes back at the other
        let long = CARS as f64 * 21.0;
        let whole = track.len + long;
        ((share * whole + run) % whole + whole) % whole + if way < 0.0 { -long } else { 0.0 }
    };
    let s = head - way * i as f64 * 20.3;
    let ([x, y, z], d) = (track.at(s), track.dir(s).map(|v| v * way));
    let p = [x - d[2] * 2.5, y + 0.05, z + d[0] * 2.5];
    // the last car looks back
    Some(Placed::along(p, if i == CARS - 1 { d.map(|v| -v) } else { d }, 1.0, 0.0))
}

/// What the water has to know about a boat to draw its wake; for `Wake` in `shaders/frame.wgsl`. Without force there is none.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Wake {
    /// x and z of its middle
    pub middle: [f32; 2],
    /// where it is heading, 1 long
    pub ahead: [f32; 2],
    /// half of its length and of its width
    pub half: [f32; 2],
    /// from 0 to 1
    pub force: f32,
    pub _pad: f32,
}
/// A boat under way.
struct Boat {
    kind: u8,
    p: P3,
    d: P3,
    scale: f64,
    /// how much it stirs up the water, from 0 to 1
    force: f64,
}
impl Boat {
    fn wake(&self) -> Wake {
        let two = |v: P2| v.map(|v| v as f32);
        Wake {
            middle: two([self.p[0], self.p[2]]),
            ahead: two([self.d[0], self.d[2]]),
            half: two(size(self.kind).map(|v| v / 2.0 * self.scale)),
            force: self.force as f32,
            _pad: 0.0,
        }
    }
}
/// Boats of the river city: kind, place between the banks from -1 to 1, speed, where it starts.
const RIVER_BOATS: [(u8, f64, f64, f64); 8] = [
    (boat::FERRY, 0.25, 7.0, 640.0),
    (boat::FERRY, -0.35, -6.0, -260.0),
    (boat::FREIGHTER, 0.42, 4.4, -1000.0),
    (boat::LAUNCH, -0.1, 13.0, 120.0),
    (boat::LAUNCH, 0.5, 11.0, -640.0),
    (boat::FREIGHTER, -0.42, -4.0, 1000.0),
    (boat::LAUNCH, 0.05, -12.0, -1500.0),
    (boat::FERRY, 0.3, -6.0, -1750.0),
];
/// All boats that are under way, as they are after t seconds.
fn boats<'a>(city: &'a City, cx: &'a Ctx, t: f64) -> impl Iterator<Item = Boat> + 'a {
    (0..).map_while(move |i| {
        let mut boat = match &cx.river {
            Some(grid) => on_river(&grid.river, RIVER_BOATS.get(i)?, t),
            None => on_course(city.cruises.get(i)?, t),
        };
        boat.p[1] = city.sea + 0.1 + 0.12 * sin(t * 1.3 + i as f64);
        Some(boat)
    })
}
/// A boat on the river; at one end of its stretch it comes back at the other.
fn on_river(river: &River, &(kind, lane, v, z0): &(u8, f64, f64, f64), t: f64) -> Boat {
    const SPAN: f64 = 3600.0;
    const START: f64 = 2500.0;
    let z = ((z0 - v * t + START) % SPAN + SPAN) % SPAN - START;
    let (x, s) = (river.f(z, 0.0) + lane * river.hw(z), -sign(v));
    let dx = river.df(z, 0.0) * s;
    let l = hypot(dx, 1.0);
    Boat { kind, p: [x, 0.0, z], d: [dx / l, 0.0, s / l], scale: 1.15, force: 1.0 }
}
/// A boat on its round.
fn on_course(l: &Cruise, t: f64) -> Boat {
    let s = l.s0 + t * l.v;
    let (p, d, way) = (l.path.at(s), l.path.dir(s), sign(l.v));
    let force = (l.v.abs() / 5.0).min(1.0);
    Boat { kind: l.kind, p, d: [d[0] * way, 0.0, d[2] * way], scale: l.scale, force }
}
fn moored(b: &Moored, sea: f64) -> Placed {
    Placed::along([b.x, sea + 0.1, b.z], [cos(b.angle), 0.0, sin(b.angle)], b.scale, 0.0)
}

/// Balloons for places that have no list of their own: x, y, z, size.
const BALLOONS: [[f64; 4]; 5] = [
    [-330.0, 250.0, -150.0, 1.0],
    [420.0, 330.0, -900.0, 1.0],
    [-900.0, 300.0, -700.0, 1.1],
    [240.0, 190.0, 330.0, 0.8],
    [-150.0, 360.0, -1350.0, 1.1],
];
/// A balloon drifts to and fro and turns slowly; i makes it differ from the others.
fn drifting([x, y, z, s]: &[f64; 4], i: f64, t: f64) -> Placed {
    let p = [x + 40.0 * sin(t * 0.021 + i), y + 9.0 * sin(t * 0.09 + i * 2.0), z + 50.0 * cos(t * 0.017 + i)];
    Placed::along(p, [cos(i + t * 0.02), 0.0, sin(i + t * 0.02)], *s, 0.0)
}

/// How far the big wheel has turned after t seconds.
fn wheel_angle(t: f64) -> f64 {
    t * 0.05
}
fn wheel_at(w: &Wheel, t: f64) -> Placed {
    let (c, s, u, v) = (cos(wheel_angle(t)), sin(wheel_angle(t)), w.u, w.v);
    let rows = [[u[0] * c, -u[0] * s, v[0], w.c[0]], [s, c, 0.0, w.c[1]], [u[1] * c, -u[1] * s, v[1], w.c[2]]];
    Placed { m: rows.map(|r| r.map(|v| v as f32)), own: [0.0; 2] }
}
/// A cabin keeps upright while the wheel turns.
fn gondola_at(w: &Wheel, i: usize, t: f64) -> Placed {
    let (q, r) = (wheel_angle(t) + i as f64 / w.n as f64 * TAU, w.r + 0.6);
    let p = [w.c[0] + w.u[0] * cos(q) * r, w.c[1] + sin(q) * r, w.c[2] + w.u[1] * cos(q) * r];
    Placed::along(p, [w.u[0], 0.0, w.u[1]], 1.0, 0.0)
}
