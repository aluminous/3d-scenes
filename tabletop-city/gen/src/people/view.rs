//! Lists of the people who are in view.

use super::clothes::{Look, COATS, LOOKS};
use super::groups::{DOG_STEPS, GROUPS, WITH_DOG};
use super::walker::Walker;
use super::{dog, narrow, person, wide, Folk};
use crate::draw::*;
use crate::prelude::*;

/// Figures further away than this have the plain shape.
const NEAR: f64 = 125.0;
/// Beyond these distances there are no dogs, and nobody who sits or stands about.
const DOGS: f64 = 260.0;
const FOLK: f64 = 420.0;

/// Shapes for close by and for further away, and dogs.
pub struct PeopleSets {
    pub fine: Crowd<Figure>,
    pub plain: Crowd<Figure>,
    pub dog: Crowd<Figure>,
}

/// Adds a figure to a list, if there is still room.
fn put(set: &mut Crowd<Figure>, p: P3, size: f64, h: P2, phase: f64, gait: f64, look: &Look) {
    if !set.full() {
        let (a, b) = (narrow([p[0], p[1], p[2], size]), narrow([h[0], h[1], phase, gait]));
        set.put(Figure { a, b, c: look.top, d: look.legs });
    }
}
/// Whether somebody who stands here is out of view.
fn hidden(eye: &Eye, p: P3) -> bool {
    eye.misses([p[0], p[1] + 1.0, p[2]], 2.5)
}
/// How large people are at a distance: they shrink before they vanish out of reach.
fn shrink(reach: f64, d: f64) -> f64 {
    smooth(reach, reach * 0.72, d)
}

impl PeopleSets {
    pub(super) fn new() -> Self {
        Self { fine: Crowd::new(person(true), 900), plain: Crowd::new(person(false), 9000), dog: Crowd::new(dog(), 60) }
    }
    /// Empties the lists to fill them again.
    pub(super) fn restart(&mut self) {
        for set in [&mut self.fine, &mut self.plain, &mut self.dog] {
            set.restart();
        }
    }
    /// The list for a group at a distance. The fine one is given up a little before it is full, so that no group is
    /// torn apart.
    fn at(&mut self, d: f64) -> &mut Crowd<Figure> {
        if d < NEAR && self.fine.list.len() + 3 < self.fine.max {
            &mut self.fine
        } else {
            &mut self.plain
        }
    }
    /// Lists a group that walks, if it is in view and within reach.
    pub(super) fn add_walker(&mut self, w: &Walker, looks: &[Look], eye: &Eye, reach: f64) {
        let p = wide(w.p);
        let (x, y, z) = (p[0] - eye.p[0], p[1] - eye.p[1], p[2] - eye.p[2]);
        let d2 = x * x + y * y + z * z;
        if d2 > reach * reach || hidden(eye, p) {
            return;
        }
        let d = d2.sqrt();
        let h = wide(w.h);
        let l = or1(hypot(h[0], h[1]));
        let [hx, hz] = [h[0] / l, h[1] / l];
        let size = w.size as f64 * shrink(reach, d);
        let (phase, gait) = (w.phase as f64, w.gait as f64);
        let at = |side: f64, ahead: f64| [p[0] - hz * side + hx * ahead, p[1], p[2] + hx * side + hz * ahead];

        let set = self.at(d);
        for m in GROUPS[w.group].members {
            let look = &looks[(w.look + m.number * 677) % LOOKS];
            let step = phase * m.steps + m.number as f64;
            put(set, at(m.side, m.ahead), size * m.size, [hx, hz], step, gait, look);
        }
        if w.group == WITH_DOG && d < DOGS {
            let [r, g, b] = COATS[w.look % COATS.len()];
            let look = Look { top: [r, g, b, looks[0].top[3]], ..looks[0] };
            let small = 0.34 + (w.look % 7) as f64 * 0.022;
            put(&mut self.dog, at(0.5, 0.75), size * small, [hx, hz], phase * DOG_STEPS, gait * 1.1, &look);
        }
    }
    /// Lists somebody who sits or stands about, if in view and within reach.
    pub(super) fn add_folk(&mut self, f: &Folk, looks: &[Look], eye: &Eye, reach: f64) {
        let d = hypot3(f.p[0] - eye.p[0], f.p[1] - eye.p[1], f.p[2] - eye.p[2]);
        let reach = reach.min(FOLK);
        if d <= reach && !hidden(eye, f.p) {
            put(self.at(d), f.p, f.size * shrink(reach, d), f.h, 0.0, f.gait, &looks[f.look % LOOKS]);
        }
    }
}
