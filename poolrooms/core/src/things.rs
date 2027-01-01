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
    /// Discs that cover all of it on the water: where each is, along the `x` and `z` of its shape, and how wide, half of it. None if
    /// it does not float.
    pub fn hull(self) -> &'static [V3] {
        match self {
            What::Duck => &[[0., -0.45, 1.4], [0., 0.6, 1.4]],
            What::Ball => &[[0., 0., 1.4]],
            What::Ring => &[[0., 0., 3.6]],
            What::Bed => &[
                [0., -3.4, 2.75],
                [0., -1.1, 2.7],
                [0., 1.1, 2.7],
                [0., 3.4, 2.75],
                // its corners
                [-1.35, -5.1, 1.3],
                [1.35, -5.1, 1.3],
                [-1.35, 5.1, 1.3],
                [1.35, 5.1, 1.3],
            ],
            What::Noodle => &[
                [-0.21, -4.6, 0.7],
                [-0.04, -3.45, 0.7],
                [0.05, -2.3, 0.7],
                [0.20, -1.15, 0.7],
                [0.40, 0., 0.7],
                [0.51, 1.15, 0.7],
                [0.37, 2.3, 0.7],
                [-0.02, 3.45, 0.7],
                [-0.51, 4.6, 0.7],
            ],
            _ => &[],
        }
    }
    /// How far up and down something that floats reaches from its middle.
    fn reach(self) -> [f64; 2] {
        match self {
            What::Duck => [-0.64, 1.95],
            What::Ball => [-1.35, 1.35],
            What::Ring => [-0.84, 0.84],
            What::Bed => [-0.45, 0.85],
            _ => [-0.24, 0.24],
        }
    }
    /// How high the middle of something that floats is above the water.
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

impl Thing {
    /// Lines in the water that nothing floats through: a rope, and a ladder from one rail to the other, in front and behind, where
    /// the floor may be under water, too.
    fn lines(&self) -> impl Iterator<Item = [[f64; 2]; 2]> {
        let ([x, _, z], (sin, cos)) = (self.at, self.turn.sin_cos());
        let at = |side: f64, on: f64| [x + cos * side + sin * on, z + sin * side - cos * on];
        let lines = match self.kind {
            What::Ladder => [1., -1.3].map(|on| Some([at(-1.6, on), at(1.6, on)])),
            What::Rope => [Some([at(0., 0.), at(0., self.size)]), None],
            _ => [None; 2],
        };
        lines.into_iter().flatten()
    }
}
/// How thick such a line is, half of it.
const LINE: f64 = 0.45;

/// A disc on the water: its middle, and how wide it is, half of it.
type Disc = ([f64; 2], f64);
/// How deep a disc is in something else, and which way leads out of it.
type Touch = (f64, [f64; 2]);

/// What lies at `q` and is `s` thick touches a disc, if it is near enough.
fn touch((p, r): Disc, (q, s): Disc) -> Option<Touch> {
    let way = [p[0] - q[0], p[1] - q[1]];
    let far = way[0].hypot(way[1]);
    (far < r + s).then(|| (r + s - far, way.map(|v| v / far.max(1e-9))))
}
fn deepest<T>(all: impl Iterator<Item = (Touch, T)>) -> Option<(Touch, T)> {
    all.max_by(|a, b| a.0 .0.total_cmp(&b.0 .0))
}

/// What holds up everything that floats.
struct Shore<'a> {
    ground: &'a dyn Ground,
    lines: Vec<[[f64; 2]; 2]>,
}
impl Shore<'_> {
    /// Every tile that is in the way of a disc. `heights`: where it is.
    fn walls(&self, (p, r): Disc, heights: u128) -> impl Iterator<Item = Touch> + '_ {
        let [xs, zs] = p.map(|v| (v - r).floor() as i32..=(v + r).floor() as i32);
        let tiles = zs.flat_map(move |z| xs.clone().map(move |x| [x, z]));
        let solid = tiles.filter(move |[x, z]| self.ground.column(*x, *z) & heights != 0);
        // the place in it that is nearest
        solid
            .filter_map(move |t| touch((p, r), ([0, 1].map(|i| clamp(p[i], f64::from(t[i]), f64::from(t[i] + 1))), 0.)))
    }
    fn ropes(&self, (p, r): Disc) -> impl Iterator<Item = Touch> + '_ {
        self.lines.iter().filter_map(move |[a, b]| {
            let (on, to) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
            let share = (to[0] * on[0] + to[1] * on[1]) / (on[0] * on[0] + on[1] * on[1]).max(1e-9);
            let share = clamp(share, 0., 1.);
            touch((p, r), ([a[0] + on[0] * share, a[1] + on[1] * share], LINE))
        })
    }
}

