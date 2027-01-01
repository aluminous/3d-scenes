#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::{BAKED, GSR2, HDR, METALFX}, Core, Input, Moment, RAYS};
use tabletop_city::{rays::Traced, wallpaper::{self, Wallpaper}};
use wgpu::*;

/// The scene brings these calls itself; it only leaves out the inputs that it has no use for.
struct City(Wallpaper);

fn input(i: &Input) -> wallpaper::Input<'_> { wallpaper::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, gsr2: i.extras & GSR2 != 0, metalfx: i.extras & METALFX != 0, traced: if i.extras & (RAYS | BAKED) == BAKED { Traced::BAKED } else { Traced::ALL }, moves: i.moves } }

impl Core for City {
    const EXTRAS: u32 = RAYS | BAKED | GSR2 | METALFX | HDR;
    fn limits_for_rays(usual: Limits) -> Limits { tabletop_city::rays::limits_for_rays(usual) }
    // `resize` only changes how sharp it is; the rest of what a quality means is settled at the start
    const FIXED_QUALITY: bool = true;

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { City(Wallpaper::new(device, queue, format, quality, &input(i))) }
    fn leave(self) -> Option<Moment> { Some(Box::new(self.0.leave())) }
    async fn again(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input, moment: Moment) -> Self {
        let Ok(moment) = moment.downcast() else { return Self::new(device, queue, format, quality, i).await };
        City(Wallpaper::again(device, queue, format, quality, &input(i), *moment))
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.0.resize(width, height, density, quality) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.0.scale(share, native) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
}
export_scene!(City);
