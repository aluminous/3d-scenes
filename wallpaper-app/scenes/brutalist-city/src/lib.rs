#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::{GSR2, PARTS}, Core, Input, RAYS};
use brutalist_city::{render::Traced, wallpaper::{self, Wallpaper}};
use wgpu::*;

/// The scene brings these calls itself; it only leaves out the inputs that it has no use for.
struct City { scene: Wallpaper, told: bool, people: bool }

fn input(i: &Input) -> wallpaper::Input<'_> { wallpaper::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, gsr2: i.extras & GSR2 != 0, traced: Traced::without(i.extras >> PARTS), rate: i.rate, resolution: i.resolution, moves: i.moves } }

impl Core for City {
    const EXTRAS: u32 = RAYS | GSR2 | 0x7ff << PARTS; // the parts are what Traced::without tells apart, as in wallpaper/scene.json
    fn limits_for_rays(usual: Limits) -> Limits { brutalist_city::render::limits_for_rays(usual) }
    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { City { scene: Wallpaper::new(device, queue, format, quality, &input(i)), told: false, people: false } }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.scene.resize(width, height, density, quality) }
    fn frame(&mut self, target: &TextureView, i: &Input) {
        self.scene.frame(target, &input(i));
        if let Some(why) = self.scene.trouble().filter(|_| !self.told) {
            log::error!("The graphics driver does something odd with the lists of what can be seen. The city is complete all the same. {why}.");
            self.told = true;
        }
        if let Some(people) = self.scene.people_for_rays().filter(|_| !self.people) {
            log::error!("{people}"); // nothing wrong, but the benchmark shows only what counts as that
            self.people = true;
        }
    }
}
export_scene!(City);
