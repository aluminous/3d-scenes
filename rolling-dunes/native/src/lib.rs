//! A graphics device without a window, and pictures from it: `shared/headless` with the names of this scene.
use rolling_dunes::{Gpu, Timer};
use wgpu::*;

pub use headless::{wait, FORMAT};

/// Opens a graphics device. Returns its name, too.
pub fn open() -> (Gpu, String) {
    let limits = |most: Limits, _| Limits::downlevel_defaults().using_resolution(most);
    let wanted = Features::TIMESTAMP_QUERY | Features::PIPELINE_STATISTICS_QUERY;
    let card = headless::open(Features::empty(), wanted, limits);
    let timer = card.features.contains(Features::TIMESTAMP_QUERY).then(|| Timer::new(&card.device));
    (Gpu { device: card.device, queue: card.queue, brief: true, timer }, card.name)
}

/// Something to draw on.
pub fn canvas(device: &Device, size: [u32; 2]) -> Texture {
    headless::canvas(device, size, FORMAT)
}

/// What is in a texture, the top row first.
pub fn read(gpu: &Gpu, texture: &Texture) -> Vec<u8> {
    headless::bytes(&gpu.device, &gpu.queue, texture, 0)
}

/// The same for so many numbers of 16 bits a pixel.
pub fn numbers<const EACH: usize>(gpu: &Gpu, texture: &Texture) -> Vec<[f32; EACH]> {
    let number = |b: &[u8]| {
        let v = u32::from(b[0]) | u32::from(b[1]) << 8;
        let (much, part) = ((v >> 10 & 31) as i32, (v & 1023) as f32 / 1024.);
        let size = match much {
            0 => part * 2f32.powi(-14),
            31 => f32::NAN,
            _ => (1. + part) * 2f32.powi(much - 15),
        };
        if v >> 15 == 1 {
            -size
        } else {
            size
        }
    };
    let bytes = read(gpu, texture);
    bytes.chunks_exact(2 * EACH).map(|p| std::array::from_fn(|i| number(&p[2 * i..2 * i + 2]))).collect()
}

/// Writes a picture to a PNG file.
pub fn save(path: &str, gpu: &Gpu, texture: &Texture) {
    headless::save_canvas(path, &gpu.device, &gpu.queue, texture);
}
