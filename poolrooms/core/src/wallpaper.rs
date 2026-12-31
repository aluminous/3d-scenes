//! The scene as a live wallpaper: the calls that `wallpaper-app/INTERFACE.md` asks for.

use crate::gpu::Gpu;
use crate::math::*;
use crate::scene::QUALITIES;
use crate::stage::{Light, Moment, Now, Show, Stage};
pub use controls::Moves;
use wgpu::*;

controls::settings!(Setting: show, every, light, waves, haze);

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24. The maze knows no hours; this only decides where it begins.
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

/// How far the view turns from the first home screen to the last, and how far with the phone in the hand, to the right and up. In
/// radians.
const PAGES: f64 = 0.36;
const TILT: [f64; 2] = [0.07, -0.05];

/// How many pixels go to a dp at each quality.
const SHARP: [f64; 3] = [1., 1.5, 2.];

pub struct Wallpaper {
    stage: Stage,
    /// Which of [`QUALITIES`] it was made for.
    quality: usize,
    /// The window in pixels, how many of them go to a dp, and what [`Wallpaper::scale`] was last told.
    window: [u32; 2],
    density: f32,
    share: (f32, bool),
    /// The settings that were last obeyed: a hand may have gone elsewhere since.
    show: usize,
    light: usize,
}

/// The size that the scene picks by itself, and the one to draw at: with `native` a share of the window, without it of the former.
/// `most`: what the device can do along an edge.
fn sizes(window: [u32; 2], density: f32, sharp: f64, (share, native): (f32, bool), most: f64) -> [[u32; 2]; 2] {
    let window = window.map(|n| f64::from(n.max(1)));
    let most = most / window[0].max(window[1]);
    let own = (sharp / within(density, 0.5, 10.)).min(1.);
    let share = within(share, 0.2, 1.) * if native { 1. } else { own.min(most) };
    [own, share].map(|scale| window.map(|n| (n * scale.min(most)).round().max(1.) as u32))
}

/// A setting, or its default if there is none.
fn setting(all: &[f32], which: Setting, default: f64) -> f64 {
    all.get(which as usize).map(|v| f64::from(*v)).filter(|v| v.is_finite()).unwrap_or(default)
}
/// Which of the choices of a setting it is. The first one if there is no such thing.
fn choice(all: &[f32], which: Setting, choices: usize) -> usize {
    let i = setting(all, which, 0.) as usize;
    if i < choices {
        i
    } else {
        0
    }
}

/// A number between two others, whatever comes.
fn within(v: f32, lo: f64, hi: f64) -> f64 {
    clamp(if v.is_finite() { f64::from(v) } else { (lo + hi) / 2. }, lo, hi)
}

const SHOWS: [Show; 2] = [Show::Stroll, Show::Pictures];

impl Wallpaper {
    /// Builds what is seen first, and finds its light. It keeps its quality for good.
    pub fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> Self {
        Self::make(device, queue, format, quality, first, None)
    }
    /// The same for a scene that goes on where another one was.
    pub fn again(
        device: Device,
        queue: Queue,
        format: TextureFormat,
        quality: u32,
        first: &Input,
        from: Moment,
    ) -> Self {
        Self::make(device, queue, format, quality, first, Some(from))
    }
    fn make(
        device: Device,
        queue: Queue,
        format: TextureFormat,
        quality: u32,
        first: &Input,
        from: Option<Moment>,
    ) -> Self {
        let quality = (quality as usize).min(QUALITIES.len() - 1);
        let gpu = Gpu { device, queue, brief: true, timer: None };
        // the time of day is as good as any other number to begin somewhere else each time
        let luck = if first.hour.is_finite() { u64::from(first.hour.to_bits()) } else { 0 };
        let [show, light] = [choice(first.settings, Setting::show, 2), choice(first.settings, Setting::light, 3)];
        // the window is not known yet: a square shows whatever an upright one does, and more
        let mut stage = Stage::new(gpu, format, QUALITIES[quality], [16, 16], luck, Light::ALL[light], SHOWS[show]);
        if let Some(from) = from {
            stage.go_on(from);
        }
        while stage.load(QUALITIES[quality].pace / 8.) < 1. {
            // one step after the other: many at once take a lot of memory, and some drivers stop whatever takes too long
            let _ = stage.scene.gpu.device.poll(PollType::wait_indefinitely());
        }
        Self { stage, quality, window: [16, 16], density: 1., share: (1., false), show, light }
    }
    /// Where it is, in words.
    pub fn about(&self) -> String {
        let eye = self.stage.eye();
        format!(
            "{}, eye={:.1?}, turn={:.2}, up={:.2}, fov={:.2}",
            self.stage.about(),
            eye.at,
            eye.turn,
            eye.up,
            eye.fov
        )
    }
    /// What another scene needs to go on from here.
    pub fn leave(&self) -> Moment {
        self.stage.leave()
    }

