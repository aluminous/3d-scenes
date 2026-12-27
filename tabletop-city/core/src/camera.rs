//! The camera. It circles round a spot; close to the ground it looks for a clear view by itself.

use indexmap::IndexMap;
use tabletop_gen::city::View;
use tabletop_gen::draw::Eye;
use tabletop_gen::roads::hyp;
use tabletop_gen::walks::Facing;
use tabletop_gen::world::World;

use crate::math::*;

pub const FAR: f64 = 13000.0;

/// Looks at t from d metres away, from the direction `az` and the height `el`, both angles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub t: P3,
    pub az: f64,
    pub el: f64,
    pub d: f64,
}
impl Pose {
    pub fn of(v: &View) -> Self {
        Self { t: v.target, az: v.az, el: v.el, d: v.dist }
    }
    fn toward(&self, o: &Pose, k: f64) -> Pose {
        Pose {
            t: mix3(self.t, o.t, k),
            az: lerp(self.az, o.az, k),
            el: lerp(self.el, o.el, k),
            d: lerp(self.d, o.d, k),
        }
    }
}

/// On the way from one pose to another; `hop` is how far it backs off in between.
#[derive(Clone, Copy, Debug)]
struct Flight {
    from: Pose,
    to: Pose,
    age: f64,
    time: f64,
    hop: f64,
}

/// How the camera sees close to the ground. All of it follows with a little delay.
#[derive(Clone, Copy, Debug, Default)]
struct Low {
    /// height of the ground or roof below the spot in view
    level: Option<f64>,
    /// how much further up and round it goes for a clear view, and how far round it wants to go
    rise: f64,
    turn: f64,
    turn_to: f64,
    /// share of the spot in view that lies in the shade
    shade: f64,
}

/// Steering with keys, each from -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steer {
    pub ahead: f64,
    pub right: f64,
    pub turn: f64,
    pub back: f64,
    /// straight up into the air, over the spot in view
    pub up: f64,
    /// in a hurry
    pub fast: bool,
}

pub struct Camera {
    pub now: Pose,
    pub goal: Pose,
    /// a spot that stays sharp, instead of the one it looks at
    pub pick: Option<P3>,
    pub steer: Steer,
    /// moves a little when left alone
    pub drifts: bool,
    /// somebody holds on to the picture
    pub held: bool,
    /// the city stands still, and so does the camera when left alone
    pub still: bool,
    /// flights are left out, for those who prefer less motion
    pub calm: bool,
    /// follows without any delay, for tests
    pub at_once: bool,
    /// goes this much further round and up than it otherwise would
    pub lean: [f64; 2],
    /// how far away it may go
    pub farthest: f64,
    /// width of the picture divided by its height
    aspect: f64,
    idle: f64,
    flight: Option<Flight>,
    low: Low,
    frames: u32,
    focus: f64,
    pub shot: Shot,
}

/// What the renderer needs to know of the camera for one frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shot {
    pub stand: Stand,
    /// from the world to the picture
    pub clip: Mat,
    pub spread: [f64; 2],
    /// how far beside itself every pixel looks, see `Mat::beside`
    pub shift: [f64; 2],
    pub fov: f64,
    pub near: f64,
    /// distance of what is sharp, and its height in the picture from 0 to 1
    pub focus: f64,
    pub band: f64,
    /// 1 when it stands in the street
    pub close: f64,
    /// lets in more light where the spot in view lies in the shade
    pub lift: f64,
    /// elevation and azimuth as they came out
    pub el: f64,
    pub az: f64,
}
impl Shot {
    /// The same view, a little beside.
    pub fn beside(self, shift: [f64; 2]) -> Self {
        Self { clip: self.clip.beside(shift), shift, ..self }
    }
    pub fn eye(&self) -> Eye {
        let [right, left, lower, upper, ..] = Sides::of(&self.clip).0;
        Eye {
            p: self.stand.p,
            dir: self.stand.z.map(|v| -v),
            fov: self.fov,
            aspect: self.spread[0] / self.spread[1],
            planes: [right, left, lower, upper],
        }
    }
}

