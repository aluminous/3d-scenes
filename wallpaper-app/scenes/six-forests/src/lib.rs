#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::HDR, Core, Input};
use six_forests::{self as forest, Wallpaper};
use wgpu::*;

/// The scene brings these calls itself; it only leaves out the inputs that it has no use for.
struct Forest(Wallpaper);

fn input(i: &Input) -> forest::Input<'_> { forest::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, moves: i.moves } }

impl Core for Forest {
    const EXTRAS: u32 = HDR;
    const WANTED: Features = forest::WANTED;
    // shadow maps and textures are made for one quality
    const FIXED_QUALITY: bool = true;

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { Forest(Wallpaper::new(device, queue, format, quality, &input(i))) }
    fn resize(&mut self, width: u32, height: u32, density: f32, _: u32) -> (u32, u32) { self.0.resize(width, height, density) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.0.scale(share, native) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
}
export_scene!(Forest);
