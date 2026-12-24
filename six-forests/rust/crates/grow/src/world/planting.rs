//! Decides where every tree, stone and fern stands.
use super::grid::Grid;
use super::land::{Land, draw_normals, spot, strongest};
use super::{BCELL, BN, Cells, Glade, HALF, Lamp, Shore, TURN, TrailPoint, World, biome, rim};
use crate::maths::{atan2, cos, exp, hypot, pow, round, sin};
use crate::noise::{Noise, Rng, clamp01, lerp, smooth};
use crate::species::{Kind, NT, Species, kind, trees};
use std::f64::consts::PI;

/// Side of the cells in which plants are handed over, in metres, and their number along a side of the map.
const CELL_SIZE: f64 = 24.0;
const CELLS: usize = (2.0 * HALF / CELL_SIZE) as usize;

/// Trees that lean out over the lake in each biome.
const LAKESIDE: [&[&str]; 6] = [
    &["young redwood", "bigleaf maple", "slender redwood"],
    &["red maple", "silver birch", "white pine"],
    &["leaning Scots pine", "leaning Scots pine", "Scots pine", "silver birch"],
    &["leaning Scots pine", "ragged spruce", "half-grown spruce"],
    &["willow", "young cypress", "cypress"],
    &["willow", "weeping cherry", "spreading cherry"],
];

/// One layer of the forest.
struct Layer {
    /// Metres between one try and the next.
    step: f64,
    /// Share of the tries that succeed in the thick of each biome.
    density: [f64; 6],
    /// Smallest size and how much is added at most.
    size: [f64; 2],
    /// Share of its elbow room that a tree demands from its elders.
    elbows: f64,
    /// Shade it casts under the middle of its crown.
    shade: f64,
    /// How much clearings thin it out.
    shy: f64,
}

const LAYERS: [Layer; 3] = [
    Layer {
        step: 4.7,
        density: [0.72, 0.80, 0.76, 0.92, 0.60, 0.60],
        size: [0.80, 0.38],
        elbows: 1.0,
        shade: 0.75,
        shy: 0.97,
    },
    Layer {
        step: 4.6,
        density: [0.27, 0.34, 0.30, 0.42, 0.40, 0.38],
        size: [0.68, 0.6],
        elbows: 0.5,
        shade: 0.45,
        shy: 0.8,
    },
    Layer {
        step: 3.4,
        density: [0.10, 0.20, 0.30, 0.34, 0.20, 0.05],
        size: [0.5, 0.8],
        elbows: 0.5,
        shade: 0.2,
        shy: 0.45,
    },
];

/// Room that something takes up.
struct Disc {
    x: f64,
    z: f64,
    r: f64,
}

/// A place on the ground.
#[derive(Clone, Copy)]
struct Place {
    x: f64,
    y: f64,
    z: f64,
}

impl Place {
    fn sunk(self, depth: f64) -> Self {
        Place { y: self.y - depth, ..self }
    }
}

pub(super) struct Planter {
    land: Land,
    /// The same numbers that shaped the land, further on.
    rand: Rng,
    noise: Noise,
    taken: Grid<Disc>,
    /// Shade of the trees, on the grid of the biomes.
    shade: Vec<f32>,
    glades: Vec<Glade>,
    shores: [Shore; 6],
    lamps: Vec<Lamp>,
    /// Where in the noise each kind of tree looks up its groves.
    groves: Vec<[f64; 2]>,
    /// What has been planted, and in which cell.
    things: Vec<[f32; 8]>,
    cells: Vec<u32>,
}

impl Planter {
    pub fn new(land: Land, rand: Rng, noise: Noise) -> Self {
        let shores = [Shore { q: -1.0, x: 0.0, z: 0.0, a: 0.0 }; 6];
        let (taken, shade) = (Grid::new(8.0), vec![0.0; BN * BN]);
        let (glades, lamps, groves) = (Vec::new(), Vec::new(), Vec::new());
        let (things, cells) = (Vec::new(), Vec::new());
        Planter { land, rand, noise, taken, shade, glades, shores, lamps, groves, things, cells }
    }

