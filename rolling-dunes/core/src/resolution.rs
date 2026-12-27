//! How many pixels are drawn: as many as the graphics card manages in time, or the share of the window that somebody chose.

use crate::scene::Scene;
use controls::{Change, Pace};

/// Where GSR 2 makes the picture larger, the land is drawn with so many times the pixels each way that it has without...
const SMALL: f32 = 0.8;
/// ...and comes out so many times larger, or as sharp as the window.
const LARGE: f32 = 2.;
/// It is never quite as large as the picture: GSR 2 takes over all that several samples a pixel do without it.
const LEAST: f32 = 1.05;

/// How large something is against the window, along an edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shares {
    pub land: f32,
    pub picture: f32,
}

#[derive(Clone, Debug)]
pub struct Resolution {
    pace: Pace,
    /// Pixels of what one sees.
    window: [u32; 2],
    /// The share of them that the land has at most, unless somebody chose one.
    most: f32,
    gsr2: bool,
}

impl Resolution {
    /// `most`: the share of the window's pixels, along an edge, that is sharp enough. Begins with all of them.
    pub fn new(most: f32, gsr2: bool) -> Self {
        // there is only one kind of picture: the pace is asked for nothing but the number of pixels
        let mut pace = Pace::new(2, Some(2));
        pace.open(0.);
        Self { pace, window: [16, 16], most: most.clamp(0.05, 1.), gsr2 }
    }

    /// Other limits from now on, or another window.
    pub fn limit(&mut self, window: [u32; 2], most: f32) {
        (self.window, self.most) = (window.map(|n| n.max(1)), most.clamp(0.05, 1.));
        self.rest();
    }

    /// Whether GSR 2 makes the picture larger. Returns whether that is new.
    pub fn upscale(&mut self, on: bool) -> bool {
        self.rest();
        std::mem::replace(&mut self.gsr2, on) != on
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

    /// Draws the land at this share of the window whatever happens, or, with 0, at what there is time for. Returns whether that
    /// is new.
    pub fn choose(&mut self, share: f32) -> bool {
        self.pace.fix((share > 0.).then_some(share))
    }

    /// Takes in the milliseconds since the last frame. Returns whether there are more or fewer pixels from now on.
    pub fn feel(&mut self, ms: f32) -> bool {
        ms.is_finite() && self.pace.judge(ms, None) != Change::None
    }

    /// The next frames say nothing about how fast it is.
    pub fn rest(&mut self) {
        self.pace.rest(45);
    }

    fn shares(&self, scale: f32) -> Shares {
        let all = if self.pace.fixed().is_some() { scale } else { self.most * scale };
        if !self.gsr2 {
            return Shares { land: all, picture: all };
        }
        let land = if self.pace.fixed().is_some() { all } else { all * SMALL };
        let picture = (land * LARGE).min(1.);
        Shares { land: land.min(picture / LEAST), picture }
    }

    /// What is drawn now.
    pub fn now(&self) -> Shares {
        self.shares(self.pace.scale())
    }

    /// The size of the picture, in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.sized(self.now())
    }

    /// The same if there is all the time in the world.
    pub fn largest(&self) -> [u32; 2] {
        self.sized(self.shares(self.pace.fixed().unwrap_or(1.)))
    }

    fn sized(&self, s: Shares) -> [u32; 2] {
        self.window.map(|n| (n as f32 * s.picture).round().max(1.) as u32)
    }

    /// Has it drawn like that.
    pub fn fit(&self, scene: &mut Scene) {
        let s = self.now();
        scene.set_upscale(if self.gsr2 { s.picture / s.land } else { 1. });
        scene.resize(self.size());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows it for some seconds on a phone that needs so many milliseconds for a frame with all pixels.
    fn show(it: &mut Resolution, seconds: f32, whole: f32) -> usize {
        let (mut t, mut changes) = (0., 0);
        while t < seconds * 1000. {
            let part = (it.now().land / it.most).powi(2);
            // a quarter of the work does not depend on how many pixels there are
            let ms = (whole * (0.25 + 0.75 * part)).max(1000. / 60.);
            changes += usize::from(it.feel(ms));
            t += ms;
        }
        changes
    }

    #[test]
    fn a_slow_phone_gets_fewer_pixels_and_a_fast_one_all_of_them() {
        for first in [0., 20.] {
            let mut it = Resolution::new(0.8, false);
            it.limit([1080, 2400], 0.8);
            assert_eq!(it.size(), [864, 1920]);
            it.begin(first);
            assert_eq!(it.size() == it.largest(), first == 0.);
            assert_eq!(it.largest(), [864, 1920]);
            show(&mut it, 60., 5.);
            assert_eq!(it.size(), it.largest());
            show(&mut it, 20., 40.);
            assert!(it.size()[0] < 700, "{:?}", it.size());
            let tries = show(&mut it, 600., 40.);
            assert!(tries < 30, "{tries} changes in ten minutes");
        }
    }

    #[test]
    fn what_somebody_chooses_is_a_share_of_the_window() {
        for gsr2 in [false, true] {
            let mut it = Resolution::new(0.6, gsr2);
            it.limit([1000, 2000], 0.6);
            assert!(it.choose(0.5) && !it.choose(0.5));
            assert_eq!(show(&mut it, 60., 500.), 0);
            assert_eq!(it.now(), Shares { land: 0.5, picture: if gsr2 { 1. } else { 0.5 } });
            assert!(it.choose(1.));
            assert_eq!(it.size(), [1000, 2000]);
            assert_eq!(it.now().land < 1., gsr2);
            assert!(it.choose(0.) && !it.choose(f32::NAN));
            assert!(it.now().land <= 0.6 && it.largest()[0] <= 1000);
        }
    }
}
