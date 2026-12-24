//! The skeleton: where the joints are at rest, and how the bones lie when the pelvis, the feet and the hands are given.

use super::turn::{Quat, aim, beside};
use crate::math::{Vec3, sat, unit, v3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[rustfmt::skip]
pub enum Bone {
    Pelvis, Spine, Chest, Neck, Head,
    LeftUpperArm, LeftForearm, LeftHand, RightUpperArm, RightForearm, RightHand,
    LeftThigh, LeftShin, LeftFoot, LeftToes, RightThigh, RightShin, RightFoot, RightToes,
    /// Whatever hangs from a hand.
    LeftLoad, RightLoad,
    /// A skirt: its front goes with the leading thigh and its back with the trailing one.
    SkirtFront, SkirtBack,
}

pub const BONES: usize = 23;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// The bones of one side.
#[derive(Clone, Copy, Debug)]
pub struct Limbs {
    pub upper_arm: Bone,
    pub forearm: Bone,
    pub hand: Bone,
    pub load: Bone,
    pub thigh: Bone,
    pub shin: Bone,
    pub foot: Bone,
    pub toes: Bone,
}

impl Side {
    pub const BOTH: [Side; 2] = [Side::Left, Side::Right];

    /// The side on which `x` lies.
    pub fn of(x: f64) -> Self {
        if x > 0. { Side::Left } else { Side::Right }
    }

    /// 1 for left and -1 for right.
    pub const fn sign(self) -> f64 {
        match self {
            Side::Left => 1.,
            Side::Right => -1.,
        }
    }

    /// Takes a place on the left to this side.
    pub const fn place(self, p: Vec3) -> Vec3 {
        v3(p.x * self.sign(), p.y, p.z)
    }

    pub const fn limbs(self) -> Limbs {
        match self {
            Side::Left => Limbs {
                upper_arm: Bone::LeftUpperArm,
                forearm: Bone::LeftForearm,
                hand: Bone::LeftHand,
                load: Bone::LeftLoad,
                thigh: Bone::LeftThigh,
                shin: Bone::LeftShin,
                foot: Bone::LeftFoot,
                toes: Bone::LeftToes,
            },
            Side::Right => Limbs {
                upper_arm: Bone::RightUpperArm,
                forearm: Bone::RightForearm,
                hand: Bone::RightHand,
                load: Bone::RightLoad,
                thigh: Bone::RightThigh,
                shin: Bone::RightShin,
                foot: Bone::RightFoot,
                toes: Bone::RightToes,
            },
        }
    }
}

/// The way the left arm points at rest: 36 degrees away from the side.
pub const ARM: Vec3 = v3(0.587_785_252_292_473_1, -0.809_016_994_374_947_5, 0.);
/// The way the left palm looks at rest.
pub const PALM: Vec3 = v3(ARM.y, -ARM.x, 0.);
/// How long the upper arm and the forearm are.
pub const UPPER_ARM: f64 = 0.285;
pub const FOREARM: f64 = 0.252;

/// Where the joints are at rest, on the left side.
pub mod joint {
    use super::*;

    pub const PELVIS: Vec3 = v3(0., 0.965, 0.);
    pub const SPINE: Vec3 = v3(0., 1.06, -0.008);
    pub const CHEST: Vec3 = v3(0., 1.21, -0.014);
    pub const NECK: Vec3 = v3(0., 1.468, -0.022);
    pub const HEAD: Vec3 = v3(0., 1.555, -0.004);
    pub const SHOULDER: Vec3 = v3(0.168, 1.402, -0.016);
    pub const ELBOW: Vec3 = down_the_arm(UPPER_ARM);
    pub const WRIST: Vec3 = down_the_arm(UPPER_ARM + FOREARM);
    /// In the palm, where the handle of a bag is.
    pub const GRIP: Vec3 = down_the_arm(UPPER_ARM + FOREARM + TO_GRIP);
    pub const HIP: Vec3 = v3(0.090, 0.930, 0.);
    pub const KNEE: Vec3 = v3(0.098, 0.500, 0.010);
    pub const ANKLE: Vec3 = v3(0.104, 0.072, -0.022);
    /// Where the toes begin.
    pub const TOES: Vec3 = v3(0.110, 0.024, 0.100);
    /// The top of a skirt.
    pub const WAIST: Vec3 = v3(0., 0.935, 0.);
}

/// From the wrist to the handle of a bag.
const TO_GRIP: f64 = 0.085;

/// So many meters down the left arm from the shoulder.
const fn down_the_arm(far: f64) -> Vec3 {
    let from = joint::SHOULDER;
    v3(from.x + ARM.x * far, from.y + ARM.y * far, from.z)
}

/// Where the joint of each bone is at rest, in the order of [`Bone`].
pub const REST: [Vec3; BONES] = {
    use joint::*;
    const fn right(p: Vec3) -> Vec3 {
        Side::Right.place(p)
    }
    [
        PELVIS,
        SPINE,
        CHEST,
        NECK,
        HEAD,
        SHOULDER,
        ELBOW,
        WRIST,
        right(SHOULDER),
        right(ELBOW),
        right(WRIST),
        HIP,
        KNEE,
        ANKLE,
        TOES,
        right(HIP),
        right(KNEE),
        right(ANKLE),
        right(TOES),
        GRIP,
        right(GRIP),
        WAIST,
        WAIST,
    ]
};

/// What somebody does at one moment. The skeleton is bent to fit.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// How far the pelvis is from its place at rest.
    pub shift: Vec3,
    pub pelvis: Quat,
    pub chest: Quat,
    pub head: Quat,
    /// Left and right.
    pub arms: [Arm; 2],
    pub feet: [Foot; 2],
    pub seated: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Foot {
    /// Where the ankle is.
    pub ankle: Vec3,
    /// How far the foot and the toes point up, in radians.
    pub pitch: f64,
    pub toes: f64,
    /// How far the foot is turned outward.
    pub out: f64,
    /// Which way the knee points, if it does not follow the foot.
    pub knee: Option<Vec3>,
}

#[derive(Clone, Copy, Debug)]
pub struct Arm {
    pub place: ArmPlace,
    /// How the hand is bent at the wrist.
    pub wrist: Quat,
    /// How the hand is held, whatever the arm does. Then `wrist` does not count.
    pub hand: Option<Quat>,
    /// How far the fingers are closed, in radians.
    pub grip: f64,
    /// How whatever hangs from the hand is turned. Otherwise it hangs upright.
    pub load: Quat,
}

#[derive(Clone, Copy, Debug)]
pub enum ArmPlace {
    Hanging(Hanging),
    /// The wrist is at a place, and the elbow lies toward `elbow`.
    Reaching {
        wrist: Vec3,
        elbow: Vec3,
    },
}

/// How an arm hangs from the shoulder, in radians.
#[derive(Clone, Copy, Debug)]
pub struct Hanging {
    /// How far it swings forward.
    pub forward: f64,
    /// How far it is away from the side.
    pub aside: f64,
    /// How far the elbow is bent.
    pub elbow: f64,
    /// How far the crook of the arm is turned inward.
    pub inward: f64,
}

impl Arm {
    /// An arm that hangs down. In degrees: how far it swings forward, how far the elbow is bent, how far it is away
    /// from the side, and how far its crook is turned inward.
    pub fn hanging(forward: f64, elbow: f64, aside: f64, inward: f64) -> Self {
        let [forward, elbow, aside, inward] = [forward, elbow, aside, inward].map(f64::to_radians);
        Self {
            place: ArmPlace::Hanging(Hanging { forward, aside, elbow, inward }),
            wrist: Quat::IDENTITY,
            hand: None,
            grip: 0.22,
            load: Quat::from_rotation_x(forward * -0.25),
        }
    }

    /// An arm whose wrist is at a place, with its elbow toward `elbow`.
    pub fn reaching(wrist: Vec3, elbow: Vec3) -> Self {
        Self { place: ArmPlace::Reaching { wrist, elbow }, load: Quat::IDENTITY, ..Self::hanging(0., 0., 0., 0.) }
    }
}

/// How a bone lies.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    /// How it is turned from its rest.
    pub turn: Quat,
    /// Where its joint is.
    pub at: Vec3,
    /// For hands, how far the fingers are closed, in radians. For a skirt, 1 if somebody sits in it. Otherwise 0.
    pub extra: f64,
}

