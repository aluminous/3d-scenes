//! The city as a live wallpaper: the calls that `wallpaper-app/INTERFACE.md` asks for.
use crate::{math::*, sheets::SHEETS, stage::*};
use controls::Moves;
use wgpu::{Device, Queue, TextureFormat, TextureView};

controls::settings!(Setting: sheet, turns, night, flip, border);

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
    /// What was done by hand since the last frame, where somebody holds the city in their hands and not only a home screen.
    pub moves: Moves,
}
impl Input<'_> {
    /// The choice that was made in a setting.
    fn chosen(&self, which: Setting, default: usize) -> usize {
        self.settings.get(which as usize).filter(|x| x.is_finite()).map_or(default, |x| x.round().max(0.0) as usize)
    }
    fn sheet(&self) -> usize {
        self.chosen(Setting::sheet, 1).min(SHEETS.len() - 1)
    }
    /// The sheets follow each other.
    fn turns(&self) -> bool {
        self.chosen(Setting::turns, 0) == 0
    }
    /// White on black.
    fn black(&self) -> bool {
        match self.chosen(Setting::night, 1) {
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
        self.chosen(Setting::flip, 0) == 1
    }
    fn border(&self) -> bool {
        self.chosen(Setting::border, 0) == 0
    }
    fn by_hand(&self) -> bool {
        self.moves.on != 0
    }
}

pub struct Wallpaper {
    pub stage: Stage,
    /// The sheet that was asked for last.
    sheet: usize,
    /// Page and tilt as the eye follows them, a little behind.
    page: f64,
    tilt: P2,
    /// The window in pixels, how many of them make a dp, and the quality.
    window: ([u32; 2], f32, u32),
    /// How much of the resolution to draw, and whether that is meant of the window's own.
    share: (f32, bool),
}

/// From when to when it is day.
const DAY: std::ops::Range<f64> = 6.5..19.0;
/// The most pixels to draw at every quality, unless a share of the window's own is asked for, and how readily small things are left out.
const PIXELS: [f64; 3] = [0.8e6, 1.5e6, 2.6e6];
const SPARE: [f64; 3] = [2.0, 1.5, 1.2];
/// Of a frame's margins the upper and the lower one keep clear of the phone's own bars. In reference pixels: left, bottom, right, top.
const MARGIN: [f64; 4] = [13.0, 40.0, 13.0, 52.0];
/// Dots of the screen's own measure, dp, to a reference pixel.
const UNIT: f64 = 0.82;

/// A drag over the whole height of the page turns the head by this many times what the page shows, as in the browser.
const DRAG: f64 = 1.05;

/// How to draw in this window: the share is one along an edge, `most` the longest side that the graphics card can do. The pencil's measure
/// goes along with the size, so lines and margins stay as wide as they were on the screen.
fn fitted((window, density, quality): ([u32; 2], f32, u32), (share, native): (f32, bool), most: u32) -> Fit {
    let (window, q) = (window.map(|x| x.max(2) as f64), quality.min(2) as usize);
    let own = if native { 1.0 } else { (PIXELS[q] / (window[0] * window[1])).sqrt().min(1.0) };
    let whole = own.min(most as f64 / window[0].max(window[1]));
    let k = whole * within(share, 0.2, 1.0);
    let px = within(density, 0.5, 8.0) * UNIT;
    let size = window.map(|x| (x * k).round().max(2.0) as u32);
    Fit { size, px: px * k, grain: px * whole, margin: MARGIN, spare: SPARE[q] }
}

/// Where the hands steer.
fn stick(m: &Moves) -> Stick {
    let [side, ahead, rise] = [m.walk[0], m.walk[1], m.rise].map(|x| within(x, -1.0, 1.0));
    Stick { ahead, side, rise, fast: m.run != 0 }
}
/// How far the hands turn the head, across and up, for a page that is `size` large and shows `fov` from top to bottom. A bearing grows to the left.
fn turned(m: &Moves, size: [u32; 2], fov: f64) -> P2 {
    let [width, height] = size.map(|x| x as f64);
    // hands count in drags over the shorter side, see `Moves::look`
    let k = height.min(width * 1.2) / height * fov * DRAG;
    let [right, up] = m.look.map(|x| within(x, -9.0, 9.0));
    [-right * k, up * k]
}
/// By how much the hands narrow the lens.
fn closer(m: &Moves) -> f64 {
    (-within(m.zoom.ln(), -3.0, 3.0)).exp()
}

/// Looks where the hands turn the head, and leaves the sheet's own camera for free flight as soon as they want to get somewhere. Returns
/// where they steer.
pub fn by_hand(s: &mut Stage, m: &Moves) -> Stick {
    if m.busy() {
        s.touch();
    }
    if m.turns() {
        let [across, up] = turned(m, s.fit().size, s.fov());
        s.look(across, up);
    }
    if m.zoom != 1.0 {
        s.zoom(closer(m));
    }
    if m.travels() {
        s.loosen();
    }
    stick(m)
}

/// A number between two others, whatever comes.
fn within(x: f32, a: f64, b: f64) -> f64 {
    clamp(if x.is_finite() { x as f64 } else { (a + b) / 2.0 }, a, b)
}