    // ---- what the ground is like

    fn place(&self, x: f64, z: f64) -> Place {
        Place { x, y: self.land.height_at(x, z), z }
    }

    fn snow_at(&self, Place { x, y, z }: Place) -> f64 {
        clamp01(smooth(0.3, 0.75, self.land.biomes_at(x, z)[biome::BOREAL]) + smooth(70.0, 110.0, y))
    }

    /// How damp the soil is: low ground and hollows are, tops are not.
    fn damp(&self, Place { x, y, z }: Place) -> f64 {
        const FAR: f64 = 11.0;
        let height = |x, z| self.land.height_at(x, z);
        let around = height(x + FAR, z) + height(x - FAR, z) + height(x, z + FAR) + height(x, z - FAR);
        clamp01(0.12 + 0.88 * smooth(9.0, 0.7, y) + (around / 4.0 - y) * 0.12)
    }

    /// How much of a clearing this is.
    fn open(&self, x: f64, z: f64) -> f64 {
        let distances = self.glades.iter().map(|glade| hypot([x - glade.x, z - glade.z]) / glade.r);
        let mut near = distances.filter(|&d| d < 1.6).peekable();
        if near.peek().is_none() {
            return 0.0;
        }
        let ragged = self.noise.fbm(x * 0.09, z * 0.09, 2) * 0.55;
        near.fold(0.0, |open, d| open.max(smooth(1.12, 0.72, d + ragged)))
    }

    /// Height difference to both ends of something `reach` long to either side.
    fn tilt(&self, Place { x, y, z }: Place, angle: f64, reach: f64) -> f64 {
        let (dx, dz) = (cos(angle) * reach, sin(angle) * reach);
        (self.land.height_at(x + dx, z - dz) - y).abs() + (self.land.height_at(x - dx, z + dz) - y).abs()
    }

    // ---- putting things there

    /// Is there room for something of radius `r`, if those already there need only a share of theirs?
    fn free(&self, x: f64, z: f64, r: f64, share: f64) -> bool {
        self.taken.around(x, z).all(|o| {
            let apart = o.r * share + r;
            (o.x - x) * (o.x - x) + (o.z - z) * (o.z - z) >= apart * apart
        })
    }

    fn claim(&mut self, x: f64, z: f64, r: f64) {
        self.taken.insert(x, z, Disc { x, z, r });
    }

    fn add(&mut self, kind: usize, Place { x, y, z }: Place, scale: f64, turn: f64, snow: f64, lean: f64) {
        // snow and lean share a number
        let snow_lean = snow.min(0.99) + round(lean * 100.0);
        self.things.push([x, y, z, scale, turn, self.rand.next(), snow_lean, kind as f64].map(|v| v as f32));
        let cell = |along: f64| (((along + HALF) / CELL_SIZE) as usize).min(CELLS - 1);
        self.cells.push((cell(z) * CELLS + cell(x)) as u32);
    }

    fn add_tree(&mut self, i: usize, at: Place, scale: f64, slope: f64, turn: f64, lean: f64) {
        let tree = &trees()[i];
        self.claim(at.x, at.z, tree.sp * scale);
        // on a slope its foot goes deeper, or the lower side would hang in the air
        let foot = Place { y: at.y - 0.10 - slope * (tree.r * 1.6).min(1.0), ..at };
        self.add(i, foot, scale, turn, self.snow_at(at), lean);
        self.cast_shade(at, tree.cr * scale, LAYERS[tree.tier].shade);
    }

    fn cast_shade(&mut self, at: Place, crown: f64, strength: f64) {
        let reach = (crown / BCELL).ceil() as i32;
        let (i, j) = (round((at.x + HALF) / BCELL) as i32, round((at.z + HALF) / BCELL) as i32);
        for a in -reach..=reach {
            for b in -reach..=reach {
                let (i, j) = (i + a, j + b);
                if !(0..BN as i32).contains(&i) || !(0..BN as i32).contains(&j) {
                    continue;
                }
                let share = 1.0 - hypot([f64::from(a), f64::from(b)]) * BCELL / (crown + 1.5);
                if share > 0.0 {
                    let shade = &mut self.shade[j as usize * BN + i as usize];
                    *shade = (f64::from(*shade) + share * strength) as f32;
                }
            }
        }
    }