/// Lays out the bones for a pose, in the order of [`Bone`].
pub fn build(pose: &Pose) -> [Placed; BONES] {
    let mut bones = Bones([Placed { turn: Quat::IDENTITY, at: Vec3::ZERO, extra: 0. }; BONES]);
    let pelvis = joint::PELVIS + pose.shift;
    let chest = lay_trunk(&mut bones, pose, pelvis);
    for (side, (arm, foot)) in Side::BOTH.into_iter().zip(pose.arms.iter().zip(&pose.feet)) {
        let shoulder = chest + pose.chest * (side.place(joint::SHOULDER) - joint::CHEST);
        lay_arm(&mut bones, side, arm, shoulder, pose.chest);
        let hip = pelvis + pose.pelvis * (side.place(joint::HIP) - joint::PELVIS);
        lay_leg(&mut bones, side, foot, hip);
    }
    lay_skirt(&mut bones, pose, pelvis);
    bones.0
}

struct Bones([Placed; BONES]);

impl Bones {
    fn put(&mut self, bone: Bone, turn: Quat, at: Vec3) {
        self.put_with(bone, turn, at, 0.);
    }

    fn put_with(&mut self, bone: Bone, turn: Quat, at: Vec3, extra: f64) {
        self.0[bone as usize] = Placed { turn, at, extra };
    }

