//! Landmarks, parks, bridges, viaducts and stations.

use crate::prelude::*;

mod bridges;
mod halls;
mod lines;
mod parks;
mod towers;

pub use bridges::{bridge, bridge_end, Bridge, BridgePlan};
pub use halls::{dome, stadium, wheel};
pub use lines::{expressway, infrastructure, pick_stations, railway, station};
pub use parks::{park, park_ground, plaza, pocket, square};
pub use towers::{basalt, crown, halo, tower, trio, twist};

/// White stone, and grass on a roof.
const WHITE: Mat = mat(layer::STONE, pal::WHITE[0]).tone(252.0);
const GARDEN: Mat = mat(layer::GRASS, tint::GRASS).tone(230.0);

/// The block on which a landmark stands.
pub struct Plot<'a> {
    pub p: &'a [P2],
    pub c: P2,
    /// what was reserved for it
    pub site: Option<&'a Site>,
    /// height of the ground, where the block follows the slope
    pub gf: Option<Slope<'a>>,
}
/// A point of a circle, a radians round its centre, at height y.
fn on_circle(c: P2, a: f64, r: f64, y: f64) -> P3 {
    [c[0] + cos(a) * r, y, c[1] + sin(a) * r]
}
/// Builds a landmark; kinds that nobody knows become a pocket park.
pub fn landmark(city: &mut City, cx: &Ctx, kind: &str, plot: &Plot) {
    step!("landmark");
    let build = match kind {
        "park" => park,
        "square" => square,
        "wheel" => wheel,
        "tower" => tower,
        "stadium" => stadium,
        "dome" => dome,
        "crown" => crown,
        "trio" => trio,
        "twist" => twist,
        "halo" => halo,
        "basalt" => basalt,
        "castle" => crate::places::hills::castle,
        "observatory" => crate::places::hills::observatory,
        "cascade" => crate::places::hills::cascade,
        "terraces" => crate::places::islands::terraces,
        "church" => crate::places::canals::church,
        "market" => crate::places::canals::market,
        "hotel" => crate::places::mountains::hotel,
        "citadel" => crate::places::mountains::citadel,
        "saddle" => crate::places::mountains::saddle,
        _ => pocket,
    };
    build(city, cx, plot);
}
