//! The browser's side of the scene: gets a graphics device for the canvas, and passes on what the page's script says.
//! Sizes and places are in CSS pixels, from the top left of the canvas.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use controls::Beat;
use cube_of_sea::camera::Margins;
use cube_of_sea::math::shuffle;
use cube_of_sea::scene::{Grip, Keys, Tool};
use cube_of_sea::work::Job;
use cube_of_sea::{Chip, Quality, Scene};
use js_sys::{Function, Promise};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlCanvasElement;
use wgpu::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance)]
    fn now() -> f64;
    /// What browsers call textures that can stay on the chip, if they know them.
    #[wasm_bindgen(thread_local_v2, js_namespace = GPUTextureUsage, js_name = TRANSIENT_ATTACHMENT)]
    static BRIEF: Option<u32>;
}

/// Longest stretch of work while the page loads, in milliseconds.
const SLICE: f64 = 30.0;

#[wasm_bindgen]
pub struct Sea {
    scene: Scene,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    device: Device,
    queue: Queue,
    lost: Arc<AtomicBool>,
    paused: bool,
    beat: Beat,
    /// The share of the screen's pixels, along an edge, that somebody has chosen. 0: as many as go well.
    resolution: f32,
}
controls::page_panel!(Sea);

fn name(grip: Grip) -> String {
    match grip {
        Grip::Water => "water",
        Grip::Yacht => "yacht",
        Grip::Block => "lean",
        Grip::View | Grip::Nothing => "view",
    }
    .into()
}

#[wasm_bindgen]
impl Sea {
    /// Gets the scene ready. quality: 0 to 2; cube: the one to begin with; calm: without motion that nobody asked for;
    /// breathe: told how many steps are done now and then, and gives a promise to wait for before the next ones.
    pub async fn open(canvas: HtmlCanvasElement, quality: u8, cube: usize, calm: bool, breathe: Function) -> Result<Sea, JsValue> {
        console_error_panic_hook::set_once();
        let instance = Instance::new(InstanceDescriptor { backends: Backends::BROWSER_WEBGPU, ..InstanceDescriptor::new_without_display_handle() });
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(JsError::from)?;
        let options = RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, compatible_surface: Some(&surface), ..Default::default() };
        let adapter = instance.request_adapter(&options).await.map_err(JsError::from)?;
        let limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = adapter.request_device(&DeviceDescriptor { required_limits: limits, ..Default::default() }).await.map_err(JsError::from)?;
        let lost = Arc::new(AtomicBool::new(false));
        let tell = lost.clone();
        device.set_device_lost_callback(move |reason, _| tell.store(reason != DeviceLostReason::Destroyed, Ordering::Relaxed));
        let config = surface.get_default_config(&adapter, 2, 2).ok_or_else(|| JsError::new("this canvas cannot show what the graphics device draws"))?;