    // ---- clearings, lakeshore and river

    pub fn open_glades(&mut self) {
        const RADII: [f64; 6] = [10.0, 13.0, 16.0, 10.0, 12.0, 11.0];
        let trail = &self.land.trail;
        for (site, least) in self.land.sites.into_iter().zip(RADII) {
            let distance2 = |p: &TrailPoint| (p.x - site.x) * (p.x - site.x) + (p.z - site.z) * (p.z - site.z);
            let nearest = (0..trail.len()).min_by(|&a, &b| distance2(&trail[a]).total_cmp(&distance2(&trail[b])));
            for ahead in [-84, -40, 26, 72] {
                let i = (nearest.unwrap_or(0) + trail.len()).wrapping_add_signed(ahead);
                let p = &trail[(i + self.rand.below(16)) % trail.len()];
                let q = &trail[(i + 20) % trail.len()];
                let (dx, dz) = (q.x - p.x, q.z - p.z);
                let length = hypot([dx, dz]);
                let side = if self.rand.next() < 0.5 { -1.0 } else { 1.0 };
                let r = least + self.rand.next() * 8.0;
                let (x, z) = (p.x - dz / length * side * r * 0.55, p.z + dx / length * side * r * 0.55);
                self.glades.push(Glade { x, z, r });
            }
        }
    }

    /// Boulders in clusters around the lake, half of them in the water, and trees leaning out over it.
    pub fn line_shore(&mut self) {
        let mut stones = Vec::new();
        for (a, bank) in self.banks(0.012) {
            let (dx, dz) = (cos(a), sin(a));
            let rocky = smooth(-0.12, 0.28, self.noise.fbm(dx * 3.3 + 7.0, dz * 3.3 + 2.0, 3));
            let mut count = rocky * 2.4 + self.rand.next() * 0.7;
            while count >= 1.0 {
                let r = bank + (self.rand.next() + self.rand.next() - 1.15) * 5.5;
                let size = 0.32 + pow(self.rand.next(), 2.6) * 1.5 * (0.35 + rocky);
                if self.add_stone(dx * r, dz * r, size) {
                    stones.push(Disc { x: dx * r, z: dz * r, r: size });
                }
                count -= 1.0;
            }
            if self.rand.next() < 0.055 + 0.05 * rocky {
                let r = bank + 1.2 + self.rand.next() * 6.0;
                self.lean_tree(self.place(dx * r, dz * r), atan2(dz, -dx));
            }
        }
        self.find_rockiest(&stones);
    }

    /// Directions from the middle of the lake, and how far away its bank is in each.
    fn banks(&self, step: f64) -> Vec<(f64, f64)> {
        let mut banks = Vec::new();
        let mut a = 0.0;
        while a < TURN {
            let (dx, dz) = (cos(a), sin(a));
            let dry = |r: &f64| self.land.height_at(dx * r, dz * r) > 0.12;
            banks.extend((34..260).map(f64::from).find(dry).map(|r| (a, r)));
            a += step;
        }
        banks
    }

    /// Puts a stone here if there is room and the trail is not in the way.
    fn add_stone(&mut self, x: f64, z: f64, size: f64) -> bool {
        let at = self.place(x, z);
        let low = (-2.2..=6.0).contains(&at.y);
        if !low || self.land.trail_distance(x, z) < 1.6 + size || !self.free(x, z, size * 0.62, 1.0) {
            return false;
        }
        self.claim(x, z, size * 0.75);
        let boulder = self.rand.next() < 0.62 || size > 1.5;
        let (kind, scale) = if boulder { (kind::BOULDER, size) } else { (kind::ROCK + self.rand.below(3), size * 0.9) };
        let at = at.sunk(size * (0.10 + 0.16 * self.rand.next()));
        let turn = self.rand.next() * TURN;
        self.add(kind, at, scale, turn, 0.8 * self.snow_at(self.place(x, z)), 0.0);
        true
    }

