//! A graphics device without a window, and pictures from it.
use rolling_dunes::{Gpu, Timer};
use wgpu::*;

pub const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

/// Opens a graphics device. Returns its name, too.
pub async fn open() -> (Gpu, String) {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::PRIMARY;
    let instance = Instance::new(d);
    let adapter = instance.request_adapter(&Default::default()).await.expect("no graphics adapter");
    let required_limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
    let required_features =
        adapter.features() & Features::TIMESTAMP_QUERY.union(Features::PIPELINE_STATISTICS_QUERY);
    let wanted = DeviceDescriptor { required_limits, required_features, ..Default::default() };
    let (device, queue) = adapter.request_device(&wanted).await.expect("no graphics device");
    device.set_device_lost_callback(|why, message| eprintln!("the graphics device is gone ({why:?}): {message}"));
    let timer = required_features.contains(Features::TIMESTAMP_QUERY).then(|| Timer::new(&device));
    (Gpu { device, queue, timer }, adapter.get_info().name)
}

pub fn wait(device: &Device) {
    device.poll(PollType::Wait { submission_index: None, timeout: None }).expect("the graphics device is gone");
}

/// Something to draw on.
pub fn canvas(device: &Device, [width, height]: [u32; 2]) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// What is in a texture, `each` bytes a pixel.
pub fn read(gpu: &Gpu, texture: &Texture, each: u32) -> Vec<u8> {
    bytes(&gpu.device, &gpu.queue, texture, each)
}

pub fn bytes(device: &Device, queue: &Queue, texture: &Texture, each: u32) -> Vec<u8> {
    let (w, h) = (texture.width(), texture.height());
    let row = (w * each).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&BufferDescriptor {
        label: None,
        size: u64::from(row * h),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        TexelCopyBufferInfo { buffer: &buffer, layout },
        texture.size(),
    );
    queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("the picture cannot be read"));
    wait(device);
    let bytes = buffer.get_mapped_range(..).expect("the picture cannot be read");
    bytes.chunks_exact(row as usize).flat_map(|r| &r[..(w * each) as usize]).copied().collect()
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
    let bytes = read(gpu, texture, 2 * EACH as u32);
    bytes.chunks_exact(2 * EACH).map(|p| std::array::from_fn(|i| number(&p[2 * i..2 * i + 2]))).collect()
}

/// Writes a picture to a PNG file.
pub fn save(path: &str, gpu: &Gpu, texture: &Texture) {
    let pixels = read(gpu, texture, 4);
    let file = std::fs::File::create(path).expect("the picture cannot be written");
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), texture.width(), texture.height());
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header().and_then(|mut w| w.write_image_data(&pixels)).expect("the picture cannot be written");
}
