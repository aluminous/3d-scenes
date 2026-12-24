//! All meshes, made once. The rocks are carved on the graphics card, out of balls of points.

use crate::country::{country, PLANT};
use crate::craft::{things, Thing};
use crate::flowers::{self, Flower, KINDS};
use crate::geometry::{oak, shrub, sphere, Mesh};
use crate::gpu::*;
use crate::ground::*;
use crate::land::HALF;
use crate::math::*;
use crate::programs::Layouts;
use crate::props::*;
use crate::rocks::{pose, Carving, Kind as Rock, Stone, LOOSE, SIDES};
use crate::shaders;
use crate::world::World;
use std::ops::Range;
use wgpu::*;

pub struct Stage {
    pub rocks: Vec<Herd>,
    pub trunks: Vec<Herd>,
    pub leaves: Vec<Herd>,
    pub things: Vec<(Thing, Part)>,
    /// How each rock is cut ([`Carving`]).
    pub carvings: Buffer,
    /// Corners of rocks, of foliage and things made by hand, and of trunks.
    pub stones: Buffer,
    pub full: Buffer,
    pub wood: Buffer,
    /// Triangles between all of these.
    pub index: Buffer,
    pub hill: Hill,
    pub hill_index: Buffer,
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
        let mut quarry = Quarry::new(&mut index, if fine { FINEST } else { FINEST - 1 });
        let rocks = quarry.rocks(world);

        let (mut trunks, mut leaves, mut hang) = (Vec::new(), Vec::new(), None);
        for t in &world.places.trees {
            let oak = oak(t.seed, &t.shape);
            let at = [t.x, world.land.height(t.x, t.z) + t.up, t.z];
            let m = pose(at, [t.size; 3], t.yaw, 0., 0.);
            let copy = Copied { pose: m, own: [0.2, 0., 0., 0.] };
            if let Some(ropes) = oak.hang {
                let m = m.map(f64::from);
                let across =
                    |q: V3| std::array::from_fn(|i| m[i] * q[0] + m[4 + i] * q[1] + m[8 + i] * q[2] + m[12 + i]);
                hang = Some(ropes.map(across));
            }
            trunks.push(Herd::new(vec![wood.add(&oak.wood, 8, &mut index)], reach(&oak.wood, 8), vec![copy]));
            leaves.push(Herd::new(vec![full.add(&oak.leaf, 10, &mut index)], reach(&oak.leaf, 10), vec![copy]));
        }
        let mut rng = Rng::new(77);
        let shrubs = [0, 1, 2].map(|kind| shrub(&mut rng, kind));
        for (kind, mesh) in shrubs.iter().enumerate() {
            let copies = world.places.bushes.iter().filter(|b| b.kind == kind).map(|b| {
                let y = b.y.unwrap_or_else(|| world.land.height(b.x, b.z) - 0.05 * b.size);
                let own = [rng.next(), rng.next(), b.blossom, 0.].map(|v| v as f32);
                Copied { pose: pose([b.x, y, b.z], [b.size; 3], b.yaw, 0., 0.), own }
            });
            let copies: Vec<_> = copies.collect();
            if !copies.is_empty() {
                let herd = Herd::new(vec![full.add(mesh, 10, &mut index)], reach(mesh, 10), copies);
                leaves.push(herd.least(1.5));
            }
        }
        let things = things(&world.land, hang).into_iter().map(|t| {
            let part = full.add(&t.mesh, 10, &mut index);
            (t, part)
        });
        let things = things.collect();

