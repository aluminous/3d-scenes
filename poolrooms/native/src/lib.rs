//! A graphics device without a window, and pictures from it: `shared/headless` with the names of this scene.

use poolrooms::gpu::{Gpu, Timer};
use wgpu::*;

pub use headless::{wait, FORMAT};

/// Opens a graphics device. Returns its name, too.
pub fn open() -> (Gpu, String) {
    let limits = |most: Limits, _| Limits::downlevel_defaults().using_resolution(most);
    let may = Features::TIMESTAMP_QUERY | Features::SHADER_EARLY_DEPTH_TEST;
    let card = headless::open(Features::empty(), may, limits);
    let timed = card.features.contains(Features::TIMESTAMP_QUERY);
    let timer = timed.then(|| Timer::new(&card.device));
    (Gpu { device: card.device, queue: card.queue, brief: true, timer }, card.name)
}

/// How much memory is in use: what the driver was asked for, and the program as a whole. Not all systems tell.
pub fn memory(device: &Device) -> String {
    let card = device.generate_allocator_report().map(|r| r.total_allocated_bytes as f64 / 1e6);
    let status = std::fs::read_to_string("/proc/self/status").ok();
    let whole =
        status.and_then(|s| s.lines().find(|l| l.starts_with("VmRSS"))?.split_whitespace().nth(1)?.parse().ok());
    let told = |mb: Option<f64>| mb.map_or("?".into(), |mb| format!("{mb:.0}"));
    format!("{} MB on the card, {} MB for the program", told(card), told(whole.map(|kb: f64| kb / 1e3)))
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
