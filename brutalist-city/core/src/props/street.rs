//! Things along the sidewalk.

use super::finish::*;
use crate::kit::{Finish, Kit};
use crate::math::{Vec3, unit, v3};

const WHOLE: [[f64; 2]; 4] = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];

/// A litter bin with a bright lid.
pub fn bin(kit: &mut Kit) {
    kit.rings(&[[0., 0.20], [0.02, 0.22], [0.78, 0.23], [0.80, 0.23]], 14, 0.40, BLACK_METAL);
    kit.rings(&[[0.80, 0.235], [0.92, 0.235], [0.96, 0.16], [0.965, 0.001]], 14, 0.8825, BRIGHT);
}

/// A folding board with a poster on either side, in front of a shop.
pub fn board(kit: &mut Kit) {
    const HALF: f64 = 0.32;
    for (side, picture) in [(1., 41), (-1., 39)] {
        let at = [[-HALF, 0.02, 0.26], [HALF, 0.02, 0.26], [HALF, 1.05, 0.03], [-HALF, 1.05, 0.03]];
        let at = at.map(|[x, y, z]| v3(x * side, y, z * side));
        kit.quad(at, [unit(v3(0., 0.22, side)); 4], WHOLE, poster(picture).size(0.64, 1.05));
    }
}

/// The striped post with an amber globe beside a crossing.
pub fn beacon(kit: &mut Kit) {
    kit.pipe(&[[0., 0., 0., 0.040], [0., 2.52, 0., 0.040]], 9, STRIPES);
    kit.rings(&[[0., 0.075], [0.05, 0.075], [0.07, 0.042]], 10, 0.035, BLACK_METAL);
    let globe =
        [[2.50, 0.045], [2.55, 0.055], [2.575, 0.105], [2.66, 0.148], [2.76, 0.148], [2.85, 0.100], [2.885, 0.001]];
    kit.rings(&globe, 14, 2.70, GLOBE);
}

/// A bus stop: a slim post, a sign that faces the traffic, and a case for the timetable.
pub fn bus_stop(kit: &mut Kit) {
    kit.pipe(&[[0., 0., 0., 0.034], [0., 2.92, 0., 0.034]], 8, BLACK_METAL);
    kit.slab([0.04, 2.36, -0.012], [0.50, 2.90, 0.012], BLACK_METAL);
    kit.slab([-0.17, 1.02, -0.052], [0.17, 1.60, -0.036], BLACK_METAL);
    kit.slab([-0.17, 1.02, 0.036], [0.17, 1.60, 0.052], BLACK_METAL);
    for side in [1., -1.] {
        print(kit, side, [0.052, 0.488], [2.372, 2.888], 0.0165, BUS_STOP_SIGN);
        print(kit, side, [-0.15, 0.15], [1.04, 1.58], 0.057, TIMETABLE);
    }
}

/// Something to read that faces ahead or, on the other side of a board, back. It is `out` meters away from the middle.
fn print(kit: &mut Kit, side: f64, [x0, x1]: [f64; 2], [y0, y1]: [f64; 2], out: f64, finish: Finish) {
    let (left, right) = if side > 0. { (x0, x1) } else { (x1, x0) };
    let at = [[left, y0], [right, y0], [right, y1], [left, y1]].map(|[x, y]| v3(x, y, side * out));
    kit.quad(at, [Vec3::Z * side; 4], WHOLE, finish.size(x1 - x0, y1 - y0));
}
