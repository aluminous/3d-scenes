//! Browser shell: hands a canvas to the renderer and forwards input. The page
//! around it (buttons, slider, sound, saved settings) is web/main.js.
use crate::app::App;
use crate::render::FrameIn;
use crate::render::{Quality, Renderer, Shaders, gpu::Gpu};
use crate::scene::Builder;
use controls::{Beat, Change, Hands, Pace, Panel, guess};
use glam::vec3;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlCanvasElement;
use wgpu::*;

fn now() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

/// A browser that tells of finished work this many ms late cannot be used as a stopwatch.
const LATE: f32 = 20.0;

#[wasm_bindgen]
pub struct Stage {
    app: App,
    r: Renderer,
    surface: Surface<'static>,
    conf: SurfaceConfiguration,
    pace: Pace,
    /// Which of the screen's pictures to draw.
    beat: Beat,
    hands: Hands,
    /// The browser's words for the graphics card, and whether it sits in a phone.
    card: String,
    small: bool,
    /// Smoothed time the card needs for a picture, and whether it is being taken.
    gpu_ms: Rc<Cell<f32>>,
    waiting: Rc<Cell<bool>>,
    /// How long the browser takes to tell that work is finished.
    late: f32,
    lost: Rc<Cell<bool>>,
    /// 0 light, 1 medium, 2 full, 3 to suit the card.
    detail: u32,
    /// The yard was grown for the light tier, without the finest plants.
    light: bool,
}

/// Where the visitor was when a yard was closed.
#[wasm_bindgen]
pub struct Left((usize, crate::app::Pose));

controls::page_hands!(Stage, hands);
controls::page_panel!(Stage);

#[wasm_bindgen(start)]
pub fn main() {
    std::panic::set_hook(Box::new(|i| web_sys::console::error_1(&format!("{i}").into())));
}

fn fail(s: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&s.to_string())
}

/// The browser's callbacks must be `Send` on paper; the page has one thread.
struct Free<T>(T);
unsafe impl<T> Send for Free<T> {}
unsafe impl<T> Sync for Free<T> {}

#[wasm_bindgen]
impl Stage {
    /// Build everything. `tier`: 0 light, 1 medium, 2 full, 3 to suit the
    /// `card`, which may be `small`, in a phone. `start` is the viewpoint to
    /// open on, or -1 for the first. `progress(fraction, label)` is called
    /// between slices of work and its promise awaited, so that the page can paint.
    pub async fn create(
        canvas: HtmlCanvasElement,
        tier: u32,
        card: String,
        small: bool,
        start: i32,
        progress: js_sys::Function,
    ) -> Result<Stage, JsValue> {
        let say = async |f: f32, s: &str| {
            if let Ok(p) = progress.call2(&JsValue::NULL, &f.into(), &s.into()) {
                let _ = JsFuture::from(js_sys::Promise::resolve(&p)).await;
            }
        };
        say(0.0, "Waking the graphics card").await;
        let instance = Instance::new(InstanceDescriptor {
            backends: Backends::BROWSER_WEBGPU,
            ..InstanceDescriptor::new_without_display_handle()
        });
        let size = (canvas.width().max(16), canvas.height().max(16));
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(fail)?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(fail)?;
        let (dev, q) = adapter
            .request_device(&DeviceDescriptor { required_limits: Limits::default(), ..Default::default() })
            .await
            .map_err(fail)?;
        let lost = Rc::new(Cell::new(false));
        let flag = Free(lost.clone());
        dev.set_device_lost_callback(move |why, msg| {
            let f = &flag;
            if !matches!(why, DeviceLostReason::Destroyed) {
                web_sys::console::warn_1(&format!("device lost: {why:?} {msg}").into());
            }
            f.0.set(true);
        });
        let count = std::sync::atomic::AtomicU32::new(0);
        dev.on_uncaptured_error(std::sync::Arc::new(move |e: Error| {
            if count.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 6 {
                web_sys::console::error_1(&format!("gpu: {e}").into());
            }
        }));
        let mut conf = surface.get_default_config(&adapter, size.0, size.1).ok_or_else(|| fail("no surface format"))?;
        conf.format = conf.format.remove_srgb_suffix();
        conf.present_mode = PresentMode::AutoVsync;
        conf.desired_maximum_frame_latency = 2;
        surface.configure(&dev, &conf);

        // the browser compiles shaders on the side while the yard is built here
        let mut pace = Pace::new(guess(&card, small), (tier < 3).then_some(tier as usize));
        let gpu = Gpu { dev, q };
        let shaders = Shaders::new(&gpu, conf.format, Quality::tier(pace.tier));
        let light = pace.tier == 0;
        let mut b = Builder::new(light);
        let mut t = now();
        while let Some(f) = b.step() {
            if now() - t > 24.0 {
                say(0.04 + 0.70 * f, &b.label()).await;
                t = now();
            }
        }
        let mut app = App::new(b.finish());
        app.aspect = size.0 as f32 / size.1 as f32;
        app.place(if (start as usize) < app.yard.views.len() { start as usize } else { 0 });
        app.settle();
        say(0.76, "Mixing paint and rust").await;
        let mut r = Renderer::with(shaders, gpu, &app.yard.world, size, pace.scale());
        app.yard.world.drop_data();

        // first pictures off screen, so pipelines compile behind the curtain;
        // the last few are timed to pick settings this card can hold
        let warm = r.gpu.target("warm up", size.0, size.1, conf.format);
        let (mut late, mut bar) = (f32::MAX, 0.86);
        loop {
            let mut ms = 0.0;
            for k in 0..10 {
                if k >= 6 {
                    // Nothing is left to do now, so this is the delay of the news alone.
                    // Any one of the four may be held up, so the shortest counts.
                    let t = now();
                    done(&r.gpu.q).await;
                    late = late.min((now() - t) as f32);
                }
                let t = now();
                let f = app.update(1.0 / 60.0);
                r.frame(&app.yard.world, &f, &warm.v);
                done(&r.gpu.q).await;
                if k >= 6 {
                    ms += (now() - t) as f32 * 0.25;
                }
                bar += (0.995 - bar) * 0.12;
                say(bar, "Letting the light in").await;
            }
            if late > LATE {
                break;
            }
            let ms = (ms - late).max(0.0);
            if !pace.too_slow(ms) {
                pace.open(ms);
                break;
            }
            r.set_quality(Quality::tier(pace.tier));
        }
        warm.t.destroy();
        app.settle();
        let mut stage = Stage {
            app,
            r,
            surface,
            conf,
            pace,
            beat: Beat::new(60.0),
            hands: Hands::new(true),
            card,
            small,
            gpu_ms: Rc::default(),
            waiting: Rc::default(),
            late,
            lost,
            detail: tier.min(3),
            light,
        };
        stage.fit();
        say(1.0, "").await;
        Ok(stage)
    }

