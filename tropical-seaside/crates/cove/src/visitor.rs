//! The visitor: looking, walking, gliding between views, leaving footprints, touching water and sand.

use crate::camera::Camera;
use crate::noise::{mix, smooth};
use crate::terrain::Terrain;
use crate::water::{Brush, Press, Water};
use glam::{Vec2, Vec3, vec2, vec3};

/// What a shell gathers between two frames.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Keys or a thumb stick: x to the right, y forward, each -1..1.
    pub walk: Vec2,
    pub run: bool,
    /// Up or down, -1..1. The first bit of it takes the visitor off the ground.
    pub rise: f32,
    /// Radians to turn right and up since the last frame.
    pub look: Vec2,
    /// How much closer to look since the last frame, as a logarithm: 0 is no change, 0.69 halves the view.
    pub zoom: f32,
    /// Pointer on the picture, 0..1 from the top left corner.
    pub pointer: Option<Vec2>,
    /// The pointer is held down to touch the scene rather than to look around.
    pub touch: bool,
    /// Clicked or tapped since the last frame.
    pub tap: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub name: &'static str,
    pub pos: Vec3,
    pub at: Vec3,
    pub fov: f32,
}

pub const VIEWS: [View; 6] = [
    View { name: "Under the trees", pos: vec3(-1.0, 3.25, 20.5), at: vec3(0.6, 2.2, -4.0), fov: 55.0 },
    View { name: "At the camp", pos: vec3(3.4, 2.5, 13.7), at: vec3(-4.6, 1.5, 6.0), fov: 55.0 },
    View { name: "Water's edge", pos: vec3(8.0, 1.9, 6.4), at: vec3(13.4, 0.2, -5.0), fov: 55.0 },
    View { name: "In the surf", pos: vec3(-3.0, 1.15, -4.6), at: vec3(9.0, 0.6, -24.0), fov: 50.0 },
    View { name: "From the rocks", pos: vec3(31.0, 5.2, -9.5), at: vec3(-6.0, 1.0, 4.0), fov: 50.0 },
    View { name: "From the sea", pos: vec3(-14.0, 11.0, -44.0), at: vec3(3.0, 3.5, 8.0), fov: 50.0 },
];

const EYE: f32 = 1.64;
/// Deepest bed a visitor wades to: less deep in a heavy swell, or crests would pass over the eye.
fn wade(swell: f32) -> f32 {
    mix(-0.62, -0.25, smooth(0.7, 1.6, swell))
}

/// How high a visitor can fly, and how fast, in metres and metres a second.
const CEILING: f32 = 40.0;
fn soaring(run: bool) -> f32 {
    if run { 12.0 } else { 5.0 }
}

/// Direction through a point of the picture.
fn ray(cam: &Camera, aspect: f32, at: Vec2) -> Vec3 {
    let t = cam.tans(aspect);
    let ndc = vec2(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0);
    (cam.fwd() + cam.right() * (ndc.x * t.x) + cam.up() * (ndc.y * t.y)).normalize()
}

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
    left: bool,
    /// The camera floats above the ground until the first step.
    afloat: bool,
    height: f32,
    /// Flying: up in the air until the visitor comes down to the ground again.
    flying: bool,
    lift: f32,
    touched: Option<(Vec3, bool)>,
    splash: f32,
    splash_at: Vec2,
    /// Cut between views and keep the camera still.
    pub calm: bool,
    idle: f32,
    sway: Vec2,
    /// How far a shell turns the head to the right and up, whatever the visitor looks at.
    pub aside: Vec2,
}

impl Visitor {
    pub fn new(c: &Camera) -> Self {
        Self {
            aim: vec2(c.yaw, c.pitch),
            fov: c.fov,
            vel: Vec2::ZERO,
            glide: None,
            walked: 0.0,
            left: false,
            afloat: true,
            height: c.pos.y,
            flying: false,
            lift: 0.0,
            touched: None,
            splash: 0.0,
            splash_at: Vec2::ZERO,
            calm: false,
            idle: 0.0,
            sway: Vec2::ZERO,
            aside: Vec2::ZERO,
        }
    }

    /// The camera without what only sways it.
    pub fn steady(&self, cam: &Camera) -> Camera {
        Camera { yaw: cam.yaw - self.sway.x, pitch: cam.pitch - self.sway.y, ..*cam }
    }

