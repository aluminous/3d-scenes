//! A graphics device without a window, and pictures from it.

use tabletop_city::gpu::Gpu;
use tabletop_city::rays::limits_for_rays;
use tabletop_city::timer::Timer;
use wgpu::*;

pub const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

/// Opens a graphics device, one that traces rays if it shall and can. Returns its name, too.
pub async fn open(rays: bool) -> (Gpu, String) {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::PRIMARY;
    let instance = Instance::new(d);
    let adapter = instance.request_adapter(&Default::default()).await.expect("no graphics adapter");
    let mut required_limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
    let wanted = if rays { Features::EXPERIMENTAL_RAY_QUERY } else { Features::empty() };
    let wanted = wanted | Features::TIMESTAMP_QUERY | Features::SHADER_EARLY_DEPTH_TEST;
    let required_features = adapter.features() & wanted;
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

/// Reads a picture back: four bytes to the pixel, top row first.
pub fn pixels(Gpu { device, queue, .. }: &Gpu, texture: &Texture) -> Vec<u8> {
    let (w, h) = (texture.width(), texture.height());
    let row = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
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
    bytes.chunks_exact(row as usize).flat_map(|r| &r[..w as usize * 4]).copied().collect()
}

/// Writes a picture to a PNG file.
pub fn save(path: &str, gpu: &Gpu, texture: &Texture) {
    let file = std::fs::File::create(path).expect("the picture cannot be written");
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), texture.width(), texture.height());
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    let written = png.write_header().and_then(|mut w| w.write_image_data(&pixels(gpu, texture)));
    written.expect("the picture cannot be written");
}
