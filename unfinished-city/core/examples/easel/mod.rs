//! A graphics card without a window, or a driver that stands in for one, and a page that can be read and saved:
//! `shared/headless` with the names of this scene.
use std::path::Path;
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

    /// Stops the program if there is nothing to draw with. `shared/headless/README.md` says how to draw without a graphics card.
    pub fn new() -> Self {
        let limits = |_, _| Limits { max_texture_dimension_2d: 4096, ..Limits::downlevel_defaults() };
        let card = headless::open(Features::empty(), Features::empty(), limits);
        let page = headless::canvas(&card.device, [1, 1], Self::FORMAT);
        Easel { device: card.device, queue: card.queue, name: card.name, page }
    }
    /// Puts up a new page.
    pub fn page(&mut self, size: [u32; 2]) -> TextureView {
        self.page = headless::canvas(&self.device, size, Self::FORMAT);
        self.page.create_view(&Default::default())
    }
    /// Until everything asked for so far is drawn.
    pub fn wait(&self) {
        headless::wait(&self.device);
    }

    /// Red, green, blue and alpha of every pixel, from the top left.
    pub fn read(&self) -> Vec<u8> {
        headless::bytes(&self.device, &self.queue, &self.page, 0)
    }
    /// Saves it as a PNG file.
    #[allow(dead_code)] // the tests only read
    pub fn save(&self, file: impl AsRef<Path>) {
        headless::save(file, [self.page.width(), self.page.height()], &self.read());
    }
}
