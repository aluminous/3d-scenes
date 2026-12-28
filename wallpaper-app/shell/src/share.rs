//! How much a scene has to draw: as much as the graphics chip can do in time, or as somebody chose, and less where nobody would see it.
//! Only the app knows why a frame was late or left out, so scenes do not measure anything themselves.
use controls::Pace;

/// Frames a second behind something blurred, and the most of the resolution along an edge.
pub const COVERED_FPS: f32 = 20.0;
const COVERED: f32 = 0.4;
const LEAST: f32 = 0.2;
/// A frame that took so many times too long, by itself, is one in which the scene was busy with something else, such as another place.
const HITCH: f32 = 2.5;
const PAUSE: u32 = 45; // frames after a break that do not count

pub struct Share { pace: Pace, hitch: bool }
impl Default for Share {
    fn default() -> Self {
        // how rich the picture is was chosen in the settings, so this is only about pixels, and begins with all of them
        let mut pace = Pace::new(2, Some(2));
        pace.open(0.0);
        Share { pace, hitch: false }
    }
}
impl Share {
    /// Time was spent on something else than frames.
    pub fn rest(&mut self) { (self.hitch, _) = (false, self.pace.rest(PAUSE)); }
    /// Another frame, `ms` after the last one, where `fps` a second were wanted.
    pub fn judge(&mut self, ms: f32, fps: f32) {
        self.pace.aim(fps);
        let long = ms > HITCH * 1000.0 / fps;
        if long && !std::mem::replace(&mut self.hitch, long) { return; }
        self.hitch = long;
        self.pace.judge(ms, None);
    }
    /// The share to draw at, and whether it is one of the window's resolution. `chosen`: by hand, or 0. `most`: no more than this unless it was chosen.
    pub fn next(&self, chosen: f32, most: f32, covered: bool) -> (f32, bool) {
        let share = if chosen > 0.0 { chosen } else { self.pace.scale().min(most) };
        (if covered { share.min(COVERED) } else { share }.clamp(LEAST, 1.0), chosen > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Plays on a chip that needs `whole` ms for all pixels.
    fn play(s: &mut Share, seconds: f32, whole: f32, fps: f32) -> f32 {
        let mut t = 0.0;
        while t < seconds * 1e3 {
            let ms = (whole * s.next(0.0, 1.0, false).0.powi(2)).max(1000.0 / fps);
            s.judge(ms, fps);
            t += ms;
        }
        s.next(0.0, 1.0, false).0
    }
    #[test]
    fn a_slow_chip_gets_fewer_pixels() {
        let mut s = Share::default();
        assert_eq!(play(&mut s, 60.0, 20.0, 30.0), 1.0);
        assert!(play(&mut s, 60.0, 70.0, 30.0) < 0.8);
        assert_eq!(play(&mut s, 900.0, 10.0, 30.0), 1.0, "and more again");
    }
    #[test]
    fn fewer_frames_are_not_a_slow_chip() { assert_eq!(play(&mut Share::default(), 60.0, 20.0, 20.0), 1.0); }
    #[test]
    fn one_long_frame_is_not_a_slow_chip() {
        let mut s = Share::default();
        for i in 0..2000 { s.judge(if i % 100 == 99 { 700.0 } else { 33.3 }, 30.0); }
        assert_eq!(s.next(0.0, 1.0, false).0, 1.0);
    }
    #[test]
    fn what_was_chosen_counts() {
        let s = Share::default();
        assert_eq!(s.next(0.5, 0.3, false), (0.5, true));
        assert_eq!(s.next(1.0, 1.0, true), (COVERED, true));
        assert_eq!(s.next(0.0, 0.7, false), (0.7, false));
    }
}
