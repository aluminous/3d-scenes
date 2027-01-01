//! The bicycle: one leans at the fence, and one rolls along under the visitor. It stands along x with its right side to z,
//! on the ground, its middle between the wheels.

use crate::land::curve;
use crate::mesh::{Copy, Instance, Mesh, Part};
use crate::noise::mix;
use crate::props::{Paint, bar, coat, ring, still};
use crate::sight::Sight;
use crate::stage::{Lists, Stage};
use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};
use wgpu::{Buffer, Queue};

/// Radius of a wheel, and from one to the other.
pub const WHEEL: f32 = 0.345;
pub const BASE: f32 = 1.08;
const REAR: Vec3 = vec3(-0.5 * BASE, WHEEL, 0.0);
const FRONT: Vec3 = vec3(0.5 * BASE, WHEEL, 0.0);
/// The tube in which the fork turns, from above and from below.
const HEAD: Vec3 = vec3(0.345, 0.86, 0.0);
const NECK: Vec3 = vec3(0.395, 0.665, 0.0);
const CRANK: Vec3 = vec3(-0.10, 0.285, 0.0);
const SEAT: Vec3 = vec3(-0.25, 0.80, 0.0);
/// Where the stand folds.
const HINGE: Vec3 = vec3(-0.40, 0.31, -0.06);

/// How the bicycle stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// On the ground between the wheels.
    pub at: Vec3,
    /// Which way it goes, level.
    pub dir: Vec2,
    /// Uphill, over to the right, and the front wheel to the right, as angles.
    pub climb: f32,
    pub lean: f32,
    pub steer: f32,
    /// Metres that it has rolled, going round at [`Pose::ROLLED`].
    pub rolled: f32,
    /// On its stand.
    pub parked: bool,
}

impl Pose {
    /// The wheels have turned a whole number of times by then.
    pub const ROLLED: f32 = 100.0 * TAU * WHEEL;

    /// Where each of its [`PARTS`] is.
    fn parts(&self) -> [Mat4; PARTS] {
        let turn =
            |at: Vec3, axis: Vec3, by: f32| Mat4::from_translation(at) * Mat4::from_axis_angle(axis, by) * Mat4::from_translation(-at);
        let whole = Mat4::from_translation(self.at)
            * Mat4::from_rotation_y((-self.dir.y).atan2(self.dir.x))
            * Mat4::from_rotation_z(self.climb)
            * Mat4::from_rotation_x(self.lean);
        let fork = whole * turn(HEAD, (HEAD - NECK).normalize(), -self.steer);
        let spin = -self.rolled / WHEEL;
        [
            whole,
            fork,
            fork * turn(FRONT, Vec3::Z, spin),
            whole * turn(REAR, Vec3::Z, spin),
            whole * turn(HINGE, Vec3::Z, if self.parked { 0.0 } else { -1.75 }),
        ]
    }
}

/// How finely it is made: sides of a bar, and pieces of a wheel.
#[derive(Clone, Copy, PartialEq)]
pub struct Detail {
    sides: usize,
    round: usize,
}
/// Right before the eye, a few steps away, and beyond.
const CLOSE: Detail = Detail { sides: 14, round: 80 };
pub const FINE: Detail = Detail { sides: 9, round: 40 };
pub const COARSE: Detail = Detail { sides: 5, round: 16 };

/// A bend through all points.
fn bent(points: &[Vec3], d: Detail) -> Vec<Vec3> {
    let p: Vec<[f32; 3]> = points.iter().map(|p| p.to_array()).collect();
    let steps = (d.sides / 2).max(1);
    let mut out: Vec<Vec3> =
        (0..p.len() - 1).flat_map(|i| (0..steps).map(move |k| (i, k as f32 / steps as f32))).map(|(i, t)| curve(&p, i, t).into()).collect();
    out.push(points[points.len() - 1]);
    out
}

