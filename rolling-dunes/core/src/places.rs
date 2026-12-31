//! The places one can look from.

use crate::film::turned;
use crate::land::Land;
use crate::lens::over_grains;

/// A landscape and its finer parts (`grow`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    /// The sand sea, finer round a long crest, and before a star dune.
    Crest,
    Star,
    /// Crescents in long rows, one behind the other.
    Pan,
    /// The same land, finer where the walls of its tableland end (`lookouts.rs`).
    Rocks,
}

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub name: &'static str,
    pub land: Which,
    /// Where the viewer stands, in meters from the corner of the land, and how high above the ground.
    pub at: [f32; 2],
    pub up: f32,
    /// One stands on a rock there, not on the sand.
    pub on_rock: bool,
    /// Here the eye is as high as the grains need it (`Place::high`), and not `up`.
    pub grains: bool,
    /// The way we look, in degrees from x toward y, and up.
    pub to: f32,
    pub pitch: f32,
    /// The angle that the longer side of the picture takes, in degrees.
    pub view: f32,
    /// Where the sun stands at noon, in degrees like `to`. It sets a little more than 90 degrees to the right of that.
    pub noon: f32,
    /// The hour that suits it best.
    pub hour: f32,
    /// Meters from crest to crest of the ripples, and how high they are against 4 % of that.
    pub ripples: [f32; 2],
    /// Dust, against what is usual for the height of the sun.
    pub dust: f32,
    /// How far a page of the home screen moves us sideways, in meters, and turns us, in degrees.
    pub page: [f32; 2],
    /// How much sand blows off the crests, against what the wind does elsewhere.
    pub smoke: f32,
    /// Here one flies from place to place (`flights.rs`).
    pub flies: bool,
    /// Where sand slides down a slip face (`slides.rs`): a point of the edge above it; which way it sinks, in degrees; and how
    /// many seconds pass from one slide to the next, or so.
    pub slides: Option<([f32; 2], f32, f32)>,
    /// Other ways to look, for hours at which the light is better there (`day.rs`): from so many meters ahead and to the right,
    /// and turned by so many degrees.
    pub others: &'static [([f32; 2], f32)],
    /// This is one of them, and the place is known for the view from here, that way.
    pub known: Option<([f32; 2], f32)>,
}

impl Place {
    /// The same place seen from so many meters ahead and to the right, and turned by so many degrees.
    pub fn elsewhere(&self, (by, turn): ([f32; 2], f32)) -> Self {
        let by = turned(by, self.to);
        let at = [0, 1].map(|k| self.at[k] + by[k]);
        Self { at, to: self.to + turn, known: Some((self.at, self.to)), ..*self }
    }

    /// The same view, turned by so many degrees more.
    pub fn turned(&self, by: f32) -> Self {
        let first = self.as_known();
        Self { to: self.to + by, known: Some((first.at, first.to)), ..*self }
    }

    /// The same place as it is known.
    pub fn as_known(&self) -> Self {
        let (at, to) = self.known.unwrap_or((self.at, self.to));
        Self { at, to, known: None, ..*self }
    }

    /// How high the eye is above the ground at the viewpoint, in a picture of this size.
    pub fn high(&self, size: [f32; 2]) -> f32 {
        if self.grains {
            over_grains(self.pitch, self.view, size)
        } else {
            self.up
        }
    }

    /// The height of what one stands on at the viewpoint. `land`: with its rocks, or a place on one of them is not known yet.
    pub fn foot(&self, land: &Land) -> f64 {
        let at = self.at.map(f64::from);
        if self.on_rock {
            land.exact_floor(at)
        } else {
            land.exact(at)
        }
    }
}

const ANY: Place = Place {
    name: "",
    land: Which::Crest,
    at: [0.; 2],
    up: 2.,
    on_rock: false,
    grains: false,
    to: 0.,
    pitch: 0.,
    view: 50.,
    noon: 270.,
    hour: 17.,
    ripples: [0.12, 1.5],
    dust: 1.,
    page: [2., 5.],
    smoke: 1.,
    flies: false,
    slides: None,
    others: &[],
    known: None,
};

