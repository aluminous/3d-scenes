//! Grass, flowers and paving, in tiles round the camera. Where each blade stands follows from its number, so the processor only
//! picks the tiles that may be in sight. For every frame, compute shaders work out which blades can be seen and how they look
//! (`sow_*.wgsl`) and what is to be drawn (`reckon.wgsl`), and the blades are drawn 64 at a time.

use crate::camera::Frustum;
use crate::flowers;
use crate::gpu::*;
use crate::land::*;
use crate::math::*;
use crate::programs::{Layouts, Programs};
use crate::scene::Effort;
use crate::world::World;
use std::ops::Range;
use wgpu::*;

/// What grows. The programs come in this order.
#[derive(Clone, Copy, PartialEq)]
enum Crop {
    Grass,
    Slab,
    Turf,
    Flower,
    Weed,
}
use Crop::*;

/// How many kinds there are.
pub const CROPS: usize = 5;

/// One ring of tiles round the camera.
struct Ring {
    crop: Crop,
    /// Which one of its crop, from near to far.
    level: i32,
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

#[allow(clippy::too_many_arguments)]
const fn ring(
    crop: Crop,
    level: i32,
    size: f64,
    [from, to]: [f64; 2],
    [width, height]: [f64; 2],
    joints: u32,
    count: u32,
) -> Ring {
    Ring { crop, level, size, from, to, width, height, joints, count }
}

/// How many rings there are. `sow.wgsl` and `reckon.wgsl` have the same number.
const FIELDS: usize = 11;
#[rustfmt::skip]
const RINGS: [Ring; FIELDS] = [
    ring(Grass, 0, 3., [0., 8.], [0.0075, 0.40], 4, 2300), ring(Grass, 1, 7., [8., 24.], [0.013, 0.44], 3, 3700),
    ring(Grass, 2, 17., [24., 62.], [0.030, 0.50], 2, 5200), ring(Grass, 3, 42., [62., 155.], [0.075, 0.62], 2, 7600),
    ring(Grass, 4, 95., [155., 290.], [0.19, 0.85], 1, 8200), ring(Grass, 5, 95., [290., 620.], [0.30, 0.90], 1, 4000),
    ring(Slab, 0, 4., [0., 40.], [1., 1.], 1, 50),
    ring(Turf, 0, 3., [0., 19.], [0.0042, 0.1], 2, 2700),
    ring(Flower, 0, flowers::SQUARE, [0., 30.], [0.026, 1.], 1, 220), ring(Flower, 1, 32., [30., 150.], [0.055, 1.], 1, 420),
    ring(Weed, 0, 4., [0., 17.], [1., 1.], 1, 190),
];

/// Far grass can go on over the border of the detailed ground, this far from the middle. For that the shader has to know how high the
/// land lies there: on a grid with so many cells along its side. `sow_grass.wgsl` has the same numbers.
const WIDE: f64 = 624.;
const CELLS: usize = 156;

fn beyond(gpu: &Gpu) -> TextureView {
    let at = |k: usize| k as f64 / CELLS as f64 * 2. * WIDE - WIDE;
    let heights: Vec<f32> = (0..=CELLS).flat_map(|j| (0..=CELLS).map(move |i| raw(at(i), at(j)) as f32)).collect();
    let side = CELLS as u32 + 1;
    gpu.image("beyond", [side, side, 1], TextureFormat::R32Float, &[bytemuck::cast_slice(&heights)])
}

impl Crop {
    /// The number of its first ring.
    fn field(self) -> usize {
        RINGS.iter().position(|r| r.crop == self).unwrap_or(0)
    }
}

/// The first ring of each crop, for `sow.wgsl`.
pub fn fields() -> [f64; CROPS] {
    [Grass, Slab, Turf, Flower, Weed].map(|c| c.field() as f64)
}

impl Ring {
    /// How far from the middle of the land it may grow, if at all. `wide`: far grass goes on over the open country. The last ring is
    /// there for nothing else.
    fn border(&self, wide: bool) -> Option<f64> {
        match (self.crop, self.level) {
            (Grass, 3..) if wide => Some(WIDE),
            (Grass, 5) => None,
            _ => Some(HALF),
        }
    }

