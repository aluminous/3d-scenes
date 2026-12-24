//! Reef fish: three body shapes that the graphics chip paints as many species, and how they swim, in schools or alone.

use std::f64::consts::{PI, TAU};
use std::rc::Rc;

use crate::math::{V3, clamp01, ease, mix, random, smooth, v3};
use crate::shape::{Curves, Fine, Model, Shape};
use crate::swim::{Bounds, keep_clear};
use crate::things::Kind;

/// Species, in the order that things.wgsl paints them.
#[derive(Clone, Copy)]
pub enum Who {
    Chromis,
    Anthias,
    Clown,
    Yellow,
    Blue,
    Butterfly,
    Sergeant,
    Parrot,
}

// ---------------------------------------------------------------- models

/// One unit long, with its nose at x = 0.5.
pub struct Body {
    /// How far behind the nose, top, bottom and half width.
    sections: [[f64; 4]; 9],
    dorsal: Fin,
    anal: Fin,
    tail: Tail,
    /// Length of the fins on its sides.
    pectoral: f64,
}
/// A fin on the back or the belly. sweep: how far it leans back
struct Fin {
    from: f64,
    to: f64,
    tall: f64,
    sweep: f64,
}
struct Tail {
    spread: f64,
    long: f64,
    fork: f64,
}

pub const SLIM: Body = Body {
    sections: [
        [0.0, 0.004, -0.006, 0.004], [0.04, 0.042, -0.036, 0.024], [0.12, 0.094, -0.080, 0.046], [0.25, 0.140, -0.124, 0.062], [0.40, 0.148, -0.140, 0.062],
        [0.56, 0.112, -0.112, 0.046], [0.70, 0.058, -0.060, 0.026], [0.80, 0.034, -0.034, 0.013], [0.86, 0.030, -0.030, 0.006],
    ],
    dorsal: Fin { from: 0.24, to: 0.72, tall: 0.062, sweep: 0.07 },
    anal: Fin { from: 0.50, to: 0.73, tall: 0.055, sweep: 0.06 },
    tail: Tail { spread: 0.125, long: 0.19, fork: 0.11 },
    pectoral: 0.13,
};
pub const DISC: Body = Body {
    sections: [
        [0.0, 0.004, -0.014, 0.005], [0.05, 0.036, -0.044, 0.022], [0.12, 0.120, -0.110, 0.040], [0.24, 0.232, -0.205, 0.056], [0.40, 0.262, -0.245, 0.058],
        [0.56, 0.205, -0.200, 0.044], [0.70, 0.085, -0.090, 0.024], [0.79, 0.040, -0.042, 0.013], [0.85, 0.036, -0.036, 0.006],
    ],
    dorsal: Fin { from: 0.17, to: 0.77, tall: 0.085, sweep: 0.09 },
    anal: Fin { from: 0.42, to: 0.77, tall: 0.085, sweep: 0.09 },
    tail: Tail { spread: 0.110, long: 0.16, fork: 0.025 },
    pectoral: 0.12,
};
pub const STOUT: Body = Body {
    sections: [
        [0.0, 0.020, -0.028, 0.018], [0.03, 0.062, -0.060, 0.046], [0.10, 0.120, -0.108, 0.076], [0.24, 0.172, -0.158, 0.098], [0.40, 0.180, -0.172, 0.096],
        [0.56, 0.146, -0.146, 0.074], [0.70, 0.092, -0.094, 0.044], [0.80, 0.064, -0.064, 0.022], [0.86, 0.058, -0.058, 0.008],
    ],
    dorsal: Fin { from: 0.24, to: 0.76, tall: 0.070, sweep: 0.06 },
    anal: Fin { from: 0.54, to: 0.77, tall: 0.075, sweep: 0.06 },
    tail: Tail { spread: 0.105, long: 0.17, fork: -0.02 },
    pectoral: 0.15,
};

