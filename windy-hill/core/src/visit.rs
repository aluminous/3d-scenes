//! Where the visitor is: at one of the places, on foot, in the air with the gulls, or on the way between places.

use crate::camera::Eye;
use crate::craft::{hold_on, on_jetty, DECK};
use crate::flight::*;
use crate::land::{cliff_edge, past_cliff, tarn, TARN};
use crate::math::*;
use crate::views::*;
use crate::world::World;

/// Height of the eye of someone who walks.
const EYE: f64 = 1.9;
/// A tour goes on after so many seconds, and after so many in the air.
const STAY: f64 = 22.;
const STAY_ALOFT: f64 = 75.;
/// Metres a second of someone who flies about freely: slowly, in a hurry, and up or down.
const GLIDE: f64 = 9.;
const RUSH: f64 = 26.;
const RISE: f64 = 7.;
/// Nobody flies higher than this, nor farther from the middle of the hill.
const CEILING: f64 = 130.;
const AWAY: f64 = 460.;
/// Metres that one keeps from the cliff while lower than its edge: its rocks stand out.
const BERTH: f64 = 7.;

/// Which way the visitor wants to go: ahead, to the right and up, from -1 to 1.
#[derive(Clone, Copy, Default)]
pub struct Steps {
    pub ahead: f64,
    pub right: f64,
    pub rise: f64,
    pub run: bool,
}

/// A small turn, to the right and up, and a small step the same way: the visitor leans to look round something.
#[derive(Clone, Copy, Default)]
pub struct Aside {
    pub turn: [f64; 2],
    pub step: [f64; 2],
    /// Of the turn to the right, what belongs to the place and not to the moment.
    pub framed: f64,
}

/// A flight from one place to another.
struct Way {
    from: Pose,
    to: Pose,
    /// From 0 to 1, and how many seconds it takes.
    t: f64,
    seconds: f64,
    distance: f64,
    lift: f64,
    hop: Hop,
    /// It ends, or began, with the gulls; how the head was turned then.
    joins: bool,
    leaves: Option<[f64; 2]>,
    /// The bearing at its beginning, the bearing of the way itself, and the one at its end.
    start: f64,
    along: f64,
    end: f64,
}

pub struct Visit {
    /// The last place that was picked.
    pub view: usize,
    pub pose: Pose,
    /// How far the head is turned to the right and up, and how far it will be.
    pub turned: [f64; 2],
    pub turn_to: [f64; 2],
    pub zoom: f64,
    pub zoom_to: f64,
    pub steps: Steps,
    pub aside: Aside,
    /// Goes on to the next place by itself.
    pub tour: bool,
    way: Option<Way>,
    /// With the gulls: how far along the route, how fast (1: as they do), how far to the right.
    aloft: bool,
    along: f64,
    pace: f64,
    side: f64,
    /// Flies about freely, and how fast: to the east, up and to the south.
    free: bool,
    drift: V3,
    on_foot: bool,
    idle: f64,
    /// How far the lens is open, and where it is sharp.
    pub lens: f64,
    pub focus: f64,
}

/// Gathers way, holds it, loses it.
fn ease(t: f64) -> f64 {
    const A: f64 = 0.32;
    let r = |x: f64| A * (x * x * x - x * x * x * x / 2.);
    if t < A {
        r(t / A) / (1. - A)
    } else if t > 1. - A {
        1. - r((1. - t) / A) / (1. - A)
    } else {
        (t - A / 2.) / (1. - A)
    }
}

/// When it is `k` of the way: [`ease`] the other way round.
fn when(k: f64) -> f64 {
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..30 {
        let t = (lo + hi) / 2.;
        *if ease(t) < k { &mut lo } else { &mut hi } = t;
    }
    lo
}

/// How far to go toward a goal in `dt` seconds.
fn toward(rate: f64, dt: f64) -> f64 {
    1. - (-dt * rate).exp()
}

/// Seconds for a way of `d` metres.
fn seconds(d: f64) -> f64 {
    clamp(1.4 + d / 52., 2.4, 12.)
}

