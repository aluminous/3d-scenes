//! Everything that moves, advanced together in fixed steps: the lean of the block, the water,
//! the yacht, fingers in the water, and the spray they throw up.
//!
//! Block space turns with the block. Gravity is worked out in block space, so when the block
//! leans the water simply runs to the low side and the yacht goes with it.

use std::f64::consts::TAU;

use crate::boat::{Boat, Grab};
use crate::cubes::Cube;
use crate::math::{M3, M4, V3, clamp01, ease, mix, random, smooth, some, unturn, v3};
use crate::ocean::{COARSE, Detail, GRAVITY, HALF, Ocean};
use crate::reach::Ray;
use crate::spray::Spray;
use crate::things::Kind;

pub const STEP: f64 = 1.0 / 120.0;
const MOST_LEAN: f64 = 10.5 * TAU / 360.0;
const MOST_SPLASHES: usize = 12;

/// Whatever lives or floats in a cube. It is handed the world without itself in it.
pub trait Life {
    /// What it looks like, as placed by `show`.
    fn kinds(&self) -> &[Kind];
    fn reset(&mut self);
    /// Pushes other things about, before the water takes a step of dt.
    fn feel(&mut self, _world: &mut World, _dt: f64) {}
    /// Presses on the water.
    fn press(&self, _ocean: &mut Ocean) {}
    fn live(&mut self, world: &mut World, dt: f64);
    /// Places everything as it is `ahead` seconds after the last step.
    fn show(&mut self, world: &World, ahead: f64);
    /// What a ray in block space meets, if that is anything to poke.
    fn find(&self, world: &World, ray: &Ray) -> Option<Found>;
    fn poke(&mut self, world: &mut World, found: Found);
    /// Whether something there would stop the yacht.
    fn bars(&self, _x: f64, _z: f64) -> bool {
        false
    }
    /// Something afloat at a point of the water that a finger can take hold of.
    fn catch(&self, _x: f64, _z: f64) -> Option<Held> {
        None
    }
}

/// Something to poke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Found {
    /// Its number means something only to the life that found it.
    Animal(usize),
    /// A wall of ice: where, and which way it faces.
    Ice(V3, V3),
}

/// Something that a finger holds: its number, where on it, and for how long.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub what: usize,
    pub at: [f64; 2],
    pub age: f64,
}

/// A finger in the water.
#[derive(Clone, Copy)]
pub struct Finger {
    pub id: i32,
    pub x: f64,
    pub z: f64,
    /// Where it is going. The water follows with a little delay.
    pub to: [f64; 2],
    pub v: [f64; 2],
    pub held: Option<Held>,
}

/// Where the yacht should head, with a power from 0 to 1.
#[derive(Clone, Copy)]
pub struct Heading {
    pub dir: [f64; 2],
    pub power: f64,
}

/// Coarse picture of the surface, see `Ocean::coarse`.
pub struct Flow(pub Vec<[f32; 4]>);

impl Flow {
    /// The water at a point: its speed along x and z, how fast it rises, and its height.
    pub fn at(&self, x: f64, z: f64) -> [f64; 4] {
        let at = |v: f64| ((v + HALF) / (2.0 * HALF) * COARSE as f64 - 0.5).clamp(0.0, COARSE as f64 - 1.001);
        let (u, v) = (at(x), at(z));
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (u - i as f64, v - j as f64);
        let [near, far] = [j, j + 1].map(|j| [i, i + 1].map(|i| self.0[j * COARSE + i].map(f64::from)));
        std::array::from_fn(|k| mix(mix(near[0][k], near[1][k], a), mix(far[0][k], far[1][k], a), b))
    }
    /// Height of the water at a point.
    pub fn height(&self, x: f64, z: f64) -> f64 {
        self.at(x, z)[3]
    }
}

pub struct World {
    pub ocean: Ocean,
    pub boat: Boat,
    pub spray: Spray,
    pub life: Option<Box<dyn Life>>,
    /// Height of the ground, without small relief.
    pub ground: fn(f64, f64) -> f64,
    /// Of the room, below the block.
    pub floor: f64,
    pivot: V3,
    from: [f64; 5],
    pub time: f64,
    /// Time that has passed since the last step.
    pub left: f64,
    count: u64,

    /// How far the block leans towards x and z, radians.
    pub lean: [f64; 2],
    lean_speed: [f64; 2],
    lean_want: [f64; 2],
    /// Sideways pull from a tilted or shaken phone.
    pub pull: [f64; 2],
    r: M3,
    pub gravity: V3,

