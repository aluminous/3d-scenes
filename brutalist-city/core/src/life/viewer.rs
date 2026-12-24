//! Whoever watches may go on foot. Then they are one more walker among the others: nobody sees them, but everybody
//! makes room.

use super::Life;
use super::crowd::Walker;
use crate::math::*;
use crate::path::{beside, path_dx, walk_band};

/// Where the viewer on foot is, and how they walk.
#[derive(Clone, Copy, Debug)]
pub struct Me {
    pub feet: Vec3,
    /// Which way the street runs a little further on, as a yaw.
    pub heading: f64,
    /// Meters along the avenue.
    pub z: f64,
    /// The side of the street they are on: 1 or -1.
    pub side: f64,
    /// Meters a second, and the same as a direction: across the avenue and along it.
    pub speed: f64,
    pub drift: [f64; 2],
    /// Which part of a stride they are in, 0 to 1.
    pub step: f64,
}

impl Life {
    /// Joins the people on the footway close to `z`, on the side 1 or -1, and walks along with `pace` meters a second.
    pub fn join(&mut self, z: f64, side: f64, pace: f64) {
        self.leave();
        let mut w = Walker { pace, speed: pace, ..Walker::new(side, 1., z) };
        // the first place that nobody has
        for k in 0..40 {
            w.z = z + f64::from(k) * 0.5;
            w.off = w.footway(w.z).favorite;
            let is_close = |g: &Walker| g.shown > 0.1 && (g.off - w.off).hypot(g.z - w.z) < 1.6;
            if !self.crowd.iter().any(is_close) {
                break;
            }
        }
        self.viewer = Some(self.crowd.add(w));
    }

    /// Takes off again.
    pub fn leave(&mut self) {
        if let Some(viewer) = self.viewer.take() {
            self.crowd.remove(|id, _| id == viewer);
        }
    }

    /// The speed that the viewer on foot would like, in meters a second.
    pub fn set_pace(&mut self, pace: f64) {
        if let Some(viewer) = self.viewer {
            self.crowd[viewer].pace = pace;
        }
    }

    /// None unless the viewer is on foot.
    pub fn me(&self) -> Option<Me> {
        let w = &self.crowd[self.viewer?];
        let at = beside(w.z, w.off);
        Some(Me {
            feet: v3(at.x, walk_band(w.z, 0.).y, at.y),
            heading: path_dx(w.z + 7.).atan(),
            z: w.z,
            side: w.side,
            speed: w.speed,
            drift: w.motion.to_array(),
            step: w.phase,
        })
    }
}
