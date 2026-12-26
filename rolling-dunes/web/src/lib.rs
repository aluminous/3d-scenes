#![cfg(target_arch = "wasm32")]
//! Rolling dunes on a canvas: gives the scene a graphics device, and passes on what the visitor does. `page.js` is the other half.
use rolling_dunes::places::PLACES;
use rolling_dunes::{Effort, Gpu, Now, Scene};
use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wgpu::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(message: &str);
}

/// Puts the reason for a crash in the browser's console.
#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|p| error(&p.to_string())));
}

fn fail(e: impl Display) -> JsValue {
    JsError::new(&e.to_string()).into()
}

/// How far one can turn to either side, in degrees.
const TURN: f32 = 40.;

#[wasm_bindgen]
pub struct Dunes {
    scene: Scene,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    lost: Arc<AtomicBool>,
    now: Now,
}

#[wasm_bindgen]
impl Dunes {
    /// `fine`: how large a patch of ground may be, against how far away it is.
    pub async fn open(canvas: web_sys::HtmlCanvasElement, fine: f32, place: usize) -> Result<Dunes, JsValue> {
        let size = [canvas.width(), canvas.height()];
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::BROWSER_WEBGPU;
        let instance = Instance::new(d);
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(fail)?;
        let options = RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = instance.request_adapter(&options).await.map_err(fail)?;
        let limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
        let wanted = DeviceDescriptor { required_limits: limits, ..Default::default() };
        let (device, queue) = adapter.request_device(&wanted).await.map_err(fail)?;
        let lost = Arc::new(AtomicBool::new(false));
        let gone = lost.clone();
        device.set_device_lost_callback(move |why, message| {
            gone.store(true, Ordering::Relaxed);
            error(&format!("the graphics device is gone ({why:?}): {message}"));
        });
        device.on_uncaptured_error(Arc::new(|e: wgpu::Error| error(&e.to_string())));

        // the scene writes colors as the screen wants them
        let formats = surface.get_capabilities(&adapter).formats;
        let plain = formats.into_iter().find(|f| f.remove_srgb_suffix() == *f);
        let mut config =
            surface.get_default_config(&adapter, size[0], size[1]).ok_or_else(|| fail("no canvas format"))?;
        config.format = plain.ok_or_else(|| fail("no plain canvas format"))?;
        config.view_formats = vec![];
        config.alpha_mode = CompositeAlphaMode::Opaque;
        surface.configure(&device, &config);

        let gpu = Gpu { device, queue, timer: None };
        let place = place.min(PLACES.len() - 1);
        let scene = Scene::new(gpu, config.format, Effort { fine, samples: 4, turn: TURN }, size, place);
        let now = Now {
            dt: 0.,
            hour: PLACES[place].hour,
            wind: 0.5,
            dust: 0.25,
            photo: 1.,
            aside: 0.,
            lean: [0.; 2],
            touch: None,
        };
        Ok(Dunes { scene, surface, config, lost, now })
    }

    /// Resolves when the graphics card has done all it was given.
    pub fn settled(&self) -> js_sys::Promise {
        js_sys::Promise::new(&mut |done, _| {
            self.scene.gpu.queue.on_submitted_work_done(move || drop(done.call0(&JsValue::NULL)));
        })
    }

    /// The browser has taken the graphics device away. Nothing is drawn any more.
    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// To be called after the canvas has changed its size.
    pub fn resize(&mut self, width: u32, height: u32) {
        (self.config.width, self.config.height) = (width, height);
        self.surface.configure(&self.scene.gpu.device, &self.config);
        self.scene.resize([width, height]);
    }

    /// Draws the scene `seconds` after the last time.
    pub fn draw(&mut self, seconds: f32) {
        use CurrentSurfaceTexture::{Suboptimal, Success};
        self.now.dt = seconds;
        if let Success(t) | Suboptimal(t) = self.surface.get_current_texture() {
            self.scene.frame(&t.texture.create_view(&Default::default()), &self.now);
            self.scene.gpu.queue.present(t);
        }
    }

    pub fn places() -> Vec<String> {
        PLACES.iter().map(|p| p.name.to_owned()).collect()
    }

    /// The hours that suit the places best.
    pub fn hours() -> Vec<f32> {
        PLACES.iter().map(|p| p.hour).collect()
    }

    /// How far up and to the sides the picture reaches there, in degrees.
    pub fn view(place: usize) -> f32 {
        PLACES[place].view
    }

    pub fn go(&mut self, place: usize) {
        self.scene.visit(place);
    }

    /// From 0 to 24.
    #[wasm_bindgen(setter)]
    pub fn set_hour(&mut self, hour: f32) {
        self.now.hour = hour.rem_euclid(24.);
    }

    #[wasm_bindgen(setter)]
    pub fn set_wind(&mut self, wind: f32) {
        self.now.wind = wind;
    }

    #[wasm_bindgen(setter)]
    pub fn set_dust(&mut self, dust: f32) {
        self.now.dust = dust;
    }

    /// 1: as a photo shows it, 0: colors as they are.
    #[wasm_bindgen(setter)]
    pub fn set_photo(&mut self, photo: f32) {
        self.now.photo = photo;
    }

    /// Turns the view away from where it looks by itself, to the right and up, in degrees.
    pub fn look(&mut self, right: f32, up: f32) {
        self.now.lean = [right.clamp(-TURN, TURN), up.clamp(-25., 25.)];
    }

    /// A finger is here, from 0 to 1 from the upper left.
    pub fn touch(&mut self, x: f32, y: f32) {
        self.now.touch = Some([x, y]);
    }

    pub fn lift(&mut self) {
        self.now.touch = None;
    }

    /// Whether the finger was on sand near enough to be marked, when the scene was last drawn.
    pub fn struck(&self) -> bool {
        self.scene.struck
    }
}
