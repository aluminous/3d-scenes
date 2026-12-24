//! The yacht as a rigid body.
//!
//! Its bottom is split into patches. Each patch asks the water for the height, slope and current
//! under it, and answers with buoyancy and drag. The same forces are handed back to the water as
//! pressure, so the boat makes its own waves: a ring when it drops in, a wake when it moves.

use crate::math::{M3, M4, Quat, V3, clamp01, flat, mix, smooth, unturn, v3};
use crate::ocean::{GRAVITY, HALF, Ocean};
use crate::yacht::{LENGTH, STERN, beam, chine_y, chine_z, keel_y, sheer};

const STATIONS: usize = 8;

/// A piece of the bottom.
struct Patch {
    r: V3, // from the centre
    area: f64,
    tall: f64, // from here up to the deck
    s: f64,    // along the hull, 0 at the stern
    x: f64,
    z: f64,
    under: f64, // how far it is under water
    force: f64, // upwards
    rest: f64,  // the slowly varying part of that
}

/// A part of the hull that hit the water.
pub struct Hit {
    pub at: V3,
    pub power: f64,
    pub speed: [f64; 2],
}

/// A hand that holds the yacht: where on it, seen from its centre, and where it should go.
pub struct Grab {
    pub at: V3,
    pub to: V3,
}

/// Force and torque that add up.
struct Load {
    force: V3,
    torque: V3,
}
impl Load {
    /// Pushes with a force at a point seen from the centre.
    fn push(&mut self, r: V3, force: V3) {
        self.force += force;
        self.torque += r.cross(force);
    }
}

pub struct Boat {
    patches: Vec<Patch>,
    pub mass: f64,
    inertia: V3,
    centre: V3,        // of mass, in the frame of the model
    bumpers: [V3; 7],  // points that must stay inside the block
    bow: V3,
    /// Where it lies at anchor.
    pub home: [f64; 2],
    /// Where the wind blows to, and how hard.
    pub wind: [f64; 2],
    pub sea: f64,
    pub hits: Vec<Hit>,

    pub pos: V3,
    pub v: V3,
    pub w: V3,
    q: Quat,
    /// Attitude. The columns are its forward, up and starboard directions.
    pub r: M3,
    /// From -1 to 1.
    pub throttle: f64,
    /// -1 to port, 1 to starboard.
    pub rudder: f64,
    /// One engine ahead and one astern: turns on the spot.
    pub twist: f64,
    /// How much of the hull is wet.
    pub afloat: f64,
    shoal: f64, // 1 once it is well into the shallows
    pub grab: Option<Grab>,
    idle: f64,
}

impl Boat {
    pub fn new(home: [f64; 2]) -> Self {
        const TO: f64 = 0.93;
        let dx = TO / STATIONS as f64 * LENGTH;
        let (mut volume, mut lever) = (0.0, 0.0);
        let mut patches = vec![];
        for i in 0..STATIONS {
            let s = TO * (i as f64 + 0.5) / STATIONS as f64;
            let w = chine_z(s);
            for (f, share) in [(-0.64f64, 0.36), (0.0, 0.28), (0.64, 0.36)] {
                let y = mix(keel_y(s), chine_y(s), f.abs());
                let (r, area, deep) = (v3(STERN + LENGTH * s, y, f * w), dx * 2.0 * w * share, (-y).max(0.0));
                volume += area * deep;
                lever += area * deep * r.x;
                patches.push(Patch { r, area, tall: sheer(s) - y, s, x: 0.0, z: 0.0, under: 0.0, force: 0.0, rest: 0.0 });
            }
        }
        let mass = volume; // floats at the painted waterline: mass / density is the volume pushed aside
        let centre = v3(lever / volume, 0.13, 0.0);
        for p in &mut patches {
            p.r -= centre;
        }
        let b = beam(0.86);
        let bumpers = [v3(1.52, 0.4, 0.0), v3(1.1, 0.3, b), v3(1.1, 0.3, -b), v3(0.2, 0.2, 0.47), v3(0.2, 0.2, -0.47), v3(-1.8, 0.08, 0.37), v3(-1.8, 0.08, -0.37)];
        let turn = mass * (0.27 * LENGTH).powi(2);
        let mut boat = Boat {
            patches,
            mass,
            inertia: v3(mass * (0.37f64 * 0.92).powi(2), turn, turn),
            centre,
            bumpers: bumpers.map(|p| p - centre),
            bow: v3(1.45, 0.1, 0.0) - centre,
            home,
            wind: [0.6, -0.8],
            sea: 0.0,
            hits: vec![],
            pos: V3::ZERO,
            v: V3::ZERO,
            w: V3::ZERO,
            q: Quat::IDENTITY,
            r: M3::IDENTITY,
            throttle: 0.0,
            rudder: 0.0,
            twist: 0.0,
            afloat: 1.0,
            shoal: 0.0,
            grab: None,
            idle: 0.0,
        };
        boat.reset();
        boat
    }

