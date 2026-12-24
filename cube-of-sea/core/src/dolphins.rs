//! The dolphins. They swim as a pod, come when somebody stirs the water, ride with the yacht, and leap a lot.

use crate::math::{V3, ease, mix, random, v3};
use crate::ocean::GRAVITY;
use crate::reach::near;
use crate::swim::{Bounds, Swimmer, keep_in};
use crate::things::Kind;
use crate::world::World;

const LEAP: f64 = 4.6; // speed at which they leave the water
const BANK: f64 = 0.35; // how far they lean into a turn

/// What a dolphin is doing.
#[derive(Clone, Copy)]
enum Mode {
    Swim,
    Leap(V3), // takes a run-up, this way
    Air(V3),  // flies, this fast
}

struct Dolphin {
    body: Swimmer,
    mode: Mode,
    slot: V3, // its place in the pod
    pace: f64,
    rest: f64, // until it may leap again
}

/// What the pod is up to.
struct Plan {
    goal: V3,
    haste: f64,
    play: f64, // how soon they leap again
}

pub struct Pod {
    all: Vec<Dolphin>,
    plan: Plan,
    called: bool, // by a finger in the water
}

/// Keeps a swimmer at p apart from others: the more they are inside `room`, the harder.
fn apart(p: V3, others: impl Iterator<Item = V3>, room: f64, hard: f64, least: f64) -> V3 {
    let push = |q: V3| {
        let l = p.distance(q);
        (p - q) * ((room - l).max(0.0) * hard / l.max(least))
    };
    others.map(push).sum()
}

impl Dolphin {
    /// i: its number in the pod.
    fn new(i: f64) -> Self {
        let (s, c) = (0.5 * i).sin_cos();
        let mut body = Swimmer::new(0.90 + 0.05 * (i * 2.0 % 4.0), 0.62, v3(2.6 * c, -1.6 - 0.15 * i, 2.6 * s), v3(-s, 0.0, c));
        (body.beats, body.swing) = (0.95, 0.085);
        let slot = v3(0.62 * (i * 2.4).cos(), 0.30 * (i * 1.9).sin(), 0.62 * (i * 2.4).sin()) * (0.7 + 0.12 * i);
        Dolphin { body, mode: Mode::Swim, slot, pace: 1.6, rest: 2.0 + 2.2 * i }
    }

    /// The way that a leap from here would go, if there is room for it.
    fn aim(&self, world: &World, whale: &[V3]) -> Option<V3> {
        let (pos, dir) = (self.body.pos, self.body.dir);
        if pos.y > -0.95 || pos.y < -2.8 || dir.y.abs() > 0.5 {
            return None;
        }
        // Work out the run-up and the flight
        const DT: f64 = 0.02;
        let (mut y, mut out, mut v, mut a) = (pos.y, 0.0, self.pace, dir.y.asin());
        while y < 0.0 {
            v = mix(v, LEAP, ease(DT, 0.22));
            a = (a + v * DT / 0.55).min(0.876);
            y += v * a.sin() * DT;
            out += v * a.cos() * DT;
        }
        let far = out + 2.0 * v * v * a.sin() * a.cos() / GRAVITY;
        let way = dir.with_y(0.0).normalize_or_zero();
        let free = |d: f64| {
            let q = pos.with_y(0.0) + way * d;
            q.abs().max_element() <= 4.5 && (d <= out - 0.4 || (world.off_yacht(q) >= 0.6 && near(whale, q) >= 0.9))
        };
        (0..).map(|i| 0.2 + 0.35 * i as f64).take_while(|d| *d < far + 1.0).all(free).then_some(way)
    }