fn at_place(world: &World, v: &View) -> Pose {
    Pose { at: [v.x, world.land.height(v.x, v.z) + v.eye, v.z], yaw: v.yaw, pitch: v.pitch, roll: 0. }
}

impl Visit {
    /// Stands at a place, or flies.
    pub fn new(world: &World, view: usize) -> Self {
        let view = view.min(VIEWS.len() - 1);
        let v = &VIEWS[view];
        Self {
            view,
            pose: if v.fly { world.route.pose(0., 0.) } else { at_place(world, v) },
            turned: [0.; 2],
            turn_to: [0.; 2],
            zoom: 1.,
            zoom_to: 1.,
            steps: Steps::default(),
            aside: Aside::default(),
            tour: false,
            way: None,
            aloft: v.fly,
            along: 0.,
            pace: 1.,
            side: 0.,
            free: false,
            drift: [0.; 3],
            on_foot: false,
            idle: 0.,
            lens: if v.focus.is_some() { 1. } else { 0. },
            focus: v.focus.unwrap_or(1.),
        }
    }

    /// Is at another place at once, or with the gulls.
    pub(crate) fn jump(&mut self, world: &World, view: usize) {
        let Self { steps, aside, tour, .. } = *self;
        *self = Self { steps, aside, tour, ..Self::new(world, view) };
    }

    /// Between two places.
    pub fn on_the_way(&self) -> bool {
        self.way.is_some()
    }

    /// Where the visitor's feet are, if they are walking about.
    pub fn feet(&self) -> Option<[f64; 2]> {
        self.on_foot.then_some([self.pose.at[0], self.pose.at[2]])
    }

    /// If the visitor flies along the route: how far they are and how fast.
    pub fn flight(&self) -> Option<(f64, f64)> {
        self.aloft.then_some((self.along, self.pace))
    }

    /// What the visitor sees on a page of this shape. `sway`: seconds, if the camera sways a little.
    pub fn eye(&self, sway: Option<f64>, aspect: f64) -> Eye {
        let (p, aside) = (&self.pose, &self.aside);
        let sway = |k: f64, phase: f64, size: f64| sway.map_or(0., |t| (t * k + phase).sin() * size);
        let (sy, cy) = (p.yaw + self.turned[0] + aside.turn[0] + sway(0.13, 0., 0.010)).sin_cos();
        let (sp, cp) = clamp(p.pitch + self.turned[1] + aside.turn[1] + sway(0.17, 1., 0.006), -1.1, 1.0).sin_cos();
        let ahead = [sy * cp, sp, -cy * cp];
        let level = [cy, 0., sy];
        let (sl, cl) = (p.roll * self.turned[0].cos()).sin_cos();
        let right = sub(mul(level, cl), mul(cross(level, ahead), sl));
        // as wide as 1.3 on a wide page, but neither too low nor too high
        let height = clamp(2. * ((1.30f64 / 2.).tan() / aspect).atan(), 0.80, 1.22) / self.zoom;
        let step = add(mul(level, aside.step[0]), [0., aside.step[1], 0.]);
        let at = add(add(p.at, step), [sway(0.21, 0., 0.10), sway(0.33, 0., 0.05), 0.]);
        Eye { at, right, up: cross(right, ahead), ahead, height, aspect }
    }

    pub fn magnify(&mut self, by: f64) {
        self.zoom_to = clamp(self.zoom_to * by, 0.8, 4.);
    }

