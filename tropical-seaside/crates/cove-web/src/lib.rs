//! Browser shell: hands the scene a canvas, input and time.
#![cfg(target_arch = "wasm32")]

use controls::{Beat, Panel};
use cove::glam::{Vec2, vec2};
use cove::{Engine, Input, Quality, VIEWS};
use js_sys::{Function, Promise};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlCanvasElement;
use wgpu::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(f: &Function, ms: i32) -> i32;
}

/// Let the page repaint and handle events.
async fn breathe() {
    let _ = JsFuture::from(Promise::new(&mut |ok, _| {
        set_timeout(&ok, 0);
    }))
    .await;
}

/// Wait until the graphics card has caught up.
async fn settle(queue: &Queue) {
    let done = Promise::new(&mut |ok, _| {
        queue.on_submitted_work_done(move || {
            let _ = ok.call0(&JsValue::NULL);
        });
    });
    let _ = JsFuture::from(done).await;
}

fn fail(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

#[wasm_bindgen]
pub struct Cove {
    engine: Engine,
    device: Device,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    input: Input,
    trouble: Rc<RefCell<Option<String>>>,
    /// The view the visitor went to last, until they walk away from it.
    view: Option<usize>,
    /// The day goes on.
    passes: bool,
    beat: Beat,
    /// Share of the screen's pixels to draw, 0 for as many as the graphics card manages.
    resolution: f32,
}

#[wasm_bindgen]
impl Cove {
    /// `tier`: 0 low, 1 medium, 2 high. `progress` is called with a share done and a label.
    pub async fn start(canvas: HtmlCanvasElement, tier: u32, progress: Function) -> Result<Cove, JsValue> {
        console_error_panic_hook::set_once();
        let (w, h) = (canvas.width().max(1), canvas.height().max(1));
        let mut desc = InstanceDescriptor::new_without_display_handle();
        desc.backends = Backends::BROWSER_WEBGPU;
        let instance = Instance::new(desc);
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(fail)?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(fail)?;
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor { label: Some("cove"), required_limits: Limits::default(), ..Default::default() })
            .await
            .map_err(fail)?;
        let trouble = Rc::new(RefCell::new(None::<String>));
        {
            let t = send(trouble.clone());
            device.on_uncaptured_error(std::sync::Arc::new(move |e| {
                let t = &t;
                web_sys::console::error_1(&fail(&e));
                t.0.borrow_mut().get_or_insert_with(|| e.to_string());
            }));
            let t = send(trouble.clone());
            device.set_device_lost_callback(move |why, text| {
                let t = &t;
                if why != DeviceLostReason::Destroyed {
                    *t.0.borrow_mut() = Some(format!("lost: {text}"));
                }
            });
        }
        let caps = surface.get_capabilities(&adapter);
        // colours leave the last pass already encoded
        let format = caps.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).unwrap_or(caps.formats[0]);
        let mut config = surface.get_default_config(&adapter, w, h).ok_or_else(|| fail("no way to draw to this canvas"))?;
        config.format = format;
        config.view_formats = vec![];
        config.alpha_mode = CompositeAlphaMode::Opaque;
        surface.configure(&device, &config);
        let quality = match tier {
            0 => Quality::low(),
            1 => Quality::medium(),
            _ => Quality::high(),
        };
        let q2 = queue.clone();
        let engine = Engine::build(device.clone(), queue, format, (w, h), quality, async |k, what| {
            let _ = progress.call2(&JsValue::NULL, &JsValue::from_f64(k as f64), &JsValue::from_str(what));
            if k > 0.5 {
                settle(&q2).await;
            }
            breathe().await;
        })
        .await;
        settle(&q2).await;
        Ok(Cove {
            engine,
            device,
            surface,
            config,
            input: Input::default(),
            trouble,
            view: Some(0),
            passes: false,
            beat: Beat::new(60.0),
            resolution: 0.0,
        })
    }

    pub fn resize(&mut self, w: u32, h: u32, scale: f32) {
        let (w, h) = (w.max(1), h.max(1));
        if (w, h) != (self.config.width, self.config.height) {
            (self.config.width, self.config.height) = (w, h);
            self.surface.configure(&self.device, &self.config);
        }
        self.engine.resize((w, h), scale);
    }

    /// Render size as a share of the canvas size.
    #[wasm_bindgen(getter)]
    pub fn scale(&self) -> f32 {
        self.engine.scale()
    }

    /// The screen is about to show a picture at `now`, in milliseconds. Whether a frame is due.
    pub fn due(&mut self, now: f64) -> bool {
        self.beat.due(now).is_some()
    }

    /// Nothing has been drawn for a while.
    pub fn rest(&mut self) {
        self.beat.rest();
    }

    /// Repaint the whole sky at once, after a jump to another time of day.
    pub fn settle(&mut self) {
        self.engine.settle();
    }

    /// Whether the visitor has lit the camp fire or put it out. Left alone it burns from dusk to dawn.
    #[wasm_bindgen(getter)]
    pub fn lit(&self) -> Option<bool> {
        self.engine.lit
    }

    #[wasm_bindgen(setter)]
    pub fn set_lit(&mut self, on: Option<bool>) {
        self.engine.lit = on;
    }

    #[wasm_bindgen(getter)]
    pub fn burning(&self) -> bool {
        self.engine.burning()
    }

    /// Give the graphics memory back. Nothing can be drawn afterwards.
    pub fn end(self) {
        self.device.destroy();
    }

    pub fn calm(&mut self, on: bool) {
        self.engine.set_calm(on);
    }

    /// Add to the turn since the last frame, in radians.
    pub fn look(&mut self, right: f32, up: f32) {
        self.input.look += vec2(right, up);
    }

    /// Add to how much closer to look since the last frame: 0.69 halves the view, negative widens it.
    pub fn zoom(&mut self, closer: f32) {
        self.input.zoom += closer;
    }

    pub fn walk(&mut self, right: f32, forward: f32, run: bool) {
        if (right, forward) != (0.0, 0.0) {
            self.view = None;
        }
        self.input.walk = vec2(right, forward);
        self.input.run = run;
    }

    /// Up or down, -1..1. Lifts the visitor off the ground.
    pub fn rise(&mut self, up: f32) {
        if up != 0.0 {
            self.view = None;
        }
        self.input.rise = up;
    }

    /// Pointer position, 0..1 from the top left corner; negative when it is away.
    pub fn point(&mut self, x: f32, y: f32, touch: bool) {
        self.input.pointer = (x >= 0.0).then_some(vec2(x, y));
        self.input.touch = touch;
    }

    pub fn tap(&mut self) {
        self.input.tap = true;
    }

    /// Draw a frame `dt` seconds after the last one. Returns false when the canvas was not ready.
    pub fn frame(&mut self, dt: f32) -> bool {
        if self.passes {
            let s = &mut self.engine.settings;
            s.hour = (s.hour + dt * 0.09).rem_euclid(24.0);
        }
        self.engine.act(&self.input, dt);
        self.input.look = Vec2::ZERO;
        self.input.zoom = 0.0;
        self.input.tap = false;
        let t = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => t,
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
            _ => return false,
        };
        let view = t.texture.create_view(&Default::default());
        self.engine.render(&view, dt);
        self.engine.queue().present(t);
        true
    }

    /// The first graphics error, if there was one.
    pub fn trouble(&self) -> Option<String> {
        self.trouble.borrow().clone()
    }

    /// Camera: x, y, z, yaw, pitch, field of view.
    pub fn place(&self) -> Vec<f32> {
        self.engine.place().to_vec()
    }

    /// Go back to a camera that `place` gave.
    pub fn stand(&mut self, place: &[f32]) {
        if let Ok(p) = place.try_into() {
            self.engine.stand(p);
            self.view = None;
        }
    }

    /// Call `done` once the graphics card has finished what it was asked so far.
    pub fn after(&self, done: Function) {
        let done = send(done);
        self.engine.queue().on_submitted_work_done(move || {
            let done = &done;
            let _ = done.0.call0(&JsValue::NULL);
        });
    }
}

