//! The scene as a live wallpaper: the three calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::gpu::Gpu;
use crate::math::*;
use crate::scene::{Effort, Scene};
use crate::views::VIEWS;
use crate::visit::Aside;
use wgpu::*;

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`: the place, the wind, whether there are ink lines.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// Where a finger is, from 0 to 1 from the upper left.
    pub touch: Option<[f32; 2]>,
}

/// How much farther to the right to look at each place when the screen is upright: the places were framed for a wide page.
const UPRIGHT: [f64; VIEWS.len()] = [0.10, 0.12, 0.44, 0., 0., 0.05, 0., 0., 0.22];

/// The choices for the place that come after the places themselves.
const ANOTHER_EACH_TIME: usize = VIEWS.len();
const TOUR: usize = VIEWS.len() + 1;

pub struct Wallpaper {
    scene: Scene,
    quality: u32,
    /// The choice of the place that was last obeyed.
    place: usize,
    /// Taller than wide.
    upright: bool,
    /// The page of the last frame, and seconds until the next gust may go off.
    was: f64,
    calm: f64,
    /// Page, tilt and [`UPRIGHT`] as they are followed, a little behind.
    page: f64,
    tilt: [f64; 2],
    turn: f64,
}

/// How much work goes into a picture, and how many of its pixels go to a dp.
fn effort(quality: u32) -> (Effort, f64) {
    let (panorama, blades, starlings, sharp) = match quality {
        0 => (3072, 0.3, 2048, 1.0),
        1 => (4096, 0.45, 4096, 1.5),
        _ => (6144, 0.8, 6144, 2.0),
    };
    // on the page of a phone hardly a rock is large enough for the finest
    (
        Effort {
            panorama,
            tiles: 120.,
            blades,
            samples: 4,
            fine: quality > 1,
            starlings,
            mist: quality > 0,
            lamps: quality > 0,
        },
        sharp,
    )
}

/// The light of an hour of the day: 0 noon, 1 night, nearly 2 just before noon.
fn light(hour: f64) -> f64 {
    const TABLE: [[f64; 2]; 12] = [
        [0., 1.],
        [4.5, 1.],
        [5.8, 1.22],
        [6.8, 1.42],
        [9., 1.68],
        [12., 2.],
        [12., 0.],
        [15., 0.2],
        [17.5, 0.5],
        [19., 0.72],
        [20.5, 0.9],
        [22., 1.],
    ];
    let hour = if hour.is_finite() { hour.rem_euclid(24.) } else { 12. };
    let after = TABLE.iter().position(|t| t[0] > hour).unwrap_or(TABLE.len());
    let [from, light] = TABLE[after - 1];
    TABLE.get(after).map_or(1., |to| mix(light, to[1], (hour - from) / (to[0] - from)))
}

/// A setting, or its default if there is none.
fn setting(all: &[f32], i: usize, default: f64) -> f64 {
    all.get(i).map(|v| f64::from(*v)).filter(|v| v.is_finite()).unwrap_or(default)
}

/// A number between two others, whatever comes.
fn within(v: f32, lo: f64, hi: f64) -> f64 {
    clamp(if v.is_finite() { f64::from(v) } else { (lo + hi) / 2. }, lo, hi)
}

impl Wallpaper {
    /// Makes the world and paints its first clouds.
    pub fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> Self {
        let place = setting(first.settings, 0, 0.) as usize;
        let view = if place < VIEWS.len() { place } else { 0 };
        let hour = light(first.hour.into());
        let gpu = Gpu { device, queue, timer: None };
        // the size does not matter yet
        let mut scene = Scene::new(gpu, format, effort(quality).0, [16, 16], view, Some(hour));
        while scene.prepare() < 1. {}
        scene.visit.tour = place == TOUR;
        let turn = UPRIGHT[view];
        Self { scene, quality, place, upright: true, was: 0.5, calm: 0., page: 0.5, tilt: [0.; 2], turn }
    }

    /// `width` and `height`: of the window, in pixels. `density`: how many of them go to a dp. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let (effort, sharp) = effort(quality);
        if quality != self.quality {
            self.quality = quality;
            self.scene.set_effort(effort);
        }
        let most = f64::from(self.scene.gpu.device.limits().max_texture_dimension_2d);
        let [w, h] = [width, height].map(|n| f64::from(n.max(1)));
        let scale = (sharp / within(density, 0.5, 10.)).min(most / w.max(h)).min(1.);
        let size = [w, h].map(|n| round(n * scale).max(1.) as u32);
        self.upright = h > w;
        self.scene.resize(size);
        (size[0], size[1])
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let dt = within(input.dt, 0., 0.1);
        let scene = &mut self.scene;
        scene.pick_hour(light(input.hour.into()));
        scene.air.wind = clamp(setting(input.settings, 1, 0.5), 0., 1.);
        scene.layer = u32::from(setting(input.settings, 2, 0.) >= 0.5);
        scene.pointer = input.touch.filter(|t| t.iter().all(|v| v.is_finite())).map(|t| t.map(f64::from));

        let place = setting(input.settings, 0, 0.) as usize;
        let back = dt == 0.;
        if place != self.place || back && place == ANOTHER_EACH_TIME {
            self.place = place;
            scene.visit.tour = place == TOUR;
            let view = match place {
                ANOTHER_EACH_TIME => (scene.visit.view + 1) % VIEWS.len(),
                p if p < VIEWS.len() => p,
                _ => scene.visit.view,
            };
            if back {
                scene.jump(view);
            } else {
                scene.go(view);
            }
        }
        if back {
            scene.arrive();
        }
        self.blow(input, dt);
        self.follow(input, dt);
        self.scene.step(dt);
        self.scene.draw(target);
    }

    /// A swipe from one home screen to the next sends a gust over the hill, the way the finger goes.
    fn blow(&mut self, input: &Input, dt: f64) {
        let page = within(input.page, 0., 1.);
        let pace = if dt == 0. { 0. } else { (page - self.was) / dt };
        self.was = page;
        self.calm -= dt;
        if pace.abs() > 0.3 && self.calm < 0. {
            self.scene.blow([-pace.signum(), 0.35], clamp(pace.abs() * 0.7, 0.4, 1.));
            // by then this one has passed
            self.calm = 4.;
        }
    }

    /// Follows the home screens and the hand: the view turns a little, and the visitor steps aside, so that what is near moves
    /// before what is far.
    fn follow(&mut self, input: &Input, dt: f64) {
        let share = |rate: f64| if dt == 0. { 1. } else { 1. - (-dt * rate).exp() };
        self.page += (within(input.page, 0., 1.) - self.page) * share(10.);
        for (is, to) in self.tilt.iter_mut().zip(input.tilt) {
            *is += (within(to, -1., 1.) - *is) * share(10.);
        }
        let turn = if self.upright { UPRIGHT[self.scene.visit.view] } else { 0. };
        self.turn += (turn - self.turn) * share(1.);
        let (page, [right, back]) = (self.page * 2. - 1., self.tilt);
        self.scene.visit.aside = Aside {
            turn: [self.turn + page * 0.17 + right * 0.04, back * -0.03],
            step: [page * 0.7 + right * 0.22, back * 0.12],
            framed: turn,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::hours_between;

    #[test]
    fn places_are_listed_in_order() {
        let json = include_str!("../../wallpaper/scene.json");
        let mut at = 0;
        for name in VIEWS.iter().map(|v| v.name).chain(["Another each time", "Round trip"]) {
            at +=
                json[at..].find(&format!("\"{name}\"")).unwrap_or_else(|| panic!("{name} is missing or out of order"));
        }
    }

    #[test]
    fn light_goes_round_the_clock() {
        assert_eq!([0., 12., 24., 36.].map(light), [1., 0., 1., 0.]);
        for quarter in 0..=96 {
            let (now, soon) = (light(f64::from(quarter) / 4.), light(f64::from(quarter + 1) / 4.));
            assert!((0. ..2.).contains(&now) && (0. ..0.1).contains(&hours_between(now, soon)), "{quarter}");
        }
    }
}