impl Camera {
    pub fn new(at: Pose) -> Self {
        Self {
            now: at,
            goal: at,
            pick: None,
            steer: Steer::default(),
            drifts: true,
            held: false,
            still: false,
            calm: false,
            at_once: false,
            lean: [0.0; 2],
            farthest: 2300.0,
            aspect: 1.6,
            idle: 0.0,
            flight: None,
            low: Low::default(),
            frames: 0,
            focus: 1050.0,
            shot: Shot::default(),
        }
    }
    pub fn set_aspect(&mut self, aspect: f64) {
        self.aspect = aspect.clamp(0.05, 20.0);
        self.lens();
    }
    /// Upright pictures show a view from further away.
    fn stretch(&self) -> f64 {
        if self.aspect < 0.8 {
            1.25
        } else {
            1.0
        }
    }
    /// How much further away than an overview says the camera is at the beginning.
    pub fn entrance(&self) -> f64 {
        if self.aspect < 0.8 {
            1.2
        } else {
            1.0
        }
    }
    /// A long lens for close-ups, a wider one when the horizon comes into view.
    fn lens(&mut self) {
        let wide = 28.0 + 17.0 * (1.0 - smooth(0.2, 0.46, self.now.el)) * smooth(480.0, 1000.0, self.now.d);
        let fov = clamp(wide * (0.62 / self.aspect + 0.38).max(1.0), 28.0, 58.0);
        let t = (fov.to_radians() / 2.0).tan();
        self.shot.fov = fov;
        self.shot.spread = [t * self.aspect, t];
        self.shot.near = clamp(self.now.d * 0.06, 2.5, 12.0);
    }

    /// Something has been done with the camera: it stops flying and drifting.
    pub fn touch(&mut self) {
        self.idle = 0.0;
        self.flight = None;
    }
    /// Lets it drift without waiting.
    pub fn rest(&mut self) {
        self.idle = 99.0;
    }
    pub fn fly(&mut self, to: &View, seconds: f64) {
        self.pick = None;
        let from = self.goal;
        let mut to = Pose::of(to);
        to.az = from.az + wrap(to.az - from.az);
        to.d *= self.stretch();
        if self.calm {
            self.goal = to;
            return;
        }
        let way = (from.t[0] - to.t[0]).hypot(from.t[2] - to.t[2]);
        self.flight = Some(Flight { from, to, age: 0.0, time: seconds, hop: (way * 0.35).min(500.0) });
        self.idle = 0.0;
    }
    /// Shows a view at once.
    pub fn settle_at(&mut self, view: &View) {
        let mut at = Pose::of(view);
        at.d *= self.stretch();
        self.stand_at(at);
    }
    /// Stands there at once.
    pub fn stand_at(&mut self, at: Pose) {
        (self.now, self.goal) = (at, at);
        self.focus = at.d;
        self.pick = None;
        self.flight = None;
    }
    /// Keeps the camera within reach of the city.
    fn bound(&mut self, reach: f64) {
        let g = &mut self.goal;
        g.el = clamp(g.el, 0.13, 1.45);
        g.d = clamp(g.d, 38.0, self.farthest.max(2300.0));
        let r = g.t[0].hypot(g.t[2] + 250.0);
        if r > reach {
            g.t[0] *= reach / r;
            g.t[2] = (g.t[2] + 250.0) * reach / r - 250.0;
        }
    }
    /// The spot in view stays above the ground.
    fn settle(&mut self, world: &World) {
        if world.cx.land.is_some() && self.flight.is_none() {
            let [x, _, z] = self.goal.t;
            self.goal.t[1] = world.cx.ground(x, z).max(0.0) + 10.0;
        }
    }
    /// Turns the city by these angles.
    pub fn orbit(&mut self, world: &World, az: f64, el: f64) {
        self.touch();
        self.goal.az += az;
        self.goal.el += el;
        self.bound(reach(world));
    }
    /// Moves the city by parts of the height of the picture, to the right and down.
    pub fn pan(&mut self, world: &World, right: f64, down: f64) {
        self.touch();
        let g = &mut self.goal;
        let k = g.d * 2.0 * self.shot.spread[1];
        let (s, c) = g.az.sin_cos();
        let (x, f) = (right * k, down * k / g.el.sin().max(0.3));
        g.t[0] -= x * c + f * s;
        g.t[2] -= f * c - x * s;
        self.pick = None;
        self.settle(world);
        self.bound(reach(world));
    }
    /// Nearer (f < 1) or further away; coming nearer also moves toward what the pointer is at, from 0 to 1 from the
    /// upper left.
    pub fn zoom(&mut self, world: &World, f: f64, at: [f64; 2]) {
        self.touch();
        let d = self.goal.d;
        self.goal.d *= f;
        self.bound(reach(world));
        let f = self.goal.d / d;
        if f >= 1.0 {
            return;
        }
        let Some(p) = self.hit(world, at) else { return };
        let g = &mut self.goal;
        let (dx, dz) = (p[0] - g.t[0], p[2] - g.t[2]);
        let k = (1.0 - f).min(0.3) * (d * 1.2 / dx.hypot(dz).max(1e-6)).min(1.0);
        g.t[0] += dx * k;
        g.t[2] += dz * k;
        self.pick = None;
        self.settle(world);
        self.bound(reach(world));
    }
    /// Flies to what is seen at a point of the picture.
    pub fn visit(&mut self, world: &World, at: [f64; 2]) {
        let Some(p) = self.hit(world, at) else { return };
        let g = self.goal;
        let d = (g.d * 0.45).max(75.0);
        let (mut az, mut el) = (g.az, g.el);
        if d < 200.0 {
            el = clamp(el, 0.34, 0.8);
            az = world.roofs.facing(&world.cx, p, az, el, d, Facing { leafy: 0.3, ..Facing::usual() });
        }
        let view = View { label: String::new(), target: p, az, el, dist: d, was: None };
        self.fly(&view, 1.6);
    }
    /// The spot in the city that is seen at a point of the picture, from 0 to 1 from the upper left.
    pub fn hit(&self, world: &World, at: [f64; 2]) -> Option<P3> {
        let Shot { stand, spread, .. } = self.shot;
        let far = stand.outside([(at[0] * 2.0 - 1.0) * spread[0], (1.0 - at[1] * 2.0) * spread[1], -1.0]);
        let v = normal(sub(far, stand.p));
        let step = clamp(self.now.d / 80.0, 1.0, 5.0);
        let lowest = if world.cx.land.is_some() { world.city.sea } else { 0.0 };
        let mut p = stand.p;
        for _ in 0..900 {
            p = add(p, v, step);
            if (p[1] < 420.0 && p[1] < world.roofs.roof_at(&world.cx, p[0], p[2])) || p[1] < lowest {
                return Some(p);
            }
            if p[1] > 900.0 && v[1] > 0.0 {
                break;
            }
        }
        None
    }