    fn turn(&self, bone: Bone) -> Quat {
        self.0[bone as usize].turn
    }
}

/// Every bone of the trunk starts where the one below it ends. Gives the place of the chest.
fn lay_trunk(bones: &mut Bones, pose: &Pose, pelvis: Vec3) -> Vec3 {
    let spine_turn = pose.pelvis.lerp(pose.chest, 0.5);
    let neck_turn = pose.chest.lerp(pose.head, 0.5);
    let spine = pelvis + pose.pelvis * (joint::SPINE - joint::PELVIS);
    let chest = spine + spine_turn * (joint::CHEST - joint::SPINE);
    let neck = chest + pose.chest * (joint::NECK - joint::CHEST);
    let head = neck + neck_turn * (joint::HEAD - joint::NECK);
    bones.put(Bone::Pelvis, pose.pelvis, pelvis);
    bones.put(Bone::Spine, spine_turn, spine);
    bones.put(Bone::Chest, pose.chest, chest);
    bones.put(Bone::Neck, neck_turn, neck);
    bones.put(Bone::Head, pose.head, head);
    chest
}

fn lay_arm(bones: &mut Bones, side: Side, arm: &Arm, shoulder: Vec3, chest: Quat) {
    let limbs = side.limbs();
    let rest = side.place(ARM);
    let (elbow, wrist) = match arm.place {
        ArmPlace::Reaching { wrist, elbow } => reach(shoulder, wrist, [UPPER_ARM, FOREARM], elbow),
        ArmPlace::Hanging(how) => hang(side, how, shoulder, chest),
    };
    let (upper, fore) = (unit(elbow - shoulder), unit(wrist - elbow));

    let crook = crook(arm.place, upper, fore);
    bones.put(limbs.upper_arm, aim(rest, Vec3::Z, upper, crook), shoulder);

    // the elbow is a hinge: the crook of the arm goes round with the forearm, however far it bends
    let crook = unit(beside(crook, upper));
    let front = crook * fore.dot(upper) - upper * fore.dot(crook);
    let mut forearm = aim(rest, Vec3::Z, fore, front);
    if let Some(hand) = arm.hand {
        // half of what the wrist turns, the forearm turns
        forearm = Quat::from_axis_angle(fore, twist(rest, fore, front, hand) / 2.) * forearm;
    }
    bones.put(limbs.forearm, forearm, elbow);

    let hand = arm.hand.unwrap_or(arm.wrist * forearm);
    bones.put_with(limbs.hand, hand, wrist, arm.grip);
    bones.put(limbs.load, arm.load, wrist + hand * (rest * TO_GRIP));
}

/// Where the elbow and the wrist of a hanging arm are.
fn hang(side: Side, how: Hanging, shoulder: Vec3, chest: Quat) -> (Vec3, Vec3) {
    let Hanging { forward, aside, elbow: bend, inward } = how;
    // the arm goes along with some of what the chest does
    let turn = Quat::IDENTITY.lerp(chest, 0.6) * Quat::from_rotation_x(-forward);
    let s = side.sign();
    let upper = turn * v3(s * aside.sin(), -aside.cos(), 0.);
    let hinge = turn * unit(v3(-inward.cos(), -aside.sin() * s * inward.cos(), -s * inward.sin()));
    let elbow = shoulder + upper * UPPER_ARM;
    let wrist = elbow + Quat::from_axis_angle(hinge, bend) * upper * FOREARM;
    (elbow, wrist)
}

