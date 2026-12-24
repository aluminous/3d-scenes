//! Round headlamps.

use crate::kit::{Finish, Kit, Sheet, Uv, grid, towards};
use crate::math::{TAU, Vec3};
use crate::props::finish::CHROME;

/// A glass in a chrome ring. Both are given as rings of points: [radius, meters in front of the panel].
pub struct Lamp<'a> {
    pub at: [f64; 2],
    pub sides: usize,
    pub ring: &'a [[f64; 2]],
    pub glass: &'a [[f64; 2]],
    pub finish: Finish,
}

/// Sets a lamp in a panel that faces ahead. `panel` gives its point at x and y, and some way in front of it.
pub fn round_lamp(kit: &mut Kit, lamp: &Lamp, panel: impl Fn(f64, f64, f64) -> Vec3) {
    let [x, y] = lamp.at;
    let rings = |rings: &[[f64; 2]]| {
        grid(rings, 0..lamp.sides, |&[radius, out], i| {
            let (sin, cos) = (i as f64 / lamp.sides as f64 * TAU).sin_cos();
            panel(x + cos * radius, y + sin * radius, out)
        })
    };
    let sheet = Sheet { closed: true, ..towards(Vec3::Z) };
    if !lamp.ring.is_empty() {
        kit.sheet(&rings(lamp.ring), CHROME, Sheet { uv: Uv::Plain, ..sheet });
    }
    let radius = lamp.glass[0][0];
    let uv = Uv::Within { x: [x, x + radius], y: [y, y + radius] };
    kit.sheet(&rings(lamp.glass), lamp.finish, Sheet { uv, ..sheet });
}