    /// A tree that leans out over the lake, `turn` being the way to the water.
    fn lean_tree(&mut self, at: Place, turn: f64) {
        let choice = LAKESIDE[strongest(self.land.biomes_at(at.x, at.z))];
        let name = choice[self.rand.below(choice.len())];
        let scale = 0.7 + self.rand.next() * 0.5;
        let Some((i, tree)) = trees().iter().enumerate().find(|(_, tree)| tree.id == name) else { return };
        if at.y > 0.2 && at.y < 7.0 && self.free(at.x, at.z, tree.sp * scale * 0.7, 1.0) {
            let turn = turn + (self.rand.next() - 0.5) * 0.8;
            let lean = 0.05 + self.rand.next() * self.rand.next() * 0.32;
            self.add_tree(i, at, scale, self.land.slope_at(at.x, at.z), turn, lean);
        }
    }

    /// Finds the rockiest stretch of bank in each biome, for the camera.
    fn find_rockiest(&mut self, stones: &[Disc]) {
        for (a, bank) in self.banks(0.02) {
            let (x, z) = (cos(a) * bank, sin(a) * bank);
            let near = |o: &&Disc| (o.x - x) * (o.x - x) + (o.z - z) * (o.z - z) < 110.0;
            let q = stones.iter().filter(near).fold(0.0, |q, stone| q + stone.r.min(1.2));
            let best = &mut self.shores[strongest(self.land.biomes_at(x, z))];
            if q > best.q {
                *best = Shore { q, x, z, a };
            }
        }
    }

    /// Stones on the banks of the river.
    pub fn line_river(&mut self) {
        for i in (0..self.land.river.len()).step_by(2) {
            let [x, z] = self.land.river[i];
            let [next_x, next_z] = self.land.river[(i + 1).min(self.land.river.len() - 1)];
            if hypot([x, z]) < 110.0 || self.rand.next() < 0.45 {
                continue;
            }
            let side = if self.rand.next() < 0.5 { 1.57 } else { -1.57 };
            let a = atan2(next_z - z, next_x - x) + side;
            let bank = (2..34).map(|r| (x + cos(a) * f64::from(r), z + sin(a) * f64::from(r)));
            let Some((x, z)) = bank.into_iter().find(|&(x, z)| self.land.height_at(x, z) > 0.1) else { continue };
            for _ in 0..3 {
                let (x, z) = (x + (self.rand.next() - 0.5) * 5.0, z + (self.rand.next() - 0.5) * 5.0);
                let size = 0.22 + pow(self.rand.next(), 2.4) * 1.1;
                self.add_stone(x, z, size);
            }
        }
    }

    // ---- trees

    /// Gives each kind of tree its own pattern of groves.
    pub fn choose_groves(&mut self) {
        self.groves = trees().iter().map(|_| [self.rand.next() * 900.0, self.rand.next() * 900.0]).collect();
    }

    /// Plants one layer of the forest, on a grid with every tree somewhere in its square. Large trees come first, small
    /// ones have to make do with what is left.
    pub fn plant(&mut self, tier: usize) {
        let layer = &LAYERS[tier];
        let kinds: Vec<(usize, &Species)> = trees().iter().enumerate().filter(|(_, tree)| tree.tier == tier).collect();
        let squares = (HALF * 2.0 / layer.step) as usize;
        for j in 1..squares - 1 {
            for i in 1..squares - 1 {
                let x = (i as f64 + self.rand.next()) * layer.step - HALF;
                let z = (j as f64 + self.rand.next()) * layer.step - HALF;
                let chance = [self.rand.next(), self.rand.next(), self.rand.next()];
                if tier == 0 || x * x + z * z <= 690.0 * 690.0 {
                    self.try_tree(tier, &kinds, self.place(x, z), chance);
                }
            }
        }
    }