    /// crowd: what keeps it apart from the others. Returns whether it has just decided to leap.
    fn live(&mut self, world: &mut World, dt: f64, plan: &Plan, crowd: V3, whale: &[V3]) -> bool {
        let body = &mut self.body;
        self.rest -= dt * plan.play;
        match self.mode {
            Mode::Swim => {
                let (pos, to) = (body.pos, plan.goal + self.slot - body.pos);
                let far = to.length();
                let mut want = to / far.max(0.4) + body.dir * 0.55 + crowd;
                want += apart(pos, whale.iter().copied(), 1.5, 2.2, 0.2); // gives the whale a wide berth
                if pos.y > -0.9 {
                    want += (pos - world.boat.pos).with_y(-1.4) * ((0.8 - world.off_yacht(pos)).max(0.0) * 1.6); // and off the hull
                }
                let want = keep_in(body, want.normalize_or_zero(), Bounds { wall: 4.7, reach: 1.0, look: 0.55, top: -0.16 }, world.ground);
                self.pace = mix(self.pace, (0.9 + far * 0.9).clamp(1.1, 3.1) + plan.haste, ease(dt, 0.4));
                body.swim(dt, want, self.pace, body.radius, BANK);
                if body.pos.y > world.height_at(body.pos.x, body.pos.z) + 0.04 {
                    self.mode = Mode::Air(body.dir * self.pace); // a wave has left it hanging
                } else if self.rest < 0.0 {
                    if let Some(way) = self.aim(world, whale) {
                        self.mode = Mode::Leap(way);
                        return true;
                    }
                    self.rest = 0.12;
                }
            }
            Mode::Leap(way) => {
                self.pace = mix(self.pace, LEAP, ease(dt, 0.22));
                body.swim(dt, way.with_y(1.2).normalize_or_zero(), self.pace, 0.55, 0.0);
                let at = body.pos.with_y(world.height_at(body.pos.x, body.pos.z));
                if body.pos.y > at.y {
                    let v = body.dir * self.pace;
                    self.mode = Mode::Air(v);
                    world.ocean.drop(at.x, at.z, 0.15, -0.08);
                    world.spray.crown(at, 0.14, 0.09, v.with_y(0.0) * 0.3);
                    world.splash(at.x, at.z, 0.2, 0.4);
                }
            }
            Mode::Air(mut v) => {
                v.y -= GRAVITY * dt;
                (body.dir, body.speed) = (v.normalize_or_zero(), v.length());
                body.bank *= 1.0 - 2.0 * dt;
                body.go(v * dt);
                self.mode = Mode::Air(v);
                let at = body.pos.with_y(world.height_at(body.pos.x, body.pos.z));
                if body.pos.y < at.y && v.y < 0.0 {
                    (self.mode, self.pace, self.rest) = (Mode::Swim, body.speed, 7.0 + 11.0 * random());
                    world.ocean.drop(at.x, at.z, 0.17, 0.12);
                    world.spray.crown(at, 0.24, 0.10, v.with_y(0.0) * 0.25);
                    world.splash(at.x, at.z, 0.24, 0.6);
                }
            }
        }
        false
    }
}

impl Pod {
    pub fn new(n: usize) -> Self {
        Pod { all: (0..n).map(|i| Dolphin::new(i as f64)).collect(), plan: Plan { goal: v3(2.0, -1.4, 2.0), haste: 0.0, play: 1.0 }, called: false }
    }
    pub fn size(&self) -> usize {
        self.all.len()
    }
    /// Where their heads are.
    pub fn heads(&self) -> impl Iterator<Item = V3> {
        self.all.iter().map(|d| d.body.pos)
    }

    /// Decides where to go: along their rounds, to a finger in the water, or to the bow of the yacht when it makes way.
    fn lead(&mut self, world: &World, dt: f64) {
        let (t, boat) = (world.time, &world.boat);
        let (mut goal, mut haste) = (v3(3.5 * (t * 0.26 + 0.6).sin(), -1.55 + 0.5 * (t * 0.37).sin(), 3.5 * (t * 0.33).cos()), 0.0);
        let finger = world.fingers.first();
        if let Some(finger) = finger {
            (goal, haste) = (v3(finger.x, -0.95, finger.z), 0.5);
            if !self.called {
                for d in &mut self.all {
                    d.rest = d.rest.min(0.5 + 1.2 * random());
                }
            }
        } else if boat.speed() > 0.8 && boat.grab.is_none() {
            (goal, haste) = (boat.to_block(v3(2.1, -0.75, 0.0)) + boat.v * 0.4, 0.4);
        }
        self.called = finger.is_some();
        (goal.x, goal.z) = (goal.x.clamp(-3.9, 3.9), goal.z.clamp(-3.9, 3.9));
        let play = if haste > 0.0 || (t * 0.23 + 0.4).sin() > -0.1 { 1.5 } else { 0.3 }; // now they play, now they only swim
        self.plan = Plan { goal: self.plan.goal.lerp(goal, ease(dt, 0.6)), haste, play };
    }

    /// whale: points along its spine.
    pub fn live(&mut self, world: &mut World, dt: f64, whale: &[V3]) {
        self.lead(world, dt);
        for i in 0..self.all.len() {
            let crowd = apart(self.all[i].body.pos, self.all.iter().map(|d| d.body.pos), 0.6, 4.0, 0.1);
            if self.all[i].live(world, dt, &self.plan, crowd, whale) {
                // Others often follow
                for d in &mut self.all {
                    if matches!(d.mode, Mode::Swim) && random() < 0.4 {
                        d.rest = d.rest.min(0.12 + 0.5 * random());
                    }
                }
            }
        }
    }

    pub fn show(&self, kind: &mut Kind, time: f64, ahead: f64) {
        kind.copies.clear();
        for (i, Dolphin { body: b, .. }) in self.all.iter().enumerate() {
            let swing = (0.35 + 0.25 * b.speed).clamp(0.4, 1.15);
            kind.swimmer(b.spine(ahead), b.back(), b.size, b.stroke, b.size * b.swing * swing, 0.12 * (time * 1.3 + i as f64).sin(), 0.0);
        }
    }
}
