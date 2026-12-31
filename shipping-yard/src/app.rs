//! The living scene: time of day, weather, visitors, doors, and the person
//! walking through. Knows nothing about windows or browsers.
use crate::render::{FrameIn, HAZE, sky::sun_light};
use crate::scene::{Viewpoint, Yard, floor_at};
use crate::util::*;
use crate::world::*;
use controls::Moves;
use glam::{Affine3A, Quat, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::f32::consts::{PI, TAU};

const EYE: f32 = 1.62;
const BODY: f32 = 0.30;
const STEP: f32 = 0.46;
/// From the eyes to the top of the head.
const HEAD: f32 = 0.18;
/// How far a drag over the shorter side of the picture turns the head, in radians.
const TURN: f32 = 1.15;
/// As far as anyone may walk.
const EDGE: [Vec3; 2] = [vec3(-21.5, -99.0, -35.0), vec3(20.5, 99.0, 26.5)];

/// What the hands are doing this frame.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// Strafe and forward, each -1..1.
    pub mv: Vec2,
    /// Climb (+) or sink (-).
    pub rise: f32,
    pub run: bool,
}

/// Where somebody is, and how they look.
#[derive(Clone, Copy)]
pub struct Pose {
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    fov: f32,
}

#[derive(Clone)]
struct Flight {
    path: Vec<Vec3>,
    dist: Vec<f32>,
    from: Pose,
    to: Pose,
    t: f32,
    dur: f32,
}

#[derive(Clone)]
struct Bird {
    obj: usize,
    phase: f32,
    r: f32,
    y: f32,
    speed: f32,
    c: Vec2,
    pos: Vec3,
}

#[derive(Clone)]
struct Moth {
    obj: usize,
    home: Vec3,
    seed: f32,
    pos: Vec3,
}

#[derive(Clone)]
struct Falling {
    obj: usize,
    pos: Vec3,
    size: f32,
    seed: f32,
    /// Seconds left on the ground.
    rest: f32,
}

/// What a tap landed on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tap {
    Door,
    Leaves,
    Ground,
    Nothing,
}

#[derive(Clone)]
pub struct App {
    pub yard: Yard,
    pub input: Input,
    /// Local time shown by the slider, and where it is heading.
    pub hour: f32,
    pub hour_to: f32,
    /// Viewpoints bring their own hour until the visitor sets the time.
    pub own_time: bool,
    pub clock: bool,
    pub raining: bool,
    pub windy: f32,
    /// Fewer camera moves for people who asked their system for that.
    pub calm: bool,
    pub tour: bool,
    pub view: usize,
    pub zoom: f32,
    /// Width by height of the picture.
    pub aspect: f32,
    /// See no wider on an upright screen than on any other, as the wallpaper does.
    pub narrow: bool,
    /// How far the head is turned, to the right and up, by anything but the hands.
    pub aside: Vec2,
    /// Whatever moves by itself stands still.
    pub still: bool,
    /// What the last tap landed on. Whoever makes a sound of it sets it back.
    pub tapped: Tap,
    pub exposure: f32,
    /// Sky light in the shade, times physical.
    pub lift: f32,
    rain: f32,
    wet: f32,
    wind: f32,
    /// How far the wind has carried rain and pollen.
    blown: f32,
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    fov: f32,
    vel: Vec3,
    look_v: Vec2,
    air: bool,
    walk: f32,
    flight: Option<Flight>,
    walk_to: Option<(Vec3, f32)>,
    hold: f32,
    fade: f32,
    fade_to: Option<usize>,
    /// Seconds of life so far; starts over now and then to stay exact.
    t: f64,
    cut: bool,
    /// Feet or wings were in use in the last frame.
    busy: bool,
    /// The view was being turned in the last frame.
    turned: bool,
    touches: [Vec4; 4],
    next: usize,
    birds: Vec<Bird>,
    moths: Vec<Moth>,
    leaves: Vec<Falling>,
    rng: Rng,
}

