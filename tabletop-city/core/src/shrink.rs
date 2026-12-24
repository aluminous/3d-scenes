//! The smaller versions of pictures, worked out by a compute shader.

use wgpu::*;

use crate::gpu::*;

pub struct Shrink {
    layout: BindGroupLayout,
    pipeline: ComputePipeline,
}
impl Shrink {
    pub fn new(gpu: &Gpu, format: TextureFormat, name: &str) -> Self {
        let source = include_str!("shaders/shrink.wgsl").replace("FORMAT", name);
        let layout = gpu.layout("shrink", ShaderStages::COMPUTE, &[Kind::Layers, Kind::Canvas(format)]);
        let pipeline = gpu.compute("shrink", &gpu.module("shrink", &[&source]), &[&layout]);
        Self { layout, pipeline }
    }
    /// What `run` needs to know of a texture, or of a stack of them.
    pub fn prepare(&self, gpu: &Gpu, texture: &Texture) -> Vec<(BindGroup, [u32; 3])> {
        let level = |l| {
            texture.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2Array),
                base_mip_level: l,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let step = |l| {
            let (from, to) = (level(l - 1), level(l));
            let size = texture.size().mip_level_size(l, TextureDimension::D2);
            let resources = [BindingResource::TextureView(&from), BindingResource::TextureView(&to)];
            let groups = [size.width.div_ceil(8), size.height.div_ceil(8), texture.depth_or_array_layers()];
            (gpu.bind("shrink", &self.layout, &resources), groups)
        };
        (1..texture.mip_level_count()).map(step).collect()
    }
    pub fn run(&self, gpu: &Gpu, encoder: &mut CommandEncoder, steps: &[(BindGroup, [u32; 3])]) {
        let mut pass = gpu.work(encoder, "shrink");
        pass.set_pipeline(&self.pipeline);
        for (group, [x, y, z]) in steps {
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(*x, *y, *z);
        }
    }
}