    pub fn gliding(&self) -> bool {
        self.glide.is_some()
    }

    /// Glide to a view, in so many seconds or in as many as the way asks for, or cut to it when the visitor wants calm.
    pub fn go(&mut self, v: &View, time: Option<f32>, cam: &mut Camera) {
        let mut to = Camera::looking(v.pos, v.at, v.fov);
        // turn the short way round
        let turn = std::f32::consts::TAU;
        to.yaw += ((cam.yaw - to.yaw) / turn).round() * turn;
        self.vel = Vec2::ZERO;
        self.afloat = true;
        self.aim = vec2(to.yaw, to.pitch);
        self.fov = to.fov;
        self.height = to.pos.y;
        self.flying = false;
        if self.calm {
            *cam = to;
            self.sway = Vec2::ZERO;
            self.glide = None;
        } else {
            let time = time.unwrap_or((cam.pos.distance(to.pos) * 0.045 + 1.3).min(3.4));
            self.glide = Some(Glide { from: self.steady(cam), to, t: 0.0, time });
        }
    }

    /// Take up a place right away.
    pub fn stand(&mut self, at: Camera, cam: &mut Camera) {
        self.glide = None;
        self.vel = Vec2::ZERO;
        self.afloat = true;
        self.aim = vec2(at.yaw, at.pitch);
        self.fov = at.fov;
        self.height = at.pos.y;
        self.flying = false;
        self.sway = Vec2::ZERO;
        *cam = at;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, input: &Input, dt: f32, cam: &mut Camera, aspect: f32, land: &Terrain, water: &mut Water, swell: f32) {
        let moving = input.walk.length_squared() > 1e-4 || input.rise != 0.0;
        *cam = self.steady(cam);
        if let Some(g) = &mut self.glide {
            g.t += dt / g.time;
            let k = smooth(0.0, 1.0, g.t);
            let (a, b) = (g.from, g.to);
            // rise a little on the way so the path clears bushes and tents
            let lift = (a.pos.distance(b.pos) * 0.05).min(3.0) * (k * (1.0 - k) * 4.0);
            cam.pos = a.pos.lerp(b.pos, k) + Vec3::Y * lift;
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
            self.aim += input.look;
            self.aim.y = self.aim.y.clamp(-1.35, 1.35);
            let k = 1.0 - (-dt * 20.0).exp();
            cam.yaw += (self.aim.x - cam.yaw) * k;
            cam.pitch += (self.aim.y - cam.pitch) * k;
            self.fov = (self.fov * (-input.zoom).exp()).clamp(0.24, 1.22);
            cam.fov += (self.fov - cam.fov) * k;
            self.walk(input, dt, cam, land, water, wade(swell));
        }
        // the faint drift of someone standing still
        self.idle += dt;
        self.sway = if self.calm {
            Vec2::ZERO
        } else {
            vec2((self.idle * 0.31).sin() + 0.6 * (self.idle * 0.73).sin(), (self.idle * 0.43 + 1.0).sin()) * 0.0016
        };
        self.sway += self.aside;
        cam.yaw += self.sway.x;
        cam.pitch += self.sway.y;
        self.hand(input, dt, cam, aspect, land, water);
    }

