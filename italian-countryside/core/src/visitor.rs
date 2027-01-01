//! The visitor: on foot, in the air, on a bicycle along the track, and gliding from one place to another.

use crate::bike::{BASE, Pose};
use crate::camera::Camera;
use crate::land::Land;
use crate::noise::{mix, smooth};
use glam::{Vec2, Vec3, vec2, vec3};

/// What a shell gathers between two frames.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// To the right and forward, each from -1 to 1.
    pub walk: Vec2,
    pub run: bool,
    /// Up or down, from -1 to 1. The first bit of it takes the visitor off the ground.
    pub rise: f32,
    /// Radians to turn right and up since the last frame.
    pub look: Vec2,
    /// How much closer to look since the last frame, as a logarithm: 0 is no change, 0.69 halves the view.
    pub zoom: f32,
    /// Everything stands still, the bicycle too. One can still look and walk around.
    pub still: bool,
}

/// Where to stand, what to look at and how wide. Heights are above the ground there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub pos: Vec3,
    pub at: Vec3,
    /// Upright angle of view in degrees; on a tall screen it is wider.
    pub fov: f32,
}

/// A place to look from, framed for a wide screen and for a tall one.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub name: &'static str,
    pub wide: Shot,
    pub tall: Shot,
}

impl View {
    pub fn shot(&self, tall: bool) -> Shot {
        if tall { self.tall } else { self.wide }
    }
}

const fn shot(pos: [f32; 3], at: [f32; 3], fov: f32) -> Shot {
    Shot { pos: Vec3::from_array(pos), at: Vec3::from_array(at), fov }
}

pub const VIEWS: [View; 11] = [
    View {
        name: "Under the oak",
        wide: shot([-4.6, 1.5, 166.0], [3.0, 4.6, 60.0], 50.0),
        tall: shot([-5.0, 1.35, 169.0], [-1.5, 6.8, 60.0], 50.0),
    },
    View {
        name: "Poppies",
        wide: shot([8.0, 1.0, 232.0], [-3.0, 0.9, 190.0], 46.0),
        tall: shot([5.4, 1.2, 230.0], [-5.0, 1.2, 190.0], 46.0),
    },
    View {
        name: "Across the plain",
        wide: shot([80.6, 0.9, 520.0], [77.0, 1.6, 420.0], 42.0),
        tall: shot([80.6, 1.0, 520.0], [85.0, 7.0, 420.0], 42.0),
    },
    View {
        name: "Green hill",
        wide: shot([-14.0, 1.6, -28.0], [-54.0, 6.0, -151.0], 48.0),
        tall: shot([-14.0, 1.7, -28.0], [-72.0, 6.0, -150.0], 46.0),
    },
    View {
        name: "Up to the farm",
        wide: shot([-50.0, 1.9, -53.0], [-190.0, 5.0, -74.0], 34.0),
        tall: shot([-59.0, 1.9, -51.0], [-190.0, 3.0, -64.0], 48.0),
    },
    View {
        name: "Three trees",
        wide: shot([-75.2, 1.7, -117.0], [-68.0, 5.0, -212.0], 38.0),
        tall: shot([-75.2, 1.7, -117.0], [-72.0, 6.5, -212.0], 40.0),
    },
    View {
        name: "Below the mountain",
        wide: shot([-12.0, 1.5, -414.0], [32.0, 5.3, -504.0], 46.0),
        tall: shot([-12.0, 1.5, -414.0], [25.5, 6.8, -507.0], 46.0),
    },
    View {
        name: "Into the wood",
        wide: shot([57.5, 1.55, -579.0], [75.0, 22.0, -677.5], 50.0),
        tall: shot([57.5, 1.55, -579.0], [75.0, 27.0, -677.5], 48.0),
    },
    View {
        name: "Brook in the wood",
        wide: shot([92.0, 1.6, -625.0], [103.0, 2.6, -655.0], 52.0),
        tall: shot([93.0, 1.7, -626.0], [106.0, 4.0, -655.0], 56.0),
    },
    View {
        name: "Beside the stream",
        wide: shot([120.5, 1.3, -738.0], [138.0, 45.0, -836.5], 60.0),
        tall: shot([121.5, 1.3, -752.0], [135.0, 33.5, -820.0], 52.0),
    },
    View {
        name: "Waterfall",
        wide: shot([119.1, 1.8, -819.0], [150.0, 27.0, -880.0], 67.0),
        tall: shot([116.3, 1.6, -795.0], [146.0, 44.0, -880.0], 60.0),
    },
];

