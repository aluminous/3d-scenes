#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use overgrown_yard::app::App;
use overgrown_yard::render::{gpu::Gpu, Quality, Renderer};
use overgrown_yard::scene::Builder;
use wgpu::*;

struct Yard { app: App, renderer: Renderer, view: usize }

/// How many pixels to work out at each quality. The renderer fills in the rest over several frames.
const PIXELS: [f32; 3] = [0.5e6, 0.9e6, 1.6e6];

// the order of wallpaper/scene.json
fn view(i: &Input) -> usize { i.settings[0] as usize }
fn set(app: &mut App, i: &Input) {
    app.hour_to = i.hour;
    if app.tour != (i.settings[1] > 0.5) { app.set_tour(i.settings[1] > 0.5); }
    app.raining = i.settings[2] > 0.5;
    app.windy = i.settings[3];
}

impl Core for Yard {
    // written for what every browser with WebGPU offers; a phone with less still gets to try
    fn limits(phone: Limits) -> Limits { Limits::default().or_worse_values_from(&phone) }

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self {
        let mut app = App::new(Builder::new(quality == 0).finish());
        app.own_time = false;
        set(&mut app, i);
        app.place(view(i));
        app.settle();
        let size = (270, 480);
        let mut renderer = Renderer::new(Gpu { dev: device, q: queue }, &app.yard.world, size, 1.0, format, Quality::tier(quality as usize));
        app.yard.world.bank.drop_data();
        // a few pictures out of sight, so that the light has settled in the first one shown
        let hidden = renderer.gpu.target("warm up", size.0, size.1, format);
        for _ in 0..12 {
            let f = app.update(1.0 / 60.0);
            renderer.frame(&app.yard.world, &f, &hidden.v);
        }
        Yard { app, renderer, view: view(i) }
    }
    fn resize(&mut self, width: u32, height: u32, _: f32, quality: u32) -> (u32, u32) {
        let tier = quality.min(2) as usize;
        let size = (width.max(16), height.max(16));
        self.renderer.set_quality(Quality::tier(tier));
        self.renderer.resize(size, (PIXELS[tier] / (size.0 * size.1) as f32).sqrt().min(1.0));
        size
    }
    fn frame(&mut self, target: &TextureView, i: &Input) {
        let app = &mut self.app;
        set(app, i);
        if view(i) != self.view { self.view = view(i); app.go(self.view); }
        if i.dt == 0.0 { app.settle(); } // hours may have gone by out of sight
        let mut f = app.update(i.dt);
        // changing home screens turns the head, and so, a little, does turning the phone
        f.yaw += (i.page - 0.5) * 0.5 + i.tilt[0] * 0.10;
        f.pitch += i.tilt[1] * 0.06;
        self.renderer.frame(&app.yard.world, &f, target);
    }
}
export_scene!(Yard);
