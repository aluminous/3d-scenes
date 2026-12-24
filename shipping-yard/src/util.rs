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

fn hash2(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}
pub fn hash01(x: i32, y: i32, s: u32) -> f32 {
    (hash2(x, y, s) >> 8) as f32 / 16_777_216.0
}

/// The 256 directions a lattice point of the noise can lean in.
static LEAN: LazyLock<[(f32, f32); 256]> = LazyLock::new(|| {
    std::array::from_fn(|k| {
        let a = k as f32 * (std::f32::consts::TAU / 256.0);
        (a.cos(), a.sin())
    })
});

/// Gradient noise in roughly [-1,1]; `period` wraps the lattice (0 = no wrap).
pub fn perlin2(x: f32, y: f32, period: i32, seed: u32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let (fx, fy) = (x - xi, y - yi);
    let (xi, yi) = (xi as i32, yi as i32);
    let w = |v: i32| if period > 0 { v.rem_euclid(period) } else { v };
    let u = fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0);
    let v = fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0);
    let lean = &*LEAN;
    let g = |ix: i32, iy: i32, dx: f32, dy: f32| {
        let (c, s) = lean[(hash2(w(ix), w(iy), seed) & 255) as usize];
        dx * c + dy * s
    };
    let a = g(xi, yi, fx, fy);
    let b = g(xi + 1, yi, fx - 1.0, fy);
    let c = g(xi, yi + 1, fx, fy - 1.0);
    let d = g(xi + 1, yi + 1, fx - 1.0, fy - 1.0);
    lerp(lerp(a, b, u), lerp(c, d, u), v) * 1.5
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

/// Worley distances (F1, F2) on a wrapped lattice.
pub fn worley2(x: f32, y: f32, period: i32, seed: u32) -> (f32, f32) {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let (mut f1, mut f2) = (9.0f32, 9.0f32);
    for j in -1..=1 {
        for i in -1..=1 {
            let (cx, cy) = (xi + i, yi + j);
            let (wx, wy) = if period > 0 {
                (cx.rem_euclid(period), cy.rem_euclid(period))
            } else {
                (cx, cy)
            };
            let h = hash2(wx, wy, seed);
            let px = cx as f32 + (h & 0xffff) as f32 / 65536.0;
            let py = cy as f32 + (h >> 16) as f32 / 65536.0;
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d < f1 {
                f2 = f1;
                f1 = d;
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    (f1, f2)
}

/// Any unit vector perpendicular to `v`.
pub fn perp(v: Vec3) -> Vec3 {
    let a = if v.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    v.cross(a).normalize_or(Vec3::X)
}