    fn steered(&mut self, world: &World, dt: f64) {
        let Steer { ahead, right, turn, back, up, fast } = self.steer;
        if [ahead, right, turn, back, up] == [0.0; 5] {
            return;
        }
        self.touch();
        self.pick = None;
        let g = &mut self.goal;
        let v = g.d * if fast { 1.2 } else { 0.55 } * dt;
        let (s, c) = g.az.sin_cos();
        g.t[0] += (right * c - ahead * s) * v;
        g.t[2] += (-right * s - ahead * c) * v;
        g.az += turn * dt * 0.9;
        g.d *= (back * dt * 1.2).exp();
        if up != 0.0 {
            // it keeps its place on the map, and goes on looking at the same spot
            let (away, high) = (g.d * g.el.cos(), g.d * g.el.sin() + up * v);
            g.el = clamp(high.atan2(away), 0.13, 1.45);
            g.d = high.hypot(away);
        }
        if ahead != 0.0 || right != 0.0 {
            self.settle(world);
        }
        self.bound(reach(world));
    }
    /// How closely the camera matches one of the offered views, from 0 to 1. Those keep their angle.
    fn framed(&self, views: &IndexMap<String, View>) -> f64 {
        let near = |v: &View| {
            (1.0 - smooth(1.0, 8.0, hyp(self.now.t, v.target)))
                * (1.0 - smooth(0.02, 0.16, (self.now.d / v.dist / self.stretch() - 1.0).abs()))
                * (1.0 - smooth(0.08, 0.45, wrap(self.now.az - v.az).abs()))
        };
        views.iter().filter(|(k, _)| *k != "street" && *k != "cross").map(|(_, v)| near(v)).fold(0.0, f64::max)
    }

