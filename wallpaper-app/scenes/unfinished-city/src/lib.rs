#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use unfinished_city_core::wallpaper::{self, Wallpaper};
use wgpu::*;

/// The scene brings these calls itself; it only leaves out the inputs that it has no use for.
struct City(Wallpaper);

fn input(i: &Input) -> wallpaper::Input<'_> { wallpaper::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, moves: i.moves } }

impl Core for City {
    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { City(Wallpaper::new(device, queue, format, quality, &input(i))) }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.0.resize(width, height, density, quality) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.0.scale(share, native) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
    fn lasts(i: &Input) -> f32 { Wallpaper::lasts(&input(i)) }
}
export_scene!(City);
