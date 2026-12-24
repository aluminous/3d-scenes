//! The humpback whale. It cruises in rings, comes up for air now and then, and leaps when it feels like it.

use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

use crate::math::{V3, clamp01, ease, mix, random, smooth, some, v3};
use crate::swim::{Bounds, Swimmer, along, keep_in};
use crate::things::Kind;
use crate::world::World;

/// Where along its body it is watched as it goes through the surface.
const STATIONS: [f64; 7] = [0.05, 0.18, 0.32, 0.46, 0.60, 0.74, 0.90];
const MIDDLE: f64 = 0.42; // where it balances
const BANK: f64 = 0.35; // how far it leans into a turn

/// What it is doing.
#[derive(Clone, Copy)]
enum Mode {
    Cruise,
    Rise, // comes up for air
    Arch, // goes over the top, with a rounded back
    Charge { ahead: V3, fall: V3 }, // turns up and drives for the surface, to leap ahead and then fall over to one side
    Fly(Flight),
}

/// A leap once it has let go of its path: it flies like a thrown stick.
#[derive(Clone, Copy)]
struct Flight {
    at: V3, // its middle
    v: V3,
    nose: V3, // which way that points
    back: V3,
    topple: V3, // how it turns, radians a second
    roll: f64,  // and about its own length
    bent: [V3; 4], // how far the path that it came up on had bent it
    age: f64,
    sunk: f64,  // for how long it has been back in the water
}

/// How far it has to move back when a point p of it is too near the glass.
fn off_glass(p: V3, dt: f64) -> V3 {
    let p = p.with_y(0.0);
    (p.clamp(V3::splat(-4.3), V3::splat(4.3)) - p) * (3.0 * dt)
}

impl Flight {
    fn new(body: &Swimmer, fall: V3) -> Self {
        let (nose, roll) = (body.dir, if random() < 0.5 { -1.35 } else { 1.35 });
        let (at, v, topple) = (body.at(MIDDLE), (nose * 1.6 + fall * 0.75).with_y(4.15), V3::Y.cross(fall) * 0.92);
        let mut flight = Flight { at, v, nose, back: body.back(), topple, roll, bent: [V3::ZERO; 4], age: 0.0, sunk: 0.0 };
        let (bent, flat) = (body.spine(0.0), flight.spine(body.size, 0.0));
        flight.bent = std::array::from_fn(|i| bent[i] - flat[i]);
        flight
    }
    /// size: from nose to tail. level: height of the water under it.
    fn step(&mut self, size: f64, level: f64, dt: f64) {
        let wet = self.sunk > 0.0;
        self.age += dt;
        self.v.y -= if wet { 0.6 } else { 5.2 } * dt;
        if wet {
            self.v *= 1.0 - 2.6 * dt;
            // and turns away from the glass as it sinks
            let side = self.nose.x * self.at.z - self.nose.z * self.at.x;
            self.topple = self.topple.lerp(V3::Y * 1.1 * side.signum(), ease(dt, 0.4));
            self.roll *= 1.0 - 2.2 * dt;
        }
        self.at += self.v * dt;
        let spin = self.topple + self.nose * self.roll;
        let turned = |a: V3| (a + spin.cross(a) * dt).normalize_or_zero();
        let (nose, back) = (turned(self.nose), turned(self.back));
        (self.nose, self.back) = (nose, (back - nose * back.dot(nose)).normalize_or_zero());
        if self.at.y < level + 0.1 && self.v.y < 0.0 {
            self.sunk += dt;
        }
        if wet {
            // Neither its nose nor its tail goes through the glass
            for s in [MIDDLE, MIDDLE - 1.0] {
                self.at += off_glass(self.at + nose * (s * size), dt);
            }
        }
    }
    fn spine(&self, size: f64, ahead: f64) -> [V3; 4] {
        let bend = 0.055 * size * (1.0 - self.sunk.min(1.0));
        let left = 1.0 - smooth(0.0, 0.6, self.age + ahead);
        std::array::from_fn(|i| {
            let s = i as f64 / 3.0;
            self.at + self.v * ahead + self.nose * ((MIDDLE - s) * size) + self.back * (bend * (2.0 * (s - MIDDLE)).powi(2)) + self.bent[i] * left
        })
    }
}

