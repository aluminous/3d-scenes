//! How many pixels are drawn: the share that is asked for, of what suits the quality or of the whole window.

use crate::render::Renderer;

#[derive(Clone, Debug)]
pub struct Resolution {
    /// Pixels of what one sees.
    window: [u32; 2],
    /// How many of them are drawn at most, and how many the finished picture has at most. Neither counts for a native share.
    drawn: f64,
    kept: f64,
    /// The share that is asked for, along an edge, and whether it is one of the window.
    asked: f64,
    native: bool,
}

impl Resolution {
    pub fn new(drawn: f64, kept: f64) -> Self {
        Self { window: [16, 16], drawn, kept, asked: 1., native: false }
    }

    /// Other limits from now on.
    pub fn limit(&mut self, drawn: f64, kept: f64) {
        (self.drawn, self.kept) = (drawn, kept);
    }

    pub fn set_window(&mut self, window: [u32; 2]) {
        self.window = window;
    }

    pub fn window(&self) -> [u32; 2] {
        self.window
    }

    /// Draws this share of the pixels along an edge: of as many as the limits allow, or, if it is `native`, of all there are.
    pub fn scale(&mut self, share: f32, native: bool) {
        (self.asked, self.native) = (f64::from(share), native);
    }

    /// How many pixels are drawn for each one of the window, along an edge.
    pub fn share(&self) -> f64 {
        self.at_most() * self.asked
    }

    /// The same if all of them are asked for.
    pub fn at_most(&self) -> f64 {
        let [w, h] = self.window.map(f64::from);
        if self.native { 1. } else { (self.drawn / (w * h).max(1.)).sqrt().min(1.) }
    }

    /// Has it drawn like that.
    pub fn fit(&self, renderer: &mut Renderer) {
        renderer.quality.pixels = if self.native { f64::INFINITY } else { self.kept };
        renderer.resize(self.window, self.share());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_is_one_of_what_suits_the_quality_or_of_the_window() {
        let mut it = Resolution::new(0.65e6, 2.4e6);
        it.set_window([1080, 2400]);
        let all = (0.65e6_f64 / (1080. * 2400.)).sqrt();
        assert!((it.share() - all).abs() < 1e-9);
        it.scale(0.5, false);
        assert!((it.share() - all / 2.).abs() < 1e-9 && it.at_most() == all);
        it.set_window([540, 1200]);
        assert!((it.share() - 0.5).abs() < 1e-2, "another window keeps the share");
        it.scale(0.5, true);
        assert_eq!(it.share(), 0.5);
        it.scale(1., true);
        assert_eq!(it.share(), 1.);
    }
}