/// Which way the crook of the arm looks. An arm that is all but straight has none, so there it is forward.
fn crook(place: ArmPlace, upper: Vec3, fore: Vec3) -> Vec3 {
    let straight = matches!(place, ArmPlace::Hanging(how) if how.elbow <= 0.2);
    let crook = beside(fore, upper);
    if straight || crook.length() < 0.05 { Vec3::Z } else { crook }
}

/// How far a hand that is held in a given way is turned against its forearm, round the forearm.
fn twist(rest: Vec3, fore: Vec3, front: Vec3, hand: Quat) -> f64 {
    let thumb = beside(hand * Vec3::Z, fore);
    if (hand * rest).dot(fore) > 0.2 && thumb.length() > 0.2 {
        front.cross(thumb).dot(fore).atan2(front.dot(thumb))
    } else {
        0.
    }
}

/// Two bones that reach from `from` to `to`, bent toward `pole`: where the joint between them is and where they end.
fn reach(from: Vec3, to: Vec3, lengths: [f64; 2], pole: Vec3) -> (Vec3, Vec3) {
    let [first, second] = lengths;
    // never quite stretched
    let most = (first + second) * 0.9985;
    let asked = (to - from).length();
    let (end, far) = if asked > most { (from + (to - from) * (most / asked), most) } else { (to, asked) };
    let way = unit(end - from);
    let along = (first * first - second * second + far * far) / (2. * far);
    let aside = (first * first - along * along).max(0.).sqrt();
    (from + way * along + unit(beside(pole, way)) * aside, end)
}

fn lay_leg(bones: &mut Bones, side: Side, foot: &Foot, hip: Vec3) {
    let limbs = side.limbs();
    let [rest_hip, rest_knee, rest_ankle, rest_toes] =
        [joint::HIP, joint::KNEE, joint::ANKLE, joint::TOES].map(|p| side.place(p));
    let lengths = [(rest_knee - rest_hip).length(), (rest_ankle - rest_knee).length()];
    let out = Quat::from_rotation_y(side.sign() * foot.out);
    let pole = foot.knee.unwrap_or(out * v3(side.sign() * 0.02, 0., 1.));
    let (knee, ankle) = reach(hip, foot.ankle, lengths, pole);

    let thigh = aim(rest_knee - rest_hip, Vec3::Z, unit(knee - hip), pole);
    let shin = aim(rest_ankle - rest_knee, Vec3::Z, unit(ankle - knee), pole);
    let sole = out * Quat::from_rotation_x(-foot.pitch);
    let toes = out * Quat::from_rotation_x(-foot.toes);
    bones.put(limbs.thigh, thigh, hip);
    bones.put(limbs.shin, shin, knee);
    bones.put(limbs.foot, sole, ankle);
    bones.put(limbs.toes, toes, ankle + sole * (rest_toes - rest_ankle));
}

fn lay_skirt(bones: &mut Bones, pose: &Pose, pelvis: Vec3) {
    let waist = pelvis + pose.pelvis * (joint::WAIST - joint::PELVIS);
    let [left, right] = [Bone::LeftThigh, Bone::RightThigh].map(|thigh| forward_angle(bones.turn(thigh)));
    if pose.seated {
        for bone in [Bone::SkirtFront, Bone::SkirtBack] {
            bones.put_with(bone, Quat::from_rotation_x(-(left + right) / 2.), waist, 1.);
        }
        return;
    }
    for (bone, angle) in [(Bone::SkirtFront, left.max(right)), (Bone::SkirtBack, left.min(right))] {
        // cloth hangs back a little from a leg that swings
        let swing = angle * (0.82 + 0.18 * sat(angle.abs() / 1.1));
        bones.put(bone, Quat::from_rotation_x(-swing).lerp(pose.pelvis, 0.15), waist);
    }
}

/// How far forward a leg points that is turned like this, in radians.
fn forward_angle(leg: Quat) -> f64 {
    let down = leg * -Vec3::Y;
    down.z.atan2(-down.y)
}
