//! The scene as a live wallpaper: the four calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::body;
use crate::env::Weather;
use crate::render::{Gpu, Quality, Renderer, Traced};
use crate::resolution::Resolution;
use crate::scene::{Aside, ROOM_ON_FOOT, Scene};
use controls::Moves;
use wgpu::*;

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`: how to get around, how fast, which weather.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// Whether GSR 2 puts the frames together. Only `new` looks at it.
    pub gsr2: bool,
    /// Whether Apple's MetalFX does so in its place. Only `new` looks at it, too.
    pub metalfx: bool,
    /// What is found out with rays, if the device can trace them. Only `new` looks at it, too.
    pub traced: Traced,
    /// What a hand has done since the last frame. Where `on` is 0 nobody can.
    pub moves: Moves,
}

/// The settings, understood.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wish {
    on_foot: bool,
    /// 0 stands still, 1 is as fast as it gets.
    haste: f64,
    /// A place in `Weather::ALL`, or none if it is to change by itself.
    weather: Option<usize>,
}

impl Wish {
    fn read(settings: &[f32]) -> Self {
        let number = |i: usize, default: f64| {
            settings.get(i).map(|v| f64::from(*v)).filter(|v| v.is_finite()).unwrap_or(default)
        };
        Self {
            on_foot: number(0, 0.) >= 0.5,
            haste: number(1, 0.4).clamp(0., 1.),
            weather: (number(2, 0.) as usize).checked_sub(1).filter(|w| *w < Weather::ALL.len()),
        }
    }
}

pub struct Wallpaper {
    scene: Scene,
    quality: u32,
    resolution: Resolution,
    /// What was asked for in the frame before.
    wish: Wish,
    /// Page and tilt as they are followed, a little behind.
    page: f64,
    tilt: [f64; 2],
}

/// What a wallpaper leaves to the one that takes its place on another graphics device.
pub struct Moment {
    scene: Scene<()>,
    quality: u32,
    wish: Wish,
    page: f64,
    tilt: [f64; 2],
}

/// How much work goes into a picture, and how many pixels of it are drawn at most. Earlier frames fill the rest. A device that
/// can trace rays does so at every quality: the app asks for one only if that is switched on.
fn effort(quality: u32) -> (Quality, f64) {
    let traced = Traced::ALL;
    match quality {
        0 => (Quality { pixels: 1.4e6, traced, ..Quality::LOW }, 0.35e6),
        1 => (Quality { traced, ..Quality::MEDIUM }, 0.65e6),
        _ => (Quality::HIGH, 1.2e6),
    }
}

/// A number between two others, whatever comes.
fn within(v: f32, lo: f64, hi: f64) -> f64 {
    if v.is_finite() { f64::from(v).clamp(lo, hi) } else { (lo + hi) / 2. }
}

impl Wallpaper {
    /// Builds the city around the first view.
    pub fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> Self {
        Self::make(device, queue, format, quality, first, None)
    }

    /// The same, but goes on from where another one was: with the same view, weather, traffic and people.
    pub fn again(
        device: Device,
        queue: Queue,
        format: TextureFormat,
        quality: u32,
        first: &Input,
        moment: Moment,
    ) -> Self {
        Self::make(device, queue, format, quality, first, Some(moment))
    }

    pub fn leave(self) -> Moment {
        let Self { scene, quality, wish, page, tilt, .. } = self;
        Moment { scene: scene.with(()), quality, wish, page, tilt }
    }

    fn make(
        device: Device,
        queue: Queue,
        format: TextureFormat,
        quality: u32,
        first: &Input,
        moment: Option<Moment>,
    ) -> Self {
        let gpu = Gpu { device, queue, timer: None, readable: false };
        // the size does not matter yet
        let (effort, pixels) = effort(quality);
        let resolution = Resolution::new(pixels, effort.pixels);
        let (gsr2, metalfx) = (first.gsr2 || first.metalfx, first.metalfx);
        let quality_ = Quality { gsr2, metalfx, traced: first.traced, ..effort };
        let mut renderer = Renderer::new(gpu, format, quality_, [16, 16]);
        renderer.add_folk(&body::crowd());
        let mut it = if let Some(was) = moment {
            let Moment { scene, wish, page, tilt, .. } = was;
            let mut scene = scene.with(renderer);
            if was.quality != quality {
                scene.fill_anew(effort.crowd);
            }
            // if it is asked for something else by now, the first frame sees to that
            Self { scene, quality, resolution, wish, page, tilt }
        } else {
            let mut scene = Scene::new(renderer);
            scene.hour_runs = false;
            let wish = Wish::read(first.settings);
            let mut it = Self { scene, quality, resolution, wish, page: 0.5, tilt: [0.; 2] };
            it.set_pace(wish);
            it.obey(wish, true);
            it.scene.speed = it.scene.wanted_speed;
            it
        };
        while it.build() {}
        it.scene.renderer.show_all();
        it
    }

    /// `width` and `height`: of the window, in pixels. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, _density: f32, quality: u32) -> (u32, u32) {
        if quality != self.quality {
            self.quality = quality;
            let (effort, pixels) = effort(quality);
            self.scene.set_quality(effort);
            self.resolution.limit(pixels, effort.pixels);
        }
        self.resolution.set_window([width, height]);
        self.fit()
    }

    /// Draws at another resolution from now on. `share`: along an edge, of what suits the quality, or of the window's own if it is
    /// `native`. Returns the size to draw at. That is the same for every share: only what comes before the finished picture gets
    /// smaller, and earlier frames go on being used.
    pub fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        self.resolution.scale(within(share, 0.2, 1.) as f32, native);
        self.fit()
    }

    fn fit(&mut self) -> (u32, u32) {
        self.resolution.fit(&mut self.scene.renderer);
        self.scene.renderer.size_for(self.resolution.window(), self.resolution.at_most()).into()
    }

    /// What is odd about how the graphics card draws from lists, if anything. The scene is complete all the same.
    pub fn trouble(&self) -> Option<&str> {
        self.scene.renderer.trouble()
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let dt = within(input.dt, 0., 0.1);
        let back = dt == 0.;
        self.scene.hour = within(input.hour, 0., 24.) % 24.;
        let wish = Wish::read(input.settings);
        if wish != self.wish {
            self.obey(wish, back);
        }
        if input.moves.on != 0 {
            self.scene.obey(&input.moves, dt);
        }
        if back {
            self.scene.renderer.cut();
        }
        self.follow(input, dt);
        // one stretch at a time, so that no frame has much to do besides
        self.build();
        self.scene.frame(target, dt);
    }

    fn set_pace(&mut self, wish: Wish) {
        self.scene.wanted_speed = wish.haste * 20.;
        self.scene.pace = wish.haste * 2.4;
    }

    /// Does what the settings say. `at_once`: nobody is looking.
    fn obey(&mut self, wish: Wish, at_once: bool) {
        // a pace set by hand lasts until one of these changes
        if (wish.haste, wish.on_foot) != (self.wish.haste, self.wish.on_foot) {
            self.set_pace(wish);
        }
        let scene = &mut self.scene;
        // the weather could not change by and by while everything stands still
        let at_once = at_once || scene.paused();
        if wish.on_foot != scene.on_foot() {
            if wish.on_foot { scene.land(None) } else { scene.take_off() }
        }
        match wish.weather {
            Some(kind) if at_once => scene.climate.jump(kind),
            Some(kind) => scene.climate.kind = kind,
            None if self.wish.weather.is_some() => scene.climate.let_go(),
            None => {}
        }
        scene.climate.changes = wish.weather.is_none();
        self.wish = wish;
    }

    /// Builds the stretch of the city that is needed most. Returns whether there was one.
    fn build(&mut self) -> bool {
        let next = self.scene.missing().next();
        if let Some(key) = next {
            self.scene.add(key, key.build());
        }
        next.is_some()
    }

    /// Follows the home screens and the hand. From one home screen to the next the view turns and moves aside, so that what is
    /// near shifts before what is far. A tilted phone is a window that one looks through at an angle.
    fn follow(&mut self, input: &Input, dt: f64) {
        let share = if dt == 0. { 1. } else { 1. - (-dt * 9.).exp() };
        self.page += (within(input.page, 0., 1.) - self.page) * share;
        for (is, to) in self.tilt.iter_mut().zip(input.tilt) {
            *is += (within(to, -1., 1.) - *is) * share;
        }
        let ([right, back], left) = (self.tilt, 1. - 2. * self.page);
        // on foot there is less room
        let room = if self.scene.on_foot() { ROOM_ON_FOOT } else { 1. };
        self.scene.aside = Aside {
            turn: [left * 0.26 - right * 0.07, back * 0.04],
            step: [(left * 1.2 + right * 0.5) * room, back * -0.2 * room],
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::limits_for_rays;

    #[test]
    fn settings_are_listed_in_order() {
        let json = include_str!("../../wallpaper/scene.json");
        let mut at = 0;
        let names = ["Fly", "Walk", "Speed", "By itself"].into_iter().chain(Weather::ALL.iter().map(|w| w.0));
        for name in names {
            at +=
                json[at..].find(&format!("\"{name}\"")).unwrap_or_else(|| panic!("{name} is missing or out of order"));
        }
    }

    /// A graphics device that does nothing.
    fn device(required_features: Features) -> (Device, Queue) {
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::NOOP;
        d.backend_options.noop.enable = true;
        let adapter = pollster::block_on(Instance::new(d).request_adapter(&Default::default())).expect("no adapter");
        let mut required_limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
        if required_features.contains(Features::EXPERIMENTAL_RAY_QUERY) {
            required_limits = limits_for_rays(required_limits);
        }
        // Safety: nothing is drawn, so nothing can go wrong with what is still being tried out.
        let experimental_features = unsafe { ExperimentalFeatures::enabled() };
        let wanted =
            DeviceDescriptor { required_features, required_limits, experimental_features, ..Default::default() };
        pollster::block_on(adapter.request_device(&wanted)).expect("no device")
    }

    /// Whoever switches rays on or off sees the same as before.
    #[test]
    fn another_device_goes_on_where_the_last_one_was() {
        for on_foot in [0., 1.] {
            let input = Input {
                dt: 1. / 30.,
                hour: 15.,
                settings: &[on_foot, 0.4, 0.],
                page: 0.7,
                tilt: [0.; 2],
                gsr2: false,
                metalfx: false,
                traced: Traced::ALL,
                moves: Moves { on: 1, look: [0.02, 0.01], zoom: 1.01, ..Moves::default() },
            };
            let format = TextureFormat::Rgba8Unorm;
            let draw = |city: &mut Wallpaper, device: &Device, input: &Input, frames: usize| {
                let (width, height) = city.resize(400, 800, 2., 1);
                let size = Extent3d { width, height, depth_or_array_layers: 1 };
                let texture = device.create_texture(&TextureDescriptor {
                    label: None,
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                });
                let view = texture.create_view(&Default::default());
                (0..frames).for_each(|_| city.frame(&view, input));
                let Scene { z, speed, glance, climate, life, .. } = &city.scene;
                let people = life.me().map(|me| (me.z, me.side));
                let hand = (glance.yaw, glance.pitch);
                (hand, (*z, *speed), (climate.clouds, climate.kind), people, life.movers().len())
            };
            let (one, queue) = device(Features::empty());
            let mut city = Wallpaper::new(one.clone(), queue, format, 1, &input);
            let was = draw(&mut city, &one, &input, 40);
            assert!(was.0.0 < -0.1 && was.1.0 > 97. && was.3.is_some() == (on_foot == 1.), "{was:?}");
            let (two, queue) = device(Features::empty());
            // the first frame has no time passed
            let still = Input { dt: 0., moves: Moves { on: 1, ..Moves::default() }, ..input };
            let mut city = Wallpaper::again(two.clone(), queue, format, 1, &still, city.leave());
            city.scale(0.4, false);
            let now = draw(&mut city, &two, &still, 1);
            assert_eq!((now.0, now.1, now.2, now.3), (was.0, was.1, was.2, was.3));
            assert!(now.4.abs_diff(was.4) < 9, "{} and {}", now.4, was.4);
            // with fewer people it still stays there
            let (three, queue) = device(Features::empty());
            let mut city = Wallpaper::again(three.clone(), queue, format, 0, &still, city.leave());
            let then = draw(&mut city, &three, &still, 1);
            assert!((then.1.0 - was.1.0).abs() < 3., "{then:?}");
        }
    }

    /// No device here can trace rays or shows GSR 2, but all of their shaders have to compile, and to fit what is bound to them.
    #[test]
    fn rays_and_gsr2_draw_without_complaints() {
        for gsr2 in [false, true] {
            let (device, queue) = device(Features::EXPERIMENTAL_RAY_QUERY);
            // a device that does nothing builds no scenes for rays either, and wgpu notices: the only complaint that is all right
            let complain = |e: Error| assert!(e.to_string().contains("is used before it is built"), "{e}");
            device.on_uncaptured_error(std::sync::Arc::new(complain));
            let input = Input { hour: 21., gsr2, traced: Traced::ALL, ..input(1. / 30.) };
            let mut city = Wallpaper::new(device.clone(), queue, TextureFormat::Rgba16Float, 1, &input);
            let (width, height) = city.resize(400, 800, 2., 1);
            let texture = device.create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba16Float,
                usage: TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = texture.create_view(&Default::default());
            for _ in 0..10 {
                city.frame(&view, &input);
                device.poll(PollType::Poll).expect("the device is gone");
            }
        }
    }

    #[test]
    fn odd_settings_do_no_harm() {
        let usual = Wish { on_foot: false, haste: 0.4, weather: None };
        assert_eq!(Wish::read(&[]), usual);
        assert_eq!(Wish::read(&[f32::NAN; 3]), usual);
        assert_eq!(Wish::read(&[1., 7., 99.]), Wish { on_foot: true, haste: 1., weather: None });
        assert_eq!(Wish::read(&[0., 0.4, 4.]).weather, Some(3));
        assert_eq!(within(f32::NAN, 0., 24.), 12.);
    }

    /// A city on a graphics card that draws nothing.
    fn city(quality: u32) -> Wallpaper {
        let (device, queue) = device(Features::empty());
        Wallpaper::new(device, queue, TextureFormat::Rgba8Unorm, quality, &input(0.))
    }

    fn input(dt: f32) -> Input<'static> {
        let (page, tilt, moves) = (0.5, [0.; 2], Moves::default());
        let (gsr2, metalfx, traced) = (false, false, Traced::NONE);
        Input { dt, hour: 12., settings: &[0., 0.4, 1.], page, tilt, gsr2, metalfx, traced, moves }
    }

    /// The size up to the light and the fog, which is what costs.
    fn drawn(it: &Wallpaper) -> [u32; 2] {
        let pictures = it.scene.renderer.pictures();
        let size = pictures.iter().find(|p| p.0 == "color").expect("a picture of the colors").1.texture().size();
        [size.width, size.height]
    }

    #[test]
    fn a_share_changes_the_pixels_and_nothing_else() {
        let mut it = city(1);
        assert_eq!(it.resize(1080, 2400, 2.6, 1), (1038, 2308));
        let all = drawn(&it);
        assert_eq!(all, [540, 1200]);
        let paper = it.scene.renderer.gpu.canvas("paper", [1038, 2308, 1], TextureFormat::Rgba8Unorm, 1);
        let view = paper.create_view(&Default::default());
        for dt in [0., 0.03, 0.03] {
            it.frame(&view, &input(dt));
        }
        let state = |it: &Wallpaper| (it.scene.z, it.scene.speed, it.scene.hour, it.scene.missing().count());
        let before = state(&it);
        assert!(before.0.is_finite() && before.1 > 0.);
        assert_eq!(it.scale(0.5, false), (1038, 2308), "what is finished stays as large");
        assert_eq!(drawn(&it), [270, 600]);
        assert_eq!(it.resize(1080, 2400, 2.6, 1), (1038, 2308));
        assert_eq!(drawn(&it), [270, 600], "the share stays");
        assert_eq!(it.scale(1., true), (1080, 2400));
        assert_eq!(drawn(&it), [1080, 2400]);
        assert_eq!(it.scale(0.5, true), (1080, 2400));
        assert_eq!(drawn(&it), [540, 1200]);
        assert_eq!(it.scale(1., false), (1038, 2308));
        assert_eq!(drawn(&it), all);
        assert_eq!(state(&it), before);
        it.scale(0.2, false);
        it.frame(&view, &input(0.03));
        let on = it.scene.z - before.0;
        assert!(on > 0. && on < 1., "it goes on from where it was, {on} m");
    }
}