/// All the way round, where nothing is in front of one that has to be seen.
const ROUND: &[([f32; 2], f32)] = &{
    let mut all = [([0.; 2], 0.); 23];
    let mut k = 0;
    while k < all.len() {
        all[k].1 = 15. * (k + 1) as f32;
        k += 1;
    }
    all
};

pub static PLACES: [Place; 11] = [
    Place {
        name: "The great dune",
        land: Which::Star,
        at: [1495., 518.],
        up: 2.5,
        to: 298.,
        pitch: 0.,
        view: 46.,
        noon: 14.,
        hour: 16.9,
        // a little to the right, where the sun sets behind its flank, and from its far side, where it comes up behind it
        others: &[
            ([0.; 2], -10.),
            ([0.; 2], -16.),
            ([927., 374.], 131.),
            ([927., 374.], 138.),
            ([927., 374.], 145.),
            ([927., 374.], 152.),
            ([927., 374.], 159.),
        ],
        ..ANY
    },
    Place {
        name: "Sun over the erg",
        at: [6188., 3878.],
        up: 4.,
        to: 235.,
        pitch: -3.,
        view: 50.,
        noon: 320.,
        hour: 17.3,
        others: ROUND,
        ..ANY
    },
    Place {
        name: "Smoking crests",
        at: [6287.5, 3848.5],
        up: 3.,
        to: 0.,
        pitch: -4.,
        view: 46.,
        noon: 83.,
        smoke: 1.4,
        others: ROUND,
        ..ANY
    },
    Place {
        name: "Crescent ridges",
        land: Which::Pan,
        at: [1040., 990.],
        up: 66.,
        to: 319.,
        pitch: -11.,
        view: 46.,
        noon: 45.,
        page: [6., 5.],
        hour: 17.2,
        // where the rows go on, and not where walls stand before us
        others: &[([0.; 2], -15.), ([0.; 2], 165.), ([0.; 2], 180.), ([0.; 2], 195.)],
        ..ANY
    },
    Place {
        name: "Along the crest",
        at: [6107.75, 3945.],
        up: 1.8,
        to: -36.,
        pitch: -3.,
        view: 60.,
        noon: 55.,
        hour: 16.9,
        others: ROUND,
        ..ANY
    },
    Place {
        name: "Ripple field",
        at: [6130.5, 3914.75],
        up: 0.55,
        to: 46.,
        pitch: -9.,
        view: 56.,
        noon: 130.,
        ripples: [0.13, 1.8],
        page: [0.1, 3.],
        hour: 16.7,
        others: ROUND,
        ..ANY
    },
    Place {
        name: "Slip face",
        land: Which::Pan,
        at: [640., 1148.],
        up: 1.7,
        to: 245.,
        pitch: 10.,
        view: 50.,
        noon: 250.,
        page: [0.5, 4.],
        slides: Some(([623., 1119.5], 90., 9.)),
        hour: 16.8,
        ..ANY
    },
    Place {
        name: "Grains",
        at: [6098.5, 3939.25],
        up: 0.03,
        grains: true,
        to: 40.,
        pitch: -21.,
        view: 30.,
        noon: 120.,
        page: [0.01, 2.],
        hour: 16.8,
        ..ANY
    },
    Place {
        name: "Fallen rocks",
        land: Which::Rocks,
        at: [360., 1870.],
        up: 1.5,
        to: 10.,
        pitch: 4.,
        view: 56.,
        noon: 289.,
        page: [1., 6.],
        hour: 16.9,
        ..ANY
    },
    Place {
        name: "Endless flight",
        // where the first one begins. Where they go is found out on the way
        at: [6284., 3852.],
        up: 10.,
        to: 180.,
        pitch: -7.,
        view: 60.,
        noon: 320.,
        hour: 17.,
        page: [0., 8.],
        flies: true,
        ..ANY
    },
    Place {
        name: "View from the rocks",
        land: Which::Rocks,
        at: [388., 1887.],
        up: 1.7,
        on_rock: true,
        to: 210.,
        pitch: -11.,
        view: 74.,
        noon: 295.,
        page: [0.3, 8.],
        hour: 17.,
        ..ANY
    },
];
