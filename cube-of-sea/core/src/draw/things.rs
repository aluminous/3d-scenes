//! The things in and on the water, as the graphics chip keeps them, and the ways to look at them.

use std::cell::RefCell;
use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use wgpu::*;

use super::gpu::*;
use crate::math::{M4, V3};
use crate::things::{self, Rig};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Corner {
    place: [f32; 3],
    normal: [f32; 3],
    paint: [u8; 4],
    rig: [f32; 4],
}
/// What places a copy.
type Placed = [[f32; 4]; 5];

pub const BUFFERS: [Option<VertexBufferLayout>; 2] = [
    Some(VertexBufferLayout { array_stride: size_of::<Corner>() as u64, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Float32x4] }),
    Some(VertexBufferLayout { array_stride: size_of::<Placed>() as u64, step_mode: VertexStepMode::Instance, attributes: &vertex_attr_array![4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4] }),
];

/// See its namesake in things.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Kind {
    pivots: [[f32; 4]; 4],
    axes: [[f32; 4]; 4],
    gloss: [f32; 3],
    rig: u32,
    lag: f32,
    sideways: u32,
    skin: u32,
    _gap: [u32; 25], // up to STRIDE
}

/// Where the model of a kind is in the buffers: its closed shapes, and its thin ones.
struct Part {
    index: [Range<u32>; 2],
    base: i32,
}

/// All that lives in one cube.
pub struct Things {
    parts: Vec<Part>,
    corners: Buffer,
    index: Buffer,
    kinds: BindGroup,
    copies: RefCell<Copies>,
}
struct Copies {
    buffer: Buffer,
    all: Vec<Placed>,
    /// Of each kind.
    of: Vec<Range<u32>>,
}

impl Things {
    pub fn new(gpu: &Gpu, layout: &BindGroupLayout, kinds: &[things::Kind]) -> Self {
        let (mut corners, mut index, mut parts, mut about) = (vec![], vec![], vec![], vec![]);
        for k in kinds {
            let m = &k.model;
            let mut add = |list: &[u32]| {
                let first = index.len() as u32;
                index.extend_from_slice(list);
                first..index.len() as u32
            };
            parts.push(Part { index: [add(&m.index), add(&m.thin)], base: corners.len() as i32 });
            corners.extend((0..m.position.len()).map(|i| Corner { place: m.position[i], normal: m.normal[i], paint: m.paint[i], rig: m.rig[i] }));

            let mut kind = Kind { gloss: k.gloss, skin: k.skin as u32, ..Zeroable::zeroed() };
            match k.rig {
                Rig::Still => {}
                Rig::Solid(joints) => {
                    let row = |v: V3| v.as_vec3().extend(0.0).to_array();
                    kind.rig = 1;
                    kind.pivots = joints.map(|(pivot, _)| row(pivot));
                    kind.axes = joints.map(|(_, axis)| row(axis.normalize_or_zero()));
                }
                Rig::Spine { lag, sideways } => (kind.rig, kind.lag, kind.sideways) = (2, lag, sideways as u32),
            }
            about.push(kind);
        }
        let about = gpu.filled(&about, BufferUsages::UNIFORM);
        Things {
            parts,
            corners: gpu.filled(&corners, BufferUsages::VERTEX),
            index: gpu.filled(&index, BufferUsages::INDEX),
            kinds: gpu.bind(layout, &[one_of(&about)]),
            copies: RefCell::new(Copies { buffer: room_for(gpu, 64), all: vec![], of: vec![] }),
        }
    }

    /// Takes over where everything is now.
    pub fn place(&self, gpu: &Gpu, kinds: &[things::Kind]) {
        let copies = &mut *self.copies.borrow_mut();
        copies.all.clear();
        copies.of.clear();
        for k in kinds {
            let first = copies.all.len() as u32;
            copies.all.extend_from_slice(&k.copies);
            copies.of.push(first..copies.all.len() as u32);
        }
        if copies.buffer.size() < size_of_val(&copies.all[..]) as u64 {
            copies.buffer = room_for(gpu, copies.all.len().next_power_of_two());
        }
        gpu.queue.write_buffer(&copies.buffer, 0, bytemuck::cast_slice(&copies.all));
    }

    /// Draws the kinds that are wanted, with one pipeline for closed shapes and another one for thin ones.
    pub fn draw(&self, pass: &mut RenderPass, pipelines: [&RenderPipeline; 2], kinds: &[things::Kind], wanted: fn(&things::Kind) -> bool) {
        let copies = self.copies.borrow();
        pass.set_vertex_buffer(0, self.corners.slice(..));
        pass.set_vertex_buffer(1, copies.buffer.slice(..));
        pass.set_index_buffer(self.index.slice(..), IndexFormat::Uint32);
        for (shapes, pipeline) in pipelines.into_iter().enumerate() {
            pass.set_pipeline(pipeline);
            for (i, ((k, part), of)) in (0..).zip(kinds.iter().zip(&self.parts).zip(&copies.of)) {
                let index = part.index[shapes].clone();
                if wanted(k) && !of.is_empty() && !index.is_empty() {
                    pass.set_bind_group(3, &self.kinds, &[i * STRIDE as u32]);
                    pass.draw_indexed(index, part.base, of.clone());
                }
            }
        }
    }
}

fn room_for(gpu: &Gpu, copies: usize) -> Buffer {
    gpu.buffer((copies * size_of::<Placed>()) as u64, BufferUsages::VERTEX)
}

/// One way of looking at them, see its namesake in things.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Way {
    view: [[f32; 4]; 4],
    plane: [f32; 4],
    edge: f32,
    via: u32,
    water: u32,
    _gap: [u32; 41], // up to STRIDE
}

impl Way {
    pub fn straight(view: M4) -> Self {
        Way { view: view.as_mat4().to_cols_array_2d(), ..Zeroable::zeroed() }
    }
    /// The shadows of what is in the water.
    pub fn sunk(view: M4) -> Self {
        Way { water: 1, ..Way::straight(view) }
    }
    /// Through a flat side of the water, at a distance from the origin along n. The view ends at the edge of that side.
    pub fn through(view: M4, n: V3, distance: f64, edge: f32) -> Self {
        Way { via: 1, plane: n.as_vec3().extend(distance as f32).to_array(), edge, ..Way::straight(view) }
    }
    /// As flat water mirrors it.
    pub fn mirrored(view: M4) -> Self {
        Way { via: 2, ..Way::straight(view) }
    }
}
