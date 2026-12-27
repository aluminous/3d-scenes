//! Which of the screen's pictures to draw a frame for.

/// Gaps between the screen's pictures that are remembered.
const GAPS: usize = 32;

/// Told of each picture that the screen is about to show, it picks those that make up the wanted frame rate.
#[derive(Clone, Debug)]
pub struct Beat {
    /// Frames per second that are wanted; 0 for as many as the screen shows.
    pub rate: f32,
    gaps: [f32; GAPS],
    count: usize,
    /// The highest rate seen of this screen. A lower one may only mean that drawing takes too long.
    screen: f32,
    seen: Option<f64>,
    drawn: Option<f64>,
}

impl Beat {
    pub fn new(rate: f32) -> Self {
        Self { rate, gaps: [0.0; GAPS], count: 0, screen: 60.0, seen: None, drawn: None }
    }

    /// The pictures stopped for a while, as in a hidden tab.
    pub fn rest(&mut self) {
        (self.seen, self.drawn) = (None, None);
    }

    /// The screen shows a picture at `now`, in milliseconds. If a frame is due, returns the time since the last one.
    pub fn due(&mut self, now: f64) -> Option<f32> {
        if let Some(before) = self.seen.replace(now) {
            let gap = (now - before) as f32;
            if gap > 1.0 && gap < 100.0 {
                self.gaps[self.count % GAPS] = gap;
                self.count += 1;
                if self.count.is_multiple_of(GAPS) {
                    let mut sorted = self.gaps;
                    sorted.sort_by(f32::total_cmp);
                    // the middle one, as single gaps are off by a millisecond or more in some browsers
                    self.screen = self.screen.max(1000.0 / sorted[GAPS / 2]).min(360.0);
                }
            }
        }
        let Some(drawn) = self.drawn else {
            self.drawn = Some(now);
            return Some(1000.0 / self.goal());
        };
        let ms = (now - drawn) as f32;
        // every so many pictures of the screen, and rather a few frames too many than too few
        let each = if self.rate > 0.0 { (self.screen / self.rate + 0.3).floor().max(1.0) } else { 1.0 };
        if ms < (each - 0.5) * 1000.0 / self.screen {
            return None;
        }
        self.drawn = Some(now);
        Some(ms)
    }

    /// The frame rate to aim for.
    pub fn goal(&self) -> f32 {
        if self.rate > 0.0 { self.rate } else { self.screen }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frames per second drawn on a screen with `hz` pictures per second.
    fn drawn(rate: f32, hz: f64) -> f64 {
        let mut beat = Beat::new(rate);
        let shake = [0.0, 0.4, -0.3, 0.2];
        let mut frames = 0;
        for i in 0..(hz * 10.0) as usize {
            let due = beat.due(i as f64 * 1000.0 / hz + shake[i % 4]).is_some();
            frames += (due && i as f64 >= hz * 5.0) as usize;
        }
        frames as f64 / 5.0
    }

    #[test]
    fn draws_as_often_as_asked() {
        for (rate, hz, fps) in [
            (60.0, 60.0, 60.0),
            (60.0, 120.0, 60.0),
            (60.0, 144.0, 72.0),
            (60.0, 90.0, 90.0),
            (60.0, 50.0, 50.0),
            (30.0, 60.0, 30.0),
            (30.0, 120.0, 30.0),
            (0.0, 120.0, 120.0),
            (0.0, 60.0, 60.0),
        ] {
            let is = drawn(rate, hz);
            assert!((is - fps).abs() < 1.0, "{is} instead of {fps}, asked for {rate} at {hz} Hz");
        }
    }

    #[test]
    fn a_heavy_scene_does_not_pass_for_a_slow_screen() {
        let mut beat = Beat::new(0.0);
        let mut now = 0.0;
        for gap in [vec![8.33; 100], vec![33.3; 200]].concat() {
            now += gap;
            beat.due(now);
        }
        assert!((beat.goal() - 120.0).abs() < 1.0);
    }

    #[test]
    fn a_pause_is_no_long_frame() {
        let mut beat = Beat::new(60.0);
        beat.due(0.0);
        beat.rest();
        assert!(beat.due(90_000.0).unwrap() < 17.0);
    }
}
