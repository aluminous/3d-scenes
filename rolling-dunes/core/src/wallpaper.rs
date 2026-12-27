//! The scene as a live wallpaper: the three calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::camera::Camera;
use crate::film::{Film, Moves};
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
    /// In the order of `wallpaper/scene.json`: the place, wind, dust, look, upscaling, camera, land.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// Days since some Monday. There is another land every day or week, if somebody wants that.
    pub day: u32,
    /// How somebody moves the view with their fingers: on the scene's page in the app, never on a home screen.
    pub hand: Hand,
}

/// Drags are given in parts of the longer side of the picture, to the right and down, since the last frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    /// How many are down: 0, 1 or 2.
    pub fingers: u32,
    /// What one finger does alone: we look round.
    pub look: [f32; 2],
    /// What two do, at the middle between them: we move over the land.
    pub pull: [f32; 2],
    /// How many times farther apart they are: we come closer to what they hold.
    pub spread: f32,
    /// Where the middle between them was when they came down, from 0 to 1 from the upper left.
    pub at: [f32; 2],
    /// Back to the viewpoint of the place.
    pub back: bool,
}

impl Default for Hand {
    fn default() -> Self {
        Self { fingers: 0, look: [0.; 2], pull: [0.; 2], spread: 1., at: [0.5; 2], back: false }
    }
}

/// The choice for the place that comes after the places themselves.
const ANOTHER_EACH_TIME: usize = PLACES.len();

