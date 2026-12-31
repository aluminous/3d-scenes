//! Rock that looks out of the sand. It is not part of the land, but bodies with edges, and breaks as sandstone does in the
//! desert. Layers, hard and soft in turn, lie a little tilted. Joints cut each of them into blocks about as wide as the layer
//! is thick, and a younger joint ends where it meets an older one. The soft layers wear away first, until blocks above them
//! lose their hold, fall, and lie in the sand round about. `outcrops.rs` draws them.
//!
//! No two are the same: all of it hangs on one number, and nothing is laid out twice.
//!
//! The pieces of a tableland (`bedrock.rs`) are too large to be a heap of blocks: `walls.rs` makes those.

use crate::crowd;
use crate::drifts::{self, Drifts};
use crate::land::Land;
use crate::lens::{cross, dot, unit, V3};
use crate::walls::{self, Mesa};
use crate::work::{Anywhere, Work};
use std::ops::Range;

/// Where rock is, roughly.
#[derive(Clone, Copy, Debug)]
pub struct Outcrop {
    /// In meters from the corner of the land.
    pub at: [f32; 2],
    /// Which way it runs, in degrees, half its length and half its width.
    pub along: f32,
    pub half: [f32; 2],
    /// The height of its top.
    pub top: f32,
    /// What it is if it is a piece of the tableland.
    pub mesa: Option<Mesa>,
}

pub(crate) fn stir(x: i32, y: i32, k: u32) -> u32 {
    let mut n =
        (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ k.wrapping_mul(0xcb1a_b31f);
    n = (n ^ (n >> 13)).wrapping_mul(0x5bd1_e995);
    n = (n ^ (n >> 15)).wrapping_mul(0x5bd1_e995);
    n ^ (n >> 13)
}

pub(crate) fn hash(x: i32, y: i32, k: u32) -> f32 {
    (stir(x, y, k) & 0xffff) as f32 / 65535.
}

/// Smooth noise from 0 to 1, with one number for every whole x and y.
pub fn noise(x: f32, y: f32, k: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let s = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (s(x - i), s(y - j));
    let (i, j) = (i as i32, j as i32);
    let a = hash(i, j, k) * (1. - u) + hash(i + 1, j, k) * u;
    let b = hash(i, j + 1, k) * (1. - u) + hash(i + 1, j + 1, k) * u;
    a * (1. - v) + b * v
}

impl Outcrop {
    /// Where a point lies in it: along and across, each from -1 to 1. The outline wanders. `n`: its number in the list.
    pub fn place(&self, n: usize, x: f32, y: f32) -> [f32; 2] {
        let k = 100 + n as u32 * 31;
        let wide = self.half[1];
        let dx = x - self.at[0] + (noise(x / wide, y / wide, k) - 0.5) * wide * 1.1;
        let dy = y - self.at[1] + (noise(x / wide, y / wide, k + 1) - 0.5) * wide * 1.1;
        let (s, c) = self.along.to_radians().sin_cos();
        [(dx * c + dy * s) / self.half[0], (dy * c - dx * s) / self.half[1]]
    }
}

pub(crate) struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        let mut dice = Self(seed | 1);
        for _ in 0..4 {
            dice.roll();
        }
        dice
    }
    /// From 0 to 1.
    pub fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    /// From -1 to 1, mostly near 0.
    pub fn odd(&mut self) -> f32 {
        (self.roll() + self.roll() + self.roll()) / 1.5 - 1.
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    /// Any number.
    pub fn stir(&mut self) -> u32 {
        (self.roll() * 16777216.) as u32
    }
}

/// One corner of a triangle.
#[derive(Clone, Copy)]
pub(crate) struct Corner {
    /// Against the middle of everything.
    pub at: V3,
    /// Which way and how far this corner goes out when each face goes out by 1 that can lose chips, divided by 1.75; how much
    /// of the sky is to be seen there.
    pub soft: [i8; 4],
    /// Which way the face looks; how long ago it broke, 0 to 1.
    pub face: [i8; 4],
    /// Which way was up for the block when its layers were laid down; how large it is, in tens of meters.
    pub up: [i8; 4],
    /// A number of its own. The highest two bits: 0 for a block; then the next one says whether it belongs to a wall
    /// (`of_wall`). For a wall itself (`walls.rs`) the highest bits are 1 where thick layers end and thin ones begin, 2 where
    /// thin ones end, and 3 where the pale ones begin; in bits 13 to 28 is how far above the first corner of its triangle that
    /// is (`walls::seam`); and only 13 bits are its own.
    pub own: u32,
    /// Of a wall: how much it is broken into blocks there, 0 to 15, and 16 more if those hide it.
    pub broken: u8,
}

/// The bit in `Corner::own` of a block that belongs to a wall, and without that the one of a stone that lies by itself.
const OF_WALL: u32 = 1 << 29;
const LOOSE: u32 = 1 << 28;

/// The number of a block that belongs to a wall (`crags.rs`): in bits 20 to 25 stands in which of the `WAYS` it comes out of
/// that, in bits 14 to 19 how far it does so, in steps of 8 cm, and in bit 28 whether the layers there are thin.
pub(crate) fn of_wall(own: u32, (way, out): (usize, f32), thin: bool) -> u32 {
    let out = (out / 0.08).ceil().clamp(0., 63.) as u32;
    OF_WALL | u32::from(thin) << 28 | (way as u32) << 20 | out << 14 | own & 0x3fff
}
/// Down, level, and up, and to 16 sides each time.
pub(crate) const WAYS: usize = 48;
pub(crate) fn way(number: usize) -> V3 {
    let (s, c) = ((number % 16) as f32 * std::f32::consts::TAU / 16.).sin_cos();
    unit([c, s, (number / 16) as f32 - 1.])
}

/// The number of a stone that lies by itself: in bits 20 to 27 stands at which distance it is gone, in steps of so many meters.
/// From the farthest on it always stays.
fn loose(own: u32, until: f32) -> u32 {
    // it lies before the rock whose distance counts, and has to be gone in time
    let far = ((until - 12.) / STEP).clamp(1., 255.) as u32;
    LOOSE | far << 20 | own & 0xfffff
}
const STEP: f32 = 8.;

/// At which distance a block has sunk into the wall that it belongs to, or a stone into the sand: `rock.wgsl` does that.
fn gone(own: u32) -> f32 {
    match (own >> 28, own >> 20 & 255) {
        (2 | 3, _) => 85.,
        (1, far) if far < 255 => far as f32 * STEP,
        _ => f32::MAX,
    }
}

pub(crate) fn bytes(v: V3, w: f32) -> [i8; 4] {
    [v[0], v[1], v[2], w].map(|c| (c.clamp(-1., 1.) * 127.).round() as i8)
}

/// A triangle as the graphics card reads it (`rock.wgsl`). What all of it has in common stands there once.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Triangle {
    pub points: [Point; 3],
    pub face: [i8; 4],
    /// For a wall only the first two are part of that way. The others have, four bits for each corner, how much it is broken
    /// there, and then one for each whether blocks hide it.
    pub up: [i8; 4],
    pub own: u32,
    /// How high the corners are above the ground, in halves of a meter; then 1 if all of it is so high up that this will do.
    pub high: [u8; 4],
}

/// A corner without what the whole triangle has.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Point {
    pub at: V3,
    pub soft: [i8; 4],
}

impl Triangle {
    fn new(t: &[Corner], ground: &Raster) -> Self {
        let above = |k: usize| t[k].at[2] - ground.at([t[k].at[0], t[k].at[1]]);
        let halves = |k: usize| (above(k) * 2.).round().clamp(0., 255.) as u8;
        let mut up = t[0].up;
        if t[0].own >> 30 > 0 {
            let bits = (0..3).fold(0u16, |all, k| {
                let b = u16::from(t[k].broken);
                all | (b & 15) << (4 * k) | (b >> 4) << (12 + k)
            });
            [up[2], up[3]] = bits.to_le_bytes().map(|b| b as i8);
        }
        Self {
            points: [0, 1, 2].map(|k| Point { at: t[k].at, soft: t[k].soft }),
            face: t[0].face,
            up,
            own: t[0].own,
            high: [halves(0), halves(1), halves(2), u8::from((0..3).all(|k| above(k) > 4.))],
        }
    }
}

