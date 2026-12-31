//! What grows here: how each tree is built, what it wears, and where it likes to stand.
mod table;

use crate::maths::pow;

/// Kinds of tree. Everything else that can be planted is numbered after them, see [`kind`].
pub const NT: usize = 46;

/// Every kind of tree, in the order of their numbers.
pub fn trees() -> &'static [Species] {
    &table::TREES
}

/// Numbers of the things that are not trees.
pub mod kind {
    use super::NT;
    pub const FERN: usize = NT;
    pub const FERN2: usize = NT + 1;
    pub const SHRUB: usize = NT + 2;
    pub const SHRUB2: usize = NT + 3;
    pub const ROCK: usize = NT + 4;
    pub const ROCK2: usize = NT + 5;
    pub const ROCK3: usize = NT + 6;
    pub const LOG: usize = NT + 7;
    pub const REED: usize = NT + 8;
    pub const LILY: usize = NT + 9;
    pub const PLANK: usize = NT + 10;
    pub const POST: usize = NT + 11;
    pub const LAMP: usize = NT + 12;
    pub const STUMP: usize = NT + 13;
    pub const BOULDER: usize = NT + 14;
    pub const BRANCH: usize = NT + 15;
    pub const BRANCH2: usize = NT + 16;
    pub const POLE: usize = NT + 17;
    pub const KNEES: usize = NT + 18;
    pub const HEATH: usize = NT + 19;
    /// One past the last.
    pub const COUNT: usize = NT + 20;
}

/// How a tree is built, what it wears, and where it likes to stand. Lengths are in metres.
#[derive(Clone, Copy, Debug)]
pub struct Species {
    pub id: &'static str,
    pub kind: Kind,

    /// How common it is in each biome, in the order of [`crate::world::BIOMES`].
    pub home: [f64; 6],
    /// 0 for the canopy, 1 for the trees below it, 2 for saplings.
    pub tier: usize,
    /// Elbow room.
    pub sp: f64,
    /// How well it does under other trees, from 0 to 1.
    pub shade: f64,
    /// 1 likes wet feet, -1 likes dry ground.
    pub wet: f64,

    /// Height.
    pub h: f64,
    /// Radius of the trunk.
    pub r: f64,
    /// Radius of the crown.
    pub cr: f64,
    /// How far the trunk strays from a straight line.
    pub sweep: f64,
    /// How much wider the trunk is where it meets the ground, as a share of its radius.
    pub flare: f64,
    /// Height by which most of the flare is gone. Follows from the radius if not given.
    pub flare_h: Option<f64>,
    /// Depth of the folds in the foot of the trunk.
    pub flute: f64,
    /// Dead stubs below the crown.
    pub stubs: usize,
    /// How far limbs sag under their own weight.
    pub sag: f64,
    /// Beards of moss.
    pub moss: usize,

    /// Conifers: height of the lowest limbs, as a share of the whole tree.
    pub start: f64,
    pub top: Top,
    /// A dead trunk with a few bare limbs.
    pub snag: bool,
    pub profile: Profile,
    /// Length of the longest limbs.
    pub len: f64,
    /// Height between one whorl of limbs and the next.
    pub step: f64,
    /// Limbs in a whorl.
    pub whorl: f64,
    /// Share of the limbs that are missing.
    pub gap: f64,
    /// Angle of the limbs above the horizon at the bottom and at the top of the crown.
    pub rise: [f64; 2],
    /// How much the tips of the limbs turn up.
    pub up: f64,
    /// Thickness of a limb for every metre of its length.
    pub limb_r: f64,
    /// Curtains of twigs hanging from each limb.
    pub hangs: usize,
    /// Share of the side shoots that carry needles.
    pub thin: f64,
    pub needles: Needles,

    /// Broadleaf: height of the lowest leaves, as a share of the whole tree.
    pub y0: f64,
    /// Trunks from one root.
    pub stems: usize,
    /// How far they lean apart.
    pub spread: f64,
    /// Where the trunk divides, if it does.
    pub fork: Option<Fork>,
    /// How often the trunk changes its mind.
    pub kink: f64,
    /// How far up the crown the leading shoot reaches, as a share.
    pub lead: f64,
    /// Main roots.
    pub roots: usize,
    pub crown: Crown,
    /// How far the crown may stand beside the trunk.
    pub off: f64,
    /// Clumps of leaves in the crown, their radius, and their height as a share of that.
    pub clumps: usize,
    pub clump_r: f64,
    pub clump_h: f64,
    /// Points of free light that the shoots compete for.
    pub light: usize,
    /// How far a shoot grows before it looks around again.
    pub pace: f64,
    /// How strongly shoots prefer to grow upwards.
    pub climb: f64,
    /// Leaves in upright tufts, as on a pine.
    pub tuft: bool,
    /// Sprays of leaves in the whole crown, roughly.
    pub leaves: f64,
    /// Long shoots that hang straight down.
    pub hang: Option<Hang>,