    /// Draw at the pace keeper's resolution and detail.
    fn fit(&mut self) {
        self.r.resize((self.conf.width, self.conf.height), self.pace.scale());
        self.r.quality.detail = Quality::tier(self.pace.tier).detail * self.pace.trim();
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        let (w, h) = (w.clamp(16, 8192), h.clamp(16, 8192));
        if (w, h) == (self.conf.width, self.conf.height) {
            return;
        }
        (self.conf.width, self.conf.height) = (w, h);
        self.app.aspect = w as f32 / h as f32;
        self.surface.configure(&self.r.gpu.dev, &self.conf);
        self.fit();
        self.pace.rest(30);
    }

    /// The screen is about to show a picture, at `now` in milliseconds. Returns
    /// the time since the last frame if another is due, or 0.
    pub fn due(&mut self, now: f64) -> f32 {
        self.beat.due(now).unwrap_or(0.0)
    }
    /// The page was out of sight; the time that went by is no slow frame.
    pub fn rest(&mut self) {
        self.beat.rest();
        self.pace.rest(30);
    }

    /// Do what the hands ask for and let time pass.
    fn step(&mut self, ms: f32) -> FrameIn {
        let moves = self.hands.next(ms * 0.001);
        self.app.obey(&moves);
        self.app.update(ms * 0.001)
    }