const EYE: f32 = 1.62;
/// How high a visitor can fly.
const CEILING: f32 = 420.0;
/// Metres a second on the bicycle.
const RIDE: f32 = 4.6;
/// How high the eye is above the track on the bicycle, and how far behind the middle between the wheels.
const SEAT: (f32, f32) = (1.72, 0.10);
/// From the middle of the track to the wheel track on its right.
const RUT: f32 = 0.80;
/// Seconds that it takes to turn round at either end.
const ROUND: f32 = 4.5;

struct Glide {
    from: Camera,
    to: Camera,
    t: f32,
    time: f32,
}

pub struct Visitor {
    /// Where the visitor means to look; the camera follows smoothly.
    aim: Vec2,
    /// Field of view the camera settles on.
    fov: f32,
    vel: Vec2,
    glide: Option<Glide>,
    walked: f32,
    /// The camera floats above the ground until the first step.
    afloat: bool,
    height: f32,
    /// Up in the air until the visitor comes down to the ground again.
    flying: bool,
    lift: f32,
    /// How far along the track the bicycle is, and which way it goes.
    ride: Option<(f32, f32)>,
    /// How far it has turned round at the end of the track, from 0 to 1.
    round: f32,
    /// The bicycle as it is ridden, or as it was left.
    pub bike: Option<Pose>,
    /// How far the visitor still is from the saddle.
    apart: Vec3,
    /// Be on the bicycle at once.
    hop: bool,
    /// Metres a second, on foot or by bicycle.
    pub pace: f32,
    /// Looking somewhere else than where the bicycle goes.
    aside: Vec2,
    /// Cut between views and keep the camera still.
    pub calm: bool,
    idle: f32,
    sway: Vec2,
    /// Number of the place where the visitor stands, until the first step or look round.
    pub place: Option<usize>,
    /// The screen is higher than wide.
    pub tall: bool,
}

impl Visitor {
    pub fn new(c: &Camera) -> Self {
        Self {
            aim: vec2(c.yaw, c.pitch),
            fov: c.fov,
            vel: Vec2::ZERO,
            glide: None,
            walked: 0.0,
            afloat: true,
            height: c.pos.y,
            flying: false,
            lift: 0.0,
            ride: None,
            round: 0.0,
            bike: None,
            apart: Vec3::ZERO,
            hop: false,
            pace: 0.0,
            aside: Vec2::ZERO,
            calm: false,
            idle: 0.0,
            sway: Vec2::ZERO,
            place: None,
            tall: false,
        }
    }

    /// The camera without what only sways it.
    pub fn steady(&self, cam: &Camera) -> Camera {
        Camera { yaw: cam.yaw - self.sway.x, pitch: cam.pitch - self.sway.y, ..*cam }
    }

    pub fn riding(&self) -> bool {
        self.ride.is_some()
    }

    /// Get on the bicycle at the nearest point of the track, or off it.
    pub fn mount(&mut self, on: bool, cam: &Camera, land: &Land) {
        if on == self.riding() {
            return;
        }
        self.dismount();
        self.afloat = false;
        self.flying = false;
        self.height = cam.pos.y;
        self.aim = vec2(cam.yaw, cam.pitch);
        if on {
            let s = land.progress(vec2(cam.pos.x, cam.pos.z));
            let m = land.mark(s);
            let ahead = m.dir.dot(vec2(cam.yaw.sin(), -cam.yaw.cos())) >= 0.0;
            // from the far end there is only the way back
            let way = if s > land.end() - 60.0 { false } else { ahead || s < 60.0 };
            self.glide = None;
            self.aside = Vec2::ZERO;
            self.ride = Some((s, if way { 1.0 } else { -1.0 }));
            (self.pace, self.round, self.bike) = (0.0, 0.0, None);
            self.apart = Vec3::splat(f32::NAN);
        }
    }

    /// As if the visitor had been on the bicycle for a while.
    pub fn mount_at_once(&mut self, cam: &Camera, land: &Land) {
        self.mount(true, cam, land);
        (self.pace, self.hop) = (RIDE, true);
    }

