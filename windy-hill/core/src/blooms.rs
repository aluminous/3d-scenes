//! The flowers near us, one record to each. The processor picks them (`flowers.rs`), then the graphics card works out for each how
//! the wind bends it (`bend.wgsl`): once, not for every corner of its petals.

use crate::flowers::{Flower, KINDS};
use crate::gpu::*;
use crate::programs::Layouts;
use crate::shaders;
use wgpu::*;

pub struct Blooms {
    program: ComputePipeline,
    layout: BindGroupLayout,
    bound: BindGroup,
    flowers: Stream,
}

impl Blooms {
    pub fn new(gpu: &Gpu, layouts: &Layouts) -> Self {
        let layout = gpu.layout("blooms", ShaderStages::COMPUTE, &[(0, Kind::Output)]);
        let flowers = Stream::new(gpu, "blooms", 1 << 16);
        Self {
            program: gpu.compute("bend", shaders::BEND, &[&layouts.frame, &layout], &[]),
            bound: Self::bind(gpu, &layout, &flowers),
            layout,
            flowers,
        }
    }

    fn bind(gpu: &Gpu, layout: &BindGroupLayout, flowers: &Stream) -> BindGroup {
        gpu.bind("blooms", layout, &[(0, flowers.buffer.as_entire_binding())])
    }

    /// Takes the flowers of this frame and bends them. Returns where each kind begins, and where the last one ends.
    pub fn bend(
        &mut self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        frame: &BindGroup,
        kinds: &[Vec<Flower>; KINDS],
    ) -> [u32; KINDS + 1] {
        let mut first = [0; KINDS + 1];
        for (i, flowers) in kinds.iter().enumerate() {
            first[i + 1] = first[i] + flowers.len() as u32;
        }
        if first[KINDS] > 0 {
            if self.flowers.write(gpu, &kinds.concat()) {
                self.bound = Self::bind(gpu, &self.layout, &self.flowers);
            }
            let mut pass = gpu.work(encoder, "bend");
            pass.set_pipeline(&self.program);
            pass.set_bind_group(0, frame, &[0]);
            pass.set_bind_group(1, &self.bound, &[]);
            pass.dispatch_workgroups(first[KINDS].div_ceil(64), 1, 1);
        }
        first
    }

    pub fn buffer(&self) -> &Buffer {
        &self.flowers.buffer
    }
}
