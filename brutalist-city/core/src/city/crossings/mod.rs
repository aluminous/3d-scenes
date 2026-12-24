//! Structures that span the avenue. The camera threads them.

mod flyover;
mod oculus;
mod portal;
mod ribs;
mod sky;

pub use ribs::SPACING as RIBS;

use super::style::Style;
use crate::builder::Builder;
use crate::math::Rng;
use crate::path::{Crossing, Eye, L, cam_at};

/// The middle of the chunk that the structure stands in. From there, x points to the left of the avenue and z along it.
#[derive(Clone, Copy)]
struct Middle {
    i: i32,
    /// How far along the avenue it is.
    z: f64,
}

impl Middle {
    /// Where the camera is when it is `z` meters past the middle.
    fn camera(&self, z: f64) -> Eye {
        cam_at(self.z + z)
    }
}

pub fn build(b: &mut Builder, rng: &mut Rng, i: i32, crossing: Crossing, style: &Style) {
    let middle = Middle { i, z: f64::from(i) * L + L / 2. };
    match crossing {
        Crossing::Sky => sky::build(b, rng, middle, style),
        Crossing::Road => flyover::build(b, rng, middle),
        Crossing::Portal => portal::build(b, rng, middle, style),
        Crossing::Oculus => oculus::build(b, rng, middle),
        Crossing::Ribs => ribs::build(b, rng, middle),
    }
}