/// What is hit gives back a little: 1 would be nothing, and 2 all.
const BOUNCE: f64 = 1.3;

impl Live {
    fn new(home: Thing) -> Self {
        let own = (home.at[0] * 0.731 + home.at[2] * 1.137).rem_euclid(100.);
        let [x, _, z] = home.at;
        // something to begin with, so that no ball has its cap on top
        let rolled = after(turning([1., 0., 0.], 0.9 + own), turning([0., 0., 1.], own * 2.));
        let afloat = home.kind.hull().is_empty();
        Self { home, at: [x, z], turn: home.turn, speed: [0.; 2], spin: 0., rolled, afloat, own }
    }
    /// Its discs, seen from its middle.
    fn arms(&self) -> impl Iterator<Item = Disc> + use<> {
        let (size, kind) = (self.home.size, self.home.kind);
        let (sin, cos) = self.turn.sin_cos();
        // `x` of a shape points to its left
        kind.hull().iter().map(move |[x, z, r]| ([(sin * z - cos * x) * size, -(cos * z + sin * x) * size], r * size))
    }
    fn on(&self, arm: [f64; 2]) -> [f64; 2] {
        [self.at[0] + arm[0], self.at[1] + arm[1]]
    }
    fn discs(&self) -> impl Iterator<Item = Disc> + use<> {
        let at = self.at;
        self.arms().map(move |(arm, r)| ([at[0] + arm[0], at[1] + arm[1]], r))
    }
    /// How high its middle is above the water.
    fn lift(&self) -> f64 {
        // the larger they are, the less of them is under water
        self.home.kind.high() * self.home.size + (self.home.size - 1.) * 0.3
    }
    /// The heights where something solid is in its way.
    fn heights(&self) -> u128 {
        // it sways, and not even the flattest get under what lies right above the water
        let [low, high] = self.home.kind.reach().map(|v| v * self.home.size + self.lift());
        stack((low - 0.15).floor() as i32, ((high + 0.15).ceil() as i32).max(2))
    }

    /// Looks for a place on the water, as near as there is one. `taken`: the discs of the others.
    fn launch(&mut self, shore: &Shore, taken: &[Disc]) {
        /// How much room there is around it.
        const ROOM: f64 = 0.2;
        let [x, _, z] = self.home.at;
        for i in 0..260 {
            // a spiral
            let (r, a) = (f64::from(i).sqrt() * 0.95, f64::from(i) * 2.39996);
            self.at = [x + a.sin() * r, z + a.cos() * r];
            for more in [0., 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.6] {
                self.turn = self.home.turn + more;
                let fits = |(p, r): Disc| {
                    let disc = (p, r + ROOM);
                    let other = || taken.iter().any(|t| touch(disc, *t).is_some());
                    !other() && shore.ropes(disc).next().is_none() && shore.walls(disc, self.heights()).next().is_none()
                };
                if self.discs().all(fits) {
                    self.afloat = true;
                    return;
                }
            }
        }
    }