    pub fn gliding(&self) -> bool {
        self.glide.is_some()
    }

    /// The bicycle stays where the visitor gets off it.
    fn dismount(&mut self) {
        if self.ride.take().is_some()
            && let Some(b) = &mut self.bike
        {
            (b.parked, b.lean) = (true, -0.10);
        }
    }

    /// Glide to a view, or cut to it when the visitor wants calm.
    pub fn go(&mut self, mut to: Camera, cam: &mut Camera) {
        // turn the short way round
        let turn = std::f32::consts::TAU;
        to.yaw += ((cam.yaw - to.yaw) / turn).round() * turn;
        let from = self.steady(cam);
        self.settle(&to);
        if self.calm {
            *cam = to;
        } else {
            let time = (from.pos.distance(to.pos) * 0.012 + 1.6).min(6.0);
            self.glide = Some(Glide { from, to, t: 0.0, time });
        }
    }

    fn settle(&mut self, to: &Camera) {
        self.glide = None;
        self.dismount();
        self.vel = Vec2::ZERO;
        self.afloat = true;
        self.flying = false;
        self.aim = vec2(to.yaw, to.pitch);
        self.fov = to.fov;
        self.height = to.pos.y;
        self.sway = Vec2::ZERO;
        self.place = None;
    }

    /// Take up a place right away.
    pub fn stand(&mut self, at: Camera, cam: &mut Camera) {
        self.settle(&at);
        *cam = at;
    }

    pub fn step(&mut self, input: &Input, dt: f32, cam: &mut Camera, land: &Land) {
        let moving = input.walk.length_squared() > 1e-4 || input.rise != 0.0;
        *cam = self.steady(cam);
        if moving || input.look != Vec2::ZERO || input.zoom != 0.0 || self.riding() {
            self.place = None;
        }
        if let Some(g) = &mut self.glide {
            g.t += dt / g.time;
            let k = smooth(0.0, 1.0, g.t);
            let (a, b) = (g.from, g.to);
            let mut p = a.pos.lerp(b.pos, k);
            // over the hills and trees on the way
            let far = a.pos.distance(b.pos);
            let bow = 4.0 * k * (1.0 - k);
            let clear = land.smooth_height(vec2(p.x, p.z)) + (far * 0.10).min(26.0) * bow;
            p.y = mix(p.y, p.y.max(clear), smooth(0.0, 0.3, bow)) + (far * 0.03).min(10.0) * bow;
            cam.pos = p;
            cam.yaw = mix(a.yaw, b.yaw, k);
            cam.pitch = mix(a.pitch, b.pitch, k);
            cam.fov = mix(a.fov, b.fov, k);
            if g.t >= 1.0 {
                self.glide = None;
            } else if moving || input.look.length() > 0.004 {
                self.aim = vec2(cam.yaw, cam.pitch);
                self.fov = cam.fov;
                self.height = cam.pos.y;
                self.glide = None;
            }
        }
        if self.glide.is_none() {
            if moving && self.riding() {
                self.mount(false, cam, land);
            }
            let k = 1.0 - (-dt * 20.0).exp();
            self.fov = (self.fov * (-input.zoom).exp()).clamp(0.20, 1.30);
            cam.fov += (self.fov - cam.fov) * k;
            if self.ride.is_some() {
                self.roll(input, dt, cam, land);
            } else {
                self.aim += input.look;
                self.aim.y = self.aim.y.clamp(-1.35, 1.35);
                cam.yaw += (self.aim.x - cam.yaw) * k;
                cam.pitch += (self.aim.y - cam.pitch) * k;
                self.walk(input, dt, cam, land);
            }
        }
        // the faint drift of someone standing still, which repeats after so long
        self.idle = (self.idle + dt) % (200.0 * std::f32::consts::PI);
        self.sway = if self.calm {
            Vec2::ZERO
        } else {
            vec2((self.idle * 0.31).sin() + 0.6 * (self.idle * 0.73).sin(), (self.idle * 0.43 + 1.0).sin()) * 0.0014
        };
        cam.yaw += self.sway.x;
        cam.pitch += self.sway.y;
    }

