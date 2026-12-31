//! What a surface is made of.

use crate::math::*;
use crate::random::Rng;

pub type Rgb = [f64; 3];

/// Numbers with names. `ALL` tells them to the shaders, which know them as LAYER_GLASS and so on: see core/src/code.rs.
macro_rules! numbers {
    ($(#[$about:meta])* mod $list:ident { $($(#[$what:meta])* $name:ident = $number:literal,)+ }) => {
        $(#[$about])*
        pub mod $list {
            $($(#[$what])* pub const $name: u8 = $number;)+
            pub const ALL: &[(&str, u8)] = &[$((stringify!($name), $number)),+];
        }
    };
}

numbers! {
    /// Layers of the texture maps.
    mod layer {
        GLASS = 0,
        GLASSDARK = 1,
        RIBBON = 2,
        PIERS = 3,
        BRICK = 4,
        GRID = 5,
        MASONRY = 6,
        BALCONY = 7,
        PANEL = 8,
        ARCH = 9,
        STUCCO = 10,
        LOUVER = 11,
        SHOP = 12,
        GRAVEL = 13,
        TILES = 14,
        SEAM = 15,
        STONE = 16,
        PAVERS = 17,
        ASPHALT = 18,
        GRASS = 19,
    }
}
numbers! {
    /// Kinds of surface with a pattern or a behaviour of their own.
    mod kind {
        NONE = 0,
        STREET = 1,
        AVENUE = 2,
        HIGHWAY = 3,
        RAIL = 4,
        CROSS = 5,
        PATH = 6,
        PITCH = 7,
        HELIPAD = 8,
        GROUND = 9,
        SOLAR = 10,
        METAL = 11,
        LEAF = 12,
        GLASSPANE = 13,
        LAND = 14,
        CARD = 15,
    }
}
numbers! {
    /// BLUE stays blue in the paper look; WARM, RED, COLOUR and HEAD glow at night.
    mod flag {
        NONE = 0,
        BLUE = 1,
        WARM = 2,
        RED = 3,
        COLOUR = 4,
        HEAD = 5,

        // Lamps that shine as the last number of `Thing::b` says.
        /// brake lights: 1
        TAIL = 6,
        /// indicators: 2 and 4
        LEFT = 7,
        RIGHT = 8,
        /// the sign on a taxi, which other cars do not have: 8
        TAXI = 9,
        /// signals for the traffic: 1, 2 and 4
        SIGNAL_RED = 10,
        SIGNAL_AMBER = 11,
        SIGNAL_GREEN = 12,
        /// signals for people: 8 to walk, 16 to hurry
        SIGNAL_WAIT = 13,
        SIGNAL_WALK = 14,

        /// cloth that is light blue in the paper look
        CLOTH = 21,
    }
}
/// In the place of a layer: only a colour.
pub const UNTEXTURED: u8 = 255;
/// Width of a bay and height of a floor, in metres, of the facade layers.
pub const BAY: [f64; 13] = [4.0, 3.6, 4.2, 4.4, 4.2, 5.0, 4.6, 5.2, 4.0, 5.0, 4.2, 4.0, 6.0];
pub const FLOOR: [f64; 13] = [4.6, 4.4, 4.4, 4.6, 4.2, 4.8, 4.4, 3.9, 3.9, 5.2, 4.2, 4.0, 5.6];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat {
    /// texture layer, or `UNTEXTURED`
    pub layer: u8,
    pub seed: f64,
    pub kind: u8,
    pub flag: u8,
    pub tint: Rgb,
    /// how light it is in the paper look
    pub tone: f64,
    /// round walls: bays run on from wall to wall, this many times as dense; 0 for others
    pub round: f64,
    /// lathes: texture units for one step round
    pub ur: f64,
    /// lofts: the floor to begin with
    pub v0: f64,
}

/// A textured material.
pub const fn mat(layer: u8, tint: Rgb) -> Mat {
    Mat { layer, seed: 0.0, kind: 0, flag: 0, tint, tone: 240.0, round: 0.0, ur: 1.0, v0: 0.0 }
}
/// A plain colour without a texture.
pub const fn plain(tint: Rgb) -> Mat {
    mat(UNTEXTURED, tint)
}
/// Bare or painted metal.
pub const fn metal(tint: Rgb, tone: f64) -> Mat {
    plain(tint).kind(kind::METAL).tone(tone)
}

/// Light concrete, for piers, posts and platforms.
pub const fn concrete() -> Mat {
    mat(layer::STONE, pal::CONCRETE[2]).tone(248.0)
}
pub const fn white_steel() -> Mat {
    metal([214.0, 218.0, 220.0], 252.0)
}
/// A pane of glass with warm light behind it at night.
pub const fn window_glass(tint: Rgb, tone: f64) -> Mat {
    plain(tint).kind(kind::GLASSPANE).flag(flag::WARM).tone(tone).seed(1.0)
}

/// Shifts a colour at random by up to `a`, 14 as a rule.
pub fn jitter(rng: &mut Rng, c: Rgb, a: f64) -> Rgb {
    let k = rng.range(-a, a);
    c.map(|v| clamp(round(v + k + rng.range(-4.0, 4.0)), 8.0, 250.0))
}

impl Mat {
    pub const fn layer(self, layer: u8) -> Self {
        Self { layer, ..self }
    }
    pub const fn seed(self, seed: f64) -> Self {
        Self { seed, ..self }
    }
    pub const fn kind(self, kind: u8) -> Self {
        Self { kind, ..self }
    }
    pub const fn flag(self, flag: u8) -> Self {
        Self { flag, ..self }
    }
    pub const fn tint(self, tint: Rgb) -> Self {
        Self { tint, ..self }
    }
    pub const fn tone(self, tone: f64) -> Self {
        Self { tone, ..self }
    }
    pub const fn round(self, round: f64) -> Self {
        Self { round, ..self }
    }
    pub const fn ur(self, ur: f64) -> Self {
        Self { ur, ..self }
    }
    pub const fn v0(self, v0: f64) -> Self {
        Self { v0, ..self }
    }
    /// What the graphics card reads: layer, seed, kind and flag, then tint and tone.
    pub fn bytes(&self) -> [[u8; 4]; 2] {
        let [r, g, b] = self.tint.map(to_u8);
        [[self.layer, to_u8(self.seed), self.kind, self.flag], [r, g, b, to_u8(self.tone)]]
    }
}

/// Colours that surfaces share.
pub mod tint {
    use super::Rgb;
    pub const ASPHALT: Rgb = [92.0, 95.0, 100.0];
    pub const WALK: Rgb = [184.0, 180.0, 172.0];
    pub const GRASS: Rgb = [112.0, 128.0, 72.0];
    pub const QUAY: Rgb = [172.0, 164.0, 150.0];
    pub const DECK: Rgb = [186.0, 186.0, 184.0];
    pub const STEEL: Rgb = [206.0, 210.0, 212.0];
}
/// Families of colours that buildings pick from.
pub mod pal {
    use super::Rgb;
    pub const STONE: &[Rgb] = &[
        [214.0, 203.0, 184.0],
        [200.0, 188.0, 168.0],
        [222.0, 214.0, 200.0],
        [190.0, 180.0, 165.0],
        [208.0, 196.0, 172.0],
    ];
    pub const CONCRETE: &[Rgb] =
        &[[196.0, 194.0, 188.0], [178.0, 178.0, 176.0], [212.0, 210.0, 204.0], [165.0, 166.0, 168.0]];
    pub const BRICK: &[Rgb] =
        &[[158.0, 88.0, 66.0], [142.0, 74.0, 58.0], [172.0, 104.0, 76.0], [126.0, 72.0, 60.0], [186.0, 128.0, 98.0]];
    pub const STUCCO: &[Rgb] = &[
        [232.0, 214.0, 178.0],
        [226.0, 190.0, 150.0],
        [214.0, 168.0, 134.0],
        [238.0, 226.0, 204.0],
        [204.0, 188.0, 170.0],
        [220.0, 178.0, 158.0],
        [198.0, 206.0, 200.0],
    ];
    pub const GLASS: &[Rgb] = &[
        [150.0, 186.0, 206.0],
        [130.0, 170.0, 186.0],
        [168.0, 188.0, 196.0],
        [120.0, 156.0, 190.0],
        [146.0, 188.0, 180.0],
    ];
    pub const BRONZE: &[Rgb] =
        &[[176.0, 146.0, 112.0], [96.0, 104.0, 116.0], [120.0, 116.0, 112.0], [80.0, 96.0, 110.0]];
    pub const WHITE: &[Rgb] = &[[236.0, 235.0, 230.0], [226.0, 226.0, 224.0], [240.0, 236.0, 226.0]];
    pub const ROOF: &[Rgb] = &[
        [168.0, 166.0, 160.0],
        [146.0, 146.0, 144.0],
        [186.0, 182.0, 172.0],
        [120.0, 122.0, 124.0],
        [198.0, 196.0, 190.0],
        [156.0, 140.0, 126.0],
    ];
    pub const TILES: &[Rgb] =
        &[[176.0, 92.0, 62.0], [160.0, 80.0, 56.0], [188.0, 108.0, 74.0], [142.0, 78.0, 60.0], [120.0, 92.0, 80.0]];
    pub const COPPER: &[Rgb] =
        &[[104.0, 138.0, 126.0], [118.0, 146.0, 132.0], [96.0, 104.0, 110.0], [78.0, 82.0, 88.0], [88.0, 92.0, 96.0]];
}
