//! A graphics device without a window, and pictures from it: `shared/headless` with the names of this scene.
use wgpu::*;
use windy_hill::{Gpu, Timer};

pub use headless::{wait, FORMAT};

/// Opens a graphics device. Returns its name, too.
pub fn open() -> (Gpu, String) {
    let limits = |most: Limits, _| Limits::downlevel_defaults().using_resolution(most);
    let card = headless::open(Features::empty(), Features::TIMESTAMP_QUERY, limits);
    let timer = (!card.features.is_empty()).then(|| Timer::new(&card.device));
    (Gpu { device: card.device, queue: card.queue, brief: true, timer }, card.name)
}

/// Something to draw on.
pub fn canvas(device: &Device, size: [u32; 2]) -> Texture {
    headless::canvas(device, size, FORMAT)
}

/// The bytes of a picture, four to a pixel.
pub fn pixels(Gpu { device, queue, .. }: &Gpu, texture: &Texture) -> Vec<u8> {
    headless::bytes(device, queue, texture, 0)
}

/// Writes a picture to a PNG file.
pub fn save(path: &str, Gpu { device, queue, .. }: &Gpu, texture: &Texture) {
    headless::save_canvas(path, device, queue, texture);
}
