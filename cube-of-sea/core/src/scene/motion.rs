//! The phone's sense of gravity, as a sideways pull on the water.
//!
//! Side to side the scene stays true to the real world: roll the phone and the water stays level. Nobody holds a phone at
//! the same angle for long, so forwards and backwards it only feels the change from how the phone has been held during the
//! last few seconds.

use std::f64::consts::TAU;

use crate::math::{V3, clamp01, ease, mix};

/// Strongest pull, as a share of gravity.
const MOST: f64 = 0.25;

#[derive(Default)]
pub struct Motion {
    /// To the right of the screen and towards the viewer, in units of gravity.
    pub pull: [f64; 2],
    /// A sharp shake since the last look, from 0 to 1.
    pub jolt: f64,
    slow: Option<V3>,
    base: Option<f64>,
}

impl Motion {
    /// down: where gravity pulls and how hard, shaking included, in units of gravity. To the right, up, and out of the screen.
    pub fn feel(&mut self, down: V3, dt: f64) {
        let slow = self.slow.unwrap_or(down);
        self.jolt = self.jolt.max(clamp01((down.distance(slow) - 0.7) / 1.6));
        self.slow = Some(slow.lerp(down, ease(dt, 0.35)));

        let pitch = (-down.y).atan2(-down.z);
        let base = self.base.unwrap_or(pitch);
        let lean = pitch - base;
        let lean = lean - TAU * (lean / TAU).round();
        self.base = Some(base + lean * ease(dt, 7.0));
        let near = lean.clamp(-1.4, 1.4).sin() * down.y.hypot(down.z).min(2.0);

        // Gentle angles come through as they are, big ones and shakes level off
        let l = down.x.hypot(near);
        let f = if l > 1e-4 { MOST * (l / MOST).tanh() / l } else { 0.0 };
        let k = ease(dt, 0.05);
        self.pull = [mix(self.pull[0], down.x * f, k), mix(self.pull[1], near * f, k)];
    }
}