/// The paint says what a corner belongs to: how far out on a fin (red), how high on the body (green), and whether it is
/// on the tail (blue). A rough one has no other fins than that.
pub fn build(body: &Body, fine: Fine) -> Model {
    let (mut m, curves) = (Shape::default(), &Curves::new(&body.sections));
    let [top, low, wide] = [0, 1, 2].map(|k| move |s| curves.at(s, k));
    let along = |_: f64, _: f64, p: V3| [clamp01(0.5 - p.x), 0.0, 0.0, 0.0];
    let trunk = |u: f64, v: f64| {
        let (s, (sin, cos)) = (0.86 * v.powf(1.25), ((1.0 - u) * TAU).sin_cos());
        v3(0.5 - s, (top(s) + low(s)) / 2.0 + (top(s) - low(s)) / 2.0 * cos, wide(s) * sin)
    };
    m.sheet(trunk, fine.of([4, 8, 12]), fine.of([4, 8, 13]), |u, _, _| [0.0, 0.5 + 0.5 * (u * TAU).cos(), 0.0], along);
    let whole = fine > Fine::Rough;
    for (fin, side) in [(&body.dorsal, 1.0), (&body.anal, -1.0)].into_iter().filter(|_| whole) {
        let ridge = |u: f64, v: f64| {
            let s = mix(fin.from, fin.to, u);
            let high = v * fin.tall * (PI * (0.16 + u * 0.84).min(0.97)).sin().powf(0.6);
            v3(0.5 - s - fin.sweep * v, if side > 0.0 { top(s) } else { low(s) } + side * (high - 0.008), 0.0)
        };
        m.leaf(ridge, fine.of([0, 5, 9]), 1, |_, v, _| [0.25 + 0.75 * v, side.max(0.0), 0.0], along);
    }
    let Tail { spread, long, fork } = body.tail;
    let tail = |u: f64, v: f64| {
        let y = 2.0 * u - 1.0;
        v3(0.5 - 0.84 - v * (long - fork * (1.0 - y.abs().powf(1.4))), y * mix(0.032, spread, v.powf(0.8)), 0.0)
    };
    m.leaf(tail, fine.of([2, 4, 8]), fine.of([1, 2, 2]), |u, v, _| [0.25 + 0.75 * v, u, 1.0], along);
    for side in [-1.0, 1.0].into_iter().filter(|_| whole) {
        let pectoral = |u: f64, v: f64| {
            let (l, w) = (body.pectoral * v, u - 0.5);
            v3(0.5 - 0.27 - 0.75 * l - 0.030 * w * (1.0 + 1.6 * v), -0.035 - 0.25 * l + w * 0.075 * (0.4 + v), side * (wide(0.27) * 0.92 + 0.62 * l))
        };
        m.leaf(pectoral, 2, 2, |_, v, _| [0.25 + 0.75 * v, 0.4, 0.0], along);
    }
    m.pack()
}

// ---------------------------------------------------------------- behaviour

/// Something to keep away from.
pub struct Threat {
    pub at: V3,
    /// From how far away it is felt.
    pub reach: f64,
    /// Seconds until it is forgotten.
    pub left: f64,
}

/// Heights at (x, z): of the ground with everything that grows on it, of the bare rock, and of the water.
pub struct Place<'a> {
    pub land: &'a dyn Fn(f64, f64) -> f64,
    pub rock: &'a dyn Fn(f64, f64) -> f64,
    pub level: &'a dyn Fn(f64, f64) -> f64,
}

/// One small fish.
pub struct Fish {
    pub who: Who,
    pub size: f64,
    pub pos: V3,
    dir: V3,
    tail: V3, // where the head was looking a moment ago
    speed: f64,
    beat: f64, // of its tail
    fear: f64,
    phase: f64,
}

impl Fish {
    fn new(who: Who, size: f64, pos: V3) -> Self {
        let (z, x) = (random() * TAU).sin_cos();
        let dir = v3(x, 0.0, z);
        Fish { who, size, pos, dir, tail: dir, speed: 0.3, beat: random() * 6.0, fear: 0.0, phase: random() * 100.0 }
    }

