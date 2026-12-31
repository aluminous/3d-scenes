//! What there is to find in the maze: toys that somebody has left on the water, and what stands beside it. How they drift about.
//! Their shapes are in `shapes.rs`, and `things.wgsl` draws them.

use crate::math::*;
use crate::near::Near;
use crate::shapes::Shapes;
use crate::solid::stack;
use crate::walk::{march, Ground};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    // these float
    Duck,
    Ball,
    Ring,
    Bed,
    Noodle,
    // and these stay where they are: a ladder looks into its pool, a lifebuoy away from its wall, and a lounger to its lower end
    Ladder,
    Buoy,
    Lounger,
    /// A row of floats between two lanes. It begins where it is and runs ahead.
    Rope,
}
impl What {
    pub const ALL: [What; 9] = [
        What::Duck,
        What::Ball,
        What::Ring,
        What::Bed,
        What::Noodle,
        What::Ladder,
        What::Buoy,
        What::Lounger,
        What::Rope,
    ];
    /// The discs that it takes up on the water: how far ahead of its middle each is, and how wide, half of it. None if it does not
    /// float.
    pub fn hull(self) -> &'static [(f64, f64)] {
        match self {
            What::Duck => &[(0., 1.5)],
            What::Ball => &[(0., 1.4)],
            What::Ring => &[(0., 3.6)],
            What::Bed => &[(-3.6, 2.6), (0., 2.4), (3.6, 2.6)],
            What::Noodle => &[(-4., 0.8), (0., 0.8), (4., 0.8)],
            _ => &[],
        }
    }
    /// How high its middle is above the water, or above the floor.
    fn high(self) -> f64 {
        match self {
            What::Duck => 0.05,
            What::Ball => 0.85,
            What::Ring => 0.42,
            What::Bed => 0.22,
            What::Noodle => 0.05,
            _ => 0.,
        }
    }
    /// Half of its size: to the side, up and ahead. And what its shadow looks like: 0 round, 1 with a hole, 2 a box, 3 none.
    fn size(self) -> [f64; 4] {
        match self {
            What::Duck => [1.1, 0.6, 1.4, 0.],
            What::Ball => [1.35, 1.35, 1.35, 0.],
            What::Ring => [3.5, 0.8, 3.5, 1.],
            What::Bed => [2.3, 0.4, 6., 2.],
            What::Noodle => [0.35, 0.2, 5., 2.],
            What::Lounger => [2.2, 0.3, 5.2, 2.],
            _ => [0., 0., 0., 3.],
        }
    }
    /// Its colours as a painter would name them, light ones brighter than the last two digits can tell.
    fn skins(self, look: u8) -> [u32; 4] {
        let pick = |all: &[[u32; 4]]| all[usize::from(look) % all.len()];
        match self {
            What::Duck => pick(&[[0xffcf14, 0xff6a13, 0x101010, 0xffffff], [0xf6f3ea, 0xff8a24, 0x101010, 0xffffff]]),
            What::Ball => pick(&[
                [0xf7f7f4, 0xe5322d, 0x1f5fd0, 0xffd028],
                [0xf7f7f4, 0xff7f6b, 0x27b7b0, 0xffd76a],
                [0xf7f7f4, 0xe5322d, 0xf7f7f4, 0xe5322d],
            ]),
            What::Ring => pick(&[
                [0xe8342f, 0xf6f5f0, 0, 0],
                [0xff8fb1, 0xf6f5f0, 0, 0],
                [0xffce2e, 0xf6f5f0, 0, 0],
                [0x2aa7d8, 0xf6f5f0, 0, 0],
            ]),
            What::Bed => pick(&[
                [0x2c7fd6, 0xf3f4f0, 0, 0],
                [0xff6f61, 0xf6f1e4, 0, 0],
                [0xf7c331, 0xf6f3e4, 0, 0],
                [0x33b08f, 0xf1f4ee, 0, 0],
            ]),
            What::Noodle => pick(&[
                [0xff4f9a, 0, 0, 0],
                [0x58c83c, 0, 0, 0],
                [0xff8a1f, 0, 0, 0],
                [0x2f9be8, 0, 0, 0],
                [0xffd92e, 0, 0, 0],
            ]),
            What::Ladder => [0xd8dcdc, 0xd8dcdc, 0, 0],
            What::Buoy => [0xf6f5f0, 0xe8462a, 0xd9d3c0, 0],
            What::Lounger => [0xf4f5f2, 0xf4f5f2, 0, 0],
            What::Rope => pick(&[
                [0xf5f5f2, 0x2360c8, 0xe03a30, 0xf4c82c],
                [0xf5f5f2, 0xe03a30, 0xe03a30, 0xf4c82c],
                [0xf5f5f2, 0x1f9a8a, 0xf4c82c, 0xf4c82c],
            ]),
        }
    }
    /// Steel mirrors what is around it, everything else is plastic.
    fn steel(self) -> f32 {
        f32::from(u8::from(self == What::Ladder))
    }
}

