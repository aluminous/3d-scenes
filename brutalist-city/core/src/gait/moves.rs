//! What each clip shows.

use super::arms::{at, brolly, loose, phone, pocket, strap, wheel};
use super::bicycle;
use super::idle::{SIT, STAND, Sit, Stand, flat, raised};
use super::skeleton::{Arm, Foot, Pose, Side, joint};
use super::turn::Quat;
use super::walk::{Hold, WALK, Walk};
use crate::clips::Clip;
use crate::math::{lerp, smooth, v3};

/// The pose after a share `u` of the clip's round.
pub fn pose(clip: Clip, u: f64) -> Pose {
    match clip {
        Clip::Walk => WALK.pose(u),
        Clip::Brisk => BRISK.pose(u),
        Clip::Easy => EASY.pose(u),
        Clip::Pockets => POCKETS.pose(u),
        Clip::Carry => CARRY.pose(u),
        Clip::Phone => PHONE.pose(u),
        Clip::Strap => STRAP.pose(u),
        Clip::Brolly => BROLLY.pose(u),
        Clip::Old => OLD.pose(u),
        Clip::Stand => STAND.pose(u),
        Clip::Wait => WAIT.pose(u),
        Clip::Talk => TALK.pose(u),
        Clip::Listen => LISTEN.pose(u),
        Clip::Sip => SIP.pose(u),
        Clip::Rest => RESTING.pose(u),
        Clip::Read => READ.pose(u),
        Clip::Sit => SIT.pose(u),
        Clip::Cross => CROSS.pose(u),
        Clip::Lean => LEAN.pose(u),
        Clip::Table => TABLE.pose(u),
        Clip::Bow => BOW.pose(u),
        Clip::Drive => DRIVE.pose(u),
        Clip::Ride => bicycle::ride(u),
        Clip::Halt => bicycle::halt(u),
    }
}

const BRISK: Walk = Walk {
    stride: Clip::Brisk.stride().0,
    middle: 0.254,
    drop: 0.040,
    bob: 0.026,
    sway: 0.017,
    twist: 6.,
    lean: 4.5,
    swing: 24.,
    elbow: [24., 32.],
    ..WALK
};

const EASY: Walk = Walk {
    stride: Clip::Easy.stride().0,
    middle: 0.260,
    apart: 0.036,
    drop: 0.024,
    bob: 0.018,
    sway: 0.024,
    twist: 6.5,
    tip: 6.,
    lean: 1.5,
    swing: 14.,
    elbow: [14., 20.],
    aside: 8.,
    out: 4.,
    ..WALK
};

const POCKETS: Walk = Walk {
    stride: Clip::Pockets.stride().0,
    middle: 0.260,
    drop: 0.024,
    bob: 0.017,
    twist: 4.,
    lean: 3.,
    left: Hold::Busy(|w, shift| pocket(Side::Left, w, shift)),
    right: Hold::Busy(|w, shift| pocket(Side::Right, w, shift)),
    ..WALK
};

const CARRY: Walk = Walk { stride: Clip::Carry.stride().0, tip: 3.6, left: Hold::Loaded, ..WALK };

const PHONE: Walk = Walk {
    stride: Clip::Phone.stride().0,
    middle: 0.264,
    drop: 0.020,
    bob: 0.014,
    twist: 3.5,
    swing: 9.,
    look: 24.,
    right: Hold::Busy(|w, _| phone(w)),
    ..WALK
};

const STRAP: Walk = Walk {
    stride: Clip::Strap.stride().0,
    apart: 0.040,
    drop: 0.026,
    sway: 0.022,
    twist: 5.5,
    tip: 5.,
    swing: 15.,
    left: Hold::Busy(|_, shift| strap(shift)),
    ..WALK
};

const BROLLY: Walk =
    Walk { stride: Clip::Brolly.stride().0, drop: 0.026, lean: 4., right: Hold::Busy(|w, _| brolly(w)), ..WALK };

const OLD: Walk = Walk {
    stride: Clip::Old.stride().0,
    middle: 0.270,
    apart: 0.070,
    drop: 0.024,
    bob: 0.010,
    sway: 0.030,
    twist: 3.,
    tip: 2.5,
    lean: 9.,
    look: 4.,
    swing: 8.,
    elbow: [26., 8.],
    roll: 0.72,
    clear: 0.008,
    ..WALK
};

/// The left hand of somebody who stands is in a pocket that hangs `down` lower than at rest. Whatever they have in this
/// hand leans back a little.
fn pocketed(w: f64, down: f64) -> Arm {
    let load = Quat::from_rotation_x(-1_f64.to_radians());
    Arm { load, ..pocket(Side::Left, w, v3(0.028 * w.sin(), -down, 0.)) }
}

const WAIT: Stand = Stand { glance: 0.55, step: 0.05, left: Some(|w| pocketed(w, 0.014)), ..STAND };