/// Something turned on a lathe: how far along `axis` from `at`, and how wide there.
fn lathe(at: Vec3, axis: Vec3, shape: &[(f32, f32)], sides: usize, paint: Paint) -> Mesh {
    let mut m = Mesh::default();
    let q = Quat::from_rotation_arc(Vec3::Y, axis.normalize());
    let mut last: Option<u32> = None;
    for (i, (h, r)) in shape.iter().enumerate() {
        let (a, b) = (shape[i.saturating_sub(1)], shape[(i + 1).min(shape.len() - 1)]);
        let slope = vec2(b.0 - a.0, b.1 - a.1).normalize_or(Vec2::X);
        let first = m.verts.len() as u32;
        for k in 0..=sides {
            let (s, c) = (k as f32 / sides as f32 * TAU).sin_cos();
            let n = vec3(c * slope.x, -slope.y, s * slope.x);
            m.put(at + q * vec3(c * r, *h, s * r), q * n, 0.0, Vec2::ZERO, still(1.0, 0));
        }
        if let Some(b) = last {
            (0..sides as u32).for_each(|k| m.quad(Part::Solid, b + k, first + k, b + k + 1, first + k + 1));
        }
        last = Some(first);
    }
    coat(m, paint)
}

fn all(parts: Vec<Mesh>) -> Mesh {
    let mut m = Mesh::default();
    parts.iter().for_each(|p| m.add(p, Quat::IDENTITY, 1.0, Vec3::ZERO));
    m
}

fn wheel(hub: Vec3, d: Detail) -> Mesh {
    let mut parts = vec![
        ring(hub, WHEEL - 0.016, 0.016, d.round, d.sides.min(10), Paint::Rubber),
        ring(hub, WHEEL - 0.036, 0.009, d.round, d.sides.min(10), Paint::Chrome),
    ];
    if d == COARSE {
        return all(parts);
    }
    let z = Vec3::Z;
    let half = [(0.0, 0.006), (0.004, 0.021), (0.010, 0.021), (0.014, 0.015), (0.045, 0.013), (0.052, 0.009), (0.056, 0.0)];
    for s in [-1.0, 1.0] {
        parts.push(lathe(hub + z * 0.0, z * s, &[(0.0, 0.013), (0.022, 0.013)], d.sides, Paint::Chrome));
        parts.push(lathe(hub + z * s * 0.022, z * s, &half, d.sides, Paint::Chrome));
    }
    for i in 0..32 {
        let a = i as f32 / 32.0 * TAU;
        let side = if i % 2 == 0 { 0.028 } else { -0.028 };
        let lean = if i % 4 < 2 { 0.35 } else { -0.35 };
        let p = |a: f32, r: f32| hub + vec3(a.cos() * r, a.sin() * r, 0.0);
        parts.push(bar(&[p(a + lean, 0.018) + z * side, p(a, WHEEL - 0.040)], 0.0011, 3, Paint::Chrome));
    }
    // a reflector and the valve
    let p = |r: f32, z: f32| hub + vec3(0.10 * r, r, z);
    parts.push(bar(&[p(0.17, 0.010), p(0.23, 0.007)], 0.012, 4, Paint::White));
    parts.push(bar(&[hub + vec3(WHEEL - 0.045, 0.0, 0.0), hub + vec3(WHEEL - 0.080, 0.0, 0.0)], 0.003, 5, Paint::Steel));
    all(parts)
}

/// A strip of sheet metal round a wheel, from one angle to another.
fn mudguard(hub: Vec3, from: f32, to: f32, d: Detail) -> Mesh {
    let n = d.round / 2;
    let mut m = Mesh::default();
    let across = [(-0.030, -0.008, 0.95), (-0.018, 0.0, 0.40), (0.0, 0.003, 0.0), (0.018, 0.0, -0.40), (0.030, -0.008, -0.95)];
    // from outside, and from inside
    for (s, off, ao) in [(1.0, 0.0, 1.0), (-1.0, -0.0015, 0.5)] {
        let mut last: Option<u32> = None;
        for k in 0..=n {
            let a = mix(from, to, k as f32 / n as f32);
            let up = vec3(a.cos(), a.sin(), 0.0);
            let first = m.verts.len() as u32;
            for (z, h, tilt) in across {
                let out = (up - Vec3::Z * tilt) * s;
                m.put(hub + up * (WHEEL + 0.020 + h + off) + Vec3::Z * z, out, 0.0, Vec2::ZERO, still(ao, 0));
            }
            if let Some(b) = last {
                for j in 0..across.len() as u32 - 1 {
                    let (p, q) = if s > 0.0 { (first, b) } else { (b, first) };
                    m.quad(Part::Solid, q + j, p + j, q + j + 1, p + j + 1);
                }
            }
            last = Some(first);
        }
    }
    coat(m, Paint::Celeste)
}

