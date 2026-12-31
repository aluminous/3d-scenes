//! The color of the air before whatever one sees, for all of the picture at once: it changes slowly from one side of it to the
//! other, and to work it out for every pixel of ground takes a fifth of the time for all of that. It lies in the last layer of
//! the picture of the sky (`sky.rs`), where `common.wgsl` looks it up (`air_at`).

use crate::gpu::*;
use crate::sky::{self, Sky};
use wgpu::*;

pub struct Haze {
    step: ComputePipeline,
    groups: [BindGroup; 2],
}

impl Haze {
    /// `common`: what all shaders know.
    pub fn new(gpu: &Gpu, common: &str, sky: &Sky, frame: &Buffer, samplers: &[Sampler; 3]) -> Self {
        use Kind::{Canvas, Layers, Sampler, Texture, Uniform};
        // the first of what `common.wgsl` reads
        let kinds = [Uniform, Uniform, Sampler, Sampler, Layers, Texture];
        let reads = gpu.layout("haze", ShaderStages::COMPUTE, &kinds);
        let writes = gpu.layout("haze out", ShaderStages::COMPUTE, &[Canvas]);
        let layers = |from: u32, many: u32| {
            sky.all.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2Array),
                base_array_layer: from,
                array_layer_count: Some(many),
                ..Default::default()
            })
        };
        let read = gpu.bind(
            "haze",
            &reads,
            &[
                frame.as_entire_binding(),
                sky.light.as_entire_binding(),
                BindingResource::Sampler(&samplers[0]),
                BindingResource::Sampler(&samplers[1]),
                seen(&layers(0, sky::HAZE)),
                seen(&sky.into),
            ],
        );
        let write = gpu.bind("haze out", &writes, &[seen(&layers(sky::HAZE, 1))]);
        let text = format!("{common}{}", include_str!("shaders/haze.wgsl"));
        let [step] = gpu.steps("haze", &text, &[&reads, &writes], ["cs"]);
        Self { step, groups: [read, write] }
    }

    pub fn draw(&self, gpu: &Gpu, encoder: &mut CommandEncoder) {
        let [w, h] = sky::PICTURE;
        let mut pass = gpu.work(encoder, "haze");
        pass.set_pipeline(&self.step);
        pass.set_bind_group(0, &self.groups[0], &[]);
        pass.set_bind_group(1, &self.groups[1], &[]);
        pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
    }
}