/// Whether nobody ever sees that, as it is under the sand: its corners are deeper than sand can rise between them.
pub(crate) fn buried(t: &[Corner], ground: &Raster) -> bool {
    let long = (0..3)
        .map(|k| (0..3).map(|i| (t[k].at[i] - t[(k + 1) % 3].at[i]).powi(2)).sum::<f32>().sqrt())
        .fold(0., f32::max);
    t.iter().all(|c| c.at[2] < ground.at([c.at[0], c.at[1]]) - 0.25 - 0.4 * long)
}

/// A ball round a triangle, and which way that looks: enough to leave out most of those that nobody sees. For each picture
/// that has to be read for some 100,000 of them, so it is as small as it can be: all is told against the part that the triangle
/// belongs to (`Balls`).
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    middle: [u16; 3],
    radius: u8,
    /// `chips` in steps of 5 cm, and `hidden` in the last three bits.
    more: u8,
    /// As in `Triangle`.
    face: [i8; 3],
}

/// What it takes to read the balls of a part.
#[derive(Clone, Copy)]
pub struct Balls {
    /// Where the box of the part begins, seen from the eye, and how large a step is there. The same for the radius.
    from: V3,
    step: V3,
    size: f32,
}

/// The ball itself: its middle, and how large it is.
fn ball(t: &Triangle) -> (V3, f32) {
    let [a, b, c] = t.points.map(|p| p.at);
    let middle = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.);
    let far = |p: V3| (0..3).map(|k| (p[k] - middle[k]).powi(2)).sum::<f32>();
    (middle, far(a).max(far(b)).max(far(c)).sqrt())
}

impl Ball {
    fn new(t: &Triangle, all: &Balls) -> Self {
        let (middle, radius) = ball(t);
        let wall = t.own >> 30 > 0;
        let chips = if wall { 1.5 } else { 0.3 * (f32::from(t.up[3]) / 12.7).clamp(0., 5.) };
        let hidden = if wall { t.up[3] as u8 >> 4 & 7 } else { 0 };
        Self {
            middle: [0, 1, 2].map(|k| ((middle[k] - all.from[k]) / all.step[k]).round() as u16),
            radius: (radius / all.size).ceil() as u8,
            more: (chips * 20.).ceil() as u8 | hidden << 5,
            face: [t.face[0], t.face[1], t.face[2]],
        }
    }

    pub fn face(&self) -> V3 {
        self.face.map(|v| f32::from(v) * (1. / 127.))
    }

    /// How large chips are that can stand out of it or leave a hole in it (`rock.wgsl`).
    pub fn chips(&self) -> f32 {
        f32::from(self.more & 31) * 0.05
    }

    /// Which of its corners blocks hide, one bit for each.
    pub fn hidden(&self) -> u8 {
        self.more >> 5
    }
}

impl Balls {
    /// The way from the eye to the middle of a ball.
    pub fn to(&self, b: &Ball) -> V3 {
        [0, 1, 2].map(|k| self.from[k] + f32::from(b.middle[k]) * self.step[k])
    }

    pub fn radius(&self, b: &Ball) -> f32 {
        f32::from(b.radius) * self.size
    }
}

/// One block, or later some neighbors of about the same size: their triangles, and the box round them.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub first: u32,
    pub count: u32,
    pub middle: V3,
    pub half: V3,
    /// How far the largest of them reaches from its middle.
    pub largest: f32,
    /// How large the largest ball round one of their triangles is, once these are known.
    pub ball: f32,
    /// At this distance all of them are gone.
    pub gone: f32,
}

impl Part {
    /// For an eye there.
    pub fn balls(&self, eye: V3) -> Balls {
        Balls {
            from: [0, 1, 2].map(|k| self.middle[k] - self.half[k] - eye[k]),
            step: self.half.map(|h| (h * 2. / 65535.).max(1e-6)),
            size: (self.ball / 255.).max(1e-6),
        }
    }
}

/// Rock in one of its forms: whole blocks, or only the largest for an eye far away.
pub struct Body {
    pub triangles: Vec<Triangle>,
    /// One for each of them.
    pub balls: Vec<Ball>,
    /// Neighbors come one after the other.
    pub parts: Vec<Part>,
    /// Between which points all of it lies.
    pub from: V3,
    pub to: V3,
    /// Only of one that is near (`crowd::NEAR`): how high it reaches above the sand, for the camera, and the sand beside it.
    pub beside: Option<(Raster, Drifts)>,
}

/// Numbers on a grid.
#[derive(Clone)]
pub struct Raster {
    pub from: [f32; 2],
    pub cell: f32,
    pub n: [usize; 2],
    pub v: Vec<f32>,
}

/// Rock is nowhere as low as this.
pub const NONE: f32 = -1e6;

impl Raster {
    pub fn new(from: [f32; 2], to: [f32; 2], cell: f32, v: f32) -> Self {
        let n = [0, 1].map(|k| ((to[k] - from[k]) / cell).ceil().max(1.) as usize);
        Self { from, cell, n, v: vec![v; n[0] * n[1]] }
    }
    pub fn on(&self, p: [f32; 2]) -> Option<usize> {
        let [i, j] = [0, 1].map(|k| ((p[k] - self.from[k]) / self.cell).floor());
        let inside = i >= 0. && j >= 0. && i < self.n[0] as f32 && j < self.n[1] as f32;
        inside.then(|| j as usize * self.n[0] + i as usize)
    }
    pub fn at(&self, p: [f32; 2]) -> f32 {
        self.on(p).map_or(NONE, |i| self.v[i])
    }
    /// The same somewhere else.
    pub fn moved(&self, by: [f32; 2]) -> Self {
        Self { from: [0, 1].map(|k| self.from[k] + by[k]), ..self.clone() }
    }
    pub fn point(&self, i: usize) -> [f32; 2] {
        let on = [i % self.n[0], i / self.n[0]];
        [0, 1].map(|k| self.from[k] + (on[k] as f32 + 0.5) * self.cell)
    }
    /// The cells that a box covers: first and last column, first and last row.
    pub fn cells(&self, from: [f32; 2], to: [f32; 2]) -> [usize; 4] {
        let k = |v: f32, k: usize| (((v - self.from[k]) / self.cell).floor().max(0.) as usize).min(self.n[k] - 1);
        [k(from[0], 0), k(to[0], 0), k(from[1], 1), k(to[1], 1)]
    }
    /// Is there any such number in a box?
    fn any(&self, from: [f32; 2], to: [f32; 2], is: impl Fn(f32) -> bool) -> bool {
        let [a, b, c, d] = self.cells(from, to);
        (c..=d).any(|row| self.v[row * self.n[0] + a..=row * self.n[0] + b].iter().any(|v| is(*v)))
    }
    /// The highest number up to so many cells away.
    fn highest(&self, r: usize) -> Self {
        let not = |r: Self| Self { v: r.v.iter().map(|v| -v).collect(), ..r };
        not(not(self.clone()).lowest(r))
    }
    /// The lowest number up to so many cells away.
    fn lowest(&self, r: usize) -> Self {
        let [w, h] = self.n;
        // whole rows at once: that is many times as fast as one number after the other
        let sink = |to: &mut [f32], from: &[f32]| {
            for (a, b) in to.iter_mut().zip(from) {
                *a = if *b < *a { *b } else { *a };
            }
        };
        let mut wide = self.v.clone();
        for (to, from) in wide.chunks_exact_mut(w).zip(self.v.chunks_exact(w)) {
            for q in 1..=r.min(w - 1) {
                sink(to, &from[q..]);
                sink(&mut to[q..], from);
            }
        }
        let mut out = Self { v: wide.clone(), ..*self };
        for (k, to) in out.v.chunks_exact_mut(w).enumerate() {
            for row in k.saturating_sub(r)..=(k + r).min(h - 1) {
                sink(to, &wide[row * w..(row + 1) * w]);
            }
        }
        out
    }
}

/// A shape without dents, seen from above. Its corners go round to the left.
#[derive(Clone, Debug)]
pub(crate) struct Poly(pub Vec<[f32; 2]>);

