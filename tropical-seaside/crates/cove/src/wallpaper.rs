//! The scene as a live wallpaper: the calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::visitor::{self, VIEWS, View};
use crate::{Camera, Engine, Quality};
use controls::Moves;
use glam::{Vec2, vec2, vec3};
use wgpu::*;

controls::settings!(Setting: view, tour, burns, wind, swell, clouds);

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
    /// Where a finger is on a home screen, from 0 to 1 from the upper left.
    pub touch: Option<[f32; 2]>,
    /// What a hand has done since the last frame. Where `on` is 0 nobody can: the scene only plays.
    pub moves: Moves,
}

/// The choice for the view that comes after the views themselves.
const ANOTHER_EACH_TIME: usize = VIEWS.len();

/// On an upright screen a rock at one's feet would fill the lower third of this one.
const WATERS_EDGE: usize = 2;
const UPRIGHT: View = View { pos: vec3(5.6, 2.0, 4.6), at: vec3(11.5, 0.2, -6.5), ..VIEWS[WATERS_EDGE] };

/// Seconds that the tour stays at a view, and that it takes to the next.
const STAY: f32 = 40.0;
const WAY: f32 = 9.0;

/// The most pixels to work out at each quality, and the most that are filled in from several frames, unless somebody chose
/// a share of the window's resolution.
const PIXELS: [f32; 3] = [0.50e6, 0.85e6, 1.5e6];
const PICTURE: [f32; 3] = [1.2e6, 1.7e6, 2.8e6];
/// Of each edge at least this much has to be worked out: with less, leaves never come to rest.
const LEAST: f32 = 0.5;

/// What a cove goes on with when it is made again for another quality.
pub struct Moment {
    place: [f32; 6],
    lit: Option<bool>,
    chosen: [usize; 3],
    view: usize,
    took: bool,
}

pub struct Wallpaper {
    engine: Engine,
    tier: usize,
    window: (u32, u32),
    share: (f32, bool),
    /// The settings for view, tour and fire that were last obeyed.
    chosen: [usize; 3],
    /// The view that is shown, or was before somebody walked away from it.
    view: usize,
    /// A hand has moved the visitor.
    took: bool,
    /// Seconds at this view.
    stayed: f32,
    /// How the head turns with the home screens and the phone, a little behind.
    aside: Vec2,
    /// How fast the view still turns after a finger has let go.
    spin: Vec2,
}

/// A setting, or its default if there is none.
fn setting(all: &[f32], which: Setting, default: f32) -> f32 {
    all.get(which as usize).copied().filter(|v| v.is_finite()).unwrap_or(default)
}

/// A number between two others, whatever comes.
fn within(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() { v.clamp(lo, hi) } else { (lo + hi) / 2.0 }
}

/// The settings that are choices: the view, whether there is a tour, and the fire.
fn choices(all: &[f32]) -> [usize; 3] {
    [Setting::view, Setting::tour, Setting::burns].map(|which| setting(all, which, 0.0) as usize)
}

/// Left alone the fire burns from dusk to dawn.
fn fire(choice: usize) -> Option<bool> {
    [None, Some(true), Some(false)].get(choice).copied().flatten()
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
    let picture = picture.clamp(work, work / LEAST);
    ([window.0, window.1].map(|n| ((n as f32 * picture).round() as u32).max(16)).into(), work / picture)
}

