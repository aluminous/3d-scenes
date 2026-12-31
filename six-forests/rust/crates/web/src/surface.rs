//! The canvas and the graphics device behind it.
use forest::gpu::{kit::Gpu, squeeze::Squeezer};
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, ImageBitmap};
use wgpu::{SurfaceColorSpace as Space, TextureFormat};

/// A canvas for light brighter than white: half floats, encoded like sRGB but going on above one.
const BRIGHT: (TextureFormat, Space) = (TextureFormat::Rgba16Float, Space::ExtendedSrgb);

pub struct Canvas {
    element: HtmlCanvasElement,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    /// What the canvas holds when it is not bright.
    plain: (TextureFormat, Space),
    can_be_bright: bool,
}

impl Canvas {
    /// Returns the canvas and the device that draws on it. `software` says that this is no graphics card but a program.
    pub async fn open(element: HtmlCanvasElement, software: bool) -> Result<(Self, Gpu), JsError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::BROWSER_WEBGPU,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(element.clone()))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        // A program would have to unpack the pictures every time it looks at them
        let required_features =
            if software { wgpu::Features::empty() } else { adapter.features() & Squeezer::FEATURES };
        let request = wgpu::DeviceDescriptor { required_features, ..Default::default() };
        let (device, queue) = adapter.request_device(&request).await?;
        let mut config = surface
            .get_default_config(&adapter, 1, 1) // no picture is this small, so the first one sets the real size
            .ok_or_else(|| JsError::new("the canvas cannot be drawn to by this device"))?;
        config.alpha_mode = wgpu::CompositeAlphaMode::Opaque;
        let plain = (config.format, config.color_space);
        let spaces = surface.get_capabilities(&adapter).color_spaces(BRIGHT.0);
        let can_be_bright = spaces.contains(wgpu::SurfaceColorSpaces::EXTENDED_SRGB);
        // a browser that turns something down later on says nothing unless it is asked
        device.on_uncaptured_error(std::sync::Arc::new(|e: wgpu::Error| canvas::error(&e.to_string())));
        let gpu = Gpu { brief: canvas::brief(), ..Gpu::new(device, queue) };
        Ok((Canvas { element, surface, config, plain, can_be_bright }, gpu))
    }

    pub fn format(&self) -> TextureFormat {
        self.config.format
    }

    /// Whether the canvas can hold light brighter than white. That says nothing about the screen.
    pub fn can_be_bright(&self) -> bool {
        self.can_be_bright
    }

    pub fn bright(&self) -> bool {
        self.config.format == BRIGHT.0
    }

    /// Hold light brighter than white from the next picture on, or not. `format` changes with it.
    pub fn set_bright(&mut self, on: bool) {
        (self.config.format, self.config.color_space) = if on && self.can_be_bright { BRIGHT } else { self.plain };
        (self.config.width, self.config.height) = (1, 1); // so that `next` hands this to the canvas
    }

    /// Width and height of the canvas on the page, and how many pixels of the screen one unit of those takes.
    pub fn room(&self) -> (f64, f64, f64) {
        let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
        (self.element.client_width() as f64, self.element.client_height() as f64, dpr)
    }

    /// The picture to draw next, in the given size.
    pub fn next(&mut self, gpu: &Gpu, (width, height): (u32, u32)) -> Option<wgpu::SurfaceTexture> {
        use wgpu::CurrentSurfaceTexture as Next;
        if (self.config.width, self.config.height) != (width, height) {
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&gpu.device, &self.config); // sets the size of the canvas element too
        }
        match self.surface.get_current_texture() {
            Next::Success(picture) | Next::Suboptimal(picture) => Some(picture),
            _ => None,
        }
    }
}

/// Put a decoded picture on the graphics card as it is.
pub fn upload(gpu: &Gpu, bitmap: ImageBitmap) -> wgpu::Texture {
    let size = wgpu::Extent3d { width: bitmap.width(), height: bitmap.height(), depth_or_array_layers: 1 };
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas picture"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::RENDER_ATTACHMENT, // the browser asks for this one
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let from = wgpu::CopyExternalImageSourceInfo {
        source: wgpu::ExternalImageSource::ImageBitmap(bitmap),
        origin: wgpu::Origin2d::ZERO,
        flip_y: false,
    };
    let to = wgpu::CopyExternalImageDestInfo {
        texture: &texture,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
        color_space: wgpu::PredefinedColorSpace::Srgb,
        premultiplied_alpha: false,
    };
    gpu.queue.copy_external_image_to_texture(&from, to, size);
    texture
}