    pub leaf: Leaf,
    /// Leaf colours, a place in [`palette`].
    pub pal: usize,
    /// Size of a spray of leaves.
    pub card: f64,
    pub bark: Wood,
    /// Bark of the limbs, and of the thinnest twigs, where it differs from the trunk's.
    pub limbs: Option<Wood>,
    pub twigs: Option<Wood>,
    /// Heights, as shares of the whole, between which the bark turns from its lower to its upper tint.
    pub tone: Option<[f64; 2]>,
    /// Size of the grain of the bark.
    pub grain: f64,
    /// How much its boughs shade each other, for the flat stand-in used far away.
    pub far: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Conifer,
    Broad,
}

/// What became of the top of a conifer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Top {
    Whole,
    Broken,
    Snapped,
    Nod,
}

/// How the length of a conifer's limbs changes from the bottom of the crown to its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Cone,
    Spire,
    Tall,
    Old,
    Crown,
    Flame,
}

/// How needles sit on a limb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needles {
    Spray,
    Plate,
    Tuft,
}

/// Outline of a broadleaf crown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crown {
    Oval,
    Round,
    Dome,
    Column,
    Vase,
    Flat,
    Crown,
}

/// A trunk that divides `at` a share of the height into `limbs`, which lean outwards by `split`.
#[derive(Clone, Copy, Debug)]
pub struct Fork {
    pub at: f64,
    pub limbs: usize,
    pub split: f64,
}

/// Hanging shoots up to `len` long. `leaf` is given when they wear something else than the crown.
#[derive(Clone, Copy, Debug)]
pub struct Hang {
    pub shoots: usize,
    pub len: f64,
    pub leaf: Option<Leaf>,
}

macro_rules! pictures {
    ($(#[$about:meta])* $atlas:ident { $($name:ident = $layer:literal,)+ }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $atlas { $($name = $layer,)+ }

        impl $atlas {
            pub const ALL: &[$atlas] = &[$($atlas::$name),+];
        }
    };
}

pictures! {
    /// Pictures in the leaf atlas. The shaders know them as LEAF_FERN and so on.
    Leaf {
        Redwood = 0,
        Spruce = 1,
        Maple = 2,
        Birch = 3,
        Cypress = 4,
        Blossom = 5,
        Fern = 6,
        Shrub = 7,
        Moss = 8,
        Reed = 9,
        Flower = 10,
        Lily = 11,
        Pine = 16,
        Oak = 17,
        Beech = 18,
        Willow = 19,
        Round = 20,
        Sprig = 21,
    }
}

impl Leaf {
    /// How a vertex names a leaf picture and its colours. The shaders take it apart again.
    pub const fn code(self, pal: usize) -> f64 {
        (self as usize + 32 * pal) as f64
    }

    pub const fn is_needles(self) -> bool {
        matches!(self, Leaf::Redwood | Leaf::Spruce | Leaf::Cypress | Leaf::Pine)
    }
}

pictures! {
    /// Pictures in the bark atlas. The shaders know them as BARK_ROCK and so on.
    Bark {
        Redwood = 0,
        Spruce = 1,
        Birch = 2,
        Cherry = 3,
        Rock = 4,
        Wood = 5,
        Cypress = 6,
        Glow = 7,
        Maple = 8,
        Rocks = 9,
        Stump = 10,
        Log = 11,
        Rock2 = 12,
        Pine = 13,
        Oak = 14,
        Beech = 15,
        Boulder = 16,
    }
}

/// A bark and its tint, a place in [`tints`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wood {
    pub bark: Bark,
    pub tint: usize,
}

impl Wood {
    /// How a vertex names a bark picture and its tint: like a leaf, but below zero.
    pub const fn code(self) -> f64 {
        -((self.bark as usize + 1 + 32 * self.tint) as f64)
    }
}

pub(crate) const fn wood(bark: Bark, tint: &str) -> Wood {
    let mut i = 0;
    while !same(TINTS[i].0, tint) {
        i += 1;
    }
    Wood { bark, tint: i }
}

/// Finds a palette by name. In a constant, a wrong name is a compile error.
pub(crate) const fn pal(name: &str) -> usize {
    let mut i = 0;
    while !same(PALETTES[i].0, name) {
        i += 1;
    }
    i
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    while i < a.len() && i < b.len() && a[i] == b[i] {
        i += 1;
    }
    i == a.len() && i == b.len()
}

/// Leaf colours, three to a palette, as light rather than as screen values.
pub fn palette() -> Vec<[f32; 3]> {
    let linear = |byte: u8| {
        let c = f64::from(byte) / 255.0;
        (if c < 0.04045 { c * 0.0773993808 } else { pow(c * 0.9478672986 + 0.0521327014, 2.4) }) as f32
    };
    PALETTES
        .iter()
        .flat_map(|(_, colors)| colors)
        .map(|rgb| [rgb >> 16, rgb >> 8, *rgb].map(|c| linear(c as u8)))
        .collect()
}

