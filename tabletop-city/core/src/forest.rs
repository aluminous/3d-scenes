//! Trees. There are too many to draw them all, or to let the processor look at each: for every picture a compute
//! shader picks those that can be seen and a shape that is fine enough, and the graphics card draws its own lists.

use bytemuck::{Pod, Zeroable};
use tabletop_gen::actors::{tree, Grove};
use tabletop_gen::draw::{Mesh, Placed, TreeVertex};
use wgpu::util::DrawIndexedIndirectArgs;
use wgpu::*;

use crate::gpu::*;
use crate::math::*;
use crate::shapes::*;
use crate::stage::Part;

/// Broadleaves, conifers, palms.
const KINDS: usize = 3;
/// Shapes for far away, for the middle, and for close by.
const LEVELS: usize = 3;

/// How finely trees are drawn, seen from here.
#[derive(Clone, Copy, Debug)]
pub struct Detail {
    pub eye: P3,
    /// those that are closer show their finest shape
    pub fine: f64,
    /// those whose size is less than this part of their distance show the simplest one
    pub small: f64,
}
impl Detail {
    /// The simplest shapes for all of them.
    pub const COARSE: Self = Self { eye: [0.0; 3], fine: 0.0, small: 1e9 };
}

/// For `shaders/pick.wgsl`; the order is that of the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Ask {
    sides: [[f32; 4]; 6],
    eye: [f32; 3],
    fine: f32,
    starts: [u32; 4],
    small: f32,
    _pad: [u32; 3],
}

/// The trees that one pass draws.
struct Pick {
    ask: Buffer,
    lists: Buffer,
    draws: Buffer,
    group: BindGroup,
}
impl Drop for Pick {
    fn drop(&mut self) {
        [&self.ask, &self.lists, &self.draws].into_iter().for_each(Buffer::destroy);
    }
}
pub struct Forest {
    /// where each tree stands; those of a kind follow each other
    pub places: Buffer,
    pub list: Vec<Placed>,
    /// the finest shape of each kind
    fine: [Shape; KINDS],
    /// a ball round each
    balls: Buffer,
    starts: [u32; KINDS + 1],
    /// the draws before anything is on the lists
    empty: Buffer,
    picks: [Pick; 3],
    pipeline: ComputePipeline,
}

impl Drop for Forest {
    fn drop(&mut self) {
        [&self.places, &self.balls, &self.empty].into_iter().for_each(Buffer::destroy);
    }
}

impl Forest {
    pub fn new(gpu: &Gpu, groves: &[Grove], shapes: &mut Shapes) -> Self {
        let mut places: Vec<Placed> = vec![];
        let mut balls: Vec<[f32; 4]> = vec![];
        let mut starts = [0; KINDS + 1];
        let mut fine: [Shape; KINDS] = Default::default();
        let mut draws = vec![];
        for kind in 0..KINDS {
            let mesh = |detail| tree(detail, kind as u8, 5.0 + kind as f64);
            let ball = Ball::round(mesh(2).v.iter().map(|v| v.pos));
            for t in groves.iter().filter(|g| usize::from(g.kind) == kind).flat_map(|g| &g.list) {
                let Ball { p, r } = ball.placed(t);
                balls.push([p[0], p[1], p[2], r].map(|v| v as f32));
                places.push(*t);
            }
            starts[kind + 1] = places.len() as u32;
            let levels = [far_shape(kind), mesh(1), mesh(2)].map(|m| shapes.tree(&m));
            fine[kind] = levels[LEVELS - 1].clone();
            for shape in levels {
                draws.push(DrawIndexedIndirectArgs {
                    index_count: shape.indices.len() as u32,
                    instance_count: 0,
                    first_index: shape.indices.start,
                    base_vertex: shape.base,
                    first_instance: 0,
                });
            }
        }
        let list = places.clone();
        // buffers must not be empty
        balls.resize(balls.len().max(1), [0.0; 4]);
        places.resize(places.len().max(1), Placed::zeroed());

        let kinds = [Kind::Uniform, Kind::List, Kind::Tally, Kind::Tally];
        let layout = gpu.layout("pick", ShaderStages::COMPUTE, &kinds);
        let module = gpu.module("pick", &[include_str!("shaders/pick.wgsl")]);
        let balls = gpu.filled("balls", BufferUsages::STORAGE, &balls);
        let draws: Vec<u8> = draws.iter().flat_map(|d| d.as_bytes()).copied().collect();
        let pick = |_| {
            let ask = gpu.buffer("ask", BufferUsages::UNIFORM, size_of::<Ask>() as u64);
            let usage = BufferUsages::STORAGE | BufferUsages::VERTEX;
            let lists = gpu.buffer("lists of trees", usage, places.len() as u64 * 4 * LEVELS as u64);
            let usage = BufferUsages::STORAGE | BufferUsages::INDIRECT;
            let draws = gpu.buffer("draws", usage, draws.len() as u64);
            let resources = [&ask, &balls, &lists, &draws].map(Buffer::as_entire_binding);
            let group = gpu.bind("pick", &layout, &resources);
            Pick { ask, lists, draws, group }
        };
        Self {
            picks: [0, 1, 2].map(pick),
            starts,
            empty: gpu.filled("no trees", BufferUsages::COPY_SRC, &draws),
            places: gpu.filled("trees", BufferUsages::STORAGE, &places),
            list,
            fine,
            pipeline: gpu.compute("pick", &module, &[&layout]),
            balls,
        }
    }

