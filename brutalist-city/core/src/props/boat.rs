//! A narrow boat, long enough to live in.

use super::finish::*;
use crate::kit::{Kit, Sheet, Uv, away_from, grid, towards};
use crate::math::{Vec3, smooth, v3};

/// Where the hull is measured, from the stern to the bow.
const FRAMES: [f64; 11] = [-6.6, -6.2, -5.4, -3., 0., 3., 4.2, 5.2, 5.9, 6.4, 6.6];
const HALF_LENGTH: f64 = 6.6;

/// Half the width of the hull at its upper edge. It comes to a point at the bow and narrows a little towards the stern.
fn half_width(z: f64) -> f64 {
    1.02 * (1. - smooth(3.9, 6.6, z).powi(2) * 0.94) * (1. - smooth(5.2, 6.6, -z).powi(2) * 0.35)
}

/// How much higher than amidships the upper edge is.
fn rise(z: f64) -> f64 {
    0.30 * smooth(3.8, 6.6, z)
}

pub fn boat(kit: &mut Kit) {
    for side in [1., -1.] {
        // the side of the hull, then the bow or the stern
        kit.sheet(&grid(FRAMES, 0..3, |z, row| hull(side, z, row)), HULL, away_from(Vec3::ZERO));
        let end = grid([1., -1.], 0..3, |across, row| hull(across, side * HALF_LENGTH, row));
        kit.sheet(&end, HULL, towards(Vec3::Z * side));
        cabin_side(kit, side);
    }
    cabin_ends_and_roof(kit);
    let deck = grid(FRAMES, [1., 0., -1.], |z, u| v3(u * half_width(z) * 0.992, 0.46 + rise(z), z));
    kit.sheet(&deck, WOOD, towards(Vec3::Y));
    let chimney = [[0.4, 1.5, 1.2, 0.05], [0.4, 1.86, 1.2, 0.05]];
    kit.pipe(&chimney, 7, CHROME);
    let tiller = [[0., 0.5, -5.2, 0.02], [0.1, 1.1, -5.9, 0.02]];
    kit.pipe(&tiller, 5, CHROME);
}

/// A point of the hull in one of three rows: under water, halfway up, at the upper edge.
fn hull(side: f64, z: f64, row: usize) -> Vec3 {
    let y = [-0.45, 0.12 + rise(z), 0.50 + rise(z)][row];
    v3(side * half_width(z) * [0.86, 0.93, 1.][row], y, z)
}

fn cabin_side(kit: &mut Kit, side: f64) {
    let wall = grid([(0.52, 0.86), (1.42, 0.73)], [-4.3, 0., 3.6], |(y, x), z| v3(side * x, y, z));
    kit.sheet(&wall, BOAT_CABIN, away_from(Vec3::ZERO));
    for window in 0..5u8 {
        let z = -3.6 + f64::from(window) * 1.6;
        let pane = grid([(0.86, 0.824), (1.20, 0.774)], [z, z + 0.75], |(y, x), z| v3(side * x, y, z));
        let finish = lit_window(20 + window).size(0.75, 0.34);
        kit.sheet(&pane, finish, Sheet { uv: Uv::Whole, ..away_from(Vec3::ZERO) });
    }
}

fn cabin_ends_and_roof(kit: &mut Kit) {
    let across = [(0.77, 1.42), (0.72, 1.47), (0., 1.54), (-0.72, 1.47), (-0.77, 1.42)];
    let roof = grid([-4.45, 3.72], across, |z, (x, y)| v3(x, y, z));
    kit.sheet(&roof, PLAIN_PAINT, towards(Vec3::Y));
    for (way, z) in [(1., 3.6), (-1., -4.3)] {
        let at = [[-0.863, 0.5], [0.863, 0.5], [0.724, 1.46], [-0.724, 1.46]].map(|[x, y]| v3(x * way, y, z));
        kit.quad(at, [Vec3::Z * way; 4], [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], BOAT_CABIN.size(1.6, 0.9));
    }
}
