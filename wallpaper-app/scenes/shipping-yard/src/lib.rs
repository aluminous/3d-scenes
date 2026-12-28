#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::{HDR, METALFX}, Core, Input};
use controls::{Change, Pace};
use overgrown_yard::app::App;
use overgrown_yard::render::{gpu::Gpu, Quality, Renderer};
use overgrown_yard::scene::Builder;
use wgpu::*;

struct Yard { app: App, renderer: Renderer, pace: Pace, size: (u32, u32), view: usize, tour: bool }

/// The most pixels to work out at each quality, unless a resolution is chosen. The renderer fills in the rest over several frames.
const PIXELS: [f32; 3] = [0.5e6, 0.9e6, 1.6e6];

// the order of wallpaper/scene.json
fn view(i: &Input) -> usize { i.settings[0] as usize }
fn tour(i: &Input) -> bool { i.settings[1] > 0.5 }
fn set(app: &mut App, i: &Input) {
    app.hour_to = i.hour;
    app.raining = i.settings[2] > 0.5;
    app.windy = i.settings[3];
}

/// Begins with all the pixels that there may be: most chips manage them, and a slow one soon has fewer.
fn pace(tier: usize) -> Pace {
    let mut pace = Pace::new(tier, Some(tier));
    pace.open(0.0);
    pace
}

impl Yard {
    /// Draws at the resolution and detail that the pace has come to.
    fn fit(&mut self) {
        let most = (PIXELS[self.pace.tier] / (self.size.0 * self.size.1) as f32).sqrt().min(1.0);
        self.renderer.resize(self.size, self.pace.fixed().unwrap_or_else(|| most * self.pace.scale()));
        self.renderer.quality.detail = Quality::tier(self.pace.tier).detail * self.pace.trim();
    }
    /// Keeps the picture smooth, or as sharp as somebody asked for.
    fn keep_pace(&mut self, i: &Input) {
        let new = self.pace.fix((i.resolution > 0.0).then_some(i.resolution));
        if i.rate > 0.0 { self.pace.aim(i.rate); }
        // the first frame after being hidden says nothing
        let change = if i.dt == 0.0 { self.pace.rest(45); Change::None } else { self.pace.judge(i.dt * 1e3, None) };
        if new || change != Change::None { self.fit(); }
    }
}

impl Core for Yard {
    const EXTRAS: u32 = METALFX | HDR;
    // written for what every browser with WebGPU offers; a phone with less still gets to try
    fn limits(phone: Limits) -> Limits { Limits::default().or_worse_values_from(&phone) }

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self {
        let mut app = App::new(Builder::new(quality == 0).finish());
        app.own_time = false;
        app.narrow = true; // the views were chosen for this angle
        set(&mut app, i);
        app.set_tour(tour(i));
        app.place(view(i));
        app.settle();
        let size = (270, 480);
        let mut renderer = Renderer::new(Gpu { dev: device, q: queue }, &app.yard.world, size, 1.0, format, Quality::tier(quality as usize));
        app.yard.world.bank.drop_data();
        if i.extras & METALFX != 0 { renderer.use_metalfx(); }
        // a few pictures out of sight, so that the light has settled in the first one shown
        let hidden = renderer.gpu.target("warm up", size.0, size.1, format);
        for _ in 0..12 {
            let f = app.update(1.0 / 60.0);
            renderer.frame(&app.yard.world, &f, &hidden.v);
        }
        Yard { app, renderer, pace: pace(quality.min(2) as usize), size, view: view(i), tour: tour(i) }
    }
    fn resize(&mut self, width: u32, height: u32, _: f32, quality: u32) -> (u32, u32) {
        let tier = quality.min(2) as usize;
        self.size = (width.max(16), height.max(16));
        self.app.aspect = self.size.0 as f32 / self.size.1 as f32;
        if tier != self.pace.tier {
            let chosen = self.pace.fixed();
            self.pace = pace(tier);
            self.pace.fix(chosen);
        }
        self.pace.rest(45);
        self.renderer.set_quality(Quality::tier(tier));
        self.fit();
        self.size
    }
    fn frame(&mut self, target: &TextureView, i: &Input) {
        self.keep_pace(i);
        let app = &mut self.app;
        set(app, i);
        app.obey(&i.moves);
        // a hand ends the tour, and it stays so until one of these is chosen anew
        if (view(i), tour(i)) != (self.view, self.tour) {
            if app.tour != tour(i) { app.set_tour(tour(i)); }
            if view(i) != self.view { app.go(view(i)); }
            (self.view, self.tour) = (view(i), tour(i));
        }
        if i.dt == 0.0 { app.settle(); } // hours may have gone by out of sight
        // changing home screens turns the head, and so, a little, does turning the phone
        app.aside = [(i.page - 0.5) * 0.5 + i.tilt[0] * 0.10, i.tilt[1] * 0.06].into();
        let f = app.update(i.dt);
        self.renderer.frame(&app.yard.world, &f, target);
    }
}
export_scene!(Yard);
