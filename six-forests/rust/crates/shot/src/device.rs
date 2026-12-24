//! A graphics device without a window, and pictures read back from it.
use forest::gpu::{clock::Clock, kit::Gpu};
use std::{array, path::Path};

/// Display values as they are, like a canvas without colour conversion.
pub const PLAIN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// For screens that can be brighter than white, see `forest::scene::Options::format`.
pub const BRIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The first device found; set `VK_ICD_FILENAMES` to choose a driver. `extra` are features it must have.
pub fn open(extra: wgpu::Features) -> Gpu {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("no graphics adapter");
    eprintln!("drawing on {}", adapter.get_info().name);
    let timing = adapter.features() & Clock::FEATURES;
    let request =
        adapter.request_device(&wgpu::DeviceDescriptor { required_features: timing | extra, ..Default::default() });
    let (device, queue) = pollster::block_on(request).expect("no graphics device");
    let clock = (timing == Clock::FEATURES).then(|| Clock::new(&device, &queue));
    Gpu { clock, ..Gpu::new(device, queue) }
}

/// Wait until everything handed to the device is done.
pub fn finish(gpu: &Gpu) {
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("the device was lost");
}

/// A picture to draw into that can be saved.
pub struct Canvas {
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
}

impl Canvas {
    pub fn new(gpu: &Gpu, (width, height): (u32, u32), format: wgpu::TextureFormat) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("canvas"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Canvas { view: texture.create_view(&Default::default()), texture }
    }

    /// Save the picture as `<folder>/<name>.png`. Of a bright one that holds what fits below white, and
    /// `<name>_quarter.png` shows the rest, with a quarter of the light.
    pub fn save(&self, gpu: &Gpu, folder: &Path, name: &str) {
        let (width, height, bright) = (self.texture.width(), self.texture.height(), self.texture.format() == BRIGHT);
        let texel = if bright { 8 } else { 4 };
        let row = (width * texel).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
        let buffer = gpu.space("picture", u64::from(row * height), usage);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
        let into = wgpu::TexelCopyBufferInfo { buffer: &buffer, layout };
        enc.copy_texture_to_buffer(self.texture.as_image_copy(), into, self.texture.size());
        gpu.queue.submit([enc.finish()]);
        buffer.map_async(wgpu::MapMode::Read, .., |result| result.expect("picture could not be read"));
        finish(gpu);

        let bytes = buffer.get_mapped_range(..).expect("mapped above");
        let texels =
            || bytes.chunks(row as usize).flat_map(|line| line[..(width * texel) as usize].chunks(texel as usize));
        let write = |name: String, pixels: Vec<u8>| {
            let path = folder.join(name);
            let file = std::fs::File::create(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
            encoder.set_color(png::ColorType::Rgb);
            encoder.write_header().and_then(|mut w| w.write_image_data(&pixels)).expect("picture could not be written");
        };
        if !bright {
            return write(format!("{name}.png"), texels().flat_map(|p| [p[0], p[1], p[2]]).collect());
        }
        let toned = |tone: fn(f32) -> f32| {
            let value = |p: &[u8], i| half::f16::from_le_bytes([p[2 * i], p[2 * i + 1]]).to_f32();
            texels().flat_map(|p| array::from_fn::<_, 3, _>(|i| (tone(value(p, i)) * 255.0).round() as u8)).collect()
        };
        write(format!("{name}.png"), toned(|v| v));
        write(format!("{name}_quarter.png"), toned(|v| 1.055 * (light(v) / 4.0).powf(1.0 / 2.4) - 0.055));
    }
}

/// The light a screen makes of a value, 1 for white.
fn light(value: f32) -> f32 {
    ((value.max(0.0) + 0.055) / 1.055).powf(2.4)
}