/// Something to be found in the maze.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    pub at: V3,
    /// Where it looks, as in [`ahead`].
    pub turn: f64,
    pub kind: What,
    /// Which of several looks it has.
    pub look: u8,
    /// How long a rope is, and how large everything else, next to what is usual.
    pub size: f64,
}

/// A turn in space.
type Turn = [f64; 4];
fn turning(axis: V3, angle: f64) -> Turn {
    let [x, y, z] = mul(axis, (angle / 2.).sin());
    [x, y, z, (angle / 2.).cos()]
}
/// First `b`, then `a`.
fn after(a: Turn, b: Turn) -> Turn {
    let (p, q) = ([a[0], a[1], a[2]], [b[0], b[1], b[2]]);
    let [x, y, z] = add(cross(p, q), add(mul(q, a[3]), mul(p, b[3])));
    let all = [x, y, z, a[3] * b[3] - dot(p, q)];
    let long = all.iter().map(|v| v * v).sum::<f64>().sqrt();
    all.map(|v| v / long)
}

/// Something that is near now.
struct Live {
    /// As the maze has it: that tells one from the other.
    home: Thing,
    at: [f64; 2],
    turn: f64,
    /// In tiles and radians a second.
    speed: [f64; 2],
    spin: f64,
    /// How far a ball has rolled.
    rolled: Turn,
    /// Whether there was room for it on the water. If not it is not shown.
    afloat: bool,
    /// Everyone sways in a time of their own.
    own: f64,
}

/// Whether there is water at a place, and nothing on it.
fn free(ground: &dyn Ground, [x, z]: [f64; 2]) -> bool {
    ground.column(x.floor() as i32, z.floor() as i32) & stack(-1, 2) == 0
}
/// How many places on the rim of a disc are looked at.
const RIM: i32 = 12;
fn around() -> impl Iterator<Item = [f64; 2]> {
    (0..RIM).map(|k| f64::from(k) * TAU / f64::from(RIM)).map(|a| [a.sin(), a.cos()])
}

