//! Shapes the land: which biome lies where, hills, erosion, lake, river and footpath.
use super::grid::Grid;
use super::{BCELL, BIOMES, BN, CELL, HALF, N, Site, TURN, TrailPoint, biome};
use crate::maths::{cos, exp, hypot, pow, round, sin};
use crate::noise::{Noise, Rng, clamp01, lerp, smooth};
use std::f64::consts::{PI, TAU};

/// Biomes in the order in which they lie around the lake.
const RING: [usize; 6] = [biome::BOREAL, biome::REDWOOD, biome::MAPLE, biome::SWAMP, biome::BLOSSOM, biome::BIRCH];

const LAKE_R: f64 = 88.0;
/// Distances to the river and to the trail are only known up to here.
const RIVER_REACH: f64 = 75.0;
const TRAIL_REACH: f64 = 14.0;

/// The finished ground.
pub(super) struct Land {
    pub sites: [Site; 6],
    pub biomes: Vec<[f32; 6]>,
    pub h: Vec<f32>,
    pub river: Vec<[f64; 2]>,
    pub trail: Vec<TrailPoint>,
    pub trail_grid: Grid<usize>,
    /// Distances, on the grid of the biomes.
    pub to_river: Vec<f32>,
    pub to_trail: Vec<f32>,
}

impl Land {
    pub fn height_at(&self, x: f64, z: f64) -> f64 {
        height_at(&self.h, x, z)
    }

    /// Rise over run.
    pub fn slope_at(&self, x: f64, z: f64) -> f64 {
        const STEP: f64 = 1.5;
        let dx = self.height_at(x + STEP, z) - self.height_at(x - STEP, z);
        let dz = self.height_at(x, z + STEP) - self.height_at(x, z - STEP);
        hypot([dx, dz]) / (2.0 * STEP)
    }

    pub fn biomes_at(&self, x: f64, z: f64) -> [f64; 6] {
        biomes_at(&self.biomes, x, z)
    }

    pub fn trail_distance(&self, x: f64, z: f64) -> f64 {
        sample::<BN>(&self.to_trail, BCELL, x, z)
    }
}

// ---- reading maps

/// Reads a square map of the whole land at any place, blending its four nearest points.
fn sample<const SIDE: usize>(map: &[f32], cell: f64, x: f64, z: f64) -> f64 {
    let place = |along: f64| {
        let at = ((along + HALF) / cell).clamp(0.0, SIDE as f64 - 1.001);
        let i = at as usize;
        (i, at - i as f64)
    };
    let ((i, fx), (j, fz)) = (place(x), place(z));
    let row = |j: usize| lerp(map[j * SIDE + i].into(), map[j * SIDE + i + 1].into(), fx);
    lerp(row(j), row(j + 1), fz)
}

pub(super) fn height_at(h: &[f32], x: f64, z: f64) -> f64 {
    sample::<N>(h, CELL, x, z)
}

/// Number of the point nearest to a place, on the grid of the biomes.
pub(super) fn spot(x: f64, z: f64) -> usize {
    let place = |along: f64| round((along + HALF) / BCELL).clamp(0.0, BN as f64 - 1.0) as usize;
    place(z) * BN + place(x)
}

pub(super) fn biomes_at(biomes: &[[f32; 6]], x: f64, z: f64) -> [f64; 6] {
    biomes[spot(x, z)].map(f64::from)
}

pub(super) fn strongest(weights: [f64; 6]) -> usize {
    (1..6).fold(0, |best, b| if weights[b] > weights[best] { b } else { best })
}