    /// Along the track by bicycle. The head turns where the visitor wants, and comes back by itself.
    fn roll(&mut self, input: &Input, dt: f32, cam: &mut Camera, land: &Land) {
        let Some((s, way)) = &mut self.ride else { return };
        let hop = std::mem::take(&mut self.hop);
        let end = land.end() - 6.0;
        let here = land.mark(*s);
        let ahead = land.mark((*s + *way * 9.0).clamp(4.0, end));
        let climb = (ahead.pos.y - here.pos.y) / 9.0;
        // slower uphill, quicker down, and a halt at either end
        let left = if *way > 0.0 { end - *s } else { *s - 4.0 };
        let want = RIDE * if input.run { 1.8 } else { 1.0 } * (1.0 - climb * 3.2).clamp(0.45, 1.7) * smooth(0.0, 14.0, left).max(0.02);
        // it does not roll before one is in the saddle
        let on = self.apart.length() < 0.6;
        self.pace += (if on { want } else { 0.0 } - self.pace) * (1.0 - (-dt * if on { 0.8 } else { 6.0 }).exp());
        if input.still {
            self.pace = 0.0;
        }
        // at either end it turns round to the left, from one wheel track into the other
        let was = self.round;
        if left < 0.4 && on && !input.still {
            self.round += dt / ROUND;
        }
        if self.round >= 1.0 {
            (*way, self.round) = (-*way, 0.0);
        }
        let went = if self.round > 0.0 { (self.round - was) * RUT * std::f32::consts::PI } else { self.pace * dt };
        if self.round == 0.0 {
            *s = (*s + *way * self.pace * dt).clamp(4.0, end);
        }
        let m = land.mark(*s);
        let ahead = m.dir * *way;
        let right = |d: Vec2| vec2(-d.y, d.x);
        let (sin, cos) = (smooth(0.0, 1.0, self.round) * std::f32::consts::PI).sin_cos();
        let mid = vec2(m.pos.x, m.pos.z) + (right(ahead) * cos + ahead * sin) * RUT;
        let dir = ahead * cos - right(ahead) * sin;
        let old = self.bike;
        // the front wheel follows the track, and never keeps quite still
        let next = land.mark((*s + *way * BASE).clamp(1.0, end + 4.0)).dir * *way;
        let bend = if self.round > 0.0 { 0.0 } else { right(ahead).dot(next) };
        self.walked = (self.walked + went) % (2000.0 * std::f32::consts::PI);
        let far = self.walked;
        let slow = smooth(0.2, 1.5, self.pace);
        let wobble = ((far * 0.9).sin() * 0.010 + (far * 2.3).sin() * 0.005) * slow;
        let steer = bend + wobble - 0.62 * sin;
        let lean = (self.pace * self.pace * bend / BASE / 9.8).clamp(-0.25, 0.25) + (far * 0.9 - 0.7).sin() * 0.006 * slow;
        let height = |x: f32| {
            let p = mid + dir * (x + SEAT.1);
            land.height(p).max(m.pos.y - 0.1)
        };
        let [rear, front] = [-0.5 * BASE, 0.5 * BASE].map(height);
        let (up, tilt) = ((rear + front) * 0.5, (front - rear) / BASE);
        let k = |rate: f32| if hop { 1.0 } else { 1.0 - (-dt * rate).exp() };
        let p = mid + dir * SEAT.1;
        let pose = Pose {
            // small bumps are smoothed away, but a slope must not leave the wheels behind
            at: vec3(p.x, old.map_or(up, |o| mix(o.at.y + went * o.climb, up, k(14.0))), p.y),
            dir,
            climb: old.map_or(tilt, |o| mix(o.climb, tilt, k(14.0))),
            lean: old.map_or(lean, |o| mix(o.lean, lean, k(5.0))),
            steer: old.map_or(steer, |o| mix(o.steer, steer, k(8.0))),
            rolled: (old.map_or(0.0, |o| o.rolled) + went) % Pose::ROLLED,
            parked: false,
        };
        self.bike = Some(pose);
        let shake = if self.calm { 0.0 } else { ((far * 1.9).sin() * 0.006 + (far * 4.7).sin() * 0.003) * (self.pace / RIDE).min(1.5) };
        let over = mid + right(dir) * (pose.lean * SEAT.0);
        let goal = vec3(over.x, pose.at.y + SEAT.0 + shake, over.y);
        if self.apart.is_nan() {
            self.apart = cam.pos - goal;
        }
        self.apart *= 1.0 - k(if self.apart.length() > 3.0 { 2.0 } else { 4.0 });
        cam.pos = goal + self.apart;
        self.height = cam.pos.y;
        self.aside += input.look;
        self.aside.y = self.aside.y.clamp(-1.2, 1.0);
        if input.look == Vec2::ZERO {
            self.aside *= (-dt * 0.12).exp();
        }
        let far = land.mark((*s + *way * 16.0).clamp(1.0, end + 4.0));
        let to = vec2(far.pos.x, far.pos.z) - vec2(m.pos.x, m.pos.z);
        let to = if to.length() > 1.0 && self.round == 0.0 { to } else { dir };
        let mut yaw = to.x.atan2(-to.y) + self.aside.x;
        let turn = std::f32::consts::TAU;
        yaw += ((cam.yaw - yaw) / turn).round() * turn;
        let pitch = (climb * 0.8).clamp(-0.25, 0.25) + if self.tall { -0.06 } else { 0.02 } + self.aside.y;
        let k = k(if input.look == Vec2::ZERO { 2.2 } else { 16.0 });
        cam.yaw += (yaw - cam.yaw) * k;
        cam.pitch += (pitch - cam.pitch) * k;
        self.aim = vec2(cam.yaw, cam.pitch);
    }

