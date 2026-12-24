//! Houses, towers and what stands on their roofs.

use crate::prelude::*;

/// Builds on a lot: height, density of the neighbourhood, level of detail (0 full, 2 far away), family of colours.
#[allow(clippy::too_many_arguments)]
pub fn building(city: &mut City, cx: &Ctx, lot: &[P2], h: f64, dens: f64, lod: u8, family: i32) {
    let _ = (city, cx, lot, h, dens, lod, family);
    unported!("building")
}
