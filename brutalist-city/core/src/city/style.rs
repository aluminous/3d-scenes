//! How a building is finished: what it is made of, how high its stories are, who sits behind its windows.

use crate::builder::{M, pane};
use crate::math::Rng;
use crate::path::District;

/// Colors of lamps and windows.
pub const RED: [f64; 3] = [1., 0.13, 0.04];
pub const WARM: [f64; 3] = [1., 0.55, 0.22];
pub const SODIUM: [f64; 3] = [1., 0.5, 0.16];
pub const COOL: [f64; 3] = [0.7, 0.86, 1.];

/// The same color, so much stronger.
pub fn bright(color: [f64; 3], strength: f64) -> [f64; 3] {
    color.map(|c| c * strength)
}

/// The paints that `M::Color` comes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    Brick,
    Ochre,
    Teal,
    Cream,
    Black,
    Green,
    Blue,
}

impl Paint {
    pub const ALL: [Paint; 7] =
        [Paint::Brick, Paint::Ochre, Paint::Teal, Paint::Cream, Paint::Black, Paint::Green, Paint::Blue];

    /// The seed that makes the shader choose this paint.
    pub fn seed(self) -> f64 {
        let row = match self {
            Paint::Brick => 1.,
            Paint::Ochre => 3.,
            Paint::Teal => 5.,
            Paint::Cream => 7.,
            Paint::Black => 8.,
            Paint::Green => 10.,
            Paint::Blue => 12.,
        };
        (row + 0.5) / 256.
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// What most of the walls are made of.
    pub mat: M,
    /// How high a story is.
    pub story: f64,
    /// How wide a bay is. Without it, every facade chooses for itself.
    pub bay: Option<f64>,
    /// The paint of the panels on the balconies. Without it, they are bare concrete.
    pub accent: Option<Paint>,
    /// The share of balconies where something grows.
    pub green: f64,
    /// How fond of red light the people are.
    pub red: f64,
    /// The share of windows that are glowing panels, and the share of offices.
    pub glow: f64,
    pub office: f64,
    /// Windows whose random number lies above this stay dark.
    pub awake: f64,
    /// How far back the shops lie behind a row of columns, if there is one.
    pub porch: f64,
}

impl Style {
    /// One that suits the district.
    pub fn new(rng: &mut Rng, district: District) -> Self {
        let (red, green) = match district {
            District::Housing => (0.2, 0.24),
            District::Ministry => (0.02, 0.1),
            District::Monolith => (0.14, 0.12),
            District::Water => (0.06, 0.26),
            District::Garden => (0.05, 0.36),
        };
        let red = if rng.chance(0.42) { red * 2. } else { red * 0.1 };
        let awake = rng.range(0.84, 0.97);
        let mat = rng.pick(&[M::Board, M::Board, M::Cast, M::BoardH]);
        let story = rng.range(3.1, 3.7);
        const ACCENTS: [Paint; 6] = [Paint::Brick, Paint::Brick, Paint::Ochre, Paint::Teal, Paint::Green, Paint::Blue];
        let accent = rng.chance(0.4).then(|| rng.pick(&ACCENTS));
        let glow = if district == District::Monolith { 0.03 } else { 0.004 };
        let office = if district == District::Ministry { 0.42 } else { 0.1 };
        Self { mat, story, bay: None, accent, green, red, glow, office, awake, porch: 0. }
    }

    /// Who is behind the next window: see `pane`.
    pub fn window(&self, rng: &mut Rng) -> i32 {
        let r = rng.unit();
        let red = self.glow + self.red * 0.5;
        if r < self.glow {
            pane::GLOW
        } else if r < red {
            pane::RED
        } else if r < red + self.office {
            pane::OFFICE
        } else if r > self.awake {
            pane::DARK
        } else {
            pane::FLAT
        }
    }

    /// The same where a glowing panel would not fit in: that one becomes a room with red light.
    pub fn window_or_red(&self, rng: &mut Rng) -> i32 {
        match self.window(rng) {
            pane::GLOW => pane::RED,
            kind => kind,
        }
    }

    /// The same where a glowing panel would not fit in: that one becomes a flat.
    pub fn window_or_flat(&self, rng: &mut Rng) -> i32 {
        self.window(rng).max(pane::FLAT)
    }
}
