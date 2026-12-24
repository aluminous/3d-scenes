//! What people wear, and the coats of dogs.

use crate::math::*;
use crate::random::Rng;

/// Number of different outfits.
pub const LOOKS: usize = 2048;

const TOPS: [[u8; 3]; 15] = [
    [232, 232, 228],
    [44, 52, 66],
    [38, 74, 128],
    [196, 202, 206],
    [28, 28, 32],
    [176, 46, 42],
    [214, 164, 60],
    [70, 128, 122],
    [206, 190, 162],
    [120, 150, 188],
    [104, 112, 82],
    [214, 130, 120],
    [90, 92, 98],
    [52, 102, 168],
    [240, 214, 206],
];
const TROUSERS: [[u8; 3]; 7] =
    [[52, 66, 94], [34, 36, 42], [74, 92, 122], [150, 134, 108], [92, 94, 98], [40, 46, 60], [196, 188, 170]];
pub const COATS: [[u8; 3]; 5] = [[52, 40, 32], [190, 150, 100], [226, 220, 206], [38, 38, 40], [146, 96, 58]];

/// What somebody may have on, as bits beside the number of the colour of the hair (0 to 7).
const SKIRT: u8 = 8;
const PACK: u8 = 16;
const HAT: u8 = 32;
const LONG_HAIR: u8 = 64;
const BARE_LEGS: u8 = 128;

/// Colours of the upper and the lower half of somebody. The fourth number of the upper one is the tone of the skin,
/// that of the lower one is made up of the bits above.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub top: [u8; 4],
    pub legs: [u8; 4],
}

impl Look {
    pub fn new(rng: &mut Rng) -> Self {
        let hot = rng.next();
        let [r, g, b] = rng.pick(&TOPS);
        let skin = (pow(rng.next(), 1.5) * 255.0).floor() as u8;
        let mut maybe = |p, thing| if rng.chance(p) { thing } else { 0 };
        let extras = maybe(0.2, SKIRT) | maybe(0.17, PACK) | maybe(0.1, HAT) | maybe(0.34, LONG_HAIR);
        let mut bare = maybe(0.22, BARE_LEGS);
        if extras & SKIRT != 0 && hot < 0.7 {
            bare = BARE_LEGS;
        }
        let [u, v, w] = rng.pick(&TROUSERS);
        let hair = rng.int(0, 7) as u8;
        Self { top: [r, g, b, skin], legs: [u, v, w, hair | extras | bare] }
    }
}