/// Direction to a body on the sky. South-hemisphere tropics, so it crosses the
/// northern sky; the yard is turned so mornings come from ahead on the right.
fn on_sky(hour: f32, decl: f32) -> Vec3 {
    let (sd, cd) = decl.to_radians().sin_cos();
    let (sf, cf) = (-8f32).to_radians().sin_cos();
    let (sh, ch) = ((hour - 12.0) * 15f32.to_radians()).sin_cos();
    let v = vec3(-cd * sh, sf * sd + cf * cd * ch, -(cf * sd - sf * cd * ch));
    Quat::from_rotation_y(40f32.to_radians()) * v
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

impl App {
    pub fn new(mut yard: Yard) -> Self {
        let mut rng = Rng::new(4242);
        let w = &mut yard.world;
        w.fixed = w.insts.len();
        let mut birds = vec![];
        for i in 0..9 {
            let k = (i / 5) as f32;
            let obj = w.place(yard.bird_poses[0], &Affine3A::IDENTITY, [rng.f(), 0.0, 0.0, 1.0], [0.0; 4]);
            w.objs[obj].cast = false;
            birds.push(Bird {
                obj,
                phase: rng.r(0.0, 0.5) + k * 2.6,
                r: rng.r(17.0, 27.0) + k * 9.0,
                y: rng.r(17.0, 24.0) + k * 7.0,
                speed: rng.r(6.4, 7.6),
                c: vec2(-3.0 + k * 7.0, -17.0 + k * 8.0),
                pos: Vec3::ZERO,
            });
        }
        let mut moths = vec![];
        for h in [
            vec3(1.7, 1.5, 1.0),
            vec3(1.3, 2.4, 0.2),
            vec3(-5.4, 0.9, 7.9),
            vec3(-7.6, 1.0, 1.2),
            vec3(0.4, 1.1, -8.6),
            vec3(-1.6, 0.9, -11.8),
            vec3(1.2, 1.4, 14.6),
            vec3(-1.2, 1.2, 12.2),
            vec3(-4.6, 0.8, -23.6),
            vec3(4.6, 0.8, -25.0),
            vec3(-6.4, 1.1, -5.0),
            vec3(2.4, 1.0, -14.2),
        ] {
            let obj = w.place(
                yard.butterfly_poses[0],
                &Affine3A::IDENTITY,
                [rng.f(), 0.0, 0.0, 1.0],
                [rng.s(0.5), 0.0, 0.0, 0.0],
            );
            w.objs[obj].cast = false;
            moths.push(Moth { obj, home: h, seed: rng.f() * 100.0, pos: h });
        }
        let mut leaves = vec![];
        for _ in 0..22 {
            let size = rng.r(0.8, 1.5);
            let obj = w.place(
                yard.leaf_mesh,
                &Affine3A::from_scale(Vec3::splat(size)),
                [rng.f(), 0.0, 0.0, 1.0],
                [rng.s(0.3), 0.0, 0.0, 0.0],
            );
            leaves.push(Falling {
                obj,
                pos: vec3(0.0, -50.0, 0.0),
                size,
                seed: rng.f() * 100.0,
                rest: rng.r(0.0, 6.0),
            });
        }
        let v = yard.views[0];
        let mut app = Self {
            yard,
            input: Input::default(),
            hour: v.hour,
            hour_to: v.hour,
            own_time: true,
            clock: false,
            raining: false,
            windy: 0.55,
            calm: false,
            tour: false,
            view: 0,
            zoom: 1.0,
            aspect: 16.0 / 9.0,
            narrow: false,
            aside: Vec2::ZERO,
            still: false,
            tapped: Tap::Nothing,
            exposure: 0.0,
            lift: 1.0,
            rain: 0.0,
            wet: 0.0,
            wind: 0.55,
            blown: 0.0,
            pos: v.pos,
            yaw: v.yaw,
            pitch: v.pitch,
            fov: v.fov,
            vel: Vec3::ZERO,
            look_v: Vec2::ZERO,
            air: false,
            walk: 0.0,
            flight: None,
            walk_to: None,
            hold: 0.0,
            fade: 1.0,
            fade_to: None,
            t: 0.0,
            cut: true,
            busy: false,
            turned: false,
            touches: [vec4(0.0, 0.0, 0.0, -1.0); 4],
            next: 0,
            birds,
            moths,
            leaves,
            rng,
        };
        // viewpoints on foot are where a walker comes to rest, or arriving ends in a jolt
        for i in 0..app.yard.views.len() {
            let p = app.yard.views[i].pos;
            if !app.aloft(p) {
                let p = app.collide(p);
                app.yard.views[i].pos = p.with_y(app.ground(p) + EYE);
            }
        }
        app.pos = app.yard.views[0].pos;
        app
    }

    // ---------------------------------------------------------------- hands

    /// Does what the hands ask for: on a page, on a phone and on a Mac. Comes before `update`.
    pub fn obey(&mut self, m: &Moves) {
        self.still = m.pause != 0;
        self.input = Input { mv: Vec2::from(m.walk), rise: m.rise, run: m.run != 0 };
        // a key that turned the view before a flight or the tour began is no wish to end it
        let turns = m.look != [0.0; 2];
        if turns && (m.held > 0 || !self.turned || !(self.tour || self.moving())) {
            self.look(m.look[0] * TURN, m.look[1] * TURN);
            self.turned = true;
        }
        self.turned &= turns;
        if m.flick != [0.0; 2] {
            self.release(m.flick[0] * TURN, m.flick[1] * TURN);
        }
        if m.zoom != 1.0 {
            self.zoom_by(m.zoom.recip());
        }
        let [x, y, times] = m.tap;
        if times > 0.0 {
            self.tapped = self.tap(vec2(x * 2.0 - 1.0, 1.0 - y * 2.0), times > 1.0);
        }
    }
    /// Turn the head by an angle in radians, by less when zoomed in, so that the
    /// picture keeps pace with the hand.
    pub fn look(&mut self, yaw: f32, pitch: f32) {
        self.wake();
        self.yaw = wrap(self.yaw + yaw * self.zoom);
        self.pitch = (self.pitch + pitch * self.zoom).clamp(-1.35, 1.35);
    }
    /// Let go after a drag, at this many radians a second; the view glides to rest.
    pub fn release(&mut self, yaw_rate: f32, pitch_rate: f32) {
        let v = (vec2(yaw_rate, pitch_rate) * self.zoom).clamp_length_max(2.5);
        self.look_v = if self.calm { Vec2::ZERO } else { v };
    }
    pub fn zoom_by(&mut self, k: f32) {
        self.wake();
        self.zoom = (self.zoom * k).clamp(0.45, 1.25);
    }
    /// Any deliberate input takes the camera back from the tour.
    pub fn wake(&mut self) {
        self.set_tour(false);
        self.look_v = Vec2::ZERO;
        if self.flight.take().is_some() {
            self.air = true;
        }
    }
    pub fn moving(&self) -> bool {
        self.flight.is_some() || self.fade_to.is_some()
    }
    pub fn in_air(&self) -> bool {
        self.air
    }
    /// A viewpoint, as it suits the shape of the screen.
    fn spot(&self, i: usize) -> Viewpoint {
        let v = self.yard.views[i % self.yard.views.len()];
        if self.aspect <= 1.0 && !self.narrow { Viewpoint { yaw: v.yaw + v.turn, ..v } } else { v }
    }
    /// Upright angle of view. On an upright screen it is wider, or the picture would be a slit.
    fn lens(&self) -> f32 {
        let k = if self.narrow { 1.0 } else { self.aspect.recip().clamp(1.0, 2.2).powf(0.35) };
        2.0 * ((self.fov * self.zoom * 0.5).tan() * k).atan()
    }
    pub fn place(&mut self, i: usize) {
        let v = self.spot(i);
        self.view = i;
        if self.own_time {
            self.hour_to = v.hour;
        }
        self.put_at(&v);
    }
    fn put_at(&mut self, v: &Viewpoint) {
        self.pos = v.pos;
        self.yaw = v.yaw;
        self.pitch = v.pitch;
        self.fov = v.fov;
        self.zoom = 1.0;
        self.vel = Vec3::ZERO;
        self.look_v = Vec2::ZERO;
        self.flight = None;
        self.walk_to = None;
        self.air = self.aloft(v.pos);
        self.cut = true;
    }
    pub fn pose(&mut self, pos: Vec3, yaw: f32, pitch: f32, fov: f32) {
        self.put_at(&Viewpoint { pos, yaw, pitch, fov, ..Default::default() });
        self.air = true;
    }
    /// Take up a remembered spot.
    pub fn stand(&mut self, pos: Vec3, yaw: f32, pitch: f32) {
        self.put_at(&Viewpoint { pos, yaw, pitch, fov: 62f32.to_radians(), ..Default::default() });
    }
    pub fn camera(&self) -> (Vec3, f32, f32) {
        (self.pos, self.yaw, self.pitch)
    }
    /// The viewpoint last chosen and where the visitor is, or is flying to: what another yard needs to `go_on` from here.
    pub fn leave(self) -> (usize, Pose) {
        let here = Pose { pos: self.pos, yaw: self.yaw, pitch: self.pitch, fov: self.fov };
        (self.view, self.flight.map_or(here, |f| f.to))
    }
    pub fn go_on(&mut self, (view, Pose { pos, yaw, pitch, fov }): (usize, Pose)) {
        self.view = view;
        self.put_at(&Viewpoint { pos, yaw, pitch, fov, ..Default::default() });
    }

    /// Fly to a viewpoint, over the rooftops when something is in the way.
    pub fn go(&mut self, i: usize) {
        let i = i % self.yard.views.len();
        self.view = i;
        self.walk_to = None;
        self.look_v = Vec2::ZERO;
        self.hold = 0.0;
        if self.calm {
            self.fade_to = Some(i);
            return;
        }
        let v = self.spot(i);
        if self.own_time {
            self.hour_to = v.hour;
        }
        let (a, b) = (self.pos, v.pos);
        let mut path = vec![a];
        if let Some(g) = self.exit(a) {
            path.push(g);
        }
        let out = *path.last().unwrap();
        let gate = self.exit(b);
        let into = gate.unwrap_or(b);
        let span = vec2(into.x - out.x, into.z - out.z).length();
        let mut top = out.y.max(into.y);
        for k in 0..=24 {
            let p = out.lerp(into, k as f32 / 24.0);
            for s in &self.yard.world.blinds {
                let l = s.local(vec3(p.x, s.c.y, p.z)).abs();
                if l.x < s.h.x + 0.9 && l.z < s.h.z + 0.9 && p.y - 0.7 < s.c.y + s.h.y {
                    top = top.max(s.c.y + s.h.y + 1.6);
                }
            }
        }
        let way = |k: f32| {
            let mut path = path.clone();
            if span > 3.0 {
                for f in [k, 0.5, 1.0 - k] {
                    let mut p = out.lerp(into, f);
                    p.y = p.y.max(if f == 0.5 { top } else { lerp(p.y, top, 0.86) });
                    path.push(p);
                }
            }
            path.extend(gate);
            path.push(b);
            spline(&path, 14)
        };
        // the gentlest climb that clears the boxes close by, or the one that cuts them least
        let own = (path.len() - 1) * 14; // the way out of the box one stands in does not count
        let cut = |w: &Vec<Vec3>| self.cut_by(&w[own..]);
        let curve = [0.22, 0.1, 0.0].map(way).into_iter().min_by(|a, b| cut(a).total_cmp(&cut(b))).unwrap();
        let mut dist = vec![0.0f32];
        for w in curve.windows(2) {
            dist.push(dist.last().unwrap() + (w[1] - w[0]).length());
        }
        let len = *dist.last().unwrap();
        self.flight = Some(Flight {
            path: curve,
            dist,
            from: Pose { pos: a, yaw: self.yaw, pitch: self.pitch, fov: self.fov },
            to: Pose { pos: b, yaw: v.yaw, pitch: v.pitch, fov: v.fov },
            t: 0.0,
            dur: (1.6 + len.sqrt() * 0.95).clamp(1.8, 8.5),
        });
    }

    /// How deep a path goes into closed boxes.
    fn cut_by(&self, path: &[Vec3]) -> f32 {
        let deep = |p: &Vec3| {
            self.yard.world.blinds.iter().map(|b| (b.h - b.local(*p).abs()).min_element()).fold(0.0, f32::max)
        };
        path.iter().map(deep).fold(0.0, f32::max)
    }

    /// If a point is under a container roof, a spot just outside its doors.
    fn exit(&self, p: Vec3) -> Option<Vec3> {
        let b = self.yard.rooms.iter().find(|b| b.holds(p, 0.0))?;
        Some(b.world(vec3(b.h.x + 1.7, 0.0, 0.0)) + Vec3::Y * (p.y - b.c.y + 0.25))
    }

    /// Ray through a point of the picture, x and y in -1..1 with +y up.
    fn ray(&self, ndc: Vec2) -> Vec3 {
        let ty = (self.lens() * 0.5).tan();
        let (f, r, u) = basis(self.yaw + self.sway() + self.aside.x, self.pitch + self.aside.y);
        (f + r * (ndc.x * ty * self.aspect) + u * (ndc.y * ty)).normalize()
    }

    /// Touch whatever is under a point of the picture.
    pub fn tap(&mut self, ndc: Vec2, twice: bool) -> Tap {
        let d = self.ray(ndc);
        let o = self.pos;
        let mut best = 60.0f32;
        for s in &self.yard.world.solids {
            if let Some(t) = s.ray(o, d)
                && t > 0.05
            {
                best = best.min(t);
            }
        }
        // ground, by marching the height grid
        let mut ground = None;
        if d.y < 0.02 {
            let mut t = 0.4;
            while t < best {
                let p = o + d * t;
                if p.y < self.yard.heights.at(p.x, p.z).max(WATER_Y) {
                    ground = Some(t);
                    best = t;
                    break;
                }
                t += 0.06 + t * 0.012;
            }
        }
        // doors
        let mut door = None;
        for (k, q) in self.yard.doors.iter().enumerate() {
            if (q.slab.c - o).length() > 16.0 {
                continue;
            }
            if let Some(t) = q.slab.ray(o, d)
                && t < best + 0.12
            {
                best = t;
                door = Some(k);
            }
        }
        // plants in front of it
        let mut leaf: Option<(f32, Vec3)> = None;
        for ob in &self.yard.world.objs {
            let def = &self.yard.world.bank.defs[ob.mesh as usize];
            if def.kind != Kind::Leaf || ob.r < 0.12 || ob.r > 3.2 {
                continue;
            }
            let t = (ob.c - o).dot(d);
            if t < 0.3 || t > best {
                continue;
            }
            let miss = (o + d * t - ob.c).length();
            if miss < ob.r * 0.62 && leaf.is_none_or(|(b, _)| t < b) {
                leaf = Some((t, o + d * t));
            }
        }
        let hit = |s: &mut Self, p: Vec3| {
            s.touches[s.next] = p.extend(0.0);
            s.next = (s.next + 1) % 4;
        };
        if let Some(k) = door
            && leaf.is_none_or(|(t, _)| t > best - 1.2)
        {
            if twice {
                return Tap::Nothing; // the first of the two has set it moving
            }
            let q = &mut self.yard.doors[k];
            q.target = if q.target > 0.5 { 0.0 } else { 2.05 + 0.5 * hash01(k as i32, 7, 3) };
            hit(self, o + d * best);
            return Tap::Door;
        }
        if let Some((_, p)) = leaf
            && !twice
        {
            hit(self, p);
            return Tap::Leaves;
        }
        if let Some(t) = ground {
            let p = o + d * t;
            hit(self, p);
            if twice && self.flight.is_none() {
                self.set_tour(false);
                self.walk_to = Some((p, 0.0));
            }
            return Tap::Ground;
        }
        if best < 60.0 {
            hit(self, o + d * best);
        }
        Tap::Nothing
    }

    // ---------------------------------------------------------------- feet

    fn ground(&self, eye: Vec3) -> f32 {
        floor_at(&self.yard.world.solids, &self.yard.heights, eye - Vec3::Y * EYE, STEP)
    }
    /// Too high above the floor to be standing on it.
    fn aloft(&self, eye: Vec3) -> bool {
        eye.y - self.ground(eye) > EYE + 0.35
    }
    /// How high the eyes can rise from here: to the roof overhead, or as far as is fun.
    /// Under a mere edge the head may touch it, so that `collide` slides the body out.
    fn ceiling(&self, eye: Vec3) -> f32 {
        let over = |b: &Obb| {
            let (l, low) = (b.local(eye).abs(), b.c.y - b.h.y);
            let out = vec2(l.x - b.h.x, l.z - b.h.z);
            let under = low > eye.y && out.max(Vec2::ZERO).length() < BODY - 0.001;
            under.then(|| low - HEAD + if out.max_element() < -0.35 { -0.02 } else { 0.02 })
        };
        self.yard.world.solids.iter().filter_map(over).fold(18.5, f32::min)
    }

    /// Push a standing body out of walls.
    fn collide(&self, mut p: Vec3) -> Vec3 {
        let feet = p.y - EYE;
        // no further out than the edge, or than where a flight was broken off
        let (lo, hi) = (EDGE[0].min(self.pos), EDGE[1].max(self.pos));
        for _ in 0..3 {
            p = p.clamp(lo, hi);
            let mut hit = false;
            for b in self.yard.world.solids.iter().chain(self.yard.doors.iter().map(|d| &d.slab)) {
                let (lo, hi) = (b.c.y - b.h.y, b.c.y + b.h.y);
                if hi <= feet + STEP || lo >= p.y + HEAD {
                    continue;
                }
                let l = b.local(p);
                let q = vec2(l.x.clamp(-b.h.x, b.h.x), l.z.clamp(-b.h.z, b.h.z));
                let d = vec2(l.x, l.z) - q;
                let len = d.length();
                if len >= BODY {
                    continue;
                }
                hit = true;
                let out = if len > 1e-4 {
                    d / len * (BODY - len)
                } else {
                    // inside: leave through the nearest face
                    let (ex, ez) = (b.h.x - l.x.abs(), b.h.z - l.z.abs());
                    if ex < ez { vec2(l.x.signum() * (ex + BODY), 0.0) } else { vec2(0.0, l.z.signum() * (ez + BODY)) }
                };
                // gently from under an edge overhead
                let out = if lo > p.y { out.clamp_length_max(0.02) } else { out };
                p += b.ax[0] * out.x + b.ax[2] * out.y;
            }
            if !hit {
                break;
            }
        }
        p
    }
    /// Whether a step leads into or out of a box anywhere but at the end with its doors.
    fn squeezed(&self, p: Vec3, q: Vec3) -> bool {
        self.yard.rooms.iter().any(|b| {
            let (was, is) = (b.holds(p, 0.0), b.holds(q, 0.0));
            was != is && b.local(if is { p } else { q }).x < b.h.x
        })
    }

    fn steer(&mut self, dt: f32) {
        if self.look_v != Vec2::ZERO {
            // glide on after a flick
            self.yaw = wrap(self.yaw + self.look_v.x * dt);
            self.pitch = (self.pitch + self.look_v.y * dt).clamp(-1.35, 1.35);
            self.look_v *= (-dt * 5.0).exp();
            if self.look_v.length() < 0.004 {
                self.look_v = Vec2::ZERO;
            }
        }
        let mut mv = self.input.mv;
        let mut speed = if self.input.run { 5.2 } else { 2.3 };
        if mv.length_squared() > 0.001 || self.input.rise != 0.0 {
            self.set_tour(false);
            self.walk_to = None;
        }
        if mv.length() > 1.0 {
            mv = mv.normalize();
        }
        let (sy, cy) = self.yaw.sin_cos();
        let fwd = vec3(sy, 0.0, -cy);
        let right = vec3(cy, 0.0, sy);
        let mut want = fwd * mv.y + right * mv.x;
        if let Some((p, age)) = &mut self.walk_to {
            let d = vec3(p.x - self.pos.x, 0.0, p.z - self.pos.z);
            *age += dt;
            if d.length() < 0.35 || *age > 12.0 {
                self.walk_to = None;
            } else {
                want = d.normalize() * (d.length() / 0.9).min(1.0);
                speed = 2.9;
            }
        }
        if self.air {
            speed *= 1.7;
        }
        let k = 1.0 - (-dt * 9.0).exp();
        let goal = want * speed;
        self.vel.x += (goal.x - self.vel.x) * k;
        self.vel.z += (goal.z - self.vel.z) * k;
        if self.input.rise > 0.0 && !self.air {
            self.air = true;
        }
        // in short paces, so that a slow frame does not carry anyone through a wall
        let mut p = self.pos;
        let home = p.clamp(EDGE[0], EDGE[1]) - p;
        let way = vec3(self.vel.x, 0.0, self.vel.z) * dt + home * (1.0 - (-dt * 4.0).exp());
        let paces = (way.length() / 0.25).ceil().max(1.0);
        // out of a box a flight was broken off in or just over, it is a slide, not a jump
        let most = (way.length() + 4.0 * dt) / paces;
        for _ in 0..paces as usize {
            let q = p + (self.collide(p + way / paces) - p).clamp_length_max(most);
            if self.squeezed(p, q) {
                break;
            }
            p = q;
        }
        let floor = self.ground(p) + EYE;
        let bend = 1.0 - (-dt * 14.0).exp(); // knees
        if self.air {
            self.vel.y += (self.input.rise * 3.2 - self.vel.y) * k;
            p.y = (p.y + self.vel.y * dt).min(self.ceiling(p));
            if p.y <= floor + 0.02 {
                p.y += (floor - p.y).max(0.0) * bend;
                if self.input.rise <= 0.0 {
                    self.air = false;
                    self.vel.y = 0.0;
                }
            }
        } else if p.y > floor + 0.02 {
            // step down or drop
            self.vel.y = (self.vel.y - 9.0 * dt).max(-9.0);
            let drop = p.y - floor;
            p.y = if drop < 0.5 { floor + drop * (-dt * 12.0).exp() } else { (p.y + self.vel.y * dt).max(floor) };
        } else {
            self.vel.y = 0.0;
            p.y += (floor - p.y) * bend;
        }
        let moved = vec2(p.x - self.pos.x, p.z - self.pos.z).length();
        if !self.air {
            self.walk += moved;
        }
        self.pos = p;
    }

    fn fly(&mut self, dt: f32) {
        let Some(f) = &mut self.flight else { return };
        f.t += dt / f.dur;
        let t = f.t.min(1.0);
        let e = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let s = e * f.dist.last().unwrap();
        let k = f.dist.partition_point(|d| *d < s).clamp(1, f.path.len() - 1);
        let u = (s - f.dist[k - 1]) / (f.dist[k] - f.dist[k - 1]).max(1e-5);
        self.pos = f.path[k - 1].lerp(f.path[k], u);
        let turn = smoothstep(0.02, 0.92, t);
        self.yaw = wrap(f.from.yaw + wrap(f.to.yaw - f.from.yaw) * turn);
        // look slightly down while high above the start and end points
        let lift = (self.pos.y - f.from.pos.y.max(f.to.pos.y)).max(0.0);
        self.pitch = lerp(f.from.pitch, f.to.pitch, turn) - (lift * 0.07).min(0.42) * (PI * t).sin();
        self.fov = lerp(f.from.fov, f.to.fov, turn);
        self.zoom += (1.0 - self.zoom) * (1.0 - (-dt * 3.0).exp());
        self.vel = Vec3::ZERO;
        if f.t >= 1.0 {
            let to = f.to.pos;
            self.flight = None;
            self.hold = 0.0;
            self.air = self.aloft(to);
        }
    }

    // ---------------------------------------------------------------- yard life

    /// `own`: how much time passes for what moves by itself. Doors are pushed by the visitor.
    fn animate(&mut self, dt: f32, own: f32) {
        let t = self.t as f32;
        let w = &mut self.yard.world;
        w.moved.clear();
        for (k, d) in self.yard.doors.iter_mut().enumerate() {
            let (e, was) = (d.target - d.open, d.open);
            let inst = w.objs[d.obj].inst;
            let turn = &mut w.insts[inst as usize].c[3];
            if e.abs() < 1e-3 && d.speed.abs() < 1e-3 {
                // at rest: say so once
                if std::mem::take(turn) != 0.0 {
                    w.moved.push(inst);
                }
                continue;
            }
            d.speed += (e * 9.0 - d.speed * 5.2) * dt;
            let f = d.swing((d.open + d.speed * dt).max(0.0));
            *turn = d.sign * (was - d.open);
            if d.open > 0.2 {
                w.unseal(k / 2);
            }
            w.move_to(d.obj, &f);
            w.moved.push(inst);
        }
        // gulls and egrets circling over the yard
        let day = 1.0 - smoothstep(-0.05, 0.12, -on_sky(self.hour, 23.4).y);
        for b in &mut self.birds {
            let a = t * b.speed / b.r + b.phase;
            let r = b.r * (1.0 + 0.16 * (t * 0.11 + b.phase * 3.0).sin());
            let p = vec3(b.c.x + a.sin() * r, b.y + 1.8 * (t * 0.23 + b.phase * 5.0).sin(), b.c.y - a.cos() * r);
            let v = p - b.pos;
            let beat = t * 2.3 + b.phase * 4.0;
            let gliding = (t * 0.21 + b.phase * 7.0).sin() > 0.15;
            let pose = if gliding { 1 } else { ((beat.fract() * 8.0) as usize) % 8 };
            let o = &mut w.objs[b.obj];
            o.mesh = self.yard.bird_poses[pose];
            o.show = day > 0.3 && self.rain < 0.6;
            let head = v.normalize_or(Vec3::Z);
            let yaw = head.x.atan2(head.z);
            let q = Quat::from_rotation_y(yaw)
                * Quat::from_rotation_x(-head.y.clamp(-0.5, 0.5))
                * Quat::from_rotation_z(-0.34);
            w.move_to(b.obj, &Affine3A::from_rotation_translation(q, p));
            let i = w.objs[b.obj].inst as usize;
            w.insts[i].c = if v.length() < 2.0 { v.extend(0.0).to_array() } else { [0.0; 4] };
            b.pos = p;
        }
        for m in &mut self.moths {
            let s = m.seed;
            let u = t * 0.42 + s;
            let p = m.home
                + vec3(
                    (u * 1.7).sin() * 0.9 + (u * 4.3 + 1.0).sin() * 0.28,
                    (u * 2.9).sin() * 0.30 + (t * 9.0 + s).sin() * 0.035,
                    (u * 1.3 + 2.0).sin() * 0.9 + (u * 5.1).cos() * 0.24,
                );
            let v = p - m.pos;
            let pose = ((t * 9.5 + s * 3.0).fract() * 8.0) as usize % 8;
            w.objs[m.obj].mesh = self.yard.butterfly_poses[pose];
            w.objs[m.obj].show = day > 0.4 && self.rain < 0.35;
            let yaw = if v.length() > 1e-5 { v.x.atan2(v.z) } else { 0.0 };
            w.move_to(
                m.obj,
                &Affine3A::from_scale_rotation_translation(Vec3::splat(1.25), Quat::from_rotation_y(yaw), p),
            );
            let i = w.objs[m.obj].inst as usize;
            w.insts[i].c = if v.length() < 0.5 { v.extend(0.0).to_array() } else { [0.0; 4] };
            m.pos = p;
        }
        // leaves let go somewhere above and tumble down
        let wind = vec3(0.8, 0.0, 0.6) * self.wind;
        for l in &mut self.leaves {
            let i = w.objs[l.obj].inst as usize;
            let floor = floor_at(&w.solids, &self.yard.heights, l.pos, 0.0).max(WATER_Y) + 0.012;
            if l.pos.y <= floor + 0.001 {
                w.insts[i].c = [0.0; 4];
                l.rest -= own;
                if l.rest < 0.0 {
                    let a = self.rng.f() * TAU;
                    let r = self.rng.r(1.5, 8.0);
                    l.pos = vec3(self.pos.x + a.sin() * r, self.rng.r(4.5, 8.5), self.pos.z - a.cos() * r);
                    l.rest = self.rng.r(3.0, 14.0);
                }
                continue;
            }
            let old = l.pos;
            let k = t * 2.1 + l.seed;
            l.pos +=
                (vec3(k.sin() * 0.55, -0.62 - 0.22 * (k * 2.0).cos(), (k * 0.8 + 1.0).cos() * 0.45) + wind * 0.7) * own;
            l.pos.y = l.pos.y.max(floor);
            let still = smoothstep(floor, floor + 0.25, l.pos.y);
            let q = Quat::from_rotation_y(k * 0.6)
                * Quat::from_rotation_z(k.sin() * 0.9 * still)
                * Quat::from_rotation_x((k * 1.3).cos() * 0.7 * still);
            w.move_to(l.obj, &Affine3A::from_scale_rotation_translation(Vec3::splat(l.size), q, l.pos));
            w.insts[i].c = (l.pos - old).extend(0.0).to_array();
        }
    }

    // ---------------------------------------------------------------- time

    /// Jump the sky and weather straight to their targets.
    pub fn settle(&mut self) {
        self.hour = self.hour_to;
        self.rain = self.raining as u32 as f32;
        self.wet = self.rain;
        self.wind = self.windy + 0.35 * self.rain;
        self.fade = 0.0;
        self.cut = true;
    }

    pub fn set_tour(&mut self, on: bool) {
        let was = self.sway();
        self.tour = on;
        self.hold = if on { 7.0 } else { 0.0 };
        self.yaw = wrap(self.yaw + was - self.sway()); // no jerk either way
    }
    /// Slow drift of the gaze while the tour rests at a viewpoint.
    fn sway(&self) -> f32 {
        if !self.tour || self.calm || self.flight.is_some() {
            return 0.0;
        }
        0.055 * (self.hold * 0.35).sin() * smoothstep(0.0, 2.5, self.hold) * smoothstep(9.0, 7.5, self.hold)
    }
    /// Wind, rain, night, and how sheltered the visitor stands.
    pub fn air_state(&self) -> [f32; 4] {
        let under = self.exit(self.pos).is_some();
        [self.wind, self.rain, 1.0 - smoothstep(-0.16, 0.02, on_sky(self.hour, 23.4).y), under as u32 as f32]
    }

    /// Advance by `dt` seconds and describe the next picture.
    pub fn update(&mut self, dt: f32) -> FrameIn {
        let dt = dt.clamp(0.0, 0.1);
        let own = if self.still { 0.0 } else { dt };
        self.t += own as f64;
        if self.t > 14400.0 {
            (self.t, self.blown) = (self.t - 14400.0, 0.0);
        }
        if self.clock {
            self.hour_to = (self.hour_to + own * 0.05).rem_euclid(24.0);
        }
        let d = (self.hour_to - self.hour + 12.0).rem_euclid(24.0) - 12.0;
        self.hour = (self.hour + d * (1.0 - (-dt * 4.5).exp())).rem_euclid(24.0);
        let ease =
            |a: f32, b: f32, up: f32, down: f32| a + (b - a) * (1.0 - (-dt * if b > a { up } else { down }).exp());
        self.rain = ease(self.rain, self.raining as u32 as f32, 0.55, 0.40);
        self.wet = ease(self.wet, if self.rain > 0.3 { 1.0 } else { 0.0 }, 0.35, 0.022);
        self.wind = ease(self.wind, self.windy + 0.35 * self.rain, 1.0, 1.0);
        self.blown += self.gusting() * own;

        if let Some(i) = self.fade_to {
            self.fade += dt * 4.0;
            if self.fade >= 1.0 {
                self.fade = 1.0;
                self.fade_to = None;
                self.place(i);
            }
        } else {
            self.fade = (self.fade - dt * 0.9).max(0.0);
        }
        // a key pressed during a flight ends it; one still held from before does not
        let busy = self.input.mv.length_squared() > 0.001 || self.input.rise != 0.0;
        if busy && !self.busy && self.flight.is_some() {
            self.wake();
        }
        self.busy = busy;
        if self.flight.is_some() {
            self.fly(if self.tour { own } else { dt });
        } else {
            if self.tour {
                self.hold += own;
                if self.hold > 9.0 {
                    self.go(self.view + 1);
                }
            }
            self.steer(dt);
        }
        self.animate(dt, own);
        for q in &mut self.touches {
            if q.w >= 0.0 {
                q.w += dt;
                if q.w > 4.0 {
                    q.w = -1.0;
                }
            }
        }
        self.frame(dt)
    }

    fn frame(&mut self, dt: f32) -> FrameIn {
        let sun = on_sky(self.hour, 23.4);
        let moon = on_sky(self.hour + 12.6, -12.0);
        let wetsky = self.rain;
        let up = sun.y;
        let night = 1.0 - smoothstep(-0.22, -0.03, up);
        let sun_col =
            sun_light(sun, HAZE) * lerp(1.0, 0.035, smoothstep(0.0, 0.8, wetsky)) * smoothstep(-0.01, 0.05, up);
        let moon_col = vec3(0.62, 0.78, 1.10)
            * 0.24
            * smoothstep(-0.13, -0.21, up)
            * smoothstep(0.02, 0.25, moon.y)
            * lerp(1.0, 0.12, wetsky);
        // between sunset and moonlight the western sky itself is the key light
        let glow = vec3(sun.x, 0.0, sun.z).normalize_or(Vec3::X) * 0.95 + Vec3::Y * 0.31;
        let dusk = smoothstep(0.02, -0.04, up) * smoothstep(-0.20, -0.09, up);
        let glow_col = vec3(1.0, 0.44, 0.34)
            * 0.30
            * smoothstep(-0.012, -0.04, up)
            * smoothstep(-0.13, -0.07, up)
            * lerp(1.0, 0.1, wetsky);
        let by_moon = up < -0.13;
        let by_glow = !by_moon && up < -0.012;
        let (key, key_col) = if by_moon {
            (moon, moon_col)
        } else if by_glow {
            (glow, glow_col)
        } else {
            (sun, sun_col)
        };
        let key = if key.y < 0.03 { vec3(key.x, 0.03, key.z).normalize() } else { key };
        let low = (1.0 - smoothstep(0.06, 0.62, up)) * (1.0 - night);
        let dawn = low * (1.0 - smoothstep(8.8, 11.0, self.hour));
        let lamps = (1.0 - smoothstep(-0.06, 0.13, up)).max(0.5 * smoothstep(0.3, 0.9, wetsky));

        // a resting eye still breathes
        let (mut yaw, mut pitch, mut pos) = (self.yaw, self.pitch, self.pos);
        if !self.calm {
            let t = self.t as f32;
            let k = if self.flight.is_some() { 0.3 } else { 1.0 };
            yaw += (0.0040 * (t * 0.23).sin() + 0.0016 * (t * 0.61).sin()) * k;
            pitch += (0.0026 * (t * 0.31 + 1.0).sin() + 0.0010 * (t * 0.73).sin()) * k;
            yaw += self.sway();
            let stride = smoothstep(0.2, 1.6, vec2(self.vel.x, self.vel.z).length()) * !self.air as u32 as f32;
            pos.y += 0.020 * (self.walk * TAU / 1.45).sin() * stride;
            let side = 0.012 * (self.walk * PI / 1.45).sin() * stride;
            pos.x += self.yaw.cos() * side;
            pos.z += self.yaw.sin() * side;
        }
        yaw += self.aside.x;
        pitch += self.aside.y;
        // open containers near by: rain stays out, and light comes in through their doors only
        let far = |b: &Obb| (b.local(pos).abs() - b.h).max(Vec3::ZERO).length();
        let mut near: Vec<_> = self.yard.world.open.iter().map(|b| (far(b), b)).filter(|n| n.0 < 16.0).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        // there is room for four: where a fifth would take a place, the fourth has faded out
        let end = near.get(4).map_or(16.0, |n| n.0);
        let mut open = [Vec4::ZERO; 8];
        for ((d, b), o) in near.iter().zip(open.chunks_exact_mut(2)) {
            o[0] = vec4(b.c.x, b.c.z, b.ax[0].x, b.ax[0].z);
            o[1] = vec4(b.h.x, b.h.z, b.c.y + b.h.y, 1.0 - smoothstep(end * 0.625, end, *d));
        }
        let cut = std::mem::take(&mut self.cut);
        FrameIn {
            pos,
            yaw,
            pitch,
            fov: self.lens(),
            t: self.t as f32,
            dt: dt.max(1e-4),
            sun,
            key,
            key_col,
            disc: if by_moon {
                1.0
            } else if by_glow {
                0.5
            } else {
                0.0
            },
            penumbra: if by_moon {
                0.014
            } else if by_glow {
                0.11
            } else {
                0.017 + 0.05 * wetsky
            },
            cover: lerp(0.46, 1.0, wetsky),
            wind: vec4(0.80, 0.60, self.gusting(), self.blown),
            fog: vec4(
                0.0080
                    + 0.0150 * dawn
                    + 0.0070 * low * (1.0 - dusk)
                    + 0.004 * night * (1.0 - dusk)
                    + 0.008 * wetsky * (1.0 - 1.25 * night),
                lerp(0.20, 0.11, dawn),
                0.0,
                lerp(0.74, 0.62, night),
            ),
            wet: self.wet,
            rain: self.rain,
            night,
            lamps,
            lamp_col: vec3(3.4, 1.95, 0.78),
            ambient: self.lift * lerp(1.24, 1.0, night),
            exposure: self.exposure + 0.10 * low * (1.0 - dusk)
                - 0.35 * night
                - 0.42 * dusk
                - 0.10 * wetsky * (1.0 - 2.2 * night),
            player: (pos - Vec3::Y * EYE).extend(0.62),
            touches: self.touches,
            open,
            grade: [
                0.05 + 0.025 * low + 0.03 * night,
                0.34,
                0.020,
                0.55,
                1.18 - 0.08 * wetsky - 0.10 * night + 0.10 * dusk,
                1.17,
                1.0 - 0.7 * wetsky - 0.4 * night,
                self.fade,
            ],
            cut,
        }
    }

    /// Wind strength of the moment.
    fn gusting(&self) -> f32 {
        self.wind * (1.0 + 0.18 * (self.t as f32 * 0.13).sin())
    }
}

/// Centripetal curve through points, `n` samples per leg.
fn spline(p: &[Vec3], n: usize) -> Vec<Vec3> {
    let mut out = vec![p[0]];
    let at = |i: isize| -> Vec3 {
        if i < 0 {
            p[0] * 2.0 - p[1]
        } else if i as usize >= p.len() {
            p[p.len() - 1] * 2.0 - p[p.len() - 2]
        } else {
            p[i as usize]
        }
    };
    for i in 0..p.len() as isize - 1 {
        let q = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        let mut k = [0.0f32; 4];
        for j in 1..4 {
            k[j] = k[j - 1] + (q[j] - q[j - 1]).length().sqrt().max(1e-3);
        }
        for s in 1..=n {
            let t = lerp(k[1], k[2], s as f32 / n as f32);
            let l = |a: Vec3, b: Vec3, ta: f32, tb: f32| a * ((tb - t) / (tb - ta)) + b * ((t - ta) / (tb - ta));
            let a1 = l(q[0], q[1], k[0], k[1]);
            let a2 = l(q[1], q[2], k[1], k[2]);
            let a3 = l(q[2], q[3], k[2], k[3]);
            let b1 = l(a1, a2, k[0], k[2]);
            let b2 = l(a2, a3, k[1], k[3]);
            out.push(l(b1, b2, k[1], k[2]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Builder;
    use std::sync::OnceLock;

    /// The world is slow to grow, so it is grown once, and each test gets a copy.
    fn app() -> App {
        static YARD: OnceLock<App> = OnceLock::new();
        let grown = YARD.get_or_init(|| {
            let mut a = App::new(Builder::new(true).finish());
            a.yard.world.drop_data(); // only the graphics card needs that, and it is most of the yard
            a.settle();
            a
        });
        grown.clone()
    }
    fn run(a: &mut App, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            a.update(1.0 / 60.0);
        }
    }

    #[test]
    fn sun_rises_ahead_and_sets_behind_the_court() {
        let (rise, noon, set) = (on_sky(6.4, 23.4), on_sky(12.0, 23.4), on_sky(17.6, 23.4));
        assert!(rise.y > 0.0 && rise.z < 0.0 && rise.x > 0.0, "{rise}");
        assert!(noon.y > 0.8, "{noon}");
        assert!(set.y > 0.0 && set.x < -0.8 && set.z > 0.0, "{set}");
        assert!(on_sky(0.0, 23.4).y < -0.5);
    }

    #[test]
    fn walls_stop_a_walker() {
        let mut a = app();
        a.pose(vec3(0.2, 1.7, 15.0), 90f32.to_radians(), 0.0, 1.0);
        a.air = false;
        a.input.mv = vec2(0.0, 1.0);
        run(&mut a, 6.0);
        // the orange box on the east side starts at x = 3.03
        assert!(a.pos.x > 1.5 && a.pos.x < 3.03 - 0.25, "{}", a.pos);
        assert!((a.pos.y - EYE).abs() < 0.35, "stays on the ground: {}", a.pos);
    }

    #[test]
    fn rising_and_letting_go_hovers_then_sinks_to_earth() {
        let mut a = app();
        a.pose(vec3(0.0, 1.65, 3.0), 0.0, 0.0, 1.0);
        a.air = false;
        a.input.rise = 1.0;
        run(&mut a, 2.0);
        assert!(a.air && a.pos.y > 5.0, "{}", a.pos);
        a.input.rise = 0.0;
        run(&mut a, 1.0);
        let y = a.pos.y;
        run(&mut a, 1.0);
        assert!((a.pos.y - y).abs() < 0.05, "hovers");
        a.input.rise = -1.0;
        run(&mut a, 5.0);
        assert!(!a.air && a.pos.y < 2.2, "{}", a.pos);
    }

    #[test]
    fn taps_land_where_the_picture_shows_things_on_any_screen() {
        let mut a = app();
        for aspect in [0.46, 1.0, 2.1] {
            a.aspect = aspect;
            let f = a.update(1.0 / 60.0);
            let (d, (ahead, right, up)) = (a.ray(vec2(0.6, -0.4)), basis(f.yaw, f.pitch));
            let ty = (f.fov * 0.5).tan();
            let at = vec2(d.dot(right) / (ty * aspect), d.dot(up) / ty) / d.dot(ahead);
            assert!((at - vec2(0.6, -0.4)).length() < 0.03, "{aspect}: {at}");
            let wide = 2.0 * (ty * aspect).atan().to_degrees();
            assert!(wide > 38.0, "a slit of {wide} degrees at {aspect}");
        }
    }

    #[test]
    fn a_drag_moves_the_picture_as_far_when_zoomed_in() {
        let mut a = app();
        let shift = |a: &mut App| {
            let from = a.yaw;
            a.look(0.02, 0.0);
            wrap(a.yaw - from) / (a.lens() * 0.5).tan()
        };
        let plain = shift(&mut a);
        a.zoom_by(0.45);
        let near = shift(&mut a);
        assert!((near / plain - 1.0).abs() < 0.12, "{}", near / plain);
    }

    #[test]
    fn a_tap_opens_a_door_and_the_box_can_be_entered() {
        let mut a = app();
        // white box: doors face west at x = 2.92, z = 2.45
        a.pose(vec3(0.6, 1.7, 1.9), 90f32.to_radians(), 0.0, 1.0);
        a.air = false;
        let shut = |a: &App| a.yard.doors.iter().filter(|d| d.target > 0.5).count();
        let before = shut(&a);
        let mut hit = Tap::Nothing;
        for k in 0..8 {
            hit = a.tap(vec2(0.0, 0.1 * k as f32 - 0.2), false);
            if hit == Tap::Door {
                break;
            }
        }
        assert_eq!(hit, Tap::Door);
        assert_eq!(shut(&a), before + 1);
        run(&mut a, 5.0);
        a.input.mv = vec2(0.0, 1.0);
        run(&mut a, 5.0);
        assert!(a.pos.x > 4.5, "walked in: {}", a.pos);
        assert!(a.exit(a.pos).is_some());
        assert!(a.yard.world.open.iter().any(|b| b.holds(a.pos, 0.0)), "light gets in");
        assert!(a.pos.x < 8.98, "the back wall holds: {}", a.pos);
    }

    #[test]
    fn flights_end_where_they_should_and_miss_the_boxes() {
        let mut a = app();
        let n = a.yard.views.len();
        a.place(0);
        for i in (0..n).chain([3, 0, 4, 2, 4, 1]) {
            a.go(i);
            let mut worst = 0.0f32;
            for _ in 0..60 * 10 {
                a.update(1.0 / 60.0);
                if a.flight.is_none() {
                    break;
                }
                worst = worst.max(a.cut_by(&[a.pos]));
            }
            let v = a.yard.views[i];
            assert!((a.pos - v.pos).length() < 0.4, "{}: {} vs {}", v.name, a.pos, v.pos);
            assert!(worst < 0.25, "flight to {} cuts {worst} m into a box", v.name);
        }
    }

    #[test]
    fn light_in_open_containers_never_jumps() {
        let mut a = app();
        for k in 0..a.yard.doors.len() / 2 {
            a.yard.world.unseal(k);
        }
        let mut was: Vec<f32> = vec![];
        for k in 0..400 {
            let (s, c) = (k as f32 / 400.0 * TAU).sin_cos();
            a.stand(vec3(4.0 * c - 6.0, EYE, 4.0 * s + 4.0), 0.0, 0.0);
            let f = a.update(1.0 / 60.0);
            let share = |b: &Obb| {
                let its = |o: &&[Vec4]| vec3(o[0].x - b.c.x, o[1].z - b.c.y - b.h.y, o[0].y - b.c.z).length() < 1e-3;
                f.open.chunks(2).find(its).map_or(0.0, |o| o[1].w)
            };
            let now: Vec<f32> = a.yard.world.open.iter().map(share).collect();
            for (x, y) in was.iter().zip(&now) {
                assert!((x - y).abs() < 0.3, "from {x} to {y} at {}", a.pos);
            }
            was = now;
        }
    }

    #[test]
    fn slow_frames_do_not_carry_anyone_through_a_wall() {
        let mut a = app();
        a.pose(vec3(0.2, 1.7, 15.0), 90f32.to_radians(), 0.0, 1.0);
        a.input = Input { mv: vec2(0.0, 1.0), run: true, ..Default::default() };
        for _ in 0..60 {
            a.update(0.1);
        }
        assert!(a.pos.x > 1.5 && a.pos.x < 3.03 - 0.25, "{}", a.pos);
    }

    #[test]
    fn rising_inside_a_box_stops_at_its_roof() {
        let mut a = app();
        a.place(4);
        let from = a.pos;
        a.input.rise = 1.0;
        run(&mut a, 3.0);
        assert!(a.exit(a.pos).is_some(), "still inside: {}", a.pos);
        assert!(a.pos.y > from.y + 0.3 && (a.pos - from).with_y(0.0).length() < 0.05, "{from} to {}", a.pos);
        a.input.rise = -1.0;
        run(&mut a, 3.0);
        assert!(!a.air && (a.pos - from).length() < 0.05, "{from} to {}", a.pos);
    }

    /// Places where a walker may stand, within these bounds.
    fn footholds(a: &App, n: usize, x: [f32; 2], z: [f32; 2]) -> Vec<Vec3> {
        let mut rng = Rng::new(3);
        let spot = |rng: &mut Rng| {
            let mut p = vec3(rng.r(x[0], x[1]), EYE, rng.r(z[0], z[1]));
            p.y = a.ground(p) + EYE;
            p
        };
        let clear = |p: &Vec3| a.exit(*p).is_none() && !a.aloft(*p) && (a.collide(*p) - *p).length() < 1e-4;
        std::iter::repeat_with(|| spot(&mut rng)).filter(clear).take(n).collect()
    }

    #[test]
    fn flights_from_anywhere_keep_out_of_the_boxes() {
        let mut a = app();
        let deep = |a: &mut App, (k, p): (usize, Vec3)| {
            a.stand(p, 0.0, 0.0);
            a.go(k % a.yard.views.len());
            let f = a.flight.take().unwrap();
            a.cut_by(&f.path) > 0.25
        };
        let bad = footholds(&a, 600, [-20.0, 19.0], [-32.0, 25.0])
            .into_iter()
            .enumerate()
            .filter(|f| deep(&mut a, *f))
            .count();
        assert!(bad <= 3, "{bad} of 600 flights go through a box");
    }

    #[test]
    fn flights_out_of_a_box_miss_the_others() {
        let mut a = app();
        for (from, i) in [(vec3(16.4, 1.77, -9.8), 4), (vec3(13.4, 1.77, 2.4), 2)] {
            a.stand(from, 0.0, 0.0);
            assert!(a.exit(a.pos).is_some(), "{from} is in no box");
            a.go(i);
            let f = a.flight.take().unwrap();
            let cut = a.cut_by(&f.path[14..]); // once out of the doors
            assert!(cut < 0.25, "from {from} to {}: {cut} m into a box", a.yard.views[i].name);
        }
    }

    #[test]
    fn rising_past_an_edge_is_smooth() {
        let mut a = app();
        let mut spots = footholds(&a, 150, [-20.0, 19.0], [-32.0, 25.0]);
        spots.push(vec3(-13.25, 1.77, 3.99)); // the doorway of the open box
        for from in spots {
            a.stand(from, 0.0, 0.0);
            a.input.rise = 1.0;
            for _ in 0..150 {
                let was = a.pos;
                a.update(1.0 / 60.0);
                let side = (a.pos - was).with_y(0.0).length();
                assert!(side < 0.1, "a jolt of {side} m at {was}");
            }
        }
    }

    #[test]
    fn nobody_is_squeezed_through_a_wall() {
        let mut a = app();
        let edges = [([-21.5, -20.9], [-34.0, 26.0]), ([19.9, 20.5], [-34.0, 26.0]), ([-21.0, 20.0], [25.9, 26.5])];
        let spots: Vec<_> = edges.into_iter().flat_map(|(x, z)| footholds(&a, 60, x, z)).collect();
        for from in spots {
            for way in 0..8 {
                a.stand(from, way as f32 * TAU / 8.0, 0.0);
                a.input.run = true;
                for k in 0..40 {
                    a.input.mv = if k < 25 { Vec2::Y } else { Vec2::X };
                    a.update(0.1); // the slowest frames there are
                    assert!(a.cut_by(&[a.pos]) < 0.05, "from {from}, heading {way}: in a box at {}", a.pos);
                }
            }
        }
    }

    #[test]
    fn a_flight_broken_off_anywhere_ends_gently() {
        let mut a = app();
        // beyond the edge, and just over a roof
        for from in [vec3(-22.6, 3.0, -9.0), vec3(12.31, 4.21, 19.8)] {
            a.stand(from, 0.0, 0.0);
            for _ in 0..240 {
                let was = a.pos;
                a.update(1.0 / 60.0);
                let side = (a.pos - was).with_y(0.0).length();
                assert!(side < 0.1, "a jolt of {side} m at {was}");
            }
            assert!(a.pos.x > -21.55 && a.cut_by(&[a.pos]) == 0.0, "{}", a.pos);
        }
    }

    #[test]
    fn arriving_ends_without_a_jolt() {
        let mut a = app();
        for i in 0..a.yard.views.len() {
            a.place(i);
            run(&mut a, 1.0);
            let v = a.yard.views[i];
            assert!((a.pos - v.pos).length() < 0.005, "{}: {} vs {}", v.name, a.pos, v.pos);
        }
    }

    #[test]
    fn only_a_fresh_key_ends_a_flight() {
        let mut a = app();
        a.place(0);
        a.input.mv = vec2(0.0, 1.0);
        run(&mut a, 0.5);
        a.go(3);
        run(&mut a, 0.5);
        assert!(a.moving(), "a key held from before is no wish to stop");
        a.input.mv = Vec2::ZERO;
        run(&mut a, 0.1);
        a.input.mv = vec2(0.0, 1.0);
        run(&mut a, 0.1);
        assert!(!a.moving());
    }

    #[test]
    fn hands_turn_zoom_walk_and_rise() {
        let mut a = app();
        a.place(0);
        let (from, yaw, pitch) = a.camera();
        a.obey(&Moves { on: 1, held: 1, look: [0.2, 0.1], zoom: 1.25, ..Default::default() });
        assert!((wrap(a.yaw - yaw) - 0.23).abs() < 1e-4 && (a.pitch - pitch - 0.115).abs() < 1e-4);
        assert!((a.zoom - 0.8).abs() < 1e-4, "closer is a smaller angle: {}", a.zoom);
        a.obey(&Moves { on: 1, walk: [0.0, 1.0], ..Default::default() });
        run(&mut a, 1.0);
        let (ahead, ..) = basis(a.yaw, 0.0);
        assert!((a.pos - from).dot(ahead) > 1.0, "{from} to {}", a.pos);
        a.obey(&Moves { on: 1, rise: 1.0, ..Default::default() });
        run(&mut a, 1.0);
        assert!(a.air && a.pos.y > from.y + 1.5);
        a.obey(&Moves { on: 1, flick: [1.0, 0.0], ..Default::default() });
        let yaw = a.yaw;
        run(&mut a, 1.0);
        assert!(wrap(a.yaw - yaw) > 0.1, "glides on");
    }

    #[test]
    fn hands_that_do_nothing_change_nothing() {
        let mut a = app();
        a.place(1);
        a.set_tour(true);
        a.go(2);
        let was = (a.camera(), a.zoom, a.tour, a.moving());
        a.obey(&Moves::default());
        assert_eq!((a.camera(), a.zoom, a.tour, a.moving()), was);
    }

    #[test]
    fn only_a_fresh_turn_ends_a_flight() {
        let mut a = app();
        a.place(0);
        let turn = Moves { on: 1, look: [0.01, 0.0], ..Default::default() };
        a.obey(&turn);
        a.go(3);
        for _ in 0..20 {
            a.obey(&turn);
            a.update(1.0 / 60.0);
        }
        assert!(a.moving(), "a key held from before is no wish to stop");
        a.obey(&Moves { on: 1, ..Default::default() });
        a.obey(&turn);
        assert!(!a.moving());
        a.go(3);
        a.obey(&Moves { held: 1, ..turn });
        assert!(!a.moving(), "a hand on the picture is");
    }

    #[test]
    fn a_pause_holds_the_yard_but_not_the_visitor() {
        let mut a = app();
        a.place(0);
        a.clock = true;
        run(&mut a, 1.0);
        let state = |a: &App| {
            let birds: Vec<_> = a.birds.iter().map(|b| b.pos).chain(a.leaves.iter().map(|l| l.pos)).collect();
            (a.t, a.blown, a.hour_to, birds)
        };
        let (was, from) = (state(&a), a.pos);
        a.obey(&Moves { on: 1, pause: 1, walk: [0.0, 1.0], ..Default::default() });
        run(&mut a, 1.0);
        assert_eq!(state(&a), was);
        assert!((a.pos - from).length() > 1.0);
        a.obey(&Moves { on: 1, ..Default::default() });
        run(&mut a, 1.0);
        assert!(a.t > was.0 && a.hour_to != was.2);
    }

    #[test]
    fn a_wallpaper_keeps_its_angle_and_taps_where_it_looks() {
        let mut a = app();
        a.place(0);
        let (lens, yaw) = (a.lens(), a.yaw);
        (a.aspect, a.narrow) = (0.46, true);
        a.place(0);
        assert_eq!((a.lens(), a.yaw), (lens, yaw));
        a.aside = vec2(0.2, -0.05);
        let f = a.update(1.0 / 60.0);
        let ahead = basis(f.yaw, f.pitch).0;
        assert!(a.ray(Vec2::ZERO).dot(ahead) > 0.9999, "the middle of the picture");
    }

    #[test]
    fn two_clicks_leave_a_door_open_and_a_flight_alone() {
        let mut a = app();
        a.pose(vec3(0.6, 1.7, 1.9), 90f32.to_radians(), 0.0, 1.0);
        let ajar = |a: &App| a.yard.doors.iter().filter(|d| d.target > 0.5).count();
        let before = ajar(&a);
        let at =
            (0..8).map(|k| vec2(0.0, 0.1 * k as f32 - 0.2)).find(|p| a.tap(*p, false) == Tap::Door).expect("a door");
        a.tap(at, true);
        assert_eq!(ajar(&a), before + 1);
        a.go(3);
        for k in 0..10 {
            a.tap(vec2(0.0, -0.1 * k as f32), true);
        }
        assert!(a.walk_to.is_none());
    }

    #[test]
    fn the_tour_starts_and_stops_without_a_jerk() {
        let mut a = app();
        a.place(1);
        let mut last = a.update(1.0 / 60.0).yaw;
        for on in [true, false, true] {
            a.set_tour(on);
            for _ in 0..30 {
                let yaw = a.update(1.0 / 60.0).yaw;
                assert!(wrap(yaw - last).abs() < 0.002, "{last} to {yaw}");
                last = yaw;
            }
        }
    }

    #[test]
    fn leaves_come_to_rest() {
        let mut a = app();
        a.place(1);
        run(&mut a, 40.0);
        let w = &a.yard.world;
        let still = a.leaves.iter().filter(|l| w.insts[w.objs[l.obj].inst as usize].c == [0.0; 4]).count();
        assert!(still > 3 && still < a.leaves.len(), "{still} at rest");
        for l in &a.leaves {
            let inside = w.solids.iter().any(|b| (b.local(l.pos).abs() - b.h).max_element() < -0.05);
            assert!(!inside, "a leaf inside something solid at {}", l.pos);
        }
    }

    #[test]
    fn another_yard_goes_on_where_the_first_was_left() {
        let mut a = app();
        a.place(1);
        a.input.mv = vec2(0.0, 1.0);
        run(&mut a, 1.0);
        a.look(0.4, 0.1);
        let (at, fov) = (a.camera(), a.fov);
        let mut b = app();
        b.go_on(a.leave());
        assert_eq!((b.camera(), b.fov, b.view), (at, fov, 1));
        // one that was left in flight arrives
        b.go(3);
        run(&mut b, 0.5);
        assert!(b.flight.is_some());
        let mut c = app();
        c.go_on(b.leave());
        let v = c.yard.views[3];
        assert!((c.pos - v.pos).length() < 0.1 && c.flight.is_none() && c.view == 3, "{}", c.pos);
    }

    #[test]
    fn viewpoints_stand_clear() {
        let a = app();
        for v in &a.yard.views {
            for b in &a.yard.world.blinds {
                assert!((b.local(v.pos).abs() - b.h).max_element() > 0.0, "{} is inside a box", v.name);
            }
            assert!(v.pos.y > a.yard.heights.at(v.pos.x, v.pos.z) + 1.2, "{}", v.name);
        }
    }
}
