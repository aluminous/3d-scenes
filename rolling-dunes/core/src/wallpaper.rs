//! The scene as a live wallpaper: the calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::day::Round;
use crate::film::Ride;
use crate::gpu::Gpu;
use crate::guide::Guide;
use crate::lens::closer;
use crate::make::{Origin, Sand};
use crate::places::PLACES;
use crate::plume::Chance;
use crate::resolution::Resolution;
use crate::scene::{Effort, Now, Scene, PAUSE};
use controls::Moves;
use std::time::Instant;
use wgpu::*;

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`: the place, wind, dust, look, camera, land, sand,
    /// whether the hour is left to chance, the focal length, the contrast and the relief.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// Days since some Monday. There is another land every day or week, if somebody wants that.
    pub day: u32,
    /// Another number each time somebody comes back.
    pub luck: u32,
    /// Whether GSR 2 makes a larger picture out of small ones. Only `new` looks at it.
    pub gsr2: bool,
    /// Whether Apple's MetalFX does so in its place. Only `new` looks at it, too.
    pub metalfx: bool,
    /// What a hand has done since the last frame. Where `on` is 0 nobody can: the scene only plays.
    pub moves: Moves,
}

/// The choice for the place that comes after the places themselves.
const ANOTHER_EACH_TIME: usize = PLACES.len();

pub struct Wallpaper {
    scene: Scene,
    resolution: Resolution,
    /// The choice of the place that was last obeyed.
    place: usize,
    /// The hour, if that is left to chance.
    lucky: Option<f32>,
    /// Knows which one is next, if there is to be another one each time.
    round: Round,
    /// What is followed a little behind: page, tilt, wind, dust, focal length, contrast, relief.
    page: f32,
    tilt: [f32; 2],
    wind: f32,
    dust: f32,
    closer: f32,
    contrast: f32,
    relief: f32,
    guide: Guide,
    /// The choice how the camera moves by itself, as it was last obeyed.
    ride: Ride,
    /// The choices that make a land, as they were last obeyed: how often there is to be another one, and how much sand.
    asked: [f32; 2],
    /// When the last picture was drawn. In the scene time may pass more slowly than by a clock.
    drawn: Instant,
}

#[derive(Clone, Copy, PartialEq)]
enum Often {
    Never,
    Daily,
    Weekly,
}

impl Often {
    fn of(settings: &[f32]) -> Self {
        match setting(settings, 5, 0.).round() as i32 {
            1 => Self::Daily,
            2 => Self::Weekly,
            _ => Self::Never,
        }
    }

    /// The number of the land for a day. 0: the one from the beginning.
    fn land(self, day: u32) -> u32 {
        match self {
            Self::Never => 0,
            Self::Daily => day % 1_000_000 + 1,
            Self::Weekly => day / 7 % 100_000 + 1_000_001,
        }
    }
}

/// The land that these settings ask for on a day.
fn origin(settings: &[f32], day: u32) -> Origin {
    let sand = setting(settings, 6, 0.).round().clamp(0., 2.) as usize;
    Origin { seed: Often::of(settings).land(day), sand: Sand::ALL[sand] }
}

/// How large a square of ground may be, and how many pixels of the land go to a dp at most.
fn effort(quality: u32) -> (f32, f32) {
    match quality {
        0 => (0.7, 1.0),
        1 => (0.5, 1.5),
        _ => (0.5, 2.2),
    }
}

/// `closer`, `contrast` and `relief` of `Now`.
fn lens(settings: &[f32]) -> [f32; 3] {
    let share = |k: usize, default: f32, from: f32, to: f32| setting(settings, k, default).clamp(from, to) / 100.;
    [closer(setting(settings, 8, 1.)), share(9, 0., -100., 100.), share(10, 100., 0., 200.)]
}

fn ride(settings: &[f32]) -> Ride {
    if setting(settings, 4, 0.) > 0.5 {
        Ride::Here
    } else {
        Ride::Not
    }
}

/// A number between two others, whatever comes.
fn within(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        (lo + hi) / 2.
    }
}

/// A setting, or its default if there is none.
fn setting(all: &[f32], i: usize, default: f32) -> f32 {
    all.get(i).copied().filter(|v| v.is_finite()).unwrap_or(default)
}

impl Wallpaper {
    pub fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> Self {
        let place = setting(first.settings, 0, 0.) as usize;
        let view = if place < PLACES.len() { place } else { 0 };
        let gpu = Gpu { device, queue, brief: true, timer: None };
        // the size does not matter yet
        let effort = Effort { fine: effort(quality).0, samples: 4, upscale: 1., metalfx: first.metalfx, turn: 3. };
        let mut scene = Scene::new(gpu, format, effort, [16, 16], view);
        let share = |i, default| setting(first.settings, i, default).clamp(0., 1.);
        // that takes a while: until then there is the first one
        let land = origin(first.settings, first.day);
        scene.make(land, false);
        Self {
            scene,
            resolution: Resolution::new(1., first.gsr2 || first.metalfx),
            place,
            lucky: None,
            round: Round::new(first.day),
            page: 0.5,
            tilt: [0.; 2],
            wind: share(1, 0.5),
            dust: share(2, 0.25),
            closer: lens(first.settings)[0],
            contrast: lens(first.settings)[1],
            relief: lens(first.settings)[2],
            guide: Guide::new(false),
            ride: Ride::Not,
            asked: [5, 6].map(|k| setting(first.settings, k, 0.)),
            drawn: Instant::now(),
        }
    }

    /// `width` and `height`: of the window, in pixels. `density`: how many of them go to a dp. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let (fine, sharp) = effort(quality);
        self.scene.set_fine(fine);
        // a window that is too large for the graphics card gets a smaller picture
        let most = self.scene.gpu.device.limits().max_texture_dimension_2d as f32;
        let small = (most / width.max(height).max(1) as f32).min(1.);
        let window = [width, height].map(|n| (n as f32 * small) as u32);
        self.resolution.limit(window, sharp / within(density, 0.5, 10.) / small);
        self.fit()
    }

    /// Draws the land at this share of the pixels it has by itself, or, if it is `native`, of those of the window. Nothing else
    /// changes. Returns the size to draw at: with a share of its own the picture stays as large, and is only less sharp.
    pub fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        self.resolution.scale(share, native);
        self.fit()
    }

    /// The size that the land is drawn at just now.
    pub fn drawn(&self) -> [u32; 2] {
        self.scene.drawn()
    }

    fn fit(&mut self) -> (u32, u32) {
        self.resolution.fit(&mut self.scene);
        self.guide.resize(self.scene.size());
        self.resolution.largest().into()
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let back = input.dt == 0.;
        let dt = within(input.dt, 0., 0.1);
        self.scene.passed(std::mem::replace(&mut self.drawn, Instant::now()).elapsed().as_secs_f32());
        let place = setting(input.settings, 0, 0.).max(0.) as usize;
        let hour = if setting(input.settings, 7, 0.) < 0.5 {
            self.lucky = None;
            if input.hour.is_finite() {
                input.hour.rem_euclid(24.)
            } else {
                17.
            }
        } else {
            // as with the place, there is another one whenever somebody comes back
            let kept = self.lucky.filter(|_| !back);
            let chosen = Some(place).filter(|p| *p < PLACES.len());
            *self.lucky.insert(kept.unwrap_or_else(|| crate::day::lucky(chosen, Chance(input.luck).next())))
        };
        let mut comes = false;
        if place != self.place || back && place == ANOTHER_EACH_TIME {
            self.place = place;
            let next = if place < PLACES.len() { place } else { self.round.next(self.scene.place(), hour) };
            // who chooses the place they are at gets back to where it is seen from
            comes = self.scene.visit(next) || self.scene.making().is_none();
        }
        let asked = [5, 6].map(|k| setting(input.settings, k, 0.));
        let chosen = std::mem::replace(&mut self.asked, asked) != asked;
        if chosen || back {
            // only somebody who has just asked for a new land wants to see how it is made
            comes |= self.scene.make(origin(input.settings, input.day), chosen && !back);
        }
        comes |= self.scene.work(dt);
        let ride = ride(input.settings);
        if std::mem::replace(&mut self.ride, ride) != ride {
            self.guide.choose(&self.scene, ride, hour);
        }
        // who comes to see it gets the view with the best light, unless they have gone elsewhere by themselves
        if comes || back && !self.guide.taken() {
            self.guide.arrive(&mut self.scene, ride, hour);
        }
        // while everything stands still one can look and walk around
        let time = if input.moves.pause > 0 && !back { PAUSE } else { dt };
        let share = |rate: f32| if back { 1. } else { 1. - (-dt * rate).exp() };
        let follow = |is: &mut f32, to: f32, rate: f32| *is += (to - *is) * share(rate);
        let [closer, contrast, relief] = lens(input.settings);
        follow(&mut self.closer, closer, 6.);
        follow(&mut self.contrast, contrast, 6.);
        follow(&mut self.relief, relief, 6.);
        self.guide.zoom(self.closer);
        self.guide.obey(&mut self.scene, &input.moves, dt, true);
        self.guide.run(&self.scene, hour, self.page * 2. - 1., time);
        follow(&mut self.page, within(input.page, 0., 1.), 10.);
        follow(&mut self.tilt[0], within(input.tilt[0], -1., 1.), 8.);
        follow(&mut self.tilt[1], within(input.tilt[1], -1., 1.), 8.);
        // wind and dust take their time
        follow(&mut self.wind, setting(input.settings, 1, 0.5).clamp(0., 1.), 0.8);
        follow(&mut self.dust, setting(input.settings, 2, 0.25).clamp(0., 1.), 0.8);
        let (stand, light) = self.guide.step(&self.scene, dt);
        let now = Now {
            dt: time,
            hour,
            wind: self.wind,
            dust: self.dust,
            photo: if setting(input.settings, 3, 0.) < 0.5 { 1. } else { 0. },
            closer: self.closer,
            contrast: self.contrast,
            relief: self.relief,
            aside: self.page * 2. - 1.,
            lean: [self.tilt[0] * 2.5, -self.tilt[1] * 1.8],
            stand,
            // the furrow of a finger does not look like one yet
            touch: None,
            light,
        };
        self.scene.frame(target, &now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_listed_in_order() {
        let json = include_str!("../../wallpaper/scene.json");
        let mut at = 0;
        for name in PLACES.iter().map(|v| v.name).chain(["Another each time"]) {
            at +=
                json[at..].find(&format!("\"{name}\"")).unwrap_or_else(|| panic!("{name} is missing or out of order"));
        }
    }
}
