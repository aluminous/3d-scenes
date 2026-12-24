//! The way that somebody walks along: a footway beside the road or the water, or the path through a garden.

use super::crowd::Walker;
use crate::path::{garden_path, walk_band};

/// What there is of it at one place.
#[derive(Clone, Copy, Debug)]
pub(super) struct Footway {
    /// The middle of it, and where they would walk if nobody were in the way: meters from the middle of the street.
    pub middle: f64,
    pub favorite: f64,
    /// How far from its middle they may go, outwards: `inner` is below zero.
    pub inner: f64,
    pub outer: f64,
    /// Whether two cannot walk side by side.
    pub is_narrow: bool,
}

impl Footway {
    /// How far one may go if somebody else walks `beside` meters further out, so that both of them stay on it.
    pub fn room(&self, beside: f64) -> [f64; 2] {
        let inner = self.inner - beside.min(0.);
        [inner, inner.max(self.outer - beside.max(0.))]
    }
}

impl Walker {
    pub fn footway(&self, z: f64) -> Footway {
        if self.garden {
            let middle = garden_path(z);
            let favorite = middle + self.side * (0.35 + 0.8 * self.lane);
            return Footway { middle, favorite, inner: -1.3, outer: 1.3, is_narrow: false };
        }
        let band = walk_band(z, self.side);
        let width = band.far - band.near;
        // those who go one way keep to the inner half, the others to the outer one
        let half = if self.way * self.side > 0. { 0.52 } else { 0. };
        let across = half + 0.48 * self.lane;
        let sway = 0.10 * (z * 0.21 + self.seed * 50.).sin();
        Footway {
            middle: self.side * (band.near + band.far) / 2.,
            favorite: self.side * (band.near + width * across) + sway,
            inner: 0.12 - width / 2.,
            outer: width / 2. + 0.1,
            is_narrow: width < 1.,
        }
    }

    /// 1 if a larger distance from the middle of the street means further out for them, else -1.
    pub fn outward(&self) -> f64 {
        if self.garden { 1. } else { self.side }
    }

    /// How far they are from the middle of their way, outwards. Those who meet are compared by this, because a bend or
    /// a change of width moves them all alike.
    pub fn off_middle(&self) -> f64 {
        self.outward() * (self.off - self.footway(self.z).middle)
    }

    /// How much further out whoever is with them walks. `file`: how much the two go one behind the other, 0 to 1.
    pub fn beside(&self, file: f64) -> f64 {
        self.mate.map_or(0., |mate| self.outward() * self.way * mate.beside * (1. - 0.8 * file))
    }
}
