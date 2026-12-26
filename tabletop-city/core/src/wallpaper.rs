//! The city as a live wallpaper: the three calls that `wallpaper-app/INTERFACE.md` asks for.

use tabletop_gen::city::{PlaceId, View, DEFAULT_SEED};
use tabletop_gen::world::World;
use wgpu::*;

use crate::gpu::Gpu;
use crate::light::Hour;
use crate::math::*;
use crate::rays::Traced;
use crate::scene::{Quality, Scene, Style};

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`: place, city, look, view, how strongly the lens blurs.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// Whether GSR 2 puts the pictures together. Only `new` looks at it.
    pub gsr2: bool,
}

/// The cities to choose from: the first one was tuned by hand.
const SEEDS: [f64; 5] = [DEFAULT_SEED, 3.0, 11.0, 21.0, 42.0];
/// On a round trip, the camera stays this many seconds at each view.
const STAY: f64 = 24.0;
/// After so many seconds the clouds have drifted away from the side on which the sun was when they were traced. The clock
/// goes back as soon as nobody looks.
const REWIND: f64 = 1800.0;

/// How much further ahead the camera looks in a tall window, as a share of its distance.
const AHEAD: f64 = 0.2;
/// How many metres further right it looks there. Otherwise the edges would cut the towers of some places off.
fn aside(place: PlaceId) -> f64 {
    match place {
        PlaceId::Harbour => -300.0,
        PlaceId::Hills => 90.0,
        _ => 0.0,
    }
}

/// Settings that decide which city there is.
type Choice = (PlaceId, f64);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tour {
    /// always the overview
    Afar,
    /// a different view each time the wallpaper comes into sight
    Jumps,
    /// from view to view
    Flies,
}

pub struct Wallpaper {
    scene: Scene,
    quality: Quality,
    choice: Choice,
    tour: Tour,
    /// number of the view, and for how long it has been shown
    view: usize,
    stayed: f64,
    /// page and tilt as they are followed, a little behind
    page: f64,
    tilt: [f64; 2],
    /// 0 for a window that is as wide as high, 1 for one that is twice as high or more
    tall: f64,
}

/// With GSR 2, a picture has so many times as many pixels along an edge, and this share of them is drawn. It looks about as
/// sharp then, and is less work.
const FINER: f64 = 1.2;
const DRAWN: f64 = 0.5;

/// How much work goes into a picture, and how many of its pixels go to a dp. A device that can trace rays does so at every
/// quality: the app asks for one only if that is switched on.
fn effort(quality: u32) -> (Quality, f64) {
    let small = Quality { traced: Traced::ALL, ..Quality::SMALL };
    match quality {
        0 => (Quality { samples: 1, ..small }, 1.0),
        1 => (small, 1.5),
        _ => (Quality { maps: 512, sky: [4096, 1024], ..small }, 2.0),
    }
}
/// A setting, or its default if there is none.
fn setting(all: &[f32], i: usize, default: f64) -> f64 {
    all.get(i).map(|v| f64::from(*v)).filter(|v| v.is_finite()).unwrap_or(default)
}
/// A number between two others, whatever comes.
fn within(v: f32, low: f64, high: f64) -> f64 {
    clamp(if v.is_finite() { f64::from(v) } else { (low + high) / 2.0 }, low, high)
}
/// The light goes on by a small step every ten minutes, for most steps need clouds of their own.
fn light(hour: f32) -> Hour {
    let hour = if hour.is_finite() { hour.rem_euclid(24.0) } else { 12.0 };
    match f64::from(hour) {
        h if (5.0..20.0).contains(&h) => Hour::At((h * 6.0).round() / 6.0),
        _ => Hour::Night,
    }
}
fn choice(settings: &[f32]) -> Choice {
    let pick = |i, n: usize| (setting(settings, i, 0.0).max(0.0) as usize).min(n - 1);
    (PlaceId::ALL[pick(0, PlaceId::ALL.len())], SEEDS[pick(1, SEEDS.len())])
}
fn style(settings: &[f32]) -> Style {
    if setting(settings, 2, 0.0) >= 0.5 {
        Style::Real
    } else {
        Style::Paper
    }
}
fn tour(settings: &[f32]) -> Tour {
    match setting(settings, 3, 0.0).max(0.0) as usize {
        1 => Tour::Jumps,
        2 => Tour::Flies,
        _ => Tour::Afar,
    }
}

impl Wallpaper {
    /// Builds the city and traces its first clouds. What `quality` says about detail counts until the end.
    pub fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> Self {
        let quality = Quality { gsr2: first.gsr2, ..effort(quality).0 };
        let choice = choice(first.settings);
        let world = World::build(choice.0, choice.1, quality.much);
        let mut scene = Scene::new(Gpu { device, queue, timer: None }, format, world, quality);
        scene.begin_at(light(first.hour));
        scene.set_style(style(first.settings), true);
        while scene.load() < 1.0 {}
        let mut w = Self {
            scene,
            quality,
            choice,
            tour: tour(first.settings),
            view: 0,
            stayed: 0.0,
            page: 0.5,
            tilt: [0.0; 2],
            tall: 1.0,
        };
        w.jump();
        w
    }

    /// `width` and `height`: of the window, in pixels. `density`: how many of them go to a dp. Returns the size of the
    /// picture.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let sharp = effort(quality).1 * if self.quality.gsr2 { FINER } else { 1.0 };
        let most = f64::from(self.scene.gpu.device.limits().max_texture_dimension_2d);
        let [w, h] = [width, height].map(|n| f64::from(n.max(1)));
        let wanted = sharp / within(density, 0.5, 10.0);
        let scale = wanted.min(most / w.max(h)).min(1.0);
        self.tall = clamp(2.0 - 2.0 * w / h, 0.0, 1.0);
        let size = [w, h].map(|n| (n * scale).round().max(2.0) as u32);
        // where the window has fewer pixels than wanted, no fewer are drawn for that
        self.scene.resize_from(DRAWN * wanted / scale, size);
        self.jump();
        (size[0], size[1])
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let dt = within(input.dt, 0.0, 0.1);
        let back = dt == 0.0;
        if back && self.scene.time() > REWIND {
            self.scene.rewind();
        }
        let choice = choice(input.settings);
        if choice != self.choice {
            self.choice = choice;
            self.view = 0;
            self.scene.show(World::build(choice.0, choice.1, self.quality.much));
        }
        self.scene.set_hour(light(input.hour));
        self.scene.set_style(style(input.settings), back);
        self.scene.blur = clamp(setting(input.settings, 4, 0.4), 0.0, 1.0) * 32.0;
        self.travel(tour(input.settings), dt);
        self.follow(input, dt);
        self.scene.frame(target, dt);
    }

    /// The view that is due.
    fn due(&self) -> View {
        // people on a crossing seen from close by are for the page: here they would be hidden behind the icons
        let views = self.scene.views.iter().filter(|(k, _)| !matches!(k.as_str(), "street" | "cross"));
        let views: Vec<_> = views.map(|(_, v)| v).collect();
        let number = self.view % views.len();
        let mut view = views[number].clone();
        if number == 0 {
            // a tall picture shows much of the water before most places: look further ahead
            let [ahead, right] = [view.dist * AHEAD, aside(self.choice.0)].map(|v| v * self.tall);
            let (sin, cos) = view.az.sin_cos();
            view.target[0] += right * cos - ahead * sin;
            view.target[2] -= right * sin + ahead * cos;
        }
        view
    }
    fn jump(&mut self) {
        let view = self.due();
        self.scene.camera.settle_at(&view);
        self.stayed = 0.0;
    }
    fn travel(&mut self, tour: Tour, dt: f64) {
        let back = dt == 0.0;
        if tour != self.tour {
            self.tour = tour;
            self.stayed = STAY;
            if tour == Tour::Afar {
                self.view = 0;
                self.scene.camera.fly(&self.due(), 2.6);
            }
        }
        self.stayed += dt;
        match tour {
            Tour::Afar => {}
            Tour::Jumps if back => {
                self.view += 1;
                self.jump();
            }
            Tour::Jumps => {}
            Tour::Flies if self.stayed > STAY => {
                self.view += 1;
                self.stayed = 0.0;
                self.scene.camera.fly(&self.due(), 6.0);
            }
            Tour::Flies => {}
        }
    }
    /// Follows the home screens and the hand: the camera goes round the city a little.
    fn follow(&mut self, input: &Input, dt: f64) {
        let share = |rate: f64| if dt == 0.0 { 1.0 } else { 1.0 - (-dt * rate).exp() };
        self.page += (within(input.page, 0.0, 1.0) - self.page) * share(10.0);
        for (is, to) in self.tilt.iter_mut().zip(input.tilt) {
            *is += (within(to, -1.0, 1.0) - *is) * share(10.0);
        }
        let [right, back] = self.tilt;
        self.scene.camera.lean = [(self.page * 2.0 - 1.0) * 0.34 + right * 0.10, back * 0.06];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_listed_in_order() {
        let json = include_str!("../../wallpaper/scene.json");
        let mut at = 0;
        let names = ["River", "Harbour", "Hills", "Islands", "Canals", "Mountains", "City", "Paper", "Realistic"];
        for name in names.into_iter().chain(["From afar", "Another each time", "Round trip", "Miniature"]) {
            at +=
                json[at..].find(&format!("\"{name}\"")).unwrap_or_else(|| panic!("{name} is missing or out of order"));
        }
    }
    #[test]
    fn odd_input_is_fine() {
        assert!(choice(&[f32::NAN, 99.0]) == (PlaceId::River, SEEDS[4]));
        assert!(choice(&[-3.0]) == (PlaceId::River, SEEDS[0]));
        assert!([-1.0, 0.0, 24.0, 47.5].iter().all(|h| light(*h) == Hour::Night));
        assert!(light(12.0) == Hour::At(12.0) && light(f32::INFINITY) == Hour::At(12.0));
        assert!(light(18.92) == light(18.95) && light(18.92) != light(19.1));
    }
}