    /// Lets `dt` seconds pass. `time` is the scene's clock, `sun` the direction of the sun, `day` 0 at night.
    pub fn step(&mut self, world: &World, views: &IndexMap<String, View>, dt: f64, time: f64, sun: P3, day: f64) {
        self.idle += dt;
        self.frames = self.frames.wrapping_add(1);
        let flying = self.flight.is_some();
        if let Some(f) = &mut self.flight {
            f.age += dt;
            let k = clamp(f.age / f.time, 0.0, 1.0);
            let e = k * k * k * (k * (k * 6.0 - 15.0) + 10.0);
            self.goal = f.from.toward(&f.to, e);
            self.goal.d += f.hop * (std::f64::consts::PI * e).sin();
            if k >= 1.0 {
                self.flight = None;
            }
        }
        self.steered(world, dt);
        if self.drifts && self.idle > 5.0 && self.flight.is_none() && !self.held && !self.still {
            let near = 0.12 + 0.88 * smooth(160.0, 600.0, self.goal.d);
            self.goal.az += dt * 0.012 * (time * 0.05).cos() * smooth(5.0, 9.0, self.idle) * near;
        }
        let at_once = self.at_once;
        let quick = |k: f64| if at_once { 1.0 } else { 1.0 - (-dt * k).exp() };
        self.now = self.now.toward(&self.goal, quick(if flying { 14.0 } else { 5.5 }));
        self.lens();

        let close = if self.now.d < 240.0 {
            (1.0 - smooth(110.0, 240.0, self.now.d)) * (1.0 - self.framed(views))
        } else {
            0.0
        };
        let Pose { t, mut az, mut el, d } = if close > 0.0 {
            self.low_pose(world, close, &quick)
        } else {
            self.low = Low::default();
            self.now
        };
        if self.lean != [0.0; 2] {
            az += self.lean[0];
            el = clamp(el + self.lean[1], 0.13, 1.5);
        }
        let (cx, roofs) = (&world.cx, &world.roofs);
        let ce = el.cos();
        let mut p = [t[0] + az.sin() * ce * d, t[1] + el.sin() * d, t[2] + az.cos() * ce * d];
        let above = world.heights.at(cx, p[0], p[2]) + 24.0;
        let street = (roofs.roof_at(cx, p[0], p[2]) + 3.0).max(roofs.crown_at(p[0], p[2]) + 1.5);
        p[1] = p[1].max(lerp(above, street, close));
        if close > 0.0 {
            let shaded = shaded(world, t, d, sun);
            self.low.shade += (shaded - self.low.shade) * quick(1.5);
        }

        let stand = Stand::looking(p, t);
        let sharp = stand.inside(self.pick.unwrap_or(t));
        self.focus += ((-sharp[2]).max(20.0) - self.focus) * quick(6.0);
        let s = &mut self.shot;
        s.stand = stand;
        s.clip = perspective(s.spread, s.near, FAR).mul(&stand.inward());
        s.focus = self.focus;
        s.band = clamp(sharp[1] / (-sharp[2] * s.spread[1]) * 0.5 + 0.5, 0.1, 0.9);
        s.close = close;
        s.lift = 1.0 + close * self.low.shade * 0.62 * day;
        (s.el, s.az) = (el, az);
    }
    /// Close up it looks at what is at street level or on a roof, and turns and rises until nothing stands in between.
    fn low_pose(&mut self, world: &World, close: f64, quick: &dyn Fn(f64) -> f64) -> Pose {
        let (cx, roofs, low) = (&world.cx, &world.roofs, &mut self.low);
        let Pose { t: [x, y, z], mut az, el, d } = self.now;
        let ground = roofs.roof_at(cx, x, z) + 1.5;
        let level = low.level.map_or(ground, |l| l + (ground - l) * quick(4.0));
        low.level = Some(level);
        let t = [x, lerp(y, level, close), z];
        if self.frames.is_multiple_of(9) || self.at_once {
            let how = Facing { top: 1.0, now: Some(az + low.turn_to), ..Facing::usual() };
            low.turn_to = roofs.facing(cx, t, az, el, d, how) - az;
        }
        low.turn += (low.turn_to - low.turn) * quick(2.5);
        az += low.turn * close;
        let need = roofs.sight(cx, t, az, el, d, false) - el;
        low.rise += (need * close - low.rise) * quick(if need > low.rise { 6.0 } else { 2.2 });
        Pose { t, az, el: (el + low.rise).min(1.5), d }
    }
}

/// How far from the middle of the city the camera may look.
fn reach(world: &World) -> f64 {
    world.cx.place.facts().reach.unwrap_or(1500.0)
}
/// Which share of nine spots round t lies in the shade of a building.
fn shaded(world: &World, t: P3, d: f64, sun: P3) -> f64 {
    let roof = |x: f64, z: f64| world.roofs.roof_at(&world.cx, x, z);
    let dark = |i: i32| {
        let (x, z) = (t[0] + f64::from(i % 3 - 1) * d * 0.2, t[2] + f64::from(i / 3 - 1) * d * 0.2);
        let y = roof(x, z) + 1.0;
        (1..26).map(f64::from).any(|k| {
            let l = k * 3.0 + k * k * 0.35;
            roof(x + sun[0] * l, z + sun[2] * l) > y + sun[1] * l
        })
    };
    (0..9).filter(|i| dark(*i)).count() as f64 / 9.0
}