        let errors = device.push_error_scope(ErrorFilter::Validation);
        shuffle((js_sys::Math::random() * f64::from(u32::MAX)) as u32);
        let quality = [Quality::Low, Quality::Medium, Quality::High][quality.min(2) as usize];
        let chip = Chip { brief: BRIEF.with(Option::is_some), ..Chip::new(device.clone(), queue.clone(), config.format) };
        let mut job = Job::new(Scene::new(chip, quality, cube, calm));
        let mut done = 0;
        let rest = async |done: u32| JsFuture::from(breathe.call1(&JsValue::NULL, &done.into())?.dyn_into::<Promise>()?).await;
        let scene = 'load: loop {
            let start = now();
            while now() - start < SLICE {
                if let Some(scene) = job.step() {
                    break 'load scene;
                }
                done += 1;
            }
            rest(done).await?;
        };
        surface.configure(&device, &config);
        let mut sea = Sea { scene, surface, config, device, queue, lost, paused: calm, beat: Beat::new(60.0), resolution: 0.0 };

        // The first picture takes a while: the browser compiles the shaders for it
        sea.draw();
        let shown = Arc::new(AtomicBool::new(false));
        let tell = shown.clone();
        sea.queue.on_submitted_work_done(move || tell.store(true, Ordering::Relaxed));
        while !shown.load(Ordering::Relaxed) && !sea.is_lost() {
            done += 1;
            rest(done).await?;
        }
        match errors.pop().await {
            Some(e) => Err(JsError::new(&e.to_string()).into()), // this browser turns down a shader that others take
            None => Ok(sea),
        }
    }

    /// The size of the canvas, how much of its edges the controls cover, how many pixels to draw, and the share of them, along
    /// either axis, that the water is worked out for.
    #[allow(clippy::too_many_arguments)]
    pub fn resize(&mut self, w: f64, h: f64, left: f64, right: f64, top: f64, bottom: f64, width: u32, height: u32, share: f64) {
        let [width, height] = [width, height].map(|v| v.min(self.device.limits().max_texture_dimension_2d));
        if [width, height] != [self.config.width, self.config.height] {
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&self.device, &self.config);
        }
        self.scene.resize([w, h], Margins { left, right, top, bottom }, [width, height], share);
    }

    /// The screen shows a picture at `now`, in milliseconds. Is one of ours due for it?
    pub fn due(&mut self, now: f64) -> bool {
        self.beat.due(now).is_some()
    }
    /// Moves on by dt seconds. Returns whether there is something new to draw.
    pub fn update(&mut self, dt: f64) -> bool {
        self.scene.update(dt)
    }
    pub fn draw(&mut self) {
        match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(picture) | CurrentSurfaceTexture::Suboptimal(picture) => {
                self.scene.draw(&picture.texture.create_view(&Default::default()));
                self.queue.present(picture);
            }
            _ => self.surface.configure(&self.device, &self.config),
        }
    }
    /// Whether the graphics device is gone, and everything on it.
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Builds the other cubes, for about so many milliseconds. Returns whether there is more to do.
    pub fn work(&mut self, ms: f64) -> bool {
        let end = now() + ms;
        self.scene.work(true, || now() >= end)
    }
    /// Changes over to another cube as soon as it is ready.
    pub fn choose(&mut self, cube: usize) {
        self.scene.choose(cube);
    }
    /// Whether people wait for a cube.
    pub fn is_late(&self) -> bool {
        self.scene.is_late()
    }
    /// The cube on show.
    pub fn cube(&self) -> usize {
        self.scene.cube()
    }

    /// Something comes down on the canvas: a kind of pointer, or 'lean' or 'look' to do that wherever it is. Returns what
    /// it takes hold of: 'water', 'yacht', 'lean' or 'view'.
    pub fn press(&mut self, id: i32, x: f64, y: f64, tool: &str) -> String {
        let tool = match tool {
            "lean" => Tool::Lean,
            "look" => Tool::Look,
            "mouse" => Tool::Mouse,
            _ => Tool::Finger,
        };
        name(self.scene.press(id, [x, y], tool))
    }
    pub fn drag(&mut self, id: i32, x: f64, y: f64) {
        self.scene.drag(id, [x, y]);
    }
    /// It goes up again. Returns whether it poked something, which only a tap does.
    pub fn release(&mut self, id: i32, tap: bool) -> bool {
        self.scene.release(id, tap)
    }
    /// What the mouse would take hold of here.
    pub fn under(&self, x: f64, y: f64) -> String {
        name(self.scene.under([x, y]))
    }

    /// What the keyboard does: power ahead, rudder to starboard, and turning the view to the right and up.
    pub fn keys(&mut self, throttle: f64, rudder: f64, right: f64, up: f64) {
        self.scene.keys = Keys { throttle, rudder, spin: [right, up] };
    }
    pub fn zoom(&mut self, factor: f64) {
        self.scene.camera.zoom(factor);
    }
    /// Leans the block: right and towards the viewer, up to 1.
    pub fn lean(&mut self, right: f64, near: f64) {
        self.scene.lean(right, near);
    }
    /// Drives the yacht in the same way.
    pub fn steer(&mut self, right: f64, near: f64) {
        self.scene.steer(right, near);
    }
    /// Which way the block leans, as `lean` takes it, and where the yacht points: an angle, clockwise from the right.
    pub fn dials(&self) -> Vec<f64> {
        let ([right, near], [x, y]) = (self.scene.slant(), self.scene.course());
        vec![right, near, y.atan2(x)]
    }

    /// How rough the sea is, from 0 to 1.
    pub fn sea(&self) -> f64 {
        self.scene.sea()
    }
    /// What the phone felt during the last dt seconds: where gravity pulls and how hard, shaking included, in units of
    /// gravity: to the right, up, and out of the screen.
    pub fn feel(&mut self, right: f64, up: f64, out: f64, dt: f64) {
        self.scene.feel([right, up, out], dt);
    }
    /// The phone no longer tells about its motion.
    pub fn rest(&mut self) {
        self.scene.rest();
    }
}

impl controls::Panel for Sea {
    fn set(&mut self, id: &str, value: f32) {
        match id {
            "cube" => self.scene.choose(value.max(0.0) as usize),
            "waves" => self.scene.set_sea(value.clamp(0.0, 1.0).into()),
            "still" => {
                self.paused = value >= 0.5;
                self.scene.pause(self.paused);
            }
            "rate" => self.beat.rate = value.max(0.0),
            "resolution" => self.resolution = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn act(&mut self, id: &str, _luck: f32) {
        if id == "reset" {
            self.scene.reset();
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        Some(match id {
            "cube" => self.scene.wanted() as f32,
            "waves" => self.scene.sea() as f32,
            "still" => self.paused.into(),
            "reset" => 1.0,
            "rate" => self.beat.rate,
            "resolution" => self.resolution,
            _ => return None,
        })
    }

    fn news(&self) -> Option<String> {
        self.scene.is_late().then(|| "Filling the block".into())
    }
}
