//! Vectors and matrices. Places are worked out in `f64`, as the maze has no end; `f32` begins where data goes to the graphics card.

pub use std::f64::consts::{PI, TAU};

pub type V3 = [f64; 3];
/// Column by column.
pub type Mat4 = [f32; 16];

/// Unlike [`f64::clamp`] it does not panic on odd bounds.
pub fn clamp(x: f64, a: f64, b: f64) -> f64 {
    if x < a {
        a
    } else if x > b {
        b
    } else {
        x
    }
}
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// 0 up to `a`, 1 from `b` on, smooth in between. `a` may be the larger one: then it falls.
pub fn sstep(a: f64, b: f64, x: f64) -> f64 {
    let x = clamp((x - a) / (b - a), 0., 1.);
    x * x * (3. - 2. * x)
}
/// How far `x` gets towards its goal in `dt` seconds if it needs about `time` seconds for most of the way.
pub fn ease(dt: f64, time: f64) -> f64 {
    1. - (-dt / time).exp()
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
/// A zero vector stays as it is.
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    if l == 0. {
        a
    } else {
        mul(a, 1. / l)
    }
}
pub fn lerp(a: V3, b: V3, t: f64) -> V3 {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

/// Which way somebody looks who has turned this far to the right from `-z`, and this far up.
pub fn ahead(turn: f64, up: f64) -> V3 {
    [turn.sin() * up.cos(), up.sin(), -turn.cos() * up.cos()]
}
/// The turn and the height of a direction, the other way round.
pub fn turns(d: V3) -> [f64; 2] {
    [d[0].atan2(-d[2]), d[1].atan2(d[0].hypot(d[2]))]
}
/// The shorter way from one turn to another.
pub fn turn_between(from: f64, to: f64) -> f64 {
    (to - from + PI).rem_euclid(TAU) - PI
}

pub fn mul4(a: &Mat4, b: &Mat4) -> Mat4 {
    std::array::from_fn(|i| {
        let (c, r) = (i / 4, i % 4);
        (0..4).map(|k| f64::from(a[k * 4 + r]) * f64::from(b[c * 4 + k])).sum::<f64>() as f32
    })
}
/// A camera's projection: height of view and width to height. Depth is 1 at `near` and falls to 0 without an end: that way `f32`
/// tells far things apart as well as near ones.
pub fn persp(fov: f64, aspect: f64, near: f64) -> Mat4 {
    let t = 1. / (fov / 2.).tan();
    let mut o = [0f32; 16];
    o[0] = (t / aspect) as f32;
    o[5] = t as f32;
    o[11] = -1.;
    o[14] = near as f32;
    o
}
/// What the world looks like from `p`, given where right, up and ahead point.
pub fn seen_from(p: V3, r: V3, u: V3, f: V3) -> Mat4 {
    [r[0], u[0], -f[0], 0., r[1], u[1], -f[1], 0., r[2], u[2], -f[2], 0., -dot(r, p), -dot(u, p), dot(f, p), 1.]
        .map(|v| v as f32)
}
/// A box that is `s` to either side and reaches from `near`, where depth is 1, to `far`, where it is 0.
pub fn ortho(s: f64, near: f64, far: f64) -> Mat4 {
    let mut o = [0f32; 16];
    o[0] = (1. / s) as f32;
    o[5] = (1. / s) as f32;
    o[10] = (1. / (far - near)) as f32;
    o[14] = (far / (far - near)) as f32;
    o[15] = 1.;
    o
}
/// Where a matrix puts a point, before anything is divided.
pub fn put(m: &Mat4, p: V3) -> [f64; 4] {
    std::array::from_fn(|r| (0..3).map(|c| f64::from(m[c * 4 + r]) * p[c]).sum::<f64>() + f64::from(m[12 + r]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_camera_sees_what_is_ahead_in_the_middle() {
        let (eye, turn, up) = ([3., 10., -2.], 0.7, -0.2);
        let f = ahead(turn, up);
        let r = norm(cross(f, [0., 1., 0.]));
        let m = mul4(&persp(1., 1.5, 0.5), &seen_from(eye, r, cross(r, f), f));
        let [x, y, z, w] = put(&m, add(eye, mul(f, 20.)));
        assert!(x.abs() < 1e-4 && y.abs() < 1e-4 && (w - 20.).abs() < 1e-3);
        assert!((z / w - 0.5 / 20.).abs() < 1e-6, "depth {}", z / w);
        let right = put(&m, add(eye, add(mul(f, 20.), r)));
        assert!(right[0] > 0.);
        let [t, u] = turns(f);
        assert!((t - turn).abs() < 1e-9 && (u - up).abs() < 1e-9);
        assert!((turn_between(3., -3.) - (TAU - 6.)).abs() < 1e-9);
    }
}
