//! Measures how fast the machine is, and decides how much it should draw.
use grow::noise::lerp;

/// Keeps the picture moving smoothly: draws fewer pixels when frames take too long, and asks for a lower tier when that
/// is not enough.
pub struct Pace {
    /// Share of the tier's pixels in use for the scene.
    pub scale: f64,
    /// Typical time between two frames, in milliseconds, and what it should be.
    pub frame_ms: f64,
    pub wanted_ms: f64,
    /// Frames seen so far (the first ones say little), seconds since the last change, and how often the resolution may
    /// still go up again.
    frames: u32,
    since: f64,
    raises: u32,
}

impl Default for Pace {
    fn default() -> Self {
        Pace { scale: 1.0, frame_ms: 16.0, wanted_ms: 1000.0 / 60.0, frames: 0, since: f64::INFINITY, raises: 2 }
    }
}

impl Pace {
    /// Takes note of the seconds since the last frame. If it may change things (`auto`), it does so now and then, and
    /// returns true when the machine needs a lower tier.
    pub fn tick(&mut self, seconds: f64, auto: bool) -> bool {
        // One long gap is a page that was hidden or a forest that grew. Only many in a row are a slow machine
        let ms = (seconds * 1000.0).max(1.0).min(self.frame_ms * 4.0);
        self.frame_ms = lerp(self.frame_ms, ms, 0.06);
        self.frames = self.frames.saturating_add(1);
        self.since += seconds.min(0.1);
        if !auto || self.frames <= 50 {
            return false;
        }
        if self.frame_ms > self.wanted_ms * 1.5 && self.since > 2.5 {
            self.since = 0.0;
            if self.scale <= 0.62 {
                return true;
            }
            self.scale *= 0.86;
            // it has gone up already, and that was too much: leave it at that, or it might go back and forth for ever
            if self.raises < 2 {
                self.raises = 0;
            }
        } else if self.frame_ms < self.wanted_ms * 1.1 && self.since > 8.0 && self.scale < 1.0 && self.raises > 0 {
            self.since = 0.0;
            self.raises -= 1;
            self.scale = (self.scale * 1.12).min(1.0);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pace_gives_up_pixels_before_detail() {
        let mut pace = Pace::default();
        let frames = (1..).find(|_| pace.tick(0.04, true)).unwrap();
        assert!(pace.scale < 0.62);
        assert!((100..500).contains(&frames), "{frames} frames");
    }

    #[test]
    fn pace_forgives_a_page_that_was_hidden() {
        let mut pace = Pace::default();
        for i in 0..5000 {
            assert!(!pace.tick(if i % 500 == 499 { 60.0 } else { 0.0167 }, true));
        }
        assert_eq!(pace.scale, 1.0);
    }

    #[test]
    fn pace_forgives_a_hitch() {
        let mut pace = Pace::default();
        for i in 0..600 {
            assert!(!pace.tick(if i % 100 == 60 { 0.12 } else { 0.016 }, true));
        }
        assert_eq!(pace.scale, 1.0);
        for i in 0..6000 {
            assert!(!pace.tick([10.0, 0.2, 0.0167][(i % 1000).min(2)], true)); // slow to get going after a pause
        }
        assert_eq!(pace.scale, 1.0);
    }

    /// Slow for a while, then fast enough again: the pixels come back, but only until that turns out to be too much.
    #[test]
    fn pace_tries_again() {
        let mut pace = Pace::default();
        let mut run = |ms: f64, seconds: f64| {
            for _ in 0..(seconds * 1000.0 / ms) as u32 {
                assert!(!pace.tick(ms / 1000.0, true));
            }
            pace.scale
        };
        let least = run(33.0, 3.0);
        assert!(least < 0.9);
        let more = run(16.7, 12.0);
        assert!(more > least);
        let less = run(33.0, 4.0);
        assert!(less < more);
        assert_eq!(run(16.7, 60.0), less);
    }

    /// Thirty pictures a second, if somebody chose that, are no slow machine.
    #[test]
    fn pace_knows_what_is_wanted() {
        let mut pace = Pace { wanted_ms: 1000.0 / 30.0, ..Pace::default() };
        assert!((0..3000).all(|_| !pace.tick(1.0 / 30.0, true)));
        assert_eq!(pace.scale, 1.0);
    }
}