controls::page_panel!(Cove);

/// The controls in `../web/scene.json`. Detail, sound and what a drag does are up to the page.
impl Panel for Cove {
    fn set(&mut self, id: &str, value: f32) {
        let on = value > 0.5;
        let s = &mut self.engine.settings;
        match id {
            "view" => {
                let view = (value.max(0.0) as usize).min(VIEWS.len() - 1);
                self.engine.go(view);
                self.view = Some(view);
            }
            "fire" => self.engine.lit = Some(on),
            "passes" => self.passes = on,
            "hour" => {
                let far = (value - s.hour).abs();
                s.hour = value.rem_euclid(24.0);
                // the sky can't follow that bit by bit
                if far.min(24.0 - far) > 1.2 {
                    self.engine.settle();
                }
            }
            "wind" => s.wind = value,
            "swell" => s.swell = value,
            "clouds" => {
                let far = (value - s.cloud).abs();
                s.cloud = value;
                if far > 0.3 {
                    self.engine.settle();
                }
            }
            "rate" => self.beat.rate = value.max(0.0),
            "resolution" => self.resolution = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        let s = &self.engine.settings;
        Some(match id {
            "view" => self.view.map_or(-1.0, |v| v as f32),
            "fire" => f32::from(self.engine.burning()),
            "passes" => f32::from(self.passes),
            "hour" => s.hour,
            "wind" => s.wind,
            "swell" => s.swell,
            "clouds" => s.cloud,
            "rate" => self.beat.rate,
            "resolution" => self.resolution,
            _ => return None,
        })
    }
}

/// Names of the views, in order.
#[wasm_bindgen]
pub fn views() -> Vec<String> {
    VIEWS.iter().map(|v| v.name.to_string()).collect()
}

/// Callbacks have to be `Send`; the page runs on one thread.
struct Local<T>(T);
unsafe impl<T> Send for Local<T> {}
unsafe impl<T> Sync for Local<T> {}
fn send<T>(t: T) -> Local<T> {
    Local(t)
}