    fn walk(&mut self, input: &Input, dt: f32, cam: &mut Camera, land: &Terrain, water: &mut Water, wade: f32) {
        let stick = input.walk.clamp_length_max(1.0);
        let (s, c) = cam.yaw.sin_cos();
        let (fwd, right) = (vec2(s, -c), vec2(c, s));
        let mut p = vec2(cam.pos.x, cam.pos.z);
        let ground = land.at(p);
        // nobody can sink into the ground they stand on
        let up_there = self.height > ground.max(wade) + EYE + 0.5;
        if !self.flying && (input.rise > 0.0 || input.rise < 0.0 && up_there) {
            (self.flying, self.lift) = (true, 0.0);
        }
        let deep = smooth(-0.05, wade, ground);
        let pace = match (self.flying, input.run) {
            (true, run) => soaring(run),
            (false, true) => 5.2 * mix(1.0, 0.45, deep),
            (false, false) => 2.3 * mix(1.0, 0.45, deep),
        };
        let want = (fwd * stick.y + right * stick.x) * pace;
        self.vel += (want - self.vel) * (1.0 - (-dt * 9.0).exp());
        if stick == Vec2::ZERO && self.vel.length() < 0.02 {
            self.vel = Vec2::ZERO;
        }
        if self.vel == Vec2::ZERO && self.afloat && !self.flying {
            return;
        }
        self.afloat = false;
        let was = p;
        let mut step = self.vel * dt;
        // too steep or too deep: slide along instead
        let n = land.normal(p + step.normalize_or_zero() * 0.35);
        let up = -vec2(n.x, n.z).normalize_or_zero();
        let next = land.at(p + step.normalize_or_zero() * 0.4);
        let climb = step.dot(up);
        if !self.flying && ((n.y < 0.72 && climb > 0.0) || (next < wade && next < ground)) {
            step -= up * climb;
        }
        p += step;
        let above = self.flying && self.height > ground + 6.0;
        for q in land.posts.iter().filter(|_| !above) {
            let d = p - vec2(q.x, q.y);
            let r = q.z + 0.28;
            if d.length_squared() < r * r {
                p = vec2(q.x, q.y) + d.normalize_or(Vec2::Y) * r;
            }
        }
        // a visitor who comes down from a view out at sea is led back in, not put there
        let room = if self.flying { 40.0 } else { 0.0 };
        let inside = p.clamp(vec2(-52.0, -20.0 - room), vec2(56.0, 58.0));
        p = inside + (p - inside) * (-dt * 3.0).exp();
        let went = p.distance(was);
        let ground = land.at(p);
        // settle onto the feet, softly when coming down from a high view
        let rest = ground.max(wade - 0.05) + EYE;
        if self.flying {
            self.soar(input, rest, dt);
            cam.pos = vec3(p.x, self.height, p.y);
            return;
        }
        let k = 1.0 - (-dt * if (self.height - rest).abs() > 1.0 { 3.0 } else { 9.0 }).exp();
        self.height += (rest - self.height) * k;
        self.walked += went;
        let stride = if input.run { 1.05 } else { 0.72 };
        let bob = if self.calm {
            0.0
        } else {
            (self.walked / stride * std::f32::consts::PI).sin().abs() * 0.028 * (went / dt.max(1e-3) / 2.3).min(1.0)
        };
        cam.pos = vec3(p.x, self.height + bob, p.y);
        let feet = (self.height - rest).abs() < 0.25;
        if !feet {
            return;
        }
        let dir = self.vel.normalize_or(Vec2::Y);
        if ground < 0.0 {
            // wading pushes the water aside
            water.brush = Brush { amount: 0.10 * (went / dt.max(1e-3)).min(3.0), radius: 0.42, pos: p, vel: self.vel };
        }
        while self.walked > stride {
            self.walked -= stride;
            self.left = !self.left;
            if ground > -0.15 {
                let side = vec2(-dir.y, dir.x) * if self.left { -0.10 } else { 0.10 };
                let depth = mix(0.026, 0.046, smooth(0.35, 0.9, ground));
                water.pending.push(Press { pos: p + side, dir, radius: 0.0, depth });
            }
        }
    }

    /// Up and down in the air, never lower than standing on the ground. Coming down to it ends the flight.
    fn soar(&mut self, input: &Input, rest: f32, dt: f32) {
        let want = input.rise.clamp(-1.0, 1.0) * soaring(input.run) * 0.7;
        self.lift += (want - self.lift) * (1.0 - (-dt * 6.0).exp());
        self.height = (self.height + self.lift * dt).min(CEILING);
        if self.height <= rest {
            self.height = rest + (self.height - rest) * (-dt * 9.0).exp();
            self.flying = input.rise > 0.0 || self.lift > 0.0;
        }
    }