    fn try_tree(&mut self, tier: usize, kinds: &[(usize, &Species)], at: Place, [which, luck, border]: [f64; 3]) {
        let Place { x, y, z } = at;
        let path = self.land.trail_distance(x, z);
        if !(-1.1..=128.0).contains(&y) || path < 1.9 {
            return;
        }
        // above the snow line only the trees of the north grow
        let mut home = self.land.biomes_at(x, z);
        if y > 58.0 + border * 26.0 {
            home = [0.0; 6];
            home[biome::BOREAL] = 1.0;
        }
        let light = 1.0 - clamp01(self.shade[spot(x, z)].into());
        if !self.takes_root(tier, at, &home, light, luck) {
            return;
        }
        let slope = self.land.slope_at(x, z);
        if slope > if home[biome::BOREAL] > 0.5 { 1.2 } else { 0.95 } {
            return;
        }
        let Some((i, tree)) = self.choose(kinds, at, &home, light, which) else { return };
        let [least, more] = LAYERS[tier].size;
        let scale = least + self.rand.next() * more;
        if path < path_clearance(tree) || !self.free(x, z, tree.sp * scale, LAYERS[tier].elbows) {
            return;
        }
        let turn = self.rand.next() * TURN;
        let straight = tier == 0 && tree.h > 30.0;
        let lean = self.rand.next() * self.rand.next() * if straight { 0.03 } else { 0.10 };
        self.add_tree(i, at, scale, slope, turn, lean);
    }

    /// Does a tree of this layer grow here, or does the place stay empty? Decided by chance, but in patches.
    fn takes_root(&self, tier: usize, at: Place, home: &[f64; 6], light: f64, luck: f64) -> bool {
        let Place { x, y, z } = at;
        let layer = &LAYERS[tier];
        let mut density = home.iter().zip(&layer.density).fold(0.0, |sum, (home, density)| sum + home * density);
        // whatever follows makes it at most 1.75 times as likely
        if luck > density * 1.75 {
            return false;
        }
        let bias = if home[biome::BLOSSOM] > 0.5 { -0.02 } else { 0.12 };
        let patch = smooth(-0.30, 0.10, self.noise.fbm(x * 0.018 + 50.0, z * 0.018, 3) + bias);
        density *= patch * (1.0 - smooth(95.0, 150.0, y) * 0.8);
        let lit = match tier {
            0 => 1.0,
            1 => 0.35 + 0.65 * light,
            _ => {
                let thicket = smooth(-0.05, 0.3, self.noise.fbm(x * 0.05 + 20.0, z * 0.05, 2));
                (0.15 + 0.85 * light) * (0.25 + 1.5 * thicket)
            }
        };
        luck <= density * lit && luck <= density * (lit * (1.0 - layer.shy * self.open(x, z)))
    }

