#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::HDR, Core, Input};
use cube_of_sea::wallpaper::{self, Wallpaper};
use wgpu::*;

/// The scene brings these calls itself; only the inputs are named a little differently.
struct Sea(Wallpaper);

fn input(i: &Input) -> wallpaper::Input {
    let ([x, y, finger], [cube, sea, yacht, zoom, ..]) = (i.touch, i.settings);
    wallpaper::Input { dt: i.dt, settings: [cube, sea, yacht, zoom], page: i.page, tilt: i.tilt, down: i.down, touch: (finger > 0.0).then_some([x, y]), moves: i.moves }
}

impl Core for Sea {
    const EXTRAS: u32 = HDR;
    // it can, but only by making everything again while the window waits
    const FIXED_QUALITY: bool = true;

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { Sea(Wallpaper::new(device, queue, format, quality, &input(i)).await) }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.0.resize(width, height, density, quality) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.0.scale(share, native) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
}
export_scene!(Sea);