impl Wallpaper {
    /// Builds the city, which takes a second or two. The quality can change with every `resize`.
    pub fn new(device: Device, queue: Queue, format: TextureFormat, _quality: u32, first: &Input) -> Self {
        let sheet = first.sheet();
        let stage = Stage::new(device, queue, format, sheet, false);
        let mut new = Wallpaper { stage, sheet, page: 0.5, tilt: [0.0; 2], window: ([2; 2], 1.0, 0), share: (1.0, false) };
        new.obey(&Input { dt: 0.0, ..*first });
        new
    }

    /// The window in pixels, and how many of them make a dp. Returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        self.window = ([width, height], density, quality);
        self.fit()
    }
    /// Draws this share of the resolution from now on, from 0.2 to 1 along an edge: of what it has by itself at this quality, or of the
    /// window's own if `native`. Returns the size to draw at.
    pub fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        self.share = (share, native);
        self.fit()
    }
    fn fit(&mut self) -> (u32, u32) {
        let fit = fitted(self.window, self.share, self.stage.engine.largest());
        self.stage.resize(fit);
        fit.size.into()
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
        // while nobody looked is the time for the next sheet, or for a fresh start on the same one, unless somebody was busy with this one
        if input.dt == 0.0 && self.stage.seen() && self.stage.left_alone() {
            self.stage.begin(self.stage.sheet() + input.turns() as usize);
        }
        let dt = within(input.dt, 0.0, 0.1);
        self.lean(dt, input);
        let stick = self.follow(input);
        self.stage.step(dt, &stick);
        self.stage.draw(target);
    }

    /// Follows the hands, if there are any.
    fn follow(&mut self, input: &Input) -> Stick {
        let s = &mut self.stage;
        s.holds = input.by_hand() && input.moves.pause != 0;
        if !input.by_hand() {
            if s.roams() {
                s.turn_to(s.turning_to()); // nobody is left to steer: back to the sheet
            }
            return Stick::default();
        }
        by_hand(s, &input.moves)
    }

    fn obey(&mut self, input: &Input) {
        let s = &mut self.stage;
        s.tell_time(within(input.hour, 0.0, 24.0));
        s.set_night(input.black());
        s.set_day(input.sun(), input.dt == 0.0);
        s.set_border(input.border());
        (s.boils, s.stays) = (input.boils(), !input.turns());
        let sheet = input.sheet();
        // whoever has flown off is only called back by another choice
        if sheet != self.sheet || (s.stays && sheet != s.turning_to() && !s.roams()) {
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

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: [u32; 2] = [1280, 800];
    const TALL: [u32; 2] = [1080, 2340];

    #[test]
    fn settings_are_those_of_the_file() {
        assert_eq!(Setting::IDS, controls::setting_ids(include_str!("../../wallpaper/scene.json")));
    }

    #[test]
    fn a_share_draws_less_of_the_same_page() {
        let fit = |quality, share, native| fitted((TALL, 2.625, quality), (share, native), 8192);
        // as large as before there were shares
        assert_eq!([0, 1, 2].map(|q| fit(q, 1.0, false).size), [[608, 1317], [832, 1803], [1080, 2340]]);
        assert_eq!((fit(1, 0.5, false).size, fit(0, 1.0, true).size, fit(0, 0.5, true).size), ([416, 901], TALL, [540, 1170]));
        // the page measures the same in the pencil's own pixels, so nothing on it grows, shrinks or moves
        for (share, native) in [(0.2, false), (0.4, false), (0.7, true), (1.0, true)] {
            let (a, b) = (fit(1, 1.0, false), fit(1, share, native));
            for i in 0..2 {
                let [a, b] = [a, b].map(|f| f.size[i] as f64 / f.px);
                assert!((a / b - 1.0).abs() < 0.005, "{share}: {a} is not {b}");
            }
            assert_eq!(b.grain, fit(1, 1.0, native).px);
        }
        // only what the card can do is a limit
        assert_eq!(fitted((TALL, 2.625, 2), (1.0, true), 1170).size, [540, 1170]);
    }

    #[test]
    fn a_drag_turns_the_head_as_on_the_page() {
        // the hand went a tenth of the shorter side to the left and down, so the view goes to the right, where bearings are smaller, and up
        let m = Moves { look: [0.1, 0.1], ..Default::default() };
        let [across, up] = turned(&m, WIDE, 1.0);
        assert!((across + 0.105).abs() < 1e-6 && (up - 0.105).abs() < 1e-6, "{across}, {up}");
        // on an upright page the same share of its width is less of its height
        let [across, _] = turned(&m, TALL, 1.0);
        assert!((across + 0.105 * 1.2 * 1080.0 / 2340.0).abs() < 1e-6, "{across}");
    }

    #[test]
    fn coming_closer_narrows_the_lens() {
        let by = |zoom| closer(&Moves { zoom, ..Default::default() });
        assert!((by(2.0) - 0.5).abs() < 1e-6 && by(1.0) == 1.0);
        assert!([0.0, -1.0, f32::NAN, f32::INFINITY, 1e30].iter().all(|z| (0.04..21.0).contains(&by(*z))));
    }

    #[test]
    fn hands_steer() {
        let s = stick(&Moves { walk: [0.5, -1.0], rise: f32::NAN, run: 1, ..Default::default() });
        assert_eq!((s.side, s.ahead, s.rise, s.fast), (0.5, -1.0, 0.0, true));
    }
}
