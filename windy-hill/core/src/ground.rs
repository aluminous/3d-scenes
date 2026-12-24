//! The ground, cut in blocks so that what is behind us costs nothing.

use crate::camera::Frustum;
use crate::geometry::{finish, Mesh};
use crate::isles;
use crate::land::*;
use crate::math::*;
use std::ops::Range;

/// A box, from its lower to its upper corner, and what is in it.
pub struct Block<T> {
    pub bounds: [V3; 2],
    pub part: T,
}

/// The bounds of nothing at all.
pub const NOTHING: [V3; 2] = [[1e9; 3], [-1e9; 3]];

/// Metres from a box to a point.
fn gap([lo, hi]: [V3; 2], p: V3) -> f64 {
    len(std::array::from_fn(|i| (lo[i] - p[i]).max(p[i] - hi[i]).max(0.)))
}

/// Those blocks that can be seen, the nearest first: they hide much of the others.
pub fn in_sight<'a, T>(blocks: &'a [Block<T>], frustum: &Frustum, from: V3) -> Vec<&'a Block<T>> {
    let mut seen: Vec<_> =
        blocks.iter().filter(|b| frustum.block(b.bounds)).map(|b| (gap(b.bounds, from), b)).collect();
    seen.sort_by(|a, b| a.0.total_cmp(&b.0));
    seen.into_iter().map(|(_, b)| b).collect()
}

/// Makes a box hold one more point.
pub fn widen(b: &mut [V3; 2], p: V3) {
    for i in 0..3 {
        b[0][i] = b[0][i].min(p[i]);
        b[1][i] = b[1][i].max(p[i]);
    }
}

/// Cells along the side of a block of the detailed ground, and blocks along the side of all of it.
const CELLS: usize = 32;
const SIDE: usize = HN / CELLS;
/// A block comes in this many levels, each with half as many cells along its side as the one before.
const LEVELS: usize = 5;
/// How far a level may stray from the finest one, in pixels of the page.
const STRAY: f64 = 0.5;

/// The detailed ground: a grid of corners, whose heights the shader knows, and blocks of triangles between them.
pub struct Hill {
    tiles: Vec<Tile>,
    /// Triangles, counted from the first corner of their block.
    pub index: Vec<u16>,
}

struct Tile {
    bounds: [V3; 2],
    /// The number of its first corner.
    corner: i32,
    /// Its triangles on every level, and how many metres that level strays from the finest one.
    levels: [(Range<u32>, f64); LEVELS],
}

/// Some triangles of the detailed ground, counted from a corner. The shader learns from `block` which one it is, and how coarse the
/// blocks beside it are.
pub struct Piece {
    pub triangles: Range<u32>,
    pub corner: i32,
    pub block: u32,
}

impl Hill {
    pub fn new(land: &Land) -> Self {
        let mut index = Vec::new();
        // most blocks have the same triangles
        let whole: [Range<u32>; LEVELS] = std::array::from_fn(|l| triangles(1 << l, &mut index, |_, _| true));
        let tile = |b: usize| {
            let (i, j) = (b % SIDE * CELLS, b / SIDE * CELLS);
            let height = |x: usize, z: usize| f64::from(land.heights[(j + z) * (HN + 1) + i + x]);
            let place = |k: usize| k as f64 / HN as f64 * 2. * HALF - HALF;
            let all = || (0..=CELLS).flat_map(|z| (0..=CELLS).map(move |x| (x, z)));
            let dry: Vec<_> = all().map(|(x, z)| !flooded(place(i + x), height(x, z), place(j + z))).collect();
            let is_dry = |(x, z): (usize, usize)| dry[z * (CELLS + 1) + x];
            let mut bounds = NOTHING;
            for (x, z) in all().filter(|&p| is_dry(p)) {
                widen(&mut bounds, [place(i + x), height(x, z), place(j + z)]);
            }
            let levels = std::array::from_fn(|l| {
                let part = if dry.iter().all(|d| *d) {
                    whole[l].clone()
                } else {
                    let step = 1 << l;
                    let corners =
                        |x: usize, z: usize| (z..=z + step).flat_map(move |z| (x..=x + step).map(move |x| (x, z)));
                    triangles(step, &mut index, |x, z| corners(x, z).any(is_dry))
                };
                let stray = |(x, z): (usize, usize)| (height(x, z) - coarse(height, 1 << l, x, z)).abs();
                (part, all().filter(|&p| is_dry(p)).map(stray).fold(0., f64::max))
            });
            Tile { bounds, corner: (j * (HN + 1) + i) as i32, levels }
        };
        let tiles = (0..SIDE * SIDE).map(tile).collect();
        Self { tiles, index }
    }

    /// What can be seen of it, the nearest first: it hides much of the rest. `pixel`: the angle of one.
    pub fn in_sight(&self, frustum: &Frustum, from: V3, pixel: f64) -> Vec<Piece> {
        let away: Vec<_> = self.tiles.iter().map(|t| gap(t.bounds, from)).collect();
        let fits = |t: &Tile, away: f64| t.levels.iter().rposition(|(_, stray)| *stray <= STRAY * pixel * away);
        let levels: Vec<_> = self.tiles.iter().zip(&away).map(|(t, a)| fits(t, *a).unwrap_or(0)).collect();
        let mut seen: Vec<_> = (0..self.tiles.len()).filter(|&b| frustum.block(self.tiles[b].bounds)).collect();
        seen.sort_by(|a, b| away[*a].total_cmp(&away[*b]));
        let piece = |b: usize| {
            let t = &self.tiles[b];
            let (x, z) = (b % SIDE, b / SIDE);
            // to the west, east, north and south
            let beside = [(x > 0, 1), (x + 1 < SIDE, !0), (z > 0, SIDE), (z + 1 < SIDE, SIDE.wrapping_neg())];
            let level = |(there, off): (bool, usize)| if there { levels[b.wrapping_sub(off)] as u32 } else { 0 };
            let block = beside.into_iter().enumerate().fold(b as u32, |all, (i, n)| all | level(n) << (8 + 3 * i));
            Piece { triangles: t.levels[levels[b]].0.clone(), corner: t.corner, block }
        };
        seen.into_iter().map(piece).filter(|p| !p.triangles.is_empty()).collect()
    }
}