    /// Picks a kind of tree that likes the place. `which` decides, from 0 to 1.
    fn choose<'a>(
        &self,
        kinds: &[(usize, &'a Species)],
        at: Place,
        home: &[f64; 6],
        light: f64,
        which: f64,
    ) -> Option<(usize, &'a Species)> {
        let damp = self.damp(at);
        let blossom = home[biome::BLOSSOM] > 0.5;
        let liking = |&(i, tree): &(usize, &Species)| {
            let common = home.iter().zip(&tree.home).fold(0.0, |sum, (here, liked)| sum + here * liked);
            if common <= 0.006 || at.y < 0.7 && tree.wet <= 0.7 {
                return 0.0;
            }
            let [grove_x, grove_z] = self.groves[i];
            let grove = self.noise.fbm(at.x * 0.013 + grove_x, at.z * 0.013 + grove_z, 2);
            let liking = common * exp(grove * if blossom { 2.6 } else { 4.2 } + tree.wet * (damp - 0.45) * 3.0);
            if tree.tier == 0 { liking } else { liking * lerp(light, 1.0, tree.shade) }
        };
        let likings: Vec<f64> = kinds.iter().map(liking).collect();
        let sum: f64 = likings.iter().sum();
        if sum < 0.01 {
            return None;
        }
        let mut left = which * sum;
        let chosen = likings.iter().position(|&liking| {
            left -= f64::from(liking as f32);
            left < 0.0
        });
        kinds.get(chosen.unwrap_or(kinds.len() - 1)).copied()
    }

    // ---- everything smaller than a tree

    /// Ferns, shrubs, heath, stones and fallen wood on dry ground, reeds, lilies and cypress knees in the water.
    pub fn cover_ground(&mut self) {
        const STEP: f64 = 2.5;
        const REACH: f64 = 620.0;
        let squares = (2.0 * REACH / STEP) as usize;
        for j in 0..squares {
            for i in 0..squares {
                let x = (i as f64 + self.rand.next()) * STEP - REACH;
                let z = (j as f64 + self.rand.next()) * STEP - REACH;
                let (u, v) = (self.rand.next(), self.rand.next());
                let turn = self.rand.next() * TURN;
                let q = self.rand.next();
                if hypot([x, z]) > REACH {
                    continue;
                }
                let at = self.place(x, z);
                if at.y < 0.55 {
                    self.grow_in_water(at, turn, [u, v, q]);
                } else if self.land.trail_distance(x, z) >= 1.8 {
                    self.grow_on_land(at, turn, [u, v, q]);
                }
            }
        }
    }

    /// Adds something of a random size.
    fn scatter(&mut self, kind: usize, at: Place, [least, more]: [f64; 2], turn: f64, snow: f64) {
        let scale = least + self.rand.next() * more;
        self.add(kind, at, scale, turn, snow, 0.0);
    }

    /// Undergrowth comes in clumps, 0 between them and 1 inside.
    fn clump(&self, x: f64, z: f64) -> f64 {
        smooth(-0.15, 0.35, self.noise.fbm(x * 0.06, z * 0.06 + 30.0, 2))
    }

    fn grow_in_water(&mut self, at: Place, turn: f64, [u, v, q]: [f64; 3]) {
        let Place { x, y, z } = at;
        let swamp = self.land.biomes_at(x, z)[biome::SWAMP];
        let clump = self.clump(x, z);
        if y > -0.75 && y < 0.4 && v < 0.5 * clump + swamp * 0.12 {
            self.scatter(kind::REED, Place { y: y.max(-0.6), ..at }, [0.75, 0.6], turn, self.snow_at(at));
        } else if y < -0.5 && y > -2.4 && u < swamp * 0.34 * clump + 0.02 * clump {
            self.scatter(kind::LILY, Place { y: 0.025, ..at }, [0.7, 0.8], turn, 0.0);
        }
        let room = || self.land.trail_distance(x, z) > 1.9 && self.free(x, z, 0.6, 1.0);
        if y > -0.8 && q < swamp * 0.16 * clump && room() {
            self.scatter(kind::KNEES, at, [0.7, 0.7], turn, 0.0);
            self.claim(x, z, 0.8);
        }
    }

    fn grow_on_land(&mut self, at: Place, turn: f64, [u, v, q]: [f64; 3]) {
        let Place { x, y, z } = at;
        let path = self.land.trail_distance(x, z);
        let [redwood, maple, pine, boreal, swamp, blossom] = self.land.biomes_at(x, z);
        let snow = self.snow_at(at);
        let clump = self.clump(x, z);
        let fern = (redwood * 0.75 + swamp * 0.3 + pine * 0.10 + maple * 0.14) * clump;
        let shrub = maple * 0.12 + pine * 0.06 + blossom * 0.05 + redwood * 0.05;
        let either = |share: f64| usize::from(q >= share);

        if u < fern {
            if self.free(x, z, 0.5, 1.0) {
                self.scatter(kind::FERN + either(0.5), at.sunk(0.03), [0.6, 0.75], turn, snow);
            }
        } else if u < fern + shrub {
            if self.free(x, z, 0.8, 1.0) {
                self.scatter(kind::SHRUB + either(0.5), at.sunk(0.05), [0.6, 0.7], turn, snow);
            }
        } else if v < self.stoniness(at, pine + boreal) {
            let size = 0.25 + pow(self.rand.next(), 3.0) * 1.7;
            if path > 1.5 + size && self.free(x, z, size, 1.0) {
                let (kind, scale) =
                    if q < 0.35 { (kind::BOULDER, size * 0.8) } else { (kind::ROCK + self.rand.below(3), size) };
                self.add(kind, at.sunk(size * 0.18), scale, turn, snow, 0.0);
                self.claim(x, z, size);
            }
        } else if v > 0.9945 && snow < 0.8 && path > 5.0 && self.free(x, z, 2.0, 1.0) {
            self.lay_log(at, turn, snow);
        } else if v > 0.9885
            && snow < 0.8
            && path > 3.0
            && y > 1.0
            && self.free(x, z, 1.1, 1.0)
            && self.land.slope_at(x, z) < 0.5
        {
            self.scatter(kind::STUMP, at.sunk(0.16), [0.7, 0.7], turn, snow);
            self.claim(x, z, 0.9);
        } else if v > 0.980
            && path > 5.0
            && blossom < 0.4
            && swamp < 0.4
            && self.tilt(at, turn, 3.6) < 0.28
            && self.free(x, z, 1.1, 1.0)
        {
            self.scatter(kind::POLE, at.sunk(0.05), [0.7, 0.5], turn, snow);
            self.claim(x, z, 0.8);
        } else if v > 0.965 - 0.05 * clamp01(self.shade[spot(x, z)].into()) && blossom < 0.6 {
            if self.tilt(at, turn, 1.0) < 0.22 && self.free(x, z, 0.35, 1.0) {
                self.scatter(kind::BRANCH + either(0.55), at.sunk(-0.01), [0.7, 0.7], turn, snow);
            }
        } else if u > 1.0 - self.heath(at, pine, boreal, snow) && self.free(x, z, 0.3, 1.0) {
            self.scatter(kind::HEATH, at, [0.85, 0.75], turn, snow);
        }
    }

    /// Share of the places with a stone: more on slopes and by the water.
    fn stoniness(&self, Place { x, y, z }: Place, north: f64) -> f64 {
        let steep = smooth(0.3, 0.9, self.land.slope_at(x, z));
        let shore = smooth(12.0, 2.0, (y - 1.5).abs() * 6.0);
        0.012 + steep * 0.09 + shore * 0.03 + north * 0.012
    }

    /// Share of the places with bilberry and the like.
    fn heath(&self, Place { x, z, .. }: Place, pine: f64, boreal: f64, snow: f64) -> f64 {
        let patch = self.noise.fbm(x * 0.045 + 80.0, z * 0.045, 3) + 0.05;
        (pine * 0.95 + boreal * 0.18 * (1.0 - snow)) * smooth(-0.12, 0.22, patch)
    }

    /// A trunk comes to rest along the slope, not across it.
    fn lay_log(&mut self, at: Place, turn: f64, snow: f64) {
        let scale = 0.7 + self.rand.next() * 0.6;
        let (mut turn, first, mut least) = (turn, turn, 9.0);
        for k in 0..12 {
            let angle = first + f64::from(k) * 0.2618;
            let tilt = self.tilt(at, angle, 3.0 * scale);
            if tilt < least {
                (least, turn) = (tilt, angle);
            }
        }
        if least >= 0.6 {
            return;
        }
        let ground = |l: f64| self.land.height_at(at.x + cos(turn) * l * scale, at.z - sin(turn) * l * scale);
        let lowest = [-3.0, -1.5, 1.5, 3.0].map(ground).into_iter().fold(at.y, f64::min);
        self.add(kind::LOG, Place { y: lowest + 0.07, ..at }, scale, turn, snow, 0.0);
        self.claim(at.x, at.z, 1.6);
    }

    // ---- along the trail

    /// Planks and posts where the trail crosses water, and lanterns all along it.
    pub fn furnish_trail(&mut self) {
        let steps = self.land.trail.len();
        let mut next_lamp = 8;
        for i in 0..steps {
            let (p, n) = (self.land.trail[i], self.land.trail[(i + 1) % steps]);
            let a = atan2(n.x - p.x, n.z - p.z);
            self.land.trail[i].a = a;
            let beside = |by: f64| (p.x + cos(a) * by, p.z - sin(a) * by);
            if p.deck {
                let next_y = if n.deck { n.y } else { p.y };
                for t in [0.0, 0.34, 0.67] {
                    let at = Place { x: lerp(p.x, n.x, t), y: lerp(p.y, next_y, t), z: lerp(p.z, n.z, t) };
                    let turn = a + (self.rand.next() - 0.5) * 0.05;
                    self.add(kind::PLANK, at, 1.0, turn, 0.0, 0.0);
                }
                for side in [-1.05, 1.05].into_iter().filter(|_| i % 3 == 0) {
                    let (x, z) = beside(side);
                    self.add(kind::POST, Place { x, y: p.y - 0.05, z }, 1.0, a, 0.0, 0.0);
                }
            }
            if i >= next_lamp && i + 15 < steps {
                next_lamp = i + if p.deck { 17 } else { 38 };
                let side = if i % 2 == 1 { 1.0 } else { -1.0 };
                let (x, z) = beside(side * if p.deck { 1.15 } else { 1.9 });
                let y = if p.deck { p.y } else { self.land.height_at(x, z) };
                self.add(kind::LAMP, Place { x, y, z }, 1.0, a + if side > 0.0 { PI } else { 0.0 }, 0.0, 0.0);
                self.lamps.push(Lamp { x, y: y + 1.42, z });
            }
        }
    }

    // ---- handing it over

    pub fn count_trees(&self) -> usize {
        self.things.iter().filter(|thing| (thing[7] as usize) < NT).count()
    }

    pub fn finish(self, seed: u32) -> World {
        let nrm = draw_normals(&self.land);
        let trees = self.count_trees();
        let mut cells = sort_into_cells(&self.things, &self.cells);
        for thing in &mut cells.data {
            thing[1] += rim::raised(&self.land.h, thing[0].into(), thing[2].into()) as f32;
        }
        let byte = |x: f64| (x * 255.0) as u8;
        let ba = self.land.biomes.iter().map(|w| [w[0], w[1], w[2], w[3]].map(|w| byte(w.into())));
        let bb = self.land.biomes.iter().zip(&self.shade).zip(&self.land.to_river).map(|((w, &shade), &river)| {
            [w[4].into(), w[5].into(), clamp01(shade.into()), clamp01(1.0 - f64::from(river) / 40.0)].map(byte)
        });
        World {
            seed,
            nrm,
            ba: ba.collect::<Vec<_>>().into_flattened(),
            bb: bb.collect::<Vec<_>>().into_flattened(),
            h: self.land.h,
            sites: self.land.sites,
            trail: self.land.trail,
            lamps: self.lamps,
            glades: self.glades,
            shores: self.shores,
            trees,
            count: self.things.len(),
            cells,
            trail_grid: self.land.trail_grid,
        }
    }
}

/// How far a tree has to stand from the trail. Low crowns keep back from the path.
fn path_clearance(tree: &Species) -> f64 {
    let crown = match tree.kind {
        Kind::Broad if tree.y0 < 0.4 => tree.cr * 0.52,
        Kind::Conifer if tree.start < 0.15 => tree.cr * 0.62,
        _ => 0.0,
    };
    1.5 + tree.r * 2.0 + if tree.tier == 2 { 0.5 } else { f64::max(tree.sp * 0.42, crown) }
}

/// Sorts things by their cell, those of one cell in the order in which they were planted.
fn sort_into_cells(things: &[[f32; 8]], cells: &[u32]) -> Cells {
    let mut start = vec![0; CELLS * CELLS + 1];
    for &cell in cells {
        start[cell as usize + 1] += 1;
    }
    for cell in 0..CELLS * CELLS {
        start[cell + 1] += start[cell];
    }
    let mut next = start.clone();
    let mut data = vec![[0.0; 8]; things.len()];
    for (thing, &cell) in things.iter().zip(cells) {
        let place = &mut next[cell as usize];
        data[*place as usize] = *thing;
        *place += 1;
    }
    Cells { size: CELL_SIZE, n: CELLS, start, data }
}
