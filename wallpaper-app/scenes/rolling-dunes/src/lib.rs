#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use wgpu::*;
use rolling_dunes::wallpaper::{self, Wallpaper};

/// The scene brings these calls itself; only the inputs are named a little differently.
struct Dunes(Wallpaper);

fn input(i: &Input) -> wallpaper::Input<'_> {
    let [x, y, finger] = i.touch;
    wallpaper::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, touch: (finger > 0.0).then_some([x, y]) }
}

impl Core for Dunes {
    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { Dunes(Wallpaper::new(device, queue, format, quality, &input(i))) }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.0.resize(width, height, density, quality) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
}
export_scene!(Dunes);
