//! The land: hills, erosion, biomes, a lake, a river and a trail, and where every plant stands. Nothing is placed by
//! hand; all of it follows from the seed and the lie of the land.
mod grid;
mod land;
mod planting;
mod rim;

use crate::noise::{Noise, Rng};
use grid::Grid;
use land::Land;
use planting::Planter;

/// Points along one side of the height map, and the metres between them.
pub const N: usize = 1024;
pub const CELL: f64 = 1.5;
/// The map reaches this far from its centre in each direction.
pub const HALF: f64 = 768.0;
/// The same for the maps of the biomes.
pub const BN: usize = 512;
pub const BCELL: f64 = 3.0;

/// A full turn. The land has always used this rounded value, and its random numbers are tuned to it.
#[expect(clippy::approx_constant)]
const TURN: f64 = 6.283;

pub struct Biome {
    pub name: &'static str,
    /// Height of its valleys, and how far its hills rise above them.
    pub base: f64,
    pub amp: f64,
    /// On the map.
    pub color: &'static str,
}

pub const BIOMES: [Biome; 6] = [
    Biome { name: "Redwood", base: 24.0, amp: 20.0, color: "#5a6b3c" },
    Biome { name: "Autumn maple", base: 18.0, amp: 17.0, color: "#c8642a" },
    Biome { name: "Pine and birch", base: 13.0, amp: 10.0, color: "#b9b04a" },
    Biome { name: "Snowy spruce", base: 46.0, amp: 34.0, color: "#dfe6ea" },
    Biome { name: "Cypress swamp", base: 1.0, amp: 3.0, color: "#4f6a52" },
    Biome { name: "Cherry blossom", base: 9.0, amp: 10.0, color: "#e6a3b8" },
];

/// Where the biomes lie in [`BIOMES`].
pub(crate) mod biome {
    pub const REDWOOD: usize = 0;
    pub const MAPLE: usize = 1;
    pub const BIRCH: usize = 2;
    pub const BOREAL: usize = 3;
    pub const SWAMP: usize = 4;
    pub const BLOSSOM: usize = 5;
}

/// The heart of a biome, and its direction from the lake.
#[derive(Clone, Copy, Debug, Default)]
pub struct Site {
    pub x: f64,
    pub z: f64,
    pub a: f64,
}

/// A step of the trail, about a metre from the next.
#[derive(Clone, Copy, Debug, Default)]
pub struct TrailPoint {
    pub x: f64,
    /// Height of the path, on the boardwalk that of the planks.
    pub y: f64,
    pub z: f64,
    /// Height of the ground.
    pub g: f64,
    /// Direction of the next step.
    pub a: f64,
    /// On the boardwalk?
    pub deck: bool,
}

/// A lantern beside the trail.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// A clearing beside the trail, where sun reaches the ground.
#[derive(Clone, Copy, Debug)]
pub struct Glade {
    pub x: f64,
    pub z: f64,
    pub r: f64,
}

/// The rockiest stretch of lakeshore in a biome, for the camera. `a` is its direction from the middle of the lake.
#[derive(Clone, Copy, Debug)]
pub struct Shore {
    /// How rocky. Below zero if the biome has no shore.
    pub q: f64,
    pub x: f64,
    pub z: f64,
    pub a: f64,
}

/// Everything that is planted, sorted into square cells. Those of cell `c` are `data[start[c]..start[c + 1]]`.
#[derive(Clone, Debug)]
pub struct Cells {
    /// Side of a cell in metres.
    pub size: f64,
    /// Cells along a side of the map. They are numbered row by row, west to east, north to south.
    pub n: usize,
    pub start: Vec<u32>,
    /// x, y, z, scale, rotation, a random number, snow (0 to 0.99) plus 100 times the lean, and what it is: a tree by
    /// its place in [`crate::species::trees`] or a [`crate::species::kind`].
    pub data: Vec<[f32; 8]>,
}

pub struct World {
    pub seed: u32,
    /// Heights, N by N, without the gullies in the rim. [`World::height_at`] knows those too.
    pub h: Vec<f32>,
    /// N by N: x and z of the normal around 127, nearness to the trail, 255.
    pub nrm: Vec<u8>,
    /// BN by BN: weights of the first four biomes.
    pub ba: Vec<u8>,
    /// BN by BN: weights of the last two biomes, shade of the trees, nearness to the river.
    pub bb: Vec<u8>,
    pub sites: [Site; 6],
    /// A loop through all the biomes.
    pub trail: Vec<TrailPoint>,
    pub lamps: Vec<Lamp>,
    pub glades: Vec<Glade>,
    pub shores: [Shore; 6],
    /// How many trees, and how many things in all.
    pub trees: usize,
    pub count: usize,
    pub cells: Cells,
    trail_grid: Grid<usize>,
}

impl World {
    /// Height of the ground.
    pub fn height_at(&self, x: f64, z: f64) -> f64 {
        land::height_at(&self.h, x, z) + rim::raised(&self.h, x, z)
    }

    /// Height of what one would stand on: the ground or the boardwalk.
    pub fn ground(&self, x: f64, z: f64) -> f64 {
        let height = self.height_at(x, z);
        match land::nearest(&self.trail, &self.trail_grid, x, z) {
            Some((p, d2)) if p.deck && d2 < 1.7 => height.max(p.y),
            _ => height,
        }
    }