    /// Where a ray from the eye meets the scene, and whether that is water.
    fn reach(&self, cam: &Camera, aspect: f32, at: Vec2, land: &Terrain) -> Option<(Vec3, bool)> {
        let d = ray(cam, aspect, at);
        let mut a = 0.0f32;
        let level = 0.08;
        for i in 0..200 {
            let b = a + 0.12 + a * 0.035;
            let p = cam.pos + d * b;
            let g = land.at(vec2(p.x, p.z));
            if p.y < g.max(level) {
                let wet = g < level;
                let (mut lo, mut hi) = (a, b);
                for _ in 0..10 {
                    let m = 0.5 * (lo + hi);
                    let q = cam.pos + d * m;
                    if q.y < land.at(vec2(q.x, q.z)).max(level) { hi = m } else { lo = m }
                }
                return Some((cam.pos + d * hi, wet));
            }
            if i > 20 && d.y > 0.0 || b > 70.0 {
                return None;
            }
            a = b;
        }
        None
    }

    /// Whether the pointer is over a ball around `c`, close enough to touch.
    pub fn points_at(&self, cam: &Camera, aspect: f32, at: Vec2, c: Vec3, radius: f32) -> bool {
        let to = c - cam.pos;
        let along = to.dot(ray(cam, aspect, at));
        (0.0..16.0).contains(&along) && (to - ray(cam, aspect, at) * along).length() < radius.max(along * 0.02)
    }

    fn hand(&mut self, input: &Input, dt: f32, cam: &Camera, aspect: f32, land: &Terrain, water: &mut Water) {
        let hit = input.pointer.and_then(|p| self.reach(cam, aspect, p, land));
        self.splash = (self.splash - dt).max(0.0);
        if let (Some((p, true)), true) = (hit, input.tap) {
            self.splash = 0.10;
            self.splash_at = vec2(p.x, p.z);
        }
        if let (Some((p, false)), true) = (hit, input.tap) {
            water.pending.push(Press { pos: vec2(p.x, p.z), dir: Vec2::Y, radius: 0.068, depth: 0.044 });
        }
        let walking = water.brush.amount > 0.0;
        if self.splash > 0.0 {
            water.brush = Brush { amount: 0.55, radius: 0.55, pos: self.splash_at, vel: Vec2::ZERO };
        } else if let (Some((p, true)), Some((q, true))) = (hit, self.touched) {
            let v = (vec2(p.x - q.x, p.z - q.z) / dt.max(1e-3)).clamp_length_max(4.0);
            let near = smooth(60.0, 25.0, p.distance(cam.pos));
            let amount = if input.touch { 0.30 } else { 0.05 } * near;
            if v.length() > 0.05 && !(walking && !input.touch) {
                water.brush = Brush { amount: amount * (v.length() * 0.6).min(1.0), radius: 0.5, pos: vec2(p.x, p.z), vel: v };
            }
        } else if let (Some((p, false)), Some((q, false)), true) = (hit, self.touched, input.touch) {
            // draw a furrow, evenly however fast the pointer moves
            let (a, b) = (vec2(q.x, q.z), vec2(p.x, p.z));
            let n = ((a.distance(b) / 0.035).ceil() as usize).clamp(1, 14);
            if a.distance(b) < 0.012 {
                return; // keep the anchor until the pointer has moved
            }
            if p.distance(cam.pos) < 24.0 {
                for i in 1..=n {
                    let c = a.lerp(b, i as f32 / n as f32);
                    water.pending.push(Press { pos: c, dir: b - a, radius: 0.060, depth: 0.044 });
                }
            }
        }
        self.touched = hit;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_visitor_flies_up_stays_there_and_lands_on_the_feet() {
        let mut v = Visitor::new(&Camera::new(vec3(0.0, 3.0, 10.0), 0.0, 0.0, 55.0));
        let mut fly = |rise: f32, seconds: f32| {
            v.flying |= rise != 0.0;
            for _ in 0..(seconds * 60.0) as usize {
                if v.flying {
                    v.soar(&Input { rise, ..Default::default() }, 3.0, 1.0 / 60.0);
                }
            }
            (v.height, v.flying)
        };
        let (high, _) = fly(1.0, 2.0);
        assert!((8.0..11.0).contains(&high), "{high}");
        let (rest, _) = fly(0.0, 2.0);
        assert!(rest - high < 1.0);
        assert_eq!(fly(0.0, 1.0), fly(0.0, 0.0));
        assert_eq!(fly(1.0, 60.0), (CEILING, true));
        let (low, flying) = fly(-1.0, 60.0);
        assert!((2.9..=3.0).contains(&low) && !flying, "{low}");
    }
}