impl Poly {
    pub fn ends(&self) -> [[f32; 2]; 2] {
        let mut r = [[f32::MAX; 2], [f32::MIN; 2]];
        for p in &self.0 {
            for k in 0..2 {
                r[0][k] = r[0][k].min(p[k]);
                r[1][k] = r[1][k].max(p[k]);
            }
        }
        r
    }
    pub fn middle(&self) -> [f32; 2] {
        let (mut sum, mut all) = ([0.; 2], 0.);
        for i in 1..self.0.len() - 1 {
            let (a, b, c) = (self.0[0], self.0[i], self.0[i + 1]);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            for k in 0..2 {
                sum[k] += area * (a[k] + b[k] + c[k]) / 3.;
            }
            all += area;
        }
        if all > 1e-6 {
            sum.map(|v| v / all)
        } else {
            self.0[0]
        }
    }
    /// How long it is this way.
    pub fn long(&self, way: [f32; 2]) -> [f32; 2] {
        let all = self.0.iter().map(|p| p[0] * way[0] + p[1] * way[1]);
        all.fold([f32::MAX, f32::MIN], |r, v| [r[0].min(v), r[1].max(v)])
    }
    /// What lies on either side of a line: n . p < d, and the rest.
    pub fn split(&self, n: [f32; 2], d: f32) -> [Poly; 2] {
        let mut out = [(); 2].map(|()| Poly(Vec::with_capacity(self.0.len() + 2)));
        for (i, a) in self.0.iter().enumerate() {
            let b = self.0[(i + 1) % self.0.len()];
            let (s, t) = (n[0] * a[0] + n[1] * a[1] - d, n[0] * b[0] + n[1] * b[1] - d);
            out[usize::from(s >= 0.)].0.push(*a);
            if (s >= 0.) != (t >= 0.) {
                let k = s / (s - t);
                let p = [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
                out[0].0.push(p);
                out[1].0.push(p);
            }
        }
        out
    }
    /// How far inside a point lies, less than 0 outside, and the side it is closest to.
    pub fn inside(&self, p: [f32; 2]) -> (f32, usize) {
        let mut near = (f32::MAX, 0);
        for (i, a) in self.0.iter().enumerate() {
            let b = self.0[(i + 1) % self.0.len()];
            let (x, y) = (b[0] - a[0], b[1] - a[1]);
            let far = (x * (p[1] - a[1]) - y * (p[0] - a[0])) / x.hypot(y).max(1e-6);
            if far < near.0 {
                near = (far, i);
            }
        }
        near
    }
}

struct Bed {
    from: f32,
    to: f32,
    soft: bool,
    /// Joints go through several layers, and end where the rock is another. Those with the same number share them. And how
    /// far apart they are, against what is usual.
    pack: u32,
    massive: f32,
}

struct Block {
    poly: Poly,
    bed: usize,
    own: u32,
}

/// All that has no dents: what lies below each of some planes, n . p < d.
pub(crate) struct Hull {
    pub planes: Vec<(V3, f32)>,
}

impl Hull {
    /// How far it reaches this way, with only the first `n` planes.
    pub fn reach(corners: &[V3], n: V3) -> f32 {
        corners.iter().map(|c| dot(*c, n)).fold(f32::MIN, f32::max)
    }
    /// How far it is from a point in it to its surface that way.
    pub fn over(&self, p: V3, way: V3) -> f32 {
        let far = self.planes.iter().map(|(n, d)| (dot(*n, way), d - dot(*n, p)));
        far.filter(|(toward, _)| *toward > 1e-3).map(|(toward, d)| d / toward).fold(f32::MAX, f32::min)
    }
    /// Whether a point lies in it, or no farther than that before one of its faces.
    pub fn has(&self, p: V3, off: f32) -> bool {
        self.planes.iter().all(|(n, d)| dot(*n, p) < d + off)
    }
    /// Its faces: the number of the plane, and the corners, which go round to the left as seen from outside.
    pub fn faces(&self, middle: V3, size: f32) -> Vec<(usize, Vec<V3>)> {
        let mut all = Vec::with_capacity(self.planes.len());
        let (mut face, mut left): (Vec<V3>, Vec<V3>) = (vec![], vec![]);
        for (i, (n, d)) in self.planes.iter().enumerate() {
            let side = unit(if n[2].abs() < 0.8 { cross([0., 0., 1.], *n) } else { cross([1., 0., 0.], *n) });
            let other = cross(*n, side);
            let off = d - dot(middle, *n);
            let from = [0, 1, 2].map(|k| middle[k] + n[k] * off);
            face.clear();
            face.extend(
                [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
                    .map(|[a, b]: [f32; 2]| [0, 1, 2].map(|k| from[k] + (side[k] * a + other[k] * b) * size * 4.)),
            );
            for (j, (m, e)) in self.planes.iter().enumerate() {
                if i == j {
                    continue;
                }
                left.clear();
                let mut t = face.first().map_or(0., |p| dot(*p, *m) - e);
                for (k, a) in face.iter().enumerate() {
                    let b = face[(k + 1) % face.len()];
                    let s = t;
                    t = dot(b, *m) - e;
                    if s <= 0. {
                        left.push(*a);
                    }
                    if (s <= 0.) != (t <= 0.) {
                        let q = s / (s - t);
                        left.push([0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * q));
                    }
                }
                std::mem::swap(&mut face, &mut left);
                if face.len() < 3 {
                    break;
                }
            }
            // corners that lie on each other would make triangles without any area
            let mut tidy: Vec<V3> = Vec::with_capacity(face.len());
            for p in &face {
                let apart = |q: &V3| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>() > (size * 2e-3).powi(2);
                if tidy.last().is_none_or(apart) && tidy.first().is_none_or(apart) {
                    tidy.push(*p);
                }
            }
            if tidy.len() > 2 {
                all.push((i, tidy));
            }
        }
        all
    }
}

/// How the layers lie: turned along the rock, and tilted across it.
struct Lie {
    at: [f32; 2],
    turn: [f32; 2],
    tilt: [f32; 2],
}

impl Lie {
    fn way(&self, p: V3) -> V3 {
        let across = p[1] * self.tilt[1] - p[2] * self.tilt[0];
        let up = p[1] * self.tilt[0] + p[2] * self.tilt[1];
        [p[0] * self.turn[1] - across * self.turn[0], p[0] * self.turn[0] + across * self.turn[1], up]
    }
    fn point(&self, p: V3) -> V3 {
        let w = self.way(p);
        [w[0] + self.at[0], w[1] + self.at[1], w[2]]
    }
}

/// Collects blocks as triangles.
pub(crate) struct Heap {
    pub corners: Vec<Corner>,
    pub parts: Vec<Part>,
    /// With the height of its top wherever it is.
    pub tops: Raster,
}

impl Heap {
    /// Adds a block. `faces`: with the way each looks, how old it is, and whether it is to be seen at all.
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        hull: &Hull,
        faces: &[(usize, Vec<V3>)],
        age: &[f32],
        loose: &[f32],
        lie: &dyn Fn(V3) -> V3,
        up: V3,
        own: u32,
    ) {
        let first = self.corners.len() as u32 / 3;
        let mut ends = [[f32::MAX; 3], [f32::MIN; 3]];
        for (_, face) in faces {
            for p in face {
                let q = lie(*p);
                for k in 0..3 {
                    ends[0][k] = ends[0][k].min(q[k]);
                    ends[1][k] = ends[1][k].max(q[k]);
                }
            }
        }
        let middle = [0, 1, 2].map(|k| (ends[0][k] + ends[1][k]) / 2.);
        let radius = (0..3).map(|k| ((ends[1][k] - ends[0][k]) / 2.).powi(2)).sum::<f32>().sqrt();
        let turn = {
            // ways are turned as points are, less where the middle goes
            let zero = lie([0.; 3]);
            move |n: V3| {
                let q = lie(n);
                [0, 1, 2].map(|k| q[k] - zero[k])
            }
        };
        let near = radius * 4e-3;
        let up = bytes(up, radius / 10.);
        for (i, face) in faces {
            if age[*i] < 0. {
                continue;
            }
            let n = turn(hull.planes[*i].0);
            let flat = bytes(n, age[*i]);
            let corner = |p: &V3, soft: Option<V3>| {
                let soft = soft.unwrap_or_else(|| {
                    // each face that meets here goes in by as much as it wants to, or not at all
                    let mut by = [0.; 3];
                    for _ in 0..8 {
                        for ((m, d), loose) in hull.planes.iter().zip(loose) {
                            if (dot(*p, *m) - d).abs() < near {
                                let off = 0.7 * (loose - dot(by, *m));
                                by = [0, 1, 2].map(|k| by[k] + m[k] * off);
                            }
                        }
                    }
                    let long = dot(by, by).sqrt().max(1.75);
                    turn(by.map(|v| v / long))
                });
                Corner { at: lie(*p), soft: bytes(soft, 1.), face: flat, up, own, broken: 0 }
            };
            let round: Vec<Corner> = face.iter().map(|p| corner(p, None)).collect();
            // small stones have to do with few triangles, as there are thousands of them
            if face.len() > 4 && radius > 0.6 {
                let mid = [0, 1, 2].map(|k| face.iter().map(|p| p[k]).sum::<f32>() / face.len() as f32);
                let mid = corner(&mid, Some(n.map(|v| v * loose[*i] / 1.75)));
                for k in 0..round.len() {
                    self.corners.extend([mid, round[k], round[(k + 1) % round.len()]]);
                }
            } else {
                for k in 1..round.len() - 1 {
                    self.corners.extend([round[0], round[k], round[k + 1]]);
                }
            }
        }
        let count = self.corners.len() as u32 / 3 - first;
        if count > 0 {
            let half = [0, 1, 2].map(|k| (ends[1][k] - ends[0][k]) / 2.);
            self.parts.push(Part { first, count, middle, half, largest: radius, ball: 0., gone: gone(own) });
        }
    }

