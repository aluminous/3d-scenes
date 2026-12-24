//! Nets drawn tight over a solid. Rings of rays run outward from its inside, and each ends at the skin.

use super::hold::Hold;
use super::net::{Detail, Draft, Point};
use super::paint::{Look, Paint};
use super::solid::Solid;
use crate::math::{TAU, Vec2, Vec3, lerp, round, sat, unit, v3};

/// Rays that start at one point and spread all round.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub from: Vec3,
    /// How far they run at the most.
    pub reach: f64,
    /// How far they are lifted out of the plane of the ring, in radians, and how much more in front.
    pub lift: f64,
    pub front: f64,
    /// How far below the skin their points are. This makes the inside of an edge.
    pub inset: f64,
}

pub const fn ring(from: Vec3, reach: f64) -> Ring {
    Ring { from, reach, lift: 0., front: 0., inset: 0. }
}

impl Ring {
    pub const fn lift(self, lift: f64) -> Self {
        Self { lift, ..self }
    }

    pub const fn front(self, front: f64) -> Self {
        Self { front, ..self }
    }

    pub const fn inset(self, inset: f64) -> Self {
        Self { inset, ..self }
    }
}

/// Which open ends of a net are closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    None,
    Last,
    Both,
}

/// How a net is drawn over a solid. Start from `Wrap::new`.
#[derive(Clone, Copy)]
pub struct Wrap<'a> {
    /// How many points there are in a ring.
    pub around: usize,
    pub paint: Paint,
    pub hold: &'a dyn Fn(Vec3) -> Hold,
    /// The plane of the rings. The rays go round from `x` to `z`.
    pub x: Vec3,
    pub z: Vec3,
    /// The angle of a ray in radians, by its share of the way round.
    pub spread: fn(f64) -> f64,
    /// The solid is one of a pair that has grown together, and the net stops at the middle of the body.
    pub half: bool,
    pub cap: Cap,
    /// What keeps light away.
    pub shade: Option<&'a dyn Solid>,
    /// See [`Point::bend`].
    pub bend: Option<&'a dyn Fn(Vec3) -> f64>,
    /// How far a point is pulled below the skin.
    pub sink: Option<&'a dyn Fn(&Hold) -> f64>,
}

impl<'a> Wrap<'a> {
    pub fn new(around: usize, paint: Paint, hold: &'a dyn Fn(Vec3) -> Hold) -> Self {
        Self {
            around,
            paint,
            hold,
            x: Vec3::X,
            z: Vec3::Z,
            spread: |t| t * TAU,
            half: false,
            cap: Cap::None,
            shade: None,
            bend: None,
            sink: None,
        }
    }

    pub fn draw(&self, draft: &mut Draft, solid: &dyn Solid, rings: &[Ring]) {
        if draft.detail == Detail::Sparse {
            let around = (round(self.around as f64 * 0.62) as usize).max(4);
            Self { around, ..*self }.draw_all(draft, solid, &sparse(rings));
        } else {
            self.draw_all(draft, solid, rings);
        }
    }

    fn draw_all(&self, draft: &mut Draft, solid: &dyn Solid, rings: &[Ring]) {
        let ways: Vec<Vec2> =
            (0..self.around).map(|j| Vec2::from_angle((self.spread)(j as f64 / self.around as f64))).collect();
        let first = draft.next();
        let mut along = 0.;
        let mut before = rings[0].from;
        for ring in rings {
            along += ring.from.distance(before);
            before = ring.from;
            self.draw_ring(draft, solid, ring, &ways, along);
        }
        draft.weave(first, rings.len(), self.around + 1, false);
        self.draw_caps(draft, first, rings, along);
    }

    fn draw_ring(&self, draft: &mut Draft, solid: &dyn Solid, ring: &Ring, ways: &[Vec2], along: f64) {
        let start = solid.distance(ring.from);
        let mut round = 0.;
        let mut before = None;
        let mut first = None;
        for &way in ways {
            let (skin, point) = self.touch(solid, ring, start, way);
            round += before.map_or(0., |before| skin.distance(before));
            before = Some(point.at);
            first = first.or(Some((skin, point)));
            draft.point(&Point { uv: [round, along], ..point }, self.paint);
        }
        // the ring ends where it began, but the way round goes on
        if let (Some((skin, point)), Some(before)) = (first, before) {
            draft.point(&Point { uv: [round + skin.distance(before), along], ..point }, self.paint);
        }
    }

    /// Where a ray comes out of the solid, and the point of the net there, which may lie deeper. `start`: how far the
    /// start of the ray is outside.
    fn touch(&self, solid: &dyn Solid, ring: &Ring, start: f64, way: Vec2) -> (Vec3, Point) {
        let way = self.ray(ring, way);
        let reach = self.reach(ring, way);
        let far = (cast(solid, ring.from, way, start, reach) - ring.inset).max(0.);
        let skin = ring.from + way * far;
        let out = if far <= 0. || far >= reach { way } else { slope(solid, skin) };
        let inside = ring.inset != 0.;
        let normal = if inside { -out } else { out };

        let mut open = self.shade.map_or(1., |shade| openness(shade, skin, normal));
        if matches!(self.paint.look, Look::Skin(_)) {
            open = lerp(1., open, 0.52);
        } else if inside {
            open *= 0.35;
        }

        let hold = (self.hold)(skin);
        let bend = self.bend.map_or(0., |bend| bend(skin));
        let sink = self.sink.map_or(0., |sink| sink(&hold).max(0.));
        (skin, Point { at: skin - out * sink, normal, open, uv: [0.; 2], hold, bend })
    }

