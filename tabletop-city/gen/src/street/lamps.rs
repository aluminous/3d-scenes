//! Where lamplight falls at night.

use super::Kit;
use crate::prelude::*;
use crate::roads::RoadNet;

/// Points of the map along each side.
const SIZE: usize = 1920;
/// Points to the metre.
const SCALE: f64 = 0.5;

/// Pools of light below the lamps, seen from above: a square picture with one byte to the point. Its middle lies 250 m
/// north of the middle of the city.
#[derive(Clone, Debug, Default)]
pub struct LampMap {
    pub size: usize,
    pub data: Vec<u8>,
}

pub fn lamp_map(kit: &Kit, net: &RoadNet) -> LampMap {
    step!("lampTexture", LampMap::default());
    let mut map = LampMap { size: SIZE, data: vec![0; SIZE * SIZE] };
    // junctions are lit from the masts at their corners
    for j in &net.junctions {
        let arms = || j.arms.iter().map(|&a| &net.arms[a]);
        if j.arms.len() < 3 || j.r > 1900.0 || arms().any(|a| net.edges[a.edge].brick) {
            continue;
        }
        let light = if j.sig { 0.34 } else { 0.24 };
        for a in arms() {
            let start = a.zebra.map_or(0.0, |z| z[0]);
            let s = clamp(if start == 0.0 { 8.0 } else { start }, 5.0, 24.0);
            map.pool(j.x + a.o[0] * s * 0.62, j.z + a.o[1] * s * 0.62, s * 0.5, light);
        }
    }
    // how far from its foot each kind of lamp hangs, how wide it shines, and how brightly
    for (kind, out, wide, light) in [
        ("lamp", 2.2, 4.6, 1.0),
        ("banner", 2.2, 4.6, 1.0),
        ("lantern", 0.0, 4.0, 0.9),
        ("post", 0.0, 3.8, 0.95),
        ("kiosk", 0.0, 3.6, 0.9),
        ("stop", 0.0, 2.6, 0.8),
    ] {
        for o in kit.list.get(kind).into_iter().flatten() {
            let l = or1(hypot(o.h[0], o.h[2]));
            map.pool(o.p[0] + o.h[0] / l * out * o.size, o.p[2] + o.h[2] / l * out * o.size, wide, light);
        }
    }
    map
}

impl LampMap {
    /// Adds light that fades within a few times `wide` metres.
    fn pool(&mut self, x: f64, z: f64, wide: f64, light: f64) {
        let middle = SIZE as f64 / 2.0;
        let (x, z) = (x * SCALE + middle, (z + 250.0) * SCALE + middle);
        let r = (wide * 2.7 * SCALE).ceil();
        let near = |v: f64| {
            let [lo, hi] = [v.floor() - r, v.floor() + r + 1.0].map(|v| v.clamp(0.0, SIZE as f64) as usize);
            lo..hi
        };
        // it fades alike in both directions, so what one row needs does for all of them
        let spread = 2.0 * (wide * SCALE * (wide * SCALE));
        let left = |i: usize, v: f64| exp(-(i as f64 + 0.5 - v) * (i as f64 + 0.5 - v) / spread);
        let row: Vec<f64> = near(x).map(|i| 255.0 * light * left(i, x)).collect();
        for j in near(z) {
            let here = left(j, z);
            for (d, more) in self.data[j * SIZE..][near(x)].iter_mut().zip(&row) {
                *d = (*d as f64 + more * here).min(255.0) as u8;
            }
        }
    }
}
