//! A graphics card without a window, or a driver that stands in for one, and a page that can be read and saved.
use std::{fs, path::Path};
use wgpu::*;

pub struct Easel {
    pub device: Device,
    pub queue: Queue,
    /// What the card calls itself.
    pub name: String,
    page: Texture,
}

impl Easel {
    pub const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

    /// None if there is nothing to draw with.
    pub fn new() -> Option<Self> {
        let mut instance = InstanceDescriptor::new_without_display_handle();
        instance.backends = Backends::VULKAN | Backends::METAL;
        let instance = Instance::new(instance);
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).ok()?;
        let wants = DeviceDescriptor {
            required_limits: Limits { max_texture_dimension_2d: 4096, ..Limits::downlevel_defaults() },
            ..Default::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&wants)).ok()?;
        let page = Self::blank(&device, [1, 1]);
        Some(Easel { device, queue, name: adapter.get_info().name, page })
    }
    fn blank(device: &Device, [width, height]: [u32; 2]) -> Texture {
        device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: Self::FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }
    /// Puts up a new page.
    pub fn page(&mut self, size: [u32; 2]) -> TextureView {
        self.page = Self::blank(&self.device, size);
        self.page.create_view(&Default::default())
    }
    /// Until everything asked for so far is drawn.
    pub fn wait(&self) {
        self.device.poll(PollType::wait_indefinitely()).unwrap();
    }

    /// Red, green, blue and alpha of every pixel, from the top left.
    pub fn read(&self) -> Vec<u8> {
        let size = self.page.size();
        let row = (size.width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (row * size.height) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
        encoder.copy_texture_to_buffer(self.page.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout }, size);
        self.queue.submit([encoder.finish()]);
        buffer.map_async(MapMode::Read, .., |r| r.unwrap());
        self.wait();
        let data = buffer.get_mapped_range(..).unwrap();
        data.chunks_exact(row as usize).flat_map(|r| r[..size.width as usize * 4].to_vec()).collect()
    }
    /// Saves it as a PNG file.
    #[allow(dead_code)] // the tests only read
    pub fn save(&self, file: impl AsRef<Path>) {
        let mut png = png::Encoder::new(fs::File::create(file).unwrap(), self.page.width(), self.page.height());
        png.set_color(png::ColorType::Rgba);
        png.write_header().unwrap().write_image_data(&self.read()).unwrap();
    }
}
