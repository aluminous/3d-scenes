//! Paper or realistic, day or night, and the way from one to the other.

use crate::light::{Hour, Light};
use crate::math::*;

/// Paper or realistic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Paper,
    Real,
}
impl Style {
    fn value(self) -> f64 {
        f64::from(u8::from(self == Style::Real))
    }
}

/// A new look takes this many seconds to spread, a new light this many to come.
const SPREAD: f64 = 2.6;
const DAWN: f64 = 2.2;

/// The new look spreads in a circle from here.
struct Wipe {
    at: [f64; 2],
    age: f64,
    /// the mixture of looks when it began
    from: f64,
    to: f64,
}
/// The light changes from one to the other.
struct Fade {
    from: Light,
    to: Light,
    age: f64,
}

pub struct Mood {
    pub style: Style,
    pub hour: Hour,
    /// 0 paper to 1 realistic, for all that cannot be split by the circle
    pub look: f64,
    wipe: Option<Wipe>,
    /// what shines now
    pub light: Light,
    /// what was reached last
    pub settled: Light,
    /// the clouds for the second of these are being traced
    tracing: Option<(Light, Light)>,
    fade: Option<Fade>,
}

impl Mood {
    pub fn new(light: Light) -> Self {
        Self {
            style: Style::Paper,
            hour: Hour::Day,
            look: 0.0,
            wipe: None,
            light,
            settled: light,
            tracing: None,
            fade: None,
        }
    }

    /// Changes the look at once.
    pub fn wear(&mut self, style: Style) {
        self.style = style;
        self.look = style.value();
        self.wipe = None;
    }
    /// Changes the look in a circle that spreads from this place.
    pub fn spread(&mut self, style: Style, at: [f64; 2]) {
        if style != self.style {
            self.style = style;
            self.wipe = Some(Wipe { at, age: 0.0, from: self.look, to: style.value() });
        }
    }
    pub fn spreads(&self) -> bool {
        self.wipe.is_some()
    }
    /// Lets the new look spread.
    pub fn grow(&mut self, dt: f64) {
        let Some(w) = &mut self.wipe else { return };
        w.age += dt;
        let k = w.age / SPREAD;
        self.look = lerp(w.from, w.to, smooth(0.12, 0.8, k));
        if k >= 1.0 {
            self.look = w.to;
            self.wipe = None;
        }
    }
    /// The circle with the new look: its middle, its radius, the brightness of its rim. Then the looks outside and inside.
    pub fn circle(&self) -> ([f32; 4], [f32; 2]) {
        let Some(w) = &self.wipe else {
            return ([0.0, 0.0, 1e6, 0.0], [self.look as f32; 2]);
        };
        let k = w.age / SPREAD;
        let radius = 40.0 + 5200.0 * k.powf(2.4);
        let circle = [w.at[0], w.at[1], radius, 1.0 - smooth(0.7, 1.0, k)];
        (circle.map(|v| v as f32), [1.0 - w.to, w.to].map(|v| v as f32))
    }
    /// Whether anything is to be seen as paper, and whether anything looks real.
    pub fn both(&self) -> [bool; 2] {
        [self.look < 0.999 || self.spreads(), self.look > 0.001 || self.spreads()]
    }

    /// Begins with this light.
    pub fn begin(&mut self, hour: Hour, light: Light) {
        self.hour = hour;
        (self.light, self.settled) = (light, light);
        (self.tracing, self.fade) = (None, None);
    }
    /// Another light is to come as soon as its clouds are there.
    pub fn expect(&mut self, hour: Hour, light: Light) {
        self.hour = hour;
        self.tracing = Some((self.settled, light));
    }
    pub fn expects(&self) -> bool {
        self.tracing.is_some()
    }
    pub fn fades(&self) -> bool {
        self.fade.is_some()
    }
    /// The clouds for the light that was expected are there.
    pub fn turn(&mut self) {
        if let Some((from, to)) = self.tracing.take() {
            self.settled = to;
            self.fade = Some(Fade { from, to, age: 0.0 });
        }
    }
    /// Lets the new light come, at once if wanted. Returns how much of it is there; `None` when nothing changes.
    pub fn shine(&mut self, dt: f64, at_once: bool) -> Option<f64> {
        let fade = self.fade.as_mut()?;
        let share = if at_once { 1.0 } else { smooth(0.0, 1.0, fade.age / DAWN) };
        self.light = fade.from.toward(&fade.to, share);
        fade.age += dt;
        if share >= 1.0 {
            self.fade = None;
        }
        Some(share)
    }
}