impl Wallpaper {
    pub fn new(device: Device, queue: Queue, format: TextureFormat, tier: u32, first: &Input) -> Self {
        let tier = tier.min(2) as usize;
        let size = (270, 600);
        let engine = Engine::new(device.clone(), queue, format, size, quality(tier));
        let chosen = choices(first.settings);
        let mut w = Self {
            engine,
            tier,
            window: size,
            share: (1.0, false),
            chosen,
            view: if chosen[0] < VIEWS.len() { chosen[0] } else { 0 },
            took: false,
            stayed: 0.0,
            aside: Vec2::ZERO,
            spin: Vec2::ZERO,
        };
        w.engine.lit = fire(chosen[2]);
        w.stand();
        w.set(first, true);
        // the first picture takes longest, as it paints the whole sky: better out of sight
        let hidden = device.create_texture(&TextureDescriptor {
            label: Some("first picture"),
            size: Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        w.engine.render(&hidden.create_view(&Default::default()), 1.0 / 60.0);
        w
    }

    /// Ends this cove. The next one goes on from where the visitor is.
    pub fn leave(self) -> Moment {
        Moment { place: self.engine.place(), lit: self.engine.lit, chosen: self.chosen, view: self.view, took: self.took }
    }

    /// Takes up what another cove has left. If something else is chosen by now, the first frame sees to that.
    pub fn go_on(&mut self, from: Moment) {
        (self.chosen, self.view, self.took, self.engine.lit) = (from.chosen, from.view, from.took, from.lit);
        self.engine.stand(from.place);
    }

    /// `width` and `height`: of the window, in pixels. Returns the size to draw at. Another quality takes another `new`.
    pub fn resize(&mut self, width: u32, height: u32) -> (u32, u32) {
        let was = self.upright();
        self.window = (width.max(16), height.max(16));
        if self.upright() != was && !self.took && !self.engine.gliding() {
            self.stand();
        }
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
        self.engine.thin_out(if self.share.1 { 1.0 } else { controls::detail(self.share.0) });
        picture
    }

    fn upright(&self) -> bool {
        self.window.1 > self.window.0
    }

    fn spot(&self) -> View {
        if self.view == WATERS_EDGE && self.upright() { UPRIGHT } else { VIEWS[self.view] }
    }

    /// Be at the view at once.
    fn stand(&mut self) {
        let v = self.spot();
        let c = Camera::looking(v.pos, v.at, v.fov);
        self.engine.stand([c.pos.x, c.pos.y, c.pos.z, c.yaw, c.pitch, c.fov]);
        self.stayed = 0.0;
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let dt = within(input.dt, 0.0, 0.1);
        let back = dt == 0.0;
        self.set(input, back);
        self.travel(input, dt);
        self.follow(input, dt);
        let act = self.hands(input, dt);
        self.engine.act(&act, dt);
        // whoever pauses can still look around
        self.engine.render(target, if input.moves.pause > 0 { 0.0 } else { dt });
    }

    /// The hour and the weather. `back`: nobody saw what was before.
    fn set(&mut self, input: &Input, back: bool) {
        let s = &mut self.engine.settings;
        let hour = if input.hour.is_finite() { input.hour.rem_euclid(24.0) } else { 12.0 };
        let cloud = setting(input.settings, Setting::clouds, 0.38).clamp(0.0, 1.0);
        let far = (hour - s.hour).abs();
        let (hours, clouds) = (far.min(24.0 - far), (cloud - s.cloud).abs());
        (s.hour, s.cloud) = (hour, cloud);
        s.wind = setting(input.settings, Setting::wind, 5.0).clamp(0.0, 14.0);
        s.swell = setting(input.settings, Setting::swell, 0.7).clamp(0.2, 1.6);
        // small steps the sky takes by itself, bit by bit
        if hours > if back { 0.3 } else { 1.2 } || clouds > 0.3 {
            self.engine.settle();
        }
    }

    /// Goes to the view that is chosen, or on with the tour.
    fn travel(&mut self, input: &Input, dt: f32) {
        let (was, now) = (self.chosen, choices(input.settings));
        self.chosen = now;
        if now[2] != was[2] {
            self.engine.lit = fire(now[2]);
        }
        let back = dt == 0.0;
        // without a hand it plays again from the view that was picked
        let left = self.took && input.moves.on == 0;
        let another = back && now[0] == ANOTHER_EACH_TIME && !self.took;
        if now[0] != was[0] || now[1] > was[1] || left || another {
            self.took = false;
            self.spin = Vec2::ZERO;
            if now[0] < VIEWS.len() {
                self.view = now[0];
            } else if another || now[0] != was[0] {
                self.view = (self.view + 1) % VIEWS.len();
            }
            self.go(back, None);
        } else if now[1] > 0 && !self.took && input.moves.pause == 0 && !self.engine.gliding() {
            self.stayed += dt;
            if self.stayed > STAY {
                self.view = (self.view + 1) % VIEWS.len();
                self.go(false, Some(WAY));
            }
        }
    }

    fn go(&mut self, at_once: bool, time: Option<f32>) {
        if at_once {
            self.stand();
        } else {
            self.engine.glide(&self.spot(), time);
            self.stayed = 0.0;
        }
    }

    /// Changing home screens turns the head, and so, a little, does turning the phone.
    fn follow(&mut self, input: &Input, dt: f32) {
        let [right, back] = input.tilt.map(|v| within(v, -1.0, 1.0));
        let to = vec2((within(input.page, 0.0, 1.0) - 0.5) * 0.40 + right * 0.08, back * 0.05);
        self.aside += (to - self.aside) * if dt == 0.0 { 1.0 } else { 1.0 - (-dt * 10.0).exp() };
        self.engine.turn_aside(self.aside);
    }

    /// What the visitor does.
    fn hands(&mut self, input: &Input, dt: f32) -> visitor::Input {
        let m = &input.moves;
        let point = |p: [f32; 2]| Some(Vec2::from(p)).filter(|p| p.is_finite());
        if m.on == 0 {
            // a finger on the home screen draws through water and sand
            return visitor::Input { pointer: input.touch.and_then(point), touch: true, ..Default::default() };
        }
        if m.travels() || m.turns() || m.zoom != 1.0 {
            self.took = true;
            self.stayed = 0.0;
        }
        // a drag over the short side turns by a bit more than is in view along it
        let turn = 1.25 * self.engine.place()[5];
        if m.flick != [0.0; 2] {
            self.spin = (Vec2::from(m.flick) * turn).clamp_length_max(2.5);
        } else if m.held > 0 || m.look != [0.0; 2] || m.travels() {
            self.spin = Vec2::ZERO;
        }
        let look = Vec2::from(m.look) * turn + self.spin * dt;
        self.spin *= (-dt * 4.0).exp();
        let tap = m.tap[2] > 0.0;
        // what is held turns the view; a mouse that only moves along ruffles the water
        let pointer = if tap { point([m.tap[0], m.tap[1]]) } else { point(m.at).filter(|_| m.held == 0) };
        visitor::Input { walk: m.walk.into(), run: m.run > 0, rise: m.rise, look, zoom: m.zoom.max(1e-3).ln(), pointer, touch: false, tap }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHONE: (u32, u32) = (1080, 2520);

    #[test]
    fn a_share_of_its_own_pixels_or_of_the_window() {
        let work = |tier, share| {
            let ((w, h), k) = sizes(PHONE, tier, share);
            (w as f32 * k) * (h as f32 * k)
        };
        for tier in 0..3 {
            assert!((work(tier, (1.0, false)) / PIXELS[tier] - 1.0).abs() < 0.01);
            assert!((work(tier, (0.5, false)) / PIXELS[tier] - 0.25).abs() < 0.01);
            assert_eq!(sizes(PHONE, tier, (1.0, true)), (PHONE, 1.0));
            assert_eq!(sizes(PHONE, tier, (0.7, true)), (PHONE, 0.7));
            for share in 1..=20 {
                for native in [false, true] {
                    let ((w, h), k) = sizes(PHONE, tier, (share as f32 / 20.0, native));
                    assert!((LEAST - 1e-4..=1.0).contains(&k) && w <= PHONE.0 && h <= PHONE.1, "{share} {native}: {w} x {h}, {k}");
                }
            }
        }
        assert_eq!(sizes((300, 400), 2, (1.0, false)), ((300, 400), 1.0), "a small window gets all it has");
    }

    #[test]
    fn settings_are_those_of_the_file() {
        assert_eq!(Setting::IDS, controls::setting_ids(include_str!("../../../wallpaper/scene.json")));
    }

    #[test]
    fn settings_that_make_no_sense_do_no_harm() {
        assert_eq!(choices(&[f32::NAN, -3.0]), [0, 0, 0]);
        assert_eq!([0, 1, 2, 9].map(fire), [None, Some(true), Some(false), None]);
        let (size, k) = sizes((16, 16), 0, (f32::NAN, true));
        assert!(size.0 >= 8 && k > 0.0);
    }
}
