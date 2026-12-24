//! How fine everything is worked out and drawn.

use crate::ocean::{Detail, SEA_B, SIDE};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality {
    Low,
    Medium,
    High,
}

/// What a quality comes down to.
#[derive(Clone, Copy)]
pub struct Fineness {
    /// Standing waves per axis.
    pub modes: usize,
    /// Texels across the maps of the long and the short waves.
    pub long: u32,
    pub short: u32,
    /// And across the maps of the surface, the foam, the light on the seabed and the shadow of the yacht.
    pub surface: u32,
    pub foam: u32,
    pub caustic: u32,
    pub shadow: u32,
    /// Cells across the mesh that carries the light down to the seabed, and across that of the block.
    pub caustic_grid: u32,
    pub shell: u32,
    /// Steps of a look through the water: for its haze, and towards the ground.
    pub haze: u32,
    pub land: u32,
    /// How often light may bounce about inside the block.
    pub bounces: u32,
    /// Steps of the search for things seen through the surface.
    pub search: u32,
    pub samples: u32,
    /// Texels across the map of the ground.
    pub terrain: usize,
    /// How far models with fewer triangles may be off: less than half a pixel in the usual view.
    pub error: f64,
    /// Fish in a shoal, a multiple of 64.
    pub shoal: u32,
}

const HIGH: Fineness = Fineness { modes: 128, long: 256, short: 128, surface: 768, foam: 512, caustic: 1024, shadow: 1536, caustic_grid: 288, shell: 256, haze: 7, land: 26, bounces: 3, search: 7, samples: 4, terrain: 512, error: 0.003, shoal: 2304 };
const MEDIUM: Fineness = Fineness { modes: 112, long: 224, short: 128, surface: 512, foam: 384, caustic: 768, shadow: 1024, caustic_grid: 224, shell: 192, haze: 5, land: 22, bounces: 3, search: 6, samples: 4, terrain: 384, error: 0.005, shoal: 1536 };
const LOW: Fineness = Fineness { modes: 96, long: 192, short: 64, surface: 384, foam: 256, caustic: 512, shadow: 1024, caustic_grid: 160, shell: 128, haze: 4, land: 18, bounces: 2, search: 5, samples: 4, terrain: 320, error: 0.008, shoal: 768 };

impl Quality {
    pub fn fineness(self) -> Fineness {
        match self {
            Quality::Low => LOW,
            Quality::Medium => MEDIUM,
            Quality::High => HIGH,
        }
    }
}

impl Fineness {
    pub fn waves(&self) -> Detail {
        Detail { modes: self.modes, long: SIDE / (self.long - 1) as f64, short: SEA_B / self.short as f64 }
    }
}
