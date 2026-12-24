//! Turns in space.

use crate::math::{Vec3, unit};
use glam::DMat3 as Mat3;
pub use glam::DQuat as Quat;

/// First tipped to the left, then bowed forward, then turned to the left. In radians.
pub fn turn(yaw: f64, bow: f64, tip: f64) -> Quat {
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(bow) * Quat::from_rotation_z(-tip)
}

/// What is left of `v` without its part along `way`, which has to be one long.
pub fn beside(v: Vec3, way: Vec3) -> Vec3 {
    v - way * v.dot(way)
}

/// The turn that takes the direction `from`, with `side` to one side of it, to `to` with `to_side`.
pub fn aim(from: Vec3, side: Vec3, to: Vec3, to_side: Vec3) -> Quat {
    let axes = |way: Vec3, side: Vec3| {
        let way = unit(way);
        let side = unit(beside(side, way));
        Mat3::from_cols(way, side, way.cross(side))
    };
    quaternion(axes(to, to_side) * axes(from, side).transpose())
}

/// A turn can be written in two ways, which differ in sign. This is the one with a positive real part, or, for large
/// turns, with a positive largest part.
fn quaternion(turn: Mat3) -> Quat {
    let q = Quat::from_mat3(&turn);
    let largest = |a: f64, b: f64| if b.abs() > a.abs() { b } else { a };
    let leading = if q.w.abs() > 0.5 { q.w } else { largest(largest(q.x, q.y), q.z) };
    if leading < 0. { -q } else { q }
}
