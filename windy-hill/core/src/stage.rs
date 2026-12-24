//! All meshes, made once.

use crate::country::{country, PLANT};
use crate::craft::{things, Thing};
use crate::crowns::Crown;
use crate::flowers::{self, Flower, KINDS};
use crate::geometry::{oak, shrub, Mesh};
use crate::gpu::*;
use crate::ground::*;
use crate::isles::isles;
use crate::math::*;
use crate::programs::Layouts;
use crate::props::*;
use crate::quarry::Quarry;
use crate::rocks::pose;
use crate::world::World;
use std::ops::Range;
use wgpu::*;

pub struct Stage {
    pub quarry: Quarry,
    pub trunks: Vec<Herd>,
    /// The leaves of the trees, and shrubs.
    pub crowns: Vec<Crown>,
    pub shrubs: Vec<Herd>,
    pub things: Vec<(Thing, Part)>,
    /// Corners of foliage and things made by hand, and of trunks.
    pub full: Buffer,
    pub wood: Buffer,
    /// Triangles between all of these.
    pub index: Buffer,
    pub hill: Hill,
    pub hill_index: Buffer,
    pub isles: Block<Part>,
    pub isle_corners: Buffer,
    pub plain: Vec<Block<Range<u32>>>,
    pub plain_corners: Buffer,
    pub plain_index: Buffer,
    /// The plants of the far country, and which of them throw a shadow.
    pub groves: Vec<Block<(Range<u32>, bool)>>,
    pub plants: Buffer,
    pub bird: Buffer,
    pub bird_index: Buffer,
    /// The triangles of every kind of flower near us, the water lilies last.
    pub blooms: [Range<u32>; KINDS + 1],
    pub bloom_index: Buffer,
    pub lilies: Buffer,
    pub lily_count: u32,
}

/// Collects meshes that share a buffer.
#[derive(Default)]
struct Heap {
    data: Vec<f32>,
}

impl Heap {
    /// `stride`: how many numbers to a corner.
    fn add(&mut self, m: &Mesh, stride: usize, index: &mut Vec<u32>) -> Part {
        let base = (self.data.len() / stride) as i32;
        let first = index.len() as u32;
        self.data.extend(&m.data);
        index.extend(&m.index);
        Part { index: first..index.len() as u32, base }
    }
}

/// Radius of a ball round the origin that holds all corners.
fn reach(m: &Mesh, stride: usize) -> f64 {
    m.data.chunks_exact(stride).map(|p| len([p[0], p[1], p[2]].map(f64::from))).fold(0., f64::max)
}

