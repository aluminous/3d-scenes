//! The things in and on the water, as the graphics chip keeps them, and the ways to look at them.

use std::cell::RefCell;
use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use glam::{Vec3, vec3};
use half::f16;
use wgpu::*;

use super::gpu::*;
use super::shoal::Shoal;
use crate::math::{M4, V3};
use crate::things::{self, Rig};

/// Where a corner is, in the box around its model, and how it moves. Shadows need no more than that.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spot {
    place: [u16; 4],
    rig: [f16; 4],
}
/// What it looks like: its normal, folded flat, and its paint.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Look {
    normal: [i16; 2],
    paint: [u8; 4],
}
/// What places a copy.
type Placed = [[f32; 4]; 5];

const fn list<T>(step_mode: VertexStepMode, attributes: &[VertexAttribute]) -> Option<VertexBufferLayout<'_>> {
    Some(VertexBufferLayout { array_stride: size_of::<T>() as u64, step_mode, attributes })
}
pub const BUFFERS: [Option<VertexBufferLayout>; 3] = [
    list::<Spot>(VertexStepMode::Vertex, &vertex_attr_array![0 => Unorm16x4, 1 => Float16x4]),
    list::<Look>(VertexStepMode::Vertex, &vertex_attr_array![2 => Snorm16x2, 3 => Unorm8x4]),
    list::<Placed>(VertexStepMode::Instance, &vertex_attr_array![4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4]),
];

/// See its namesake in things.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Kind {
    pivots: [[f32; 4]; 4],
    axes: [[f32; 4]; 4],
    low: [f32; 3],
    lag: f32,
    size: [f32; 3],
    rig: u32,
    gloss: [f32; 3],
    sideways: u32,
    skin: u32,
    _gap: [u32; 19], // up to STRIDE
}

/// Where the model of a kind is in the buffers: its closed shapes, and its thin ones.
struct Part {
    index: [Range<u32>; 2],
    base: i32,
}

/// All that lives in one cube.
pub struct Things {
    parts: Vec<Part>,
    spots: Buffer,
    looks: Buffer,
    index: Buffer,
    /// Of the numbers in there.
    format: IndexFormat,
    kinds: BindGroup,
    copies: RefCell<Copies>,
    /// In a cube that has one.
    shoal: Option<Shoal>,
}
struct Copies {
    buffer: Buffer,
    all: Vec<Placed>,
    /// Of each kind.
    of: Vec<Range<u32>>,
}

impl Things {
    pub fn new(gpu: &Gpu, layout: &BindGroupLayout, kinds: &[things::Kind]) -> Self {
        let (mut spots, mut looks, mut index, mut parts, mut about) = (vec![], vec![], vec![], vec![], vec![]);
        for k in kinds {
            let m = &k.model;
            let mut add = |list: &[u32]| {
                let first = index.len() as u32;
                index.extend_from_slice(list);
                first..index.len() as u32
            };
            parts.push(Part { index: [add(&m.index), add(&m.thin)], base: spots.len() as i32 });
            let places = || m.position.iter().map(|p| Vec3::from(*p));
            let low = places().fold(Vec3::MAX, Vec3::min);
            let size = (places().fold(low, Vec3::max) - low).max(Vec3::splat(1e-6));
            let into = |p: Vec3| ((p - low) / size * 65535.0).round().extend(0.0).to_array().map(|a| a as u16);
            spots.extend(places().zip(&m.rig).map(|(p, rig)| Spot { place: into(p), rig: rig.map(f16::from_f32) }));
            looks.extend(m.normal.iter().zip(&m.paint).map(|(n, paint)| Look { normal: folded(Vec3::from(*n)), paint: *paint }));

            let mut kind = Kind { low: low.into(), size: size.into(), gloss: k.gloss, skin: k.skin as u32, ..Zeroable::zeroed() };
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
        let (index, format) = gpu.indices(&index);
        Things {
            parts,
            spots: gpu.filled(&spots, BufferUsages::VERTEX),
            looks: gpu.filled(&looks, BufferUsages::VERTEX),
            index,
            format,
            kinds: gpu.bind(layout, &[one_of(&about)]),
            copies: RefCell::new(Copies { buffer: room_for(gpu, 64), all: vec![], of: vec![] }),
            shoal: kinds.iter().find_map(|k| k.shoal.as_ref()).map(|s| Shoal::new(gpu, s, size_of::<Placed>())),
        }
    }

    /// Lets the shoal swim on until this time.
    pub fn swim(&self, gpu: &Gpu, to: &mut CommandEncoder, kinds: &[things::Kind], time: f64) {
        if let (Some(shoal), Some(about)) = (&self.shoal, kinds.iter().find_map(|k| k.shoal.as_ref())) {
            shoal.swim(gpu, to, about, time);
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
            copies.of.push(k.shoal.as_ref().map_or(first..copies.all.len() as u32, |s| 0..s.count));
        }
        if copies.buffer.size() < size_of_val(&copies.all[..]) as u64 {
            copies.buffer = room_for(gpu, copies.all.len().next_power_of_two());
        }
        gpu.queue.write_buffer(&copies.buffer, 0, bytemuck::cast_slice(&copies.all));
    }

    /// Draws the kinds that are wanted, with one pipeline for closed shapes and another one for thin ones.
    pub fn draw(&self, pass: &mut RenderPass, pipelines: [&RenderPipeline; 2], kinds: &[things::Kind], wanted: fn(&things::Kind) -> bool) {
        let copies = self.copies.borrow();
        for (i, list) in (0..).zip([&self.spots, &self.looks]) {
            pass.set_vertex_buffer(i, list.slice(..));
        }
        pass.set_index_buffer(self.index.slice(..), self.format);
        for (shapes, pipeline) in pipelines.into_iter().enumerate() {
            pass.set_pipeline(pipeline);
            for (i, ((k, part), of)) in (0..).zip(kinds.iter().zip(&self.parts).zip(&copies.of)) {
                let index = part.index[shapes].clone();
                if wanted(k) && !of.is_empty() && !index.is_empty() {
                    let placed = self.shoal.as_ref().filter(|_| k.shoal.is_some()).map_or(&copies.buffer, |s| &s.fish);
                    pass.set_vertex_buffer(2, placed.slice(..));
                    pass.set_bind_group(3, &self.kinds, &[i * STRIDE as u32]);
                    pass.draw_indexed(index, part.base, of.clone());
                }
            }
        }
    }
}

/// A direction as a point of a square: an octahedron, folded flat. See normal_of() in things.wgsl.
fn folded(n: Vec3) -> [i16; 2] {
    let n = n / n.abs().element_sum();
    let n = if n.z < 0.0 { vec3(1.0 - n.y.abs(), 1.0 - n.x.abs(), 0.0) * n.signum() } else { n };
    [n.x, n.y].map(|a| (a * 32767.0).round() as i16)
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
