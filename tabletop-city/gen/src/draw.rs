//! Things that are drawn many times: shapes and the places where they stand.

use bytemuck::{Pod, Zeroable};

use crate::builder::Buf;
use crate::math::*;

/// The camera, to leave out what is not in view.
#[derive(Clone, Copy, Debug, Default)]
pub struct Eye {
    pub p: P3,
    pub dir: P3,
    /// height of the picture in degrees, and its width divided by its height
    pub fov: f64,
    pub aspect: f64,
    /// right, left, lower and upper side of the view: a spot is inside where n·p + d >= 0
    pub planes: [[f64; 4]; 4],
}
impl Eye {
    /// Whether a ball round a spot lies wholly beyond one side of the view.
    pub fn misses(&self, p: P3, r: f64) -> bool {
        self.planes.iter().any(|q| q[0] * p[0] + q[1] * p[1] + q[2] * p[2] + q[3] < -r)
    }
    /// Whether what was listed for an earlier camera will still do: this one has moved less than 4 m and turned less
    /// than 3 degrees since, and the picture has kept its shape.
    pub fn stays(&self, was: &Eye) -> bool {
        let turn = self.dir[0] * was.dir[0] + self.dir[1] * was.dir[1] + self.dir[2] * was.dir[2];
        dist3(self.p, was.p) < 4.0 && turn > 0.9985 && (self.aspect - was.aspect).abs() < 1e-3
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
        let x = unit3(d);
        let mut z = unit3([-x[2], 0.0, x[0]]);
        let mut y = cross3(z, x);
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
}
impl<T, M> Crowd<T, M> {
    pub fn new(mesh: M, max: usize) -> Self {
        Self { mesh, max, list: Vec::with_capacity(max) }
    }
    pub fn full(&self) -> bool {
        self.list.len() >= self.max
    }
    /// Empties the list to fill it again.
    pub fn restart(&mut self) {
        self.list.clear();
    }
    pub fn put(&mut self, one: T) {
        self.list.push(one);
    }
}
