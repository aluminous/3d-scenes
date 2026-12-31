//! Whoever is on the move near the camera: cars that follow each other, brake and let people cross, buses that pull in
//! at their stops, cyclists, people who walk, wait at the curb and step round one another. A small simulation, kept up
//! only inside a window that travels with the camera.

mod arrivals;
mod buses;
mod crossings;
mod crowd;
mod cyclists;
mod footway;
mod newcomers;
mod records;
mod routes;
mod showing;
mod steering;
mod steps;
mod stops;
mod traffic;
mod umbrellas;
mod viewer;
mod walkers;

pub use records::{Beam, Mover, lights};
pub use viewer::Me;

use crate::builder::Chunk;
use crate::env::{Env, Weather};
use crate::fleet::bus;
use crate::math::*;
use arrivals::{Arrivals, Reach};
use crossings::Turn;
use crowd::{Crowd, Id};
use records::Records;
use routes::Moment;
use steering::Neighbor;
use stops::Stop;
use traffic::Car;

/// Both sides of the street, and both ways along it.
const BOTH: [f64; 2] = [1., -1.];

/// What weather and hour mean to everybody.
#[derive(Clone, Copy, Debug, Default)]
struct Day {
    wet: bool,
    cold: bool,
    /// How many of all people are out, 0 to 1.
    crowd: f64,
    /// Meters from one car to the next, more or less.
    gap: f64,
    /// How much of their usual speed drivers dare.
    grip: f64,
}

impl Day {
    fn new(env: &Env, w: &Weather) -> Self {
        let rush = |hour: f64, hours: f64| (-((env.hour - hour) / hours).powi(2)).exp();
        let traffic = rush(8.6, 1.3) + rush(17.6, 1.6);
        let wet = w.rain > 0.18;
        let stays_in = |is_bad, crowd| if is_bad { crowd } else { 1. };
        Self {
            wet,
            cold: w.snow > 0.1,
            crowd: stays_in(wet, 0.55) * (1. - 0.55 * env.night) * stays_in(w.storm > 0.5, 0.6),
            gap: (30. + 46. * env.night - 9. * traffic) / if wet { 0.95 } else { 1. },
            grip: if wet || w.snow > 0.3 { 0.86 } else { 1. },
        }
    }
}

/// Everything and everybody that moves.
#[derive(Clone, Debug)]
pub struct Life {
    rng: Rng,
    reach: Reach,
    /// Seconds simulated so far.
    now: f64,
    day: Day,
    /// Where the camera is. The window travels with it.
    eye: Vec3,
    /// False until the first step.
    has_begun: bool,

    /// All vehicles, by the way they go along the avenue: see [`BOTH`].
    roads: [Vec<Car>; 2],
    crowd: Crowd,
    /// The viewer, if they are on foot.
    viewer: Option<Id>,
    stops: Vec<Stop>,
    turns: Vec<Turn>,
    arrivals: Arrivals,

    records: Records,
    /// The seats of a bus.
    seats: Vec<[f64; 3]>,
    /// Used while somebody looks for a way through the others, and kept so that this needs no new memory.
    near: Vec<Neighbor>,
}

impl Life {
    /// `few`: 1, or less for slow devices, to look less far ahead.
    pub fn new(few: f64) -> Self {
        Self {
            rng: Rng::new(1),
            reach: Reach::new(few),
            now: 0.,
            day: Day::default(),
            eye: Vec3::ZERO,
            has_begun: false,
            roads: [Vec::new(), Vec::new()],
            crowd: Crowd::default(),
            viewer: None,
            stops: Vec::new(),
            turns: Vec::new(),
            arrivals: Arrivals::default(),
            records: Records::default(),
            seats: bus::seats(),
            near: Vec::new(),
        }
    }

    /// Everybody moves on by `dt` seconds, a viewer on foot as well: see [`Self::me`]. `eye`: where the camera is.
    pub fn step(&mut self, eye: Vec3, dt: f64, weather: &Weather, env: &Env) {
        const LONGEST: f64 = 0.05;
        self.day = Day::new(env, weather);
        let mut meters = eye.z - self.eye.z;
        self.eye = eye;
        if meters.abs() > 60. || !self.has_begun {
            self.restart();
            meters = 0.;
        }
        let whole = dt.min(0.3);
        let steps = (whole / LONGEST).ceil();
        for left in (0..steps as i32).rev() {
            // the camera comes along bit by bit
            self.move_on(eye.z - meters * f64::from(left) / steps, whole / steps);
        }
    }

    /// Writes down what everybody looks like: see [`Self::movers`] and [`Self::beams`]. `eye`: where the camera is by
    /// now. `time`, in seconds, says how far everything on a set route is, and `dt` how long ago the last picture was.
    /// `stretches`: those parts of the street that are there, and where they begin.
    pub fn show<'a>(
        &mut self,
        eye: Vec3,
        time: f64,
        dt: f64,
        env: &Env,
        stretches: impl Iterator<Item = (f64, &'a Chunk)>,
    ) {
        let z = self.eye.z;
        let now = Moment { time, dt };
        self.records.begin(eye);
        self.show_vehicles(z, env);
        self.show_people();
        for (start, chunk) in stretches {
            self.show_routes(&chunk.ways, start, z, now, env);
        }
        self.show_boats(z, now);
    }

    /// Everything that [`Self::show`] has found.
    pub fn movers(&self) -> &[Mover] {
        &self.records.movers
    }