    /// Those of about the same size that are close to each other come one after the other, and count as one.
    async fn sorted(&self, ground: &Raster, work: &mut Work) -> (Vec<Triangle>, Vec<Part>) {
        let key = |p: &Part| {
            let class = p.largest.max(0.05).log2().floor() as i32;
            let tile = 14. * (class as f32).exp2();
            let [i, j] = [0, 1].map(|k| (p.middle[k] / tile).floor() as i32);
            (p.gone.to_bits(), class, j, if j % 2 == 0 { i } else { -i })
        };
        let mut order: Vec<&Part> = self.parts.iter().collect();
        order.sort_by_cached_key(|p| key(p));
        let (mut triangles, mut parts) = (Vec::with_capacity(self.corners.len() / 3), vec![]);
        for some in order.chunk_by(|a, b| key(a) == key(b)).flat_map(|c| c.chunks(24)) {
            let first = triangles.len() as u32;
            for p in some {
                work.step(1 + p.count / 8).await;
                let own = &self.corners[p.first as usize * 3..(p.first + p.count) as usize * 3];
                triangles.extend(own.chunks(3).filter(|t| !buried(t, ground)).map(|t| Triangle::new(t, ground)));
            }
            if triangles.len() as u32 == first {
                continue;
            }
            let end = |sign: f32| {
                [0, 1, 2].map(|k| some.iter().map(|p| p.middle[k] * sign + p.half[k]).fold(f32::MIN, f32::max) * sign)
            };
            let (from, to) = (end(-1.), end(1.));
            let middle = [0, 1, 2].map(|k| (from[k] + to[k]) / 2.);
            let largest = some.iter().map(|p| p.largest).fold(0., f32::max);
            let half = [0, 1, 2].map(|k| (to[k] - from[k]) / 2.);
            let count = triangles.len() as u32 - first;
            parts.push(Part { first, count, middle, half, largest, ball: 0., gone: some[0].gone });
        }
        (triangles, parts)
    }

    /// The tops of it with the blocks that lie loose before it and are at least so high: nobody looks through one, nor should
    /// anybody get into it.
    pub async fn over(&self, high: f32, sand: &Raster, work: &mut Work) -> Raster {
        let mut tops = self.tops.clone();
        let loose = |p: &&Part| p.largest > high && self.corners[p.first as usize * 3].own >> 28 == 1;
        for p in self.parts.iter().filter(loose) {
            // it lies askew in its box
            let top = p.middle[2] + 0.7 * p.half[2];
            if top < sand.at([p.middle[0], p.middle[1]]) + high {
                continue;
            }
            let end = |sign: f32| [0, 1].map(|k| p.middle[k] + sign * p.half[k]);
            let [left, right, first, last] = tops.cells(end(-1.), end(1.));
            work.step(((right - left + 1) * (last - first + 1)) as u32 / 8 + 1).await;
            for i in (first..=last).flat_map(|y| (left..=right).map(move |x| [x, y])).map(|[x, y]| y * tops.n[0] + x) {
                let q = tops.point(i);
                let out = ((q[0] - p.middle[0]) / p.half[0]).hypot((q[1] - p.middle[1]) / p.half[1]);
                if out < 1. {
                    tops.v[i] = tops.v[i].max(top);
                }
            }
        }
        tops
    }

    /// Notes how high a face lies that looks up.
    pub fn cover(&mut self, face: &[V3], n: V3) {
        if n[2] < 0.3 {
            return;
        }
        let from = [0, 1].map(|k| face.iter().map(|p| p[k]).fold(f32::MAX, f32::min));
        let to = [0, 1].map(|k| face.iter().map(|p| p[k]).fold(f32::MIN, f32::max));
        let [a, b, c, d] = self.tops.cells(from, to);
        for row in c..=d {
            for column in a..=b {
                let i = row * self.tops.n[0] + column;
                let p = self.tops.point(i);
                let half = self.tops.cell * 0.35;
                let inside = (0..face.len()).all(|k| {
                    let (a, b) = (face[k], face[(k + 1) % face.len()]);
                    let (x, y) = (b[0] - a[0], b[1] - a[1]);
                    x * (p[1] - a[1]) - y * (p[0] - a[0]) > -half * x.hypot(y)
                });
                if inside {
                    let z = face[0][2] - ((p[0] - face[0][0]) * n[0] + (p[1] - face[0][1]) * n[1]) / n[2];
                    let top = face.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
                    self.tops.v[i] = self.tops.v[i].max(z.min(top));
                }
            }
        }
    }
}

/// Which way the joints run that cut a shape, and where.
pub(crate) fn cut(p: &Poly, joints: &[[f32; 2]; 2], dice: &mut Dice) -> [Poly; 2] {
    let long = joints.map(|w| p.long(w));
    let wide = long.map(|l| l[1] - l[0]);
    let mut k = usize::from(wide[1] > wide[0]);
    // now and then one runs askew
    let askew = dice.roll() < 0.17;
    if !askew && dice.roll() < 0.12 && wide[1 - k] > wide[k] * 0.7 {
        k = 1 - k;
    }
    let by = if askew { dice.between(0.5, 0.9) * (dice.roll() - 0.5).signum() } else { dice.odd() * 0.16 };
    let (s, c) = by.sin_cos();
    let w = joints[k];
    let n = [w[0] * c - w[1] * s, w[0] * s + w[1] * c];
    let [a, b] = p.long(n);
    p.split(n, a + (b - a) * dice.between(0.27, 0.73))
}

/// A rock on its way to being broken.
pub type Breaking = Anywhere<Body>;

/// After a land has gone round so often, other rocks stand on the same spots (`breaking`): the same ones come again only after
/// some of these rounds.
pub fn again(by: [i32; 2]) -> u32 {
    (by[0] + by[1] * 2).rem_euclid(4) as u32
}

/// Which rock, and in which of its forms: see `shape`.
pub fn breaking(
    o: Outcrop,
    number: usize,
    seed: u32,
    at: [f32; 2],
    kind: usize,
    middle: [f32; 2],
    land: &Land,
) -> Breaking {
    Breaking::anywhere(body(o, number, seed, at, kind, middle, land.bare()))
}

/// A rock before anybody asks how it looks: its blocks, the stones at its foot, and the sand that has come to it.
pub(crate) struct Shape {
    pub heap: Heap,
    /// How high the sand lies, and how much of that has come to it.
    pub sand: Raster,
    more: Raster,
    /// The tops of it and of all rock that stands beside it.
    all: Raster,
}

impl Shape {
    /// How high it reaches above the sand, for the camera.
    pub async fn lift(&self, work: &mut Work) -> Raster {
        lift(&self.heap.over(PASSED, &self.sand, work).await, &self.sand, &self.more, work).await
    }
}

/// Breaks the rock. `seed`: another one makes another rock on the same spot. `at`: where it is, if not where the list says,
/// as the land goes round. `kind`: how fine (`crowd::finest`). `middle`: where the middle of everything lies on the land.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn shape(
    o: Outcrop,
    number: usize,
    seed: u32,
    at: [f32; 2],
    kind: usize,
    middle: [f32; 2],
    land: &Land,
    work: &mut Work,
) -> Shape {
    let finest = crowd::finest(&o, kind);
    let mut dice = Dice::new(stir(number as i32, seed as i32, 7));
    // against where the list says it is
    let moved = [at[0] - o.at[0], at[1] - o.at[1]];
    let place = Place { o, number, seed, finest, home: [0, 1].map(|k| moved[k] - middle[k]) };
    let ground = |x: f32, y: f32| land.height(x + moved[0], y + moved[1]);
    // which stones this form of it still has
    let there = |size: f32| crowd::lasts(&o, size) >= crowd::until(&o, kind);
    // the pieces of the tableland have others beside them
    let (mut heap, beside, fallen) = match o.mesa.map(|m| m.again(number, seed)) {
        None => {
            let (heap, fallen, thick) = blocks(&place, &ground, &mut dice, work).await;
            (heap, None, Fallen::Heap(fallen, thick))
        }
        Some(m) => {
            let cell = finest;
            let reach = m.reach() + drifts::BY_WALL;
            let from = [0, 1].map(|k| at[k] - middle[k] - reach);
            let tops = Raster::new(from, from.map(|v| v + 2. * reach), cell.max(1.), NONE);
            let side = land.levels[0].side();
            let round = moved.map(|v| (v / side).round() as i32);
            let [beside, sure] = walls::beside(&o, round, land, &tops, work).await;
            let mut heap = Heap { corners: vec![], parts: vec![], tops };
            let alone = walls::raise(&place, &m, cell, &ground, &sure, &mut heap, work).await;
            (heap, Some(beside), Fallen::Wall(walls::scree(&place, &m, &ground, &there, work).await, alone))
        }
    };

    // ───── what lies at its foot ─────
    let mut sand = drifts::sand(&heap.tops, land, middle, work).await;
    let (lying, rock) = match fallen {
        Fallen::Heap(sizes, thick) => {
            (scattered(&heap.tops, &sizes, thick, dice.stir(), &sand, &there, work).await, heap.tops.clone())
        }
        Fallen::Wall(lying, alone) => (lying, alone),
    };
    let laid = stones(&mut heap, lying, |size| crowd::lasts(&o, size), &sand, &rock, beside.as_ref(), work).await;
    // for sand and light all rock is the same
    let all = match beside {
        None => heap.tops.clone(),
        Some(mut all) => {
            for (all, own) in all.v.iter_mut().zip(&heap.tops.v) {
                *all = all.max(*own);
            }
            all
        }
    };
    // sand came with the wind, before most of the small ones and after the large ones
    let more = drifts::pile(&heap.tops, &sand, land.wind, seed + number as u32 * 7, work).await;
    for s in &laid {
        work.step(4).await;
        let up = more.smooth(s.at).max(0.) * s.rises;
        for c in &mut heap.corners[s.corners.clone()] {
            c.at[2] += up;
        }
        for p in &mut heap.parts[s.parts.clone()] {
            p.middle[2] += up;
        }
    }
    for (sand, more) in sand.v.iter_mut().zip(&more.v) {
        *sand += more;
    }
    Shape { heap, sand, more, all }
}

