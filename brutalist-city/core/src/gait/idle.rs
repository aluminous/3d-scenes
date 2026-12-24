//! Standing and sitting. People who stay where they are breathe, look about and shift their weight.

use super::arms::{lap, loose};
use super::skeleton::{Arm, Foot, Pose, Side, joint};
use super::turn::turn;
use crate::math::{TAU, v3};

/// What an arm does through the round. Given is how much of the round has passed, in radians.
type Moving = fn(f64) -> Arm;

/// A foot flat on the ground: how far to its side and how far forward the heel is, and how far it is turned outward, in
/// degrees.
pub const fn flat(side: Side, x: f64, z: f64, out: f64) -> Foot {
    raised(side, x, z, out, 0., 0.)
}

/// The same foot, `up` meters higher and pointing up by `pitch` degrees.
pub const fn raised(side: Side, x: f64, z: f64, out: f64, up: f64, pitch: f64) -> Foot {
    let ankle = v3(side.sign() * x, joint::ANKLE.y + up, joint::ANKLE.z + z);
    let pitch = pitch.to_radians();
    Foot { ankle, pitch, toes: pitch, out: out.to_radians(), knee: None }
}

/// How somebody stands. Start from `STAND`.
#[derive(Clone, Copy)]
pub struct Stand {
    /// How far the head turns from side to side, in radians.
    pub glance: f64,
    /// How far the chest leans forward, and how far the head is bowed, in degrees.
    pub lean: f64,
    pub look: f64,
    /// How far the chest turns from side to side, in radians.
    pub yaw: f64,
    /// How much farther forward the left foot is.
    pub step: f64,
    /// Arms hang down if they have nothing to do.
    pub left: Option<Moving>,
    pub right: Option<Moving>,
}

pub const STAND: Stand = Stand { glance: 0.22, lean: 1., look: 0., yaw: 0., step: 0., left: None, right: None };

impl Stand {
    /// The pose after a share `u` of the round.
    pub fn pose(&self, u: f64) -> Pose {
        let w = TAU * u;
        // it goes slowly from one leg to the other and back
        let weight = w.sin() * 0.8 + 0.2 * (2. * w + 1.).sin();
        let breath = (w * 3.).sin() * 0.5 + 0.5;
        let lean = (self.lean + breath * 0.5).to_radians();
        let look = (self.look + 1.5 * (2. * w).sin()).to_radians();
        let left = self.left.map_or_else(|| loose(1. + 2. * weight, 13. + 3. * breath), |arm| arm(w));
        let right = self.right.map_or_else(|| loose(-1. - 2. * weight, 15. + 3. * breath), |arm| arm(w));
        Pose {
            shift: v3(0.028 * weight, -0.0015 - 0.006 * weight * weight, -0.004),
            pelvis: turn(0.05 * (w + 1.).sin(), 0.03, 0.055 * weight),
            chest: turn(self.yaw * (w * 2.).sin() - 0.04 * (w + 0.6).sin(), lean, -0.045 * weight),
            head: turn(self.glance * (w + 2.).sin() + 0.06 * (3. * w).sin(), look, 0.03 * w.sin()),
            arms: [left, right],
            feet: [flat(Side::Left, 0.115, 0.03 + self.step, 9.), flat(Side::Right, 0.105, -0.04, 9.)],
            seated: false,
        }
    }
}

/// How somebody sits. Start from `SIT`.
#[derive(Clone, Copy)]
pub struct Sit {
    /// How far forward the hips are.
    pub z: f64,
    /// How far the chest leans back, how far the pelvis is tilted back, how far the chest is turned to the left, and
    /// how far the head is bowed, in degrees.
    pub back: f64,
    pub tilt: f64,
    pub turn: f64,
    pub look: f64,
    /// How far the head turns from side to side, in radians.
    pub glance: f64,
    /// Left and right.
    pub feet: [Foot; 2],
    pub left: Moving,
    pub right: Moving,
}

pub const SIT: Sit = Sit {
    z: -0.03,
    back: 8.,
    tilt: 12.,
    turn: 0.,
    look: 0.,
    glance: 0.25,
    feet: [flat(Side::Left, 0.12, 0.40, 7.), flat(Side::Right, 0.11, 0.36, 7.)],
    left: |w| lap(Side::Left, w),
    right: |w| lap(Side::Right, w),
};

/// How high the hips of somebody who sits are above the ground.
const SEAT: f64 = 0.545;

impl Sit {
    /// The pose after a share `u` of the round.
    pub fn pose(&self, u: f64) -> Pose {
        let w = TAU * u;
        let breath = (w * 3.).sin();
        let turned = self.turn.to_radians();
        let glance = self.glance * (w + 1.3).sin() + 0.05 * (3. * w).sin();
        let look = (self.look + 2. * (2. * w).sin()).to_radians();
        let back = self.back.to_radians();
        Pose {
            shift: v3(0., SEAT - joint::HIP.y, self.z),
            pelvis: turn(0., -self.tilt.to_radians(), 0.01 * w.sin()),
            chest: turn(turned + 0.03 * w.sin(), -back + 0.008 * breath, 0.015 * (w + 1.).sin()),
            head: turn(turned * 0.5 + glance, look, 0.),
            arms: [(self.left)(w), (self.right)(w)],
            feet: self.feet,
            seated: true,
        }
    }
}
