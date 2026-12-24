//! Drops thrown off the water. They fly on the CPU, fall back in, and are drawn as streaks.

use std::f64::consts::TAU;

use crate::math::{V3, clamp01, random, v3};
use crate::ocean::HALF;

pub const MOST: usize = 1400;

struct Drop {
    p: V3,
    v: V3,
    size: f64,
    age: f64,
    life: f64,
    mist: bool,
}

#[derive(Default)]
pub struct Spray {
    drops: Vec<Drop>,
    /// x, z and size of the bigger drops that fell in during the last step.
    pub landed: Vec<[f64; 3]>,
}

impl Spray {
    /// Throws a drop, which lasts for up to three seconds.
    pub fn add(&mut self, p: V3, v: V3, size: f64) {
        self.push(Drop { p, v, size, age: 0.0, life: 3.0, mist: false });
    }
    /// Adds a puff of mist.
    pub fn mist(&mut self, p: V3, v: V3, size: f64, life: f64) {
        self.push(Drop { p, v, size, age: 0.0, life, mist: true });
    }
    fn push(&mut self, drop: Drop) {
        if self.drops.len() < MOST {
            self.drops.push(drop);
        } else {
            self.drops[(random() * MOST as f64) as usize] = drop;
        }
    }
    pub fn clear(&mut self) {
        self.drops.clear();
    }

    /// A crown of drops around an impact at p. power 0..1. v: what they take along
    pub fn crown(&mut self, p: V3, power: f64, radius: f64, v: V3) {
        for _ in 0..(8.0 + 70.0 * power).round() as usize {
            let (s, c) = (random() * TAU).sin_cos();
            let out = (0.3 + random() * 0.8) * (0.45 + 1.1 * power);
            let up = (0.7 + 2.5 * random().powf(1.7)) * (0.5 + 0.9 * power);
            self.add(p + v3(c * radius, 0.02, s * radius), v3(c * out, up, s * out) + v, 0.007 + 0.016 * random().powf(2.5));
        }
        for _ in 0..(5.0 * power).round() as usize {
            let (s, c) = (random() * TAU).sin_cos();
            let up = 0.7 + random() * power;
            let size = 0.09 + 0.12 * random() * power;
            self.mist(p + v3(c * radius * 0.6, 0.05, s * radius * 0.6), v3(c * 0.4, up, s * 0.4) + v, size, 0.55 + 0.3 * random());
        }
    }

    /// level: height of the water at (x, z). floor: where drops end that fall past the block.
    pub fn step(&mut self, dt: f64, gravity: V3, level: impl Fn(f64, f64) -> f64, floor: f64) {
        self.landed.clear();
        let mut i = 0;
        while i < self.drops.len() {
            let d = &mut self.drops[i];
            let (drag, weight) = if d.mist { (3.2, 0.25) } else { (0.35, 1.0) };
            d.v = (d.v + gravity * weight * dt) * (1.0 - drag * dt);
            d.p += d.v * dt;
            d.age += dt;
            let inside = d.p.x.abs() < HALF && d.p.z.abs() < HALF;
            let old = d.age > d.life;
            let fell_in = !old && inside && d.v.y < 0.0 && d.p.y < level(d.p.x, d.p.z);
            if fell_in && !d.mist && d.size > 0.012 {
                self.landed.push([d.p.x, d.p.z, d.size]);
            }
            if old || fell_in || d.p.y < floor {
                self.drops.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// For the graphics chip: position and size, speed and opacity of every drop. An opacity above 1 marks a drop, not mist.
    pub fn pack(&self, out: &mut Vec<[f32; 8]>) {
        out.clear();
        out.extend(self.drops.iter().map(|d| {
            let k = d.age / d.life;
            let (size, opacity) = if d.mist { (d.size * (0.6 + 1.6 * k), 0.26 * clamp01((1.0 - k) * 1.6) * clamp01(k * 8.0)) } else { (d.size, 1.5) };
            [d.p.x, d.p.y, d.p.z, size, d.v.x, d.v.y, d.v.z, opacity].map(|v| v as f32)
        }));
    }
}
