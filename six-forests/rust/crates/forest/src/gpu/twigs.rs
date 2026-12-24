//! Single leaves on the twigs close by, where the picture of a whole spray would not do. In every frame a compute shader
//! grows them out of the sprays that are near enough and in view (see twig.wgsl), and the GPU draws what it found.
use super::{
    common::{Common, View},
    kit::{COUNTED, Gpu, Raster, Slot, solid_in_scene},
    plants::Plant,
    shapes::{Part, Shapes},
    textures::Materials,
};
use grow::{mesh::Twig, small};
use std::ops::Range;
use wgpu::{BufferUsages, VertexAttribute, VertexBufferLayout, VertexStepMode, vertex_attr_array};

/// Only so many plants, the nearest, get any.
const PLANTS: usize = 32;
/// There is room for so many leaves.
const LEAVES: u64 = 24_576;
/// `Leaf` in twig.wgsl.
const LEAF: VertexBufferLayout<'static> =
    VertexBufferLayout { array_stride: 64, step_mode: VertexStepMode::Instance, attributes: &LOOK };
const LOOK: [VertexAttribute; 7] = vertex_attr_array![
    3 => Float32x4, 4 => Snorm16x4, 5 => Snorm16x4, 6 => Snorm16x4, 7 => Float16x4, 8 => Unorm16x4, 9 => Uint32];

/// `Near` in twig.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Near {
    plant: Plant,
    first: u32,
    count: u32,
    reach: f32,
    _pad: u32,
}

pub struct Twigs {
    /// How near a leaf has to be, in metres.
    reach: f32,
    /// The plants close by, with their distance and their twigs.
    plants: Vec<(f32, Plant, Range<u32>)>,
    /// What the compute shader needs to know about them, `STRIDE` bytes apart.
    near: wgpu::Buffer,
    /// What it found, and how many of them, as arguments of an indirect draw; and the same with nothing found yet.
    leaves: wgpu::Buffer,
    draw: wgpu::Buffer,
    no_draw: wgpu::Buffer,
    sheet: Shapes,
    buffers: wgpu::BindGroup,
    grow: wgpu::ComputePipeline,
    trim: wgpu::ComputePipeline,
    shape: wgpu::RenderPipeline,
    light: wgpu::RenderPipeline,
}

impl Twigs {
    /// Dynamic uniform offsets must be multiples of this.
    const STRIDE: usize = 256;

    /// `twigs` are those of all meshes, one after the other.
    pub fn new(gpu: &Gpu, materials: &Materials, twigs: &[Twig]) -> Self {
        let sheet = Shapes::new(gpu, "leaf", &[small::sheet(2, 2)], 3);
        let no_draw: Vec<_> = sheet.parts.iter().map(Part::no_draw).collect();
        let no_draw = gpu.buffer("no leaves", bytemuck::cast_slice(&no_draw), BufferUsages::COPY_SRC);
        let draw = gpu.space("leaves to draw", no_draw.size(), COUNTED);
        let twigs = gpu.buffer("twigs", bytemuck::cast_slice(twigs), BufferUsages::STORAGE);
        let room = (PLANTS * Self::STRIDE) as u64;
        let near = gpu.space("plants close by", room, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let leaves = gpu.space("leaves", LEAVES * LEAF.array_stride, BufferUsages::STORAGE | BufferUsages::VERTEX);

        let layout = gpu.layout("twigs", &[Slot::Read, Slot::UniformAt, Slot::Write, Slot::Write]);
        let one =
            wgpu::BufferBinding { buffer: &near, offset: 0, size: wgpu::BufferSize::new(size_of::<Near>() as u64) };
        let buffers = gpu.bind(
            "twigs",
            &layout,
            &[
                twigs.as_entire_binding(),
                wgpu::BindingResource::Buffer(one),
                leaves.as_entire_binding(),
                draw.as_entire_binding(),
            ],
        );
        let shader = gpu.shader("twig", &["PLACE"]);
        let groups = [&materials.plants_layout, &layout];
        let grow = gpu.compute("twigs", &shader, "cs_twigs", &groups, &[super::plants::TREES]);
        let trim = gpu.compute("trim twigs", &shader, "cs_trim", &groups, &[]);

        let shader = gpu.shader("twig", &[]);
        let light = Raster {
            groups: &[&materials.plants_layout],
            buffers: &[Shapes::PLACE, LEAF],
            ..solid_in_scene("leaves", &shader, ["vs_twig", "fs_twig"])
        };
        let shape = gpu.raster(&Raster { fs: Some("fs_twig_shape"), ..light.clone() }.cut_out());
        let light = gpu.raster(&light.on_shape());
        Twigs { reach: 0.0, plants: Vec::new(), near, leaves, draw, no_draw, sheet, buffers, grow, trim, shape, light }
    }

    /// Start over for a new frame.
    pub fn clear(&mut self, reach: f32) {
        self.reach = reach;
        self.plants.clear();
    }

    pub fn reach(&self) -> f32 {
        self.reach
    }

    /// A plant whose `twigs` may be near enough.
    pub fn add(&mut self, distance: f32, plant: &Plant, twigs: Range<u32>) {
        self.plants.push((distance, *plant, twigs));
    }

    /// Hand the plants to the GPU.
    pub fn flush(&mut self, gpu: &Gpu) {
        self.plants.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        self.plants.truncate(PLANTS);
        let mut bytes = vec![0; self.plants.len() * Self::STRIDE];
        for (room, (_, plant, twigs)) in bytes.chunks_exact_mut(Self::STRIDE).zip(&self.plants) {
            let near =
                Near { plant: *plant, first: twigs.start, count: twigs.len() as u32, reach: self.reach, _pad: 0 };
            room[..size_of::<Near>()].copy_from_slice(bytemuck::bytes_of(&near));
        }
        gpu.queue.write_buffer(&self.near, 0, &bytes);
    }

    /// Let the GPU grow the leaves.
    pub fn grow(&self, enc: &mut wgpu::CommandEncoder, common: &Common, materials: &Materials) {
        if self.plants.is_empty() {
            return;
        }
        enc.copy_buffer_to_buffer(&self.no_draw, 0, &self.draw, 0, None);
        let label = Some("twigs");
        let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label, timestamp_writes: None });
        pass.set_bind_group(0, &common.blank, &[Common::offset(View::Camera)]);
        pass.set_bind_group(1, &materials.plants, &[]);
        pass.set_pipeline(&self.grow);
        for (i, (.., twigs)) in self.plants.iter().enumerate() {
            pass.set_bind_group(2, &self.buffers, &[(i * Self::STRIDE) as u32]);
            pass.dispatch_workgroups((twigs.len() as u32).div_ceil(64), 1, 1);
        }
        pass.set_pipeline(&self.trim);
        pass.dispatch_workgroups(1, 1, 1);
    }

    /// Draw only where the leaves are. Comes before anything is lit.
    pub fn draw_shapes(&self, pass: &mut wgpu::RenderPass) {
        self.paint(pass, &self.shape);
    }

    /// Light what shows of them.
    pub fn draw(&self, pass: &mut wgpu::RenderPass) {
        self.paint(pass, &self.light);
    }

    fn paint(&self, pass: &mut wgpu::RenderPass, pipeline: &wgpu::RenderPipeline) {
        if self.plants.is_empty() {
            return;
        }
        pass.set_pipeline(pipeline);
        self.sheet.bind(pass);
        pass.set_vertex_buffer(1, self.leaves.slice(..));
        pass.draw_indexed_indirect(&self.draw, 0);
    }
}