    /// Draw one frame. Returns false once the graphics device is gone.
    pub fn frame(&mut self, ms: f32) -> bool {
        if self.lost.get() {
            return false;
        }
        let card = (self.late < LATE).then(|| (self.gpu_ms.get() - self.late).max(0.0));
        self.pace.aim(self.beat.goal());
        match self.pace.judge(ms, card) {
            Change::None => {}
            Change::Step => self.fit(),
            Change::Tier => {
                self.r.set_quality(Quality::tier(self.pace.tier));
                self.fit();
            }
        }
        let f = self.step(ms);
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
        if !self.waiting.replace(true) {
            // how long the card takes to finish what it was just given
            let p = Free((self.gpu_ms.clone(), self.waiting.clone(), now()));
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

    /// Advance the scene without drawing it; the page's tests use this.
    pub fn tick(&mut self, ms: f32) {
        self.step(ms);
    }
    /// x, y, z, heading, tilt, 1 in flight, 1 off the ground, doors ajar.
    pub fn pose(&self) -> Vec<f32> {
        let (p, yaw, pitch) = self.app.camera();
        let ajar = self.app.yard.doors.iter().filter(|d| d.target > 0.5).count();
        vec![p.x, p.y, p.z, yaw, pitch, self.app.moving() as u32 as f32, self.app.in_air() as u32 as f32, ajar as f32]
    }

    /// What the last tap hit: 1 for a door, 2 for leaves, 3 for the ground, 0 for nothing. Told once.
    pub fn tapped(&mut self) -> u32 {
        use crate::app::Tap::*;
        match std::mem::replace(&mut self.app.tapped, Nothing) {
            Door => 1,
            Leaves => 2,
            Ground => 3,
            Nothing => 0,
        }
    }

    /// More detail is asked for than this yard was grown with. It takes another one.
    pub fn thin(&self) -> bool {
        self.light && self.pace.tier > 0
    }
    /// Give up the graphics device and its memory at once, not whenever the browser gets round to it.
    /// Returns where the visitor was, for another yard's `go_on`.
    pub fn close(self) -> Left {
        self.r.gpu.dev.destroy();
        Left(self.app.leave())
    }
    pub fn go_on(&mut self, left: Left) {
        self.app.go_on(left.0);
    }

    // ------------------------------------------------------------ settings

    /// The viewpoint the visitor is at or flying to, -1 once they wander off.
    pub fn view(&self) -> i32 {
        let a = &self.app;
        let v = &a.yard.views[a.view % a.yard.views.len()];
        if a.moving() || (a.camera().0 - v.pos).length() < 2.5 { a.view as i32 } else { -1 }
    }
    pub fn place(&mut self, i: usize) {
        self.app.place(i);
    }
    /// Stand exactly here at this hour, without a flight or a fade.
    /// `own_time`: viewpoints still bring their own hour.
    pub fn stand(&mut self, x: f32, y: f32, z: f32, yaw: f32, pitch: f32, hour: f32, own_time: bool) {
        self.app.stand(vec3(x, y, z), yaw, pitch);
        self.app.own_time = own_time;
        self.app.hour_to = hour.rem_euclid(24.0);
        self.app.settle();
    }
    pub fn own_time(&self) -> bool {
        self.app.own_time
    }
    /// The hour as set; the light takes a moment to follow.
    pub fn hour(&self) -> f32 {
        self.app.hour_to
    }
    pub fn set_calm(&mut self, on: bool) {
        self.app.calm = on;
    }
    /// Whatever moves by itself stands still, or goes on.
    pub fn set_pause(&mut self, on: bool) {
        self.hands.pause = on;
    }
    pub fn paused(&self) -> bool {
        self.hands.pause
    }
    /// Wind, rain, night and shelter, for the sound of the place.
    pub fn air(&self) -> Vec<f32> {
        self.app.air_state().to_vec()
    }
    /// Milliseconds between frames, width and height drawn at, and triangles in view.
    pub fn info(&self) -> Vec<f32> {
        let (w, h) = self.r.render_size();
        vec![self.pace.frame_ms, w as f32, h as f32, self.r.stats.tris as f32]
    }
}

/// The ids are those of `wallpaper/scene.json`.
impl Panel for Stage {
    fn set(&mut self, id: &str, value: f32) {
        let on = value > 0.5;
        match id {
            "view" => {
                self.app.set_tour(false);
                self.app.go(value.max(0.0) as usize);
            }
            "tour" => self.app.set_tour(on),
            "hour" => {
                self.app.own_time = false;
                self.app.hour_to = value.rem_euclid(24.0);
            }
            "passes" => {
                self.app.clock = on;
                if on {
                    self.app.own_time = false;
                }
            }
            "rain" => self.app.raining = on,
            "wind" => self.app.windy = value,
            "quality" if value as u32 != self.detail => {
                self.detail = value as u32;
                self.pace.choose(guess(&self.card, self.small), (self.detail < 3).then_some(self.detail as usize));
                self.r.set_quality(Quality::tier(self.pace.tier));
                self.fit();
            }
            "rate" => self.beat.rate = value.max(0.0),
            "resolution" if self.pace.fix((value > 0.0).then_some(value)) => self.fit(),
            _ => {}
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        Some(match id {
            "view" => self.view() as f32,
            "tour" => self.app.tour as u32 as f32,
            "hour" => self.app.hour_to,
            "passes" => self.app.clock as u32 as f32,
            "rain" => self.app.raining as u32 as f32,
            "wind" => self.app.windy,
            "quality" => self.detail as f32,
            "rate" => self.beat.rate,
            "resolution" => self.pace.fixed().unwrap_or(0.0),
            _ => return None,
        })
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
        let f = Free(ok);
        q.on_submitted_work_done(move || {
            let f = f;
            let _ = f.0.call0(&JsValue::NULL);
        });
    });
    let _ = JsFuture::from(p).await;
}
