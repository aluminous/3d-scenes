//! Walking.

use super::skeleton::{Arm, Foot, Pose, Side};
use super::turn::{Quat, turn};
use crate::math::{PI, TAU, Vec2, Vec3, lerp, v2, v3};

/// How somebody walks. Lengths are in meters, angles in degrees. Start from `WALK`.
#[derive(Clone, Copy)]
pub struct Walk {
    /// The way covered in one round, which is two steps.
    pub stride: f64,
    /// When the foot on the ground is right below the body, as a share of the round after its heel came down.
    pub middle: f64,
    /// How far each foot is from the line that is walked along, beyond the least.
    pub apart: f64,
    /// How much lower the pelvis is than in somebody who stands, and how far it goes up and down and from side to side.
    pub drop: f64,
    pub bob: f64,
    pub sway: f64,
    /// How far the pelvis turns forward with each leg, and how far it tips.
    pub twist: f64,
    pub tip: f64,
    /// How far the chest leans forward, and how far the head is bowed.
    pub lean: f64,
    pub look: f64,
    /// How far the arms swing, how far the elbows are bent at least and how much more they bend as the arm comes
    /// forward, and how far the arms are away from the sides.
    pub swing: f64,
    pub elbow: [f64; 2],
    pub aside: f64,
    /// How far the feet are turned outward.
    pub out: f64,
    /// How much the feet roll from heel to toe, 1 being usual.
    pub roll: f64,
    /// How much higher than usual the feet are lifted.
    pub clear: f64,
    pub left: Hold,
    pub right: Hold,
}

/// What an arm does while walking.
#[derive(Clone, Copy)]
pub enum Hold {
    /// It swings.
    Free,
    /// Something heavy in the hand keeps it down.
    Loaded,
    /// The hand has something to do. Given are how far through its swing the arm would be, in radians, and how far the
    /// pelvis has moved.
    Busy(fn(f64, Vec3) -> Arm),
}

pub const WALK: Walk = Walk {
    stride: 1.46,
    middle: 0.256,
    apart: 0.052,
    drop: 0.031,
    bob: 0.0215,
    sway: 0.021,
    twist: 5.,
    tip: 4.2,
    lean: 2.5,
    look: 0.,
    swing: 17.,
    elbow: [17., 25.],
    aside: 9.,
    out: 6.,
    roll: 1.,
    clear: 0.,
    left: Hold::Free,
    right: Hold::Free,
};

impl Walk {
    /// The pose `u` of a round after the left heel came down.
    pub fn pose(&self, u: f64) -> Pose {
        let w = TAU * u;
        let shift = v3(
            self.sway * (w - TAU * 0.30).cos(),
            -self.drop + self.bob * (2. * w - TAU * 0.57).cos(),
            0.006 * (2. * w).sin(),
        );
        let yaw = -self.twist.to_radians() * (w + 0.12).cos();
        let tip = -self.tip.to_radians() * (w + 0.45).sin();
        let lean = (self.lean + 0.8 * (2. * w).cos()).to_radians();
        let look = (self.look + 1. + 0.6 * (2. * w + 1.).cos()).to_radians();
        Pose {
            shift,
            pelvis: turn(yaw, 3_f64.to_radians(), tip),
            // the chest turns against the pelvis, and the head stays as it is
            chest: turn(-yaw * 0.95, lean, -tip * 0.35),
            head: turn(-yaw * 0.15, look, -tip * 0.1),
            arms: [self.arm(self.left, w, shift), self.arm(self.right, w + PI, shift)],
            feet: [self.foot(Side::Left, u % 1.), self.foot(Side::Right, (u + 0.5) % 1.)],
            seated: false,
        }
    }

    /// `w`: how far through its swing the arm is, in radians.
    fn arm(&self, hold: Hold, w: f64, shift: Vec3) -> Arm {
        let arm = match hold {
            Hold::Free => {
                let forward = -3. - self.swing * (w - 0.2).cos();
                let elbow = self.elbow[0] + self.elbow[1] * (0.5 - 0.5 * (w - 0.42).cos());
                Arm::hanging(forward, elbow, self.aside + 1.5 * w.cos(), 16.)
            }
            Hold::Loaded => Arm { grip: 2.3, ..Arm::hanging(1., 5., 7., 5.73) },
            Hold::Busy(arm) => return arm(w, shift),
        };
        Arm { wrist: Quat::from_rotation_x(0.06 * w.sin()), ..arm }
    }

    /// `u`: how much of a round has passed since the heel of this foot came down.
    fn foot(&self, side: Side, u: f64) -> Foot {
        let ankle = if u <= OFF { self.on_the_ground(u) } else { self.in_the_air((u - OFF) / (1. - OFF)) };
        Foot {
            ankle: side.place(v3(self.apart + 0.030, ankle.y, ankle.x)),
            pitch: self.angle(&PITCH, u),
            toes: self.angle(&TOES, u),
            out: self.out.to_radians(),
            knee: None,
        }
    }