/// What neither steers nor rolls: the frame, the saddle and the drive. One pedal is in front, as when one lets it roll.
fn frame(d: Detail) -> Mesh {
    let (z, c, n) = (Vec3::Z, Paint::Celeste, d.sides);
    let mut m = vec![
        bar(&[CRANK, SEAT], 0.0150, n, c),
        bar(&[SEAT + vec3(0.012, -0.045, 0.0), HEAD + vec3(0.008, -0.03, 0.0)], 0.0135, n, c),
        bar(&[CRANK, NECK], 0.0155, n, c),
        bar(&[HEAD, NECK], 0.0185, n, c),
        bar(&[SEAT, SEAT + vec3(-0.032, 0.115, 0.0)], 0.0115, n, Paint::Chrome),
        mudguard(REAR, 0.10, PI + 0.35, d),
        // chain wheel, chain and sprocket
        ring(CRANK + z * 0.045, 0.088, 0.005, 20.max(d.round / 2), 4, Paint::Chrome),
        bar(&[CRANK + vec3(0.0, 0.092, 0.045), REAR + vec3(0.0, 0.035, 0.045)], 0.004, 4, Paint::Steel),
        bar(&[CRANK + vec3(0.0, -0.092, 0.045), REAR + vec3(0.0, -0.035, 0.045)], 0.004, 4, Paint::Steel),
        ring(REAR + z * 0.045, 0.036, 0.006, 12, 4, Paint::Steel),
        bar(&[CRANK - z * 0.065, CRANK + z * 0.065], 0.012, n, Paint::Chrome),
    ];
    for s in [-1.0, 1.0] {
        m.push(bar(&[CRANK + z * s * 0.03, REAR + z * s * 0.052], 0.0085, n, c));
        m.push(bar(&[SEAT + vec3(0.0, -0.06, s * 0.012), REAR + z * s * 0.052], 0.0075, n, c));
        // pedals
        let arm = vec3(0.163, -0.018, 0.0) * s;
        let foot = CRANK + arm;
        m.push(bar(&[CRANK + z * s * 0.065, foot + z * s * 0.075], 0.0085, n, Paint::Chrome));
        m.push(bar(&[foot + z * s * 0.070, foot + z * s * 0.180], 0.007, n, Paint::Steel));
        for x in [-0.030, 0.030] {
            m.push(bar(&[foot + vec3(x, 0.0, s * 0.088), foot + vec3(x, 0.0, s * 0.178)], 0.012, 6, Paint::Rubber));
        }
    }
    // saddle
    let mut saddle = Mesh::default();
    let s = SEAT + vec3(-0.045, 0.145, 0.0);
    let path: Vec<_> = [(-0.135, 0.004), (-0.115, 0.066), (-0.06, 0.078), (0.0, 0.052), (0.06, 0.028), (0.125, 0.020), (0.142, 0.004)]
        .iter()
        .map(|(x, r)| (s + vec3(*x, 0.0, 0.0), *r))
        .collect();
    saddle.tube(&path, 12, 1.0, 1.0, |a, _, _| if a.cos() < 0.0 { 1.0 } else { 0.9 }, |_| still(1.0, 0));
    for v in &mut saddle.verts {
        v.pos[1] = s.y + (v.pos[1] - s.y) * if v.pos[1] > s.y { 0.42 } else { 0.7 };
    }
    m.push(coat(saddle, Paint::Leather));
    all(m)
}