    /// Sets out for another place.
    pub(crate) fn go(&mut self, world: &World, view: usize) {
        let view = view.min(VIEWS.len() - 1);
        let v = &VIEWS[view];
        let flying = self.aloft && self.way.is_none();
        if v.fly && self.aloft && self.view == view {
            return;
        }
        (self.view, self.on_foot, self.free, self.zoom_to, self.idle) = (view, false, false, 1., 0.);
        // look round from where the visitor was looking, not from where the place faces
        self.pose.yaw += self.turned[0];
        self.pose.pitch += self.turned[1];
        let leaves = flying.then_some(self.turned);
        (self.turned, self.turn_to) = ([0.; 2], [0.; 2]);
        let from = self.pose;
        let mut to = at_place(world, v);
        if v.fly {
            let s = world.route.nearest(from.at[0], from.at[2]);
            let near = world.route.at(s);
            let t = seconds(hypot(near[0] - from.at[0], near[2] - from.at[2]) + 30.);
            (self.along, self.pace, self.side) = (s - PACE * t * 0.35, 1., 0.);
            to = world.route.pose(self.along + PACE * t, 0.);
        }
        let (dx, dz) = (to.at[0] - from.at[0], to.at[2] - from.at[2]);
        let distance = hypot(dx, dz);
        let lift = clamp(distance * 0.06, 0., 24.);
        let along = near_turn(dx.atan2(-dz), from.yaw);
        // an end that lies with the gulls flies on with them in the meantime
        let seconds = seconds(distance);
        let aloft = |t: f64| {
            let q = toward(1.6, t);
            world.route.pose(self.along + PACE * (t + (self.pace - 1.) * q / 1.6), self.side * (1. - q)).at
        };
        let way = |k: f64| {
            let gulls = if flying || v.fly { aloft(seconds * when(k)) } else { [0.; 3] };
            lerp3(if flying { gulls } else { from.at }, if v.fly { gulls } else { to.at }, k)
        };
        let hop = Hop::new(&world.land, &world.places, way, lift);
        self.way = Some(Way {
            from,
            to,
            t: 0.,
            seconds,
            distance,
            lift,
            hop,
            joins: v.fly,
            leaves,
            start: from.yaw,
            along,
            end: along,
        });
        self.aloft = flying || v.fly;
    }

    /// `playing`: time passes.
    pub fn step(&mut self, world: &World, dt: f64, playing: bool) {
        let Steps { ahead, right, rise, .. } = self.steps;
        let moves = ahead != 0. || right != 0.;
        if moves || rise != 0. {
            self.tour = false;
        }
        if self.way.is_none() && !self.free && (rise > 0. || self.aloft && rise < 0.) {
            // off the ground, or away from the gulls, as fast as they were
            let (s, c) = self.pose.yaw.sin_cos();
            let pace = if self.aloft { PACE * self.pace } else { 0. };
            self.drift = [s * pace, 0., -c * pace];
            (self.free, self.aloft, self.on_foot) = (true, false, false);
        }
        if self.aloft {
            let free = self.way.is_none();
            let q = toward(1.6, dt);
            let pace = match (free, ahead) {
                (true, a) if a > 0. => 1. + a,
                (true, a) if a < 0. => 1. + 0.65 * a,
                _ => 1.,
            };
            self.pace += (pace - self.pace) * q;
            self.side += (if free { right * 9. } else { 0. } - self.side) * q;
            // while the gulls stand still, the visitor can still go ahead
            if playing || !free || ahead > 0. {
                self.along += dt * PACE * self.pace;
            }
            if moves {
                self.idle = 0.;
            }
        }
        if let Some(way) = &mut self.way {
            way.t += dt / way.seconds;
            let aloft = |[yaw, pitch]: [f64; 2]| {
                let p = world.route.pose(self.along, self.side);
                Pose { yaw: p.yaw + yaw, pitch: p.pitch + pitch, ..p }
            };
            let from = way.leaves.map_or(way.from, aloft);
            let to = if way.joins { aloft([0.; 2]) } else { way.to };
            self.pose = way.pose(from, to);
            if way.t >= 1. {
                self.aloft = way.joins;
                self.pose.yaw = near_turn(self.pose.yaw, 0.);
                self.way = None;
            }
        } else if self.aloft {
            self.pose = world.route.pose(self.along, self.side);
        } else if self.free {
            self.soar(world, dt);
        } else {
            if moves {
                self.on_foot = true;
                self.walk(world, dt);
            }
            if self.on_foot {
                let [x, y, z] = &mut self.pose.at;
                *y += (footing(world, *x, *z) + EYE - *y) * toward(9., dt);
            }
            self.pose.roll = 0.;
        }
        for i in 0..2 {
            self.turned[i] += (self.turn_to[i] - self.turned[i]) * toward(9., dt);
        }
        self.zoom += (self.zoom_to - self.zoom) * toward(8., dt);
        // the lens opens only among the poppies, and only once we have arrived
        let v = &VIEWS[self.view];
        let there = self.way.is_none() && !self.free && hypot(self.pose.at[0] - v.x, self.pose.at[2] - v.z) < 2.5;
        match v.focus.filter(|_| there) {
            Some(focus) => {
                self.lens += (1. - self.lens) * toward(1.6, dt);
                self.focus = focus;
            }
            None => self.lens -= self.lens * toward(5., dt),
        }
        if playing {
            self.idle += dt;
        }
        if self.tour && self.way.is_none() && self.idle > if self.aloft { STAY_ALOFT } else { STAY } {
            self.go(world, (self.view + 1) % VIEWS.len());
        }
    }

