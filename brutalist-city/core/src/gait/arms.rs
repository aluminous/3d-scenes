//! What arms and hands do: hang down, hide in a pocket, hold a phone.

use super::bicycle::GRIP;
use super::skeleton::{ARM, Arm, PALM, Side};
use super::turn::{Quat, aim};
use crate::math::{Vec3, v3};

impl Arm {
    /// The same arm, but its hand is held in a given way whatever the arm does: how far the fingers are closed, which
    /// way they point and which way the palm looks.
    pub fn holding(self, side: Side, grip: f64, fingers: Vec3, palm: Vec3) -> Self {
        Self { grip, hand: Some(aim(side.place(ARM), side.place(PALM), fingers, palm)), ..self }
    }
}

/// An arm that hangs down loosely. In degrees: how far it swings forward and how far the elbow is bent.
pub fn loose(forward: f64, elbow: f64) -> Arm {
    Arm::hanging(forward, elbow, 9., 18.)
}

/// An arm whose wrist is at a place, with its elbow toward `elbow`.
pub fn at(wrist: [f64; 3], elbow: [f64; 3]) -> Arm {
    Arm::reaching(wrist.into(), elbow.into())
}

/// The hand is in a pocket and goes along with the pelvis, which has moved by `shift`.
pub fn pocket(side: Side, w: f64, shift: Vec3) -> Arm {
    let wrist = side.place(v3(0.185, 0.965, 0.045 + 0.01 * w.sin())) + shift;
    Arm { grip: 0.3, ..Arm::reaching(wrist, side.place(v3(0.9, -0.1, -0.5))) }
}

/// The right hand holds a phone up to read it.
pub fn phone(w: f64) -> Arm {
    let arm = at([-0.065, 1.185 + 0.004 * (2. * w).sin(), 0.270], [-0.55, -0.8, -0.1]);
    arm.holding(Side::Right, 0.45, v3(0.30, 0.62, 0.62), v3(0.30, 0.55, -0.75))
}

/// The left hand holds the strap of a bag on the shoulder.
pub fn strap(shift: Vec3) -> Arm {
    let arm = at([0.292 + shift.x * 0.6, 1.258 + shift.y, 0.080], [0.45, -0.75, -0.6]);
    arm.holding(Side::Left, 2.1, v3(-0.95, 0.16, -0.22), v3(-0.20, -0.10, -0.97))
}

/// The right hand holds an umbrella upright.
pub fn brolly(w: f64) -> Arm {
    let arm = at([-0.165, 1.180 + 0.005 * (2. * w).sin(), 0.185], [-0.6, -0.8, -0.25]);
    arm.holding(Side::Right, 2.4, v3(0.32, 0.02, 0.95), v3(0.95, 0., -0.32))
}

/// The hand lies on the thigh of somebody who sits.
pub fn lap(side: Side, w: f64) -> Arm {
    let s = side.sign();
    let arm = at([s * 0.10, 0.655, 0.235 + 0.004 * (w * 3.).sin()], [s * 0.8, -0.4, -0.45]);
    Arm { wrist: Quat::from_rotation_x(0.15), ..arm }
}

/// The hands are at ten to three on the wheel of a car, along the rim with the thumbs up.
pub fn wheel(side: Side, w: f64) -> Arm {
    let s = side.sign();
    let arm = at([s * 0.178, 0.902 + s * 0.004 * w.sin(), 0.308], [s * 0.6, -0.8, -0.1]);
    arm.holding(side, 2.2, v3(s * 0.20, -0.35, 0.92), v3(s * -0.95, -0.30, 0.10))
}

/// The palm is on the grip of a handlebar, with the fingers over the front of it.
pub fn handlebar(side: Side) -> Arm {
    let wrist = side.place(GRIP + v3(-0.012, 0.058, -0.092));
    let arm = Arm::reaching(wrist, side.place(v3(0.75, -0.65, -0.25)));
    arm.holding(side, 2., side.place(v3(0.15, -0.35, 0.92)), v3(0., -0.93, -0.36))
}