/// What steers but for the wheel: the fork with its mudguard, the bars and all that hangs on them.
fn fork(d: Detail, with_basket: bool) -> Mesh {
    let (z, c, n) = (Vec3::Z, Paint::Celeste, d.sides);
    // the bars are clamped here
    let mid = HEAD + vec3(-0.012, 0.150, 0.0);
    let stem = HEAD + vec3(-0.034, 0.135, 0.0);
    let mut m = vec![
        bar(&[NECK - z * 0.045, NECK + z * 0.045], 0.013, n, c),
        bar(&[HEAD, stem], 0.0115, n, Paint::Chrome),
        mudguard(FRONT, 1.15, PI + 0.55, d),
    ];
    for s in [-1.0, 1.0] {
        let leg = [
            NECK + vec3(0.0, -0.015, s * 0.042),
            NECK + vec3(0.032, -0.12, s * 0.046),
            NECK + vec3(0.088, -0.26, s * 0.046),
            FRONT + z * s * 0.046,
        ];
        m.push(bar(&bent(&leg, d), 0.0095, n, c));
        // the bars sweep back to the grips
        let sweep = [
            mid,
            mid + vec3(0.022, 0.006, s * 0.06),
            mid + vec3(0.038, 0.026, s * 0.13),
            mid + vec3(0.022, 0.044, s * 0.205),
            mid + vec3(-0.050, 0.046, s * 0.258),
            mid + vec3(-0.120, 0.040, s * 0.277),
            mid + vec3(-0.190, 0.033, s * 0.288),
        ];
        m.push(bar(&bent(&sweep, d), 0.0110, n, Paint::Chrome));
        let (a, b) = (mid + vec3(-0.080, 0.0440, s * 0.268), mid + vec3(-0.200, 0.0318, s * 0.2895));
        let long = a.distance(b);
        let mut grip = vec![(-0.002, 0.012), (0.0, 0.0195), (0.006, 0.0205), (0.010, 0.0165)];
        // a hand's ribs
        grip.extend((0..=if d == CLOSE { 24 } else { 4 }).map(|k| {
            let t = k as f32 / if d == CLOSE { 24.0 } else { 4.0 };
            (mix(0.012, long - 0.012, t), 0.0158 + 0.0018 * (t * PI).sin() + if k % 2 == 0 { 0.0 } else { 0.0009 })
        }));
        grip.extend([(long - 0.008, 0.0195), (long - 0.002, 0.0190), (long + 0.003, 0.0120), (long + 0.004, 0.0)]);
        m.push(lathe(a, b - a, &grip, n + 4, Paint::Leather));
        if d == COARSE {
            continue;
        }
        // brake levers with their clamps
        let hold = mid + vec3(-0.052, 0.0455, s * 0.2595);
        m.push(lathe(hold, vec3(-0.9, -0.05, s * 0.25), &[(0.0, 0.011), (0.0, 0.0155), (0.018, 0.0155), (0.018, 0.011)], n, Paint::Chrome));
        let lever = [
            hold + vec3(-0.006, -0.010, s * 0.004),
            hold + vec3(0.004, -0.024, s * 0.030),
            hold + vec3(-0.030, -0.030, s * 0.052),
            hold + vec3(-0.085, -0.032, s * 0.060),
            hold + vec3(-0.140, -0.034, s * 0.066),
        ];
        m.push(bar(&bent(&lever, d), 0.0042, n.min(8), Paint::Chrome));
        // cables: one down to the fork, one to the frame
        let end = if s > 0.0 { NECK + vec3(0.034, -0.010, 0.020) } else { HEAD + vec3(0.024, -0.035, -0.016) };
        let cable = [
            hold + vec3(0.002, -0.018, s * 0.012),
            hold + vec3(0.075, -0.006, -s * 0.030),
            mid + vec3(0.125, 0.005, s * 0.125),
            mid + vec3(0.105, -0.075, s * 0.050),
            end + vec3(0.012, 0.050, s * 0.004),
            end,
        ];
        m.push(bar(&bent(&cable, d), 0.0026, n.min(7), Paint::Rubber));
        // stays of the mudguard
        let rim = |a: f32| FRONT + vec3(a.cos(), a.sin(), 0.0) * (WHEEL + 0.014);
        m.push(bar(&[FRONT + z * s * 0.050, rim(PI + 0.50) + z * s * 0.028], 0.0018, 4, Paint::Chrome));
        m.push(bar(&[FRONT + z * s * 0.050, rim(PI - 0.30) + z * s * 0.028], 0.0018, 4, Paint::Chrome));
    }
    if d != COARSE {
        // the clamp round the bars, and the bolt that holds the stem
        m.push(lathe(
            mid - z * 0.024,
            z,
            &[(0.0, 0.011), (0.0, 0.017), (0.004, 0.0185), (0.044, 0.0185), (0.048, 0.017), (0.048, 0.011)],
            n,
            Paint::Chrome,
        ));
        m.push(bar(&[stem + vec3(-0.004, -0.004, 0.0), mid], 0.0125, n, Paint::Chrome));
        m.push(lathe(stem, vec3(-0.25, 1.0, 0.0), &[(-0.002, 0.0135), (0.006, 0.0135), (0.009, 0.0105), (0.010, 0.0)], n, Paint::Chrome));
        m.push(lathe(
            HEAD,
            HEAD - NECK,
            &[(-0.004, 0.0185), (-0.002, 0.0225), (0.010, 0.0225), (0.014, 0.0175), (0.022, 0.0120)],
            n,
            Paint::Chrome,
        ));
        // a bell for the left thumb
        let bell = mid + vec3(0.012, 0.050, -0.212);
        m.push(bar(&[bell - Vec3::Y * 0.006, bell + Vec3::Y * 0.006], 0.012, n, Paint::Steel));
        let dome: Vec<_> = (0..=8).map(|k| (k as f32 / 8.0 * PI * 0.5).sin_cos()).map(|(s, c)| (0.010 + 0.020 * s, 0.026 * c)).collect();
        m.push(lathe(bell, vec3(0.1, 1.0, 0.1), &[&[(0.012, 0.022), (0.009, 0.0268)][..], &dome].concat(), n + 6, Paint::Chrome));
        m.push(bar(&bent(&[bell, bell + vec3(-0.022, 0.004, 0.004), bell + vec3(-0.036, 0.006, 0.008)], d), 0.0032, 6, Paint::Steel));
    }
    if with_basket {
        m.push(basket(d));
    }
    // the lamp
    let lamp = if with_basket { HEAD + vec3(0.265, -0.115, 0.0) } else { HEAD + vec3(0.075, -0.005, 0.0) };
    m.push(bar(&[lamp + vec3(0.0, -0.020, 0.0), NECK + vec3(0.02, 0.04, 0.0)], 0.0045, 6, Paint::Chrome));
    let shell =
        [(0.0, 0.0), (0.004, 0.012), (0.014, 0.022), (0.030, 0.030), (0.052, 0.0345), (0.066, 0.0355), (0.068, 0.0365), (0.072, 0.0350)];
    m.push(lathe(lamp, vec3(1.0, -0.12, 0.0), &shell, n + 6, Paint::Chrome));
    m.push(lathe(
        lamp + vec3(0.071, -0.0085, 0.0),
        vec3(1.0, -0.12, 0.0),
        &[(-0.002, 0.0350), (0.004, 0.022), (0.006, 0.0)],
        n + 6,
        Paint::White,
    ));
    all(m)
}

