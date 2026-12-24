//! The ground, cut in blocks so that what is behind us costs nothing, and what grows on it: grass, flowers and paving, in tiles
//! whose every blade is worked out from its number (`tiles.wgsl`).

use crate::camera::Frustum;
use crate::flowers;
use crate::geometry::{finish, Mesh};
use crate::land::*;
use crate::math::*;
use std::ops::Range;

/// A box, from its lower to its upper corner, and what is in it.
pub struct Block<T> {
    pub bounds: [V3; 2],
    pub part: T,
}

const NOTHING: [V3; 2] = [[1e9; 3], [-1e9; 3]];

/// Makes a box hold one more point.
pub fn widen(b: &mut [V3; 2], p: V3) {
    for i in 0..3 {
        b[0][i] = b[0][i].min(p[i]);
        b[1][i] = b[1][i].max(p[i]);
    }
}

/// Cells along the side of a block of the detailed ground.
const CELLS: usize = 32;

/// The triangles of one block, counted from its first corner. All blocks share them.
pub fn hill_index() -> Vec<u16> {
    let row = HN as u16 + 1;
    let cell = |k: usize| {
        let a = (k / CELLS) as u16 * row + (k % CELLS) as u16;
        [a, a + row, a + 1, a + 1, a + row, a + row + 1]
    };
    (0..CELLS * CELLS).flat_map(cell).collect()
}

/// The blocks of the detailed ground: the number of the first corner of each.
pub fn hill_blocks(land: &Land) -> Vec<Block<i32>> {
    let side = HN / CELLS;
    let place = |k: usize| k as f64 / HN as f64 * 2. * HALF - HALF;
    let block = |b: usize| {
        let (i, j) = (b % side * CELLS, b / side * CELLS);
        let mut bounds = NOTHING;
        for (z, x) in (j..=j + CELLS).flat_map(|z| (i..=i + CELLS).map(move |x| (z, x))) {
            widen(&mut bounds, [place(x), f64::from(land.heights[z * (HN + 1) + x]), place(z)]);
        }
        Block { bounds, part: (j * (HN + 1) + i) as i32 }
    };
    (0..side * side).map(block).collect()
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
                    SEA
                } else {
                    land.height(x, z)
                }
            } else if k < INNER {
                0.
            } else {
                raw(x, z)
            };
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

/// One ring of tiles round the camera.
struct Ring {
    /// Metres along the side of a tile, and from and to what distance it is drawn.
    size: f64,
    from: f64,
    to: f64,
    /// Half width and height of a blade, how many joints it has.
    width: f64,
    height: f64,
    joints: u32,
    /// How many to a tile.
    count: u32,
}

const fn ring(size: f64, [from, to]: [f64; 2], [width, height]: [f64; 2], joints: u32, count: u32) -> Ring {
    Ring { size, from, to, width, height, joints, count }
}

#[rustfmt::skip]
const GRASS: [Ring; 5] = [
    ring(3., [0., 8.], [0.0075, 0.40], 4, 2300), ring(7., [8., 24.], [0.013, 0.44], 3, 3700), ring(17., [24., 62.], [0.030, 0.50], 2, 5200),
    ring(42., [62., 155.], [0.075, 0.62], 2, 7600), ring(95., [155., 290.], [0.19, 0.85], 1, 8200),
];
const SLAB: [Ring; 1] = [ring(4., [0., 40.], [1., 1.], 1, 50)];
const TURF: [Ring; 1] = [ring(3., [0., 19.], [0.0042, 0.1], 2, 2700)];
const FLOWER: [Ring; 2] =
    [ring(flowers::SQUARE, [0., 30.], [0.026, 1.], 1, 220), ring(32., [30., 150.], [0.055, 1.], 1, 420)];
const WEED: [Ring; 1] = [ring(4., [0., 17.], [1., 1.], 1, 190)];

/// The same as `Tile` in `tiles.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Tile {
    tile: [i32; 4],
    lod: [f32; 4],
    lod2: [f32; 4],
}

/// The most that grow in one tile: the first instance of a draw carries the number of its tile above these bits.
const NUMBER_BITS: u32 = 14;

/// A tile to be drawn: how many corners each thing in it has, and which instances.
pub struct Sown {
    pub corners: u32,
    pub instances: Range<u32>,
}

/// The tiles of one frame.
#[derive(Default)]
pub struct Crops {
    pub tiles: Vec<Tile>,
    pub grass: Vec<Sown>,
    pub slab: Vec<Sown>,
    pub turf: Vec<Sown>,
    pub flower: Vec<Sown>,
    pub weed: Vec<Sown>,
}

/// Which squares of four metres the paths cross.
pub struct Paved(Vec<bool>);

impl Paved {
    const SIDE: usize = 201;

    fn square(v: f64) -> usize {
        clamp(((v + 402.) / 4.).floor(), 0., Self::SIDE as f64 - 1.) as usize
    }