    /// Lies at anchor again.
    pub fn reset(&mut self) {
        let [x, z] = self.home;
        self.put(x, z, 0.5);
    }
    pub fn put(&mut self, x: f64, z: f64, yaw: f64) {
        self.pos = v3(x, self.centre.y, z);
        self.q = Quat::from_rotation_y(yaw);
        self.r = M3::from_quat(self.q);
        (self.v, self.w) = (V3::ZERO, V3::ZERO);
        (self.throttle, self.rudder, self.twist) = (0.0, 0.0, 0.0);
        (self.afloat, self.shoal, self.idle) = (1.0, 0.0, 0.0);
        self.grab = None;
        for p in &mut self.patches {
            let at = self.pos + self.r * p.r;
            (p.x, p.z) = (at.x, at.z);
            p.rest = GRAVITY * p.area * (-(p.r.y + self.centre.y)).max(0.0);
            p.force = p.rest;
        }
    }

    /// The attitude after turning on for dt seconds.
    fn turned(&self, dt: f64) -> Quat {
        let h = self.w * (0.5 * dt);
        (self.q + Quat::from_xyzw(h.x, h.y, h.z, 0.0) * self.q).normalize()
    }

    /// Model space to block space, `ahead` seconds after the last step.
    pub fn matrix(&self, ahead: f64) -> M4 {
        let r = if ahead > 0.0 { M3::from_quat(self.turned(ahead)) } else { self.r };
        M4::from_mat3_translation(r, self.pos + self.v * ahead - r * self.centre)
    }
    pub fn to_block(&self, q: V3) -> V3 {
        self.pos + self.r * (q - self.centre)
    }
    pub fn forward(&self) -> V3 {
        self.r.x_axis
    }
    pub fn speed(&self) -> f64 {
        self.v.dot(self.forward())
    }
    /// The way over the water to a point from the nearest spot of the keel, and how far forward that is.
    pub fn off_keel(&self, p: V3) -> (V3, f64) {
        let (way, forward) = (flat(p - self.pos), flat(self.forward()).normalize_or_zero());
        let along = way.dot(forward).clamp(-1.4, 1.3);
        (way - forward * along, along)
    }
    /// How far the propellers are under water, 0 to 1.
    pub fn bite(&self) -> f64 {
        clamp01(self.patches[1].under / 0.1)
    }