    /// The direction of a ray, one long.
    fn ray(&self, ring: &Ring, way: Vec2) -> Vec3 {
        let front = way.y.max(0.);
        let (sin, cos) = (ring.lift + ring.front * front * front).sin_cos();
        (self.x * way.x + self.z * way.y) * cos + self.z.cross(self.x) * sin
    }

    fn reach(&self, ring: &Ring, way: Vec3) -> f64 {
        if self.half && ring.from.x * way.x < -1e-5 {
            let middle = (ring.from.x.abs() - 0.0004) / way.x.abs();
            ring.reach.min(middle.max(0.002))
        } else {
            ring.reach
        }
    }

    fn draw_caps(&self, draft: &mut Draft, first: u32, rings: &[Ring], along: f64) {
        let last = rings.len() - 1;
        let up = self.z.cross(self.x);
        // the way that the net goes on beyond its last ring
        let on = if up.dot(rings[last].from - rings[0].from) < 0. { -up } else { up };
        if self.cap == Cap::Both {
            self.draw_cap(draft, first, -on, along);
        }
        if self.cap != Cap::None {
            self.draw_cap(draft, first + (last * (self.around + 1)) as u32, on, along);
        }
    }

    /// Closes the ring whose first point is `first`, with a point in its middle.
    fn draw_cap(&self, draft: &mut Draft, first: u32, normal: Vec3, along: f64) {
        let at = (0..self.around as u32).map(|j| draft.at(first + j)).sum::<Vec3>() / self.around as f64;
        let middle = draft.next();
        draft.point(&Point { at, normal, open: 0.9, uv: [0., along], hold: (self.hold)(at), bend: 0. }, self.paint);
        for j in first..first + self.around as u32 {
            draft.triangle([j, j + 1, middle]);
        }
    }
}

/// Every second ring, and the last one. Of three rings or fewer all are kept.
fn sparse(rings: &[Ring]) -> Vec<Ring> {
    let last = rings.len() - 1;
    let step = if rings.len() > 3 { 2 } else { 1 };
    rings.iter().enumerate().filter(|&(i, _)| i % step == 0 || i == last).map(|(_, &r)| r).collect()
}

/// How far a ray from inside a solid runs before it comes out. `start`: how far its start is outside. If that is not
/// below zero, the ray does not run at all.
fn cast(solid: &dyn Solid, from: Vec3, way: Vec3, start: f64, reach: f64) -> f64 {
    if start >= 0. {
        return 0.;
    }
    let out = |t: f64| solid.distance(from + way * t);
    // the last two places looked at, and how far they are outside
    let (mut t0, mut d0) = (0., start);
    let (mut t1, mut d1) = (t0, d0);
    while d1 < 0. {
        if t1 >= reach {
            return reach;
        }
        (t0, d0) = (t1, d1);
        t1 = (t0 + (-d0 * 0.85).max(0.0025)).min(reach);
        d1 = out(t1);
    }
    // The skin is between them. A straight line tells where it should be, again and again until it is hit. An end that
    // stays a second time counts half, or the other one would only creep up to the skin.
    let (mut t, mut before) = (t1, 0.);
    for _ in 0..20 {
        t = lerp(t0, t1, d0 / (d0 - d1));
        let d = out(t);
        if d.abs() < 1e-7 {
            break;
        }
        if d < 0. {
            (t0, d0) = (t, d);
            if before < 0. {
                d1 /= 2.;
            }
        } else {
            (t1, d1) = (t, d);
            if before > 0. {
                d0 /= 2.;
            }
        }
        before = d;
    }
    t
}

/// Which way the skin faces at a point of it.
pub fn slope(solid: &dyn Solid, p: Vec3) -> Vec3 {
    const E: f64 = 0.004;
    let out = |x: f64, y: f64, z: f64| solid.distance(p + v3(x, y, z));
    let (a, b, c, d) = (out(E, -E, -E), out(-E, -E, E), out(-E, E, -E), out(E, E, E));
    unit(v3(a - b - c + d, -a - b + c + d, -a + b - c + d))
}

/// How open to the light a point is: less if something is near in front of it.
fn openness(shade: &dyn Solid, at: Vec3, normal: Vec3) -> f64 {
    /// How far from the skin to look, and how much it matters there.
    const LOOK: [[f64; 2]; 3] = [[0.018, 0.9], [0.05, 0.75], [0.11, 0.5]];
    let dark: f64 = LOOK.iter().map(|&[h, weight]| weight * sat((h - shade.at(at + normal * h, h)) / h)).sum();
    (1. - dark * 0.62).max(0.12)
}
