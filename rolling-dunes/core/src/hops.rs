//! Grains that hop over the sand, close to the eye: a compute shader works out where each of them is (`hops.wgsl`), so that this
//! is done once and not for each corner of what is drawn of it (`hopping.wgsl`).

use crate::gpu::*;
use wgpu::*;

/// So many grains: one of four hops by itself, the others are knocked loose where it lands.
const HOPS: u32 = 5 * 800 * 4;
/// Numbers for each (`Grain` in `hop.wgsl`).
const EACH: usize = 5 * 4;

pub struct Hops {
    step: ComputePipeline,
    look: RenderPipeline,
    /// For whoever works them out, and for whoever draws them.
    groups: [BindGroup; 2],
}

impl Hops {
    /// `common`: what all shaders know; `look`: how the finished picture is drawn. `all`: the layout of what all shaders read, and
    /// `beside` of what rocks do to the sand (`outcrops.rs`).
    pub fn new(gpu: &Gpu, common: &str, all: &BindGroupLayout, beside: &BindGroupLayout, look: Look) -> Self {
        let writes = gpu.layout("hops", ShaderStages::COMPUTE, &[Kind::Output]);
        let reads = gpu.layout("hops", ShaderStages::VERTEX, &[Kind::Input]);
        let own =
            [include_str!("shaders/beside.wgsl"), include_str!("shaders/hop.wgsl"), include_str!("shaders/hops.wgsl")];
        let [step] = gpu.steps("hops", &(common.to_owned() + &own.concat()), &[all, &writes, beside], ["cs"]);
        let grains = gpu.buffer("hops", BufferUsages::STORAGE, HOPS as usize * EACH * 4);
        let groups = [&writes, &reads].map(|layout| gpu.bind("hops", layout, &[grains.as_entire_binding()]));
        let layouts: Vec<_> = look.layouts.iter().copied().chain([&reads]).collect();
        let look = gpu.pipeline(&Look {
            label: "hops",
            vertex: "vs_hop",
            fragment: "fs_hop",
            layouts: &layouts,
            strip: true,
            blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            ..look
        });
        Self { step, look, groups }
    }

    /// `all`: what all shaders read; `beside`: what rocks do to the sand.
    pub fn step(&self, gpu: &Gpu, encoder: &mut CommandEncoder, all: &BindGroup, beside: &BindGroup) {
        let mut pass = gpu.work(encoder, "hops");
        pass.set_pipeline(&self.step);
        pass.set_bind_group(0, all, &[]);
        pass.set_bind_group(1, &self.groups[0], &[]);
        pass.set_bind_group(2, beside, &[]);
        pass.dispatch_workgroups(HOPS.div_ceil(64), 1, 1);
    }

    /// Over the finished picture, with the same groups.
    pub fn draw(&self, pass: &mut RenderPass) {
        pass.set_pipeline(&self.look);
        pass.set_bind_group(2, &self.groups[1], &[]);
        pass.draw(0..4, 0..HOPS);
    }
}
