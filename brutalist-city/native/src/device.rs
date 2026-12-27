//! A graphics device without a window, and pictures from it.

use brutalist_city::render::{Gpu, Timer, limits_for_rays};
use wgpu::*;

/// Opens a graphics device, one that traces rays if it shall and can. Returns its name, too.
pub async fn open(rays: bool) -> (Gpu, String) {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::PRIMARY;
    let instance = Instance::new(d);
    let adapter = instance.request_adapter(&Default::default()).await.expect("no graphics adapter");
    let wanted = if rays { Features::EXPERIMENTAL_RAY_QUERY } else { Features::empty() };
    let required_features = adapter.features() & (wanted | Features::TIMESTAMP_QUERY);
    let mut required_limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
    let mut experimental_features = ExperimentalFeatures::disabled();
    if required_features.contains(Features::EXPERIMENTAL_RAY_QUERY) {
        required_limits = limits_for_rays(required_limits);
        // Safety: this only means that wgpu itself may still have mistakes there
        experimental_features = unsafe { ExperimentalFeatures::enabled() };
    } else if rays {
        eprintln!("this graphics card cannot trace rays");
    }
    let wanted = DeviceDescriptor { required_limits, required_features, experimental_features, ..Default::default() };
    let (device, queue) = adapter.request_device(&wanted).await.expect("no graphics device");
    device.set_device_lost_callback(|why, message| eprintln!("the graphics device is gone ({why:?}): {message}"));
    let timer = required_features.contains(Features::TIMESTAMP_QUERY).then(|| Timer::new(&device));
    (Gpu { device, queue, timer, readable: true }, adapter.get_info().name)
}

pub fn wait(device: &Device) {
    device.poll(PollType::Wait { submission_index: None, timeout: None }).expect("the graphics device is gone");
}

/// Something to draw on, that can be read afterwards.
pub fn paper(gpu: &Gpu, [width, height]: [u32; 2]) -> Texture {
    gpu.device.create_texture(&TextureDescriptor {
        label: Some("paper"),
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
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
    let row = (w * texel).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = gpu.device.create_buffer(&BufferDescriptor {
        label: Some("read"),
        size: u64::from(row * h),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.encoder("read");
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
    let origin = Origin3d { z: layer, ..Origin3d::ZERO };
    encoder.copy_texture_to_buffer(
        TexelCopyTextureInfo { origin, ..texture.as_image_copy() },
        TexelCopyBufferInfo { buffer: &buffer, layout },
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    gpu.queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("a texture that can be read"));
    wait(&gpu.device);
    let bytes = buffer.get_mapped_range(..).expect("a texture that can be read");
    let numbers: fn(&[u8]) -> Vec<f32> = match texture.format() {
        TextureFormat::Rgba8Unorm | TextureFormat::Rg8Unorm => |b| b.iter().map(|&v| f32::from(v) / 255.).collect(),
        TextureFormat::Depth32Float => |b| b.as_chunks().0.iter().map(|&v| f32::from_le_bytes(v)).collect(),
        TextureFormat::Rgba16Float | TextureFormat::Rg16Float => {
            |b| b.as_chunks().0.iter().map(|&v| from_half(u16::from_le_bytes(v))).collect()
        }
        other => panic!("no way to read {other:?}"),
    };
    let texels = |r: &[u8]| r[..(w * texel) as usize].chunks_exact(texel as usize).map(numbers).collect::<Vec<_>>();
    let fill = |v: Vec<f32>| std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.));
    let values = bytes.chunks_exact(row as usize).flat_map(texels).map(fill).collect();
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
    let file = std::fs::File::create(path).expect("a file that can be written");
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), picture.size[0], picture.size[1]);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.write_header().and_then(|mut w| w.write_image_data(&bytes)).expect("a file that can be written");
}

/// Milliseconds that each pass of the last frame took on the graphics card. Passes with the same name are added up.
pub fn times(gpu: &Gpu) -> Vec<(&'static str, f64)> {
    let Some(timer) = &gpu.timer else { return Vec::new() };
    let passes = std::mem::take(&mut *timer.passes.lock().expect("one thread draws"));
    timer.read.map_async(MapMode::Read, .., |r| r.expect("ticks that can be read"));
    wait(&gpu.device);
    let bytes = timer.read.get_mapped_range(..).expect("ticks that can be read");
    let ticks: Vec<u64> = bytes.as_chunks().0.iter().map(|&b| u64::from_le_bytes(b)).collect();
    let tick = f64::from(gpu.queue.get_timestamp_period()) / 1e6;
    let mut times: Vec<(&str, f64)> = Vec::new();
    for (name, [begin, end]) in passes.into_iter().zip(ticks.as_chunks().0) {
        let took = end.saturating_sub(*begin) as f64 * tick;
        match times.iter_mut().find(|t| t.0 == name) {
            Some(t) => t.1 += took,
            None => times.push((name, took)),
        }
    }
    drop(bytes);
    timer.read.unmap();
    times
}