const TALK: Stand = Stand {
    glance: 0.12,
    lean: 2.,
    yaw: 0.05,
    left: Some(|w| {
        let s = (w + 2.).sin();
        loose(4. + 6. * smooth(0., 1., s), 24. + 30. * smooth(0.2, 0.9, s))
    }),
    right: Some(|w| {
        let x = -0.17 - 0.06 * (w * 4.).sin();
        let y = 1.13 + 0.07 * (w * 5. + 1.).sin() * smooth(-0.4, 0.5, w.sin());
        at([x, y, 0.27 + 0.05 * (w * 4. + 2.).sin()], [-0.5, -0.85, -0.1])
    }),
    ..STAND
};

/// The hands are folded in front.
const LISTEN: Stand = Stand {
    glance: 0.10,
    look: 3.,
    left: Some(|w| at([0.030, 0.955 + 0.003 * (3. * w).sin(), 0.150], [0.8, -0.5, -0.5])),
    right: Some(|w| at([-0.040, 0.945 + 0.003 * (3. * w).sin(), 0.165], [-0.8, -0.5, -0.5])),
    ..STAND
};

const SIP: Stand = Stand {
    glance: 0.30,
    left: Some(|w| pocketed(w, 0.004)),
    right: Some(|w| {
        // how far the cup is up at the mouth
        let k = smooth(0.62, 0.9, (w + 0.6).sin());
        let to = [lerp(-0.115, -0.050, k), lerp(1.120, 1.440, k), lerp(0.270, 0.185, k)];
        let fingers = v3(lerp(0.45, 0.72, k), lerp(0.10, 0.32, k), 0.78);
        at(to, [-0.8, -0.6, -0.1]).holding(Side::Right, 0.5, fingers, v3(0.72, lerp(-0.10, 0.10, k), -0.60))
    }),
    ..STAND
};

/// The forearms lie on a railing.
const RESTING: Stand = Stand {
    lean: 17.,
    look: 6.,
    glance: 0.35,
    step: -0.02,
    left: Some(|_| at([0.045, 1.130, 0.400], [0.95, -0.15, -0.2])),
    right: Some(|_| at([-0.060, 1.135, 0.385], [-0.95, -0.15, -0.2])),
    ..STAND
};

const READ: Stand =
    Stand { glance: 0.05, look: 26., left: Some(|w| loose(3., 16. + 2. * w.sin())), right: Some(phone), ..STAND };

/// The left leg lies over the right one.
const CROSS: Sit = Sit {
    back: 4.,
    tilt: 8.,
    turn: 5.,
    feet: [
        Foot { ankle: v3(-0.17, 0.40, 0.52), pitch: -0.45, toes: -0.45, out: -0.05, knee: Some(v3(0.15, 0.55, 1.)) },
        Foot { ankle: v3(-0.13, joint::ANKLE.y, 0.39), pitch: 0., toes: 0., out: 0.12, knee: None },
    ],
    left: |_| at([0.075, 0.745, 0.285], [0.85, -0.4, -0.35]),
    right: |w| at([-0.03, 0.775, 0.305 + 0.004 * (w * 3.).sin()], [-0.85, -0.4, -0.35]),
    ..SIT
};

/// Bent forward, with the elbows on the knees.
const LEAN: Sit = Sit {
    back: -24.,
    tilt: 2.,
    look: 14.,
    feet: [flat(Side::Left, 0.17, 0.36, 7.), flat(Side::Right, 0.16, 0.30, 7.)],
    left: |_| at([0.075, 0.73, 0.41], [0.9, -0.3, -0.2]),
    right: |_| at([-0.075, 0.735, 0.42], [-0.9, -0.3, -0.2]),
    ..SIT
};

/// Eating or drinking at a table.
const TABLE: Sit = Sit {
    back: -7.,
    tilt: 6.,
    glance: 0.35,
    left: |_| at([0.20, 0.775, 0.33], [0.8, -0.5, -0.3]),
    right: |w| {
        let k = smooth(0.55, 0.85, w.sin());
        at([lerp(-0.16, -0.045, k), lerp(0.80, 1.30, k), lerp(0.35, 0.20, k)], [-0.85, -0.45, -0.2])
    },
    ..SIT
};

/// Reading something that is held on the lap.
const BOW: Sit = Sit {
    back: -3.,
    tilt: 7.,
    look: 25.,
    glance: 0.04,
    left: |w| Arm { grip: 0.7, ..at([0.065, 0.800 + 0.003 * (w * 3.).sin(), 0.270], [0.85, -0.5, -0.35]) },
    right: |w| Arm { grip: 0.7, ..at([-0.065, 0.800 + 0.003 * (w * 3.).sin(), 0.270], [-0.85, -0.5, -0.35]) },
    ..SIT
};

/// The hands are on the wheel of a car, and the feet at the pedals.
const DRIVE: Sit = Sit {
    z: 0.,
    back: 17.,
    tilt: 20.,
    glance: 0.16,
    feet: [raised(Side::Left, 0.10, 0.60, 5., 0.06, 24.), raised(Side::Right, 0.13, 0.56, 8., 0.05, 20.)],
    left: |w| wheel(Side::Left, w),
    right: |w| wheel(Side::Right, w),
    ..SIT
};