    fn angle<const N: usize>(&self, curve: &Curve<N>, u: f64) -> f64 {
        curve.at(u).to_radians() * self.roll
    }

    /// Where the ankle is, forward and up, while the foot is on the ground. First the foot rocks on the heel, then on
    /// the joint of the toes, then on their tips.
    fn on_the_ground(&self, u: f64) -> Vec2 {
        let pitch = Vec2::from_angle(self.angle(&PITCH, u));
        let below = v2(-0.022 + self.stride * (self.middle - u), 0.);
        if u < 0.09 {
            return below + v2(HEEL.x, 0.) + pitch.rotate(-HEEL);
        }
        let toes = if u > 0.53 { Vec2::from_angle(self.angle(&TOES, u)).rotate(TIP) } else { TIP };
        below + v2(BALL.x - TIP.x, 0.) + toes + pitch.rotate(-BALL)
    }

    /// `t`: how much of the swing has passed.
    fn in_the_air(&self, t: f64) -> Vec2 {
        let (from, to) = (self.on_the_ground(OFF), self.on_the_ground(0.));
        let end = LIFT.at(1.);
        let lift = (LIFT.at(t) - end) / (1. - end);
        v2(lerp(from.x, to.x, AHEAD.at(t)), to.y + (from.y - to.y) * lift + self.clear * (PI * t).sin())
    }
}

/// When the toes leave the ground, as a share of the round.
const OFF: f64 = 0.62;

// Seen from the side, forward and up: the place where the heel touches the ground and the joint of the toes, both from
// the ankle, and this joint from the tips of the toes.
const HEEL: Vec2 = v2(-0.060, -0.072);
const BALL: Vec2 = v2(0.122, -0.048);
const TIP: Vec2 = v2(-0.084, 0.024);

/// How far the foot points up through a round, in degrees.
const PITCH: Curve<15> = Curve::new([
    [0., 20.],
    [0.05, 8.],
    [0.09, 0.],
    [0.36, 0.],
    [0.43, -3.5],
    [0.50, -14.],
    [0.56, -33.],
    [0.62, -57.],
    [0.67, -59.],
    [0.73, -43.],
    [0.80, -17.],
    [0.86, 2.],
    [0.93, 16.],
    [0.98, 21.],
    [1., 20.],
]);

/// The same for the toes.
const TOES: Curve<13> = Curve::new([
    [0., 20.],
    [0.05, 8.],
    [0.09, 0.],
    [0.53, 0.],
    [0.58, -10.],
    [0.62, -29.],
    [0.67, -44.],
    [0.73, -38.],
    [0.80, -16.],
    [0.86, 3.],
    [0.93, 18.],
    [0.98, 23.],
    [1., 20.],
]);

/// How high the ankle is carried through the swing, as a share of its height when the toes leave the ground.
const LIFT: Curve<8> = Curve::new([
    [0., 1.],
    [0.16, 1.19],
    [0.30, 1.12],
    [0.47, 0.84],
    [0.60, 0.64],
    [0.74, 0.52],
    [0.88, 0.455],
    [1., 0.45],
]);

/// How much of its way forward it has gone.
const AHEAD: Curve<8> = Curve::new([
    [0., 0.],
    [0.21, 0.215],
    [0.47, 0.52],
    [0.60, 0.69],
    [0.74, 0.87],
    [0.88, 0.985],
    [0.95, 1.004],
    [1., 1.],
]);

/// A smooth line through points `[x, y]` that never overshoots them.
struct Curve<const N: usize> {
    points: [[f64; 2]; N],
    /// How steep it is at each point.
    slopes: [f64; N],
}

impl<const N: usize> Curve<N> {
    const fn new(points: [[f64; 2]; N]) -> Self {
        const fn steepness([x0, y0]: [f64; 2], [x1, y1]: [f64; 2]) -> f64 {
            (y1 - y0) / (x1 - x0)
        }
        let mut slopes = [0.; N];
        slopes[0] = steepness(points[0], points[1]);
        slopes[N - 1] = steepness(points[N - 2], points[N - 1]);
        let mut i = 1;
        while i < N - 1 {
            let (before, after) = (steepness(points[i - 1], points[i]), steepness(points[i], points[i + 1]));
            // level where it turns round, and otherwise the harmonic mean of the two sides
            slopes[i] = if before * after <= 0. { 0. } else { 2. * before * after / (before + after) };
            i += 1;
        }
        Self { points, slopes }
    }

    fn at(&self, x: f64) -> f64 {
        let i = self.points[1..N - 1].partition_point(|p| p[0] < x);
        let ([x0, y0], [x1, y1]) = (self.points[i], self.points[i + 1]);
        let (from, to) = (self.slopes[i] * (x1 - x0), self.slopes[i + 1] * (x1 - x0));
        let t = (x - x0) / (x1 - x0);
        let u = 1. - t;
        y0 * u * u * (1. + 2. * t) + from * t * u * u + y1 * t * t * (3. - 2. * t) - to * t * t * u
    }
}
