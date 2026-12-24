//! Which bones carry a point. Clothes are carried like the skin beneath them.

use crate::gait::skeleton::{ARM, Bone, FOREARM, Side, UPPER_ARM, joint};
use crate::math::{Vec3, sat, smooth};

/// The two bones that carry a point, and how much of it the second one has, from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub bones: [Bone; 2],
    pub share: f64,
}

pub const fn on(bone: Bone) -> Hold {
    Hold { bones: [bone; 2], share: 0. }
}

pub fn between(first: Bone, second: Bone, share: f64) -> Hold {
    Hold { bones: [first, second], share: sat(share) }
}

/// How far down the left arm a point is, in meters from the shoulder.
pub fn down_the_arm(p: Vec3) -> f64 {
    (p - joint::SHOULDER).dot(ARM)
}

/// How far a point is from the line through the bones of the left arm.
pub fn off_the_arm(p: Vec3) -> f64 {
    let s = down_the_arm(p).clamp(0., UPPER_ARM + FOREARM);
    (p - joint::SHOULDER - ARM * s).length()
}

pub fn arm(p: Vec3) -> Hold {
    const WRIST: f64 = UPPER_ARM + FOREARM;
    let limbs = Side::of(p.x).limbs();
    let s = down_the_arm(super::solid::mirror(p));
    if s < UPPER_ARM * 0.5 {
        between(Bone::Chest, limbs.upper_arm, shoulder_share(s))
    } else if s < UPPER_ARM + FOREARM * 0.55 {
        between(limbs.upper_arm, limbs.forearm, smooth(UPPER_ARM - 0.045, UPPER_ARM + 0.045, s))
    } else {
        between(limbs.forearm, limbs.hand, smooth(WRIST - 0.02, WRIST + 0.025, s))
    }
}

/// How much of a point `s` meters down the arm goes with the arm and not with the chest.
pub fn shoulder_share(s: f64) -> f64 {
    smooth(-0.075, 0.055, s)
}

/// The middle of the trunk, without the shoulders.
pub fn trunk(p: Vec3) -> Hold {
    if p.y > 1.40 {
        collar(p)
    } else if p.y > 1.12 {
        between(Bone::Spine, Bone::Chest, smooth(1.12, 1.24, p.y))
    } else {
        waist(p)
    }
}

pub fn collar(p: Vec3) -> Hold {
    between(Bone::Chest, Bone::Neck, smooth(1.445, 1.52, p.y) * smooth(0.13, 0.07, p.x.abs()))
}

fn waist(p: Vec3) -> Hold {
    between(Bone::Pelvis, Bone::Spine, smooth(0.98, 1.10, p.y))
}

pub fn head(p: Vec3) -> Hold {
    if p.y > 1.555 {
        on(Bone::Head)
    } else if p.y > 1.50 {
        between(Bone::Neck, Bone::Head, smooth(1.50, 1.56, p.y))
    } else {
        between(Bone::Chest, Bone::Neck, smooth(1.42, 1.50, p.y))
    }
}

pub fn leg(p: Vec3) -> Hold {
    let limbs = Side::of(p.x).limbs();
    if p.y > 0.70 {
        between(Bone::Pelvis, limbs.thigh, smooth(0.99, 0.84, p.y) * smooth(-0.01, 0.045, p.x.abs()))
    } else {
        between(limbs.thigh, limbs.shin, smooth(0.555, 0.445, p.y))
    }
}

/// A leg with a foot at the end of it.
pub fn bare_leg(p: Vec3) -> Hold {
    let limbs = Side::of(p.x).limbs();
    if p.y > 0.125 { leg(p) } else { between(limbs.shin, limbs.foot, smooth(0.125, 0.075, p.y)) }
}

pub fn foot(p: Vec3) -> Hold {
    const TOES: f64 = joint::TOES.z;
    let limbs = Side::of(p.x).limbs();
    between(limbs.foot, limbs.toes, smooth(TOES - 0.018, TOES + 0.022, p.z))
}

/// The lower edge of something short that covers the seat.
pub fn seat(p: Vec3) -> Hold {
    let down = smooth(0.98, 0.86, p.y);
    if p.y > 0.99 {
        waist(p)
    } else if p.z > 0. {
        between(Bone::Pelvis, Bone::SkirtFront, down * smooth(-0.02, 0.09, p.z))
    } else {
        between(Bone::Pelvis, Bone::SkirtBack, down * smooth(0.02, -0.09, p.z))
    }
}

/// A skirt or a long coat. Below the seat it goes with the leading thigh in front, with the trailing one behind, and
/// between them at the sides.
pub fn skirt(p: Vec3) -> Hold {
    if p.y > 0.86 { seat(p) } else { between(Bone::SkirtBack, Bone::SkirtFront, smooth(-0.11, 0.11, p.z)) }
}
