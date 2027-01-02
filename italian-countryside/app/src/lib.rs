//! The scene as a live wallpaper: the calls that `wallpaper-app/INTERFACE.md` asks for.

mod pictures;

use controls::Moves;
use italian_countryside::gfx::Gfx;
use italian_countryside::glam::{Vec2, vec2};
use italian_countryside::{Engine, HOURS, Quality, Steer, VIEWS};
use wgpu::*;

controls::settings!(Setting: place, ride, wind, clouds);

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24. The scene knows only the day: before and after it, it stays as early or late as it can be.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`, see `Setting`.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// What a hand has done since the last frame. Where `on` is 0 nobody can: the scene only plays.
    pub moves: Moves,
}

/// The choice for the place that comes after the places themselves.
const ANOTHER_EACH_TIME: usize = VIEWS.len();

/// The most pixels to work out at each quality, and the most that are filled in from several frames, unless somebody chose
/// a share of the window's resolution.
const PIXELS: [f32; 3] = [0.50e6, 0.85e6, 1.5e6];
const PICTURE: [f32; 3] = [0.95e6, 1.4e6, 2.4e6];
/// Of each edge at least this much has to be worked out: with less, leaves and grass never come to rest.
const LEAST: f32 = 0.6;

/// What the scene goes on with when it is made again for another quality.
pub struct Moment {
    engine: italian_countryside::Moment,
    chosen: (usize, bool),
    view: usize,
    took: bool,
}

pub struct Wallpaper {
    engine: Engine,
    tier: usize,
    window: (u32, u32),
    share: (f32, bool),
    /// The settings for the place and the ride that were last obeyed.
    chosen: (usize, bool),
    /// The place that is shown, or was before the ride began or somebody walked away from it.
    view: usize,
    /// A hand has moved the visitor.
    took: bool,
    steer: Steer,
}

/// A setting, or its default if there is none.
fn setting(all: &[f32], which: Setting, default: f32) -> f32 {
    all.get(which as usize).copied().filter(|v| v.is_finite()).unwrap_or(default)
}

/// A number between two others, whatever comes.
fn within(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() { v.clamp(lo, hi) } else { (lo + hi) / 2.0 }
}

/// The place, and whether to ride.
fn choices(all: &[f32]) -> (usize, bool) {
    (setting(all, Setting::place, 0.0) as usize, setting(all, Setting::ride, 0.0) > 0.5)
}

fn quality(tier: usize) -> Quality {
    [Quality::low, Quality::medium, Quality::high][tier]()
}

/// The size of the finished picture, and the share of it to work out in each frame, along an edge.
fn sizes(window: (u32, u32), tier: usize, (share, native): (f32, bool)) -> ((u32, u32), f32) {
    let share = within(share, 0.05, 1.0);
    let room = |most: f32| (most / (window.0 as f32 * window.1 as f32)).sqrt().min(1.0);
    // what the last passes do costs the same for each pixel of the finished picture, so that has to shrink as well
    let (work, picture) =
        if native { (share, 1.0) } else { (share * room(PIXELS[tier]).min(quality(tier).scale), room(PICTURE[tier]) * share.sqrt()) };
    let picture = picture.clamp(work, (work / LEAST).max(work));
    ([window.0, window.1].map(|n| ((n as f32 * picture).round() as u32).max(16)).into(), work / picture)
}

impl Wallpaper {
    /// Grows and paints everything, which takes some seconds. `tier` is 0, 1 or 2, and stays: maps and pictures are made for it.
    pub async fn new(device: Device, queue: Queue, format: TextureFormat, tier: u32, first: &Input<'_>) -> Self {
        let tier = tier.min(2) as usize;
        let size = (270, 600);
        let on = device.clone();
        // what is given to the card at once takes memory until it is done
        let wait = async move |_: f32, _: &str| drop(on.poll(PollType::wait_indefinitely()));
        let engine = Engine::build(Gfx::new(device, queue), format, size, quality(tier), &pictures::Inside, wait).await;
        let chosen = choices(first.settings);
        // there is no chance here, but the time of day differs from one start to the next
        let any = first.hour.to_bits() as usize % VIEWS.len();
        let view = if chosen.0 < VIEWS.len() { chosen.0 } else { any };
        let mut w = Self { engine, tier, window: size, share: (1.0, false), chosen, view, took: false, steer: Steer::default() };
        w.engine.cut(view);
        if chosen.1 {
            w.engine.ride_at_once();
        }
        w
    }

    /// Ends this scene. The next one goes on from where the visitor is.
    pub fn leave(self) -> Moment {
        Moment { chosen: self.chosen, view: self.view, took: self.took, engine: self.engine.leave() }
    }

    /// Takes up what another one has left. If something else is chosen by now, the first frame sees to that.
    pub fn go_on(&mut self, from: Moment) {
        (self.chosen, self.view, self.took) = (from.chosen, from.view, from.took);
        self.engine.go_on(from.engine);
    }

    /// `width` and `height`: of the window, in pixels. Returns the size to draw at. Another quality takes another `new`.
    pub fn resize(&mut self, width: u32, height: u32) -> (u32, u32) {
        self.window = (width.max(16), height.max(16));
        self.fit()
    }

    /// Draws at this share of its own resolution from now on, or with `native` of the window's. Returns the size to draw at.
    pub fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        self.share = (share, native);
        self.fit()
    }

    fn fit(&mut self) -> (u32, u32) {
        let (picture, work) = sizes(self.window, self.tier, self.share);
        self.engine.resize(picture, work);
        self.engine.trim(if self.share.1 { 1.0 } else { controls::detail(self.share.0) });
        picture
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let dt = within(input.dt, 0.0, 0.1);
        let back = dt == 0.0;
        self.set(input, back);
        self.travel(input, back);
        self.follow(input, dt);
        let act = if input.moves.on == 0 { Default::default() } else { self.steer.read(&input.moves, dt, false, self.engine.tans()) };
        self.engine.act(&act, dt);
        // whoever has walked off or looked round stays there until a setting says otherwise
        self.took |= input.moves.on != 0 && !self.engine.gliding() && !self.engine.riding() && self.engine.view().is_none();
        // whoever pauses can still look around
        self.engine.render(target, if act.still { 0.0 } else { dt });
    }

    /// The hour and the weather. `back`: nobody saw what was before.
    fn set(&mut self, input: &Input, back: bool) {
        let s = &mut self.engine.settings;
        let hour = if input.hour.is_finite() { input.hour.rem_euclid(24.0) } else { 12.0 }.clamp(*HOURS.start(), *HOURS.end());
        let far = (hour - s.hour).abs();
        s.hour = hour;
        s.wind = setting(input.settings, Setting::wind, 0.35).clamp(0.0, 1.0);
        s.clouds = setting(input.settings, Setting::clouds, 0.0).clamp(0.0, 1.0);
        if far > if back { 0.3 } else { 1.2 } {
            self.engine.settle();
        }
    }

    /// Goes to the place that is chosen, and rides from there if somebody wants that.
    fn travel(&mut self, input: &Input, back: bool) {
        let (was, now) = (self.chosen, choices(input.settings));
        self.chosen = now;
        // without a hand it plays again from the place that was picked
        let left = self.took && input.moves.on == 0;
        let another = back && now.0 == ANOTHER_EACH_TIME && !self.took && !now.1;
        let off = was.1 && !now.1;
        if now.0 != was.0 || left || another || off {
            self.took = false;
            self.steer = Steer::default();
            if now.0 < VIEWS.len() {
                self.view = now.0;
            } else if another || now.0 != was.0 {
                self.view = (self.view + 1) % VIEWS.len();
            }
            if back { self.engine.cut(self.view) } else { self.engine.go(self.view) }
        }
        self.took &= was.1 || !now.1;
        if now.1 && !self.took && !self.engine.riding() && !self.engine.gliding() {
            if back { self.engine.ride_at_once() } else { self.engine.ride(true) }
        }
    }

    /// Changing home screens turns the head, and so, a little, does turning the phone.
    fn follow(&mut self, input: &Input, dt: f32) {
        let [right, back] = input.tilt.map(|v| within(v, -1.0, 1.0));
        let to = vec2((within(input.page, 0.0, 1.0) - 0.5) * 0.30 + right * 0.07, back * 0.045);
        let was: Vec2 = self.engine.lean;
        self.engine.lean = was + (to - was) * if dt == 0.0 { 1.0 } else { 1.0 - (-dt * 10.0).exp() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = include_str!("../../wallpaper/scene.json");
    const PHONE: (u32, u32) = (1080, 2520);

    #[test]
    fn settings_and_places_are_those_of_the_file() {
        assert_eq!(Setting::IDS, controls::setting_ids(FILE));
        let mut at = 0;
        for name in VIEWS.iter().map(|v| v.name).chain(["Another each time"]) {
            at += FILE[at..].find(&format!("\"{name}\"")).unwrap_or_else(|| panic!("{name} is missing or out of order"));
        }
    }

    #[test]
    fn a_share_of_its_own_pixels_or_of_the_window() {
        for tier in 0..3 {
            let work = |share| {
                let ((w, h), k) = sizes(PHONE, tier, share);
                (w as f32 * k) * (h as f32 * k)
            };
            assert!((work((1.0, false)) / PIXELS[tier] - 1.0).abs() < 0.01);
            assert!((work((0.5, false)) / PIXELS[tier] - 0.25).abs() < 0.01);
            assert_eq!(sizes(PHONE, tier, (1.0, true)), (PHONE, 1.0));
            for share in 1..=20 {
                for native in [false, true] {
                    let ((w, h), k) = sizes(PHONE, tier, (share as f32 / 20.0, native));
                    assert!((LEAST - 1e-4..=1.0).contains(&k) && w <= PHONE.0 && h <= PHONE.1, "{share} {native}: {w} x {h}, {k}");
                }
            }
        }
    }

    #[test]
    fn settings_that_make_no_sense_do_no_harm() {
        assert_eq!(choices(&[f32::NAN, -3.0]), (0, false));
        assert_eq!(choices(&[]), (0, false));
        let (size, k) = sizes((16, 16), 0, (f32::NAN, true));
        assert!(size.0 >= 8 && k > 0.0);
    }
}
