#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input, Moment};
use italian_countryside_app::{self as country, Wallpaper};
use wgpu::*;

/// The scene brings these calls itself; it only leaves out the inputs that it has no use for.
struct Country(Wallpaper);

fn input(i: &Input) -> country::Input<'_> { country::Input { dt: i.dt, hour: i.hour, settings: &i.settings, page: i.page, tilt: i.tilt, moves: i.moves } }

impl Core for Country {
    // shadow maps, pictures and how thickly the grass is sown are settled at the start
    const FIXED_QUALITY: bool = true;
    // written for what every browser with WebGPU offers; a phone with less still gets to try
    fn limits(phone: Limits) -> Limits { Limits::default().or_worse_values_from(&phone) }

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self { Country(Wallpaper::new(device, queue, format, quality, &input(i)).await) }
    fn leave(self) -> Option<Moment> { Some(Box::new(self.0.leave())) }
    async fn again(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input, moment: Moment) -> Self {
        let mut country = Self::new(device, queue, format, quality, i).await;
        if let Ok(moment) = moment.downcast() { country.0.go_on(*moment); }
        country
    }
    fn resize(&mut self, width: u32, height: u32, _: f32, _: u32) -> (u32, u32) { self.0.resize(width, height) }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.0.scale(share, native) }
    fn frame(&mut self, target: &TextureView, i: &Input) { self.0.frame(target, &input(i)) }
}
export_scene!(Country);