pub struct Whale {
    body: Swimmer,
    mode: Mode,
    age: f64, // of the mode
    pace: f64,
    way: f64,       // round the block: 1 clockwise, -1 not
    breath: f64,    // until it needs air
    blows: u32,     // breaths it has taken since it came up
    urge: f64,      // until it feels like leaping
    fins: f64,      // how far they are raised
    swing: f64,     // how far its tail goes
    over: [f64; 7], // how high the stations are above the water
}

impl Default for Whale {
    fn default() -> Self {
        let mut body = Swimmer::new(4.4, 2.1, v3(-0.63, -3.7, 2.63), v3(-0.972, 0.0, -0.233));
        (body.beats, body.swing) = (0.62, 0.055);
        let (breath, urge) = (9.0 + 4.0 * random(), 26.0 + 14.0 * random());
        Whale { body, mode: Mode::Cruise, age: 0.0, pace: 0.7, way: 1.0, breath, blows: 0, urge, fins: 0.0, swing: 0.75, over: [-1.0; 7] }
    }
}

impl Whale {
    /// Somebody has touched it.
    pub fn rouse(&mut self) {
        if !matches!(self.mode, Mode::Charge { .. } | Mode::Fly(_)) {
            self.urge = 0.0;
        }
    }
    /// How hard it pushes the water about.
    pub fn drive(&self) -> f64 {
        if let Mode::Fly(_) = self.mode { 0.0 } else { self.pace }
    }
    fn spine(&self, ahead: f64) -> [V3; 4] {
        if let Mode::Fly(flight) = &self.mode { flight.spine(self.body.size, ahead) } else { self.body.spine(ahead) }
    }
    /// Points along its spine.
    pub fn bones(&self) -> [V3; 7] {
        let p = self.spine(0.0);
        [0.06, 0.2, 0.35, 0.5, 0.65, 0.8, 0.95].map(|s| along(&p, s))
    }

    /// It swims in rings round the middle. This is a point on the ring, so many radians ahead of it.
    fn ring(&self, ahead: f64) -> V3 {
        let a = self.body.pos.z.atan2(self.body.pos.x) + ahead * self.way;
        v3(a.cos(), 0.0, a.sin()) * 2.7
    }
    /// The way to a point on the ring, at a height of y.
    fn round(&self, y: f64, ahead: f64) -> V3 {
        let to = (self.ring(ahead).with_y(y) - self.body.pos).normalize_or_zero();
        keep_in(&self.body, to, Bounds { wall: 4.95, reach: 1.0, look: 1.3, top: 9.0 }, |_, _| -99.0)
    }
    /// Is there room to come up along the ring?
    fn clear(&self, world: &World) -> bool {
        (1..=6).all(|i| world.off_yacht(self.ring(i as f64 * 0.3)) >= 0.95)
    }
    /// Looks for a way to leap from here: straight on and up, and down again on a clear stretch of water.
    fn aim(&self, world: &World) -> Option<Mode> {
        let (pos, ahead) = (self.body.pos, self.body.dir.with_y(0.0).normalize_or_zero());
        let out = pos.with_y(0.0) + ahead * (1.75 + (-pos.y - 1.4).max(0.0) * 0.18);
        let far = |q: V3| q.abs().max_element();
        if pos.y > -3.0 || far(out) > 3.7 || world.off_yacht(out) < 1.3 {
            return None;
        }
        let mut best = (f64::MIN, None);
        for i in 0..20 {
            let (z, x) = (i as f64 / 20.0 * TAU).sin_cos();
            let fall = v3(x, 0.0, z);
            let path = [-0.7, 0.8, 2.2, 3.4].map(|d| out + fall * d);
            let room = path.into_iter().map(|q| (4.35 - far(q)).min(world.off_yacht(q) - 1.25)).fold(9.0, f64::min);
            let score = room.min(0.5) + 0.5 * (x - z).abs() * FRAC_1_SQRT_2 + 0.35 * fall.dot(ahead); // best seen from the side
            if room > 0.0 && score > best.0 {
                best = (score, Some(Mode::Charge { ahead, fall }));
            }
        }
        best.1
    }

