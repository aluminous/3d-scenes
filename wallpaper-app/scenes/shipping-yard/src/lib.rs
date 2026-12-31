#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::{HDR, METALFX}, Core, Input, Moment};
use overgrown_yard::app::{App, Pose};
use overgrown_yard::render::{gpu::Gpu, Quality, Renderer};
use overgrown_yard::scene::Builder;
use wgpu::*;

struct Yard { app: App, renderer: Renderer, tier: usize, share: f32, native: bool, size: (u32, u32), view: usize, tour: bool,
    /// Grown for the lowest quality, without the finest plants.
    light: bool }

/// The most pixels to work out at each quality, unless somebody chose a share of the window's resolution. The renderer fills in the rest over several frames.
const PIXELS: [f32; 3] = [0.5e6, 0.9e6, 1.6e6];

controls::settings!(Setting: view, tour, rain, wind);
fn view(i: &Input) -> usize { i.settings[Setting::view as usize] as usize }
fn tour(i: &Input) -> bool { i.settings[Setting::tour as usize] > 0.5 }
fn set(app: &mut App, i: &Input) {
    app.hour_to = i.hour;
    app.raining = i.settings[Setting::rain as usize] > 0.5;
    app.windy = i.settings[Setting::wind as usize];
}

/// The share of the window's resolution to work out, along an edge.
fn sharpness((w, h): (u32, u32), tier: usize, share: f32, native: bool) -> f32 {
    if native { share } else { share * (PIXELS[tier] / (w * h) as f32).sqrt().min(1.0) }
}

/// The size of the finished picture. It shrinks with the share as well, but by its square root: what the last passes do costs the same for each of its pixels.
fn picture((w, h): (u32, u32), share: f32, native: bool) -> (u32, u32) {
    let part = if native { 1.0 } else { share.sqrt() };
    let [w, h] = [w, h].map(|v| ((v as f32 * part).round() as u32).max(16));
    (w, h)
}

impl Yard {
    /// Draws at the resolution and detail that the app asks for. The renderer takes on a new size with the next frame and keeps what it has gathered. Returns the size of the picture.
    fn fit(&mut self) -> (u32, u32) {
        let picture = picture(self.size, self.share, self.native);
        let sharp = sharpness(self.size, self.tier, self.share, self.native) * self.size.0 as f32 / picture.0 as f32;
        self.renderer.resize_within(self.size, picture, sharp.min(1.0));
        self.renderer.quality.detail = Quality::tier(self.tier).detail * if self.native { 1.0 } else { controls::detail(self.share) };
        picture
    }
}

impl Core for Yard {
    const EXTRAS: u32 = METALFX | HDR;
    // written for what every browser with WebGPU offers; a phone with less still gets to try
    fn limits(phone: Limits) -> Limits { Limits::default().or_worse_values_from(&phone) }

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self {
        let light = quality == 0;
        let mut app = App::new(Builder::new(light).finish());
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
        Yard { app, renderer, tier: quality.min(2) as usize, share: 1.0, native: false, size, view: view(i), tour: tour(i), light }
    }
    fn takes(&self, quality: u32) -> bool { !self.light || quality == 0 }
    fn leave(self) -> Option<Moment> { Some(Box::new((self.view, self.app.leave()))) }
    async fn again(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input, moment: Moment) -> Self {
        let mut yard = Self::new(device, queue, format, quality, i).await;
        if let Ok(moment) = moment.downcast::<(usize, (usize, Pose))>() {
            let (view, stay) = *moment;
            if view == yard.view { yard.app.go_on(stay); } // else another one has been chosen meanwhile
        }
        yard
    }
    fn resize(&mut self, width: u32, height: u32, _: f32, quality: u32) -> (u32, u32) {
        self.tier = quality.min(2) as usize;
        self.size = (width.max(16), height.max(16));
        self.app.aspect = self.size.0 as f32 / self.size.1 as f32;
        self.renderer.set_quality(Quality::tier(self.tier));
        self.fit()
    }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        (self.share, self.native) = (share, native);
        self.fit()
    }
    fn frame(&mut self, target: &TextureView, i: &Input) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_those_of_the_file() { assert_eq!(Setting::IDS, controls::setting_ids(include_str!("../../../../shipping-yard/wallpaper/scene.json"))); }

    #[test]
    fn a_share_of_its_own_pixels_or_of_the_window() {
        let window = (1080, 2400);
        let pixels = |tier, share, native| (window.0 * window.1) as f32 * sharpness(window, tier, share, native).powi(2);
        for tier in 0..3 {
            assert!((pixels(tier, 1.0, false) / PIXELS[tier] - 1.0).abs() < 1e-3);
            assert!((pixels(tier, 0.5, false) / PIXELS[tier] - 0.25).abs() < 1e-3);
            assert_eq!((sharpness(window, tier, 1.0, true), sharpness(window, tier, 0.5, true)), (1.0, 0.5));
            assert_eq!(sharpness((300, 400), tier, 1.0, false), 1.0, "a small window gets all it has");
        }
    }

    /// Needs a Vulkan driver, as the app does.
    #[test]
    fn nothing_moves_with_the_resolution() {
        let gpu = Instance::default().request_adapter(&RequestAdapterOptions::default());
        let gpu = pollster::block_on(gpu).expect("a graphics driver");
        let limits = Yard::limits(gpu.limits());
        let (device, queue) = pollster::block_on(gpu.request_device(&DeviceDescriptor { required_limits: limits, ..Default::default() })).unwrap();
        let format = TextureFormat::Rgba8Unorm;
        let mut i = Input { dt: 1.0 / 30.0, ..Input::default() };
        i.settings[0] = 1.0;
        let mut yard = pollster::block_on(Yard::new(device, queue, format, 0, &i));
        let window = (800, 1000);
        assert_eq!(yard.resize(window.0, window.1, 2.0, 0), window);
        assert!(yard.takes(0) && !yard.takes(1), "its plants are too few for more");
        let own = yard.renderer.render_size();
        let target = yard.renderer.gpu.target("test", window.0, window.1, format);
        let place = |y: &mut Yard| { let f = y.app.update(0.0); (f.pos, f.yaw, f.pitch, f.fov, f.t, f.sun) };
        for (share, native) in [(0.2, false), (1.0, true), (0.4, true), (1.0, false)] {
            yard.frame(&target.v, &i);
            let before = place(&mut yard);
            let shown = yard.scale(share, native);
            assert_eq!(shown, picture(window, share, native));
            assert_eq!(shown == window, share == 1.0 || native, "the finished picture shrinks too, unless somebody chose");
            let target = yard.renderer.gpu.target("test", shown.0, shown.1, format);
            yard.frame(&target.v, &Input { dt: 0.0, ..i });
            assert_eq!(place(&mut yard), before);
            let (w, h) = yard.renderer.render_size();
            match (share, native) {
                (1.0, true) => assert_eq!((w, h), window),
                (1.0, false) => assert_eq!((w, h), own),
                _ => assert!(w * h < own.0 * own.1 / 2),
            }
            assert_eq!(yard.renderer.quality.detail < Quality::tier(0).detail, share < 1.0 && !native);
        }
        yard.scale(0.5, false);
        yard.resize(window.1, window.0, 2.0, 0);
        let (w, h) = yard.renderer.render_size();
        assert!(w * h < own.0 * own.1 / 2, "a turned phone keeps the share");
    }
}
