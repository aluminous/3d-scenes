//! The hills.

use super::*;

pub struct Hills {
    facts: Facts,
}
impl Hills {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let _ = (rng, tuned);
        Self { facts: Facts::default() }
    }
}
impl Place for Hills {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn dens(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
}

/// Tunnels wherever the ground rises above the expressway or the railway: portals, and notes in `city.bores`.
/// Returns the points of the line at which they begin and end.
pub fn tunnels(city: &mut City, cx: &Ctx, way: Way, w: f64, h: f64) -> Vec<usize> {
    let _ = (city, cx, way, w, h);
    unported!("tunnels", Vec::new())
}
/// How a row of houses looks.
#[derive(Clone, Copy, Debug)]
pub struct Rows {
    /// from … to: width, depth and height of a house
    pub w: P2,
    pub d: P2,
    pub h: P2,
    /// with windows in the roof and the like
    pub fine: bool,
    /// with stepped and curved gables
    pub dutch: bool,
    /// no flat roofs
    pub pitch: bool,
    /// chance of a gap between two houses
    pub gap: f64,
    pub pal: Option<&'static [Rgb]>,
    pub roofs: Option<&'static [Rgb]>,
}
impl Default for Rows {
    fn default() -> Self {
        Self {
            w: [6.0, 8.6],
            d: [10.0, 12.5],
            h: [9.0, 13.5],
            fine: true,
            dutch: false,
            pitch: false,
            gap: 0.0,
            pal: None,
            roofs: None,
        }
    }
}
/// Rows of narrow houses along the edges of a block; `concave` tells that its outline is. Returns their number.
pub fn row_houses(city: &mut City, cx: &Ctx, p: &[P2], concave: bool, gf: Slope, o: Rows) -> usize {
    let _ = (city, cx, p, concave, gf, o);
    unported!("rowHouses", 0)
}
/// A cable car over `stops`: x, z, height above the ground.
pub fn cableway(city: &mut City, cx: &Ctx, stops: &[P3], cabins: usize) {
    let _ = (city, cx, stops, cabins);
    unported!("cableway")
}