    /// The finest shape of each kind of tree, and how many there are of it.
    pub fn kinds(&self) -> [(Shape, u32); KINDS] {
        std::array::from_fn(|kind| (self.fine[kind].clone(), self.starts[kind + 1] - self.starts[kind]))
    }
    fn of(&self, part: Part) -> Option<&Pick> {
        match part {
            Part::Picture | Part::Shapes => Some(&self.picks[0]),
            Part::Still => Some(&self.picks[1]),
            Part::Lasting => Some(&self.picks[2]),
            Part::Movers => None,
        }
    }
    /// Picks the trees for one pass.
    pub fn pick(&self, gpu: &Gpu, encoder: &mut CommandEncoder, part: Part, seen: &Sides, detail: &Detail) {
        let Some(pick) = self.of(part) else { return };
        let ask = Ask {
            sides: seen.0.map(|s| s.map(|v| v as f32)),
            eye: detail.eye.map(|v| v as f32),
            fine: detail.fine as f32,
            starts: self.starts,
            small: detail.small as f32,
            _pad: [0; 3],
        };
        gpu.write(&pick.ask, &[ask]);
        encoder.copy_buffer_to_buffer(&self.empty, 0, &pick.draws, 0, self.empty.size());
        let mut pass = gpu.work(encoder, "pick");
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &pick.group, &[]);
        pass.dispatch_workgroups(self.starts[KINDS].div_ceil(64), 1, 1);
    }
    /// Draws the trees that were picked. Their corners must be bound, and `places` for the shader.
    pub fn draw(&self, pass: &mut RenderPass, part: Part) {
        let Some(pick) = self.of(part) else { return };
        for kind in 0..KINDS {
            let (start, end) = (u64::from(self.starts[kind]), u64::from(self.starts[kind + 1]));
            // near ones first
            for level in (0..LEVELS).rev().filter(|_| end > start) {
                let from = start * LEVELS as u64 + level as u64 * (end - start);
                pass.set_vertex_buffer(2, pick.lists.slice(from * 4..(from + end - start) * 4));
                let draw = (kind * LEVELS + level) * size_of::<DrawIndexedIndirectArgs>();
                pass.draw_indexed_indirect(&pick.draws, draw as u64);
            }
        }
    }
}

/// A tree that covers a few pixels: no trunk, and a crown with few corners that is as large as the others look.
fn far_shape(kind: usize) -> Mesh<TreeVertex> {
    let mut m = tree(0, kind as u8, 5.0 + kind as f64);
    let crown = |t: &&[u32]| m.v[t[0] as usize].uv[1] < 0.5;
    m.idx = m.idx.chunks_exact(3).filter(crown).flatten().copied().collect();
    if kind == 0 {
        for v in &mut m.v {
            v.pos = [v.pos[0] * 1.1, 5.6 + (v.pos[1] - 5.6) * 1.1, v.pos[2] * 1.1];
        }
    }
    m
}
