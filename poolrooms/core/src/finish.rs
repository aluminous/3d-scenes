//! What things are made of: the colours and formats of the tiles, which of them go together in a room, and what glows.

/// The colours of glazes and plaster: how much red, green and blue they send back, and how much they shine.
pub const COLOURS: [[f32; 4]; 20] = [
    [0.74, 0.74, 0.69, 1.0],    // white
    [0.76, 0.71, 0.59, 0.9],    // ivory
    [0.42, 0.68, 0.66, 1.0],    // aqua
    [0.56, 0.72, 0.60, 0.9],    // mint
    [0.03, 0.22, 0.25, 1.2],    // teal
    [0.03, 0.085, 0.30, 1.2],   // cobalt
    [0.70, 0.56, 0.36, 0.7],    // sand
    [0.74, 0.50, 0.46, 0.9],    // rose
    [0.78, 0.52, 0.10, 1.1],    // yellow
    [0.62, 0.13, 0.07, 1.1],    // coral
    [0.016, 0.034, 0.032, 1.4], // night green
    [0.30, 0.34, 0.34, 0.8],    // grey
    [0.76, 0.76, 0.73, 0.05],   // plaster
    [0.72, 0.69, 0.60, 0.05],   // warm plaster
    [0.20, 0.46, 0.60, 1.1],    // sky blue
    [0.05, 0.24, 0.13, 1.2],    // bottle green
    [0.58, 0.60, 0.58, 0.35],   // white that does not slip
    [0.60, 0.55, 0.45, 0.35],   // ivory that does not slip
    [0.36, 0.48, 0.47, 0.35],   // aqua that does not slip
    [0.10, 0.12, 0.12, 0.45],   // dark grey that does not slip
];
pub const WHITE: u8 = 0;
pub const IVORY: u8 = 1;
pub const AQUA: u8 = 2;
pub const MINT: u8 = 3;
pub const TEAL: u8 = 4;
pub const COBALT: u8 = 5;
pub const SAND: u8 = 6;
pub const ROSE: u8 = 7;
pub const YELLOW: u8 = 8;
pub const CORAL: u8 = 9;
pub const NIGHT: u8 = 10;
pub const GREY: u8 = 11;
pub const PLASTER: u8 = 12;
pub const WARM_PLASTER: u8 = 13;
pub const SKY_BLUE: u8 = 14;
pub const BOTTLE: u8 = 15;
pub const WHITE_FLOOR: u8 = 16;
pub const IVORY_FLOOR: u8 = 17;
pub const AQUA_FLOOR: u8 = 18;
pub const DARK_FLOOR: u8 = 19;

/// The formats: how long and how high a tile is, how far every other course is shifted, how wide the joints are. Each of them fills
/// a square of [`crate::tiles::TILE`] a whole number of times, so every format ends at every edge with a joint. The first is
/// plaster, which has none.
pub const LAYOUTS: [[f32; 4]; 6] = [
    [1.0, 1.0, 0.0, 0.0],
    [1.0, 1.0, 0.0, 0.022],
    [0.5, 0.5, 0.0, 0.018],
    [1.0, 0.5, 0.5, 0.018],
    [1.0 / 3.0, 1.0 / 3.0, 0.0, 0.016],
    [1.0 / 6.0, 1.0 / 6.0, 0.0, 0.013],
];
pub const SMOOTH: u8 = 0;
pub const SQUARE: u8 = 1;
pub const SMALL: u8 = 2;
pub const BOND: u8 = 3;
pub const MOSAIC: u8 = 4;
pub const FINE: u8 = 5;

/// A colour in a format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skin {
    pub colour: u8,
    pub layout: u8,
}
pub const fn skin(colour: u8, layout: u8) -> Skin {
    Skin { colour, layout }
}

/// Where a face is, which says what it is covered with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Floor,
    /// The row of tiles along a drop: where a pool begins, and the front of a step.
    Edge,
    Wall,
    Ceiling,
    PoolFloor,
    PoolEdge,
    PoolWall,
}

