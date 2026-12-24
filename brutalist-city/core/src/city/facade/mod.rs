//! Facades: ways to fill a wall with bays and floors.

mod plain;
mod relief;
mod shops;

use super::style::Style;
use crate::builder::{Builder, Face, M, SKIN, Skin, Wall, flag};
use crate::math::{Rng, Vec3, round};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facade {
    /// Nobody gets to see this side, so it is left out.
    Hidden,
    /// Bare concrete.
    Blind,
    /// A window in every bay.
    Punched,
    /// Small windows gathered into runs on an otherwise blind wall.
    Cluster,
    /// Bands of glass between bands of concrete.
    Ribbon,
    /// Tall slits.
    Slots,
    /// Glass set back behind fins as high as the wall.
    Fins,
    /// Deep precast sun-breakers with splayed reveals.
    Coffer,
    /// Recessed balconies.
    Loggia,
    /// Cast ribs on a dark ground, without windows.
    Ribs,
    Shops,
}

impl Facade {
    pub fn fill(self, b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
        match self {
            Facade::Hidden => {}
            Facade::Blind => b.blind(wall, [0., wall.len, 0., wall.h], 0., style.mat, rng.unit(), SKIN),
            Facade::Punched => plain::punched(b, rng, wall, style),
            Facade::Cluster => plain::cluster(b, rng, wall, style),
            Facade::Ribbon => plain::ribbon(b, rng, wall, style),
            Facade::Slots => plain::slots(b, rng, wall, style),
            Facade::Fins => relief::fins(b, rng, wall, style),
            Facade::Coffer => relief::coffer(b, rng, wall, style),
            Facade::Loggia => relief::loggia(b, rng, wall, style),
            Facade::Ribs => relief::ribs(b, rng, wall, style),
            Facade::Shops => shops::shops(b, rng, wall, style),
        }
    }
}

/// Divides a length into whole parts of about the given size, `least` or more: how many they are and how long each is.
pub fn parts(length: f64, about: f64, least: i32) -> (i32, f64) {
    let n = (round(length / about) as i32).max(least);
    (n, length / f64::from(n))
}

/// The bays and floors that a wall is divided into.
struct Grid {
    bays: i32,
    floors: i32,
    /// The size of one field.
    w: f64,
    h: f64,
}

impl Grid {
    fn new(wall: &Wall, bay: f64, story: f64) -> Self {
        let (bays, w) = parts(wall.len, bay, 1);
        let (floors, h) = parts(wall.h, story, 1);
        Self { bays, floors, w, h }
    }

    /// The lower left corner of every field, floor by floor from the ground up.
    fn fields(&self) -> impl Iterator<Item = [f64; 2]> {
        let Self { bays, floors, w, h } = *self;
        (0..floors).flat_map(move |j| (0..bays).map(move |i| [f64::from(i) * w, f64::from(j) * h]))
    }
}

/// A pattern of formwork panels of this size.
pub fn panels(w: f64, h: f64) -> Skin {
    Skin { panel: Some([w, h]), ..SKIN }
}

/// Wall below a window and above one. To the left and right the wall goes on.
const BELOW_WINDOW: Skin = Skin { flags: Some(flag::SILL | flag::SOLID_SIDES), ..SKIN };
const ABOVE_WINDOW: Skin = Skin { flags: Some(flag::SOLID_SIDES), ..SKIN };

/// Which way somebody faces who looks out from a wall.
pub fn facing(wall: &Wall) -> f64 {
    wall.out.x.atan2(wall.out.y)
}

/// The corners of an upright face, `d` meters in front of a wall.
pub fn upright(wall: &Wall, [u0, u1, v0, v1]: [f64; 4], d: f64) -> [Vec3; 4] {
    [wall.at(u0, v0, d), wall.at(u1, v0, d), wall.at(u1, v1, d), wall.at(u0, v1, d)]
}

/// The corners of a level face across a wall, seen from above.
fn topside(wall: &Wall, [u0, u1]: [f64; 2], v: f64, [back, front]: [f64; 2]) -> [Vec3; 4] {
    [wall.at(u0, v, front), wall.at(u1, v, front), wall.at(u1, v, back), wall.at(u0, v, back)]
}

/// The same seen from below.
fn underside(wall: &Wall, [u0, u1]: [f64; 2], v: f64, [back, front]: [f64; 2]) -> [Vec3; 4] {
    [wall.at(u0, v, back), wall.at(u1, v, back), wall.at(u1, v, front), wall.at(u0, v, front)]
}

/// How open to the light an underside is, at the back and at the front.
const UNDER: [f64; 4] = [0.6, 0.6, 0.9, 0.9];

/// A bar that stands out from a wall, from `back` to `front` meters in front of it. `ends` says whether one gets to see
/// its upper and lower end.
///
/// If it reaches into the wall and has ends, those and its sides lie a little inside the edges of its front: a side wall, a
/// roof or a ceiling may be level with those edges.
pub fn pier(
    b: &mut Builder,
    wall: &Wall,
    [u0, u1, v0, v1]: [f64; 4],
    [back, front]: [f64; 2],
    mat: M,
    seed: f64,
    ends: bool,
) {
    let (w, h, depth) = (u1 - u0, v1 - v0, front - back);
    // a low one, such as a parapet, takes the rain on its own edge
    let low = ends && h < 4.;
    let [e0, e1] = if low { [(-h / 7.).exp(), 1.] } else { [wall.exposure(v0), wall.exposure(v1)] };
    let side = |seed| Face::sized(depth, h, mat, seed).e([e0, e0, e1, e1]);
    let inset = if ends && back < 0. { 0.02 } else { 0. };
    let (left, right) = (u0 + inset, u1 - inset);
    b.on(wall, if low { flag::SILL } else { 0 });
    b.quad(upright(wall, [u0, u1, v0, v1], front), Face::sized(w, h, mat, seed).e([e0, e0, e1, e1]));
    b.quad(
        [wall.at(left, v0, back), wall.at(left, v0, front), wall.at(left, v1, front), wall.at(left, v1, back)],
        side(seed + 0.2).a([0.5, 1., 1., 0.5]),
    );
    b.quad(
        [wall.at(right, v0, front), wall.at(right, v0, back), wall.at(right, v1, back), wall.at(right, v1, front)],
        side(seed + 0.4).a([1., 0.5, 0.5, 1.]),
    );
    if ends {
        let end = Face::sized(w, depth, mat, seed);
        b.quad(topside(wall, [u0, u1], v1 - inset, [back, front]), end.e([1., 0., 0., 1.]));
        b.quad(underside(wall, [u0, u1], v0 + inset, [back, front]), end.a(UNDER));
    }
    b.off();
}
