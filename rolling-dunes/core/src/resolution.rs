//! How many pixels are drawn. How much there is time for, or what somebody chose, comes from outside: the wallpaper app or the page.

use crate::scene::Scene;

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
    /// Pixels of what one sees.
    window: [u32; 2],
    /// The share of them that the land has at most, unless somebody chose one.
    most: f32,
    gsr2: bool,
    /// The share of that to draw. True: of all the pixels of the window instead, as somebody chose it.
    scale: (f32, bool),
}

impl Resolution {
    /// `most`: the share of the window's pixels, along an edge, that is sharp enough. Begins with all of them.
    pub fn new(most: f32, gsr2: bool) -> Self {
        Self { window: [16, 16], most: most.clamp(0.05, 1.), gsr2, scale: (1., false) }
    }

    /// Other limits from now on, or another window.
    pub fn limit(&mut self, window: [u32; 2], most: f32) {
        (self.window, self.most) = (window.map(|n| n.max(1)), most.clamp(0.05, 1.));
    }

    /// Whether GSR 2 makes the picture larger. Returns whether that is new.
    pub fn upscale(&mut self, on: bool) -> bool {
        std::mem::replace(&mut self.gsr2, on) != on
    }

    /// Draws at this share of the pixels it may have or, if it is `native`, of those of the window. Returns whether that is new.
    pub fn scale(&mut self, share: f32, native: bool) -> bool {
        let new = (if share.is_finite() { share.clamp(0.2, 1.) } else { 1. }, native);
        std::mem::replace(&mut self.scale, new) != new
    }

    fn shares(&self, scale: f32) -> Shares {
        let all = if self.scale.1 { scale } else { self.most * scale };
        if !self.gsr2 {
            return Shares { land: all, picture: all };
        }
        let land = if self.scale.1 { all } else { all * SMALL };
        let picture = (land * LARGE).min(1.);
        Shares { land: land.min(picture / LEAST), picture }
    }

    /// What is drawn now.
    pub fn now(&self) -> Shares {
        self.shares(self.scale.0)
    }

    /// The size of the picture, in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.sized(self.now())
    }

    /// The same if there is all the time in the world.
    pub fn largest(&self) -> [u32; 2] {
        self.sized(self.shares(if self.scale.1 { self.scale.0 } else { 1. }))
    }

    fn sized(&self, s: Shares) -> [u32; 2] {
        self.window.map(|n| (n as f32 * s.picture).round().max(1.) as u32)
    }

    /// Has it drawn like that.
    pub fn fit(&self, scene: &mut Scene) {
        let s = self.now();
        scene.fit(self.size(), if self.gsr2 { s.picture / s.land } else { 1. });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smaller_share_gets_fewer_pixels_of_a_picture_as_large_as_before() {
        for gsr2 in [false, true] {
            let mut it = Resolution::new(1., gsr2);
            it.limit([1080, 2400], 0.8);
            let (all, large) = (it.now(), it.largest());
            assert_eq!(large, if gsr2 { [1080, 2400] } else { [864, 1920] });
            assert_eq!(it.size(), large);
            assert!(!it.scale(1., false) && it.scale(0.5, false) && !it.scale(0.5, false));
            assert!((it.now().land - all.land * 0.5).abs() < 1e-6 && it.size()[0] < large[0]);
            assert_eq!(it.largest(), large);
            // another window gets the same share
            it.limit([540, 1200], 0.8);
            assert!((it.now().land - all.land * 0.5).abs() < 1e-6);
        }
    }

    #[test]
    fn what_somebody_chooses_is_a_share_of_the_window() {
        for gsr2 in [false, true] {
            let mut it = Resolution::new(0.6, gsr2);
            it.limit([1000, 2000], 0.6);
            assert!(it.scale(0.5, true));
            assert_eq!(it.now(), Shares { land: 0.5, picture: if gsr2 { 1. } else { 0.5 } });
            assert!(it.scale(1., true));
            assert_eq!((it.size(), it.largest()), ([1000, 2000], [1000, 2000]));
            assert_eq!(it.now().land < 1., gsr2);
            assert!(it.scale(f32::NAN, false));
            assert!(it.now().land <= 0.6 && it.largest()[0] <= 1000);
        }
    }
}
