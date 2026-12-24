//! Browser shell: hands a canvas to the renderer and forwards input. All page
//! furniture (buttons, slider, sound) lives in web/index.html.
use crate::app::App;
use crate::render::{Quality, Renderer, gpu::Gpu};
use crate::scene::Builder;
use glam::{Vec2, vec2, vec3};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlCanvasElement;
use wgpu::*;

/// Give the page a chance to paint between slices of work.
async fn breathe() {
    let p = js_sys::Promise::new(&mut |ok, _| {
        web_sys::window().unwrap().set_timeout_with_callback_and_timeout_and_arguments_0(&ok, 0).unwrap();
    });
    let _ = JsFuture::from(p).await;
}

fn now() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

/// Internal resolution steps the governor moves between, and the share of
/// foliage detail kept at each: resolution alone does not help a card that is
/// short on geometry.
const SCALES: [f32; 7] = [0.42, 0.5, 0.58, 0.67, 0.77, 0.88, 1.0];
const TRIM: [f32; 7] = [0.55, 0.64, 0.74, 0.84, 0.93, 1.0, 1.0];
/// Lowest step worth using in each tier before the next tier down looks better.
const LEAST: [usize; 3] = [0, 2, 3];

/// Keeps the picture smooth: trades internal resolution, then quality.
struct Governor {
    auto: bool,
    step: usize,
    gpu_ms: Rc<Cell<f32>>,
    waiting: Rc<Cell<bool>>,
    frame_ms: f32,
    /// Frames to wait before judging again.
    settle: u32,
    /// Frames with time to spare, and how many it takes to step up.
    calm: u32,
    wait: u32,
    /// Frames since the last step up.
    raised: u32,
}

#[wasm_bindgen]
pub struct Stage {
    app: App,
    r: Renderer,
    surface: Surface<'static>,
    conf: SurfaceConfiguration,
    tier: usize,
    gov: Governor,
    lost: Rc<Cell<bool>>,
    name: String,
}

#[wasm_bindgen(start)]
pub fn main() {
    std::panic::set_hook(Box::new(|i| web_sys::console::error_1(&format!("{i}").into())));
}

fn fail(s: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&s.to_string())
}