    /// Frightens it of everything that comes too near. Returns the way it wants to flee, and remembers its fear.
    fn flee(&mut self, threats: &[Threat], dt: f64) -> V3 {
        let (mut away, mut most) = (V3::ZERO, 0f64);
        for t in threats {
            let d = (self.pos - t.at) * v3(1.0, 0.7, 1.0);
            let far = if d == V3::ZERO { 1.0 } else { d.length() };
            let k = clamp01(1.25 * (1.0 - far / t.reach));
            most = most.max(k);
            away += (d / far * v3(1.0, 0.6, 1.0) - V3::Y * 0.15) * k;
        }
        self.fear = (self.fear - dt * 0.75).max(most);
        away
    }

    /// Turns towards `want`, no faster than it can, and swims on.
    fn swim(&mut self, dt: f64, want: V3, speed: f64, agile: f64, place: &Place) {
        self.speed = mix(self.speed, speed, ease(dt, if speed > self.speed { 0.08 } else { 0.5 }));
        self.dir = self.dir.lerp(want, (agile * dt).min(1.0)).normalize_or_zero();
        self.pos += self.dir * self.speed * dt;
        self.tail = self.tail.lerp(self.dir, ease(dt, 0.16));
        self.beat += dt * (5.0 + self.speed / self.size * 5.5);
        // Off the rock, where it would have swum into it
        let least = (place.rock)(self.pos.x, self.pos.z) + 0.35 * self.size;
        if self.pos.y < least {
            self.pos.y = mix(self.pos.y, least, ease(dt, 0.07));
        }
    }

    /// Adds it to a kind.
    pub fn show(&self, kind: &mut Kind, ahead: f64) {
        let (dir, tail, step) = (self.dir, self.tail, self.size / 3.0);
        let a = self.pos + dir * (self.speed * ahead);
        let b = a - dir * step;
        let c = b - (dir * 0.55 + tail * 0.45) * step;
        let up = (V3::Y - dir * dir.y).normalize_or_zero();
        kind.swimmer([a, b, c, c - tail * step], up, self.size, self.beat, self.size * (0.035 + 0.05 * self.speed.min(1.6)), 0.0, self.who as u8 as f64);
    }
}

/// A school that wanders between places, stays together, and scatters when something startles it.
pub struct School {
    pub fish: Vec<Fish>,
    span: f64,
    speed: f64,
    goal: fn(f64) -> V3,
    time: f64,
}

impl School {
    /// n fish that spread over `span`. goal(time) gives where they are off to.
    pub fn new(who: Who, n: usize, size: f64, span: f64, speed: f64, goal: fn(f64) -> V3) -> Self {
        let time = random() * 50.0;
        let one = |_| Fish::new(who, size * (0.85 + 0.3 * random()), goal(time) + v3(random() - 0.5, random() - 0.5, random() - 0.5) * v3(1.6, 0.6, 1.6) * span);
        School { fish: (0..n).map(one).collect(), span, speed, goal, time }
    }

