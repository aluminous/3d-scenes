//! Random numbers and noise for the generators, camera axes, and the numbers shared with the shaders.
use glam::{Vec2, Vec3, vec2, vec3};
use std::sync::LazyLock;

/// Numbers that Rust writes into vertices and the shaders switch on: a module
/// of constants, and `WGSL` with the same list under a prefix.
macro_rules! shared_ids {
    ($(#[$doc:meta])* $module:ident, $prefix:literal, $($name:ident = $n:literal),* $(,)?) => {
        $(#[$doc])*
        pub mod $module {
            $(pub const $name: u8 = $n;)*
            pub const WGSL: &str = concat!($("const ", $prefix, stringify!($name), ": u32 = ", $n, "u;\n"),*);
        }
    };
}
pub(crate) use shared_ids;

/// Forward, right and up for a heading and tilt.
pub fn basis(yaw: f32, pitch: f32) -> (Vec3, Vec3, Vec3) {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let f = vec3(sy * cp, sp, -cy * cp);
    let r = vec3(cy, 0.0, sy);
    (f, r, r.cross(f))
}

#[derive(Clone)]
pub struct Rng(u64, u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut r = Rng(0, (seed << 1) | 1);
        r.u32();
        r.0 = r.0.wrapping_add(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        r.u32();
        r.u32();
        r
    }
    pub fn u32(&mut self) -> u32 {
        let old = self.0;
        self.0 = old.wrapping_mul(6364136223846793005).wrapping_add(self.1);
        let xs = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xs.rotate_right(rot)
    }
    /// Uniform in [0,1).
    pub fn f(&mut self) -> f32 {
        (self.u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// Uniform in [-m, m).
    pub fn s(&mut self, m: f32) -> f32 {
        self.r(-m, m)
    }
    pub fn n(&mut self, count: usize) -> usize {
        ((self.f() * count as f32) as usize).min(count.saturating_sub(1))
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.n(v.len())]
    }
    pub fn unit(&mut self) -> Vec3 {
        let z = self.s(1.0);
        let a = self.f() * std::f32::consts::TAU;
        let r = (1.0 - z * z).max(0.0).sqrt();
        vec3(r * a.cos(), z, r * a.sin())
    }
    pub fn in_ball(&mut self) -> Vec3 {
        self.unit() * self.f().cbrt()
    }
    pub fn in_disc(&mut self) -> Vec2 {
        let a = self.f() * std::f32::consts::TAU;
        let r = self.f().sqrt();
        vec2(r * a.cos(), r * a.sin())
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn hash2(x: i32, y: i32, s: u32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}
pub fn hash01(x: i32, y: i32, s: u32) -> f32 {
    (hash2(x, y, s) >> 8) as f32 / 16_777_216.0
}

/// Which way a lattice point of the noise leans: one of 256 directions.
pub fn lean(x: i32, y: i32, seed: u32) -> Vec2 {
    static LEAN: LazyLock<[Vec2; 256]> =
        LazyLock::new(|| std::array::from_fn(|k| Vec2::from_angle(k as f32 * (std::f32::consts::TAU / 256.0))));
    LEAN[(hash2(x, y, seed) & 255) as usize]
}

/// Gradient noise at `p` in 0..1 of a lattice cell whose corners lean like this.
pub fn in_cell(p: Vec2, [a, b, c, d]: [Vec2; 4]) -> f32 {
    let t = p * p * p * (p * (p * 6.0 - 15.0) + 10.0);
    let low = lerp(p.dot(a), (p - Vec2::X).dot(b), t.x);
    let high = lerp((p - Vec2::Y).dot(c), (p - Vec2::ONE).dot(d), t.x);
    lerp(low, high, t.y) * 1.5
}

/// Gradient noise in roughly [-1,1]; `period` wraps the lattice (0 = no wrap).
pub fn perlin2(x: f32, y: f32, period: i32, seed: u32) -> f32 {
    let p = vec2(x, y);
    let c = p.floor().as_ivec2();
    let wrap = |v: i32| if period > 0 { v.rem_euclid(period) } else { v };
    let (x0, x1, y0, y1) = (wrap(c.x), wrap(c.x + 1), wrap(c.y), wrap(c.y + 1));
    in_cell(p - p.floor(), [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| lean(x, y, seed)))
}

pub fn fbm2(x: f32, y: f32, period: i32, oct: u32, seed: u32) -> f32 {
    let (mut s, mut a, mut f, mut n) = (0.0, 0.5, 1.0, 0.0);
    for o in 0..oct {
        s += a * perlin2(x * f, y * f, period * f as i32, seed + o * 17);
        n += a;
        a *= 0.5;
        f *= 2.0;
    }
    s / n
}

/// Any unit vector perpendicular to `v`.
pub fn perp(v: Vec3) -> Vec3 {
    let a = if v.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    v.cross(a).normalize_or(Vec3::X)
}