#[wasm_bindgen]
impl Stage {
    /// Build everything. `tier`: 0 light, 1 medium, 2 full, 3 pick for me.
    /// `start` is the viewpoint to open on, or -1 for the first.
    /// `progress(fraction, label)` is called between slices of work.
    pub async fn create(canvas: HtmlCanvasElement, tier: u32, small: bool, start: i32, progress: js_sys::Function) -> Result<Stage, JsValue> {
        let say = |f: f32, s: &str| {
            let _ = progress.call2(&JsValue::NULL, &f.into(), &s.into());
        };
        say(0.0, "Waking the graphics card");
        let instance = Instance::new(InstanceDescriptor { backends: Backends::BROWSER_WEBGPU, ..InstanceDescriptor::new_without_display_handle() });
        let size = (canvas.width().max(16), canvas.height().max(16));
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(fail)?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, compatible_surface: Some(&surface), ..Default::default() })
            .await
            .map_err(fail)?;
        let info = adapter.get_info();
        let name = format!("{} {}", info.name, info.driver).trim().to_lowercase();
        let (dev, q) = adapter.request_device(&DeviceDescriptor { required_limits: Limits::default(), ..Default::default() }).await.map_err(fail)?;
        let lost = Rc::new(Cell::new(false));
        {
            // the callback must be Send on paper; the page is single-threaded
            struct Flag(Rc<Cell<bool>>);
            unsafe impl Send for Flag {}
            unsafe impl Sync for Flag {}
            let flag = Flag(lost.clone());
            dev.set_device_lost_callback(move |why, msg| {
                let f = &flag;
                web_sys::console::warn_1(&format!("device lost: {why:?} {msg}").into());
                f.0.set(true);
            });
        }
        let count = std::sync::atomic::AtomicU32::new(0);
        dev.on_uncaptured_error(std::sync::Arc::new(move |e: Error| {
            if count.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 6 {
                web_sys::console::error_1(&format!("gpu: {e}").into());
            }
        }));

        let auto = tier > 2;
        let tier = if auto { guess(&name, small) } else { tier as usize };

        let mut b = Builder::new(tier == 0);
        let mut t = now();
        loop {
            let label = b.label();
            match b.step() {
                Some(f) => {
                    if now() - t > 24.0 {
                        say(0.04 + 0.70 * f, &label);
                        breathe().await;
                        t = now();
                    }
                }
                None => break,
            }
        }
        let mut app = App::new(b.finish());
        if start > 0 && (start as usize) < app.yard.views.len() {
            app.place(start as usize);
            app.settle();
        }
        say(0.76, "Mixing paint and rust");
        breathe().await;

        let mut conf = surface.get_default_config(&adapter, size.0, size.1).ok_or_else(|| fail("no surface format"))?;
        conf.format = conf.format.remove_srgb_suffix();
        conf.present_mode = PresentMode::AutoVsync;
        conf.desired_maximum_frame_latency = 2;
        surface.configure(&dev, &conf);
        let step = [3, 4, 5][tier];
        let mut r = Renderer::new(Gpu { dev, q }, &app.yard.world, size, SCALES[step], conf.format, Quality::tier(tier));
        say(0.86, "Letting the light in");
        breathe().await;
        app.yard.world.bank.drop_data();

        // first pictures off screen, so pipelines compile behind the curtain;
        // the last few are timed to pick settings this card can hold
        let warm = r.gpu.target("warm up", size.0, size.1, conf.format);
        let (mut tier, mut step) = (tier, step);
        let mut ms = 0.0f32;
        for round in 0..3 {
            let n = if round == 0 { 10 } else { 5 };
            ms = 0.0;
            for k in 0..n {
                let t0 = now();
                let f = app.update(1.0 / 60.0);
                r.frame(&app.yard.world, &f, &warm.v);
                done(&r.gpu.q).await;
                if k >= n - 4 {
                    ms += (now() - t0) as f32 * 0.25;
                }
                say(0.87 + 0.012 * (k + round * 4).min(10) as f32, "Letting the light in");
            }
            if !auto || tier == 0 || ms < 30.0 {
                break;
            }
            tier -= 1;
            r.set_quality(Quality::tier(tier));
        }
        warm.t.destroy();
        let fits = |s: usize| ms * (SCALES[s] / SCALES[step]).powi(2) < 13.0;
        step = (LEAST[tier]..SCALES.len() - (tier == 0) as usize).rev().find(|&s| fits(s)).unwrap_or(LEAST[tier]);
        app.settle();
        say(1.0, "");
        let mut stage = Stage {
            app,
            r,
            surface,
            conf,
            tier,
            gov: Governor { auto, step, gpu_ms: Rc::new(Cell::new(0.0)), waiting: Rc::new(Cell::new(false)), frame_ms: 16.0, settle: 60, calm: 0, wait: 150, raised: 9999 },
            lost,
            name,
        };
        stage.fit();
        Ok(stage)
    }

    /// Apply the governor's step.
    fn fit(&mut self) {
        let k = self.gov.step;
        self.r.resize((self.conf.width, self.conf.height), SCALES[k]);
        self.r.quality.detail = Quality::tier(self.tier).detail * TRIM[k];
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        let (w, h) = (w.clamp(16, 8192), h.clamp(16, 8192));
        if (w, h) == (self.conf.width, self.conf.height) {
            return;
        }
        (self.conf.width, self.conf.height) = (w, h);
        self.surface.configure(&self.r.gpu.dev, &self.conf);
        self.fit();
        self.gov.settle = 30;
    }

    /// Draw one frame. Returns false once the graphics device is gone.
    pub fn frame(&mut self, ms: f32) -> bool {
        if self.lost.get() {
            return false;
        }
        self.govern(ms);
        let f = self.app.update(ms * 0.001);
        let t = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => t,
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.r.gpu.dev, &self.conf);
                return true;
            }
            _ => return true,
        };
        let v = t.texture.create_view(&TextureViewDescriptor { format: Some(self.conf.format), ..Default::default() });
        self.r.frame(&self.app.yard.world, &f, &v);
        self.r.gpu.q.present(t);
        if !self.gov.waiting.get() {
            // how long the card takes to finish what it was just given
            let (g, w, t0) = (self.gov.gpu_ms.clone(), self.gov.waiting.clone(), now());
            w.set(true);
            struct Free<T>(T);
            unsafe impl<T> Send for Free<T> {}
            let p = Free((g, w, t0));
            self.r.gpu.q.on_submitted_work_done(move || {
                let p = p;
                let (g, w, t0) = &p.0;
                let ms = (now() - t0) as f32;
                g.set(if g.get() == 0.0 { ms } else { g.get() * 0.85 + ms * 0.15 });
                w.set(false);
            });
        }
        true
    }

    fn govern(&mut self, ms: f32) {
        let g = &mut self.gov;
        g.frame_ms += (ms.min(120.0) - g.frame_ms) * 0.08;
        g.raised = g.raised.saturating_add(1);
        if g.settle > 0 {
            g.settle -= 1;
            return;
        }
        let gpu = g.gpu_ms.get();
        let least = if g.auto { LEAST[self.tier] } else { 0 };
        if g.frame_ms > 21.5 && gpu > 12.0 {
            g.calm = 0;
            if g.raised < 400 {
                g.wait = 3000; // the last step up was one too many
            }
            if g.step > least {
                g.step = g.step.saturating_sub(if g.frame_ms > 40.0 { 2 } else { 1 }).max(least);
            } else if g.auto && self.tier > 0 {
                self.tier -= 1;
                g.step = 3;
                self.r.set_quality(Quality::tier(self.tier));
            } else {
                return;
            }
        } else if g.frame_ms < 17.6 && gpu < 9.5 && g.step + 1 < SCALES.len() {
            g.calm += 1;
            if g.calm < g.wait {
                return;
            }
            (g.calm, g.wait, g.raised) = (0, 150, 0);
            g.step += 1;
        } else {
            g.calm = g.calm.saturating_sub(1);
            return;
        }
        g.settle = 30;
        self.fit();
    }

    /// Advance the scene without drawing it; the page's tests use this.
    pub fn tick(&mut self, ms: f32) {
        self.app.update(ms * 0.001);
    }
    /// x, y, z, heading, tilt, 1 in flight, 1 off the ground, doors ajar.
    pub fn pose(&self) -> Vec<f32> {
        let (p, yaw, pitch) = self.app.camera();
        let ajar = self.app.yard.doors.iter().filter(|d| d.target > 0.5).count();
        vec![p.x, p.y, p.z, yaw, pitch, self.app.moving() as u32 as f32, self.app.in_air() as u32 as f32, ajar as f32]
    }

    // ------------------------------------------------------------ input

    pub fn look(&mut self, yaw: f32, pitch: f32) {
        self.app.look(yaw, pitch);
    }
    pub fn release(&mut self, yaw: f32, pitch: f32) {
        self.app.release(yaw, pitch);
    }
    pub fn walk(&mut self, x: f32, y: f32, rise: f32, run: bool) {
        self.app.input.mv = vec2(x, y);
        self.app.input.rise = rise;
        self.app.input.run = run;
    }
    pub fn zoom(&mut self, k: f32) {
        self.app.zoom_by(k);
    }
    /// Returns 1 for a door, 2 for leaves, 3 for the ground, 0 for nothing.
    pub fn tap(&mut self, x: f32, y: f32, twice: bool) -> u32 {
        use crate::app::Tap::*;
        let p: Vec2 = vec2(x, y);
        match self.app.tap(p, self.conf.width as f32 / self.conf.height as f32, twice) {
            Door => 1,
            Leaves => 2,
            Ground => 3,
            Nothing => 0,
        }
    }

    // ------------------------------------------------------------ settings

    /// The viewpoint the visitor is at or flying to, -1 once they wander off.
    pub fn view(&self) -> i32 {
        let a = &self.app;
        let v = &a.yard.views[a.view % a.yard.views.len()];
        if a.moving() || (a.camera().0 - v.pos).length() < 2.5 { a.view as i32 } else { -1 }
    }
    pub fn go(&mut self, i: usize) {
        self.app.go(i);
    }
    pub fn place(&mut self, i: usize) {
        self.app.place(i);
    }
    /// Stand exactly here at this hour, without a flight or a fade.
    pub fn stand(&mut self, x: f32, y: f32, z: f32, yaw: f32, pitch: f32, hour: f32) {
        self.app.stand(vec3(x, y, z), yaw, pitch);
        self.app.own_time = false;
        self.app.hour_to = hour.rem_euclid(24.0);
        self.app.settle();
    }
    pub fn set_hour(&mut self, h: f32) {
        self.app.own_time = false;
        self.app.hour_to = h.rem_euclid(24.0);
    }
    pub fn hour(&self) -> f32 {
        self.app.hour
    }
    pub fn set_clock(&mut self, on: bool) {
        self.app.clock = on;
        if on {
            self.app.own_time = false;
        }
    }
    pub fn set_rain(&mut self, on: bool) {
        self.app.raining = on;
    }
    pub fn set_wind(&mut self, w: f32) {
        self.app.windy = w;
    }
    pub fn set_tour(&mut self, on: bool) {
        self.app.set_tour(on);
    }
    pub fn touring(&self) -> bool {
        self.app.tour
    }
    pub fn set_calm(&mut self, on: bool) {
        self.app.calm = on;
    }
    /// 0 light, 1 medium, 2 full, 3 automatic.
    pub fn set_quality(&mut self, n: u32) {
        self.gov.auto = n > 2;
        let t = if n > 2 { guess(&self.name, false) } else { n as usize };
        if t != self.tier {
            self.tier = t;
            self.r.set_quality(Quality::tier(t));
        }
        self.gov.step = self.gov.step.max(LEAST[t]);
        self.gov.settle = 45;
        self.fit();
    }
    pub fn tier(&self) -> usize {
        self.tier
    }
    /// Wind, rain, night and shelter, for the sound of the place.
    pub fn air(&self) -> Vec<f32> {
        self.app.air_state().to_vec()
    }
    pub fn info(&self) -> String {
        let s = self.r.stats;
        let (w, h) = self.r.render_size();
        format!(
            "{{\"tris\":{},\"shadow\":{},\"draws\":{},\"objs\":{},\"w\":{w},\"h\":{h},\"tier\":{},\"gpu\":{:.1},\"ms\":{:.1},\"name\":\"{}\"}}",
            s.tris,
            s.shadow_tris,
            s.draws,
            s.objs,
            self.tier,
            self.gov.gpu_ms.get(),
            self.gov.frame_ms,
            self.name.replace(['"', '\\'], "")
        )
    }
}

/// Names of the viewpoints, in order; known before anything is built.
#[wasm_bindgen]
pub fn views() -> Vec<String> {
    crate::scene::views().iter().map(|v| v.name.to_string()).collect()
}

/// Wait until the card has finished everything submitted so far.
async fn done(q: &Queue) {
    let p = js_sys::Promise::new(&mut |ok, _| {
        struct Free(js_sys::Function);
        unsafe impl Send for Free {}
        let f = Free(ok);
        q.on_submitted_work_done(move || {
            let f = f;
            let _ = f.0.call0(&JsValue::NULL);
        });
    });
    let _ = JsFuture::from(p).await;
}

/// Rough first guess; the governor corrects it within a few seconds.
fn guess(name: &str, small: bool) -> usize {
    let has = |s: &[&str]| s.iter().any(|k| name.contains(k));
    if small || has(&["swiftshader", "llvmpipe", "adreno", "mali", "powervr", "xclipse", "qualcomm", "arm", "imagination"]) {
        0
    } else if has(&["intel", "gen-9", "gen-11", "gen-12", "xe"]) {
        1
    } else {
        2
    }
}
