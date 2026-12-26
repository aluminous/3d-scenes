#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use test_core::Scene;

fn input(i: &Input) -> test_core::Input<'_> {
    let (t, h) = (i.touch, i.hand);
    let hand = test_core::Hand { drag: [h.look[0] + h.pull[0], h.look[1] + h.pull[1]], spread: h.spread, back: h.back > 0.0 };
    test_core::Input { dt: i.dt, hour: i.hour, page: i.page, tilt: i.tilt, down: i.down, touch: (t[2] > 0.0).then_some([t[0], t[1]]), hand, settings: &i.settings }
}

impl Core for Scene {
    async fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, quality: u32, first: &Input) -> Self { Scene::new(device, queue, format, quality, &input(first)).await }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.resize(width, height, density, quality) }
    fn frame(&mut self, target: &wgpu::TextureView, i: &Input) { self.frame(target, &input(i)) }
    fn resizes(&mut self, i: &Input) -> bool { self.resizes(&input(i)) }
}
export_scene!(Scene);
