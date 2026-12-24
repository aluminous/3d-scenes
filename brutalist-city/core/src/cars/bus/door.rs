//! The door of the bus: two leaves that fold open. The shader moves them when the bus says so.

use super::{DOORWAY, HALF_WIDTH};
use crate::kit::{Detail, Joint, Kit, Motion, Sheet, Uv, grid, towards};
use crate::math::{Vec3, lerp, v3};
use crate::props::finish::*;

pub fn door(kit: &mut Kit, detail: Detail) {
    let outside = towards(-Vec3::X);
    if detail == Detail::Coarse {
        let door = grid([0.40, 2.24], DOORWAY, |y, z| v3(-HALF_WIDTH - 0.012, y, z));
        return kit.sheet(&door, lit_window(50).size(1.1, 1.9), Sheet { uv: Uv::Whole, ..outside });
    }
    let [back, front] = DOORWAY;
    let middle = lerp(back, front, 0.5);
    for (back, front, height) in [(back, middle, 0.2), (middle, front, 0.6)] {
        let joint = Joint { motion: Motion::Folds, hub: v3(0., height, 0.) };
        let face = |y: [f64; 2], z: [f64; 2]| grid(y, z, |y, z| v3(0.012 - HALF_WIDTH, y, z));
        let ([foot, sill, head, top], bar) = ([0.40, 0.55, 2.16, 2.24], 0.05);
        for (y, z) in [
            ([foot, sill], [back, front]),
            ([head, top], [back, front]),
            ([sill, head], [back, back + bar]),
            ([sill, head], [front - bar, front]),
        ] {
            kit.sheet(&face(y, z), RUBBER.joint(joint), outside);
        }
        let glass = face([sill, head], [back + bar, front - bar]);
        kit.sheet(&glass, CLEAR_GLASS.size(0.5, 1.6).joint(joint), Sheet { uv: Uv::Whole, ..outside });
    }
}