/// The same with all that it takes to draw it.
///
/// The largest rocks take a third of a second. So that no picture has to wait for that, this stops now and then: whoever
/// asks goes on with it when there is time (`Breaking`).
async fn body(o: Outcrop, number: usize, seed: u32, at: [f32; 2], kind: usize, middle: [f32; 2], land: Land) -> Body {
    let mut work = Work::default();
    let Shape { mut heap, sand, more, all } = shape(o, number, seed, at, kind, middle, &land, &mut work).await;

    // ───── how much of the sky each corner sees ─────
    let open = Sky { tops: &all, far: if o.mesa.is_some() { 6 } else { 4 } };
    // each corner is in several triangles, which come one after the other
    let mut last = [(V3::default(), [0i8; 4], 0i8); 16];
    let mut next = 0;
    for c in &mut heap.corners {
        let known = last.iter().find(|l| l.0 == c.at && l.1 == c.soft).map(|l| l.2);
        let share = match known {
            Some(share) => share,
            None => {
                work.step(1).await;
                // hollows in a wall let in less of it
                let own = if c.own >> 30 > 0 { f32::from(c.soft[3]) / 127. } else { 1. };
                let share = (open.seen(c.at, c.soft) * own * 127.) as i8;
                last[next] = (c.at, c.soft, share);
                next = (next + 1) % last.len();
                share
            }
        };
        c.soft[3] = share;
    }
    let (triangles, mut parts) = heap.sorted(&sand, &mut work).await;
    let mut balls = Vec::with_capacity(triangles.len());
    for p in &mut parts {
        work.step(1 + p.count / 16).await;
        let some = &triangles[p.first as usize..][..p.count as usize];
        p.ball = some.iter().map(|t| ball(t).1).fold(0., f32::max);
        let all = p.balls([0.; 3]);
        balls.extend(some.iter().map(|t| Ball::new(t, &all)));
    }
    let end = |sign: f32| {
        [0, 1, 2].map(|k| parts.iter().map(|p| p.middle[k] * sign + p.half[k]).fold(f32::MIN, f32::max) * sign)
    };
    let (from, to) = (end(-1.), end(1.));
    let mut beside = None;
    if kind < crowd::NEAR {
        let lift = lift(&heap.over(PASSED, &sand, &mut work).await, &sand, &more, &mut work).await;
        let far = if o.mesa.is_some() { drifts::BY_WALL } else { drifts::BY_ROCK };
        beside = Some((lift, Drifts::new(more, &heap.tops, &sand, far, &mut work).await));
    }
    Body { triangles, balls, parts, from, to, beside }
}

/// Which rock is made, where and how fine.
pub(crate) struct Place {
    pub o: Outcrop,
    pub number: usize,
    pub seed: u32,
    pub finest: f32,
    /// From where the list says things are to where they are, against the middle of everything.
    pub home: [f32; 2],
}

/// How high the ground is.
pub(crate) type Ground<'a> = &'a (dyn Fn(f32, f32) -> f32 + Sync);
/// Whether a rock has stones of some size.
pub(crate) type Has<'a> = &'a (dyn Fn(f32) -> bool + Sync);