    pub fingers: Vec<Finger>,
    pub heading: Option<Heading>,
    /// Throttle and rudder from the keyboard.
    pub keys: [f64; 2],
    route: Option<f64>, // the opening run to the anchorage, and when it ends at the latest

    pub flow: Flow,
    /// x, z, radius and strength of what stirred up foam since they were last cleared.
    pub splashes: Vec<[f32; 4]>,
    /// How much the propellers churn the water.
    pub wash: f64,
    wet: f64,
    sea_want: f64,
}

/// The attitude of a block that leans by these angles towards x and z.
fn turned([x, z]: [f64; 2]) -> M3 {
    let a = x.hypot(z);
    if a > 1e-6 { M3::from_axis_angle(v3(z / a, 0.0, -x / a), a) } else { M3::IDENTITY }
}

impl World {
    pub fn new(cube: &Cube, life: Option<Box<dyn Life>>, detail: Detail) -> Self {
        let mut w = World {
            ocean: Ocean::new(cube.depth, STEP, detail),
            boat: Boat::new(cube.home),
            spray: Spray::default(),
            life,
            ground: cube.ground.height,
            floor: cube.base - 1.3,
            pivot: v3(0.0, (cube.base + 0.1) / 2.0, 0.0), // the block turns about its middle
            from: cube.from,
            time: 0.0,
            left: 0.0,
            count: 0,
            lean: [0.0; 2],
            lean_speed: [0.0; 2],
            lean_want: [0.0; 2],
            pull: [0.0; 2],
            r: M3::IDENTITY,
            gravity: v3(0.0, -GRAVITY, 0.0),
            fingers: vec![],
            heading: None,
            keys: [0.0; 2],
            route: None,
            flow: Flow(vec![[0.0; 4]; COARSE * COARSE]),
            splashes: vec![],
            wash: 0.0,
            wet: 0.0,
            sea_want: 0.3,
        };
        w.pose();
        w.settle();
        w
    }

    /// Lets the life of the cube do something with the rest of the world.
    pub fn with_life<R>(&mut self, act: impl FnOnce(&mut dyn Life, &mut World) -> R) -> Option<R> {
        let mut life = self.life.take()?;
        let result = act(&mut *life, self);
        self.life = Some(life);
        Some(result)
    }

    /// What lives here looks like this, as placed by its `show`.
    pub fn kinds(&self) -> &[Kind] {
        self.life.as_ref().map_or(&[], |life| life.kinds())
    }

    // ---------------------------------------------------------------- things that people do

    /// Changes the sea state, from 0 (glassy) to 1 (gale): right now, or in a moment.
    pub fn set_sea(&mut self, s: f64, now: bool) {
        self.sea_want = s;
        if now {
            self.ocean.set_sea(s);
        }
    }

    /// Leans the block. x, z: direction in the horizontal plane, length 0..1
    pub fn set_lean(&mut self, x: f64, z: f64) {
        let f = MOST_LEAN / x.hypot(z).max(1.0);
        self.lean_want = [x * f, z * f];
    }

    /// A sideways pull on everything, in units of gravity.
    pub fn set_pull(&mut self, x: f64, z: f64) {
        self.pull = [x * GRAVITY, z * GRAVITY];
    }

    /// A sharp shake throws up water in a few places at once.
    pub fn shake(&mut self, power: f64) {
        for _ in 0..2 {
            let (x, z) = ((random() - 0.5) * 8.6, (random() - 0.35) * 7.0);
            let h = self.height_at(x, z);
            if h - (self.ground)(x, z) < 0.4 {
                continue;
            }
            self.ocean.drop(x, z, 0.3, 0.12 * power);
            self.spray.crown(v3(x, h, z), 0.45 * power * random(), 0.2, V3::ZERO);
            self.splash(x, z, 0.3, 0.5 * power);
        }
    }

    /// Puts a finger in the water.
    pub fn touch(&mut self, id: i32, x: f64, z: f64) {
        self.lift(id);
        let held = self.life.as_ref().and_then(|l| l.catch(x, z));
        self.fingers.push(Finger { id, x, z, to: [x, z], v: [0.0; 2], held });
        if held.is_some() {
            return;
        }
        let h = self.height_at(x, z);
        let shallow = clamp01((h - (self.ground)(x, z)) / 0.5);
        self.ocean.drop(x, z, 0.24, 0.24 * shallow);
        self.spray.crown(v3(x, h, z), 0.28 * shallow, 0.14, V3::ZERO);
        self.splash(x, z, 0.24, 0.5 * shallow);
    }
    pub fn drag(&mut self, id: i32, x: f64, z: f64) {
        if let Some(f) = self.fingers.iter_mut().find(|f| f.id == id) {
            f.to = [x, z].map(|v| v.clamp(-HALF, HALF));
        }
    }
    pub fn lift(&mut self, id: i32) {
        self.fingers.retain(|f| f.id != id);
    }

