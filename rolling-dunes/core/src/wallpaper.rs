//! The scene as a live wallpaper: the three calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::gpu::Gpu;
use crate::places::PLACES;
use crate::scene::{Effort, Now, Scene};
use wgpu::*;

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`: the place, wind, dust, look.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// Where a finger is, from 0 to 1 from the upper left.
    pub touch: Option<[f32; 2]>,
}

/// The choice for the place that comes after the places themselves.
const ANOTHER_EACH_TIME: usize = PLACES.len();

pub struct Wallpaper {
    scene: Scene,
    /// The choice of the place that was last obeyed.
    place: usize,
    /// What is followed a little behind: page, tilt, wind, dust.
    page: f32,
    tilt: [f32; 2],
    wind: f32,
    dust: f32,
}

/// How large a patch of ground may be, and how many pixels go to a dp.
fn effort(quality: u32) -> (f32, f32) {
    match quality {
        0 => (0.7, 1.0),
        1 => (0.5, 1.5),
        _ => (0.5, 2.2),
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
        let gpu = Gpu { device, queue, timer: None };
        // the size does not matter yet
        let scene = Scene::new(gpu, format, Effort { fine: effort(quality).0, samples: 4, turn: 3. }, [16, 16], view);
        let share = |i, default| setting(first.settings, i, default).clamp(0., 1.);
        Self { scene, place, page: 0.5, tilt: [0.; 2], wind: share(1, 0.5), dust: share(2, 0.25) }
    }

    /// `width` and `height`: of the window, in pixels. `density`: how many of them go to a dp. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let (fine, sharp) = effort(quality);
        self.scene.set_fine(fine);
        let most = self.scene.gpu.device.limits().max_texture_dimension_2d as f32;
        let [w, h] = [width, height].map(|n| n.max(1) as f32);
        let scale = (sharp / within(density, 0.5, 10.)).min(most / w.max(h)).min(1.);
        let size = [w, h].map(|n| (n * scale).round().max(1.) as u32);
        self.scene.resize(size);
        (size[0], size[1])
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let back = input.dt == 0.;
        let dt = within(input.dt, 0., 0.1);
        let place = setting(input.settings, 0, 0.).max(0.) as usize;
        if place != self.place || back && place == ANOTHER_EACH_TIME {
            self.place = place;
            self.scene.visit(if place < PLACES.len() { place } else { (self.scene.place() + 1) % PLACES.len() });
        }
        let share = |rate: f32| if back { 1. } else { 1. - (-dt * rate).exp() };
        let follow = |is: &mut f32, to: f32, rate: f32| *is += (to - *is) * share(rate);
        follow(&mut self.page, within(input.page, 0., 1.), 10.);
        follow(&mut self.tilt[0], within(input.tilt[0], -1., 1.), 8.);
        follow(&mut self.tilt[1], within(input.tilt[1], -1., 1.), 8.);
        // wind and dust take their time
        follow(&mut self.wind, setting(input.settings, 1, 0.5).clamp(0., 1.), 0.8);
        follow(&mut self.dust, setting(input.settings, 2, 0.25).clamp(0., 1.), 0.8);
        let now = Now {
            dt,
            hour: if input.hour.is_finite() { input.hour.rem_euclid(24.) } else { 17. },
            wind: self.wind,
            dust: self.dust,
            photo: if setting(input.settings, 3, 0.) < 0.5 { 1. } else { 0. },
            aside: self.page * 2. - 1.,
            lean: [self.tilt[0] * 2.5, -self.tilt[1] * 1.8],
            touch: input.touch.filter(|t| t.iter().all(|v| v.is_finite())),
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