/// A rock as a heap of blocks. Also how large those were that have fallen, and how thick most of its layers are.
async fn blocks(place: &Place, ground: Ground<'_>, dice: &mut Dice, work: &mut Work) -> (Heap, Vec<f32>, f32) {
    let Place { o, number, seed, finest, home, .. } = *place;
    let (s, c) = (o.along + 14. * dice.odd()).to_radians().sin_cos();
    let tilt = dice.between(6., 21.).to_radians();
    let lie = Lie { at: o.at, turn: [s, c], tilt: [tilt.sin(), tilt.cos()] };
    let [a, b] = o.half;
    // how deep the sand lies round about
    let sand = (0..24)
        .map(|k| {
            let (s, c) = (k as f32 / 24. * std::f32::consts::TAU).sin_cos();
            let p = lie.point([a * c * 0.95, b * s * 0.95, 0.]);
            ground(p[0], p[1])
        })
        .fold((0., f32::MAX, f32::MIN), |r: (f32, f32, f32), z| (r.0 + z / 24., r.1.min(z), r.2.max(z)));

    // of a layer, as most of them are
    let thick = (o.top * 0.075).clamp(1.3, 3.6);

    // ───── the rock as a whole: how high it still is, measured across its layers ─────
    let (half_u, half_v) = (a * 1.25, b * 1.3);
    let cell = (finest * 0.45).clamp(0.6, 5.);
    let mut high = Raster::new([-half_u, -half_v], [half_u, half_v], cell, NONE);
    let cap = (o.top - 0.55 * b * lie.tilt[0]) / lie.tilt[1];
    let low = sand.0.min(cap - 4.);
    // the oldest joints go through all layers, and cut it into towers
    let joints = {
        let (s, c) = (dice.odd() * 0.5).sin_cos();
        let (s2, c2) = (dice.odd() * 0.5 + 1.52).sin_cos();
        [[c, s], [c2, s2]]
    };
    let across = (b * 0.55).clamp(7., 26.);
    let mut towers = vec![Poly(vec![[-half_u, -half_v], [half_u, -half_v], [half_u, half_v], [-half_u, half_v]])];
    let mut done: Vec<Poly> = vec![];
    while let Some(p) = towers.pop() {
        let wide = joints.map(|w| p.long(w)).map(|l| l[1] - l[0]);
        if wide[0].max(wide[1]) < across * dice.between(0.7, 1.6) {
            done.push(p);
        } else {
            towers.extend(cut(&p, &joints, dice).into_iter().filter(|p| p.0.len() > 2));
        }
    }
    let k = seed.wrapping_mul(977) + number as u32 * 53 + 400;
    let steps = [1., dice.between(0.55, 0.80), dice.between(0.22, 0.42)];
    for p in &done {
        let mid = p.middle();
        let q = lie.point([mid[0], mid[1], 0.]);
        let [u, v] = o.place(number, q[0], q[1]);
        let out = u.hypot(v);
        // some have lost their upper half, most of all along the edge
        let part =
            if dice.roll() < 0.12 + 0.35 * out * out { dice.between(0.45, 0.85) } else { dice.between(0.88, 1.04) };
        // and along some joints water once cut a gap
        let gaps: Vec<f32> =
            p.0.iter()
                .map(|_| if dice.roll() < 0.24 { dice.between(0.8, 3.2) * (b / 34.).min(1.6) } else { 0. })
                .collect();
        let gully = dice.between(0.25, 0.8);
        let [from, to] = p.ends();
        let [i0, i1, j0, j1] = high.cells(from, to);
        work.step(3 + ((i1 - i0 + 1) * (j1 - j0 + 1)) as u32 / 8).await;
        for j in j0..=j1 {
            for i in i0..=i1 {
                let i = j * high.n[0] + i;
                let at = high.point(i);
                let (far, side) = p.inside(at);
                if far < 0. {
                    continue;
                }
                let q = lie.point([at[0], at[1], low]);
                let [u, v] = o.place(number, q[0], q[1]);
                let rough = noise(at[0] / (b * 0.40), at[1] / (b * 0.40), k) - 0.5
                    + 0.5 * (noise(at[0] / (b * 0.15), at[1] / (b * 0.15), k + 1) - 0.5);
                let r = u.hypot(v) + 0.42 * rough;
                // cliffs, and slopes between them that go down by one layer after the other
                let cliff = if r < 0.40 {
                    steps[0]
                } else if r < 0.63 {
                    steps[1]
                } else if r < 0.84 {
                    steps[2]
                } else {
                    0.
                };
                let slope = 1.04 - 0.98 * r.max(0.).powf(1.5);
                let mut h = if slope > 0. { cliff * 0.5 + slope * 0.5 } else { -1. };
                h *= part;
                if far < gaps[side] {
                    h *= gully;
                }
                high.v[i] = low + (cap - low) * h - if h < 0. { 50. } else { 0. };
            }
        }
    }

    // what is as thin as a needle does not stand for long
    let r = (((thick * 1.1 + 0.04 * b) / cell).round() as usize).max(1);
    work.step(high.v.len() as u32 / 32).await;
    let kept = high.lowest(r).highest(r);
    high.v = high.v.iter().zip(&kept.v).map(|(a, b)| a.min(b + thick * 0.8)).collect();

    // ───── layers ─────
    let mut beds: Vec<Bed> = vec![];
    let deepest = (sand.1 - 4.) / lie.tilt[1] - half_v * lie.tilt[0];
    let mut w = deepest;
    // some of them are massive and make cliffs, others are thin and crumble
    let mut massive = 1f32;
    while w < cap * 1.06 + thick {
        let soft = beds.last().is_some_and(|b: &Bed| !b.soft) && dice.roll() < 0.42;
        let last = beds.last().map_or(0, |b| b.pack);
        let pack = if soft || beds.last().is_some_and(|b| b.soft) || dice.roll() < 0.20 { last + 1 } else { last };
        if pack != last {
            massive = (2.6 * dice.odd()).exp().clamp(0.35, 3.2);
        }
        let t = thick * (1.2 * dice.odd()).exp() * if soft { 0.30 } else { massive.powf(0.7) };
        match beds.last_mut() {
            // far away several count as one
            Some(b) if b.to - b.from < finest * 0.55 => b.to = w + t,
            _ => beds.push(Bed { from: w, to: w + t, soft: soft && finest < 2.5, pack, massive }),
        }
        w += t;
    }

    let least = finest.max(thick * (0.22 + 0.11 * thick));
    // ───── blocks, from the lowest layer to the highest ─────
    let worn = high.lowest(((0.6 / cell).round() as usize).max(1));
    let inner = high.lowest(((thick * 1.2).max(finest) / cell).ceil() as usize);
    let mut taken: Vec<Vec<bool>> = vec![];
    let mut blocks: Vec<Block> = vec![];
    // how large those were that have fallen
    let mut fallen: Vec<f32> = vec![];
    for (n, bed) in beds.iter().enumerate() {
        let (mid, t) = ((bed.from + bed.to) / 2., bed.to - bed.from);
        let kept_until = if bed.soft { &worn } else { &high };
        // where there is any rock in this layer. What is deep inside nobody ever sees
        let hidden = bed.to + 1.6 * thick.max(finest);
        let mut there: Vec<bool> = inner.v.iter().map(|h| *h > hidden).collect();
        let own_size = (t * 0.4 + thick * 0.9 * bed.massive).max(finest);
        let crumbled =
            |m: [f32; 2]| ((noise(m[0] / (b * 0.45), m[1] / (b * 0.45), k + 5 + bed.pack) - 0.5) * 2.2).exp();
        // the same joints as in the other layers of its pack, but in some of them a joint ends early
        let mut open: Vec<(Poly, u32)> =
            done.iter().enumerate().map(|(k, p)| (p.clone(), stir(k as i32, bed.pack as i32, seed + 77))).collect();
        while let Some((p, id)) = open.pop() {
            work.step(1).await;
            let mut own = Dice(id | 1);
            own.roll();
            own.roll();
            let [from, to] = p.ends();
            if !kept_until.any(from, to, |h| h >= mid) {
                continue;
            }
            if !inner.any(from, to, |h| h <= hidden) {
                continue;
            }
            let wide = joints.map(|w| p.long(w)).map(|l| l[1] - l[0]);
            let small = (own_size * (1.7 * own.odd() + 0.5 * dice.odd()).exp() * crumbled(p.middle())).max(least);
            if wide[0].max(wide[1]) > small * 1.35 {
                let two = cut(&p, &joints, &mut own);
                open.extend(
                    two.into_iter().zip([1, 2]).filter(|p| p.0 .0.len() > 2).map(|(p, k)| (p, stir(id as i32, k, 3))),
                );
                continue;
            }
            let m = p.middle();
            if kept_until.at(m) < mid + thick * (0.45 * own.odd() + 0.15 * dice.odd()) || wide[0].min(wide[1]) < 0.12 {
                continue;
            }
            // what it stands on
            let [a, b, c, d] = high.cells(from, to);
            let mut cells = vec![];
            for j in c..=d {
                for i in a..=b {
                    let i = j * high.n[0] + i;
                    if p.inside(high.point(i)).0 > 0. {
                        cells.push(i);
                    }
                }
            }
            if cells.is_empty() {
                cells.extend(high.on(m));
            }
            let base = lie.point([m[0], m[1], bed.from]);
            let holds = n == 0
                || base[2] < ground(base[0], base[1])
                || cells.iter().filter(|i| taken[n - 1][**i]).count() * 9 > cells.len() * 6;
            if !holds {
                fallen.push(wide[0].max(wide[1]).max(t));
                continue;
            }
            for i in cells {
                there[i] = true;
            }
            blocks.push(Block { poly: p, bed: n, own: stir(blocks.len() as i32, number as i32, seed + 11) });
        }
        taken.push(there);
    }

    // ───── their shapes ─────
    let reach = a.hypot(b) * 1.35 + drifts::BY_ROCK;
    let here = [0, 1].map(|k| o.at[k] + home[k]);
    let from = [0, 1].map(|k| here[k] - reach);
    let mut heap = Heap {
        corners: vec![],
        parts: vec![],
        tops: Raster::new(from, [0, 1].map(|k| here[k] + reach), cell.max(0.5), NONE),
    };
    let to_place = |p: V3| {
        let q = lie.point(p);
        [q[0] + home[0], q[1] + home[1], q[2]]
    };
    let above = lie.way([0., 0., 1.]);
    for b in &blocks {
        work.step(20).await;
        let bed = &beds[b.bed];
        let mut dice = Dice(b.own | 1);
        dice.roll();
        let m = b.poly.middle();
        let t = bed.to - bed.from;
        let top = lie.point([m[0], m[1], bed.to]);
        let deep = ground(top[0], top[1]);
        if top[2] + 0.3 < deep {
            continue;
        }
        let wide = joints.map(|w| b.poly.long(w)).map(|l| l[1] - l[0]);
        let size = wide[0].max(wide[1]).max(t);
        let full =
            |n: usize, p: [f32; 2]| taken.get(n).is_some_and(|there: &Vec<bool>| high.on(p).is_some_and(|i| there[i]));
        let mut planes: Vec<(V3, f32)> = vec![];
        // how old each face is, less than 0: nobody can see it
        let mut age: Vec<f32> = vec![];
        // how much can break off each: nothing where it lies against another, little along the layers
        let mut loose: Vec<f32> = vec![];
        let mut free: Vec<V3> = vec![];
        let old = if dice.roll() < 0.10 { dice.between(0.1, 0.5) } else { dice.between(0.7, 1.) };
        let count = b.poly.0.len();
        for i in 0..count {
            let (p, q) = (b.poly.0[i], b.poly.0[(i + 1) % count]);
            let (x, y) = (q[0] - p[0], q[1] - p[1]);
            let long = x.hypot(y).max(1e-6);
            let n = [y / long, -x / long];
            let mid = [(p[0] + q[0]) / 2., (p[1] + q[1]) / 2.];
            let shut = [0.25, 0.5, 0.75].iter().all(|k| {
                let near = [p[0] + x * k + n[0] * cell * 0.9, p[1] + y * k + n[1] * cell * 0.9];
                full(b.bed, near)
            });
            // the joint has opened, more so where it is worn
            let gap = if shut { dice.between(0., 0.012) } else { dice.between(0., 0.05) } * size.min(3.);
            let lean = if shut { 0.01 } else { 0.07 } * dice.odd();
            let n3 = unit([n[0], n[1], lean]);
            planes.push((n3, n3[0] * mid[0] + n3[1] * mid[1] + n3[2] * (bed.from + bed.to) / 2. - gap));
            age.push(if !shut && dice.roll() < 0.07 { dice.between(0., 0.35) } else { old });
            loose.push(if shut { 0. } else { 1. });
            if !shut {
                free.push(n3);
            }
        }
        let covered = [m].into_iter().chain(b.poly.0.iter().map(|p| [0, 1].map(|k| m[k] + (p[k] - m[k]) * 0.8)));
        let roof = covered.filter(|p| full(b.bed + 1, *p)).count() == count + 1;
        let on_top = unit([dice.odd() * 0.05, dice.odd() * 0.05, 1.]);
        planes.push((on_top, dot(on_top, [m[0], m[1], bed.to - 0.01 * t])));
        age.push(if roof { 0.1 } else { (old + 0.25).min(1.) });
        loose.push(if roof { 0. } else { 0.35 });
        if !roof {
            free.push(on_top);
        }
        planes.push(([0., 0., -1.], -bed.from + 0.05 + 0.12 * thick));
        age.push(0.1);
        loose.push(0.);
        if free.is_empty() {
            continue;
        }
        // the joints to neighbors are seen only through cracks. From far away nobody sees them
        let ends: Vec<V3> = b.poly.0.iter().flat_map(|p| [[p[0], p[1], bed.from], [p[0], p[1], bed.to]]).collect();
        // edges and corners break off first: weather gets at them from two or three sides
        let cuts = if finest > 5. {
            1
        } else if finest > 0. {
            2
        } else {
            5 + (dice.roll() * 7.) as usize
        };
        for k in 0..cuts {
            let mut sum = [0f32; 3];
            for _ in 0..2 + k % 2 {
                let n = free[((dice.roll() * free.len() as f32) as usize).min(free.len() - 1)];
                let much = dice.between(0.3, 1.);
                sum = [0, 1, 2].map(|k| sum[k] + n[k] * much);
            }
            sum = [0, 1, 2].map(|k| sum[k] + dice.odd() * 0.35);
            let n = unit(sum);
            let much = 0.05 + 0.34 * dice.roll().powi(3);
            let d = Hull::reach(&ends, n) - much * size.min(wide[0].min(wide[1]).min(t) * 1.8);
            planes.push((n, d));
            age.push(if dice.roll() < 0.12 { dice.between(0., 0.4) } else { old });
            loose.push(0.8);
        }
        let hull = Hull { planes };
        let mid = [m[0], m[1], (bed.from + bed.to) / 2.];
        let faces = hull.faces(mid, size);
        // one that nothing holds has settled, and leans
        let held = loose.iter().take(count).filter(|v| **v == 0.).count();
        let much =
            if roof { 0.015 } else { [0.34, 0.20, 0.07][held.min(2)] } * if size > 3. * thick { 0.4 } else { 1. };
        let lean = [dice.odd() * much, dice.odd() * much, dice.odd() * much * 1.3];
        let sunk = size * 0.35 * lean[0].hypot(lean[1]);
        let set = |p: V3| {
            let q = [0, 1, 2].map(|k| p[k] - mid[k]);
            let turned = cross(lean, q);
            [0, 1, 2].map(|k| p[k] + turned[k])
        };
        let to_place = |p: V3| {
            let q = to_place(set(p));
            [q[0], q[1], q[2] - sunk]
        };
        for (i, face) in &faces {
            if hull.planes[*i].0[2] > 0.3 {
                let face: Vec<V3> = face.iter().map(|p| to_place(*p)).collect();
                let (zero, n) = (to_place([0.; 3]), to_place(hull.planes[*i].0));
                heap.cover(&face, unit([0, 1, 2].map(|k| n[k] - zero[k])));
            }
        }
        heap.add(&hull, &faces, &age, &loose, &to_place, above, b.own & (LOOSE - 1));
    }

    (heap, fallen, thick)
}