    /// Weight of biome `b` here, 0 to 1.
    pub fn bio_at(&self, x: f64, z: f64, b: usize) -> f64 {
        self.weights(x, z)[b]
    }

    /// The biome with the greatest weight here.
    pub fn biome_of(&self, x: f64, z: f64) -> usize {
        land::strongest(self.weights(x, z))
    }

    fn weights(&self, x: f64, z: f64) -> [f64; 6] {
        let at = 4 * land::spot(x, z);
        let (a, b) = (&self.ba[at..], &self.bb[at..]);
        [a[0], a[1], a[2], a[3], b[0], b[1]].map(|weight| f64::from(weight) / 255.0)
    }

    /// The step of the trail nearest to this place, to within a step.
    pub fn trail_near(&self, x: f64, z: f64) -> usize {
        let distance2 = |i: &usize| {
            let p = self.trail[*i];
            (p.x - x) * (p.x - x) + (p.z - z) * (p.z - z)
        };
        (0..self.trail.len()).step_by(2).min_by(|a, b| distance2(a).total_cmp(&distance2(b))).unwrap_or(0)
    }
}

/// Grows a whole world at once.
pub fn generate(seed: u32) -> World {
    let mut grower = Grower::new(seed);
    loop {
        if let Progress::Done(world) = grower.step() {
            return *world;
        }
    }
}

/// How far a [`Grower`] has come.
pub enum Progress {
    /// What comes next, for people to read.
    Working(String),
    Done(Box<World>),
}

/// Grows a world step by step, so that a browser can breathe in between.
pub struct Grower {
    seed: u32,
    rand: Rng,
    /// Noise for the shape of the land, and for all that lives there.
    hills: Noise,
    life: Noise,
    stage: Stage,
}

/// What is to be done next, with what has been made for it so far.
enum Stage {
    Biomes,
    Hills { sites: [Site; 6], biomes: Vec<[f32; 6]> },
    Rain { sites: [Site; 6], biomes: Vec<[f32; 6]>, rough: Vec<f32>, showers: usize },
    Water { sites: [Site; 6], biomes: Vec<[f32; 6]>, rough: Vec<f32> },
    Canopy(Box<Planter>),
    Saplings(Box<Planter>),
    Ground(Box<Planter>),
    Finished,
}

impl Grower {
    /// Erosion takes this many showers of so many drops each.
    const SHOWERS: usize = 5;
    const DROPS: usize = 14_000;

    pub fn new(seed: u32) -> Self {
        let (hills, life) = (Noise::new(seed), Noise::new(seed ^ 0x5bd1_e995));
        Grower { seed, rand: Rng::new(seed), hills, life, stage: Stage::Biomes }
    }

    /// Does the next piece of work.
    ///
    /// # Panics
    /// If the world has already been handed over.
    pub fn step(&mut self) -> Progress {
        let (stage, label) = match std::mem::replace(&mut self.stage, Stage::Finished) {
            Stage::Biomes => {
                let sites = land::place_sites(&mut self.rand);
                let biomes = land::weigh_biomes(&self.life, &sites);
                (Stage::Hills { sites, biomes }, "Raising the hills".into())
            }
            Stage::Hills { sites, biomes } => {
                let rough = land::raise_hills(&self.hills, &biomes);
                (Stage::Rain { sites, biomes, rough, showers: Self::SHOWERS }, "Eroding valleys".into())
            }
            Stage::Rain { sites, biomes, mut rough, showers } => {
                land::erode(&mut rough, &mut self.rand, Self::DROPS);
                let next = match showers {
                    1 => Stage::Water { sites, biomes, rough },
                    _ => Stage::Rain { sites, biomes, rough, showers: showers - 1 },
                };
                (next, "Eroding valleys".into())
            }
            Stage::Water { sites, biomes, rough } => {
                let land = Land::new(&self.hills, &mut self.rand, sites, biomes, &rough);
                let planter = Planter::new(land, self.rand.clone(), self.life.clone());
                (Stage::Canopy(Box::new(planter)), "Sorting biomes".into())
            }
            Stage::Canopy(mut planter) => {
                planter.open_glades();
                planter.line_shore();
                planter.line_river();
                planter.choose_groves();
                planter.plant(0);
                (Stage::Saplings(planter), "Planting saplings".into())
            }
            Stage::Saplings(mut planter) => {
                planter.plant(1);
                planter.plant(2);
                let label = format!("Planting {} trees", with_commas(planter.count_trees()));
                (Stage::Ground(planter), label)
            }
            Stage::Ground(mut planter) => {
                planter.cover_ground();
                planter.furnish_trail();
                return Progress::Done(Box::new(planter.finish(self.seed)));
            }
            Stage::Finished => panic!("this world has already been handed over"),
        };
        self.stage = stage;
        Progress::Working(label)
    }
}

/// 12345 as "12,345".
fn with_commas(n: usize) -> String {
    let digits = n.to_string();
    let groups: Vec<&str> = digits.as_bytes().rchunks(3).rev().filter_map(|g| std::str::from_utf8(g).ok()).collect();
    groups.join(",")
}