    fn walk(&mut self, input: &Input, dt: f32, cam: &mut Camera, land: &Land) {
        let stick = input.walk.clamp_length_max(1.0);
        let (s, c) = cam.yaw.sin_cos();
        let (fwd, right) = (vec2(s, -c), vec2(c, s));
        let mut p = vec2(cam.pos.x, cam.pos.z);
        let ground = land.height(p);
        // nobody can sink into the ground they stand on
        let up_there = self.height > ground + EYE + 0.5;
        if !self.flying && (input.rise > 0.0 || input.rise < 0.0 && up_there) {
            (self.flying, self.lift) = (true, 0.0);
        }
        // the higher, the faster
        let soar = mix(6.0, 60.0, smooth(3.0, 160.0, self.height - ground)) * if input.run { 2.4 } else { 1.0 };
        let pace = if self.flying {
            soar
        } else if input.run {
            6.0
        } else {
            2.4
        };
        let want = (fwd * stick.y + right * stick.x) * pace;
        self.vel += (want - self.vel) * (1.0 - (-dt * if self.flying { 3.0 } else { 9.0 }).exp());
        if stick == Vec2::ZERO && self.vel.length() < 0.02 {
            self.vel = Vec2::ZERO;
        }
        self.pace = 0.0;
        if self.vel == Vec2::ZERO && self.afloat && !self.flying {
            return;
        }
        self.afloat = false;
        let was = p;
        let mut step = self.vel * dt;
        if !self.flying {
            // too steep or too deep: slide along instead
            let toward = p + step.normalize_or_zero() * 0.5;
            let n = land.normal(toward);
            let up = -vec2(n.x, n.z).normalize_or_zero();
            let climb = step.dot(up);
            if n.y < 0.62 && climb > 0.0 {
                step -= up * climb;
            }
            if let Some(d) = land.water(toward).filter(|d| *d > 0.7) {
                step *= smooth(1.0, 0.7, d);
            }
        }
        p += step;
        let edge = crate::land::NEAR_HALF - 30.0;
        let inside = p.clamp(Vec2::splat(-edge), Vec2::splat(edge));
        p = inside + (p - inside) * (-dt * 3.0).exp();
        let went = p.distance(was);
        // settle onto the feet, softly when coming down from a high view
        let rest = land.height(p) + EYE;
        if self.flying {
            let want = input.rise.clamp(-1.0, 1.0) * soar * 0.6;
            self.lift += (want - self.lift) * (1.0 - (-dt * 4.0).exp());
            self.height = (self.height + self.lift * dt).min(rest + CEILING);
            if self.height <= rest {
                self.height = rest + (self.height - rest) * (-dt * 9.0).exp();
                self.flying = input.rise > 0.0 || self.lift > 0.0;
            }
            cam.pos = vec3(p.x, self.height, p.y);
            return;
        }
        let k = 1.0 - (-dt * if (self.height - rest).abs() > 1.0 { 3.0 } else { 9.0 }).exp();
        self.height += (rest - self.height) * k;
        self.walked = (self.walked + went) % (2000.0 * std::f32::consts::PI);
        self.pace = went / dt.max(1e-3);
        let stride = if input.run { 1.05 } else { 0.72 };
        let speed = (went / dt.max(1e-3) / 2.4).min(1.0);
        let bob = if self.calm { 0.0 } else { (self.walked / stride * std::f32::consts::PI).sin().abs() * 0.026 * speed };
        cam.pos = vec3(p.x, self.height + bob, p.y);
    }
}