/// The step of the trail nearest to a place and the square of its distance, if there is one close by.
pub(super) fn nearest<'a>(
    trail: &'a [TrailPoint],
    grid: &Grid<usize>,
    x: f64,
    z: f64,
) -> Option<(&'a TrailPoint, f64)> {
    grid.around(x, z)
        .map(|&i| (&trail[i], (trail[i].x - x) * (trail[i].x - x) + (trail[i].z - z) * (trail[i].z - z)))
        .filter(|&(_, d2)| d2 < TRAIL_REACH * TRAIL_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Place of a point on a map with `cell` metres between points.
fn along(i: usize, cell: f64) -> f64 {
    i as f64 * cell - HALF
}

// ---- first the biomes and the hills, at half resolution

pub(super) fn place_sites(rand: &mut Rng) -> [Site; 6] {
    let turn = rand.next() * TURN;
    let mut sites = [Site::default(); 6];
    for (k, b) in RING.into_iter().enumerate() {
        let a = turn + k as f64 * PI / 3.0 + (rand.next() - 0.5) * 0.25;
        let r = 325.0 + (rand.next() - 0.5) * 50.0;
        sites[b] = Site { x: cos(a) * r, z: sin(a) * r, a };
    }
    sites
}

/// Weights of the biomes everywhere. Each fades with the distance to its site, along borders bent by noise.
pub(super) fn weigh_biomes(noise: &Noise, sites: &[Site; 6]) -> Vec<[f32; 6]> {
    let weigh = |x: f64, z: f64| {
        let bent_x = x + noise.fbm(x * 0.006, z * 0.006, 4) * 95.0;
        let bent_z = z + noise.fbm(x * 0.006 + 40.0, z * 0.006 + 9.0, 4) * 95.0;
        let near = sites.map(|s| exp(-hypot([bent_x - s.x, bent_z - s.z]) / 17.0) as f32);
        let sum: f64 = near.iter().copied().map(f64::from).sum();
        near.map(|w| (f64::from(w) / sum) as f32)
    };
    (0..BN * BN).map(|k| weigh(along(k % BN, BCELL), along(k / BN, BCELL))).collect()
}

/// Hills and valleys as each biome likes them, and mountains around the edge.
pub(super) fn raise_hills(noise: &Noise, biomes: &[[f32; 6]]) -> Vec<f32> {
    let height = |(k, weights): (usize, &[f32; 6])| {
        let (x, z) = (along(k % BN, BCELL), along(k / BN, BCELL));
        let (mut base, mut amp) = (0.0, 0.0);
        for (&weight, biome) in weights.iter().zip(&BIOMES) {
            base += f64::from(weight) * biome.base;
            amp += f64::from(weight) * biome.amp;
        }
        let hills = noise.fbm(x * 0.0065, z * 0.0065, 5) * 1.5 + (noise.ridge(x * 0.005, z * 0.005, 4) - 0.45) * 0.9;
        let rim = smooth(500.0, 760.0, hypot([x, z]) + noise.fbm(x * 0.004, z * 0.004, 3) * 90.0);
        let mountains =
            if rim > 0.0 { rim * (38.0 + pow(noise.ridge(x * 0.0031 + 5.0, z * 0.0031, 5), 1.5) * 185.0) } else { 0.0 };
        (base + amp * hills + mountains) as f32
    };
    biomes.iter().enumerate().map(height).collect()
}

// ---- erosion

/// Sends raindrops downhill. Each picks up soil while it is fast and drops it when it slows down.
pub(super) fn erode(h: &mut [f32], rand: &mut Rng, drops: usize) {
    let brush = Brush::new();
    for _ in 0..drops {
        roll(h, rand, &brush);
    }
}

/// A round brush of five by five points that wears the ground away around a drop.
struct Brush([[f64; 5]; 5]);

impl Brush {
    /// Points from the middle to the edge.
    const REACH: usize = 2;

    fn new() -> Self {
        let weight = |i: usize| i as f64 - Self::REACH as f64;
        let raw: [[f64; 5]; 5] =
            std::array::from_fn(|y| std::array::from_fn(|x| 1.0 - hypot([weight(x), weight(y)]) / 3.0));
        let sum = raw.iter().flatten().fold(0.0, |sum, w| sum + w);
        Brush(raw.map(|row| row.map(|w| w / sum)))
    }

    /// Takes `amount` of soil away around point `k`.
    fn wear(&self, h: &mut [f32], k: usize, amount: f64) {
        let mut start = k - Self::REACH * (BN + 1);
        for row in &self.0 {
            for (h, weight) in h[start..start + 5].iter_mut().zip(row) {
                *h = (f64::from(*h) - amount * weight) as f32;
            }
            start += BN;
        }
    }
}

/// Four neighbouring points of the map and how much a place between them has of each.
struct Patch {
    k: usize,
    u: f64,
    v: f64,
}

impl Patch {
    fn new(x: f64, y: f64) -> Self {
        let (i, j) = (x as usize, y as usize);
        Patch { k: j * BN + i, u: x - i as f64, v: y - j as f64 }
    }

    fn corners(&self, h: &[f32]) -> [f64; 4] {
        let (top, bottom) = (&h[self.k..self.k + 2], &h[self.k + BN..self.k + BN + 2]);
        [top[0].into(), top[1].into(), bottom[0].into(), bottom[1].into()]
    }

    fn height(&self, [a, b, c, d]: [f64; 4]) -> f64 {
        let (u, v) = (self.u, self.v);
        a * (1.0 - u) * (1.0 - v) + b * u * (1.0 - v) + c * (1.0 - u) * v + d * u * v
    }

    /// Which way is uphill, and how steep.
    fn slope(&self, [a, b, c, d]: [f64; 4]) -> (f64, f64) {
        let (u, v) = (self.u, self.v);
        ((b - a) * (1.0 - v) + (d - c) * v, (c - a) * (1.0 - u) + (d - b) * u)
    }

    fn drop_soil(&self, h: &mut [f32], amount: f64) {
        let (u, v) = (self.u, self.v);
        let mut add = |k: usize, soil: f64| h[k] = (f64::from(h[k]) + soil) as f32;
        add(self.k, amount * (1.0 - u) * (1.0 - v));
        add(self.k + 1, amount * u * (1.0 - v));
        add(self.k + BN, amount * (1.0 - u) * v);
        add(self.k + BN + 1, amount * u * v);
    }
}

/// One drop from where it falls to where it ends.
fn roll(h: &mut [f32], rand: &mut Rng, brush: &Brush) {
    const MARGIN: f64 = 3.0;
    const FAR: f64 = BN as f64 - MARGIN - 2.0;
    let room = BN as f64 - 2.0 * MARGIN - 3.0;
    let mut x = MARGIN + 1.0 + rand.next() * room;
    let mut y = MARGIN + 1.0 + rand.next() * room;
    let (mut dx, mut dy) = (0.0, 0.0);
    let (mut speed, mut water, mut soil) = (1.0, 1.0, 0.0);
    for _ in 0..34 {
        let here = Patch::new(x, y);
        let corners = here.corners(h);
        let (up_x, up_y) = here.slope(corners);
        dx = dx * 0.08 - up_x * 0.92;
        dy = dy * 0.08 - up_y * 0.92;
        let length = hypot([dx, dy]);
        if length < 1e-6 {
            break;
        }
        dx /= length;
        dy /= length;
        x += dx;
        y += dy;
        if x <= MARGIN || x >= FAR || y <= MARGIN || y >= FAR {
            break;
        }
        let next = Patch::new(x, y);
        let climb = next.height(next.corners(h)) - here.height(corners);
        let capacity = (-climb * speed * water * 3.2).max(0.02);
        if soil > capacity || climb > 0.0 {
            // uphill it fills the hollow behind it, on the flat it lets go of what it cannot carry
            let drop = if climb > 0.0 { climb.min(soil) } else { (soil - capacity) * 0.3 };
            soil -= drop;
            here.drop_soil(h, drop);
        } else {
            let worn = ((capacity - soil) * 0.3).min(-climb);
            brush.wear(h, here.k, worn);
            soil += worn;
        }
        speed = f64::sqrt((speed * speed - climb).max(0.0));
        water *= 0.985;
    }
}

// ---- lake, river and trail at full resolution

impl Land {
    pub fn new(noise: &Noise, rand: &mut Rng, sites: [Site; 6], biomes: Vec<[f32; 6]>, rough: &[f32]) -> Self {
        let river = lay_river(&sites);
        let path = lay_trail(&sites, rand);
        let to_river = distances(&river, RIVER_REACH);
        let to_trail = distances(&path, TRAIL_REACH);
        let h = raise_land(noise, rough, &biomes, &to_river);
        let mut trail_grid = Grid::new(TRAIL_REACH);
        for (i, &[x, z]) in path.iter().enumerate() {
            trail_grid.insert(x, z, i);
        }
        let trail = path.iter().map(|&[x, z]| TrailPoint { x, z, ..TrailPoint::default() }).collect();
        let mut land = Land { sites, biomes, h, river, trail, trail_grid, to_river, to_trail };
        land.level_trail();
        land.build_boardwalk();
        land
    }

    /// Evens out the footpath and the ground beside it.
    fn level_trail(&mut self) {
        let raw: Vec<f64> = self.trail.iter().map(|p| self.height_at(p.x, p.z)).collect();
        for (i, p) in self.trail.iter_mut().enumerate() {
            p.y = around(&raw, i, 14).sum::<f64>() / 29.0;
        }
        for k in 0..N * N {
            let (x, z) = (along(k % N, CELL), along(k / N, CELL));
            let distance = self.trail_distance(x, z);
            if distance > 9.0 {
                continue;
            }
            if let Some((p, _)) = nearest(&self.trail, &self.trail_grid, x, z)
                && p.y >= 1.0
            {
                let share = smooth(8.0, 2.2, distance) * smooth(0.9, 1.6, p.y);
                self.h[k] = lerp(self.h[k].into(), p.y, share) as f32;
            }
        }
        for i in 0..self.trail.len() {
            self.trail[i].g = self.height_at(self.trail[i].x, self.trail[i].z);
        }
    }

    /// Raises the path on planks where it would be under water.
    fn build_boardwalk(&mut self) {
        let ground: Vec<f64> = self.trail.iter().map(|p| p.g).collect();
        for (i, p) in self.trail.iter_mut().enumerate() {
            p.deck = around(&ground, i, 3).any(|g| g < 0.62);
            p.y = if p.deck { f64::max(1.05, p.g + 0.1) } else { p.g };
        }
        for _ in 0..3 {
            let raw: Vec<f64> = self.trail.iter().map(|p| p.y).collect();
            for (i, p) in self.trail.iter_mut().enumerate().filter(|(_, p)| p.deck) {
                p.y = f64::max(around(&raw, i, 4).sum::<f64>() / 9.0, p.g + 0.06);
            }
        }
    }
}

/// The values up to `reach` steps before and after step `i` of a loop.
fn around(values: &[f64], i: usize, reach: usize) -> impl Iterator<Item = f64> {
    let n = values.len();
    (0..=2 * reach).map(move |k| values[(i + k + n - reach) % n])
}

/// Down from the hills behind the swamp, past its heart and into the lake.
fn lay_river(sites: &[Site; 6]) -> Vec<[f64; 2]> {
    let swamp = sites[biome::SWAMP];
    let out = |turn: f64, r: f64| [cos(swamp.a + turn) * r, sin(swamp.a + turn) * r];
    let [side_x, side_z] = out(1.57, 34.0);
    let bends = [
        [0.0, 0.0],
        out(0.35, 120.0),
        out(0.1, 215.0),
        [swamp.x + side_x, swamp.z + side_z],
        out(-0.06, 450.0),
        out(0.05, 560.0),
    ];
    // the curve starts and ends in a point of its own, so the outermost ones stand in for their missing neighbours
    let bend = |i: usize| bends[i.saturating_sub(1).min(bends.len() - 1)];
    curve((0..bends.len() - 1).map(|i| [bend(i), bend(i + 1), bend(i + 2), bend(i + 3)]), 2.0)
}

/// A loop around the lake through the heart of every biome.
fn lay_trail(sites: &[Site; 6], rand: &mut Rng) -> Vec<[f64; 2]> {
    let mut bends = Vec::new();
    for (k, b) in RING.into_iter().enumerate() {
        let (from, to) = (sites[b].a, sites[RING[(k + 1) % 6]].a);
        let to = if to < from { to + TAU } else { to };
        bends.push([sites[b].x, sites[b].z]);
        for t in [0.33, 0.67] {
            let a = lerp(from, to, t);
            let r = 305.0 + (rand.next() - 0.5) * 95.0;
            bends.push([cos(a) * r, sin(a) * r]);
        }
    }
    let n = bends.len();
    curve((0..n).map(|i| [bends[(i + n - 1) % n], bends[i], bends[(i + 1) % n], bends[(i + 2) % n]]), 1.0)
}

/// A smooth line of points about `step` apart. Each stretch runs between the middle two of its four bends.
fn curve(stretches: impl Iterator<Item = [[f64; 2]; 4]>, step: f64) -> Vec<[f64; 2]> {
    const PARTS: usize = 400;
    let mut line: Vec<[f64; 2]> = Vec::new();
    for bends in stretches {
        for k in 0..PARTS {
            let t = k as f64 / PARTS as f64;
            let p = [0, 1].map(|axis| catmull_rom(bends.map(|bend| bend[axis]), t));
            if line.last().is_none_or(|last| hypot([p[0] - last[0], p[1] - last[1]]) >= step) {
                line.push(p);
            }
        }
    }
    line
}

/// A smooth curve through b (at 0) and c (at 1) that also heeds the values before and after.
fn catmull_rom([a, b, c, d]: [f64; 4], t: f64) -> f64 {
    b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
}

/// Distance to a line from every point on the grid of the biomes, up to `reach`.
fn distances(line: &[[f64; 2]], reach: f64) -> Vec<f32> {
    let mut map = vec![reach as f32; BN * BN];
    let r = (reach / BCELL).ceil();
    let span = |at: f64| {
        let middle = round((at + HALF) / BCELL);
        (middle - r).max(0.0) as usize..=(middle + r).min(BN as f64 - 1.0) as usize
    };
    for &[x, z] in line {
        for j in span(z) {
            for i in span(x) {
                let d = hypot([along(i, BCELL) - x, along(j, BCELL) - z]);
                let nearest = &mut map[j * BN + i];
                if d < f64::from(*nearest) {
                    *nearest = d as f32;
                }
            }
        }
    }
    map
}

/// The eroded hills at full resolution, with small bumps, and with swamp, river and lake carved into them.
fn raise_land(noise: &Noise, rough: &[f32], biomes: &[[f32; 6]], to_river: &[f32]) -> Vec<f32> {
    let hills = widen(rough);
    let swamp: Vec<f32> = biomes.iter().map(|weights| weights[biome::SWAMP]).collect();
    let height = |k: usize| {
        let (column, (row, t)) = (k % N, halve(k / N));
        let (x, z) = (along(column, CELL), along(k / N, CELL));
        let hill = catmull_rom([row - 1, row, row + 1, row + 2].map(|row| hills[row * N + column]), t);
        let mut y = hill + noise.fbm(x * 0.07, z * 0.07, 3) * 0.9;

        // the swamp ends where the mountains begin
        let r = hypot([x, z]);
        let inside = 1.0 - smooth(470.0, 560.0, r);
        let wet = if inside > 0.0 { smooth(0.35, 0.95, sample::<BN>(&swamp, BCELL, x, z)) * inside } else { 0.0 };
        if wet > 0.0 {
            let bog = 0.35 + noise.fbm(x * 0.045 + 7.0, z * 0.045, 4) * 2.3;
            y = lerp(y, bog, wet);
        }

        // noise bends the banks and the shore by metres, which makes no difference far away from them
        let mut d = sample::<BN>(to_river, BCELL, x, z);
        if d < RIVER_REACH {
            d += noise.fbm(x * 0.03, z * 0.03, 2) * 9.0;
        }
        y = lerp(-2.6 + smooth(3.0, 14.0, d) * 3.2, y, smooth(9.0, 68.0, d));

        let mut from_lake = r;
        if r < LAKE_R + 160.0 {
            from_lake += noise.fbm(x * 0.012 + 3.0, z * 0.012, 4) * 62.0;
        }
        let bed = lerp(-8.0, 0.9, smooth(LAKE_R * 0.35, LAKE_R, from_lake));
        lerp(bed, y, smooth(LAKE_R * 0.9, LAKE_R + 95.0, from_lake)) as f32
    };
    (0..N * N).map(height).collect()
}

/// Brings the rows of a map from half to full resolution, with curves instead of straight lines, so that the grid never
/// shows.
fn widen(map: &[f32]) -> Vec<f64> {
    let point = |k: usize| {
        let (row, (i, t)) = (&map[k / N * BN..], halve(k % N));
        catmull_rom([row[i - 1], row[i], row[i + 1], row[i + 2]].map(f64::from), t)
    };
    (0..BN * N).map(point).collect()
}

/// The place of a point of the full grid on that of half the resolution: the point before it and how far it is past
/// that. At the edges it moves inwards to leave room for a curve, which needs one more point on either side.
fn halve(i: usize) -> (usize, f64) {
    let at = (i as f64 * CELL / BCELL).clamp(1.0, BN as f64 - 3.0);
    (at as usize, at.fract())
}

/// Normals (x and z around the middle of a byte) and, third, how near the trail is.
pub(super) fn draw_normals(land: &Land) -> Vec<u8> {
    let byte = |x: f64| (x * 255.0) as u8;
    let pixel = |k: usize| {
        let (i, j) = (k % N, k / N);
        let at = |i: usize, j: usize| f64::from(land.h[j * N + i]);
        let nx = (at(i.saturating_sub(1), j) - at((i + 1).min(N - 1), j)) / (2.0 * CELL);
        let nz = (at(i, j.saturating_sub(1)) - at(i, (j + 1).min(N - 1))) / (2.0 * CELL);
        let q = 1.0 / hypot([nx, 1.0, nz]);
        let path = clamp01(1.0 - land.trail_distance(along(i, CELL), along(j, CELL)) / 8.0);
        [byte(nx * q * 0.5 + 0.5), byte(nz * q * 0.5 + 0.5), byte(path), 255]
    };
    (0..N * N).map(pixel).collect::<Vec<_>>().into_flattened()
}