    fn begin(&mut self, mode: Mode) {
        (self.mode, self.age) = (mode, 0.0);
    }
    fn change_pace(&mut self, to: f64, dt: f64, tau: f64) {
        self.pace = mix(self.pace, to, ease(dt, tau));
    }

    pub fn live(&mut self, world: &mut World, dt: f64) {
        self.age += dt;
        self.breath -= dt;
        self.urge -= dt;
        let (mut lift, mut fins) = (0.0, 0.10 * (world.time * 0.5).sin());
        match self.mode {
            Mode::Cruise => {
                let roused = self.urge < 0.0;
                if roused && let Some(charge) = self.aim(world) {
                    self.begin(charge);
                } else if self.urge < -14.0 {
                    self.urge = 30.0 + 30.0 * random(); // it never got the room
                } else if !roused && self.breath < 0.0 && self.clear(world) {
                    self.blows = 0;
                    self.begin(Mode::Rise);
                }
                self.change_pace(if roused { 1.5 } else { 0.72 }, dt, 0.9);
                self.body.swim(dt, self.round(-4.3 + 0.9 * (world.time * 0.21).sin(), 0.85), self.pace, self.body.radius, BANK);
            }
            Mode::Rise => {
                self.change_pace(1.05, dt, 1.0);
                self.body.swim(dt, self.round(0.62, 0.62), self.pace, 1.9, BANK);
                if self.body.pos.y > 0.10 {
                    self.blows += 1;
                    self.begin(Mode::Arch);
                }
            }
            Mode::Arch => {
                if self.age < 0.4 && self.body.pos.y > 0.0 {
                    self.blow(world, 1.0 - self.age / 0.4, dt);
                }
                if self.blows < 2 {
                    self.change_pace(0.95, dt, 1.0);
                    self.body.swim(dt, self.round(-1.35, 0.8), self.pace, 1.9, BANK);
                    if self.body.pos.y < -0.55 {
                        self.begin(Mode::Rise);
                    }
                } else {
                    // Down again, with the tail in the air
                    lift = 0.15 * smooth(1.0, 2.6, self.age);
                    self.change_pace(1.25, dt, 1.0);
                    self.body.swim(dt, self.round(-3.4, 0.9), self.pace, 1.6, BANK);
                    if self.body.pos.y < -2.8 {
                        self.breath = 20.0 + 12.0 * random();
                        self.begin(Mode::Cruise);
                    }
                }
            }
            Mode::Charge { ahead, fall } => {
                fins = -0.5;
                let up = smooth(0.0, 0.35, self.age);
                self.change_pace(4.7, dt, 0.62);
                self.body.swim(dt, (ahead * mix(1.0, 0.17, up)).with_y(up).normalize_or_zero(), self.pace, 1.55, 0.0);
                if self.body.pos.y > 1.35 {
                    self.begin(Mode::Fly(Flight::new(&self.body, fall)));
                } else if self.age > 5.0 {
                    self.begin(Mode::Arch);
                }
            }
            Mode::Fly(mut flight) => {
                fins = 0.55;
                flight.step(self.body.size, world.height_at(flight.at.x, flight.at.z), dt);
                self.mode = Mode::Fly(flight);
                if flight.sunk > 1.1 {
                    self.land(flight);
                }
            }
        }
        if !matches!(self.mode, Mode::Fly(_)) {
            self.body.pos += off_glass(self.body.pos, dt); // it cannot always turn in time
        }
        self.body.lift = mix(self.body.lift, lift, ease(dt, 0.5));
        self.fins = mix(self.fins, fins, ease(dt, 0.35));
        let swing = if let Mode::Fly(_) = self.mode { 0.3 } else { (0.5 + 0.35 * self.pace).clamp(0.5, 1.5) };
        self.swing = mix(self.swing, swing, ease(dt, 0.35));
        self.stir(world);
    }