/// The camera of a shot, on the ground as it is.
pub fn camera(v: &Shot, land: &Land) -> Camera {
    let on = |p: Vec3| vec3(p.x, land.smooth_height(vec2(p.x, p.z)) + p.y, p.z);
    // what is looked at may be a point in the air: heights there count from the valley
    Camera::looking(on(v.pos), if v.at.y > 20.0 { v.at } else { on(v.at) }, v.fov)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_offers_the_same_places() {
        let page = include_str!("../../wallpaper/scene.json");
        let names = VIEWS.map(|v| format!("\"{}\"", v.name)).join(", ");
        assert!(page.contains(&format!("{names},\n")), "scene.json should list {names}");
    }

    #[test]
    fn one_stands_above_the_ground_and_no_deeper_than_the_ankles_at_every_place() {
        let land = Land::build();
        for (v, tall) in VIEWS.iter().flat_map(|v| [(v, false), (v, true)]) {
            let p = camera(&v.shot(tall), &land).pos;
            let at = vec2(p.x, p.z);
            assert!(p.y > land.height(at) + 0.6, "{} (tall: {tall}) is only {} m above the ground", v.name, p.y - land.height(at));
            let deep = land.water(at).unwrap_or(0.0);
            assert!(deep < 0.35, "{} (tall: {tall}) stands {deep} m deep in the water", v.name);
        }
    }

    #[test]
    fn one_rides_to_both_ends_and_back_without_a_jolt() {
        let land = Land::build();
        let mut cam = camera(&VIEWS[1].shot(false), &land);
        let mut v = Visitor::new(&cam);
        v.mount_at_once(&cam, &land);
        let dt = 1.0 / 30.0;
        let input = Input { run: true, ..Default::default() };
        v.step(&input, dt, &mut cam, &land);
        let (mut turns, mut was, mut rode) = (0, (cam.pos, v.bike.unwrap()), 0.0);
        while turns < 3 {
            let (way, before) = (v.ride.unwrap().1, v.round);
            v.step(&input, dt, &mut cam, &land);
            let bike = v.bike.unwrap();
            let seat = bike.at + Vec3::Y * SEAT.0;
            assert!(cam.pos.distance(was.0) < 0.55, "the eye jumps by {} m after {rode} s", cam.pos.distance(was.0));
            assert!(bike.at.distance(was.1.at) < 0.55 && bike.dir.angle_to(was.1.dir).abs() < 0.06, "the bicycle jumps after {rode} s");
            assert!(cam.pos.distance(seat) < 0.7, "the eye is {} m from the saddle after {rode} s", cam.pos.distance(seat));
            assert!(
                (bike.at.y - land.height(vec2(bike.at.x, bike.at.z))).abs() < 0.12,
                "it is {} m above the ground after {rode} s",
                bike.at.y - land.height(vec2(bike.at.x, bike.at.z))
            );
            assert!(before == 0.0 || v.ride.unwrap().1 == way || v.round == 0.0);
            turns += i32::from(v.ride.unwrap().1 != way);
            was = (cam.pos, bike);
            rode += dt;
            assert!(rode < 1500.0, "it is stuck at {} m", v.ride.unwrap().0);
        }
        // whoever walks off leaves it standing there
        for _ in 0..90 {
            v.step(&Input { walk: vec2(0.0, 1.0), ..Default::default() }, dt, &mut cam, &land);
        }
        let left = v.bike.unwrap();
        assert!(!v.riding() && left.parked && left.at.distance(was.1.at) < 0.6 && cam.pos.distance(left.at) > 2.0);
    }
}