    pub fn live(&mut self, dt: f64, threats: &[Threat], place: &Place) {
        self.time += dt;
        let (span, n) = (self.span, self.fish.len());
        let mean = |of: fn(&Fish) -> V3| self.fish.iter().map(of).sum::<V3>() / n as f64;
        let (mid, way) = (mean(|f| f.pos), mean(|f| f.dir));
        let goal = ((self.goal)(self.time) - mid).clamp_length_max(1.0) * 0.75;
        let room = span / (n as f64).cbrt() * 1.15;
        for i in 0..n {
            // Together, the same way, and not too close
            let Fish { pos: p, phase, .. } = self.fish[i];
            let back = (mid - p) * v3(1.0, 1.6, 1.0);
            let far = back.length();
            let mut want = goal + way * v3(0.55, 0.3, 0.55) + back.normalize_or_zero() * (0.9 * smooth(0.45 * span, 1.7 * span, far));
            for o in &self.fish {
                let d = p - o.pos;
                let l = d.length();
                if l > 0.0 && l < room {
                    want += d * (0.8 * (room - l) / (room * l));
                }
            }
            let t = self.time + phase;
            want += v3(0.22 * (t * 1.3).sin(), 0.10 * (t * 0.9 + 1.0).sin(), 0.22 * (t * 1.1).cos());

            let f = &mut self.fish[i];
            let away = f.flee(threats, dt);
            let mut want = (want * v3(1.0, 0.8, 1.0) * (1.0 - f.fear) + away * 3.0).normalize_or_zero();
            want.y = want.y.clamp(-0.55, 0.55);
            let within = Bounds { wall: 4.72, reach: 0.7, look: 0.22 + 0.15 * f.speed, top: (place.level)(p.x, p.z).min(0.0) - 0.30 };
            let want = keep_clear(p, f.dir, want, within, |x, z| (place.land)(x, z) - 0.65);
            let speed = self.speed * (0.8 + 0.5 * smooth(0.6, 1.6, far) + 0.12 * (t * 0.7).sin()) + 2.1 * f.fear.powf(1.5);
            f.swim(dt, want, speed, 3.2 + 9.0 * f.fear, place);
        }
    }
}

/// How a fish goes about by itself.
#[derive(Clone, Copy)]
pub struct Manner {
    pub speed: f64,
    /// About how many seconds it stays at a place.
    pub stay: f64,
    /// How hard it picks at what grows there.
    pub nibble: f64,
}

/// A fish that goes from place to place by itself, and stops at each to nibble.
pub struct Loner {
    pub fish: Fish,
    manner: Manner,
    spots: Rc<[V3]>,
    to: V3,
    wait: f64,
}

fn pick(spots: &[V3]) -> V3 {
    spots[(random() * spots.len() as f64) as usize]
}

impl Loner {
    /// spots: where it likes to be
    pub fn new(who: Who, size: f64, spots: Rc<[V3]>, manner: Manner) -> Self {
        let fish = Fish::new(who, size, pick(&spots));
        Loner { to: fish.pos, wait: random() * manner.stay, fish, manner, spots }
    }

    pub fn live(&mut self, dt: f64, threats: &[Threat], place: &Place) {
        let (f, Manner { speed, stay, nibble }) = (&mut self.fish, self.manner);
        f.phase += dt;
        let (p, t, away) = (f.pos, f.phase, f.flee(threats, dt));
        let d = self.to - p;
        let there = d.length() < 0.22 + f.size * 0.4;
        if there {
            self.wait -= dt;
        }
        if (there && self.wait < 0.0) || (f.fear > 0.8 && random() < dt * 3.0) {
            // The next place, if there is nothing in the way
            for _ in 0..6 {
                self.to = pick(&self.spots);
                if [0.2, 0.4, 0.6, 0.8].map(|s| p.lerp(self.to, s)).iter().all(|q| q.y > (place.land)(q.x, q.z) - 0.05) {
                    break;
                }
            }
            self.wait = stay * (0.4 + random());
        }
        let want = if there {
            d * v3(2.5, 2.0, 2.5) + v3(0.5 * (t * 0.8).sin(), -nibble * (0.5 + 0.5 * (t * 1.9).sin()), 0.5 * (t * 0.63).cos())
        } else {
            d.normalize_or_zero() + v3(0.25 * (t * 1.2).sin(), 0.1 * t.sin(), 0.25 * t.cos())
        };
        let mut want = (want + away * v3(3.0, 2.0, 3.0)).normalize_or_zero();
        want.y = want.y.clamp(-0.7, 0.6);
        let within = Bounds { wall: 4.8, reach: 0.5, look: 0.25, top: (place.level)(p.x, p.z).min(0.0) - 0.35 };
        let want = keep_clear(p, f.dir, want, within, |x, z| (place.land)(x, z) - 0.86);
        f.swim(dt, want, speed * if there { 0.25 } else { 1.0 } + 1.7 * f.fear, 2.6 + 7.0 * f.fear, place);
    }
}