/// Which finishes go together in a room.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub skins: [Skin; 7],
    /// The colour of the bands.
    pub accent: u8,
    pub bands: u8,
}
/// Bands of coloured tiles: along the waterline, and one that leads on at the height of a hand.
pub const WATERLINE: u8 = 1;
pub const LEAD: u8 = 2;

/// Colour schemes. Each comes in [`VARIANTS`] of formats, see [`paint`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    White,
    Ivory,
    Aqua,
    Mint,
    Rose,
    Cobalt,
    Bottle,
    Night,
}
pub const THEMES: [Theme; 8] =
    [Theme::White, Theme::Ivory, Theme::Aqua, Theme::Mint, Theme::Rose, Theme::Cobalt, Theme::Bottle, Theme::Night];
pub const VARIANTS: u8 = 4;
/// Added to a paint: the floor of the pool in the colour of the bands, for lines along the ground; and the band that leads on.
pub const LINE: u8 = 32;
pub const LEAD_ON: u8 = 64;

/// The number of a colour scheme in one of its variants.
pub fn paint(theme: Theme, variant: u8) -> u8 {
    theme as u8 * VARIANTS + variant % VARIANTS
}

/// The colour scheme of a paint.
pub fn theme(paint: u8) -> Theme {
    THEMES[(paint % LINE / VARIANTS) as usize]
}

/// All paints: those of [`paint`], and the same with [`LINE`], with [`LEAD_ON`], and with both.
pub const PAINTS: u8 = 2 * LEAD_ON;
pub fn paints() -> Vec<Paint> {
    (0..PAINTS)
        .map(|i| {
            let mut p = scheme(theme(i), i % VARIANTS);
            if i & LINE != 0 {
                p.skins[Role::PoolFloor as usize].colour = p.accent;
            }
            if i & LEAD_ON != 0 {
                p.bands |= LEAD;
            }
            p
        })
        .collect()
}

fn scheme(theme: Theme, variant: u8) -> Paint {
    let (wall, floor, ceiling, pool, accent) = match theme {
        Theme::White => (WHITE, WHITE_FLOOR, PLASTER, WHITE, TEAL),
        Theme::Ivory => (IVORY, IVORY_FLOOR, WARM_PLASTER, WHITE, SAND),
        Theme::Aqua => (AQUA, AQUA_FLOOR, PLASTER, AQUA, TEAL),
        Theme::Mint => (MINT, WHITE_FLOOR, PLASTER, WHITE, BOTTLE),
        Theme::Rose => (ROSE, IVORY_FLOOR, WARM_PLASTER, WHITE, CORAL),
        Theme::Cobalt => (WHITE, WHITE_FLOOR, PLASTER, SKY_BLUE, COBALT),
        Theme::Bottle => (WHITE, WHITE_FLOOR, PLASTER, MINT, BOTTLE),
        Theme::Night => (NIGHT, DARK_FLOOR, NIGHT, NIGHT, GREY),
    };
    // which formats: walls, floors, and what is under water
    let (walls, floors, under) = match variant {
        0 => (SQUARE, SQUARE, SQUARE),
        1 => (BOND, SMALL, SMALL),
        2 => (SMALL, SMALL, MOSAIC),
        _ => (SQUARE, MOSAIC, FINE),
    };
    let edge = if theme == Theme::Night { GREY } else { accent };
    let top = if ceiling == NIGHT { walls } else { SMOOTH };
    // on every other variant the edge of the pool has the colour of the floor
    let rim = if variant.is_multiple_of(2) { skin(edge, SQUARE) } else { skin(wall, SQUARE) };
    Paint {
        skins: [
            skin(floor, floors),
            rim,
            skin(wall, walls),
            skin(ceiling, top),
            skin(pool, under),
            skin(edge, if under == FINE { FINE } else { MOSAIC }),
            skin(pool, under),
        ],
        accent,
        bands: WATERLINE,
    }
}