impl Live {
    fn new(home: Thing) -> Self {
        let own = (home.at[0] * 0.731 + home.at[2] * 1.137).rem_euclid(100.);
        let [x, _, z] = home.at;
        // something to begin with, so that no ball has its cap on top
        let rolled = after(turning([1., 0., 0.], 0.9 + own), turning([0., 0., 1.], own * 2.));
        let afloat = home.kind.hull().is_empty();
        Self { home, at: [x, z], turn: home.turn, speed: [0.; 2], spin: 0., rolled, afloat, own }
    }
    /// The middles of its discs, seen from its own, and how wide they are.
    fn hull(&self, turn: f64) -> impl Iterator<Item = ([f64; 2], f64)> + use<> {
        let (size, kind) = (self.home.size, self.home.kind);
        let (sin, cos) = turn.sin_cos();
        kind.hull().iter().map(move |(on, r)| ([sin * on * size, -cos * on * size], r * size))
    }
    fn fits(&self, ground: &dyn Ground, at: [f64; 2], turn: f64) -> bool {
        self.hull(turn).all(|(arm, r)| {
            let p = [at[0] + arm[0], at[1] + arm[1]];
            free(ground, p) && around().all(|d| free(ground, [p[0] + d[0] * r, p[1] + d[1] * r]))
        })
    }
    /// Looks for a place on the water, as near as there is one.
    fn launch(&mut self, ground: &dyn Ground) {
        let [x, _, z] = self.home.at;
        let places = (0..260).map(|i| {
            // a spiral
            let (r, a) = (f64::from(i).sqrt() * 0.95, f64::from(i) * 2.39996);
            [x + a.sin() * r, z + a.cos() * r]
        });
        let found = places
            .flat_map(|p| [0., 0.8, -0.8, 1.6].map(|t| (p, self.home.turn + t)))
            .find(|(p, turn)| self.fits(ground, *p, *turn));
        if let Some((at, turn)) = found {
            (self.at, self.turn, self.afloat) = (at, turn, true);
        }
    }
    /// Drifts on for a moment. `who`: somebody who is in the water, too.
    fn drift(&mut self, ground: &dyn Ground, time: f64, dt: f64, who: Option<[f64; 2]>) {
        // slow currents, not quite the same for everyone
        let t = time * 0.06 + self.own;
        let flow = [(t * 1.3).sin() + 0.6 * (t * 2.9 + 1.7).sin(), (t * 1.1 + 4.).cos() + 0.6 * (t * 2.3).sin()];
        let mut push: [f64; 2] = std::array::from_fn(|i| (flow[i] * 0.2 - self.speed[i]) * 0.45);
        let mut twist = (0.05 * (t * 1.7).sin() - self.spin) * 0.35;
        let long = self.home.kind.size()[2];
        let mut shove = |arm: [f64; 2], force: [f64; 2]| {
            push = [push[0] + force[0], push[1] + force[1]];
            // to the right means that what is ahead moves to the right
            twist += (arm[0] * force[1] - arm[1] * force[0]) / (long * long);
        };
        for (arm, r) in self.hull(self.turn) {
            let p = [self.at[0] + arm[0], self.at[1] + arm[1]];
            // walls push it back
            for d in around().filter(|d| !free(ground, [p[0] + d[0] * r, p[1] + d[1] * r])) {
                shove(arm, d.map(|v| -v * 7.));
            }
            if let Some(who) = who {
                let way = [p[0] - who[0], p[1] - who[1]];
                let far = way[0].hypot(way[1]).max(0.1);
                let deep = clamp(r + 2.4 - far, 0., 3.);
                shove(arm, way.map(|v| v / far * deep * 9.));
            }
        }
        for i in 0..2 {
            self.speed[i] = clamp(self.speed[i] + push[i] * dt, -9., 9.);
        }
        self.spin = clamp(self.spin + twist * dt, -2., 2.);
        let next = [0, 1].map(|i| self.at[i] + self.speed[i] * dt);
        // never into a wall, whatever pushes
        if free(ground, next) {
            self.at = next;
        } else {
            self.speed = self.speed.map(|v| v * -0.3);
        }
        self.turn += self.spin * dt;
        if self.home.kind == What::Ball {
            let pace = self.speed[0].hypot(self.speed[1]);
            if pace > 1e-6 {
                let axis = [self.speed[1] / pace, 0., -self.speed[0] / pace];
                self.rolled = after(turning(axis, pace * dt / (1.35 * self.home.size)), self.rolled);
            }
        }
    }
    /// Where its middle is, and how it is turned. `wind`: how high the waves are.
    fn pose(&self, time: f64, wind: f64) -> (V3, Turn) {
        let Thing { at: [_, y, _], kind, size, .. } = self.home;
        let mut at = [self.at[0], y + kind.high() * size, self.at[1]];
        // its front is where `z` points in its shape
        let mut turn = turning([0., 1., 0.], PI - self.turn);
        if !kind.hull().is_empty() {
            let t = time + self.own * 9.;
            at[1] += wind.min(2.) * (0.035 * (t * 1.3).sin() + 0.025 * (t * 2.1).sin());
            let much = wind.min(2.) * 0.05 / (1. + kind.size()[2] * 0.25);
            let sway = after(
                turning([1., 0., 0.], much * (t * 1.15).sin()),
                turning([0., 0., 1.], much * (t * 1.45 + 1.).sin()),
            );
            turn = match kind {
                What::Ball => self.rolled,
                _ => after(turn, sway),
            };
        }
        (at, turn)
    }
}

/// So many can be drawn at once, and so many of them throw a shadow.
pub const MOST: usize = 40;
const SHADOWS: usize = 8;
/// Farther away nothing is drawn, and nothing throws a shadow.
const FAR: f64 = 170.;
const NEAR: f64 = 100.;

/// `Thing` in `things.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct One {
    at: [f32; 4],
    turn: [f32; 4],
    size: [f32; 4],
    skins: [[f32; 4]; 4],
}
/// `Things` in `things.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct List {
    count: [f32; 4],
    all: [One; MOST],
}

