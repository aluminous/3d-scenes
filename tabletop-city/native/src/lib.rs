//! A graphics device without a window, and pictures from it: `shared/headless` with the names of this scene.

use tabletop_city::gpu::Gpu;
use tabletop_city::rays::limits_for_rays;
use tabletop_city::timer::Timer;
use wgpu::*;

pub use headless::{wait, FORMAT};

/// Opens a graphics device, one that traces rays if it shall and can. Returns its name, too.
pub fn open(rays: bool) -> (Gpu, String) {
    let wanted = if rays { Features::EXPERIMENTAL_RAY_QUERY } else { Features::empty() };
    let wanted = wanted | Features::TIMESTAMP_QUERY | Features::SHADER_EARLY_DEPTH_TEST;
    let limits = |most: Limits, granted: Features| {
        let limits = Limits::downlevel_defaults().using_resolution(most);
        if granted.contains(Features::EXPERIMENTAL_RAY_QUERY) {
            limits_for_rays(limits)
        } else {
            limits
        }
    };
    let card = headless::open(Features::empty(), wanted, limits);
    if rays && !card.features.contains(Features::EXPERIMENTAL_RAY_QUERY) {
        eprintln!("this graphics card cannot trace rays");
    }
    let timer = card.features.contains(Features::TIMESTAMP_QUERY).then(|| Timer::new(&card.device));
    (Gpu { device: card.device, queue: card.queue, brief: true, timer }, card.name)
}

/// Something to draw on.
pub fn canvas(device: &Device, size: [u32; 2]) -> Texture {
    headless::canvas(device, size, FORMAT)
}

/// Reads a picture back: four bytes to the pixel, top row first.
pub fn pixels(Gpu { device, queue, .. }: &Gpu, texture: &Texture) -> Vec<u8> {
    headless::bytes(device, queue, texture, 0)
}

/// Writes a picture to a PNG file.
pub fn save(path: &str, Gpu { device, queue, .. }: &Gpu, texture: &Texture) {
    headless::save_canvas(path, device, queue, texture);
}