    /// How many are drawn in one instance, and the triangles between their corners.
    fn lot(&self) -> (u32, Vec<u16>) {
        const LOT: u16 = 64;
        // four corners to a card
        let cards = |n: u16| (0..n).flat_map(|i| [0, 1, 3, 0, 3, 2].map(|c| i * 4 + c)).collect();
        match self.crop {
            // two corners at every joint and one at the tip; every blade has 16 numbers for them
            Grass | Turf => {
                let blade =
                    move |i: u16| (0..self.joints as u16 * 2 - 1).flat_map(move |t| [0, 1, 2].map(|c| i * 16 + t + c));
                (LOT.into(), (0..LOT).flat_map(blade).collect())
            }
            Flower => (LOT.into(), cards(LOT)),
            // twelve leaves
            Weed => (1, cards(12)),
            // five rings of sixteen, the first all in the middle
            Slab => {
                let side = |r: u16, s: u16| r * 16 + s % 16;
                let top = (0..16).flat_map(|s| [side(0, s), side(1, s + 1), side(1, s)]);
                let round = (0..64).map(|i| (i / 16, i % 16)).skip(16).flat_map(|(r, s)| {
                    let [a, b, c, d] = [side(r, s), side(r + 1, s), side(r + 1, s + 1), side(r, s + 1)];
                    [a, b, c, a, c, d]
                });
                (1, top.chain(round).collect())
            }
        }
    }
}

/// The same as `Tile` in `sow.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Tile {
    tile: [i32; 4],
    lod: [f32; 4],
    height: f32,
    count: u32,
    wide: u32,
    rest: u32,
}

/// The same as `Field` in `grown.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Field {
    first: u32,
    most: u32,
    lot: u32,
    corners: u32,
    corner: u32,
    chunk: u32,
    joints: u32,
    rest: [u32; 57],
}
pub const FIELD_SIZE: u64 = size_of::<Field>() as u64;

/// Bytes to one thing that grows (`Grown` in `grown.wgsl`), and to one draw.
const GROWN: u64 = 32;
const DRAW: u64 = 20;

/// Which squares of four metres the paths cross.
struct Paved(Vec<bool>);

impl Paved {
    const SIDE: usize = 201;

    fn square(v: f64) -> usize {
        clamp(((v + 402.) / 4.).floor(), 0., Self::SIDE as f64 - 1.) as usize
    }