    pub fn grab_boat(&mut self, point: V3) {
        self.route = None;
        self.boat.grab = Some(Grab { at: unturn(&self.boat.r, point - self.boat.pos), to: point });
    }
    pub fn drag_boat(&mut self, point: V3) {
        if let Some(grab) = &mut self.boat.grab {
            const EDGE: f64 = HALF - 0.7;
            grab.to = point.clamp(v3(-EDGE, -0.6, -EDGE), v3(EDGE, 4.0, EDGE));
        }
    }
    pub fn drop_boat(&mut self) {
        self.boat.grab = None;
    }

    pub fn reset(&mut self) {
        self.ocean.calm();
        self.fingers.clear();
        self.spray.clear();
        self.lean_want = [0.0; 2];
        self.pull = [0.0; 2];
        self.heading = None;
        self.route = None;
        self.boat.reset();
        if let Some(life) = &mut self.life {
            life.reset();
        }
        self.settle();
    }
    /// Lets the water make room for what floats in it.
    fn settle(&mut self) {
        self.ocean.begin();
        self.boat.press(&mut self.ocean);
        if let Some(life) = &self.life {
            life.press(&mut self.ocean);
        }
        self.ocean.settle();
    }

    /// The yacht motors in from the open side and drops anchor.
    pub fn arrive(&mut self) {
        let [x, z, yaw, vx, vz] = self.from;
        self.boat.put(x, z, yaw);
        self.boat.v = v3(vx, 0.0, vz);
        self.ocean.calm();
        self.settle();
        self.route = Some(self.time + 6.0);
    }

    // ---------------------------------------------------------------- queries

    /// Height of the water at a point, from the coarse grid.
    pub fn height_at(&self, x: f64, z: f64) -> f64 {
        self.flow.height(x, z)
    }

    /// Distance over the water from a point to the hull of the yacht.
    pub fn off_yacht(&self, p: V3) -> f64 {
        self.boat.off_keel(p).0.length() - 0.42
    }

    /// Block space to world space, `ahead` seconds after the last step.
    pub fn matrix(&self, ahead: f64) -> M4 {
        let r = if ahead > 0.0 { turned([0, 1].map(|k| self.lean[k] + self.lean_speed[k] * ahead)) } else { self.r };
        M4::from_mat3_translation(r, self.pivot - r * self.pivot)
    }

    /// Stirs up foam.
    pub fn splash(&mut self, x: f64, z: f64, radius: f64, strength: f64) {
        let new = [x, z, radius, strength].map(|v| v as f32);
        if self.splashes.len() < MOST_SPLASHES {
            self.splashes.push(new);
        } else if let Some(weakest) = self.splashes.iter_mut().min_by(|a, b| a[3].total_cmp(&b[3])).filter(|s| s[3] < new[3]) {
            *weakest = new;
        }
    }

    // ---------------------------------------------------------------- time

    /// Moves on by dt seconds, in whole steps; `left` is what remains. Returns how much time was really simulated.
    pub fn advance(&mut self, dt: f64) -> f64 {
        self.left += dt.min(0.1);
        let n = (self.left / STEP).floor();
        self.left -= n * STEP;
        let n = n.min(8.0); // on a slow machine time runs slower rather than stalling
        if n < 1.0 {
            return 0.0;
        }
        let span = n * STEP;
        if (self.sea_want - self.ocean.sea).abs() > 1e-3 {
            self.ocean.set_sea(mix(self.ocean.sea, self.sea_want, ease(span, 0.5)));
        }
        for _ in 0..n as usize {
            self.step();
        }
        self.ocean.coarse(&mut self.flow.0);
        self.scatter(span);
        self.with_life(|life, world| life.live(world, span));
        self.time += span;
        span
    }

    fn pose(&mut self) {
        self.r = turned(self.lean);
        self.gravity = unturn(&self.r, v3(0.0, -GRAVITY, 0.0)) + v3(self.pull[0], 0.0, self.pull[1]);
        self.ocean.body = [self.gravity.x, self.gravity.z];
    }

