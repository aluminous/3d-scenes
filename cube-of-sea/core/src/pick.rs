//! Finds what a finger is pointing at. All rays are in block space.

use crate::math::{V3, v3};
use crate::ocean::HALF;
use crate::reach::Ray;
use crate::world::World;
use crate::yacht::Field;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Yacht(V3),
    Water(V3),
}

/// What the ray meets first. A finger may miss the yacht by `slack`.
pub fn pick(world: &World, field: &Field, ray: &Ray, slack: f64) -> Option<Hit> {
    let (yacht, water) = (yacht(world, field, ray, slack), water(world, ray));
    match (yacht, water) {
        (Some(t), Some((w, p))) if t >= w + 0.35 => Some(Hit::Water(p)),
        (Some(t), _) => Some(Hit::Yacht(ray.at(t))),
        (None, Some((_, p))) => Some(Hit::Water(p)),
        (None, None) => None,
    }
}

/// Distance along the ray to the yacht.
fn yacht(world: &World, field: &Field, ray: &Ray, slack: f64) -> Option<f64> {
    let m = world.boat.matrix(0.0).inverse();
    let ray = Ray { from: m.transform_point3(ray.from), to: m.transform_vector3(ray.to) };
    let mut t = ((-ray.from).dot(ray.to) - 3.0).max(0.0);
    let end = t + 6.0;
    let (mut best, mut at) = (slack, None);
    for _ in 0..60 {
        if t >= end {
            break;
        }
        let s = field.at(ray.at(t));
        if s < best {
            (best, at) = (s, Some(t));
        }
        if s < 0.01 {
            return Some(t);
        }
        t += s.max(0.02);
    }
    at
}

/// Where the ray meets the water: how far along, and the place. None if it meets a cut face, land or nothing.
fn water(world: &World, ray: &Ray) -> Option<(f64, V3)> {
    const HIGH: f64 = 2.2;
    let (t0, t1, _) = ray.through(v3(-HALF, -HIGH, -HALF), v3(HALF, HIGH, HALF))?;
    let t0 = t0.max(0.0);
    let under = |t: f64| {
        let p = ray.at(t);
        p.y < world.height_at(p.x, p.z)
    };
    if t0 >= t1 || under(t0 + 1e-3) {
        return None;
    }
    let step = (t1 - t0) / 48.0;
    let mut b = (1..=48).map(|i| t0 + step * i as f64).find(|&t| under(t))?;
    let mut a = b - step;
    for _ in 0..7 {
        let m = (a + b) / 2.0;
        *if under(m) { &mut b } else { &mut a } = m;
    }
    let p = ray.at(b);
    (p.y > (world.ground)(p.x, p.z) - 0.05).then_some((b, p))
}

/// Where the ray crosses the level y, however far outside the block.
pub fn level(ray: &Ray, y: f64) -> V3 {
    let to = if ray.to.y > -0.02 { v3(ray.to.x, -0.02, ray.to.z).normalize() } else { ray.to };
    ray.from + to * ((y - ray.from.y) / to.y).max(0.0)
}