/// What glows, and how brightly. The number after the colour says what it looks like, see [`Shine`].
pub const GLOWS: [[f32; 4]; 16] = [
    [2.9, 3.0, 3.0, 0.0],     // daylight behind frosted glass
    [1.2, 1.3, 1.35, 0.0],    // the same on a dull day
    [2.6, 2.75, 2.9, 1.0],    // a window
    [0.55, 0.7, 0.95, 1.0],   // a window in the evening
    [1.9, 2.6, 3.7, 2.0],     // the open sky, with the sun somewhere in it
    [2.1, 1.65, 1.02, 0.0],   // electric light, warm
    [1.35, 1.65, 1.75, 0.0],  // and cold
    [0.42, 0.55, 0.42, 0.0],  // an old tube
    [0.05, 0.085, 0.17, 2.0], // the night sky
    [26.0, 25.0, 22.0, 3.0],  // lamps: white,
    [5.0, 21.0, 22.0, 3.0],   // green like the water,
    [27.0, 15.0, 5.5, 3.0],   // warm,
    [4.0, 9.0, 27.0, 3.0],    // blue
    [27.0, 5.0, 3.0, 3.0],    // and red
    [1.7, 1.25, 0.72, 0.0],   // a dim warm strip
    [0.0, 0.0, 0.0, 0.0],
];
pub const DAY: u8 = 0;
pub const DULL: u8 = 1;
pub const PANE: u8 = 2;
pub const EVENING: u8 = 3;
pub const SKY: u8 = 4;
pub const WARM: u8 = 5;
pub const COLD: u8 = 6;
pub const TUBE: u8 = 7;
pub const NIGHT_SKY: u8 = 8;
pub const LAMP: u8 = 9;
pub const LAMP_GREEN: u8 = 10;
pub const LAMP_WARM: u8 = 11;
pub const LAMP_BLUE: u8 = 12;
pub const LAMP_RED: u8 = 13;
pub const STRIP: u8 = 14;

/// What a thing that glows looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shine {
    Panel,
    Window,
    Sky,
    /// Small and round. Rays hardly ever find one, so its light is worked out by itself.
    Lamp,
}
pub fn shine(glow: u8) -> Shine {
    [Shine::Panel, Shine::Window, Shine::Sky, Shine::Lamp][GLOWS[glow as usize][3] as usize]
}

/// The covering of a solid tile, where it is not that of the room it faces: 0 for none, a colour in a format, or a light.
pub fn own(skin: Skin) -> u8 {
    1 + skin.colour + COLOURS.len() as u8 * skin.layout
}
pub fn light(glow: u8) -> u8 {
    LIGHTS + glow
}
const LIGHTS: u8 = 1 + (COLOURS.len() * LAYOUTS.len()) as u8;

/// The same the other way round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    Room,
    Own(Skin),
    Light(u8),
}
pub fn cover(of: u8) -> Cover {
    match of {
        0 => Cover::Room,
        n if n >= LIGHTS => Cover::Light(n - LIGHTS),
        n => Cover::Own(skin((n - 1) % COLOURS.len() as u8, (n - 1) / COLOURS.len() as u8)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_fills_a_tile() {
        for [u, v, shift, joint] in LAYOUTS {
            for size in [u, v] {
                let times = 1. / size;
                assert!((times - times.round()).abs() < 1e-5, "{size}");
            }
            assert!(shift * 2. == 0. || shift * 2. == u && joint < v / 4.);
        }
    }

    #[test]
    fn covers_come_back_as_they_were() {
        assert!((LIGHTS as usize + GLOWS.len()) <= 256);
        assert_eq!(cover(0), Cover::Room);
        for colour in 0..COLOURS.len() as u8 {
            for layout in 0..LAYOUTS.len() as u8 {
                assert_eq!(cover(own(skin(colour, layout))), Cover::Own(skin(colour, layout)));
            }
        }
        for glow in 0..GLOWS.len() as u8 {
            assert_eq!(cover(light(glow)), Cover::Light(glow));
        }
        assert_eq!(paints().len(), 128);
    }
}
