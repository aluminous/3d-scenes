//! The scene as a live wallpaper: the three calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::body;
use crate::env::Weather;
use crate::render::{Gpu, Quality, Renderer, Traced};
use crate::scene::{Aside, Scene};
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
    /// Pixels of the window.
    window: [u32; 2],
    pace: Pace,
    /// What was asked for in the frame before.
    wish: Wish,
    /// Page and tilt as they are followed, a little behind.
    page: f64,
    tilt: [f64; 2],
}

/// How much work goes into a picture, and how many pixels of it are drawn at most. Earlier frames fill the rest. A device that
/// can trace rays does so at every quality: the app asks for one only if that is switched on.
fn effort(quality: u32) -> (Quality, f64) {
    let low = Quality { traced: Traced::ALL, ..Quality::LOW };
    match quality {
        0 => (Quality { pixels: 1.4e6, ..low }, 0.35e6),
        1 => (Quality { shadow: 1536, clouds: 9, lamps: 140, crowd: 0.8, ..low }, 0.65e6),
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
        let effort = Quality { gsr2: first.gsr2, traced: first.traced, ..effort(quality).0 };
        let mut renderer = Renderer::new(gpu, format, effort, [16, 16]);
        renderer.add_folk(&body::crowd());
        let mut scene = Scene::new(renderer);
        scene.hour_runs = false;
        let wish = Wish::read(first.settings);
        let mut it = Self { scene, quality, window: [16, 16], pace: Pace::default(), wish, page: 0.5, tilt: [0.; 2] };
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
            self.scene.set_quality(effort(quality).0);
            self.pace = Pace::default();
        }
        self.window = [width, height];
        self.fit();
        self.scene.renderer.size_for(self.window, self.share()).into()
    }

    /// How many pixels are drawn for each one of the window, along an edge, if there is time.
    fn share(&self) -> f64 {
        let [w, h] = self.window.map(f64::from);
        (effort(self.quality).1 / (w * h).max(1.)).sqrt().min(1.)
    }

    fn fit(&mut self) {
        self.scene.renderer.resize(self.window, self.share() * self.pace.share());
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
        if back {
            self.scene.renderer.cut();
        }
        if self.pace.feel(dt) {
            self.fit();
        }
        self.follow(input, dt);
        // one stretch at a time, so that no frame has much to do besides
        self.build();
        self.scene.frame(target, dt);
    }

    /// Does what the settings say. `at_once`: nobody is looking.
    fn obey(&mut self, wish: Wish, at_once: bool) {
        let scene = &mut self.scene;
        scene.wanted_speed = wish.haste * 20.;
        scene.pace = wish.haste * 2.4;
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
        let room = if self.scene.on_foot() { 0.3 } else { 1. };
        self.scene.aside = Aside {
            turn: [left * 0.26 - right * 0.07, back * 0.04],
            step: [(left * 1.2 + right * 0.5) * room, back * -0.2 * room],
        };
    }
}

/// Seconds between two frames that are too many, and few enough to try more. The app asks for 30 frames a second or for 60, and
/// for 20 when it has to save power.
const SLOW: f64 = 0.038;
const FINE: f64 = 0.035;
/// Fewer pixels, along an edge, with each step down, and how many steps there are.
const STEP: f64 = 0.85;
const STEPS: i32 = 3;

/// Finds out how many pixels the phone can draw in time. A slow or hot one gets fewer, and more again once it has time to spare.
#[derive(Clone, Debug)]
struct Pace {
    steps_down: i32,
    /// Seconds between two frames as of late.
    usual: f64,
    /// Seconds for which this has been watched.
    watched: f64,
    /// Seconds since the last step, and how long to wait before one up.
    since: f64,
    patience: f64,
    /// Whether the last step was one up.
    tried: bool,
}

impl Default for Pace {
    fn default() -> Self {
        Self { steps_down: 0, usual: FINE, watched: 0., since: 0., patience: 15., tried: false }
    }
}

impl Pace {
    fn share(&self) -> f64 {
        STEP.powi(self.steps_down)
    }

    /// Takes in the seconds since the last frame, 0 if nobody was looking. Returns whether the share is another one from now on.
    fn feel(&mut self, dt: f64) -> bool {
        if dt == 0. {
            (self.usual, self.watched) = (FINE, 0.);
            return false;
        }
        self.usual += (dt - self.usual) * 0.06;
        self.watched += dt;
        self.since += dt;
        if self.watched < 2. {
            return false;
        }
        if self.usual > SLOW && self.steps_down < STEPS {
            self.steps_down += 1;
            // it has just been tried in vain
            if self.tried {
                self.patience = (self.patience * 2.).min(900.);
            }
            self.tried = false;
        } else if self.usual < FINE && self.steps_down > 0 && self.since > self.patience {
            self.steps_down -= 1;
            self.tried = true;
        } else {
            return false;
        }
        (self.usual, self.watched, self.since) = (FINE, 0., 0.);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows the wallpaper for some seconds on a phone that needs so many for a frame with all pixels. Returns how often the
    /// number of pixels has changed.
    fn show(pace: &mut Pace, seconds: f64, whole: f64) -> usize {
        let (mut t, mut changes) = (0., 0);
        while t < seconds {
            // a quarter of the work does not depend on how many pixels there are
            let dt = (whole * (0.25 + 0.75 * pace.share().powi(2))).max(1. / 30.);
            changes += usize::from(pace.feel(dt));
            t += dt;
        }
        changes
    }

    #[test]
    fn a_slow_phone_gets_fewer_pixels() {
        let mut pace = Pace::default();
        assert_eq!(show(&mut pace, 600., 0.030), 0, "one that is fast enough keeps them all");
        assert_eq!((show(&mut pace, 8., 0.050), pace.steps_down), (2, 2));
        let tries = show(&mut pace, 1800., 0.050);
        assert!(tries <= 16 && pace.steps_down <= 2, "{tries} changes in half an hour");
        assert_eq!(
            (show(&mut pace, 1800., 0.020), pace.steps_down),
            (2, 0),
            "one that has cooled down gets them all again"
        );
        assert_eq!((show(&mut pace, 60., 0.5), pace.steps_down), (3, STEPS));
    }

    #[test]
    fn what_happens_out_of_sight_does_not_count() {
        let mut pace = Pace::default();
        for _ in 0..100 {
            assert!(!pace.feel(0.));
            show(&mut pace, 1.5, 0.2);
        }
        assert_eq!(pace.steps_down, 0);
    }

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