    fn step(&mut self) {
        for k in 0..2 {
            const W: f64 = 6.5; // a heavy block on a damped spring
            self.lean_speed[k] += (W * W * (self.lean_want[k] - self.lean[k]) - 2.0 * W * self.lean_speed[k]) * STEP;
            self.lean[k] += self.lean_speed[k] * STEP;
        }
        self.pose();
        self.steer();
        let still = self.ocean.body[0].hypot(self.ocean.body[1]) < 0.25;
        self.boat.wind = [self.ocean.wind.cos(), self.ocean.wind.sin()];
        self.boat.sea = self.ocean.sea;
        self.ocean.listen();
        self.boat.feel(&self.ocean, self.ground, STEP, self.gravity, still);
        self.with_life(|life, world| life.feel(world, STEP));
        self.ocean.begin();
        self.boat.press(&mut self.ocean);
        if let Some(life) = &self.life {
            life.press(&mut self.ocean);
        }
        for f in &mut self.fingers {
            if f.held.is_some() {
                continue;
            }
            let was = [f.x, f.z];
            f.x = mix(f.x, f.to[0], ease(STEP, 0.035));
            f.z = mix(f.z, f.to[1], ease(STEP, 0.035));
            f.v[0] = mix(f.v[0], (f.x - was[0]) / STEP, ease(STEP, 0.05));
            f.v[1] = mix(f.v[1], (f.z - was[1]) / STEP, ease(STEP, 0.05));
            let room = clamp01((self.flow.height(f.x, f.z) - (self.ground)(f.x, f.z)) / 0.6);
            let depth = (0.16 + 0.5 * smooth(0.0, 6.0, f.v[0].hypot(f.v[1]))) * room;
            self.ocean.push(f.x, f.z, 0.24, GRAVITY * depth * TAU * 0.24 * 0.24);
        }
        self.ocean.step();
        self.count += 1;
        if self.count % 2 == 1 {
            self.ocean.tame();
        }
    }

    fn steer(&mut self) {
        let boat = &mut self.boat;
        boat.twist = 0.0;
        if boat.grab.is_some() {
            boat.throttle = 0.0;
            return;
        }
        let [throttle, rudder] = self.keys;
        if throttle != 0.0 || rudder != 0.0 {
            self.route = None;
            boat.throttle = if throttle != 0.0 { throttle } else { 0.12 };
            boat.rudder = rudder;
            boat.twist = rudder * if throttle != 0.0 { 0.35 } else { 0.9 };
            return;
        }
        let (mut dir, mut power) = ([0.0; 2], 0.0);
        if let Some(heading) = self.heading {
            self.route = None;
            Heading { dir, power } = heading;
        } else if let Some(until) = self.route {
            let to = [boat.home[0] - boat.pos.x, boat.home[1] - boat.pos.z];
            let far = to[0].hypot(to[1]);
            dir = to.map(|v| v / far.max(1e-9));
            if self.time > until || (far < 1.3 && boat.speed() < 0.15) {
                self.route = None;
            } else if far > 0.9 + boat.speed() * 0.95 {
                power = 0.8;
            } else {
                // Astern, to take the way off
                boat.throttle = -0.55 * clamp01(boat.speed());
                boat.rudder = 0.0;
                return;
            }
        }
        if power < 0.02 {
            boat.throttle = 0.0;
            boat.rudder = 0.0;
            return;
        }
        let f = boat.forward();
        let error = (f.x * dir[1] - f.z * dir[0]).atan2(f.x * dir[0] + f.z * dir[1]);
        boat.rudder = (error * 1.5 + boat.w.y * 0.55).clamp(-1.0, 1.0);
        boat.twist = (error * 1.3 + boat.w.y * 0.7).clamp(-1.0, 1.0) * smooth(0.15, 0.8, error.abs()) * (power * 2.0).min(1.0);
        boat.throttle = power * mix(1.0, 0.12, smooth(0.5, 1.3, error.abs()));
    }

