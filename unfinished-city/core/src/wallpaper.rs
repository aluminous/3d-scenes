//! The city as a live wallpaper: the three calls that `wallpaper-app/INTERFACE.md` asks for.
use crate::{math::*, sheets::SHEETS, stage::*};
use wgpu::{Device, Queue, TextureFormat, TextureView};

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after being out of sight: whatever jumps then, nobody sees it.
    pub dt: f32,
    /// The time of day, from 0 to 24.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`. What is missing is as the file says.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if nobody knows.
    pub page: f32,
    /// How far the phone is turned from how it is held, from -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
}
impl Input<'_> {
    /// The choice that was made in a setting.
    fn chosen(&self, i: usize, default: usize) -> usize {
        self.settings.get(i).filter(|x| x.is_finite()).map_or(default, |x| x.round().max(0.0) as usize)
    }
    fn sheet(&self) -> usize {
        self.chosen(0, 1).min(SHEETS.len() - 1)
    }
    /// The sheets follow each other.
    fn turns(&self) -> bool {
        self.chosen(1, 0) == 0
    }
    /// White on black.
    fn black(&self) -> bool {
        match self.chosen(2, 1) {
            0 => false,
            1 => !DAY.contains(&within(self.hour, 0.0, 24.0)),
            _ => true,
        }
    }
    /// The sun goes round the city from morning to evening, and stands lower then. At noon and by night it is where the sheets have it.
    fn sun(&self) -> P2 {
        let k = (within(self.hour, 0.0, 24.0) - DAY.start) / (DAY.end - DAY.start) * 2.0 - 1.0;
        if k.abs() < 1.0 {
            [0.4 * k, -0.16 * k * k]
        } else {
            [0.0; 2]
        }
    }
    fn boils(&self) -> bool {
        self.chosen(3, 0) == 1
    }
    fn border(&self) -> bool {
        self.chosen(4, 0) == 0
    }
}

pub struct Wallpaper {
    pub stage: Stage,
    /// The sheet that was asked for last.
    sheet: usize,
    /// Page and tilt as the eye follows them, a little behind.
    page: f64,
    tilt: P2,
}

/// From when to when it is day.
const DAY: std::ops::Range<f64> = 6.5..19.0;
/// The most pixels to draw at every quality, and how readily small things are left out.
const PIXELS: [f64; 3] = [0.8e6, 1.5e6, 2.6e6];
const SPARE: [f64; 3] = [2.0, 1.5, 1.2];
/// Of a frame's margins the upper and the lower one keep clear of the phone's own bars. In reference pixels: left, bottom, right, top.
const MARGIN: [f64; 4] = [13.0, 40.0, 13.0, 52.0];
/// Dots of the screen's own measure, dp, to a reference pixel.
const UNIT: f64 = 0.82;

/// A number between two others, whatever comes.
fn within(x: f32, a: f64, b: f64) -> f64 {
    clamp(if x.is_finite() { x as f64 } else { (a + b) / 2.0 }, a, b)
}

impl Wallpaper {
    /// Builds the city, which takes a second or two. The quality can change with every `resize`.
    pub fn new(device: Device, queue: Queue, format: TextureFormat, _quality: u32, first: &Input) -> Self {
        let sheet = first.sheet();
        let mut new = Wallpaper { stage: Stage::new(device, queue, format, sheet, false), sheet, page: 0.5, tilt: [0.0; 2] };
        new.obey(&Input { dt: 0.0, ..*first });
        new
    }

    /// The window in pixels, and how many of them make a dp. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let (window, q) = ([width, height].map(|x| x.max(2) as f64), quality.min(2) as usize);
        let most = self.stage.engine.largest() as f64;
        let k = (PIXELS[q] / (window[0] * window[1])).sqrt().min(most / window[0].max(window[1])).min(1.0);
        let size = window.map(|x| (x * k).round().max(2.0) as u32);
        self.stage.resize(Fit { size, px: within(density, 0.5, 8.0) * k * UNIT, margin: MARGIN, spare: SPARE[q] });
        size.into()
    }

    /// For how many seconds a picture may stay before the next one is drawn. A flip-book has about eleven drawings a second.
    pub fn lasts(input: &Input) -> f32 {
        if input.boils() {
            0.08
        } else {
            0.0
        }
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        self.obey(input);
        // while nobody looked is the time for the next sheet, or for a fresh start on the same one
        if input.dt == 0.0 && self.stage.seen() {
            self.stage.begin(self.stage.sheet() + input.turns() as usize);
        }
        let dt = within(input.dt, 0.0, 0.1);
        self.lean(dt, input);
        self.stage.step(dt, &Stick::default());
        self.stage.draw(target);
    }

    fn obey(&mut self, input: &Input) {
        let s = &mut self.stage;
        s.tell_time(within(input.hour, 0.0, 24.0));
        s.set_night(input.black());
        s.set_day(input.sun(), input.dt == 0.0);
        s.set_border(input.border());
        (s.boils, s.stays) = (input.boils(), !input.turns());
        let sheet = input.sheet();
        if sheet != self.sheet || (s.stays && sheet != s.turning_to()) {
            s.turn_to(sheet);
        }
        self.sheet = sheet;
    }
    /// From one home screen to the next the eye moves on, so that near things pass in front of far ones. And the phone is a window: tip
    /// it, and you look in from the other side.
    fn lean(&mut self, dt: f64, input: &Input) {
        let k = |pace: f64| if input.dt == 0.0 { 1.0 } else { 1.0 - (-dt * pace).exp() };
        self.page = lerp(self.page, within(input.page, 0.0, 1.0), k(14.0));
        for (now, to) in self.tilt.iter_mut().zip(input.tilt) {
            *now = lerp(*now, within(to, -1.0, 1.0), k(9.0));
        }
        let (page, [side, back]) = (self.page * 2.0 - 1.0, self.tilt);
        self.stage.lean = Lean { right: 8.0 * page - 4.0 * side, up: -3.0 * back, turn: 0.2 * page + 0.05 * side, nod: 0.04 * back };
    }
}
