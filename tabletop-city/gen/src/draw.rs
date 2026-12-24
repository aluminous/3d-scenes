//! Things that are drawn many times: shapes and the places where they stand.

use bytemuck::{Pod, Zeroable};

use crate::builder::Buf;
use crate::math::*;

/// The camera, to leave out what is not in view.
#[derive(Clone, Copy, Debug, Default)]
pub struct Eye {
    pub p: P3,
    pub dir: P3,
    /// height of the picture in degrees
    pub fov: f64,
    /// right, left, lower and upper side of the view: a spot is inside where n·p + d >= 0
    pub planes: [[f64; 4]; 4],
}
impl Eye {
    /// Whether a ball round a spot lies wholly beyond one side of the view.
    pub fn misses(&self, p: P3, r: f64) -> bool {
        self.planes.iter().any(|q| q[0] * p[0] + q[1] * p[1] + q[2] * p[2] + q[3] < -r)
    }
}

/// A vehicle, a sign or a bench.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Thing {
    /// place, size
    pub a: [f32; 4],
    /// heading, lights
    pub b: [f32; 4],
    pub col: [u8; 4],
}
/// A person or a dog.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Figure {
    /// place, size
    pub a: [f32; 4],
    /// heading on the plan, phase of the step, length of the step
    pub b: [f32; 4],
    /// colours of the upper and the lower half
    pub c: [u8; 4],
    pub d: [u8; 4],
}
/// Anything that is turned and stretched: three rows of a matrix, then two numbers of its own.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Placed {
    pub m: [[f32; 4]; 3],
    pub own: [f32; 2],
}
impl Placed {
    /// x points along d, y up; `roll` leans it sideways.
    pub fn along(p: P3, d: P3, s: f64, roll: f64) -> Self {
        let norm = |v: P3| {
            let l = or1(hypot3(v[0], v[1], v[2]));
            v.map(|c| c / l)
        };
        let x = norm(d);
        let mut z = norm([-x[2], 0.0, x[0]]);
        let mut y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
        if roll != 0.0 {
            let (c, n, old) = (cos(roll), sin(roll), y);
            for k in 0..3 {
                y[k] = y[k] * c + z[k] * n;
                z[k] = z[k] * c - old[k] * n;
            }
        }
        let m = std::array::from_fn(|k| [x[k] * s, y[k] * s, z[k] * s, p[k]].map(|v| v as f32));
        Self { m, own: [0.0; 2] }
    }
    /// Turned by an angle round the upright axis and stretched along its own axes.
    pub fn turned(p: P3, angle: f64, s: P3) -> Self {
        let (sn, cs) = (sin(angle), cos(angle));
        let rows = [[cs * s[0], 0.0, sn * s[2], p[0]], [0.0, s[1], 0.0, p[1]], [-sn * s[0], 0.0, cs * s[2], p[2]]];
        Self { m: rows.map(|r| r.map(|v| v as f32)), own: [0.0; 2] }
    }
}

/// One corner of a tree crown or trunk.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct TreeVertex {
    pub pos: [f32; 3],
    pub nor: [f32; 3],
    /// how much light reaches it; 1 for bark
    pub uv: [f32; 2],
}
/// One corner of a leaf.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct LeafVertex {
    /// where the leaf grows
    pub pos: [f32; 3],
    /// from there to the corner
    pub off: [f32; 3],
    pub nor: [f32; 3],
    pub uv: [f32; 2],
}
#[derive(Clone, Debug, Default)]
pub struct Mesh<V> {
    pub v: Vec<V>,
    pub idx: Vec<u32>,
}

/// A shape and all the places where it is drawn at the moment.
#[derive(Clone, Debug)]
pub struct Crowd<T, M = Buf> {
    pub mesh: M,
    /// the list never grows beyond this
    pub max: usize,
    pub list: Vec<T>,
    /// the list has changed since the last frame
    pub fresh: bool,
}
impl<T, M> Crowd<T, M> {
    pub fn new(mesh: M, max: usize) -> Self {
        Self { mesh, max, list: Vec::with_capacity(max), fresh: true }
    }
    pub fn full(&self) -> bool {
        self.list.len() >= self.max
    }
    /// Empties the list to fill it again.
    pub fn restart(&mut self) {
        self.fresh |= !self.list.is_empty();
        self.list.clear();
    }
    pub fn put(&mut self, one: T) {
        self.fresh = true;
        self.list.push(one);
    }
}
