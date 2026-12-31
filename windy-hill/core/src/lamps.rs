//! At night fireflies light up what is round them. `gather.wgsl` notes which of them reach into each cell of a square round the visitor,
//! and the pass that draws the ink looks for every pixel at those near it (`ink.wgsl`).

use crate::gpu::*;
use crate::programs::Layouts;
use crate::shaders;
use wgpu::*;

/// Cells of the square, and fireflies noted for each at most.
pub const ACROSS: u32 = 32;
const CELLS: u32 = ACROSS * ACROSS;
pub const MOST: u32 = 16;
/// How many hang in the air at night, and how much dust while the sun is low and by day.
pub const FLIES: u32 = 520;
pub const FLIES_LOW: u32 = 260;
pub const FLIES_DAY: u32 = 70;

pub struct Lamps {
    program: ComputePipeline,
    bound: BindGroup,
    pub near: Buffer,
}

impl Lamps {
    pub fn new(gpu: &Gpu, layouts: &Layouts) -> Self {
        let layout = gpu.layout("lamps", ShaderStages::COMPUTE, &[(0, Kind::Output)]);
        let near = gpu.buffer("lamps", BufferUsages::STORAGE, u64::from(CELLS * MOST) * 16);
        Self {
            program: gpu.compute("lamps", shaders::GATHER, &[&layouts.frame, &layout], &[]),
            bound: gpu.bind("lamps", &layout, &[(0, near.as_entire_binding())]),
            near,
        }
    }

    pub fn gather(&self, gpu: &Gpu, encoder: &mut CommandEncoder, frame: &BindGroup) {
        let mut pass = gpu.work(encoder, "lamps");
        pass.set_pipeline(&self.program);
        pass.set_bind_group(0, frame, &[0]);
        pass.set_bind_group(1, &self.bound, &[]);
        pass.dispatch_workgroups(CELLS / 64, 1, 1);
    }
}
