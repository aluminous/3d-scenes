#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use test_core::Scene;

fn input(i: &Input) -> test_core::Input<'_> {
    test_core::Input { dt: i.dt, hour: i.hour, page: i.page, tilt: i.tilt, down: i.down, touch: (i.touch[2] > 0.0).then_some([i.touch[0], i.touch[1]]), settings: &i.settings }
}

impl Core for Scene {
    async fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, quality: u32, first: &Input) -> Self { Scene::new(device, queue, format, quality, &input(first)).await }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.resize(width, height, density, quality) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.scale(share, native) }
    fn frame(&mut self, target: &wgpu::TextureView, i: &Input) { self.frame(target, &input(i)) }
}
export_scene!(Scene);
