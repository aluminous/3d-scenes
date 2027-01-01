#![cfg(target_arch = "wasm32")]
//! A web page's canvas with a graphics device behind it.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};
use wasm_bindgen::prelude::*;
use wgpu::*;

#[wasm_bindgen]
extern "C" {
    /// Writes to the browser's console.
    #[wasm_bindgen(js_namespace = console)]
    pub fn error(message: &str);
    /// What browsers call textures that can stay on the chip, if they know them.
    #[wasm_bindgen(thread_local_v2, js_namespace = GPUTextureUsage, js_name = TRANSIENT_ATTACHMENT)]
    static BRIEF: Option<u32>;
}

/// Whether this browser takes `TextureUsages::TRANSIENT_ATTACHMENT`: a texture that lives no longer than one pass takes up no
/// memory then on most phones. A browser that doesn't know it would refuse the texture.
pub fn brief() -> bool {
    BRIEF.with(Option::is_some)
}

/// From now on, the reason for a crash is in the browser's console.
pub fn report_panics() {
    std::panic::set_hook(Box::new(|p| error(&p.to_string())));
}

/// What the browser has said about the graphics device. The console has the words.
#[derive(Default)]
pub struct Reports {
    lost: AtomicBool,
    error: OnceLock<String>,
}
impl Reports {
    /// The device has been taken away: nothing is drawn any more.
    pub fn lost(&self) -> bool {
        self.lost.load(Relaxed)
    }
    /// It has turned something down that no error scope was waiting for.
    pub fn errors(&self) -> bool {
        self.error.get().is_some()
    }
    /// The first of these, in the browser's words.
    pub fn first_error(&self) -> Option<&str> {
        self.error.get().map(String::as_str)
    }
}

pub struct Canvas {
    pub surface: Surface<'static>,
    /// As large as the canvas was. The scenes write colours as the screen wants them, so the format is one without sRGB.
    pub config: SurfaceConfiguration,
    pub adapter: Adapter,
    pub device: Device,
    pub queue: Queue,
    pub reports: Arc<Reports>,
}

impl Canvas {
    /// Asks the browser for WebGPU. `limits`: what the scene needs at least; pictures may be as large as the device can take.
    /// To be configured before the first frame. Fails with the reason if the browser cannot do it.
    pub async fn open(canvas: web_sys::HtmlCanvasElement, limits: Limits) -> Result<Self, String> {
        let say = |e: &dyn std::fmt::Display| e.to_string();
        let size = [canvas.width(), canvas.height()].map(|v| v.max(1));
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::BROWSER_WEBGPU;
        let instance = Instance::new(d);
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(|e| say(&e))?;
        let options = RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = instance.request_adapter(&options).await.map_err(|e| say(&e))?;
        let wanted =
            DeviceDescriptor { required_limits: limits.using_resolution(adapter.limits()), ..Default::default() };
        let (device, queue) = adapter.request_device(&wanted).await.map_err(|e| say(&e))?;

        let reports = Arc::new(Reports::default());
        let r = reports.clone();
        device.set_device_lost_callback(move |why, message| {
            r.lost.store(true, Relaxed);
            error(&format!("the graphics device is gone ({why:?}): {message}"));
        });
        let r = reports.clone();
        device.on_uncaptured_error(Arc::new(move |e: Error| {
            let words = e.to_string();
            error(&words);
            r.error.get_or_init(|| words);
        }));

        let formats = surface.get_capabilities(&adapter).formats;
        let plain = formats.into_iter().find(|f| f.remove_srgb_suffix() == *f);
        let mut config = surface.get_default_config(&adapter, size[0], size[1]).ok_or("no canvas format")?;
        config.format = plain.ok_or("no plain canvas format")?;
        config.view_formats = vec![];
        config.alpha_mode = CompositeAlphaMode::Opaque;
        Ok(Self { surface, config, adapter, device, queue, reports })
    }
    pub fn configure(&self) {
        self.surface.configure(&self.device, &self.config);
    }
}
