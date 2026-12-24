//! The view camera: matrices, and what follows from where it stands. Matrices are kept column by column and in f32, as the graphics card
//! gets them.
use crate::{math::*, sheets::Camera};

pub type M4 = [f32; 16];

pub const NEAR: f64 = 0.8;
pub const FAR: f64 = 7600.0;

fn times(a: &M4, b: &M4) -> M4 {
    std::array::from_fn(|i| (0..4).map(|k| a[k * 4 + i % 4] as f64 * b[i / 4 * 4 + k] as f64).sum::<f64>() as f32)
}
/// Moves what a matrix is about to see.
pub fn moved(mut m: M4, by: V3) -> M4 {
    for r in 0..3 {
        m[12 + r] = (m[12 + r] as f64 + (0..3).map(|c| m[c * 4 + r] as f64 * by[c]).sum::<f64>()) as f32;
    }
    m
}
/// One of the planes that bound what a matrix sees: whatever is inside gives a positive number. `wide` above 1 opens it up a little.
pub fn plane(m: &M4, axis: usize, sign: f64, wide: f64) -> [f64; 4] {
    [0, 4, 8, 12].map(|c| m[c + 3] as f64 * wide + sign * m[c + axis] as f64)
}

/// The city from one place, on a page of one size. Distances are measured from the eye.
#[derive(Clone)]
pub struct View {
    pub eye: V3,
    /// Where the eye looks: level bearing, and how steeply up.
    pub towards: V3,
    /// Which way the page faces; what lies across it and up it.
    pub ahead: V3,
    pub across: V3,
    pub up: V3,
    pub m: M4,
    /// How far the lens is shifted up, and half the page's height, one metre away.
    pub shift: f64,
    pub half: f64,
    /// The page in pixels.
    pub size: P2,
    /// Metres to a reference pixel, one metre away.
    pub fine: f64,
}
impl View {
    /// `px`: pixels to a reference pixel.
    pub fn new(c: &Camera, size: P2, px: f64) -> Self {
        // the tilt is split between turning the head and shifting the lens, like the rising front of a view camera: looking up or down
        // keeps the towers upright
        let turn = c.pitch * 0.34;
        let (shift, half, aspect) = ((c.pitch - turn).tan(), (c.fov / 2.0).tan(), size[0] / size[1]);
        let ((sy, cy), (sp, cp)) = (c.yaw.sin_cos(), turn.sin_cos());
        let (ahead, across) = ([sy * cp, sp, cy * cp], [-cy, 0.0, sy]);
        let up = cross(across, ahead);

        let f = 1.0 / half;
        let mut lens = [0.0; 16];
        lens[0] = (f / aspect) as f32;
        lens[5] = f as f32;
        lens[9] = (f * shift) as f32;
        lens[10] = ((FAR + NEAR) / (NEAR - FAR)) as f32;
        lens[11] = -1.0;
        lens[14] = (2.0 * FAR * NEAR / (NEAR - FAR)) as f32;
        let mut turned = [0.0; 16];
        for i in 0..3 {
            turned[i * 4] = across[i] as f32;
            turned[i * 4 + 1] = up[i] as f32;
            turned[i * 4 + 2] = -ahead[i] as f32;
        }
        turned[15] = 1.0;
        View {
            eye: c.p,
            towards: [sy, c.pitch.sin(), cy],
            ahead,
            across,
            up,
            m: times(&lens, &turned),
            shift,
            half,
            size,
            fine: 2.0 * half / (size[1] / px),
        }
    }
    fn focal(&self) -> f64 {
        self.size[1] / 2.0 / self.half
    }
    /// How far the page has turned since another view, in pixels.
    pub fn turned(&self, from: &View) -> f64 {
        let zoom = |i: usize| (self.focal() / self.size[i] - from.focal() / from.size[i]).abs() * self.size[i];
        dist(self.ahead, from.ahead).max(dist(self.up, from.up)) * self.focal() + zoom(0) + zoom(1)
    }
    /// How far something at p is along the view is a sum of its coordinates, each times one of these.
    pub fn along(&self) -> V3 {
        [3, 7, 11].map(|i| self.m[i] as f64)
    }
    /// Where on the page, 0 to 1, a level line in this direction runs to.
    pub fn vanish(&self, heading: f64) -> Option<P2> {
        let d = [heading.sin(), 0.0, heading.cos()];
        let far = dot(d, self.ahead);
        let level = norm([self.ahead[0], 0.0, self.ahead[2]]);
        (dot(d, level) >= 0.12).then(|| {
            let (x, y) = (dot(d, self.across) / far, dot(d, self.up) / far);
            [x / (self.half * self.size[0] / self.size[1]) * 0.5 + 0.5, (y - self.shift) / self.half * 0.5 + 0.5]
        })
    }
}
