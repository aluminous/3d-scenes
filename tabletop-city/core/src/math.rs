//! Matrices and vectors for the camera. Everything is worked out in double precision and handed over in single.

pub use tabletop_gen::math::{clamp, lerp, smooth, P3};

pub fn add(a: P3, b: P3, k: f64) -> P3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
pub fn sub(a: P3, b: P3) -> P3 {
    add(a, b, -1.0)
}
pub fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: P3) -> f64 {
    dot(a, a).sqrt()
}
pub fn normal(a: P3) -> P3 {
    let l = length(a).max(1e-12);
    a.map(|v| v / l)
}
pub fn mix3(a: P3, b: P3, k: f64) -> P3 {
    [lerp(a[0], b[0], k), lerp(a[1], b[1], k), lerp(a[2], b[2], k)]
}
/// The same direction as an angle between -π and π.
pub fn wrap(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}

/// Four columns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mat(pub [[f64; 4]; 4]);

impl Mat {
    pub fn mul(&self, o: &Mat) -> Mat {
        Mat(o.0.map(|c| std::array::from_fn(|r| (0..4).map(|k| self.0[k][r] * c[k]).sum())))
    }
    pub fn point(&self, p: P3) -> [f64; 4] {
        std::array::from_fn(|r| self.0[0][r] * p[0] + self.0[1][r] * p[1] + self.0[2][r] * p[2] + self.0[3][r])
    }
    pub fn row(&self, r: usize) -> [f64; 4] {
        self.0.map(|c| c[r])
    }
    /// The same view, but every pixel shows what lies this far beside it, to the right and up. 1 is half of the picture.
    pub fn beside(&self, [right, up]: [f64; 2]) -> Mat {
        // y points down, see `perspective`
        Mat(self.0.map(|[x, y, z, w]| [x - right * w, y + up * w, z, w]))
    }
    pub fn single(&self) -> [[f32; 4]; 4] {
        self.0.map(|c| c.map(|v| v as f32))
    }
}

/// Where something is and how it is turned.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stand {
    pub x: P3,
    pub y: P3,
    pub z: P3,
    pub p: P3,
}
impl Stand {
    /// Stands at p and looks at t; `back` points from t to the camera.
    pub fn looking(p: P3, t: P3) -> Self {
        let z = normal(sub(p, t));
        let x = normal(cross([0.0, 1.0, 0.0], z));
        Self { x, y: cross(z, x), z, p }
    }
    /// From its own space to the world.
    pub fn outward(&self) -> Mat {
        let col = |v: P3, w| [v[0], v[1], v[2], w];
        Mat([col(self.x, 0.0), col(self.y, 0.0), col(self.z, 0.0), col(self.p, 1.0)])
    }
    /// From the world to its own space.
    pub fn inward(&self) -> Mat {
        let (x, y, z) = (self.x, self.y, self.z);
        let row = |k: usize| [x[k], y[k], z[k], 0.0];
        Mat([row(0), row(1), row(2), [-dot(x, self.p), -dot(y, self.p), -dot(z, self.p), 1.0]])
    }
    pub fn outside(&self, v: P3) -> P3 {
        add(add(add(self.p, self.x, v[0]), self.y, v[1]), self.z, v[2])
    }
    pub fn inside(&self, v: P3) -> P3 {
        let d = sub(v, self.p);
        [dot(d, self.x), dot(d, self.y), dot(d, self.z)]
    }
}

/// A lens: `spread` is half the width and height of the view one metre away. Depth goes from 0 to 1; y points down,
/// because pictures are kept with their lowest row first.
pub fn perspective(spread: [f64; 2], near: f64, far: f64) -> Mat {
    let k = far / (near - far);
    Mat([
        [1.0 / spread[0], 0.0, 0.0, 0.0],
        [0.0, -1.0 / spread[1], 0.0, 0.0],
        [0.0, 0.0, k, -1.0],
        [0.0, 0.0, k * near, 0.0],
    ])
}
/// A view without perspective, `half` metres to each side.
pub fn orthographic(half: f64, near: f64, far: f64) -> Mat {
    let k = 1.0 / (near - far);
    Mat([[1.0 / half, 0.0, 0.0, 0.0], [0.0, -1.0 / half, 0.0, 0.0], [0.0, 0.0, k, 0.0], [0.0, 0.0, k * near, 1.0]])
}

/// The six sides of what a camera sees: right, left, lower, upper, near, far. Inside, n·p + d is not negative.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sides(pub [[f64; 4]; 6]);
impl Sides {
    pub fn of(clip: &Mat) -> Self {
        let (x, y, z, w) = (clip.row(0), clip.row(1), clip.row(2), clip.row(3));
        let side = |a: [f64; 4], k: f64| -> [f64; 4] { std::array::from_fn(|i| w[i] + a[i] * k) };
        // y points down in the picture
        let sides = [side(x, -1.0), side(x, 1.0), side(y, -1.0), side(y, 1.0), z, side(z, -1.0)];
        Self(sides.map(|s| {
            let l = length([s[0], s[1], s[2]]).max(1e-12);
            s.map(|v| v / l)
        }))
    }
    /// Whether a ball lies at least partly inside.
    pub fn meets(&self, p: P3, r: f64) -> bool {
        self.0.iter().all(|s| s[0] * p[0] + s[1] * p[1] + s[2] * p[2] + s[3] >= -r)
    }
}