    /// How fast one of its places moves that way.
    fn pace(&self, arm: [f64; 2], way: [f64; 2]) -> f64 {
        let lever = arm[0] * way[1] - arm[1] * way[0];
        self.speed[0] * way[0] + self.speed[1] * way[1] + self.spin * lever
    }
    /// Moves one of its places that way: by `far`, and so much `faster`. Some of that turns it.
    fn push(&mut self, arm: [f64; 2], way: [f64; 2], far: f64, faster: f64) {
        let long = self.home.kind.size()[2] * self.home.size;
        // to the right means that what is ahead moves to the right
        let lever = (arm[0] * way[1] - arm[1] * way[0]) / (long * long);
        let weight = 1. + lever * lever * long * long;
        for i in 0..2 {
            self.at[i] += way[i] * far / weight;
            self.speed[i] += way[i] * faster / weight;
        }
        self.turn += lever * far / weight;
        self.spin += lever * faster / weight;
    }
    /// Drifts on for a moment. `who`: somebody who is in the water, too.
    fn drift(&mut self, time: f64, dt: f64, who: Option<[f64; 2]>) {
        // slow currents, not quite the same for everyone
        let t = time * 0.06 + self.own;
        let flow = [(t * 1.3).sin() + 0.6 * (t * 2.9 + 1.7).sin(), (t * 1.1 + 4.).cos() + 0.6 * (t * 2.3).sin()];
        for (speed, flow) in self.speed.iter_mut().zip(flow) {
            *speed += (flow * 0.2 - *speed) * 0.45 * dt;
        }
        self.spin += (0.05 * (t * 1.7).sin() - self.spin) * 0.35 * dt;
        if let Some(who) = who {
            let near = self.arms().filter_map(|(arm, r)| Some((touch((self.on(arm), r), (who, 2.4))?, arm)));
            if let Some(((deep, out), arm)) = deepest(near) {
                self.push(arm, out, 0., deep.min(3.) * 9. * dt);
            }
        }
        for i in 0..2 {
            self.speed[i] = clamp(self.speed[i], -9., 9.);
            self.at[i] += self.speed[i] * dt;
        }
        self.spin = clamp(self.spin, -2., 2.);
        self.turn += self.spin * dt;
        if self.home.kind == What::Ball {
            let pace = self.speed[0].hypot(self.speed[1]);
            if pace > 1e-6 {
                let axis = [self.speed[1] / pace, 0., -self.speed[0] / pace];
                self.rolled = after(turning(axis, pace * dt / (1.35 * self.home.size)), self.rolled);
            }
        }
    }
    /// What of the shore it touches most, and at which of its discs.
    fn aground(&self, shore: &Shore) -> Option<(Touch, [f64; 2])> {
        deepest(self.arms().flat_map(|(arm, r)| {
            let disc = (self.on(arm), r);
            shore.walls(disc, self.heights()).chain(shore.ropes(disc)).map(move |t| (t, arm))
        }))
    }
    /// Stops at the shore. `was`: where it was before, and how it was turned.
    fn stop(&mut self, shore: &Shore, was: ([f64; 2], f64)) {
        for _ in 0..4 {
            let Some(((deep, out), arm)) = self.aground(shore) else { return };
            let pace = self.pace(arm, out);
            self.push(arm, out, deep, (pace * -BOUNCE).max(0.));
        }
        if self.aground(shore).is_some_and(|t| t.0 .0 > 0.05) {
            // it is stuck
            (self.at, self.turn, self.speed, self.spin) = (was.0, was.1, [0.; 2], 0.);
        }
    }
    /// Where its middle is, and how it is turned. `wind`: how high the waves are.
    fn pose(&self, time: f64, wind: f64) -> (V3, Turn) {
        let Thing { at: [_, y, _], kind, .. } = self.home;
        let mut at = [self.at[0], y, self.at[1]];
        // its front is where `z` points in its shape
        let mut turn = turning([0., 1., 0.], PI - self.turn);
        if !kind.hull().is_empty() {
            let t = time + self.own * 9.;
            at[1] += self.lift() + wind.min(2.) * (0.035 * (t * 1.3).sin() + 0.025 * (t * 2.1).sin());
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
        let there: Vec<_> = near.chunks().flat_map(|c| &c.things).copied().collect();
        self.go_on(near, &there, time, dt, who);
    }
    fn go_on(&mut self, ground: &dyn Ground, there: &[Thing], time: f64, dt: f64, who: Option<[f64; 2]>) {
        self.live.retain(|l| there.contains(&l.home));
        let known = self.live.len();
        for thing in there {
            if !self.live.iter().any(|l| l.home == *thing) {
                self.live.push(Live::new(*thing));
            }
        }
        let shore = Shore { ground, lines: self.live.iter().flat_map(|l| l.home.lines()).collect() };
        if self.live.len() > known {
            self.tried = f64::MIN;
            // a rope may have come last
            for l in &mut self.live {
                l.afloat &= !l.discs().any(|d| shore.ropes(d).any(|t| t.0 > 0.1));
            }
        }
        if (time - self.tried).abs() > 1. {
            // the maze around it may not have been built yet
            self.tried = time;
            for i in 0..self.live.len() {
                if !self.live[i].afloat {
                    let taken: Vec<_> = self.live.iter().filter(|l| l.afloat).flat_map(Live::discs).collect();
                    self.live[i].launch(&shore, &taken);
                }
            }
        }
        let steps = (dt * 30.).ceil().clamp(1., 15.);
        let dt = dt.min(0.5) / steps;
        for _ in 0..steps as i32 {
            let was: Vec<_> = self.live.iter().map(|l| (l.at, l.turn)).collect();
            let floats = |l: &Live| l.afloat && !l.home.kind.hull().is_empty();
            for l in self.live.iter_mut().filter(|l| floats(l)) {
                l.drift(time, dt, who);
            }
            self.crowd();
            for (l, was) in self.live.iter_mut().zip(was).filter(|(l, _)| floats(l)) {
                l.stop(&shore, was);
            }
        }
    }
    /// They push each other away.
    fn crowd(&mut self) {
        for i in 1..self.live.len() {
            let (rest, [a, ..]) = self.live.split_at_mut(i) else { return };
            if !a.afloat {
                continue;
            }
            for b in rest.iter_mut().filter(|b| b.afloat) {
                let pairs = a.arms().flat_map(|(p, r)| b.arms().map(move |(q, s)| [(p, r), (q, s)]));
                let touching = pairs.filter_map(|[(p, r), (q, s)]| Some((touch((a.on(p), r), (b.on(q), s))?, [p, q])));
                let Some(((deep, out), [p, q])) = deepest(touching) else { continue };
                let faster = ((b.pace(q, out) - a.pace(p, out)) * BOUNCE).max(0.);
                a.push(p, out, deep / 2., faster / 2.);
                b.push(q, out.map(|v| -v), deep / 2., faster / 2.);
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
    use crate::maze::{Level, Maze};
    use crate::scene::QUALITIES;
    use crate::shaders::{self, tests::same};
    use crate::walk::testing::Land;

    #[test]
    fn shaders_know_the_same_fields() {
        let shader = shaders::scene(QUALITIES[0]);
        same!(One, "Thing" in shader, at turn size skins);
        same!(List, "Things" in shader, count all);
    }

    /// All the corners of something as it lies there.
    fn corners(shapes: &Shapes, one: &Live, time: f64) -> Vec<V3> {
        let of = shapes.of(one.home.kind, f64::MAX);
        let mut which = shapes.indices[of.start as usize..of.end as usize].to_vec();
        which.sort_unstable();
        which.dedup();
        let (at, [x, y, z, w]) = one.pose(time, 1.);
        let turned = |p: V3| {
            let t = mul(cross([x, y, z], p), 2.);
            add(p, add(mul(t, w), cross([x, y, z], t)))
        };
        let point = |i: u32| mul(shapes.points[i as usize].at.map(f64::from), one.home.size);
        which.into_iter().map(|i| add(at, turned(point(i)))).collect()
    }
    fn floating() -> impl Iterator<Item = What> {
        What::ALL.into_iter().filter(|k| !k.hull().is_empty())
    }

    #[test]
    fn discs_cover_all_of_it() {
        let shapes = Shapes::new();
        for kind in floating() {
            let mut one = Live::new(Thing { at: [7., 0., -3.], turn: 0.7, kind, look: 0, size: 1.5 });
            let mut out = 0f64;
            for p in (0..20).flat_map(|i| corners(&shapes, &one, f64::from(i))) {
                let off = one.discs().map(|(at, r)| (p[0] - at[0]).hypot(p[2] - at[1]) - r).fold(f64::MAX, f64::min);
                out = out.max(off);
                let y = p[1].floor() as i32;
                assert!(one.heights() & stack(y, y + 1) != 0, "{kind:?} {p:?}");
            }
            // and they do not go much farther than it does
            one.turn = 0.;
            let end = |way: [f64; 2], at: [f64; 2]| (at[0] - 7.) * way[0] + (at[1] + 3.) * way[1];
            let more = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]].map(|way| {
                let shape = corners(&shapes, &one, 0.).iter().map(|p| end(way, [p[0], p[2]])).fold(f64::MIN, f64::max);
                one.discs().map(|(at, r)| end(way, at) + r).fold(f64::MIN, f64::max) - shape
            });
            println!("{kind:?}: {out:.2} out of them, {more:.2?} beyond it");
            assert!(out < 0.05, "{kind:?} {out}");
            assert!(more.iter().all(|m| (-0.05..0.9).contains(m)), "{kind:?} {more:?}");
        }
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
        for (i, kind) in floating().enumerate() {
            // it is put into the pillar, and finds a place beside it
            let home = Thing { at: [20., 0., 10.], turn: 0.4, kind, look: 0, size: 1. };
            let rope = Thing { at: [31., 0., 20.], turn: 0., kind: What::Rope, look: 0, size: 20. };
            let mut all = Things::default();
            let shore = Shore { ground: &Pond, lines: rope.lines().collect() };
            let (mut moved, mut turned) = (0., 0.);
            let mut who = None;
            for step in 0..20 * 600 {
                let time = f64::from(step) / 20.;
                let was = all.live.first().map(|one| (one.at, one.turn));
                all.go_on(&Pond, &[home, rope], time, 1. / 20., who);
                let one = &all.live[0];
                assert!(one.afloat, "{kind:?}");
                if let Some((at, turn)) = was {
                    moved += (one.at[0] - at[0]).hypot(one.at[1] - at[1]);
                    turned += (one.turn - turn).abs();
                }
                // somebody swims past, and into it
                who = (100. ..160.).contains(&time).then(|| [one.at[0] + 3., one.at[1] + f64::from(i as i32) - 2.]);
                let deep = one.aground(&shore).map_or(0., |t| t.0 .0);
                assert!(deep < 0.06, "{kind:?} is {deep} deep in something after {time} s");
            }
            println!("{kind:?}: {moved:.0} tiles in ten minutes, turned by {turned:.1}");
            assert!((10. ..400.).contains(&moved), "{kind:?} moved {moved}");
        }
    }

    /// In the rooms as they are: nothing that floats stands in a wall, in a pillar, in a slide, in a rope or in something else that
    /// floats, neither at first nor later.
    #[test]
    fn nothing_floats_into_anything() {
        let shapes = Shapes::new();
        let (mut count, mut without, mut far) = (0, 0, vec![]);
        for level in [(3, 0), (7, 1), (7, 2), (5, 3)].map(|(seed, deep)| Level { seed, deep }) {
            let maze = Maze::new(level);
            let land = Land::new(&maze);
            for block in (0..36).map(|i| [i % 6, i / 6]) {
                let there = maze.survey(block).things;
                let mut all = Things::default();
                for step in 0..20 * 40 {
                    let time = f64::from(step) / 20.;
                    all.go_on(&land, &there, time, if step == 0 { 0. } else { 1. / 20. }, None);
                    if step % 200 != 0 {
                        continue;
                    }
                    let lines = there.iter().flat_map(Thing::lines).collect();
                    let shore = Shore { ground: &land, lines };
                    let floats: Vec<_> = all.live.iter().filter(|l| !l.home.kind.hull().is_empty()).collect();
                    if step == 0 {
                        count += floats.len();
                        without += floats.iter().filter(|l| !l.afloat).count();
                    }
                    for (i, one) in floats.iter().enumerate().filter(|(_, l)| l.afloat) {
                        let what =
                            format!("{level:?} {block:?} {:?} size {} after {time} s", one.home.kind, one.home.size);
                        if step == 0 {
                            far.push((one.at[0] - one.home.at[0]).hypot(one.at[1] - one.home.at[2]));
                        }
                        let deep = one.aground(&shore).map_or(0., |t| t.0 .0);
                        assert!(deep < 0.06, "{what}: {deep} deep");
                        for p in corners(&shapes, one, time) {
                            let [x, y, z] = p.map(|v| v.floor() as i32);
                            assert!(land.column(x, z) & stack(y, y + 1) == 0, "{what}: {p:?} is solid");
                        }
                        let others = floats[..i].iter().filter(|l| l.afloat).flat_map(|l| l.discs());
                        let pairs = others.flat_map(|a| one.discs().filter_map(move |b| touch(a, b)));
                        let most = pairs.map(|t| t.0).fold(0., f64::max);
                        assert!(most < 0.3, "{what}: {most} deep in another");
                    }
                }
            }
        }
        far.sort_by(f64::total_cmp);
        let [half, most] = [far.len() / 2, far.len() - 1].map(|i| far[i]);
        println!("{count} toys, {without} without a place; half of them within {half:.1} tiles of theirs, all within {most:.1}");
        assert!(count > 300 && without * 50 < count, "{without} of {count}");
    }
}
