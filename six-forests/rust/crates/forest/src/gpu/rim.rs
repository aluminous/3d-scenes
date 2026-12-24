//! Cuts gullies into the steep rim of the map, which the CPU grows too smooth for rock.
use super::{
    kit::{Gpu, Slot, draw_into},
    textures::one_level,
};
use wgpu::{BindingResource, LoadOp, Texture, TextureFormat};

pub struct Rim {
    layout: wgpu::BindGroupLayout,
    cut: wgpu::RenderPipeline,
    lean: wgpu::RenderPipeline,
}

impl Rim {
    pub const HEIGHT: TextureFormat = TextureFormat::R32Float;
    pub const SLOPE: TextureFormat = TextureFormat::Rgba8Unorm;

    pub fn new(gpu: &Gpu) -> Self {
        let layout = gpu.layout("rim", &[Slot::Raw, Slot::Raw]);
        let shader = gpu.shader("rim", &[]);
        let cut = gpu.tool("cut the rim", &shader, "fs_cut", &layout, Self::HEIGHT);
        let lean = gpu.tool("slopes of the rim", &shader, "fs_lean", &layout, Self::SLOPE);
        Rim { layout, cut, lean }
    }

    /// Each pair is a map of heights and one of slopes. Only the largest level of `to` is drawn.
    pub fn cut(&self, gpu: &Gpu, grown: [&Texture; 2], to: [&Texture; 2]) {
        let [heights, slopes] = grown.map(|map| one_level(map, 0, 0));
        let [new_heights, new_slopes] = to.map(|map| one_level(map, 0, 0));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for (pipeline, heights, to) in [(&self.cut, &heights, &new_heights), (&self.lean, &new_heights, &new_slopes)] {
            let bind = gpu.bind("rim", &self.layout, &[heights, &slopes].map(BindingResource::TextureView));
            let mut pass = draw_into(&mut enc, "rim", to, LoadOp::Clear(wgpu::Color::BLACK));
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
