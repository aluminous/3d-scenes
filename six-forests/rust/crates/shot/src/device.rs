//! A graphics device without a window, and pictures read back from it: `shared/headless` with the names of this scene.
use forest::gpu::{clock::Clock, kit::Gpu};
use std::{array, path::Path};

/// Display values as they are, like a canvas without colour conversion.
pub const PLAIN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// For screens that can be brighter than white, see `forest::scene::Options::format`.
pub const BRIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The first device found; set `VK_DRIVER_FILES` to choose a driver. `extra` are features it must have.
pub fn open(extra: wgpu::Features) -> Gpu {
    let card = headless::open(extra, Clock::FEATURES, |_, _| wgpu::Limits::default());
    eprintln!("drawing on {}", card.name);
    let clock = card.features.contains(Clock::FEATURES).then(|| Clock::new(&card.device, &card.queue));
    Gpu { clock, ..Gpu::new(card.device, card.queue) }
}

/// Wait until everything handed to the device is done.
pub fn finish(gpu: &Gpu) {
    headless::wait(&gpu.device);
}

/// A picture to draw into that can be saved.
pub struct Canvas {
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
}

impl Canvas {
    pub fn new(gpu: &Gpu, (width, height): (u32, u32), format: wgpu::TextureFormat) -> Self {
        let texture = headless::canvas(&gpu.device, [width, height], format);
        Canvas { view: texture.create_view(&Default::default()), texture }
    }

    /// Save the picture as `<folder>/<name>.png`. Of a bright one that holds what fits below white, and
    /// `<name>_quarter.png` shows the rest, with a quarter of the light.
    pub fn save(&self, gpu: &Gpu, folder: &Path, name: &str) {
        let size = [self.texture.width(), self.texture.height()];
        let bytes = headless::bytes(&gpu.device, &gpu.queue, &self.texture, 0);
        if self.texture.format() != BRIGHT {
            return headless::save(folder.join(format!("{name}.png")), size, &headless::rgb(&bytes));
        }
        let toned = |tone: fn(f32) -> f32| -> Vec<u8> {
            let value = |p: &[u8], i| half::f16::from_le_bytes([p[2 * i], p[2 * i + 1]]).to_f32();
            let texels = bytes.chunks_exact(8);
            texels.flat_map(|p| array::from_fn::<_, 3, _>(|i| (tone(value(p, i)) * 255.0).round() as u8)).collect()
        };
        headless::save(folder.join(format!("{name}.png")), size, &toned(|v| v));
        let quarter = toned(|v| 1.055 * (light(v) / 4.0).powf(1.0 / 2.4) - 0.055);
        headless::save(folder.join(format!("{name}_quarter.png")), size, &quarter);
    }
}

/// The light a screen makes of a value, 1 for white.
fn light(value: f32) -> f32 {
    ((value.max(0.0) + 0.055) / 1.055).powf(2.4)
}
