//! How many pixels are drawn: as many as the graphics card manages in time, or the share that somebody has chosen.

use crate::render::Renderer;
use controls::{Change, Pace};

#[derive(Clone, Debug)]
pub struct Resolution {
    pace: Pace,
    /// Pixels of what one sees.
    window: [u32; 2],
    /// How many of them are drawn at most, and how many the finished picture has at most. Neither counts for a chosen share.
    drawn: f64,
    kept: f64,
}

impl Resolution {
    pub fn new(drawn: f64, kept: f64) -> Self {
        // which quality it is has been decided: the pace is only asked for the number of pixels
        let mut pace = Pace::new(2, Some(2));
        pace.open(0.);
        Self { pace, window: [16, 16], drawn, kept }
    }

    /// Other limits from now on.
    pub fn limit(&mut self, drawn: f64, kept: f64) {
        (self.drawn, self.kept) = (drawn, kept);
        self.rest();
    }

    pub fn set_window(&mut self, window: [u32; 2]) {
        self.window = window;
    }

    /// The first picture, with all the pixels it may have, took so many milliseconds.
    pub fn begin(&mut self, ms: f32) {
        self.pace.open(ms);
    }

    /// The frames that are wanted in a second.
    pub fn aim(&mut self, rate: f32) {
        if rate.is_finite() && rate > 0. {
            self.pace.aim(rate);
        }
    }

    /// Draws this share of the pixels along an edge whatever happens, or, with 0, as many as there is time for. Returns whether
    /// that is new.
    pub fn choose(&mut self, share: f32) -> bool {
        self.pace.fix((share > 0.).then_some(share))
    }

    /// The share that somebody has chosen, or 0.
    pub fn chosen(&self) -> f32 {
        self.pace.fixed().unwrap_or(0.)
    }

    /// Takes in the milliseconds since the last frame. Returns whether the share is another one from now on.
    pub fn feel(&mut self, ms: f32) -> bool {
        self.pace.judge(ms, None) != Change::None
    }

    /// The next frames say nothing about how fast it is.
    pub fn rest(&mut self) {
        self.pace.rest(45);
    }

    /// How many pixels are drawn for each one of the window, along an edge.
    pub fn share(&self) -> f64 {
        let at_most = if self.pace.fixed().is_some() { 1. } else { self.at_most() };
        at_most * f64::from(self.pace.scale())
    }

    /// The same if there is all the time in the world.
    pub fn at_most(&self) -> f64 {
        let [w, h] = self.window.map(f64::from);
        let usual = (self.drawn / (w * h).max(1.)).sqrt().min(1.);
        self.pace.fixed().map_or(usual, f64::from)
    }

    /// Has it drawn like that.
    pub fn fit(&self, renderer: &mut Renderer) {
        renderer.quality.pixels = if self.pace.fixed().is_some() { f64::INFINITY } else { self.kept };
        renderer.resize(self.window, self.share());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phone() -> Resolution {
        let mut it = Resolution::new(0.65e6, 2.4e6);
        it.set_window([1080, 2400]);
        it.aim(30.);
        it
    }

    /// Shows it for some seconds on a phone that needs so many milliseconds for a frame with all pixels. Returns how often the
    /// number of pixels has changed.
    fn show(it: &mut Resolution, seconds: f64, whole: f64) -> usize {
        let (mut t, mut changes) = (0., 0);
        while t < seconds * 1000. {
            // a quarter of the work does not depend on how many pixels there are
            let ms = (whole * (0.25 + 0.75 * (it.share() / it.at_most()).powi(2))).max(1000. / 30.);
            changes += usize::from(it.feel(ms as f32));
            t += ms;
        }
        changes
    }

    #[test]
    fn a_slow_phone_gets_fewer_pixels() {
        let mut it = phone();
        let all = it.share();
        assert!((all - (0.65e6_f64 / (1080. * 2400.)).sqrt()).abs() < 1e-9);
        assert_eq!(show(&mut it, 600., 30.), 0, "one that is fast enough keeps them all");
        show(&mut it, 20., 60.);
        assert!(it.share() < all);
        let tries = show(&mut it, 1800., 60.);
        assert!(tries <= 40, "{tries} changes in half an hour");
        show(&mut it, 1800., 20.);
        assert_eq!(it.share(), all, "one that has cooled down gets them all again");
    }

    #[test]
    fn a_chosen_share_is_one_of_the_window() {
        let mut it = phone();
        assert!(it.choose(0.77) && !it.choose(0.77));
        assert_eq!(show(&mut it, 60., 500.), 0);
        assert!((it.share() - 0.77).abs() < 1e-6 && it.share() == it.at_most());
        assert!(it.choose(0.));
        assert!(it.share() < 0.51);
        assert!(!it.choose(f32::NAN));
    }

    #[test]
    fn it_begins_with_what_the_first_picture_tells() {
        let mut it = phone();
        it.aim(60.);
        it.begin(40.);
        assert!(it.share() < 0.7 * it.at_most());
        it.begin(1.);
        assert_eq!(it.share(), it.at_most());
    }
}