    /// Back to swimming, rolled over for a while yet.
    fn land(&mut self, flight: Flight) {
        let Flight { at, nose, back, .. } = flight;
        let up = (V3::Y - nose * nose.y).normalize_or_zero();
        self.body.follow(&flight.spine(self.body.size, 0.0), nose);
        self.body.bank = back.dot(nose.cross(up)).atan2(back.dot(up));
        self.way = if nose.z * at.x - nose.x * at.z > 0.0 { 1.0 } else { -1.0 }; // whichever way it now points
        (self.pace, self.blows, self.breath) = (0.8, 2, self.breath.max(12.0));
        self.urge = 45.0 + 45.0 * random();
        self.begin(Mode::Arch);
    }

    /// Breath from the blowhole: for a moment a bushy cloud hangs over the water. force: from 0 to 1.
    fn blow(&self, world: &mut World, force: f64, dt: f64) {
        let p = self.body.at(0.13) + V3::Y * 0.2;
        for _ in 0..some(240.0 * dt) {
            let (s, c) = (random() * TAU).sin_cos();
            let up = (0.8 + 3.0 * random()) * (0.45 + 0.55 * force);
            let v = self.body.dir * 0.8 + v3(c, 0.0, s) * (0.12 + 0.17 * up) * random();
            if random() < 0.5 {
                world.spray.add(p, v.with_y(up * 1.15), 0.005 + 0.007 * random());
            } else {
                world.spray.mist(p, v.with_y(up), 0.05 + 0.10 * random(), 0.9 + 0.9 * random());
            }
        }
    }

    /// What the surface makes of a big body that goes through it.
    fn stir(&mut self, world: &mut World) {
        let p = self.spine(0.0);
        let (flying, speed) = if let Mode::Fly(flight) = &self.mode { (true, flight.v.length()) } else { (false, self.pace) };
        let hard = clamp01((speed - 1.3) / 2.6);
        for (s, over) in STATIONS.into_iter().zip(&mut self.over) {
            let q = along(&p, s);
            let at = q.with_y(world.height_at(q.x, q.z));
            let was = std::mem::replace(over, q.y - at.y);
            if (*over < 0.0) == (was < 0.0) || (*over - was).abs() > 1.0 {
                continue;
            }
            let r = 0.42 * (PI * clamp01(s * 0.9 + 0.08)).sin().powf(0.8);
            if flying && *over < 0.0 {
                // Comes down flat
                world.ocean.drop(q.x, q.z, 0.5, 0.15);
                world.spray.crown(at, 0.95, r * 1.1, V3::ZERO);
                for _ in 0..6 {
                    let v = v3(random() * 1.6 - 0.8, 0.8 + 1.8 * random(), random() * 1.6 - 0.8);
                    world.spray.mist(at + V3::Y * 0.1, v, 0.12 + 0.18 * random(), 0.6 + 0.6 * random());
                }
                world.splash(q.x, q.z, 0.62, 0.75);
            } else {
                // Every part of it goes through the same spot when it goes straight up
                let t = (along(&p, s - 0.05) - along(&p, s + 0.05)).normalize_or_zero();
                let flat = t.x.hypot(t.z);
                let depth = if *over > 0.0 { -0.05 } else { 0.05 } - 0.10 * hard;
                world.ocean.drop(q.x, q.z, 0.34, depth * mix(0.12, 1.0, flat));
                world.spray.crown(at, 0.10 + 0.55 * hard, r, V3::ZERO);
                world.splash(q.x, q.z, 0.5, (0.3 + 0.4 * hard) * mix(0.15, 1.0, flat));
            }
        }
    }

    pub fn show(&self, kind: &mut Kind, ahead: f64) {
        let b = &self.body;
        let back = if let Mode::Fly(flight) = &self.mode { flight.back } else { b.back() };
        kind.copies.clear();
        kind.swimmer(self.spine(ahead), back, b.size, b.stroke, b.size * b.swing * self.swing, self.fins, 0.0);
    }
}
