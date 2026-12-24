//! Riding a bicycle. The measures of the bicycle are here, as the rider has to fit it.

use super::arms::handlebar;
use super::skeleton::{Foot, Pose, Side, joint};
use super::turn::turn;
use crate::math::{PI, TAU, Vec2, Vec3, v2, v3};

/// The axle that the pedals go round, and how far they are from it. The left one is on top when the clip begins.
pub const PEDALS: Vec3 = v3(0., 0.285, -0.05);
pub const CRANK: f64 = 0.165;
pub const SADDLE: Vec3 = v3(0., 0.955, -0.235);
/// The grip of the handlebar on the left.
pub const GRIP: Vec3 = v3(0.24, 1.045, 0.345);

/// The rider after a share `u` of a round of the pedals.
pub fn ride(u: f64) -> Pose {
    let w = TAU * u;
    let rock = 0.03 * w.cos();
    Pose {
        shift: v3(0., SADDLE.y + 0.052 - joint::HIP.y, SADDLE.z + 0.03),
        pelvis: turn(rock, 0.34, rock),
        chest: turn(0., 0.50, 0.012 * w.cos()),
        head: turn(0., 0.10, 0.),
        arms: Side::BOTH.map(handlebar),
        feet: [pedal(Side::Left, w), pedal(Side::Right, w + PI)],
        seated: false,
    }
}

/// The foot on a pedal that has gone round by `w` from its highest point.
fn pedal(side: Side, w: f64) -> Foot {
    let pitch = -(10. + 12. * (w - 0.9).sin()).to_radians();
    // from the ball of the foot, which is on the pedal, to the ankle: forward and up
    let ankle = Vec2::from_angle(pitch).rotate(v2(-0.105, 0.075));
    let (y, z) = (PEDALS.y + CRANK * w.cos(), PEDALS.z + CRANK * w.sin());
    Foot {
        ankle: side.place(v3(0.105, y + ankle.y + 0.012, z + ankle.x)),
        pitch,
        toes: pitch,
        out: 0.,
        knee: Some(side.place(v3(0.06, 0.1, 1.))),
    }
}

/// The rider waits, off the saddle, with the left foot on the ground.
pub fn halt(u: f64) -> Pose {
    let ground =
        Foot { ankle: v3(0.21, joint::ANKLE.y, 0.02), pitch: 0., toes: 0., out: 0.1, knee: Some(v3(0.1, 0., 1.)) };
    let pedal = Foot { ankle: PEDALS + v3(-0.105, 0.13, 0.06), pitch: -0.1, toes: -0.1, out: 0., knee: None };
    Pose {
        shift: v3(0.035, -0.075, 0.06),
        pelvis: turn(0., 0.18, 0.05),
        chest: turn(0., 0.42, 0.),
        head: turn(0.2 * (TAU * u).sin(), 0.02, 0.),
        arms: Side::BOTH.map(handlebar),
        feet: [ground, pedal],
        seated: false,
    }
}