/// A wicker basket before the bars.
fn basket(d: Detail) -> Mesh {
    let b = HEAD + vec3(0.215, 0.02, 0.0);
    // a rounded box
    let at = |a: f32, x: f32, w: f32, y: f32| {
        let q = vec2(a.cos(), a.sin());
        let k = (q.x.powi(4) + q.y.powi(4)).powf(-0.25);
        b + vec3(q.x * k * x, y, q.y * k * w)
    };
    let round = |k: usize| k as f32 / 20.0 * TAU;
    let mut m = vec![];
    for row in 0..5 {
        let t = row as f32 / 4.0;
        let rim: Vec<_> = (0..=20).map(|k| at(round(k), mix(0.095, 0.130, t), mix(0.135, 0.175, t), mix(-0.10, 0.11, t))).collect();
        m.push(bar(&rim, if row == 4 { 0.011 } else { 0.0065 }, 5, Paint::Wicker));
    }
    if d != COARSE {
        for k in 0..20 {
            m.push(bar(&[at(round(k), 0.095, 0.135, -0.10), at(round(k), 0.130, 0.175, 0.11)], 0.0055, 4, Paint::Wicker));
        }
    }
    all(m)
}

/// Folds up beside the rear wheel.
fn stand(d: Detail) -> Mesh {
    all(vec![
        bar(&[HINGE + Vec3::Z * 0.03, HINGE - Vec3::Z * 0.015], 0.010, d.sides, Paint::Steel),
        bar(&[HINGE, vec3(-0.415, 0.02, -0.165), vec3(-0.400, 0.008, -0.175)], 0.0075, d.sides, Paint::Steel),
    ])
}

/// All of it in one piece, with a basket, for one that stands somewhere.
pub fn parked(d: Detail) -> Mesh {
    all(vec![frame(d), fork(d, true), wheel(FRONT, d), wheel(REAR, d)])
}

/// The frame, the fork, the wheels in front and behind, the stand.
const PARTS: usize = 5;
/// Places that each part takes among the copies: its own, and three for where it is now and was a frame ago.
const PLACES: u32 = 4;

