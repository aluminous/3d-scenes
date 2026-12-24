//! How people move. A skeleton is taken through whole strides, following the way people have been measured to walk: the
//! feet are planted first, and the legs then bent to reach them, so nobody slides. The result is a table of bone
//! positions that the vertex shader reads.
//!
//! Everything is in meters, with y up, z forward and x to the person's left. Everybody is 1.76 m tall here and scaled
//! later.

mod arms;
pub mod bicycle;
mod idle;
mod moves;
pub mod skeleton;
mod turn;
mod walk;

use crate::clips::Clip;
use skeleton::Placed;
pub use skeleton::{ARM, BONES, Bone, REST, Side};
use turn::Quat;

/// How many moments of a round are written down. The shader blends between them.
pub const PHASES: usize = 64;

/// A round of every movement, from left to right. Every bone of every clip has two rows, in the order of [`Clip::ALL`]
/// and of [`Bone`]: how it is turned, as a quaternion, and where its joint is, followed by one more number, see
/// [`Placed::extra`].
#[derive(Clone, Debug, PartialEq)]
pub struct Poses {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<[f32; 4]>,
}

/// Works out the table of all movements.
pub fn bake() -> Poses {
    let height = Clip::ALL.len() * BONES * 2;
    let mut texels = vec![[0.; 4]; PHASES * height];
    for (rows, clip) in texels.chunks_exact_mut(PHASES * BONES * 2).zip(Clip::ALL) {
        write_round(rows, clip);
    }
    Poses { width: PHASES as u32, height: height as u32, texels }
}

/// Fills the rows of one clip.
fn write_round(rows: &mut [[f32; 4]], clip: Clip) {
    let mut before: Option<[Placed; BONES]> = None;
    for phase in 0..PHASES {
        let mut bones = skeleton::build(&moves::pose(clip, phase as f64 / PHASES as f64));
        if let Some(before) = &before {
            for (bone, before) in bones.iter_mut().zip(before) {
                bone.turn = nearer(bone.turn, before.turn);
            }
        }
        for (rows, bone) in rows.chunks_exact_mut(PHASES * 2).zip(&bones) {
            let [x, y, z] = bone.at.to_array();
            rows[phase] = bone.turn.to_array().map(|v| v as f32);
            rows[PHASES + phase] = [x, y, z, bone.extra].map(|v| v as f32);
        }
        before = Some(bones);
    }
}

/// The same turn can be written in two ways. This is the one that lies nearer to `other`, so that blending is smooth.
fn nearer(turn: Quat, other: Quat) -> Quat {
    if turn.dot(other) < 0. { -turn } else { turn }
}