    /// One step on foot. Rocks and trees stand in the way, feet stay dry, and the cliff is not for jumping.
    fn walk(&mut self, world: &World, dt: f64) {
        let Steps { ahead, right, run, .. } = self.steps;
        let (s, c) = self.facing().sin_cos();
        let far = hypot(ahead, right);
        let v = if run { 11. } else { 4.6 } * dt * far.min(1.) / far;
        let [x, _, z] = self.pose.at;
        let mut p = [x + (s * ahead + c * right) * v, z + (-c * ahead + s * right) * v];
        for r in world.places.rocks.iter().filter(|r| r.height >= 0.9) {
            let (dx, dz) = (p[0] - r.at[0], p[1] - r.at[2]);
            let d = hypot(dx, dz);
            let Some(stone) = r.hero() else {
                push(&mut p, [r.at[0], r.at[2]], r.radius + 0.45);
                continue;
            };
            if d > stone.reach + 1. {
                continue;
            }
            let y = world.land.height(p[0], p[1]) + 1.;
            let (gap, n) = r.gap(stone, [p[0], y, p[1]]);
            let l = hypot(n[0], n[2]);
            if gap < 0.45 && y < r.at[1] + stone.reach && l > 0.2 {
                let k = (0.45 - gap) / l.max(0.35) / l;
                p = [p[0] + n[0] * k, p[1] + n[2] * k];
            }
        }
        for t in &world.places.trees {
            push(&mut p, [t.x, t.z], 0.55 * t.size + 0.35);
        }
        if !on_jetty(p[0], p[1]) {
            if on_jetty(x, z) && tarn(p[0], p[1]) < 0.25 {
                p = hold_on(p[0], p[1]);
            } else {
                keep(&mut p, tarn, 0.25);
            }
        }
        keep(&mut p, |x, z| -past_cliff(x, z), 1.4);
        let (d, edge) = (hypot(p[0], p[1]), edge(p[0], p[1]));
        if d > edge {
            p = p.map(|v| v * edge / d);
        }
        (self.pose.at[0], self.pose.at[2]) = (p[0], p[1]);
    }

    /// Which way the visitor looks, as a bearing.
    fn facing(&self) -> f64 {
        self.pose.yaw + self.turned[0] + self.aside.turn[0]
    }

