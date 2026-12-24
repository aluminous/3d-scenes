//! Vectors, matrices, chance and noise. Everything is worked out in `f64`; `f32` begins where data goes to the graphics card.

pub use std::f64::consts::{PI, TAU};

pub type V3 = [f64; 3];
/// Column by column.
pub type Mat4 = [f32; 16];

/// Unlike [`f64::clamp`] it does not panic on odd bounds.
pub fn clamp(x: f64, a: f64, b: f64) -> f64 {
    if x < a {
        a
    } else if x > b {
        b
    } else {
        x
    }
}

pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// 0 up to `a`, 1 from `b` on, smooth in between. `a` may be the larger one: then it falls.
pub fn sstep(a: f64, b: f64, x: f64) -> f64 {
    let x = clamp((x - a) / (b - a), 0., 1.);
    x * x * (3. - 2. * x)
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// A zero vector stays as it is.
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    if l == 0. {
        a
    } else {
        [a[0] / l, a[1] / l, a[2] / l]
    }
}

pub fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

pub fn hypot(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// Rounds halves up, as JavaScript does.
pub fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub fn mul4(a: &Mat4, b: &Mat4) -> Mat4 {
    std::array::from_fn(|i| {
        let (c, r) = (i / 4, i % 4);
        (0..4).map(|k| f64::from(a[k * 4 + r]) * f64::from(b[c * 4 + k])).sum::<f64>() as f32
    })
}

/// A camera's projection: height of view, width to height, near and far. Depth runs from -1 to 1.
pub fn persp(fov: f64, aspect: f64, near: f64, far: f64) -> Mat4 {
    let t = 1. / (fov / 2.).tan();
    let mut o = [0f32; 16];
    o[0] = (t / aspect) as f32;
    o[5] = t as f32;
    o[10] = ((far + near) / (near - far)) as f32;
    o[11] = -1.;
    o[14] = (2. * far * near / (near - far)) as f32;
    o
}

/// The view from `p`, given where right, up and forward point.
pub fn view(p: V3, r: V3, u: V3, f: V3) -> Mat4 {
    [r[0], u[0], -f[0], 0., r[1], u[1], -f[1], 0., r[2], u[2], -f[2], 0., -dot(r, p), -dot(u, p), dot(f, p), 1.]
        .map(|v| v as f32)
}

/// A box that is `s` to either side and reaches from `near` to `far`.
pub fn ortho(s: f64, near: f64, far: f64) -> Mat4 {
    let mut o = [0f32; 16];
    o[0] = (1. / s) as f32;
    o[5] = (1. / s) as f32;
    o[10] = (-2. / (far - near)) as f32;
    o[14] = (-(far + near) / (far - near)) as f32;
    o[15] = 1.;
    o
}

pub fn inverse(m: &Mat4) -> Mat4 {
    let a = m.map(f64::from);
    // the determinants of the 2x2 blocks of the upper and of the lower half
    let s = |i: usize, j: usize| a[i] * a[4 + j] - a[j] * a[4 + i];
    let c = |i: usize, j: usize| a[8 + i] * a[12 + j] - a[8 + j] * a[12 + i];
    let (b00, b01, b02, b03, b04, b05) = (s(0, 1), s(0, 2), s(0, 3), s(1, 2), s(1, 3), s(2, 3));
    let (b06, b07, b08, b09, b10, b11) = (c(0, 1), c(0, 2), c(0, 3), c(1, 2), c(1, 3), c(2, 3));
    let d = 1. / (b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06);
    [
        a[5] * b11 - a[6] * b10 + a[7] * b09,
        a[2] * b10 - a[1] * b11 - a[3] * b09,
        a[13] * b05 - a[14] * b04 + a[15] * b03,
        a[10] * b04 - a[9] * b05 - a[11] * b03,
        a[6] * b08 - a[4] * b11 - a[7] * b07,
        a[0] * b11 - a[2] * b08 + a[3] * b07,
        a[14] * b02 - a[12] * b05 - a[15] * b01,
        a[8] * b05 - a[10] * b02 + a[11] * b01,
        a[4] * b10 - a[5] * b08 + a[7] * b06,
        a[1] * b08 - a[0] * b10 - a[3] * b06,
        a[12] * b04 - a[13] * b02 + a[15] * b00,
        a[9] * b02 - a[8] * b04 - a[11] * b00,
        a[5] * b07 - a[4] * b09 - a[6] * b06,
        a[0] * b09 - a[1] * b07 + a[2] * b06,
        a[13] * b01 - a[12] * b03 - a[14] * b00,
        a[8] * b03 - a[9] * b01 + a[10] * b00,
    ]
    .map(|v| (v * d) as f32)
}

/// Chance that comes out the same every time (mulberry32). The world is drawn from it, so the order of the draws matters.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: i64) -> Self {
        Self(seed as u32)
    }

    /// From 0 to just under 1.
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let s = self.0;
        let t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4294967296.
    }

    /// `width` wide and evenly to both sides of 0.
    pub fn around(&mut self, width: f64) -> f64 {
        (self.next() - 0.5) * width
    }

    /// A whole number below `n`.
    pub fn below(&mut self, n: u32) -> u32 {
        (self.next() * f64::from(n)) as u32
    }

    pub fn angle(&mut self) -> f64 {
        self.next() * TAU
    }
}

/// A number from 0 to just under 1 for a point of a lattice. The shaders have the same (`hsh` in `land.wgsl`).
pub fn hash(x: i32, y: i32, seed: i32) -> f64 {
    let h =
        x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(seed.wrapping_mul(1274126177));
    let h = h as u32;
    let h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    f64::from(h ^ (h >> 16)) / 4294967296.
}

/// Value noise, 0 to 1. `period`: after how many cells it repeats, 0 for never.
pub fn noise(x: f64, y: f64, seed: i32, period: i32) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (f, g) = (x - i, y - j);
    let ease = |f: f64| f * f * f * (f * (f * 6. - 15.) + 10.);
    let (u, v) = (ease(f), ease(g));
    let wrap = |k: i32| if period == 0 { k } else { k.rem_euclid(period) };
    let (i0, i1) = (wrap(i as i32), wrap(i as i32 + 1));
    let (j0, j1) = (wrap(j as i32), wrap(j as i32 + 1));
    mix(mix(hash(i0, j0, seed), hash(i1, j0, seed), u), mix(hash(i0, j1, seed), hash(i1, j1, seed), u), v)
}

/// Several layers of noise, each finer and fainter than the last.
pub fn fbm(mut x: f64, mut y: f64, octaves: i32, seed: i32) -> f64 {
    let (mut a, mut r, mut n) = (0.5, 0., 0.);
    for i in 0..octaves {
        r += a * noise(x, y, seed + i, 0);
        n += a;
        a *= 0.5;
        x = x * 2.03 + 17.1;
        y = y * 2.03 + 9.7;
    }
    r / n
}
