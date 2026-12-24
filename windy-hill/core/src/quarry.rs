//! Where rocks come from. Each is carved out of a ball of points on the graphics card, once, before the first frame (`carve.wgsl`).
//! Its triangles lie in patches of 64, and of every patch it is noted where it is and which way it faces (`bound.wgsl`), so that
//! only what can be seen has to be drawn (`patches.rs`).

use crate::geometry::ball;
use crate::gpu::*;
use crate::land::HALF;
use crate::math::*;
use crate::programs::Layouts;
use crate::props::*;
use crate::rocks::{pose, Carving, Kind as Rock, Stone, LOOSE, SIDES};
use crate::shaders;
use crate::world::World;
use std::ops::Range;
use wgpu::*;

/// Rocks that lean on one, and how many of their sides there is room for. `job.wgsl` has the same.
const LEANING: usize = 6;
const LEANING_SIDES: usize = 5 * SIDES;
/// How often the triangles of a ball are cut in four before a rock is carved out of it. With the fewest cuts a strip of the ball is
/// one patch.
const FINEST: usize = 6;
const COARSEST: usize = 2;

/// Radius in pixels above which it takes a rock cut so finely: then its triangles cover about two pixels each. With larger ones its
/// faces and its outline would differ from the original's.
fn fine(cuts: usize) -> f64 {
    150. / (1 << (FINEST - cuts)) as f64
}
/// Bytes to a corner of a carved rock, and to what is noted of a patch.
const CORNER: u64 = 16;
const BOUND: u64 = 16;

/// What to carve. The same as `Job` in `job.wgsl`.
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
    across: u32,
    patch: u32,
}

/// All rocks, carved.
pub struct Quarry {
    pub rocks: Vec<Herd>,
    pub corners: Buffer,
    /// Where each patch is and which way it faces.
    pub bounds: Buffer,
    /// How each rock is cut ([`Carving`]).
    pub carvings: Buffer,
}

/// Collects the rocks to be carved.
struct Orders {
    /// Points of all the balls, and which of them belong to each.
    points: Vec<f32>,
    balls: Vec<Range<u32>>,
    carvings: Vec<Carving>,
    jobs: Vec<Job>,
    /// Corners and patches so far.
    corners: u32,
    patches: u32,
    /// How often triangles are cut at most.
    finest: usize,
}

impl Orders {
    fn new(finest: usize) -> Self {
        let mut points: Vec<f32> = Vec::new();
        let balls = (COARSEST..=finest).map(|cuts| {
            let first = points.len() as u32 / 3;
            points.extend(ball(cuts as u32).iter().flatten().map(|&v| v as f32));
            first..points.len() as u32 / 3
        });
        let balls = balls.collect();
        Self { points, balls, carvings: vec![], jobs: vec![], corners: 0, patches: 0, finest }
    }

    /// `cuts`: how fine. The rest of `job` says what stands round the rock.
    fn order(&mut self, cuts: usize, job: Job) -> Part {
        let points = self.balls[cuts - COARSEST].clone();
        let across = 1 << (cuts - COARSEST);
        let (first, patch) = (self.corners, self.patches);
        let step = 1.107 / (1 << cuts) as f32;
        self.jobs.push(Job { step, points: points.len() as u32, ball: points.start, first, across, patch, ..job });
        self.corners += points.len() as u32;
        self.patches += 5 * across * across;
        Part { index: patch..self.patches, base: first as i32 }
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
}

impl Quarry {
    /// `fine`: see [`Effort`](crate::Effort).
    pub fn new(gpu: &Gpu, layouts: &Layouts, frame: &BindGroup, world: &World, fine: bool) -> Self {
        const JOB: u64 = size_of::<Job>() as u64;
        const JOB_SLOT: u64 = JOB.next_multiple_of(SLOT);
        let mut orders = Orders::new(if fine { FINEST } else { FINEST - 1 });
        let rocks = orders.rocks(world);
        let mut jobs = Vec::new();
        for job in &orders.jobs {
            jobs.extend(bytemuck::bytes_of(job));
            jobs.resize(jobs.len().next_multiple_of(JOB_SLOT as usize), 0);
        }
        let carvings = gpu.filled("carvings", BufferUsages::STORAGE, &orders.carvings);
        let jobs = gpu.filled("jobs", BufferUsages::UNIFORM, &jobs);
        let balls = gpu.filled("balls", BufferUsages::STORAGE, &orders.points);
        let corners = gpu.buffer("rocks", BufferUsages::STORAGE, u64::from(orders.corners) * CORNER);
        let bounds = gpu.buffer("patches", BufferUsages::STORAGE, u64::from(orders.patches) * BOUND);

        let kinds =
            [(0, Kind::Storage), (1, Kind::Slot(JOB)), (2, Kind::Storage), (3, Kind::Output), (4, Kind::Output)];
        let layout = gpu.layout("carve", ShaderStages::COMPUTE, &kinds);
        let bound = gpu.bind(
            "carve",
            &layout,
            &[
                (0, carvings.as_entire_binding()),
                (1, slot(&jobs, JOB)),
                (2, balls.as_entire_binding()),
                (3, corners.as_entire_binding()),
                (4, bounds.as_entire_binding()),
            ],
        );
        let nothing = gpu.bind("nothing", &layouts.nothing, &[]);
        let layouts = [&layouts.frame, &layouts.nothing, &layout];
        let mut encoder = gpu.encoder("carve");
        {
            let mut pass = gpu.work(&mut encoder, "carve");
            pass.set_bind_group(0, frame, &[0]);
            pass.set_bind_group(1, &nothing, &[]);
            let count = |of: fn(&Job) -> u32| orders.jobs.iter().map(of);
            for (label, source, counts) in [
                ("carve", shaders::CARVE, count(|job| job.points)),
                ("bound", shaders::BOUND, count(|job| 5 * job.across * job.across)),
            ] {
                pass.set_pipeline(&gpu.compute(label, source, &layouts, &[]));
                for (i, count) in (0..).zip(counts) {
                    pass.set_bind_group(2, &bound, &[i * JOB_SLOT as u32]);
                    pass.dispatch_workgroups(count.div_ceil(64), 1, 1);
                }
            }
        }
        gpu.submit(encoder);
        Self { rocks, corners, bounds, carvings }
    }
}