    /// One moment of free flight: over the ground and round the rocks. Whoever sinks to ground that bears them stands on it.
    fn soar(&mut self, world: &World, dt: f64) {
        let Steps { ahead, right, rise, run } = self.steps;
        let (s, c) = self.facing().sin_cos();
        let v = if run { RUSH } else { GLIDE } / hypot(ahead, right).max(1.);
        let up = if run { 2. * RISE } else { RISE };
        let goal = [(s * ahead + c * right) * v, rise * up, (-c * ahead + s * right) * v];
        self.drift = lerp3(self.drift, goal, toward(4., dt));
        self.pose.roll -= self.pose.roll * toward(3., dt);

        let was = self.pose.at;
        let mut p = add(was, mul(self.drift, dt));
        // those of the cliff are the large ones that do not reach above the turf
        for r in world.places.rocks.iter().filter(|r| r.height >= 0.9 || r.hero().is_some_and(|s| s.reach > 5.)) {
            let away = hypot(p[0] - r.at[0], p[2] - r.at[2]);
            match r.hero() {
                Some(stone) if away < stone.reach + 1. => {
                    let (gap, n) = r.gap(stone, p);
                    if gap < 1.2 {
                        p = add(p, mul(n, 1.2 - gap));
                    }
                }
                None if away < r.radius + 0.6 => {
                    // over the top of it
                    p[1] = p[1].max(world.land.height(r.at[0], r.at[2]) + r.height + 0.6);
                }
                _ => {}
            }
        }
        for t in &world.places.trees {
            if p[1] < world.land.height(t.x, t.z) + 9.5 * t.size {
                let mut q = [p[0], p[2]];
                push(&mut q, [t.x, t.z], 0.55 * t.size + 0.35);
                (p[0], p[2]) = (q[0], q[1]);
            }
        }
        let top = world.land.height(cliff_edge(p[2]) - 4., p[2]) + EYE;
        if p[1] < top && past_cliff(p[0], p[2]) > 0. {
            let mut q = [p[0], p[2]];
            keep(&mut q, past_cliff, BERTH);
            // whoever sinks over the edge drifts away from it
            let share = if past_cliff(was[0], was[2]) < BERTH - 0.5 { toward(3., dt) } else { 1. };
            (p[0], p[2]) = (mix(p[0], q[0], share), mix(p[2], q[1], share));
        }
        // the gulls may have been farther out than this, and from there the way leads only back
        let (d, most) = (hypot(p[0], p[2]), hypot(was[0], was[2]).max(AWAY));
        if d > most {
            (p[0], p[2]) = (p[0] * most / d, p[2] * most / d);
        }
        // before a wall it goes up first, then on
        let climb = 40. * dt;
        if floor(world, p[0], p[2]) > p[1] + climb {
            (p[0], p[2]) = (was[0], was[2]);
        }
        let floor = floor(world, p[0], p[2]);
        p[1] = p[1].min(CEILING.max(was[1]));
        if p[1] < floor {
            p[1] = floor.min(p[1] + climb);
            self.drift[1] = self.drift[1].max(0.);
            if rise < 0. && bears(p[0], p[2]) {
                (self.free, self.on_foot) = (false, true);
            }
        }
        self.pose.at = p;
    }
}

/// What feet stand on.
fn footing(world: &World, x: f64, z: f64) -> f64 {
    if on_jetty(x, z) {
        TARN.y + DECK
    } else {
        world.land.height(x, z)
    }
}

/// How low one can fly: at the height of the eyes over ground and water, and higher where the ground has no detail.
fn floor(world: &World, x: f64, z: f64) -> f64 {
    let water = if tarn(x, z) < 0. { TARN.y } else { f64::MIN };
    let (d, edge) = (hypot(x, z), edge(x, z));
    footing(world, x, z).max(water) + EYE + 13. * sstep(edge, edge + 60., d)
}

/// Whether one can stand there: feet stay dry, and the cliff is not for climbing.
fn bears(x: f64, z: f64) -> bool {
    let dry = on_jetty(x, z) || tarn(x, z) >= 0.25;
    dry && past_cliff(x, z) <= -1.4 && hypot(x, z) <= edge(x, z)
}

/// How far from the middle the detailed ground ends in this direction. Along the southern cliff it reaches farther.
fn edge(x: f64, z: f64) -> f64 {
    let d = hypot(x, z);
    let south = (z * 0.5895 - x * 0.8078) / if d == 0. { 1. } else { d };
    mix(340., 376., sstep(120., 240., x)) + 85. * sstep(0.950, 0.985, south)
}

/// Keeps a point `r` away from another.
fn push(p: &mut [f64; 2], c: [f64; 2], r: f64) {
    let (dx, dz) = (p[0] - c[0], p[1] - c[1]);
    let d = hypot(dx, dz);
    if d < r && d > 0. {
        *p = [c[0] + dx / d * r, c[1] + dz / d * r];
    }
}

