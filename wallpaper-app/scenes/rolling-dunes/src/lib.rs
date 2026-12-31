#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::{GSR2, HDR, METALFX}, Core, Input};
use rolling_dunes::wallpaper::{self, Wallpaper};
use wgpu::*;

/// The scene brings these calls itself; only the inputs are named a little differently.
struct Dunes(Wallpaper);

/// Days since a Monday, by the clock of the phone: some settings ask for another land each day or week. Then its milliseconds, for
/// what is left to chance.
fn clock() -> (u32, u32) {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    // that began on a Thursday
    ((since.as_secs() / 86400) as u32 + 3, since.as_millis() as u32)
}

fn input(i: &Input) -> wallpaper::Input<'_> {
    let (day, luck) = clock();
    wallpaper::Input {
        dt: i.dt,
        hour: i.hour,
        settings: &i.settings,
        page: i.page,
        tilt: i.tilt,
        day,
        luck,
        gsr2: i.extras & GSR2 != 0,
        metalfx: i.extras & METALFX != 0,
        moves: i.moves,
    }
}

impl Core for Dunes {
    const EXTRAS: u32 = GSR2 | METALFX | HDR;
    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { Dunes(Wallpaper::new(device, queue, format, quality, &input(i))) }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) { self.0.resize(width, height, density, quality) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.0.scale(share, native) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
}
export_scene!(Dunes);
