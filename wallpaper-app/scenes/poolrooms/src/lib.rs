#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::HDR, Core, Input, Moment};
use poolrooms::wallpaper::{self, Wallpaper};
use wgpu::*;

/// The scene brings these calls itself; only the inputs are named a little differently.
struct Rooms(Wallpaper);

fn input(i: &Input) -> wallpaper::Input<'_> {
    let [x, y, finger] = i.touch;
    wallpaper::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, touch: (finger > 0.0).then_some([x, y]), moves: (i.moves.on > 0).then_some(&i.moves) }
}

impl Core for Rooms {
    const EXTRAS: u32 = HDR;
    // the light of all that is near is worked out for one quality
    const FIXED_QUALITY: bool = true;

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { Rooms(Wallpaper::new(device, queue, format, quality, &input(i))) }
    fn leave(self) -> Option<Moment> { Some(Box::new(self.0.leave())) }
    async fn again(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input, moment: Moment) -> Self {
        let Ok(moment) = moment.downcast() else { return Self::new(device, queue, format, quality, i).await };
        Rooms(Wallpaper::again(device, queue, format, quality, &input(i), *moment))
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, _: u32) -> (u32, u32) { self.0.resize(width, height, density) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.0.scale(share, native) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
}
export_scene!(Rooms);