/// Ground that is never seen, because the sea or the tarn lies over it.
fn flooded(x: f64, y: f64, z: f64) -> bool {
    x > 250. && hypot(x, z) > 300. && y < SEA - 0.1 || tarn(x, z) < -0.5 && y < TARN.y - 0.1
}

/// Adds the triangles of a block whose cells are `step` wide to `index`, those of the wanted cells only.
fn triangles(step: usize, index: &mut Vec<u16>, wanted: impl Fn(usize, usize) -> bool) -> Range<u32> {
    let first = index.len() as u32;
    let at = |x: usize, z: usize| (z * (HN + 1) + x) as u16;
    for (x, z) in (0..CELLS).step_by(step).flat_map(|z| (0..CELLS).step_by(step).map(move |x| (x, z))) {
        if wanted(x, z) {
            let [a, b, c, d] = [at(x, z), at(x + step, z), at(x, z + step), at(x + step, z + step)];
            index.extend([a, c, b, b, c, d]);
        }
    }
    first..index.len() as u32
}

/// Height of a corner of the grid on triangles that are `step` wide.
fn coarse(height: impl Fn(usize, usize) -> f64, step: usize, x: usize, z: usize) -> f64 {
    let (i, j) = ((x / step).min(CELLS / step - 1) * step, (z / step).min(CELLS / step - 1) * step);
    let (u, v) = ((x - i) as f64 / step as f64, (z - j) as f64 / step as f64);
    let [b, c] = [height(i + step, j), height(i, j + step)];
    if u + v < 1. {
        let a = height(i, j);
        a + u * (b - a) + v * (c - a)
    } else {
        let d = height(i + step, j + step);
        d + (1. - u) * (c - d) + (1. - v) * (b - d)
    }
}

/// The country beyond: rings that widen with distance, in blocks of bearing and range. The first rings run in under the hill on
/// the side of the cliff; there they are the sea. Seven numbers to a corner: place, normal, height above the sea.
pub fn plain(land: &Land) -> (Mesh, Vec<Block<Range<u32>>>) {
    const AROUND: usize = 720;
    const INNER: usize = 19;
    const RINGS: usize = INNER + 228;
    const WIDE: usize = 30;
    let mut points = Vec::with_capacity((RINGS + 1) * AROUND);
    let mut above = Vec::with_capacity(points.capacity());
    for k in 0..=RINGS {
        let out = (k as f64 - INNER as f64) / (RINGS - INNER) as f64;
        let r = if k < INNER { 290. + k as f64 * 5. } else { 385. * (36000f64 / 385.).powf(out.powf(1.10)) };
        for s in 0..AROUND {
            let (sin, cos) = ((s as f64 + (k % 2) as f64 * 0.5) / AROUND as f64 * TAU).sin_cos();
            let (x, z) = (cos * r, sin * r);
            let far = x.abs().max(z.abs());
            let mut y = if far < HALF {
                if x > 250. && (far < HALF - 13. || land.height(x, z) < SEA + 2.) {
                    // the land's own map ends at the surface
                    raw(x, z).min(SEA)
                } else {
                    land.height(x, z)
                }
            } else if k < INNER {
                0.
            } else {
                raw(x, z)
            };
            if isles::there(x, z) {
                y = y.min(SEA - 3.);
            }
            above.push((y - SEA) as f32);
            y = y.max(SEA);
            // tucked in under the detailed ground
            if far < HALF + 3. && y > SEA {
                y -= if far > HALF - 11. { 0.32 } else { 1.6 };
            }
            points.push([x, y, z].map(|v| f64::from(v as f32)));
        }
    }
    let (mut index, mut blocks) = (Vec::new(), Vec::new());
    let (mut from, mut rings) = (0, INNER);
    while from < RINGS {
        for first in (0..AROUND).step_by(WIDE) {
            let start = index.len() as u32;
            let mut bounds = NOTHING;
            for (k, s) in (from..from + rings).flat_map(|k| (first..first + WIDE).map(move |s| (k, s))) {
                if k < INNER && ((s as f64 + 0.5) / AROUND as f64 * TAU).cos() * 385. < 250. {
                    continue;
                }
                let (a, b) = (k * AROUND + s, k * AROUND + (s + 1) % AROUND);
                let (c, d) = (a + AROUND, b + AROUND);
                index.extend([a, b, c, b, d, c].map(|i| i as u32));
                for i in [a, b, c, d] {
                    widen(&mut bounds, points[i]);
                }
            }
            if index.len() as u32 > start {
                blocks.push(Block { bounds, part: start..index.len() as u32 });
            }
        }
        (from, rings) = (from + rings, 38);
    }
    (finish(&points, index, &above), blocks)
}
