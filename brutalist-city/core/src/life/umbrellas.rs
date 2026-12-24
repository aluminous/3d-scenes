//! When the rain begins, umbrellas go up one after another. When it stops, and in a hall, they are put away again.

use super::Life;
use super::crowd::Walker;
use crate::clips::Clip;
use crate::path::{Place, chunk, place};
use crate::people::{item, ways};

impl Life {
    /// Whether it rains on whoever is at `z`.
    pub(super) fn is_wet(&self, z: f64) -> bool {
        self.day.wet && place(chunk(z)) != Place::Hall
    }

    /// Nobody does it right in front of the camera.
    pub(super) fn mind_umbrella(&self, w: &mut Walker, dt: f64) {
        let has_one = w.clip == Clip::Brolly;
        let wants_one = self.is_wet(w.z) && w.luck < 0.82;
        if has_one == wants_one {
            w.umbrella.urge = 0.;
            w.umbrella.open = (w.umbrella.open + dt * 2.).min(1.);
            return;
        }
        w.umbrella.urge += dt;
        let is_unseen = w.shown < 0.05;
        let has_begun = w.umbrella.open < 1.;
        if !is_unseen && !has_begun && !self.is_time(w) {
            return;
        }
        if has_one {
            w.umbrella.open = if is_unseen { 0. } else { w.umbrella.open - dt * 1.8 };
            if w.umbrella.open <= 0. {
                w.put_away();
            }
        } else {
            w.put_up();
        }
    }

    /// Whether somebody has thought about it for long enough, and is far enough from the camera.
    fn is_time(&self, w: &Walker) -> bool {
        let urge = w.umbrella.urge;
        let away = (w.z - self.eye.z).hypot(self.eye.y - 1.5);
        let near = if urge > 25. { 10. } else { 24. };
        urge >= 1.5 + 13. * (w.seed * 17.).fract() && away >= near
    }
}

impl Walker {
    fn put_up(&mut self) {
        self.umbrella.before = Some((self.clip, self.items, self.pace));
        self.umbrella.open = 0.;
        self.clip = Clip::Brolly;
        self.items = item::BROLLY;
        self.pace = self.pace.min(Clip::Brolly.stride().1 * 1.08);
    }

    fn put_away(&mut self) {
        self.umbrella.open = 1.;
        // whoever came with an umbrella has never been seen without it
        (self.clip, self.items, self.pace) = self.umbrella.before.unwrap_or_else(|| {
            let (clip, items) = ways(self.who, (self.seed * 7.).fract());
            let pace = clip.stride().1 * self.size.sqrt() * (0.9 + 0.2 * (self.seed * 23.).fract());
            (clip, items, pace)
        });
    }
}
