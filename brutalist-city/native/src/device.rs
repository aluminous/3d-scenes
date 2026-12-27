//! A graphics device without a window, and pictures from it: `shared/headless` with the names of this scene.

pub use headless::wait;

use brutalist_city::render::{Gpu, Timer, limits_for_rays};
use wgpu::*;

/// Opens a graphics device, one that traces rays if it shall and can. Returns its name, too.
pub fn open(rays: bool) -> (Gpu, String) {
    let wanted = if rays { Features::EXPERIMENTAL_RAY_QUERY } else { Features::empty() };
    let limits = |most: Limits, granted: Features| {
        let limits = Limits::downlevel_defaults().using_resolution(most);
        if granted.contains(Features::EXPERIMENTAL_RAY_QUERY) { limits_for_rays(limits) } else { limits }
    };
    let card = headless::open(Features::empty(), wanted | Features::TIMESTAMP_QUERY, limits);
    if rays && !card.features.contains(Features::EXPERIMENTAL_RAY_QUERY) {
        eprintln!("this graphics card cannot trace rays");
    }
    let timer = card.features.contains(Features::TIMESTAMP_QUERY).then(|| Timer::new(&card.device));
    (Gpu { device: card.device, queue: card.queue, timer, readable: true }, card.name)
}

/// Something to draw on, that can be read afterwards.
pub fn paper(gpu: &Gpu, size: [u32; 2]) -> Texture {
    headless::canvas(&gpu.device, size, TextureFormat::Rgba8Unorm)
}

/// Numbers from one layer of a texture, four to a texel, the first row first.
pub struct Pixels {
    pub size: [u32; 2],
    pub values: Vec<[f32; 4]>,
}

/// Reads one layer of a texture back.
pub fn read(gpu: &Gpu, texture: &Texture, layer: u32) -> Pixels {
    let (w, h) = (texture.width(), texture.height());
    let texel = texture.format().block_copy_size(None).expect("a format that can be read");
    let bytes = headless::bytes(&gpu.device, &gpu.queue, texture, layer);
    let numbers: fn(&[u8]) -> Vec<f32> = match texture.format() {
        TextureFormat::Rgba8Unorm | TextureFormat::Rg8Unorm => |b| b.iter().map(|&v| f32::from(v) / 255.).collect(),
        TextureFormat::Depth32Float => |b| b.as_chunks().0.iter().map(|&v| f32::from_le_bytes(v)).collect(),
        TextureFormat::Rgba16Float | TextureFormat::Rg16Float => {
            |b| b.as_chunks().0.iter().map(|&v| from_half(u16::from_le_bytes(v))).collect()
        }
        other => panic!("no way to read {other:?}"),
    };
    let fill = |v: Vec<f32>| std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.));
    let values = bytes.chunks_exact(texel as usize).map(numbers).map(fill).collect();
    Pixels { size: [w, h], values }
}

fn from_half(bits: u16) -> f32 {
    let sign = if bits >> 15 == 1 { -1. } else { 1. };
    let (power, part) = (i32::from(bits >> 10 & 31), f32::from(bits & 1023));
    sign * match power {
        0 => part * 2_f32.powi(-24),
        31 => f32::INFINITY,
        _ => (1. + part / 1024.) * 2_f32.powi(power - 15),
    }
}

/// Writes a picture to a PNG file.
pub fn save(path: &str, picture: &Pixels) {
    let bytes: Vec<u8> = picture
        .values
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]])
        .map(|v| (v.clamp(0., 1.) * 255.).round() as u8)
        .collect();
    headless::save(path, picture.size, &bytes);
}

/// Milliseconds that each pass of the last frame took on the graphics card. Passes with the same name are added up.
pub fn times(gpu: &Gpu) -> Vec<(&'static str, f64)> {
    gpu.timer.as_ref().map_or(Vec::new(), |timer| timer.times(&gpu.device, &gpu.queue))
}