/// Bark tints, two each: low on the trunk and high up. They are multiplied into the picture.
pub fn tints() -> Vec<[f32; 3]> {
    TINTS.iter().flat_map(|(_, pair)| *pair).collect()
}

/// Each plant blends two neighbours of its three, picked by its own random number.
#[rustfmt::skip]
const PALETTES: [(&str, [u32; 3]); 35] = [
    ("redwood", [0x3f5a2c, 0x52682f, 0x33502f]),
    ("spruce", [0x2b4a30, 0x3a5a38, 0x2d4d42]),
    ("fir", [0x2f5146, 0x3f6350, 0x33553f]),
    ("hemlock", [0x3c5c2c, 0x4c6b34, 0x33522c]),
    ("scots", [0x46643a, 0x587344, 0x3d5f45]),
    ("whitepine", [0x4d6e48, 0x5f7d52, 0x446650]),
    ("blackpine", [0x2f4f2c, 0x3d5f30, 0x2a4732]),
    ("juniper", [0x4f6a55, 0x5d7758, 0x48604c]),
    ("sugar", [0xc4602a, 0xd18a2e, 0xb8431f]),
    ("round", [0xb5381f, 0xcf6f24, 0xd99b35]),
    ("scarlet", [0x8c2a20, 0xa83e22, 0x7b2a29]),
    ("oak", [0x8d4a24, 0xa8652c, 0x77602c]),
    ("beech", [0xb5752f, 0xc79a3c, 0x9a8a35]),
    ("gold", [0xd1a531, 0xdcbb45, 0xb9a336]),
    ("birch", [0xa9b03a, 0xd3b63a, 0x7f9a35]),
    ("birchgreen", [0x7d9838, 0x97a73d, 0xb5b040]),
    ("rowan", [0xb8452a, 0xc9702f, 0xa08a38]),
    ("larch", [0xc79a35, 0xd3ad4a, 0xb58a35]),
    ("lime", [0x93a139, 0xb2aa3b, 0x7a9238]),
    ("cypress", [0x5f7a3c, 0x7c8538, 0x9a6a33]),
    ("tupelo", [0x6d7f34, 0x94652f, 0x5c7636]),
    ("willow", [0x7f9442, 0x93a24b, 0x71893f]),
    ("sakura", [0xf3bccd, 0xf8d9e2, 0xe695b1]),
    ("pale", [0xfae6ea, 0xf8dbe3, 0xf5c9d6]),
    ("kanzan", [0xe097b0, 0xeab2c6, 0xd586a3]),
    ("momiji", [0x742320, 0x8f3322, 0x662227]),
    ("fresh", [0x6f963a, 0x83a644, 0x608a38]),
    ("fern", [0x42652a, 0x4f7330, 0x5d732c]),
    ("shrub", [0x42562a, 0x5b5e2a, 0x3b4f2b]),
    ("alder", [0x4d5a2b, 0x646634, 0x41542f]),
    ("moss", [0x8d9c80, 0x9aa688, 0x7d8c74]),
    ("reed", [0x68763a, 0x8f8450, 0x566c34]),
    ("flower", [0xf2f0e4, 0xe8c33a, 0xc98be0]),
    ("lily", [0x3f7a3a, 0x55883c, 0x6d8038]),
    ("heath", [0x4a5f30, 0x5a6b35, 0x75452f]),
];

#[rustfmt::skip]
const TINTS: [(&str, [[f32; 3]; 2]); 14] = [
    ("none", [[1.0, 1.0, 1.0], [1.0, 1.0, 1.0]]),
    ("scots", [[1.22, 1.14, 1.08], [2.05, 1.02, 0.5]]),
    ("black", [[0.42, 0.42, 0.47], [0.52, 0.47, 0.46]]),
    ("birch", [[0.26, 0.25, 0.25], [1.12, 1.1, 1.06]]),
    ("aspen", [[0.5, 0.52, 0.42], [1.0, 1.06, 0.8]]),
    ("silver", [[1.15, 1.2, 1.3], [1.9, 1.95, 2.05]]),
    ("larch", [[1.15, 0.92, 0.82], [1.25, 1.0, 0.85]]),
    ("douglas", [[0.95, 0.82, 0.72], [1.0, 0.9, 0.8]]),
    ("burnt", [[0.16, 0.15, 0.15], [0.9, 0.8, 0.74]]),
    ("twig", [[0.62, 0.52, 0.48], [0.62, 0.52, 0.48]]),
    ("redtwig", [[0.85, 0.5, 0.42], [0.85, 0.5, 0.42]]),
    ("grey", [[0.75, 0.78, 0.78], [0.95, 0.98, 0.98]]),
    ("keyaki", [[1.05, 0.98, 0.92], [1.1, 1.0, 0.92]]),
    ("momiji", [[0.75, 0.82, 0.72], [0.8, 0.85, 0.7]]),
];