/// One of the list that is to be drawn: which of the corners, and a box around it, seen from `base`.
pub struct Drawn {
    pub indices: std::ops::Range<u32>,
    pub lo: V3,
    pub hi: V3,
}

/// How much light a colour throws back, from the way it is written on screens.
fn linear(colour: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| {
        let v = f64::from(colour >> shift & 255) / 255.;
        (if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }) as f32
    })
}

/// All that is near.
#[derive(Default)]
pub struct Things {
    live: Vec<Live>,
    /// When those were last looked at that have not found any water yet.
    tried: f64,
}

impl Things {
    /// Takes in what has come near, forgets what has gone, and lets the others drift. `who`: somebody in the water, x and z.
    pub fn step(&mut self, near: &Near, time: f64, dt: f64, who: Option<[f64; 2]>) {
        let there = || near.chunks().flat_map(|c| &c.things);
        self.live.retain(|l| there().any(|t| *t == l.home));
        for thing in there() {
            if !self.live.iter().any(|l| l.home == *thing) {
                self.live.push(Live::new(*thing));
                self.tried = f64::MIN;
            }
        }
        if (time - self.tried).abs() > 1. {
            // the maze around it may not have been built yet
            self.tried = time;
            for l in self.live.iter_mut().filter(|l| !l.afloat) {
                l.launch(near);
            }
        }
        let steps = (dt * 30.).ceil().clamp(1., 15.);
        let dt = dt.min(0.5) / steps;
        for _ in 0..steps as i32 {
            for l in self.live.iter_mut().filter(|l| l.afloat && !l.home.kind.hull().is_empty()) {
                l.drift(near, time, dt, who);
            }
            self.crowd(dt);
        }
    }
    /// They push each other away.
    fn crowd(&mut self, dt: f64) {
        for i in 0..self.live.len() {
            for j in 0..i {
                let (a, b) = (&self.live[i], &self.live[j]);
                if !a.afloat || !b.afloat {
                    continue;
                }
                let mut force = [0.; 2];
                for (p, r) in a.hull(a.turn) {
                    for (q, s) in b.hull(b.turn) {
                        let way = [0, 1].map(|k| a.at[k] + p[k] - b.at[k] - q[k]);
                        let far = way[0].hypot(way[1]).max(0.01);
                        let deep = clamp(r + s - far, 0., 1.);
                        force = [0, 1].map(|k| force[k] + way[k] / far * deep * 5.);
                    }
                }
                for k in 0..2 {
                    self.live[i].speed[k] += force[k] * dt;
                    self.live[j].speed[k] -= force[k] * dt;
                }
            }
        }
    }
    /// Something falls into the water at a place, x and z, and sends off what floats there. `much`: as for a ring.
    pub fn stir(&mut self, at: [f64; 2], much: f64) {
        for l in self.live.iter_mut().filter(|l| l.afloat) {
            let way = [l.at[0] - at[0], l.at[1] - at[1]];
            let far = way[0].hypot(way[1]);
            let pace = 3.5 * much * (-far / 5.).exp();
            for (speed, way) in l.speed.iter_mut().zip(way) {
                *speed += way / far.max(0.5) * pace;
            }
        }
    }
    pub fn forget(&mut self) {
        self.live.clear();
    }