    /// Spray, foam and ripples from whatever happened during the last steps.
    fn scatter(&mut self, dt: f64) {
        // The hull hitting the water
        for (i, hit) in std::mem::take(&mut self.boat.hits).into_iter().enumerate() {
            let power = clamp01(hit.power / 1.3);
            self.splash(hit.at.x, hit.at.z, 0.26 + 0.24 * power, 0.35 + power);
            if i < 8 {
                self.spray.crown(hit.at, power * 0.65, 0.2, v3(hit.speed[0], 0.0, hit.speed[1]));
            }
        }

        // Bow wave
        let (speed, forward, starboard) = (self.boat.speed(), self.boat.forward(), self.boat.r.z_axis);
        let fast = smooth(1.1, 2.3, speed) * clamp01(self.boat.afloat);
        if fast > 0.0 {
            for side in [-1.0, 1.0] {
                for _ in 0..some(fast * 90.0 * dt) {
                    let mut at = self.boat.to_block(v3(1.22 - random() * 0.35, 0.03, side * (0.10 + 0.16 * random())));
                    at.y = at.y.max(self.height_at(at.x, at.z));
                    let out = side * (0.5 + 0.8 * random()) * (0.5 + 0.5 * fast);
                    let mut v = forward * speed * 0.55 + starboard * out;
                    v.y = 0.35 + 1.1 * random().powf(1.5) * fast;
                    self.spray.add(at, v, 0.005 + 0.010 * random().powi(2));
                }
                let at = self.boat.to_block(v3(1.0, 0.0, side * 0.36));
                self.splash(at.x, at.z, 0.16, fast * dt * 2.6);
            }
        }
        // Water running off a hull that has just been lifted out
        self.wet = if self.boat.afloat > 0.05 { 1.0 } else { self.wet * (-dt / 0.7).exp() };
        if self.boat.afloat < 0.05 {
            for _ in 0..some(self.wet * dt * 150.0) {
                let at = self.boat.to_block(v3(-1.3 + 2.4 * random(), -0.12, (random() - 0.5) * 0.4));
                let v = self.boat.v * v3(1.0, 0.5, 1.0);
                self.spray.add(at, v, 0.007 + 0.008 * random());
            }
        }
        // The propellers
        self.wash = self.boat.throttle.abs() * self.boat.bite();
        if self.wash > 0.3 && random() < self.wash * dt * 34.0 {
            let at = self.boat.to_block(v3(-1.62, 0.02, (random() - 0.5) * 0.5));
            let v = v3(-forward.x * 0.8 * random(), 0.4 + 0.9 * random(), -forward.z * 0.8 * random());
            self.spray.add(at, v, 0.005 + 0.008 * random());
        }

        // Fingers
        for i in 0..self.fingers.len() {
            let Finger { x, z, v: [vx, vz], .. } = self.fingers[i];
            let v = vx.hypot(vz);
            let s = smooth(1.0, 7.0, v);
            if s <= 0.0 {
                continue;
            }
            self.splash(x, z, 0.2, s * dt * 11.0);
            let (at, along, across) = (v3(x, self.height_at(x, z) + 0.03, z), v3(vx, 0.0, vz), v3(-vz / v, 0.0, vx / v));
            for _ in 0..some(s * 260.0 * dt) {
                let side = if random() < 0.5 { -1.0 } else { 1.0 };
                let out = (0.3 + 0.9 * random()) * (0.4 + s);
                let up = (0.8 + 2.0 * random().powf(1.5)) * (0.4 + 0.8 * s);
                self.spray.add(at + across * (side * 0.14), along * 0.3 + across * (side * out) + V3::Y * up, 0.007 + 0.014 * random().powi(2));
            }
        }

        // A slosh that runs up the glass throws water over the rim
        for k in 0..COARSE {
            for out in [V3::X, V3::NEG_X, V3::Z, V3::NEG_Z] {
                let edge = |n: f64| if n > 0.0 { COARSE - 1 } else if n < 0.0 { 0 } else { k };
                let [_, _, up, h] = self.flow.0[edge(out.z) * COARSE + edge(out.x)].map(f64::from);
                if up < 0.6 || h < 0.35 {
                    continue;
                }
                let along = v3(out.z.abs(), 0.0, out.x.abs());
                let at = out * HALF + along * (((k as f64 + random()) / COARSE as f64 - 0.5) * 2.0 * HALF);
                if h - (self.ground)(at.x, at.z) < 0.6 {
                    continue;
                }
                let s = smooth(0.6, 1.3, up) * smooth(0.35, 1.1, h);
                if random() < s * dt * 5.0 {
                    self.splash(at.x, at.z, 0.35, 0.5 * s);
                }
                for _ in 0..some(s * 150.0 * dt) {
                    let (far, side) = (0.15 + 1.1 * random().powi(2), (random() - 0.5) * 0.7);
                    let rise = up * 0.8 + 2.2 * s * random().powi(2);
                    let side = v3(out.z, 0.0, out.x) * side;
                    self.spray.add(at + V3::Y * (h + 0.03), out * far + side + V3::Y * rise, 0.004 + 0.015 * random().powi(3));
                }
            }
        }

        // Drops that fall back in leave rings
        let flow = &self.flow;
        self.spray.step(dt, self.gravity, |x, z| flow.height(x, z), self.floor);
        for [x, z, size] in self.spray.landed.iter().take(3) {
            self.ocean.drop(*x, *z, 0.075, size * 1.4);
        }
    }
}