    /// `width` and `height`: of the window, in pixels. `density`: how many of them go to a dp. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32) -> (u32, u32) {
        (self.window, self.density) = ([width, height], density);
        self.fit()
    }
    /// Draws at this share of its own resolution from now on, or with `native` of the window's. Returns the size to draw at.
    pub fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        self.share = (share, native);
        self.fit()
    }
    fn fit(&mut self) -> (u32, u32) {
        let most = f64::from(self.stage.scene.gpu.device.limits().max_texture_dimension_2d);
        let [_, size] = sizes(self.window, self.density, SHARP[self.quality], self.share, most);
        self.stage.resize(size);
        (size[0], size[1])
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        self.obey(input.settings);
        let page = (within(input.page, 0., 1.) - 0.5) * PAGES;
        let tilt = input.tilt.map(|v| within(v, -1., 1.));
        let aside = [page + tilt[0] * TILT[0], tilt[1] * TILT[1]];
        // where a hand can lead the way it says itself what it touches
        let touch = input.touch.filter(|t| input.moves.is_none() && t.iter().all(|v| v.is_finite()));
        let nothing = Moves::default();
        let now = Now {
            dt: within(input.dt, 0., 0.1),
            moves: input.moves.unwrap_or(&nothing),
            aside,
            touch: touch.map(|t| t.map(f64::from)),
        };
        self.stage.frame(target, &now);
    }

    fn obey(&mut self, all: &[f32]) {
        let share = |which| clamp(setting(all, which, 0.4), 0., 1.);
        let wishes = &mut self.stage.wishes;
        wishes.every = clamp(setting(all, Setting::every, 40.), 5., 600.);
        (wishes.waves, wishes.haze) = (share(Setting::waves), share(Setting::haze));
        let light = choice(all, Setting::light, Light::ALL.len());
        if std::mem::replace(&mut self.light, light) != light {
            self.stage.prefer(Light::ALL[light]);
        }
        let show = choice(all, Setting::show, SHOWS.len());
        if std::mem::replace(&mut self.show, show) != show {
            self.stage.pick(SHOWS[show]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_those_of_the_file() {
        let json = include_str!("../../wallpaper/scene.json");
        assert_eq!(Setting::IDS, controls::setting_ids(json));
        for choices in [r#"["Stroll", "Pictures"]"#, r#"["All", "Bright", "Dark"]"#] {
            assert!(json.contains(choices), "{choices}");
        }
    }

    #[test]
    fn a_choice_that_there_is_not_is_the_first() {
        let light = |v| choice(&[0., 40., v], Setting::light, 3);
        assert_eq!([0., 1., 2., 3., -1., f32::NAN, f32::INFINITY, 1e30].map(light), [0, 1, 2, 0, 0, 0, 0, 0]);
        assert_eq!(choice(&[], Setting::light, 3), 0);
    }

    #[test]
    fn a_share_is_of_its_own_size_or_of_the_window() {
        let size = |quality: usize, share, native| sizes([1080, 2400], 2.6, SHARP[quality], (share, native), 8192.);
        for (quality, own) in [(0, [415, 923]), (1, [623, 1385]), (2, [831, 1846])] {
            assert_eq!(size(quality, 1., false), [own, own]);
            assert_eq!(size(quality, 1., true), [own, [1080, 2400]]);
            assert_eq!(size(quality, 0.5, true), [own, [540, 1200]]);
        }
        assert_eq!(size(0, 0.4, false)[1], [166, 369]);
        assert_eq!(sizes([20000, 60], 1., 1., (1., true), 8192.)[1], [8192, 25]);
        assert_eq!(sizes([20000, 60], 1., 1., (0.5, false), 8192.), [[8192, 25], [4096, 12]]);
    }
}
