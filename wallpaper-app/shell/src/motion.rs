//! Turns accelerometer readings into the two motion inputs: `down` (raw gravity, shaking included) and `tilt` (how far the phone is turned from how it is being held).

const FULL: f32 = 0.5; // radians from rest that read as most of 1
const SMOOTH: f32 = 0.12; // seconds
const SETTLE: f32 = 8.0; // seconds until a new way of holding the phone counts as rest

#[derive(Clone, Copy, Default)]
pub struct Motion {
    gravity: Option<[f32; 3]>,
    pose: [f32; 2],
    rest: [f32; 2],
    down: Option<[f32; 3]>,
    shown: [f32; 2],
}

fn toward(from: f32, to: f32, dt: f32, time: f32) -> f32 { from + (to - from) * (1.0 - (-dt / time).exp()) }
fn wrap(a: f32) -> f32 { use std::f32::consts::{PI, TAU}; (a + PI).rem_euclid(TAU) - PI }

impl Motion {
    /// `a`: acceleration in g on screen axes (right, up, out of the screen) as the sensor gives it, so a phone at rest reads 1 g upward.
    pub fn feed(&mut self, a: [f32; 3], dt: f32) {
        if !a.iter().all(|v| v.is_finite()) { return; }
        self.down = Some(a.map(|v| -v));
        let g = match self.gravity { Some(g) => std::array::from_fn(|i| toward(g[i], a[i], dt, SMOOTH)), None => a };
        let len = g.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-3);
        let upright = g[1].hypot(g[2]) / len;
        self.pose[0] = -(g[0] / len).clamp(-1.0, 1.0).asin();
        if upright > 0.25 { self.pose[1] = g[2].atan2(g[1]); } // on its side, there is no telling
        if self.gravity.is_none() { self.rest = self.pose; }
        self.gravity = Some(g);
        for i in 0..2 { self.rest[i] = wrap(self.rest[i] + wrap(self.pose[i] - self.rest[i]) * (1.0 - (-dt / SETTLE).exp())); }
    }
    /// The phone was out of sight: however it is held next is rest.
    pub fn rest(&mut self) { self.gravity = None; }
    /// The inputs for the next frame, `dt` seconds after the last.
    pub fn next(&mut self, dt: f32) -> ([f32; 2], [f32; 3]) {
        for i in 0..2 {
            let to = if self.gravity.is_some() { (wrap(self.pose[i] - self.rest[i]) / FULL).tanh() } else { 0.0 };
            self.shown[i] = toward(self.shown[i], to, dt, SMOOTH);
        }
        (self.shown, self.down.unwrap_or([0.0, -1.0, 0.0]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hold(m: &mut Motion, a: [f32; 3], seconds: f32) -> [f32; 2] {
        let mut t = [0.0; 2];
        for _ in 0..(seconds * 50.0) as usize { m.feed(a, 0.02); t = m.next(0.02).0; }
        t
    }
    #[test]
    fn rest_is_zero_however_it_is_held() {
        for a in [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.7, 0.7], [1.0, 0.0, 0.0], [0.0, -1.0, -0.01]] {
            let t = hold(&mut Motion::default(), a, 1.0);
            assert!(t[0].abs() < 1e-3 && t[1].abs() < 1e-3, "{a:?} {t:?}");
        }
    }
    #[test]
    fn turning_shows_then_settles() {
        let mut m = Motion::default();
        hold(&mut m, [0.0, 0.7, 0.7], 1.0);
        let t = hold(&mut m, [-0.3, 0.67, 0.67], 0.7); // right edge down
        assert!(t[0] > 0.4 && t[0] < 0.7 && t[1].abs() < 0.05, "{t:?}");
        let t = hold(&mut m, [0.0, 0.5, 0.86], 0.7); // top edge away
        assert!(t[1] > 0.2, "{t:?}");
        let t = hold(&mut m, [0.0, 0.5, 0.86], 40.0);
        assert!(t[0].abs() < 0.02 && t[1].abs() < 0.02, "{t:?}");
    }
    #[test]
    fn face_down_has_no_jump() {
        let mut m = Motion::default();
        hold(&mut m, [0.0, -1.0, 0.05], 1.0);
        let t = hold(&mut m, [0.0, -1.0, -0.05], 1.0);
        assert!(t[1].abs() < 0.3, "{t:?}");
    }
    #[test]
    fn down_is_raw_and_defaults_to_the_bottom_of_the_screen() {
        let mut m = Motion::default();
        assert_eq!(m.next(0.02), ([0.0; 2], [0.0, -1.0, 0.0]));
        m.feed([0.5, 2.0, 0.0], 0.02);
        assert_eq!(m.next(0.02).1, [-0.5, -2.0, 0.0]);
        m.feed([f32::NAN, 0.0, 0.0], 0.02);
        assert_eq!(m.next(0.02).1, [-0.5, -2.0, 0.0]);
    }
}