/// No more than so many stones lie at the foot of one rock.
pub(crate) const STONES: usize = 3600;

/// One that is small enough to lie on sand that came later.
struct Stone {
    at: [f32; 2],
    corners: Range<usize>,
    parts: Range<usize>,
    /// How far up it does, as a share of how much sand there is.
    rises: f32,
}

/// What has come down from a rock: from a heap of blocks some of so many meters, whose layers are so thick, and from a wall
/// whatever lies there. That one is so high without the blocks that stand out of it close by: from afar those are not there.
enum Fallen {
    Heap(Vec<f32>, f32),
    Wall(Vec<Lying>, Raster),
}

/// A stone, where it lies, how large it is, and dice of its own: with those it is the same one in each form of the rock.
pub(crate) struct Lying {
    pub at: [f32; 2],
    pub size: f32,
    pub dice: Dice,
}

/// Blocks that fell broke when they came down: a few large ones, and ever more small ones, for so many meters of foot. `least`:
/// the smallest; `thick`: how thick most layers are; `own`: another number makes others.
pub(crate) fn pieces<'a>(
    fallen: &'a [f32],
    foot: f32,
    least: f32,
    thick: f32,
    own: u32,
    there: Has<'a>,
) -> impl Iterator<Item = (f32, Dice)> + 'a {
    let most = thick * 1.3;
    let many = if there(most) { ((foot * 1.8 * (0.5 / least).powi(2)) as usize).min(STONES) } else { 0 };
    let one = move |k| {
        let mut dice = Dice::new(stir(own as i32, k as i32, 3));
        let size = match fallen.get(k) {
            Some(size) => size * dice.between(0.35, 0.9),
            None => (least / dice.roll().max(1e-4).sqrt()).min(most),
        };
        (size, dice)
    };
    (0..fallen.len() + many).map(one).filter(move |one| there(one.0))
}

/// How far outward a stone goes from the foot of the rock: the larger, the farther it can roll, but most stay close.
pub(crate) fn rolls(size: f32, dice: &mut Dice) -> f32 {
    -(1. - dice.roll() * 0.999).ln() * (2.2 + 2.5 * size.min(2.)) * if dice.roll() < 0.12 { 3.5 } else { 1. }
}

/// The stones round a heap of blocks. `there`: whether this form of it still has some of that size.
async fn scattered(
    t: &Raster,
    fallen: &[f32],
    thick: f32,
    own: u32,
    ground: &Raster,
    there: Has<'_>,
    work: &mut Work,
) -> Vec<Lying> {
    // how far each point is from the rock, in cells
    let away = drifts::away(t, |i| t.v[i] > ground.v[i] + 0.4, work).await;
    let edge: Vec<usize> = (0..t.v.len()).filter(|i| away[*i] > 0. && away[*i] < 1.5).collect();
    let mut all = vec![];
    if edge.is_empty() {
        return all;
    }
    for (size, mut dice) in pieces(fallen, edge.len() as f32 * t.cell, 0.16, thick, own, there) {
        work.step(1).await;
        let p = t.point(edge[((dice.roll() * edge.len() as f32) as usize).min(edge.len() - 1)]);
        let far = rolls(size, &mut dice);
        let (s, c) = (dice.roll() * std::f32::consts::TAU).sin_cos();
        let by = [dice.roll() - 0.5, dice.roll() - 0.5].map(|v| v * t.cell);
        all.push(Lying { at: [p[0] + by[0] + c * far, p[1] + by[1] + s * far], size, dice });
    }
    all
}

