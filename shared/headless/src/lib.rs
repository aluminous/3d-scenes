//! A graphics device without a window, and pictures from it.
//!
//! This is what each scene's tool for pictures and timing does before and after the scene itself: [`open`] a device,
//! make a [`canvas`] to draw on, [`wait`] for the card, read the [`bytes`] back and [`save`] them as a PNG file.
//! Without a graphics card, a Vulkan driver in software does (lavapipe or SwiftShader; `VK_DRIVER_FILES` picks one).

use std::path::Path;

use wgpu::*;

/// What display-ready pictures are made of: red, green, blue and alpha, a byte each.
pub const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

/// An open graphics device.
pub struct Card {
    pub device: Device,
    pub queue: Queue,
    /// What the card calls itself.
    pub name: String,
    pub backend: Backend,
    /// What the device was opened with: all that it must have, and what the card has of what it may have.
    pub features: Features,
}

/// Opens the first graphics device found. It has all features of `must`, and those of `may` that the card has.
/// `limits` gets what the card can do at most and the features that were granted, and returns what to ask for.
/// Where rays are granted (`Features::EXPERIMENTAL_RAY_QUERY`), wgpu's experimental features are switched on.
pub fn try_open(
    must: Features,
    may: Features,
    limits: impl FnOnce(Limits, Features) -> Limits,
) -> Result<Card, String> {
    let mut instance = InstanceDescriptor::new_without_display_handle();
    instance.backends = Backends::PRIMARY;
    let adapter = pollster::block_on(Instance::new(instance).request_adapter(&Default::default()));
    let adapter = adapter.map_err(|e| format!("no graphics adapter: {e}"))?;
    let required_features = must | adapter.features() & may;
    let mut experimental_features = ExperimentalFeatures::disabled();
    if required_features.contains(Features::EXPERIMENTAL_RAY_QUERY) {
        // Safety: this only means that wgpu itself may still have mistakes there
        experimental_features = unsafe { ExperimentalFeatures::enabled() };
    }
    let wanted = DeviceDescriptor {
        required_limits: limits(adapter.limits(), required_features),
        required_features,
        experimental_features,
        ..Default::default()
    };
    let opened = pollster::block_on(adapter.request_device(&wanted));
    let (device, queue) = opened.map_err(|e| format!("no graphics device: {e}"))?;
    device.set_device_lost_callback(|why, message| eprintln!("the graphics device is gone ({why:?}): {message}"));
    let info = adapter.get_info();
    Ok(Card { device, queue, name: info.name, backend: info.backend, features: required_features })
}

/// As [`try_open`], for tools that cannot do anything without a device.
pub fn open(must: Features, may: Features, limits: impl FnOnce(Limits, Features) -> Limits) -> Card {
    try_open(must, may, limits).unwrap_or_else(|why| panic!("{why}"))
}

/// Waits until everything handed to the device is done.
pub fn wait(device: &Device) {
    device.poll(PollType::wait_indefinitely()).expect("the graphics device is gone");
}

/// Something to draw on, that can be read afterwards.
pub fn canvas(device: &Device, [width, height]: [u32; 2], format: TextureFormat) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some("canvas"),
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// Reads one layer of a texture back: its texels as the format keeps them, the top row first, with nothing between the rows.
pub fn bytes(device: &Device, queue: &Queue, texture: &Texture, layer: u32) -> Vec<u8> {
    let (w, h) = (texture.width(), texture.height());
    let texel = texture.format().block_copy_size(None).expect("a format that can be read");
    let row = (w * texel).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("read"),
        size: u64::from(row) * u64::from(h),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
    encoder.copy_texture_to_buffer(
        TexelCopyTextureInfo { origin: Origin3d { z: layer, ..Origin3d::ZERO }, ..texture.as_image_copy() },
        TexelCopyBufferInfo { buffer: &buffer, layout },
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("the texture cannot be read"));
    wait(device);
    let mapped = buffer.get_mapped_range(..).expect("the texture cannot be read");
    mapped.chunks_exact(row as usize).flat_map(|r| &r[..(w * texel) as usize]).copied().collect()
}

/// Leaves the alpha out of a picture of red, green, blue and alpha.
pub fn rgb(rgba: &[u8]) -> Vec<u8> {
    rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
}

/// Writes a picture to a PNG file. `pixels` has three bytes to the pixel, or four with alpha, the top row first.
pub fn save(path: impl AsRef<Path>, [width, height]: [u32; 2], pixels: &[u8]) {
    let path = path.as_ref();
    let color = match pixels.len() / (width as usize * height as usize).max(1) {
        3 => png::ColorType::Rgb,
        4 => png::ColorType::Rgba,
        n => panic!("{}: {n} bytes to the pixel, and not three or four", path.display()),
    };
    let file = std::fs::File::create(path).unwrap_or_else(|e| panic!("{} cannot be written: {e}", path.display()));
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    png.set_color(color);
    png.set_depth(png::BitDepth::Eight);
    let written = png.write_header().and_then(|mut w| w.write_image_data(pixels));
    written.unwrap_or_else(|e| panic!("{} cannot be written: {e}", path.display()));
}

/// Reads a picture in [`FORMAT`] back and writes it to a PNG file, alpha and all.
pub fn save_canvas(path: impl AsRef<Path>, device: &Device, queue: &Queue, texture: &Texture) {
    save(path, [texture.width(), texture.height()], &bytes(device, queue, texture, 0));
}
