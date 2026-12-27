#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use wgpu::*;
use rolling_dunes::wallpaper::{self, Hand, Wallpaper};

/// The scene brings these calls itself; only the inputs are named a little differently.
struct Dunes(Wallpaper);

/// Days since a Monday, by the clock of the phone: some settings ask for another land each day or week.
fn day() -> u32 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    // that began on a Thursday
    (since.as_secs() / 86400) as u32 + 3
}

fn input(i: &Input) -> wallpaper::Input<'_> {
    let h = i.hand;
    let hand = Hand { fingers: h.fingers, look: h.look, pull: h.pull, spread: h.spread, at: h.at, back: h.back > 0.0 };
    wallpaper::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, day: day(), hand }
}

impl Core for Dunes {
    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { Dunes(Wallpaper::new(device, queue, format, quality, &input(i))) }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.0.resize(width, height, density, quality) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
    fn resizes(&mut self, i: &Input) -> bool { self.0.resizes(&input(i)) }
}
export_scene!(Dunes);