/// Keeps a point where a distance is at least `least`.
fn keep(p: &mut [f64; 2], distance: impl Fn(f64, f64) -> f64, least: f64) {
    let [x, z] = *p;
    let d = distance(x, z);
    if d < least {
        let g = [distance(x + 0.2, z) - distance(x - 0.2, z), distance(x, z + 0.2) - distance(x, z - 0.2)];
        let l = hypot(g[0], g[1]);
        if l > 0. {
            *p = [x + g[0] / l * (least - d), z + g[1] / l * (least - d)];
        }
    }
}

impl Way {
    /// `from` and `to` move along if they are in the air.
    fn pose(&mut self, from: Pose, to: Pose) -> Pose {
        let q = clamp(self.t, 0., 1.);
        let (k, e) = (ease(q), q * q * (3. - 2. * q));
        // long ways are flown looking ahead, short ones looking from the one view to the other
        let far = sstep(60., 130., self.distance);
        self.start = near_turn(from.yaw, self.start);
        self.end = near_turn(to.yaw, self.end);
        let (first, last) = (sstep(0., 0.36, q), sstep(0.60, 1., q));
        let yaw = if far > 0. {
            mix(mix(self.start, self.along, first), self.end, last)
        } else {
            self.start + (near_turn(self.end, self.start) - self.start) * e
        };
        let pitch = mix(mix(from.pitch, -0.16, first * far), to.pitch, mix(e, last, far));
        let at = lerp3(from.at, to.at, k);
        Pose {
            at: [at[0], at[1] + (PI * k).sin() * self.lift + self.hop.at(k), at[2]],
            yaw,
            pitch: mix(pitch, to.pitch, last),
            roll: mix(from.roll, to.roll, e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::SEA;

    /// Flies from wherever the visitor is to a place. Returns how close they came to the ground.
    fn fly(world: &World, visit: &mut Visit, view: usize) -> f64 {
        visit.go(world, view);
        let mut least = f64::MAX;
        while visit.on_the_way() {
            visit.step(world, 0.1, true);
            let [x, y, z] = visit.pose.at;
            least = least.min(y - world.land.height(x, z));
        }
        least
    }

    #[test]
    fn flights_stay_above_the_ground() {
        let world = World::new();
        let gulls = VIEWS.iter().position(|v| v.fly).unwrap();
        for from in 0..VIEWS.len() {
            for to in (0..VIEWS.len()).filter(|to| *to != from) {
                // the gulls may be anywhere
                for moment in 0..if from == gulls { 30 } else { 1 } {
                    let mut visit = Visit::new(&world, from);
                    visit.steps.ahead = [0., 1., -1.][moment % 3];
                    if from == gulls {
                        (0..moment * 64).for_each(|_| visit.step(&world, 0.1, true));
                    }
                    let least = fly(&world, &mut visit, to);
                    assert!(least > 0.4, "from {from} to {to}, moment {moment}: {least:.2} m");
                }
            }
        }
    }

    /// Moves for some seconds. Returns how close the eye came to the ground.
    fn moved(world: &World, visit: &mut Visit, steps: Steps, seconds: f64) -> f64 {
        visit.steps = steps;
        let mut least = f64::MAX;
        for _ in 0..(seconds * 30.) as usize {
            visit.step(world, 1. / 30., true);
            let [x, y, z] = visit.pose.at;
            least = least.min(y - world.land.height(x, z));
        }
        visit.steps = Steps::default();
        least
    }

    #[test]
    fn one_can_take_off_fly_about_and_land() {
        let world = World::new();
        for view in 0..VIEWS.len() {
            for turn in 0..8 {
                let mut visit = Visit::new(&world, view);
                visit.tour = true;
                moved(&world, &mut visit, Steps { rise: 1., ..Steps::default() }, 1.5);
                assert!(visit.free && !visit.tour && visit.feet().is_none(), "place {view}");
                visit.pose.yaw = f64::from(turn) * PI / 4.;
                for (rise, run) in [(0., true), (-1., true), (1., false), (-0.3, true)] {
                    let steps = Steps { ahead: 1., right: 0.2, rise, run };
                    let least = moved(&world, &mut visit, steps, 12.);
                    let [x, y, z] = visit.pose.at;
                    assert!(least > 0.4, "place {view}, turn {turn}: {least:.2} m");
                    assert!(y <= CEILING && (hypot(x, z) <= AWAY + 0.1 || view == 6), "place {view}: {x} {y} {z}");
                }
            }
        }
    }

    #[test]
    fn sinking_lands_on_dry_ground_only() {
        let world = World::new();
        let sink = Steps { rise: -1., run: true, ..Steps::default() };
        let mut visit = Visit::new(&world, 0);
        moved(&world, &mut visit, Steps { rise: 1., ..Steps::default() }, 3.);
        assert!(visit.pose.at[1] > world.land.height(-138., -14.) + 15.);
        moved(&world, &mut visit, sink, 5.);
        assert!(!visit.free && visit.feet().is_some());
        let height = visit.pose.at[1] - world.land.height(visit.pose.at[0], visit.pose.at[2]);
        assert!((height - EYE).abs() < 0.05, "{height}");
        // the tarn, and the sea before the cliff
        for (at, level) in [([TARN.x, 40., TARN.z], TARN.y), ([420., 40., 60.], SEA)] {
            let mut visit = Visit { free: true, ..Visit::new(&world, 0) };
            visit.pose.at = at;
            moved(&world, &mut visit, sink, 8.);
            assert!(visit.free && visit.pose.at[1] > level + EYE - 0.01, "{:?}", visit.pose.at);
        }
    }

    #[test]
    fn nobody_flies_into_the_cliff() {
        let world = World::new();
        for (z, rise) in [(-100., 0.), (10., -1.), (60., 0.), (140., -0.5), (200., 0.)] {
            let mut visit = Visit { free: true, ..Visit::new(&world, 0) };
            (visit.pose.at, visit.pose.yaw) = ([430., -20., z], -PI / 2.);
            moved(&world, &mut visit, Steps { ahead: 1., rise, run: true, ..Steps::default() }, 10.);
            let [x, y, z] = visit.pose.at;
            assert!(visit.free && past_cliff(x, z) > BERTH - 1. && y > SEA + EYE - 0.01, "{x} {y} {z}");
            for r in &world.places.rocks {
                let gap = r.hero().map_or(1., |stone| r.gap(stone, visit.pose.at).0);
                assert!(gap > 0.3, "{gap:.2} m from a rock at {:?}", r.at);
            }
        }
    }

    #[test]
    fn a_place_is_reached_from_the_air_and_from_the_gulls() {
        let world = World::new();
        let mut visit = Visit::new(&world, 6);
        moved(&world, &mut visit, Steps { rise: 1., ..Steps::default() }, 4.);
        assert!(visit.free && visit.flight().is_none());
        assert!(fly(&world, &mut visit, 6) > 0.4 && visit.flight().is_some() && !visit.free);
        moved(&world, &mut visit, Steps { rise: -1., ..Steps::default() }, 2.);
        assert!(fly(&world, &mut visit, 0) > 0.4 && visit.flight().is_none() && !visit.free);
    }

    #[test]
    fn a_pause_holds_the_tour_but_not_the_visitor() {
        let world = World::new();
        let mut visit = Visit { tour: true, ..Visit::new(&world, 0) };
        (0..400).for_each(|_| visit.step(&world, 0.1, false));
        assert!(visit.view == 0 && visit.tour);
        (0..400).for_each(|_| visit.step(&world, 0.1, true));
        assert!(visit.view == 1);
        let mut visit = Visit::new(&world, 0);
        let from = visit.pose.at;
        visit.steps.ahead = 0.5;
        (0..10).for_each(|_| visit.step(&world, 0.1, false));
        let way = hypot(visit.pose.at[0] - from[0], visit.pose.at[2] - from[2]);
        assert!((way - 2.3).abs() < 0.2, "half a stick, half the pace: {way}");
    }
}