/// The one that can be ridden. Its parts lie at the end of the buffer of copies, with a matrix each.
pub struct Bike {
    kinds: [u16; PARTS],
    first: u32,
    was: Option<[Mat4; PARTS]>,
    at: Vec3,
}

impl Bike {
    /// Room that it needs among the copies.
    pub const ROOM: usize = PARTS * PLACES as usize;

    pub fn meshes(stage: &mut Stage) -> [u16; PARTS] {
        let mut kind = |make: &dyn Fn(Detail) -> Mesh| {
            stage.kind(vec![(make(CLOSE), 5.0), (make(FINE), 24.0), (make(COARSE), 130.0), (Mesh::default(), 1e9)])
        };
        [kind(&frame), kind(&|d| fork(d, false)), kind(&|d| wheel(FRONT, d)), kind(&|d| wheel(REAR, d)), kind(&stand)]
    }

    pub fn new(kinds: [u16; PARTS], first: usize) -> Self {
        Self { kinds, first: first as u32, was: None, at: Vec3::ZERO }
    }

    /// Puts it where it is now. `cut`: nobody saw where it was before.
    pub fn put(&mut self, pose: Option<&Pose>, cut: bool, queue: &Queue, copies: &Buffer) {
        let Some(pose) = pose else {
            self.was = None;
            return;
        };
        let now = pose.parts();
        let was = self.was.filter(|_| !cut).unwrap_or(now);
        let all: Vec<Instance> = now
            .iter()
            .zip(&was)
            .flat_map(|(now, was)| {
                let own = Copy { pos: pose.at, give: 0.0, reach: 6, ..Copy::default() }.pack();
                // three rows of each matrix, two to a place
                let rows = |m: &Mat4| [m.row(0), m.row(1), m.row(2)];
                let [a, b, c] = rows(now);
                let [d, e, f] = rows(was);
                let pair = |a: glam::Vec4, b: glam::Vec4| bytemuck::cast([a.to_array(), b.to_array()]);
                [own, pair(a, b), pair(c, d), pair(e, f)]
            })
            .collect();
        queue.write_buffer(copies, self.first as u64 * 32, bytemuck::cast_slice(&all));
        (self.was, self.at) = (Some(now), pose.at);
    }

    /// Lists it in a view that sees it.
    pub fn list(&self, eye: Vec3, sight: &Sight, lists: &mut Lists) {
        let mid = self.at + Vec3::Y * 0.55;
        if self.was.is_none() || !sight.sees_ball(mid, 1.2) {
            return;
        }
        for (k, kind) in self.kinds.iter().enumerate() {
            let i = self.first + k as u32 * PLACES;
            lists.run(*kind, i..i + 1, mid.distance(eye), 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheels_stand_on_the_ground_and_roll_the_way_it_goes() {
        let pose = Pose { at: vec3(3.0, 2.0, 5.0), dir: vec2(0.6, -0.8), climb: 0.1, lean: 0.0, steer: 0.0, rolled: 0.0, parked: false };
        let on = |p: &Pose, k: usize, v: Vec3| p.parts()[k].transform_point3(v);
        let mid = (on(&pose, 2, FRONT) + on(&pose, 3, REAR)) * 0.5;
        assert!(mid.distance(pose.at) - WHEEL < 1e-4);
        // uphill the front wheel is higher, and ahead
        let along = on(&pose, 2, FRONT) - on(&pose, 3, REAR);
        assert!(along.y > 0.1 && vec2(along.x, along.z).normalize().dot(pose.dir) > 0.999);
        // what is on top of a wheel moves on, and steering to the right turns the wheel to the right
        let top = FRONT + Vec3::Y * WHEEL;
        let later = Pose { rolled: 0.05, ..pose };
        assert!((on(&later, 2, top) - on(&pose, 2, top)).dot(along) > 0.0);
        let right = vec3(-pose.dir.y, 0.0, pose.dir.x);
        let tip = FRONT + Vec3::X * WHEEL;
        let turned = Pose { steer: 0.2, ..pose };
        assert!((on(&turned, 2, tip) - on(&pose, 2, tip)).dot(right) > 0.05);
        let leaning = Pose { lean: 0.2, ..pose };
        assert!((on(&leaning, 0, SEAT) - on(&pose, 0, SEAT)).dot(right) > 0.1);
    }
}