/// Lays stones on the sand, and small ones on the ledges of a heap of blocks, too. `until`: at which distance one of that size
/// is gone; `tops`: the rock; `beside`: that beside it, if it is a wall.
async fn stones(
    heap: &mut Heap,
    lying: Vec<Lying>,
    until: impl Fn(f32) -> f32,
    ground: &Raster,
    tops: &Raster,
    beside: Option<&Raster>,
    work: &mut Work,
) -> Vec<Stone> {
    let mut laid = vec![];
    let [w, h] = tops.n;
    for Lying { at, size, mut dice } in lying {
        work.step(9).await;
        let Some(i) = tops.on(at) else { continue };
        // nor so far out that nobody knows how high the sand is
        if i % w == 0 || i % w + 1 == w || i < w || i + w >= w * h {
            continue;
        }
        if beside.is_some_and(|b| b.v[i] > ground.v[i] + 0.4) {
            continue;
        }
        let on_rock = tops.v[i] > ground.v[i] + 0.4;
        // on ledges only small ones stay
        let mut lowest = tops.v[i];
        if on_rock {
            // nobody here knows how deep the plates are worn that a wall is made of there (`rock.wgsl`)
            if beside.is_some() || size > 0.5 {
                continue;
            }
            let all = [i - 1, i + 1, i - w, i + w, i - w - 1, i - w + 1, i + w - 1, i + w + 1].map(|k| tops.v[k]);
            lowest = all.into_iter().fold(lowest, f32::min);
            if tops.v[i] - lowest > 0.35 {
                continue;
            }
        }
        let z = if on_rock { lowest - 0.12 } else { ground.smooth(at) };
        let (corners, parts) = (heap.corners.len(), heap.parts.len());
        stone(heap, [at[0], at[1], z], size, on_rock, until(size), &mut dice);
        if !on_rock && size < 1.3 {
            laid.push(Stone {
                at,
                corners: corners..heap.corners.len(),
                parts: parts..heap.parts.len(),
                rises: ((1.5 - size) * 1.1).clamp(0.25, 1.),
            });
        }
    }
    laid
}

/// A stone by itself: most are longer than wide, and wider than thick, as the layers were they come from. The large ones are
/// what lay between two joints and two layers, and nearly as thick as wide. `until`: at which distance it is gone.
fn stone(heap: &mut Heap, at: V3, size: f32, on_rock: bool, until: f32, dice: &mut Dice) {
    let large = ((size - 0.5) / 1.2).clamp(0., 1.);
    let wide = dice.between(0.28 + 0.06 * large, 0.46 + 0.03 * large);
    let half = [size * 0.5, size * wide, size * wide.min(dice.between(0.14 + 0.1 * large, 0.36 + 0.1 * large))];
    let turn = dice.roll() * std::f32::consts::TAU;
    let (s, c) = turn.sin_cos();
    // it lies on a broad side, more or less
    let up = unit([dice.odd() * 0.45, dice.odd() * 0.45, 1.]);
    let x = unit(cross([-s, c, 0.], up));
    let y = cross(up, x);
    let deep = if on_rock { dice.between(-0.9, 0.) } else { dice.between(-0.5, 0.45) };
    let middle = [at[0], at[1], at[2] + half[2] * deep];
    let lie = move |p: V3| [0, 1, 2].map(|k| middle[k] + x[k] * p[0] + y[k] * p[1] + up[k] * p[2]);
    let mut planes: Vec<(V3, f32)> = vec![];
    for k in 0..6 {
        let mut n = [0.; 3];
        n[k / 2] = if k % 2 == 0 { 1. } else { -1. };
        let n = unit([0, 1, 2].map(|i| n[i] + dice.odd() * if k < 4 { 0.42 } else { 0.16 }));
        planes.push((n, half[k / 2] * dice.between(0.8, 1.)));
    }
    let ends: Vec<V3> = (0..8).map(|k| [0, 1, 2].map(|i| if k >> i & 1 == 0 { -half[i] } else { half[i] })).collect();
    for _ in 0..if size > 1.2 {
        5
    } else if size > 0.5 {
        2
    } else {
        1
    } {
        let n = unit([0, 1, 2].map(|i| (dice.roll() * 2. - 1.) / half[i].sqrt()));
        planes.push((n, Hull::reach(&ends, n) * dice.between(0.62, 0.92)));
    }
    let old = if dice.roll() < 0.25 { dice.between(0.1, 0.5) } else { dice.between(0.6, 1.) };
    let age: Vec<f32> = planes.iter().map(|_| (old + 0.3 * dice.odd()).clamp(0., 1.)).collect();
    let hull = Hull { planes };
    let faces = hull.faces([0.; 3], size);
    let own = dice.stir();
    heap.add(&hull, &faces, &age, &vec![0.8; age.len()], &lie, up, loose(own, until));
}

/// How much of the sky is to be seen between the rocks.
struct Sky<'a> {
    tops: &'a Raster,
    /// How many of the distances to look at.
    far: usize,
}

impl Sky<'_> {
    /// From a point on a block that looks this way.
    fn seen(&self, p: V3, soft: [i8; 4]) -> f32 {
        const WAYS: [[f32; 2]; 6] = [[1., 0.], [0.5, 0.866], [-0.5, 0.866], [-1., 0.], [-0.5, -0.866], [0.5, -0.866]];
        let n = [soft[0], soft[1], soft[2]].map(|v| f32::from(v) / 127.);
        // just outside of the block
        let c = self.tops.cell;
        let p = [p[0] + n[0] * 0.8 * c, p[1] + n[1] * 0.8 * c, p[2] + 0.05];
        let (mut sum, mut all) = (0., 0.);
        for w in WAYS {
            // half of the sky behind a steep face is hidden by the block itself
            let much = (0.35 + 0.65 * (w[0] * n[0] + w[1] * n[1]) + n[2].max(0.) * 0.5).max(0.);
            if much == 0. {
                continue;
            }
            let mut steep = 0f32;
            for far in &[1., 2.4, 6., 15., 40., 100.][..self.far] {
                let far = far * c;
                let h = self.tops.at([p[0] + w[0] * far, p[1] + w[1] * far]);
                steep = steep.max((h - p[2]) / far);
            }
            sum += much / (1. + steep * steep);
            all += much;
        }
        if all > 0. {
            sum / all
        } else {
            0.3
        }
    }
}

/// The camera passes over loose blocks that are no higher than this, as if they were not there.
const PASSED: f32 = 1.2;

/// How high rock, or sand on its foot, stands above the land, softly, for somebody who passes over it. `sand`: with what lies
/// on the foot.
async fn lift(t: &Raster, sand: &Raster, more: &Raster, work: &mut Work) -> Raster {
    let to = [0, 1].map(|k| t.from[k] + t.n[k] as f32 * t.cell);
    // nobody passes over those that are only known so roughly
    let cell = if t.cell < 3. { 1.5 } else { t.cell };
    let mut r = Raster::new(t.from, to, cell, 0.);
    for i in 0..t.v.len() {
        if i % 64 == 0 {
            work.step(2).await;
        }
        let more = more.v[i];
        let up = more.max(t.v[i] - sand.v[i] + more);
        if up > 0. {
            if let Some(k) = r.on(t.point(i)) {
                r.v[k] = r.v[k].max(up);
            }
        }
    }
    // a little farther out, so that nobody gets into it from the side, and then smooth
    for v in &mut r.v {
        *v = -*v;
    }
    r = r.lowest(1);
    let [w, h] = r.n;
    for step in [1, w, 1, w] {
        let from = r.v.clone();
        for (i, v) in r.v.iter_mut().enumerate() {
            let k = [i % w, i / w][usize::from(step != 1)];
            let last = [w, h][usize::from(step != 1)] - 1;
            let (a, b) = (i - k.min(1) * step, i + (last - k).min(1) * step);
            *v = -(from[a].abs() + from[i].abs() * 2. + from[b].abs()) / 4.;
        }
    }
    for v in &mut r.v {
        *v = v.abs();
    }
    r
}

impl Raster {
    /// Between its points, 0 outside.
    pub fn smooth(&self, p: [f32; 2]) -> f32 {
        let [u, v] = [0, 1].map(|k| (p[k] - self.from[k]) / self.cell - 0.5);
        let (i, j) = (u.floor(), v.floor());
        if i < 0. || j < 0. || i + 1. >= self.n[0] as f32 || j + 1. >= self.n[1] as f32 {
            return 0.;
        }
        let (a, b) = (u - i, v - j);
        let k = j as usize * self.n[0] + i as usize;
        let row = |k: usize| self.v[k] * (1. - a) + self.v[k + 1] * a;
        row(k) * (1. - b) + row(k + self.n[0]) * b
    }
}
