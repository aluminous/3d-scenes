//! Seeded random numbers and gradient noise.
use crate::maths::{cos, sin};
use std::f64::consts::PI;

/// Random numbers from a seed (mulberry32). Everything in the forest depends on the order in which they are drawn.
#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(seed)
    }

    /// The next number, from 0 up to but not including 1.
    #[allow(clippy::should_implement_trait)] // it never ends, so there is nothing to wrap in an Option
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(self.0 | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }

    /// The next number, between -1 and 1.
    pub fn signed(&mut self) -> f64 {
        self.next() * 2.0 - 1.0
    }

    /// One of `count` choices, numbered from 0.
    pub fn below(&mut self, count: usize) -> usize {
        (self.next() * count as f64) as usize
    }
}

pub fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Goes from 0 at `a` to 1 at `b` without a corner at either end. `a` may be the larger one.
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp01((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}

/// Gradient noise in two dimensions, about -1 to 1.
#[derive(Clone)]
pub struct Noise {
    shuffled: [u8; 512],
    slopes: [[f64; 2]; 256],
}

impl Noise {
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let mut order: [u8; 256] = std::array::from_fn(|i| i as u8);
        for i in (1..256).rev() {
            order.swap(i, rng.below(i + 1));
        }
        let slope = |i: usize| {
            let a = i as f64 / 256.0 * PI * 2.0;
            // rounded, because the forest was first grown with numbers that small
            [cos(a), sin(a)].map(|slope| f64::from(slope as f32))
        };
        Noise { shuffled: std::array::from_fn(|i| order[i % 256]), slopes: std::array::from_fn(slope) }
    }

    pub fn n2(&self, x: f64, y: f64) -> f64 {
        let (cell_x, cell_y) = (floor(x), floor(y));
        let (dx, dy) = (x - f64::from(cell_x), y - f64::from(cell_y));
        let (left, top) = (cell_x as u8, cell_y as u8);
        let (right, bottom) = (left.wrapping_add(1), top.wrapping_add(1));
        let (u, v) = (fade(dx), fade(dy));
        let a = self.pull(left, top, dx, dy);
        let b = self.pull(right, top, dx - 1.0, dy);
        let c = self.pull(left, bottom, dx, dy - 1.0);
        let d = self.pull(right, bottom, dx - 1.0, dy - 1.0);
        // the order of these sums decides the last digit, and erosion makes other valleys of another last digit
        let (across, across_next) = (u * (b - a), u * (d - c));
        1.5 * (a + across + v * (c + across_next - a - across))
    }

    /// How far the slope at a corner of the grid lifts a point `dx`, `dy` away from it.
    fn pull(&self, x: u8, y: u8, dx: f64, dy: f64) -> f64 {
        let i = self.shuffled[usize::from(self.shuffled[usize::from(x)]) + usize::from(y)];
        let [slope_x, slope_y] = self.slopes[usize::from(i)];
        slope_x * dx + slope_y * dy
    }

    /// Several layers of noise, each twice as fine and half as strong as the last.
    pub fn fbm(&self, x: f64, y: f64, octaves: u32) -> f64 {
        let (mut sum, mut strength, mut scale) = (0.0, 0.5, 1.0);
        for i in 0..octaves {
            sum += strength * self.n2(x * scale + f64::from(i) * 17.3, y * scale);
            strength *= 0.5;
            scale *= 2.0;
        }
        sum
    }

    /// Layered noise folded into sharp crests, for mountains.
    pub fn ridge(&self, x: f64, y: f64, octaves: u32) -> f64 {
        let (mut sum, mut strength, mut scale, mut weight) = (0.0, 0.5, 1.0, 1.0);
        for i in 0..octaves {
            let i = f64::from(i);
            let crest = 1.0 - self.n2(x * scale + i * 31.7, y * scale + i * 11.1).abs();
            let crest = crest * crest;
            sum += strength * crest * weight;
            weight = clamp01(crest * 1.6);
            strength *= 0.5;
            scale *= 2.03;
        }
        sum
    }
}

/// The next whole number below. Without SSE 4.1 this is much faster than the one of the standard library.
fn floor(x: f64) -> i32 {
    let whole = x as i32;
    whole - i32::from(f64::from(whole) > x)
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