    pub fn new(paths: &Paths) -> Self {
        let mut paved = vec![false; Self::SIDE * Self::SIDE];
        for p in &paths.points {
            for (i, j) in [-2.4, 0., 2.4].iter().flat_map(|i| [-2.4, 0., 2.4].map(|j| (*i, j))) {
                paved[Self::square(p[1] + j) * Self::SIDE + Self::square(p[0] + i)] = true;
            }
        }
        Self(paved)
    }

    /// Does a path cross the square of this size that begins here?
    fn crosses(&self, x: f64, z: f64, size: f64) -> bool {
        let across = |v: f64| Self::square(v)..=Self::square(v + size - 0.1);
        across(z).any(|j| across(x).any(|i| self.0[j * Self::SIDE + i]))
    }
}

impl Crops {
    /// Sows what can be seen from here. `blades`: share of the grass that is drawn.
    pub fn sow(&mut self, land: &Land, paved: &Paved, frustum: &Frustum, eye: V3, blades: f64) {
        self.tiles.clear();
        let mut sow = |rings: &[Ring],
                       corners: fn(u32) -> u32,
                       share: f64,
                       only: &dyn Fn(f64, f64, f64) -> bool,
                       out: &mut Vec<Sown>| {
            out.clear();
            for (level, ring) in rings.iter().enumerate() {
                each_tile(land, frustum, eye, ring, &mut |i, j| {
                    let (x, z) = (f64::from(i) * ring.size, f64::from(j) * ring.size);
                    if !only(x, z, ring.size) {
                        return;
                    }
                    // the poppies stand closer than that
                    let count =
                        if level == 0 && ring.size == flowers::SQUARE { flowers::sown(i, j) } else { ring.count };
                    let first = (self.tiles.len() as u32) << NUMBER_BITS;
                    let count = round(f64::from(count) * share) as u32;
                    out.push(Sown { corners: corners(ring.joints), instances: first..first + count });
                    let width = ring.width / share.min(1.).sqrt();
                    self.tiles.push(Tile {
                        tile: [i, j, level as i32, 0],
                        lod: [ring.size, ring.from, ring.to, width].map(|v| v as f32),
                        lod2: [ring.height as f32, ring.joints as f32, 0., 0.],
                    });
                });
            }
        };
        let blade = |joints: u32| joints * 2 + 1;
        let anywhere = |_: f64, _: f64, _: f64| true;
        let on_path = |x: f64, z: f64, size: f64| paved.crosses(x, z, size);
        sow(&GRASS, blade, blades, &anywhere, &mut self.grass);
        sow(&SLAB, |_| 336, 1., &on_path, &mut self.slab);
        sow(&TURF, blade, blades, &on_path, &mut self.turf);
        sow(&FLOWER, |_| 6, 1., &anywhere, &mut self.flower);
        sow(&WEED, |_| 72, 1., &anywhere, &mut self.weed);
    }
}

/// Calls `f` for every tile of a ring that can be seen.
fn each_tile(land: &Land, frustum: &Frustum, eye: V3, ring: &Ring, f: &mut dyn FnMut(i32, i32)) {
    let (s, reach) = (ring.size, ring.to * 1.2);
    let range = |c: f64| ((c - reach) / s).floor() as i32..=((c + reach) / s).floor() as i32;
    // distance to the near and to the far side of a stretch
    let near = |lo: f64, hi: f64, c: f64| (lo - c).max(c - hi).max(0.);
    let far = |lo: f64, hi: f64, c: f64| (lo - c).abs().max((hi - c).abs());
    let square = |x: f64, y: f64, z: f64| x * x + y * y + z * z;
    for j in range(eye[2]) {
        for i in range(eye[0]) {
            let (x, z) = (f64::from(i) * s, f64::from(j) * s);
            if x > HALF || z > HALF || x + s < -HALF || z + s < -HALF {
                continue;
            }
            let (dx, dz) = (near(x, x + s, eye[0]), near(z, z + s, eye[2]));
            if square(dx, 0., dz) > reach * reach {
                continue;
            }
            let corners =
                [[0., 0.], [s, 0.], [0., s], [s, s], [s / 2., s / 2.]].map(|[a, b]| land.height(x + a, z + b));
            let lo = corners.iter().fold(f64::MAX, |a, &b| a.min(b)) - s * 0.12 - 1.;
            let hi = corners.iter().fold(f64::MIN, |a, &b| a.max(b)) + s * 0.12 + 2.;
            if square(dx, (eye[1] - hi).max(0.), dz) > reach * reach {
                continue;
            }
            let farthest = square(far(x, x + s, eye[0]), far(lo, hi, eye[1]), far(z, z + s, eye[2]));
            if ring.from > 0. && farthest < ring.from * ring.from * 0.6 {
                continue;
            }
            if frustum.block([[x - 1., lo, z - 1.], [x + s + 1., hi, z + s + 1.]]) {
                f(i, j);
            }
        }
    }
}
