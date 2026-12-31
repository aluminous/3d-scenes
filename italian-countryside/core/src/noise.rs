//! Deterministic random numbers and gradient noise for world building.

use glam::{Vec2, Vec3, vec2, vec3};

/// Small, fast generator (SplitMix64).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in 0..1.
    pub fn f(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// Uniform in -1..1.
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.bits() % n.max(1) as u64) as usize
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    /// A whole number, `x` on average.
    pub fn about(&mut self, x: f32) -> usize {
        x.floor() as usize + self.chance(x.fract()) as usize
    }
    pub fn dir(&mut self) -> Vec3 {
        let z = self.s();
        let a = self.f() * std::f32::consts::TAU;
        let r = (1.0 - z * z).max(0.0).sqrt();
        vec3(r * a.cos(), z, r * a.sin())
    }
    pub fn disk(&mut self) -> Vec2 {
        let a = self.f() * std::f32::consts::TAU;
        vec2(a.cos(), a.sin()) * self.f().sqrt()
    }
}

/// Mixes a place on a lattice into 32 random bits. `hash2` in `land.wgsl` does the same.
pub fn h2(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// 2D gradient noise, about -1..1.
pub fn noise2(p: Vec2, seed: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let (ix, iy) = (i.x as i32, i.y as i32);
    let g = |dx: i32, dy: i32| {
        let h = h2(ix + dx, iy + dy, seed) & 7;
        let (x, y) = (f.x - dx as f32, f.y - dy as f32);
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        match h {
            0 => x,
            1 => -x,
            2 => y,
            3 => -y,
            4 => (x + y) * D,
            5 => (x - y) * D,
            6 => (y - x) * D,
            _ => -(x + y) * D,
        }
    };
    let (u, v) = (fade(f.x), fade(f.y));
    let (a, b) = (g(0, 0), g(0, 1));
    let a = a + (g(1, 0) - a) * u;
    let b = b + (g(1, 1) - b) * u;
    (a + (b - a) * v) * 1.5
}

pub fn fbm2(mut p: Vec2, octaves: u32, seed: u32) -> f32 {
    let (mut a, mut s) = (0.5, 0.0);
    for i in 0..octaves {
        s += a * noise2(p, seed.wrapping_add(i * 131));
        p = vec2(p.x * 1.62 - p.y * 1.18, p.x * 1.18 + p.y * 1.62);
        a *= 0.5;
    }
    s
}

/// Ridged fbm, 0..1 with sharp crests.
pub fn ridge2(mut p: Vec2, octaves: u32, seed: u32) -> f32 {
    let (mut a, mut s, mut w) = (0.5, 0.0, 1.0);
    for i in 0..octaves {
        let n = 1.0 - noise2(p, seed.wrapping_add(i * 57)).abs();
        let n = n * n * w;
        w = (n * 1.6).clamp(0.0, 1.0);
        s += a * n;
        p = vec2(p.x * 1.62 - p.y * 1.18, p.x * 1.18 + p.y * 1.62);
        a *= 0.5;
    }
    s
}

/// 3D gradient noise, about -1..1.
pub fn noise3(p: Vec3, seed: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let c = [i.x as i32, i.y as i32, i.z as i32];
    let g = |dx: i32, dy: i32, dz: i32| {
        let h = h2(c[0] + dx, c[1] + dy, seed ^ (c[2] + dz) as u32 ^ (((c[2] + dz) as u32) << 9)) & 15;
        let q = f - vec3(dx as f32, dy as f32, dz as f32);
        let u = if h < 8 { q.x } else { q.y };
        let v = if h < 4 {
            q.y
        } else if h == 12 || h == 14 {
            q.x
        } else {
            q.z
        };
        (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
    };
    let (u, v, w) = (fade(f.x), fade(f.y), fade(f.z));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = l(g(0, 0, 0), g(1, 0, 0), u);
    let x10 = l(g(0, 1, 0), g(1, 1, 0), u);
    let x01 = l(g(0, 0, 1), g(1, 0, 1), u);
    let x11 = l(g(0, 1, 1), g(1, 1, 1), u);
    l(l(x00, x10, v), l(x01, x11, v), w)
}

pub fn fbm3(mut p: Vec3, octaves: u32, seed: u32) -> f32 {
    let (mut a, mut s) = (0.5, 0.0);
    for i in 0..octaves {
        s += a * noise3(p, seed.wrapping_add(i * 131));
        p = p * 2.03 + vec3(1.7, 9.2, 4.1);
        a *= 0.5;
    }
    s
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smooth maximum with blend width `k`.
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    -smax(-a, -b, k)
}