    /// Feels the water and moves. Call before the water clears its pressure for the step.
    pub fn feel(&mut self, ocean: &Ocean, ground: impl Fn(f64, f64) -> f64, dt: f64, gravity: V3, still: bool) {
        let (mass, r, pos, v, w) = (self.mass, self.r, self.pos, self.v, self.w);
        let mut load = Load { force: gravity * mass, torque: V3::ZERO };
        let ahead = flat(r.x_axis).normalize_or_zero(); // heading, flat
        let g = gravity.length();
        let inside = |v: f64| v.clamp(-HALF, HALF);
        let (mut afloat, mut aground) = (0.0, false);
        for p in &mut self.patches {
            let arm = r * p.r;
            let at = pos + arm;
            (p.x, p.z) = (at.x, at.z);
            let vel = v + w.cross(arm);
            let water = ocean.sample(inside(at.x), inside(at.z));
            let deep = water.height - at.y;
            let mut up = 0.0;
            if deep > 0.0 {
                let d = deep.min(p.tall);
                let wet = p.area * (deep / 0.09).min(1.0);
                afloat += wet;
                let lift = g * p.area * d;
                let past = vel - v3(water.flow[0], water.rise, water.flow[1]);
                let along = past.dot(ahead);
                let side = flat(past) - ahead * along;
                let drag = ahead * along * (0.03 + 0.032 * along.abs()) + side * (0.55 + 1.7 * side.length()) * (0.4 + d * 2.2);
                // Moving water also lifts a planing hull, mostly under its forward half
                let plane = 0.05 * wet * along.max(0.0).powi(2) * clamp01((p.s - 0.2) / 0.5) * 1.6;
                up = lift - wet * (1.1 + 2.2 * past.y.abs()) * past.y + plane;
                load.push(arm, v3(-lift * water.slope[0], up, -lift * water.slope[1]) - drag * wet);
                if p.under <= 0.0 && past.y < -1.0 {
                    self.hits.push(Hit { at: v3(at.x, water.height, at.z), power: -past.y * p.area * 2.0, speed: [vel.x * 0.6, vel.z * 0.6] });
                }
            }
            p.under = deep;
            p.force = up.max(0.0);
            p.rest += (p.force - p.rest) * (dt / 0.4).min(1.0);
            // Running aground
            let bed = ground(inside(at.x), inside(at.z));
            if at.y < bed {
                let n = (bed - at.y).min(0.4) * 160.0 * p.area - vel.y.min(0.0) * 6.0 * p.area;
                load.push(flat(arm) * 0.3, v3(0.0, n, 0.0)); // sand gives way under the higher side, so it hardly tips the hull
                load.push(flat(arm), flat(vel) * (-5.0 * p.area)); // level with the centre, so that it does not trip
                aground = true;
            }
        }
        self.afloat = afloat;
        let driven = self.throttle != 0.0 || self.twist != 0.0;
        self.idle = if driven || self.grab.is_some() || !still { 0.0 } else { self.idle + dt };

        // Propellers and rudder
        if driven {
            let bite = self.bite();
            let arm = r * (v3(-1.38, -0.16, 0.0) - self.centre);
            let starboard = v3(-ahead.z, 0.0, ahead.x);
            let steer = self.rudder * (1.1 * self.throttle.abs() + 0.42 * v.dot(r.x_axis));
            load.push(arm, (ahead * (self.throttle * 2.5) - starboard * steer) * mass * bite);
            load.torque.y -= self.twist * 3.4 * mass * bite;
        }
        // Ballast. Gentle at small angles, where the hull rights itself, and firm once it lies well over.
        // It turns the yacht as briskly end over end as over its side, so it is worked out as a turning rate.
        let mut righting = V3::ZERO;
        if afloat > 0.0 || aground {
            let up = gravity * (-1.0 / g);
            let mut axis = r.y_axis.cross(up);
            let (upright, sin) = (r.y_axis.dot(up) > 0.0, axis.length());
            if !upright && sin < 0.3 {
                axis = r.x_axis; // upside down: roll out of it
            }
            let lean = if upright { sin } else { 1.0 };
            // Over the shallows it stands firmer, or the water would trip it as it slides off sideways
            let k = (afloat / 0.6).max(if aground { 1.0 } else { 0.0 }).min(1.0) * ((2.0 + 32.0 * self.shoal) * lean + 45.0 * (lean - 0.42).max(0.0));
            righting = unturn(&r, axis.normalize_or_zero() * k);
        }
        // At anchor, once it is left alone. In light airs it just comes back to its spot; in a blow the
        // wind pushes on the topsides and the line holds the bow, so it swings round to face the waves.
        if self.idle > 1.5 {
            let (wind, sea) = (v3(self.wind[0], 0.0, self.wind[1]), self.sea);
            let on = mass * ((self.idle - 1.5) / 3.0).min(1.0);
            let swing = smooth(0.3, 0.6, sea);
            let arm = flat(r * self.bow) * swing; // level with the centre, or a line on a raised bow would haul it upright
            let (k, c) = (on * (0.10 + 1.3 * sea * sea), on * 0.6 * sea);
            let off = v3(self.home[0], 0.0, self.home[1]) - wind * (1.6 * swing) - flat(pos) - arm;
            load.push(arm, off * k - flat(v + v3(0.0, w.y, 0.0).cross(arm)) * c);
            load.force += wind * (on * 0.5 * swing);
        }
        // A hand holding it
        if let Some(Grab { at, to }) = &self.grab {
            let arm = r * *at;
            let pull = (*to - pos - arm) * 34.0 - (v + w.cross(arm)) * 7.5;
            load.push(arm, pull.clamp(V3::splat(-46.0), V3::splat(46.0)) * mass);
        }
        // The glass keeps it in, and shallow water sends it back out before it can climb the beach
        let draft = 0.5 + 0.4 * self.sea;
        self.shoal = 0.0;
        let home = (v3(self.home[0], 0.0, self.home[1]) - flat(pos)).normalize_or_zero();
        // Down the slope at a point, and h times as hard towards home
        let down = |x: f64, z: f64, h: f64| {
            const E: f64 = 0.25;
            let slope = v3(ground(x - E, z) - ground(x + E, z), 0.0, ground(x, z - E) - ground(x, z + E));
            (slope + home * h).normalize_or_zero()
        };
        for b in self.bumpers {
            let arm = r * b;
            let level = flat(arm); // level with the centre, so that it does not trip
            let (x, z) = (inside(pos.x + arm.x), inside(pos.z + arm.z));
            let short = if (afloat > 0.0 || aground) && self.grab.is_none() { draft + ground(x, z) } else { 0.0 };
            if short > 0.0 {
                self.shoal = self.shoal.max((short / 0.3).min(1.0));
                // High and dry it all goes one way, or it would never get off a flat shelf
                let n = if afloat < 0.5 { down(inside(pos.x), inside(pos.z), 0.12) } else { down(x, z, 0.0) + home * 0.5 };
                let out = (v + v3(0.0, w.y, 0.0).cross(arm)).dot(n); // it slides out at an easy pace
                load.push(level, n * ((short.min(0.6) * 40.0 * clamp01(1.0 - out / 0.9) + (-out).max(0.0) * 5.0) * mass));
            }
            for k in [0, 2] {
                let c = pos[k] + arm[k];
                let over = c.abs() - (HALF - 0.08);
                if over > 0.0 {
                    let speed = (v + w.cross(arm))[k] * c.signum();
                    let mut n = V3::ZERO;
                    n[k] = -c.signum() * (over * 60.0 + speed.max(0.0) * 5.0) * mass;
                    load.push(level, n);
                }
            }
        }

        // Integrate; rotation in the boat's own axes
        self.v = v + load.force * (dt / mass);
        let spin = unturn(&r, w);
        let gyro = spin.cross(self.inertia * spin);
        let mut turn = (unturn(&r, load.torque) - gyro) / self.inertia + righting;
        turn.x -= spin.x * (1.2 + 2.2 * spin.x.abs()) * afloat.min(1.0); // bilge keels
        if self.grab.is_some() {
            // The hand keeps it more or less level
            let up = unturn(&r, gravity * (-1.0 / g)); // seen from the boat
            turn += v3(110.0 * up.z - 15.0 * spin.x, -5.0 * spin.y, -110.0 * up.x - 15.0 * spin.z);
        }
        self.w = (r * ((spin + turn * dt) * (1.0 - 0.25 * dt))).clamp_length_max(9.0);
        self.v = self.v.clamp_length_max(9.0);
        self.pos += self.v * dt;
        self.q = self.turned(dt);
        self.r = M3::from_quat(self.q);
        if !self.pos.is_finite() || self.pos.y.abs() > 12.0 {
            self.reset();
        }
    }

    /// Presses on the water with the forces that were just felt.
    pub fn press(&self, ocean: &mut Ocean) {
        for p in &self.patches {
            if p.force > 1e-5 || p.rest > 1e-5 {
                ocean.float(p.x, p.z, 0.25, p.force, p.rest);
            }
        }
    }
}