    /// What the graphics card needs to know, the nearest first, and what is to be drawn.
    pub fn list(&self, shapes: &Shapes, eye: V3, base: [f64; 2], time: f64, wind: f64) -> (List, Vec<Drawn>) {
        let far = |l: &Live| (l.at[0] - eye[0]).hypot(l.at[1] - eye[2]);
        let mut near: Vec<_> = self.live.iter().filter(|l| l.afloat && far(l) < FAR + l.home.size).collect();
        near.sort_by(|a, b| far(a).total_cmp(&far(b)));
        near.truncate(MOST);
        let mut list = List { count: [0.; 4], all: [bytemuck::Zeroable::zeroed(); MOST] };
        let mut drawn = Vec::new();
        for (one, l) in list.all.iter_mut().zip(&near) {
            let Thing { kind, look, size, .. } = l.home;
            let (at, turn) = l.pose(time, wind);
            let at = [at[0] - base[0], at[1], at[2] - base[1]];
            let rope = kind == What::Rope;
            let large = if rope { 1. } else { size };
            let [x, y, z, form] = kind.size();
            let reach = if rope { size } else { size * if kind == What::Ladder { 8. } else { 7. } };
            *one = One {
                at: [at[0], at[1], at[2], large].map(|v| v as f32),
                turn: turn.map(|v| v as f32),
                size: [x * large, y * large, z * large, form].map(|v| v as f32),
                skins: kind.skins(look).map(|c| {
                    let [r, g, b] = linear(c);
                    [r, g, b, kind.steel()]
                }),
            };
            let high = if kind == What::Ladder { 8. } else { 3. * large };
            drawn.push(Drawn {
                indices: shapes.of(kind, if rope { size } else { f64::MAX }),
                lo: [at[0] - reach, at[1] - high, at[2] - reach],
                hi: [at[0] + reach, at[1] + high, at[2] + reach],
            });
        }
        let shadows = near.iter().take(SHADOWS).filter(|l| far(l) < NEAR).count();
        list.count = [drawn.len() as f32, shadows as f32, 0., 0.];
        (list, drawn)
    }
    /// The nearest toy on the water that somebody can see from there, if there is one: where it is.
    pub fn toy(&self, ground: &dyn Ground, eye: V3) -> Option<V3> {
        let toys = self.live.iter().filter(|l| l.afloat && !l.home.kind.hull().is_empty());
        let there = toys.map(|l| [l.at[0], 1.5, l.at[1]]).filter(|at| len(sub(*at, eye)) < 45.);
        let near = there.min_by(|a, b| len(sub(*a, eye)).total_cmp(&len(sub(*b, eye))))?;
        let way = sub(near, eye);
        march(ground, eye, norm(way), len(way), |_| {}).is_none().then_some(near)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::QUALITIES;
    use crate::shaders::{self, tests::same};

    #[test]
    fn shaders_know_the_same_fields() {
        let shader = shaders::scene(QUALITIES[0]);
        same!(One, "Thing" in shader, at turn size skins);
        same!(List, "Things" in shader, count all);
    }

    /// Water from wall to wall, with a pillar in it.
    struct Pond;
    impl Ground for Pond {
        fn column(&self, x: i32, z: i32) -> u128 {
            let pillar = (18..22).contains(&x) && (8..12).contains(&z);
            let wet = (0..40).contains(&x) && (0..20).contains(&z) && !pillar;
            if wet {
                stack(-32, -8)
            } else {
                stack(-32, 1)
            }
        }
    }

    #[test]
    fn whatever_floats_stays_on_the_water() {
        for (i, kind) in What::ALL.into_iter().filter(|k| !k.hull().is_empty()).enumerate() {
            // it is put into the pillar, and finds a place beside it
            let home = Thing { at: [20., 0., 10.], turn: 0.4, kind, look: 0, size: 1. };
            let mut one = Live::new(home);
            one.launch(&Pond);
            assert!(one.afloat, "{kind:?}");
            let mut moved = 0.;
            let mut worst = 0f64;
            for step in 0..20 * 600 {
                let time = f64::from(step) / 20.;
                let was = one.at;
                // somebody swims past, and into it
                let who = (100. ..160.).contains(&time).then(|| [one.at[0] + 3., one.at[1] + f64::from(i as i32) - 2.]);
                one.drift(&Pond, time, 1. / 20., who);
                moved += (one.at[0] - was[0]).hypot(one.at[1] - was[1]);
                // how much of its rim is in a wall
                let rims = one.hull(one.turn).count() as f64 * f64::from(RIM);
                let inside = one
                    .hull(one.turn)
                    .flat_map(|(arm, r)| around().map(move |d| [arm[0] + d[0] * r * 0.8, arm[1] + d[1] * r * 0.8]))
                    .filter(|p| !free(&Pond, [one.at[0] + p[0], one.at[1] + p[1]]))
                    .count();
                if !(100. ..162.).contains(&time) {
                    worst = worst.max(inside as f64 / rims);
                }
            }
            println!("{kind:?}: {moved:.0} tiles in ten minutes, at most {:.0} % of its rim in a wall", worst * 100.);
            assert!((10. ..400.).contains(&moved), "{kind:?} moved {moved}");
            assert!(worst < 0.2, "{kind:?} {worst}");
        }
    }
}