    /// The headlights that are on.
    pub fn beams(&self) -> &[Beam] {
        &self.records.beams
    }

    /// Somewhere else altogether: starts afresh, and lets it run for a while unseen so that nobody is caught on a grid.
    fn restart(&mut self) {
        let z = self.eye.z;
        self.has_begun = true;
        self.rng = Rng::new((z / 8.).floor() as i32 * 31 + 7);
        self.roads.iter_mut().for_each(Vec::clear);
        self.stops.clear();
        self.turns.clear();
        self.arrivals = Arrivals::default();
        let viewer = self.viewer.map(|id| self.crowd[id]);
        self.crowd.clear();
        // whoever watches on foot waits meanwhile
        self.viewer = viewer.map(|mut w| {
            (w.pace, w.speed) = (0., 0.);
            w.off = w.footway(w.z).favorite;
            self.crowd.add(w)
        });
        self.fill(z);
        for _ in 0..90 {
            self.move_on(z, 0.1);
        }
        if let (Some(id), Some(before)) = (self.viewer, viewer) {
            (self.crowd[id].pace, self.crowd[id].speed) = (before.pace, before.pace);
        }
    }

    /// `z`: where the camera is by then.
    fn move_on(&mut self, z: f64, dt: f64) {
        self.now += dt;
        self.arrive(z);
        self.walk(dt);
        for road in 0..self.roads.len() {
            self.drive(road, dt);
        }
    }

    /// Everything on wheels that goes one way: 1 or -1.
    fn road(&self, way: f64) -> &[Car] {
        &self.roads[usize::from(way < 0.)]
    }
}

#[cfg(test)]
mod tests {
    use super::crowd::{Doing, Walker};
    use super::*;
    use crate::env::environment;

    /// Goes on for some seconds. The camera stays where it is, or with a viewer on foot.
    fn wait(life: &mut Life, z: f64, seconds: i32) {
        let env = environment(17.6, &Weather::CLEAR);
        for k in 0..seconds * 20 {
            let eye = life.me().map_or(v3(0., 12., z), |me| me.feet + v3(0., 1.64, 0.));
            life.step(eye, 0.05, &Weather::CLEAR, &env);
            life.show(eye, f64::from(k) * 0.05, 0.05, &env, std::iter::empty());
        }
    }

    #[test]
    fn a_viewer_on_foot_gets_along() {
        let mut life = Life::new(1.);
        assert!(life.me().is_none());
        // from the first moment on, and at another place without having left the first one
        for (z, side) in [(60., 1.), (640., -1.)] {
            life.join(z, side, 1.35);
            wait(&mut life, z, 30);
            let me = life.me().expect("somebody walks");
            assert_eq!(me.side, side);
            assert!(me.z > z + 15. && me.z < z + 65., "{} m from {z}", me.z - z);
        }
        life.leave();
        assert!(life.me().is_none());
        wait(&mut life, 640., 1);
    }

    #[test]
    fn nobody_waits_for_ever() {
        // a crossing with a bus stop just behind it, so that buses, cyclists and people all depend on each other
        let mut life = Life::new(0.5);
        let places = |life: &Life| life.roads.iter().flatten().map(|car| (car.seed, car.along)).collect::<Vec<_>>();
        let mut before = Vec::new();
        for _ in 0..8 {
            wait(&mut life, 440., 60);
            let now = places(&life);
            assert!(now.iter().all(|car| !before.contains(car)), "somebody has not moved for a minute");
            before = now;
        }
    }

    #[test]
    fn nobody_is_run_over() {
        // a bus on its way to a stop has to wait on the stripes here, until a bicycle is past
        let env = environment(17.6, &Weather::CLEAR);
        let is_inside = |w: &Walker, car: &Car| {
            let across = (w.off + car.way * car.off).abs() - car.model.width / 2.;
            let along = (w.z - car.way * car.along).abs() - car.model.length / 2.;
            across.max(along) < -0.1
        };
        let mut life = Life::new(1.);
        for k in 0..1200 {
            life.step(v3(0., 12., 7352.), 0.05, &Weather::CLEAR, &env);
            for w in life.crowd.iter().filter(|w| matches!(w.doing, Doing::Crossing { .. })) {
                let is_run_over = life.roads.iter().flatten().any(|car| is_inside(w, car));
                assert!(!is_run_over, "somebody at {:.1}, after {:.1} s", w.z, f64::from(k) * 0.05);
            }
        }
    }

    #[test]
    fn traffic_does_not_dry_up() {
        // about as fast as the cars themselves, so that few come into the window at either end
        let env = environment(15., &Weather::CLEAR);
        for speed in [8., 12.] {
            let mut life = Life::new(0.5);
            let mut seen = 0;
            for k in 0..12_000 {
                let eye = v3(0., 12., f64::from(k) * 0.05 * speed);
                life.step(eye, 0.05, &Weather::CLEAR, &env);
                if k >= 9_000 {
                    seen += life.road(1.).iter().filter(|car| !car.is_bike()).count();
                }
            }
            assert!(seen > 6 * 3_000, "{} cars on average at {speed} m/s", seen as f64 / 3_000.);
        }
    }

    #[test]
    fn everything_can_be_drawn() {
        let mut life = Life::new(1.);
        for z in [60., 230., 640., 2905., 4290.] {
            wait(&mut life, z, 10);
            assert!(life.movers().len() > 20, "a lonely place at {z}");
            assert!(bytemuck::cast_slice::<_, f32>(life.movers()).iter().all(|v| v.is_finite()));
        }
    }
}