        let (plain, plain_blocks) = plain(&world.land);
        let mut plants: Vec<f32> = Vec::new();
        let groves = country().into_iter().map(|grove| {
            let first = (plants.len() / PLANT) as u32;
            let mut bounds = [[1e9; 3], [-1e9; 3]];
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
        let (stones, carvings) = quarry.carve(gpu, layouts, frame);
        Self {
            rocks,
            trunks,
            leaves,
            things,
            carvings,
            stones,
            full: gpu.filled("foliage and things", corners, &full.data),
            wood: gpu.filled("trunks", corners, &wood.data),
            index: gpu.filled("triangles", triangles, &index),
            hill_index: gpu.filled("hill", triangles, &hill.index),
            hill,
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

/// Rocks that lean on one, and how many of their sides there is room for. `carve.wgsl` has the same.
const LEANING: usize = 6;
const LEANING_SIDES: usize = 5 * SIDES;
/// How often the triangles of a ball are cut in four before a rock is carved out of it.
const FINEST: usize = 6;
const COARSEST: usize = 2;

/// Radius in pixels above which it takes a rock cut so finely: then its triangles cover about two pixels each. With larger ones its
/// faces and its outline would differ from the original's.
fn fine(cuts: usize) -> f64 {
    150. / (1 << (FINEST - cuts)) as f64
}
/// Bytes to a corner of a carved rock.
const CORNER: u64 = 16;

/// What to carve. The same as `Job` in `carve.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Job {
    sides: [[f32; 4]; LEANING_SIDES],
    rocks: [[f32; 4]; LEANING],
    edges: [i32; 8],
    place: [f32; 4],
    step: f32,
    points: u32,
    ball: u32,
    first: u32,
    reach: f32,
    stone: u32,
    rest: [u32; 2],
}

/// Collects the rocks to be carved.
struct Quarry {
    /// Points of all the balls, and which of them and which triangles belong to each.
    points: Vec<f32>,
    balls: Vec<(Range<u32>, Range<u32>)>,
    carvings: Vec<Carving>,
    jobs: Vec<Job>,
    /// Corners so far.
    corners: u32,
    /// How often triangles are cut at most.
    finest: usize,
}

impl Quarry {
    fn new(index: &mut Vec<u32>, finest: usize) -> Self {
        let mut points = Vec::new();
        let balls = (0..=finest as u32).map(|cuts| {
            let ball = sphere(cuts);
            let (p, i) = ((points.len() / 3) as u32, index.len() as u32);
            points.extend(&ball.data);
            index.extend(&ball.index);
            (p..(points.len() / 3) as u32, i..index.len() as u32)
        });
        let balls = balls.collect();
        Self { points, balls, carvings: vec![], jobs: vec![], corners: 0, finest }
    }

    /// `cuts`: how fine. The rest of `job` says what stands round the rock.
    fn order(&mut self, cuts: usize, job: Job) -> Part {
        let (points, index) = self.balls[cuts].clone();
        let first = self.corners;
        let step = 1.107 / (1 << cuts) as f32;
        self.jobs.push(Job { step, points: points.len() as u32, ball: points.start, first, ..job });
        self.corners += points.len() as u32;
        Part { index, base: first as i32 }
    }

    /// The same rock ever more coarsely.
    fn levels(&mut self, finest: usize, job: Job) -> Vec<Part> {
        (COARSEST..=finest).rev().map(|cuts| self.order(cuts, job)).collect()
    }

    fn rocks(&mut self, world: &World) -> Vec<Herd> {
        let mut rng = Rng::new(9);
        let mut herds = Vec::new();
        let rocks = &world.places.rocks;
        let heroes: Vec<_> = rocks.iter().filter_map(|r| r.hero().map(|s| (r, s))).collect();
        for &(r, stone) in &heroes {
            let Rock::Hero { detail, .. } = r.kind else { continue };
            let mut job: Job = bytemuck::Zeroable::zeroed();
            let mut near: Vec<_> = heroes
                .iter()
                .filter(|(b, s)| !std::ptr::eq(*b, r) && len(sub(b.at, r.at)) < s.reach + stone.reach + r.radius)
                .collect();
            // the closest first
            let gap = |b: &crate::rocks::Rock| hypot(b.at[0] - r.at[0], b.at[2] - r.at[2]) - b.radius;
            near.sort_by(|a, b| gap(a.0).total_cmp(&gap(b.0)));
            let mut n = 0;
            for j in 0..LEANING {
                if let Some((b, s)) = near.get(j) {
                    let o = sub(b.at, r.at);
                    if n + s.sides.len() <= LEANING_SIDES {
                        let shift = |l: &[f64; 4]| [l[0], l[1], l[2], l[3] + dot(o, [l[0], l[1], l[2]])];
                        let mut sides: Vec<_> = s.sides.iter().map(shift).collect();
                        sides.sort_by(|a, b| a[3].total_cmp(&b[3]));
                        for l in sides {
                            job.sides[n] = l.map(|v| v as f32);
                            n += 1;
                        }
                    }
                    job.rocks[j] = [o[0], o[1], o[2], s.reach * s.reach].map(|v| v as f32);
                }
                job.edges[j + 1] = n as i32;
            }
            let [x, y, z] = r.at;
            let on_hill = x.abs().max(z.abs()) < HALF - 8.;
            job.place = [x, y, z, if on_hill { 1. } else { 0. }].map(|v| v as f32);
            job.reach = stone.reach as f32;
            let carving = self.carvings.len();
            job.stone = carving as u32;
            self.carvings.push(stone.carving);
            let detail = (detail as usize).min(self.finest);
            let levels = self.levels(detail, job);
            let own = [rng.next(), r.tone, 1., r.moss].map(|v| v as f32);
            let copy = Copied { pose: pose(r.at, [1.; 3], 0., 0., 0.), own }.rock(stone.reach, carving);
            herds.push(Herd::new(levels, stone.reach, vec![copy]).fine(fine(detail)));
        }
        let models: [Stone; LOOSE] = std::array::from_fn(Stone::loose);
        let first = self.carvings.len();
        self.carvings.extend(models.iter().map(|m| m.carving));
        let mut copies: [Vec<Copied>; LOOSE] = Default::default();
        for r in rocks {
            if let Rock::Loose { model, size, yaw, dip, roll } = r.kind {
                let own = [rng.next(), r.tone, 0.95 + rng.next() * 0.1, r.moss].map(|v| v as f32);
                let copy = Copied { pose: pose(r.at, size, yaw, dip, roll), own };
                copies[model].push(copy.rock(models[model].reach, first + model));
            }
        }
        for (i, (stone, copies)) in models.iter().zip(copies).enumerate().filter(|(_, (_, c))| !c.is_empty()) {
            let job = Job {
                place: [0., 0., 0., -1.],
                reach: stone.reach as f32,
                stone: (first + i) as u32,
                ..bytemuck::Zeroable::zeroed()
            };
            herds.push(Herd::new(self.levels(5, job), stone.reach, copies).fine(fine(5)));
        }
        herds
    }

    /// Carves everything that was ordered. Returns the corners, and how each rock is cut.
    fn carve(self, gpu: &Gpu, layouts: &Layouts, frame: &BindGroup) -> (Buffer, Buffer) {
        const JOB: u64 = size_of::<Job>() as u64;
        const JOB_SLOT: u64 = JOB.next_multiple_of(SLOT);
        let mut jobs = Vec::new();
        for job in &self.jobs {
            jobs.extend(bytemuck::bytes_of(job));
            jobs.resize(jobs.len().next_multiple_of(JOB_SLOT as usize), 0);
        }
        let carvings = gpu.filled("carvings", BufferUsages::STORAGE, &self.carvings);
        let jobs = gpu.filled("jobs", BufferUsages::UNIFORM, &jobs);
        let balls = gpu.filled("balls", BufferUsages::STORAGE, &self.points);
        let usage = BufferUsages::VERTEX | BufferUsages::STORAGE;
        let stones = gpu.buffer("rocks", usage, u64::from(self.corners) * CORNER);

        let compute = ShaderStages::COMPUTE;
        let nothing = gpu.layout("nothing", ShaderStages::NONE, &[]);
        let kinds = [(0, Kind::Storage), (1, Kind::Slot(JOB)), (2, Kind::Storage), (3, Kind::Output)];
        let layout = gpu.layout("carve", compute, &kinds);
        let bound = gpu.bind(
            "carve",
            &layout,
            &[
                (0, carvings.as_entire_binding()),
                (1, slot(&jobs, JOB)),
                (2, balls.as_entire_binding()),
                (3, stones.as_entire_binding()),
            ],
        );
        let mut encoder = gpu.encoder("carve");
        {
            let mut pass = gpu.work(&mut encoder, "carve");
            pass.set_pipeline(&gpu.compute("carve", shaders::CARVE, &[&layouts.frame, &nothing, &layout], &[]));
            pass.set_bind_group(0, frame, &[0]);
            pass.set_bind_group(1, &gpu.bind("nothing", &nothing, &[]), &[]);
            for (i, job) in (0..).zip(&self.jobs) {
                pass.set_bind_group(2, &bound, &[i * JOB_SLOT as u32]);
                pass.dispatch_workgroups(job.points.div_ceil(64), 1, 1);
            }
        }
        gpu.submit(encoder);
        (stones, carvings)
    }
}