pub struct Wallpaper {
    scene: Scene,
    /// The choice of the place that was last obeyed, and that of upscaling.
    place: usize,
    up: bool,
    /// What is followed a little behind: page, tilt, wind, dust.
    page: f32,
    tilt: [f32; 2],
    wind: f32,
    dust: f32,
    /// Somebody has moved the view with their fingers, which did this last.
    camera: Option<Camera>,
    hand: Hand,
    /// The camera moves by itself, until somebody takes over.
    film: Film,
    /// That choice, as it was last obeyed.
    moves: Moves,
    /// How often there is to be another land, and the number of the one we have or wait for.
    often: Often,
    land: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Often {
    Never,
    Daily,
    Weekly,
}

impl Often {
    fn of(settings: &[f32]) -> Self {
        match setting(settings, 6, 0.).round() as i32 {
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

/// How large a square of ground may be, and how many pixels go to a dp.
fn effort(quality: u32) -> (f32, f32) {
    match quality {
        0 => (0.7, 1.0),
        1 => (0.5, 1.5),
        _ => (0.5, 2.2),
    }
}

/// Where GSR 2 makes the picture larger, the land is drawn with so many times the pixels each way that it has without...
const SMALL: f32 = 0.8;
/// ...and comes out at most so many times larger, or as sharp as the window.
const LARGE: f32 = 2.;

fn moves(settings: &[f32]) -> Moves {
    if setting(settings, 5, 0.) > 0.5 {
        Moves::Here
    } else {
        Moves::Not
    }
}

fn upscaled(settings: &[f32]) -> bool {
    setting(settings, 4, 0.) > 0.5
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
        let up = upscaled(first.settings);
        // the size does not matter yet
        let effort = Effort { fine: effort(quality).0, samples: 4, upscale: if up { LARGE } else { 1. }, turn: 3. };
        let mut scene = Scene::new(gpu, format, effort, [16, 16], view);
        let share = |i, default| setting(first.settings, i, default).clamp(0., 1.);
        // that takes a while: until then there is the first one
        let often = Often::of(first.settings);
        let land = often.land(first.day);
        scene.make(land, false);
        Self {
            scene,
            place,
            up,
            page: 0.5,
            tilt: [0.; 2],
            wind: share(1, 0.5),
            dust: share(2, 0.25),
            camera: None,
            hand: Hand::default(),
            film: Film::default(),
            moves: Moves::Not,
            often,
            land,
        }
    }

    /// Whether what somebody has chosen asks for a picture of another size: then `resize` should come before the next frame.
    pub fn resizes(&mut self, input: &Input) -> bool {
        let up = upscaled(input.settings);
        std::mem::replace(&mut self.up, up) != up
    }

    /// `width` and `height`: of the window, in pixels. `density`: how many of them go to a dp. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let (fine, sharp) = effort(quality);
        self.scene.set_fine(fine);
        let most = self.scene.gpu.device.limits().max_texture_dimension_2d as f32;
        let [w, h] = [width, height].map(|n| n.max(1) as f32);
        let density = within(density, 0.5, 10.);
        let (small, large) = if self.up { (sharp * SMALL, sharp * SMALL * LARGE) } else { (sharp, sharp) };
        let scale = (large / density).min(most / w.max(h)).min(1.);
        let size = [w, h].map(|n| (n * scale).round().max(1.) as u32);
        self.scene.set_upscale(if self.up { scale * density / small } else { 1. });
        self.scene.resize(size);
        if let Some(c) = &mut self.camera {
            c.resize(size.map(|n| n as f32));
        }
        (size[0], size[1])
    }

    /// Moves the view as the fingers say. It stays where it is until another place is chosen.
    fn follow(&mut self, hand: Hand) {
        let last = std::mem::replace(&mut self.hand, hand);
        if hand.back {
            // whoever flies has nowhere to go back to
            self.scene.skip();
        }
        let (land, size) = (self.scene.land(), self.scene.size().map(|n| n as f32));
        // quick fingers may have come and gone since the last frame
        let two = hand.pull != [0.; 2] || hand.spread != 1.;
        let any = two || hand.look != [0.; 2];
        if (hand.fingers > 0 || any) && self.camera.is_none() {
            self.camera = Some(Camera::new(self.scene.as_it_is(), land, size));
        }
        let Some(c) = &mut self.camera else { return };
        if (hand.fingers > 1 || two) && (last.fingers < 2 || last.at != hand.at) {
            c.grab(land, hand.at);
        }
        if hand.pull != [0.; 2] {
            c.pull(land, hand.pull[0], hand.pull[1]);
        }
        if hand.spread != 1. {
            c.close_in(land, hand.spread);
        }
        if hand.look != [0.; 2] {
            c.turn(hand.look[0], hand.look[1]);
        }
        if hand.fingers == 0 && (last.fingers > 0 || any) {
            c.let_go(true);
        }
        if hand.back {
            c.go_back();
        }
    }

    /// Lets the film run, if one does.
    fn run(&mut self, dt: f32) {
        if self.film.moves == Moves::Not {
            return;
        }
        if self.hand.back {
            self.film.start(self.moves);
        } else if self.camera.as_ref().is_some_and(|c| !c.led()) {
            // somebody has taken over
            self.film.start(Moves::Not);
            return;
        }
        let (land, size) = (self.scene.land(), self.scene.size().map(|n| n as f32));
        let (place, p) = (self.scene.place(), self.scene.as_it_is());
        self.film.step(place, dt);
        let mut to = self.film.stand(p, place, size);
        to.to -= (self.page * 2. - 1.) * p.page[1];
        self.camera.get_or_insert_with(|| Camera::new(p, land, size)).lead(land, to, dt);
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let back = input.dt == 0.;
        let dt = within(input.dt, 0., 0.1);
        let place = setting(input.settings, 0, 0.).max(0.) as usize;
        let mut comes = false;
        if place != self.place || back && place == ANOTHER_EACH_TIME {
            self.place = place;
            self.scene.visit(if place < PLACES.len() { place } else { (self.scene.place() + 1) % PLACES.len() });
            comes = true;
        }
        let often = Often::of(input.settings);
        let chosen = std::mem::replace(&mut self.often, often) != often;
        if chosen || back {
            // only somebody who has just asked for a new land wants to see how it is made
            self.land = often.land(input.day);
            self.scene.make(self.land, chosen && !back);
            comes |= chosen;
        }
        comes &= self.scene.making().is_none();
        if self.scene.work(dt) || comes {
            self.camera = None;
            self.film.start(self.moves);
        }
        let moves = moves(input.settings);
        if std::mem::replace(&mut self.moves, moves) != moves || back {
            self.film.start(moves);
            if moves == Moves::Not {
                // nobody has gone anywhere by themselves
                self.camera = self.camera.take().filter(|c| !c.led());
            }
        }
        self.follow(input.hand);
        self.run(dt);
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
            stand: self.camera.as_mut().map(|c| c.step(self.scene.land(), dt)),
            // the furrow of a finger does not look like one yet
            touch: None,
            light: 1.,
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
