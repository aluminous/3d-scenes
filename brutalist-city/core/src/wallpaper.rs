//! The scene as a live wallpaper: the three calls that `wallpaper-app/INTERFACE.md` asks for.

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
    /// What is found out with rays, if the device can trace them. Only `new` looks at it, too.
    pub traced: Traced,
    /// The frames that are asked for in a second.
    pub rate: f32,
    /// The share of the window's pixels to draw along an edge, or 0 for as many as there is time for.
    pub resolution: f32,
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
        let gpu = Gpu { device, queue, timer: None, readable: false };
        // the size does not matter yet
        let (effort, pixels) = effort(quality);
        let mut resolution = Resolution::new(pixels, effort.pixels);
        resolution.choose(first.resolution);
        let mut renderer =
            Renderer::new(gpu, format, Quality { gsr2: first.gsr2, traced: first.traced, ..effort }, [16, 16]);
        renderer.add_folk(&body::crowd());
        let mut scene = Scene::new(renderer);
        scene.hour_runs = false;
        let wish = Wish::read(first.settings);
        let mut it = Self { scene, quality, resolution, wish, page: 0.5, tilt: [0.; 2] };
        it.set_pace(wish);
        it.obey(wish, true);
        it.scene.speed = it.scene.wanted_speed;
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
            self.resolution.begin(0.);
        }
        self.resolution.set_window([width, height]);
        self.fit();
        self.scene.renderer.size_for([width, height], self.resolution.at_most()).into()
    }

    fn fit(&mut self) {
        self.resolution.fit(&mut self.scene.renderer);
    }

    /// What is odd about how the graphics card draws from lists, if anything. The scene is complete all the same.
    pub fn trouble(&self) -> Option<&str> {
        self.scene.renderer.trouble()
    }

    /// Where the graphics card has put the people that rays meet, in words, for whoever looks for a fault there.
    pub fn people_for_rays(&self) -> Option<&str> {
        self.scene.renderer.people_for_rays()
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
        self.resolution.aim(input.rate);
        let chosen = self.resolution.choose(input.resolution);
        if back {
            self.scene.renderer.cut();
            self.resolution.rest();
        }
        if chosen || !back && self.resolution.feel(dt as f32 * 1000.) {
            self.fit();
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

    #[test]
    fn odd_settings_do_no_harm() {
        let usual = Wish { on_foot: false, haste: 0.4, weather: None };
        assert_eq!(Wish::read(&[]), usual);
        assert_eq!(Wish::read(&[f32::NAN; 3]), usual);
        assert_eq!(Wish::read(&[1., 7., 99.]), Wish { on_foot: true, haste: 1., weather: None });
        assert_eq!(Wish::read(&[0., 0.4, 4.]).weather, Some(3));
        assert_eq!(within(f32::NAN, 0., 24.), 12.);
    }
}
