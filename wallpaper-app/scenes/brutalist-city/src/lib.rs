#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::{BAKED, GSR2, HDR, METALFX, PARTS}, Core, Input, Moment, RAYS};
use brutalist_city::{render::Traced, wallpaper::{self, Wallpaper}};
use wgpu::*;

/// The scene brings these calls itself; it only leaves out the inputs that it has no use for.
struct City { scene: Wallpaper, told: bool }

fn input(i: &Input) -> wallpaper::Input<'_> { wallpaper::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, gsr2: i.extras & GSR2 != 0, metalfx: i.extras & METALFX != 0, traced: if i.extras & (RAYS | BAKED) == BAKED { Traced::BAKED } else { Traced::without(i.extras >> PARTS) }, moves: i.moves } }

impl Core for City {
    const EXTRAS: u32 = RAYS | BAKED | GSR2 | METALFX | HDR | 0xff << PARTS; // the parts are the fields of Traced, as in wallpaper/scene.json
    fn limits_for_rays(usual: Limits) -> Limits { brutalist_city::render::limits_for_rays(usual) }
    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { City { scene: Wallpaper::new(device, queue, format, quality, &input(i)), told: false } }
    fn leave(self) -> Option<Moment> { Some(Box::new(self.scene.leave())) }
    async fn again(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input, moment: Moment) -> Self {
        let Ok(moment) = moment.downcast() else { return Self::new(device, queue, format, quality, i).await };
        City { scene: Wallpaper::again(device, queue, format, quality, &input(i), *moment), told: false }
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.scene.resize(width, height, density, quality) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.scene.scale(share, native) }
    fn frame(&mut self, target: &TextureView, i: &Input) {
        self.scene.frame(target, &input(i));
        if let Some(why) = self.scene.trouble().filter(|_| !self.told) {
            log::error!("The graphics driver does something odd with the lists of what can be seen. The city is complete all the same. {why}.");
            self.told = true;
        }
    }
}
export_scene!(City);