    fn new(paths: &Paths) -> Self {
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

/// The tiles of one frame.
#[derive(Default)]
struct Sown {
    tiles: Vec<Tile>,
    /// See `sow.wgsl`.
    chunks: Vec<u32>,
    fields: Vec<Field>,
    /// Groups of 64 for each crop.
    work: [u32; CROPS],
    /// The most that can grow.
    grown: u32,
}

pub struct Crops {
    paved: Paved,
    sown: Sown,
    /// How many corners there are to draw in each ring, and where they begin.
    lots: Vec<(u32, Range<u32>)>,
    corners: Buffer,
    fields: Buffer,
    counts: Buffer,
    draws: Buffer,
    /// These grow when they have to.
    tiles: Buffer,
    chunks: Buffer,
    grown: Buffer,
    beyond: TextureView,
    bound: Bound,
}

struct Bound {
    sow: BindGroup,
    reckon: BindGroup,
    harvest: BindGroup,
}

impl Crops {
    pub fn new(gpu: &Gpu, layouts: &Layouts, world: &World) -> Self {
        let mut corners: Vec<u16> = Vec::new();
        let lots = RINGS.iter().map(|ring| {
            let first = corners.len() as u32;
            let (lot, index) = ring.lot();
            corners.extend(index);
            (lot, first..corners.len() as u32)
        });
        let lots = lots.collect();
        let [fields, counts, draws] = [
            ("fields", BufferUsages::UNIFORM, FIELD_SIZE),
            ("counts", BufferUsages::STORAGE, 4),
            ("draws", BufferUsages::STORAGE | BufferUsages::INDIRECT, DRAW),
        ]
        .map(|(label, usage, size)| gpu.buffer(label, usage, size * FIELDS as u64));
        let [tiles, chunks, grown] = [("tiles", 1 << 15), ("chunks", 1 << 15), ("grown", 1 << 22)]
            .map(|(label, size)| gpu.buffer(label, BufferUsages::STORAGE, size));
        let beyond = beyond(gpu);
        let bound = Bound::new(gpu, layouts, [&fields, &counts, &draws, &tiles, &chunks, &grown], &beyond);
        let corners = gpu.filled("lots", BufferUsages::INDEX, &corners);
        Self {
            paved: Paved::new(&world.paths),
            sown: Sown::default(),
            lots,
            corners,
            fields,
            counts,
            draws,
            tiles,
            chunks,
            grown,
            beyond,
            bound,
        }
    }

    /// Picks what may be seen from here. With `extras`, far grass goes on up to where the fields begin.
    pub fn sow(
        &mut self,
        gpu: &Gpu,
        layouts: &Layouts,
        land: &Land,
        frustum: &Frustum,
        eye: V3,
        &Effort { blades, extras, .. }: &Effort,
    ) {
        let sown = &mut self.sown;
        *sown = Sown {
            tiles: std::mem::take(&mut sown.tiles),
            chunks: std::mem::take(&mut sown.chunks),
            ..Default::default()
        };
        sown.tiles.clear();
        sown.chunks.clear();
        for (ring, (lot, corners)) in RINGS.iter().zip(&self.lots) {
            let (first, chunk) = (sown.grown, sown.chunks.len() as u32);
            // only blades can be fewer: then those of grass are wider
            let share = if matches!(ring.crop, Grass | Turf) { blades } else { 1. };
            let width = ring.width / share.min(1.).sqrt();
            let border = ring.border(extras);
            for [i, j] in border.map_or(Vec::new(), |b| in_sight(land, frustum, eye, ring, b)) {
                let (x, z) = (f64::from(i) * ring.size, f64::from(j) * ring.size);
                if matches!(ring.crop, Slab | Turf) && !self.paved.crosses(x, z, ring.size) {
                    continue;
                }
                // the poppies stand closer than that
                let near_flowers = ring.crop == Flower && ring.level == 0;
                let count = if near_flowers { flowers::sown(i, j) } else { ring.count };
                let count = round(f64::from(count) * share) as u32;
                let number = (sown.tiles.len() as u32) << 8;
                sown.chunks.extend((0..count.div_ceil(64)).map(|chunk| number | chunk));
                sown.grown += count;
                sown.tiles.push(Tile {
                    tile: [i, j, ring.level, sown.fields.len() as i32],
                    lod: [ring.size, ring.from, ring.to, width].map(|v| v as f32),
                    height: ring.height as f32,
                    count,
                    wide: (border == Some(WIDE)).into(),
                    rest: 0,
                });
            }
            sown.work[ring.crop as usize] += sown.chunks.len() as u32 - chunk;
            // room for whole instances
            let most = (sown.grown - first).next_multiple_of(*lot);
            sown.grown = first + most;
            sown.fields.push(Field {
                first,
                most,
                lot: *lot,
                corners: corners.len() as u32,
                corner: corners.start,
                chunk,
                joints: ring.joints,
                rest: [0; 57],
            });
        }

        let tiles: &[u8] = bytemuck::cast_slice(&sown.tiles);
        let chunks: &[u8] = bytemuck::cast_slice(&sown.chunks);
        let mut moved = false;
        for (buffer, label, size) in [
            (&mut self.tiles, "tiles", tiles.len() as u64),
            (&mut self.chunks, "chunks", chunks.len() as u64),
            (&mut self.grown, "grown", u64::from(sown.grown) * GROWN),
        ] {
            if size > buffer.size() {
                *buffer = gpu.buffer(label, BufferUsages::STORAGE, (size + size / 4).next_multiple_of(SLOT));
                moved = true;
            }
        }
        if moved {
            let buffers = [&self.fields, &self.counts, &self.draws, &self.tiles, &self.chunks, &self.grown];
            self.bound = Bound::new(gpu, layouts, buffers, &self.beyond);
        }
        gpu.queue.write_buffer(&self.fields, 0, bytemuck::cast_slice(&sown.fields));
        gpu.queue.write_buffer(&self.tiles, 0, tiles);
        gpu.queue.write_buffer(&self.chunks, 0, chunks);
    }

    /// Works out everything that grows. The shadow maps have to be finished.
    pub fn grow(&self, gpu: &Gpu, encoder: &mut CommandEncoder, programs: &Programs, bind: impl Fn(&mut ComputePass)) {
        encoder.clear_buffer(&self.counts, 0, None);
        let mut pass = gpu.work(encoder, "grow");
        bind(&mut pass);
        pass.set_bind_group(2, &self.bound.sow, &[]);
        for (program, groups) in programs.sow.iter().zip(self.sown.work).filter(|(_, groups)| *groups > 0) {
            pass.set_pipeline(program);
            pass.dispatch_workgroups(groups, 1, 1);
        }
        pass.set_pipeline(&programs.reckon);
        pass.set_bind_group(0, &self.bound.reckon, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }

    pub fn draw(&self, pass: &mut RenderPass, programs: &Programs) {
        pass.set_index_buffer(self.corners.slice(..), IndexFormat::Uint16);
        for (i, ring) in RINGS.iter().enumerate().filter(|(i, _)| self.sown.fields[*i].most > 0) {
            pass.set_pipeline(&programs.near.grown[ring.crop as usize]);
            pass.set_bind_group(2, &self.bound.harvest, &[(i as u64 * FIELD_SIZE) as u32]);
            pass.draw_indexed_indirect(&self.draws, i as u64 * DRAW);
        }
    }
}

impl Bound {
    fn new(gpu: &Gpu, layouts: &Layouts, buffers: [&Buffer; 6], beyond: &TextureView) -> Self {
        let [fields, counts, draws, tiles, chunks, grown] = buffers.map(|b| b.as_entire_binding());
        let beyond = BindingResource::TextureView(beyond);
        let sow = [(0, fields.clone()), (1, tiles), (2, chunks), (3, counts.clone()), (4, grown.clone()), (5, beyond)];
        let reckon = [(0, fields), (1, counts), (2, grown.clone()), (3, draws)];
        let harvest = [(0, slot(buffers[0], FIELD_SIZE)), (1, grown)];
        Self {
            sow: gpu.bind("sow", &layouts.sow, &sow),
            reckon: gpu.bind("reckon", &layouts.reckon, &reckon),
            harvest: gpu.bind("harvest", &layouts.harvest, &harvest),
        }
    }
}

/// The tiles of a ring that can be seen, the nearest first: they hide much of the others.
fn in_sight(land: &Land, frustum: &Frustum, eye: V3, ring: &Ring, border: f64) -> Vec<[i32; 2]> {
    let (s, reach) = (ring.size, ring.to * 1.2);
    let range = |c: f64| ((c - reach) / s).floor() as i32..=((c + reach) / s).floor() as i32;
    // distance to the near and to the far side of a stretch
    let near = |lo: f64, hi: f64, c: f64| (lo - c).max(c - hi).max(0.);
    let far = |lo: f64, hi: f64, c: f64| (lo - c).abs().max((hi - c).abs());
    let square = |x: f64, y: f64, z: f64| x * x + y * y + z * z;
    let mut seen = Vec::new();
    for j in range(eye[2]) {
        for i in range(eye[0]) {
            let (x, z) = (f64::from(i) * s, f64::from(j) * s);
            if x > border || z > border || x + s < -border || z + s < -border {
                continue;
            }
            let (dx, dz) = (near(x, x + s, eye[0]), near(z, z + s, eye[2]));
            let block = |lo, hi| frustum.block([[x - 1., lo, z - 1.], [x + s + 1., hi, z + s + 1.]]);
            // a quick look, before the heights are worked out: the hill is 83 m high
            if square(dx, 0., dz) > reach * reach || !block(SEA - 20., 110.) {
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
            if block(lo, hi) {
                seen.push((square(dx, 0., dz), [i, j]));
            }
        }
    }
    seen.sort_by(|a, b| a.0.total_cmp(&b.0));
    seen.into_iter().map(|(_, tile)| tile).collect()
}
