//! The scene as a live wallpaper: the four calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::gpu::Gpu;
use crate::math::*;
use crate::scene::{Effort, Scene};
use crate::views::VIEWS;
use crate::visit::{Aside, Steps};
use controls::detail;
pub use controls::Moves;
use wgpu::*;

controls::settings!(Setting: place, wind, lines);

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`, see `Setting`.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// Where a finger is, from 0 to 1 from the upper left.
    pub touch: Option<[f32; 2]>,
    /// What a hand does, where the scene can be controlled. None behind the icons of a home screen: there it only plays.
    pub moves: Option<&'a Moves>,
}

/// How much farther to the right to look at each place when the screen is upright: the places were framed for a wide page.
const UPRIGHT: [f64; VIEWS.len()] = [0.10, 0.12, 0.44, 0., 0., 0.05, 0., 0., 0.22];

/// The choices for the place that come after the places themselves.
const ANOTHER_EACH_TIME: usize = VIEWS.len();
const TOUR: usize = VIEWS.len() + 1;

pub struct Wallpaper {
    scene: Scene,
    quality: u32,
    /// The window in pixels, how many of them go to a dp, and what [`Wallpaper::scale`] was last told.
    window: [u32; 2],
    density: f32,
    share: (f32, bool),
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
    hand: Hand,
}

/// What the scene remembers of the hand that controls it.
#[derive(Default)]
struct Hand {
    /// It has done something since the place was picked. Until the next pick the visitor stays where they are.
    took: bool,
    /// Where it was, whether a finger was down, and for how many more seconds a mouse without a button parts the grass.
    at: Option<[f32; 2]>,
    down: bool,
    hovers: f64,
}

impl Hand {
    /// Where the hand touches the scene. Two fingers zoom, and one on the thumb stick is not meant for the grass.
    fn touches(&mut self, m: &Moves, dt: f64) -> Option<[f32; 2]> {
        let fingers = m.fingers.iter().filter(|f| f[2] > 0.);
        let down = fingers.clone().count() > 0;
        // a finger that has just been lifted has not moved like a mouse
        let moved = self.at.is_some_and(|at| at != m.at) && !down && !self.down;
        self.hovers = if down {
            0.
        } else {
            if moved {
                HOVERS
            } else {
                self.hovers - dt
            }
        };
        (self.at, self.down) = (Some(m.at), down);
        match m.held {
            0 => (self.hovers > 0.).then_some(m.at),
            // the thumb stick is on the left
            1 => fingers.map(|f| [f[0], f[1]]).max_by(|a, b| a[0].total_cmp(&b[0])),
            _ => None,
        }
    }
}

/// Seconds for which grass stays parted under a mouse that rests.
const HOVERS: f64 = 2.;
/// A finger that lets go sends a gust if it would turn the view this far in a second, and so strong a one for each time as far.
const FLICK: f64 = 1.5;
const FORCE: f64 = 0.23;

/// How many heights of the picture a drag of 1 is.
fn drag_unit([w, h]: [u32; 2]) -> f64 {
    let [w, h] = [w, h].map(|n| f64::from(n.max(1)));
    controls::drag_length(w, h) / h
}

/// How much work goes into a picture, and how many of its pixels go to a dp.
fn effort(quality: u32) -> (Effort, f64) {
    let (panorama, blades, starlings, sharp) = match quality {
        0 => (3072, 0.3, 2048, 1.0),
        1 => (4096, 0.45, 4096, 1.5),
        _ => (6144, 0.8, 6144, 2.0),
    };
    // on the page of a phone hardly a rock is large enough for the finest
    (Effort { panorama, tiles: 120., blades, samples: 4, fine: quality > 1, starlings, extras: quality > 0 }, sharp)
}

/// The size that the scene picks by itself, and the one to draw at: with `native` a share of the window, without it of the former.
/// `most`: what the device can do along an edge.
fn sizes(window: [u32; 2], density: f32, sharp: f64, (share, native): (f32, bool), most: f64) -> [[u32; 2]; 2] {
    let window = window.map(|n| f64::from(n.max(1)));
    let most = most / window[0].max(window[1]);
    let own = (sharp / within(density, 0.5, 10.)).min(1.);
    let share = within(share, 0.2, 1.) * if native { 1. } else { own.min(most) };
    [own, share].map(|scale| window.map(|n| round(n * scale.min(most)).max(1.) as u32))
}

/// Hours of the day and their light.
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

/// The light of an hour of the day: 0 noon, 1 night, nearly 2 just before noon.
pub fn light(hour: f64) -> f64 {
    let hour = if hour.is_finite() { hour.rem_euclid(24.) } else { 12. };
    let after = TABLE.iter().position(|t| t[0] > hour).unwrap_or(TABLE.len());
    let [from, light] = TABLE[after - 1];
    TABLE.get(after).map_or(1., |to| mix(light, to[1], (hour - from) / (to[0] - from)))
}

/// The other way round: an hour of the day that has this light. For the night, midnight.
pub fn hour_of(light: f64) -> f64 {
    let light = light.rem_euclid(2.);
    if light == 1. {
        return 0.;
    }
    let part = if light > 1. { &TABLE[1..6] } else { &TABLE[6..] };
    let after = part.iter().position(|t| t[1] > light).unwrap_or(part.len() - 1).max(1);
    let ([from, dark], [to, bright]) = (part[after - 1], part[after]);
    mix(from, to, (light - dark) / (bright - dark))
}

/// A setting, or its default if there is none.
fn setting(all: &[f32], which: Setting, default: f64) -> f64 {
    all.get(which as usize).map(|v| f64::from(*v)).filter(|v| v.is_finite()).unwrap_or(default)
}

/// A number between two others, whatever comes.
fn within(v: f32, lo: f64, hi: f64) -> f64 {
    clamp(if v.is_finite() { f64::from(v) } else { (lo + hi) / 2. }, lo, hi)
}

impl Wallpaper {
    /// Makes the world and paints its first clouds.
    pub fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> Self {
        let place = setting(first.settings, Setting::place, 0.) as usize;
        let view = if place < VIEWS.len() { place } else { 0 };
        let hour = light(first.hour.into());
        let gpu = Gpu { device, queue, brief: true, timer: None };
        // the size does not matter yet
        let mut scene = Scene::new(gpu, format, effort(quality).0, [16, 16], view, Some(hour));
        while scene.prepare() < 1. {}
        scene.visit.tour = place == TOUR;
        let turn = UPRIGHT[view];
        Self {
            scene,
            quality,
            window: [16, 16],
            density: 1.,
            share: (1., false),
            place,
            upright: true,
            was: 0.5,
            calm: 0.,
            page: 0.5,
            tilt: [0.; 2],
            turn,
            hand: Hand::default(),
        }
    }

    /// `width` and `height`: of the window, in pixels. `density`: how many of them go to a dp. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        (self.window, self.density, self.quality) = ([width, height], density, quality);
        self.upright = height.max(1) > width.max(1);
        self.fit()
    }

    /// Draws at this share of its own resolution from now on, or with `native` of the window's. Returns the size to draw at.
    pub fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        self.share = (share, native);
        self.fit()
    }

    /// Fewer pixels, and with them fewer blades of grass. Only another quality paints the clouds anew.
    fn fit(&mut self) -> (u32, u32) {
        let (mut effort, sharp) = effort(self.quality);
        effort.blades *= f64::from(detail(self.share.0));
        self.scene.set_effort(effort);
        let most = f64::from(self.scene.gpu.device.limits().max_texture_dimension_2d);
        let [own, size] = sizes(self.window, self.density, sharp, self.share, most);
        self.scene.scale(size, f64::from(own[1]) / f64::from(size[1]));
        (size[0], size[1])
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let dt = within(input.dt, 0., 0.1);
        let scene = &mut self.scene;
        scene.pick_hour(light(input.hour.into()));
        scene.air.wind = clamp(setting(input.settings, Setting::wind, 0.5), 0., 1.);
        scene.layer = u32::from(setting(input.settings, Setting::lines, 0.) >= 0.5);
        let touch = input.moves.map_or(input.touch, |m| self.hand.touches(m, dt));
        scene.pointer = touch.filter(|t| t.iter().all(|v| v.is_finite())).map(|t| t.map(f64::from));

        let place = setting(input.settings, Setting::place, 0.) as usize;
        let back = dt == 0.;
        // without a hand it plays again from the place that was picked
        let left = input.moves.is_none() && self.hand.took;
        if place != self.place || left || back && place == ANOTHER_EACH_TIME && !self.hand.took {
            self.place = place;
            self.hand.took = false;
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
        self.obey(input.moves);
        self.blow(input, dt);
        self.follow(input, dt);
        self.scene.step(dt);
        self.scene.draw(target);
    }

    /// Does what the hand wants, as the web page does.
    fn obey(&mut self, moves: Option<&Moves>) {
        let scene = &mut self.scene;
        scene.air.moves = moves.is_none_or(|m| m.pause == 0);
        let still = Moves::default();
        let m = moves.unwrap_or(&still);
        let [right, ahead] = m.walk.map(f64::from);
        scene.visit.steps = Steps { ahead, right, rise: m.rise.into(), run: m.run > 0 };
        if !m.busy() {
            return;
        }
        self.hand.took = true;
        scene.visit.tour = false;
        let unit = drag_unit(scene.size());
        // the view goes against the hand, and `drag` wants to know about the hand
        scene.drag([-f64::from(m.look[0]) * unit, f64::from(m.look[1]) * unit]);
        scene.visit.magnify(m.zoom.into());
        let flick = m.flick.map(|v| -f64::from(v));
        let pace = hypot(flick[0], flick[1]);
        if pace > FLICK {
            scene.blow(flick, clamp(pace * FORCE, 0.4, 1.));
        }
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
    fn a_hand_parts_the_grass_but_the_thumb_does_not() {
        let mut hand = Hand::default();
        let mouse = |at| Moves { at, ..Moves::default() };
        let (rest, thumb, finger) = ([0.5; 2], [0.2, 0.8, 1.], [0.7, 0.6, 1.]);
        assert_eq!(hand.touches(&mouse(rest), 0.), None);

        assert_eq!(hand.touches(&mouse([0.4, 0.8]), 0.1), Some([0.4, 0.8]));
        assert_eq!(hand.touches(&mouse([0.4, 0.8]), 1.), Some([0.4, 0.8]));
        assert_eq!(hand.touches(&mouse([0.4, 0.8]), 1.5), None);
        let walks = Moves { fingers: [thumb, [0.; 3]], at: [0.2, 0.8], ..Moves::default() };
        assert_eq!(hand.touches(&walks, 0.1), None);
        let both = Moves { held: 1, fingers: [thumb, finger], ..walks };
        assert_eq!(hand.touches(&both, 0.1), Some([0.7, 0.6]));
        assert_eq!(hand.touches(&Moves { held: 2, ..both }, 0.1), None);
        assert_eq!(hand.touches(&mouse([0.7, 0.61]), 0.1), None, "lifted");
    }

    #[test]
    fn a_drag_goes_by_the_shorter_side() {
        assert_eq!(drag_unit([1600, 1000]), 1.);
        assert_eq!(drag_unit([1000, 2000]), 0.6);
    }

    #[test]
    fn settings_are_those_of_the_file() {
        let json = include_str!("../../wallpaper/scene.json");
        assert_eq!(Setting::IDS, controls::setting_ids(json));
        let mut at = 0;
        for name in VIEWS.iter().map(|v| v.name).chain(["Another each time", "Round trip"]) {
            at +=
                json[at..].find(&format!("\"{name}\"")).unwrap_or_else(|| panic!("{name} is missing or out of order"));
        }
    }

    #[test]
    fn a_share_is_of_its_own_size_or_of_the_window() {
        let size = |quality, share, native| sizes([1080, 2400], 2.6, effort(quality).1, (share, native), 8192.);
        for (quality, own) in [(0, [415, 923]), (1, [623, 1385]), (2, [831, 1846])] {
            assert_eq!(size(quality, 1., false), [own, own]);
            assert_eq!(size(quality, 1., true), [own, [1080, 2400]]);
            assert_eq!(size(quality, 0.5, true), [own, [540, 1200]]);
        }
        assert_eq!(size(0, 0.4, false)[1], [166, 369]);
        assert_eq!(sizes([20000, 60], 1., 1., (1., true), 8192.)[1], [8192, 25]);
        assert_eq!(sizes([20000, 60], 1., 1., (0.5, false), 8192.), [[8192, 25], [4096, 12]]);
    }

    #[test]
    fn every_light_has_an_hour() {
        for i in 0..200 {
            let wanted = f64::from(i) / 100.;
            assert!((light(hour_of(wanted)) - wanted).abs() < 1e-9, "{wanted}: {}", hour_of(wanted));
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