impl Stage {
    /// `fine`: see [`Effort`](crate::Effort).
    pub fn new(gpu: &Gpu, layouts: &Layouts, frame: &BindGroup, world: &World, lilies: &[Flower], fine: bool) -> Self {
        let mut index = Vec::new();
        let (mut full, mut wood) = (Heap::default(), Heap::default());

        let (mut trunks, mut crowns, mut shrubs, mut hang) = (Vec::new(), Vec::new(), Vec::new(), None);
        for t in &world.places.trees {
            let oak = oak(t.seed, &t.shape);
            let at = [t.x, world.land.height(t.x, t.z) + t.up, t.z];
            let m = pose(at, [t.size; 3], t.yaw, 0., 0.);
            let copy = Copied { pose: m, own: [0.2, 0., 0., 0.] };
            let m = m.map(f64::from);
            let across =
                |q: V3| -> V3 { std::array::from_fn(|i| m[i] * q[0] + m[4 + i] * q[1] + m[8 + i] * q[2] + m[12 + i]) };
            if let Some(ropes) = oak.hang {
                hang = Some(ropes.map(across));
            }
            trunks.push(Herd::new(vec![wood.add(&oak.wood, 8, &mut index)], reach(&oak.wood, 8), vec![copy]));
            let part = full.add(&oak.leaf, 10, &mut index);
            let again = Part { index: part.index.end..part.index.end + oak.leaf.index.len() as u32, ..part };
            index.extend(&oak.leaf.index);
            let herds = [part, again].map(|part| {
                let first = part.index.start;
                (Herd::new(vec![part], reach(&oak.leaf, 10), vec![copy]), first)
            });
            // four corners to a cluster
            let clusters = oak.leaf.data.chunks_exact(40).map(|p| across([p[0], p[1], p[2]].map(f64::from)));
            crowns.push(Crown::new(clusters.collect(), herds));
        }
        let mut rng = Rng::new(77);
        for (kind, mesh) in [0, 1, 2].map(|kind| shrub(&mut rng, kind)).iter().enumerate() {
            let copies = world.places.bushes.iter().filter(|b| b.kind == kind).map(|b| {
                let y = b.y.unwrap_or_else(|| world.land.height(b.x, b.z) - 0.05 * b.size);
                let own = [rng.next(), rng.next(), b.blossom, 0.].map(|v| v as f32);
                Copied { pose: pose([b.x, y, b.z], [b.size; 3], b.yaw, 0., 0.), own }
            });
            let copies: Vec<_> = copies.collect();
            if !copies.is_empty() {
                let herd = Herd::new(vec![full.add(mesh, 10, &mut index)], reach(mesh, 10), copies);
                shrubs.push(herd.least(1.5));
            }
        }
        let things = things(&world.land, hang).into_iter().map(|t| {
            let part = full.add(&t.mesh, 10, &mut index);
            (t, part)
        });
        let things = things.collect();

        let (mesh, mut isle_corners, mut bounds) = (isles(), Heap::default(), NOTHING);
        for p in mesh.data.chunks_exact(8) {
            widen(&mut bounds, [p[0], p[1], p[2]].map(f64::from));
        }
        let isles = Block { bounds, part: isle_corners.add(&mesh, 8, &mut index) };

        let (plain, plain_blocks) = plain(&world.land);
        let mut plants: Vec<f32> = Vec::new();
        let groves = country().into_iter().map(|grove| {
            let first = (plants.len() / PLANT) as u32;
            let mut bounds = NOTHING;
            for p in grove.plants.chunks_exact(PLANT) {
                let [x, y, z, height] = [p[0], p[1], p[2], p[3]].map(f64::from);
                widen(&mut bounds, [x, y, z].map(|v| v - height * 2.3));
                widen(&mut bounds, [x, y, z].map(|v| v + height * 2.3));
            }
            plants.extend(&grove.plants);
            Block { bounds, part: (first..(plants.len() / PLANT) as u32, grove.near) }
        });
        let groves = groves.collect();

        let hill = Hill::new(&world.land);
        let (bloom_index, blooms) = flowers::triangles();
        let (corners, triangles) = (BufferUsages::VERTEX, BufferUsages::INDEX);
        Self {
            quarry: Quarry::new(gpu, layouts, frame, world, fine),
            trunks,
            crowns,
            shrubs,
            things,
            full: gpu.filled("foliage and things", corners, &full.data),
            wood: gpu.filled("trunks", corners, &wood.data),
            index: gpu.filled("triangles", triangles, &index),
            hill_index: gpu.filled("hill", triangles, &hill.index),
            hill,
            isles,
            isle_corners: gpu.filled("islands", corners, &isle_corners.data),
            plain: plain_blocks,
            plain_corners: gpu.filled("plain", corners, &plain.data),
            plain_index: gpu.filled("plain", triangles, &plain.index),
            groves,
            plants: gpu.filled("far trees", corners, &plants),
            bird: gpu.filled("bird", corners, &BIRD),
            bird_index: gpu.filled("bird", triangles, &BIRD_INDEX),
            blooms,
            bloom_index: gpu.filled("blooms", triangles, &bloom_index),
            lilies: gpu.filled("lilies", corners, lilies),
            lily_count: lilies.len() as u32,
        }
    }
}

/// A bird far off: two jointed wings, a body and a tail.
#[rustfmt::skip]
const BIRD: [[f32; 3]; 20] = [
    [0., 0., 0.55], [0.07, 0., 0.12], [-0.07, 0., 0.12], [0.06, 0., -0.35], [-0.06, 0., -0.35], [0., -0.03, -0.62], [0.12, 0., -0.60],
    [-0.12, 0., -0.60], [0.5, 0., 0.24], [0.5, 0., -0.10], [1.0, 0., -0.16], [0.86, 0., -0.26], [-0.5, 0., 0.24], [-0.5, 0., -0.10],
    [-1.0, 0., -0.16], [-0.86, 0., -0.26], [0.05, 0., 0.22], [0.05, 0., -0.14], [-0.05, 0., 0.22], [-0.05, 0., -0.14],
];
#[rustfmt::skip]
pub const BIRD_INDEX: [u16; 42] = [
    0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 6, 5, 4, 5, 7, 3, 5, 4, 16, 8, 17, 8, 9, 17, 8, 10, 9, 9, 10, 11, 18, 19, 12, 12, 19, 13, 12, 13, 14,
    13, 15, 14,
];
