//! Streets, pavements and blocks of the river city, and how blocks are filled everywhere.

use crate::prelude::*;

/// Fills a level block with houses: outline, centre, distance from the middle of the map.
pub fn fill_block(city: &mut City, cx: &Ctx, p: &[P2], c: P2, d: f64) {
    let _ = (city, cx, p, c, d);
    unported!("fillBlock")
}
/// Fills one lot; `front` lowers houses near the shore.
#[allow(clippy::too_many_arguments)]
pub fn fill_lot(city: &mut City, cx: &Ctx, lot: &[P2], c: P2, lod: u8, family: i32, front: f64) {
    let _ = (city, cx, lot, c, lod, family, front);
    unported!("fillLot")
}
/// Lays the ground of the river city and builds on it.
pub fn lay_ground(city: &mut City, cx: &mut Ctx) {
    let _ = (city, cx);
    unported!("layGround")
}
