//! The places one can look from.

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
}

impl Place {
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
        noon: 320.,
        hour: 16.5,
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
        ..ANY
    },
    Place {
        name: "Smoking crests",
        at: [6287.5, 3848.5],
        up: 3.,
        to: 0.,
        pitch: -4.,
        view: 46.,
        noon: 95.,
        smoke: 1.4,
        ..ANY
    },
    Place {
        name: "Crescent ridges",
        land: Which::Pan,
        at: [1040., 990.],
        up: 66.,
        to: 319.,
        pitch: -14.,
        view: 46.,
        noon: 333.,
        page: [6., 5.],
        hour: 16.9,
        ..ANY
    },
    Place {
        name: "Along the crest",
        at: [6107.75, 3945.],
        up: 1.8,
        to: -36.,
        pitch: -3.,
        view: 60.,
        noon: 60.,
        hour: 16.9,
        ..ANY
    },
    Place {
        name: "Ripple field",
        at: [6130.5, 3914.75],
        up: 0.55,
        to: 20.,
        pitch: -9.,
        view: 56.,
        noon: 190.,
        ripples: [0.13, 1.8],
        page: [0.1, 3.],
        hour: 16.7,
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
        noon: 277.,
        page: [1., 6.],
        hour: 16.3,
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
        hour: 16.4,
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
        noon: 265.,
        page: [0.3, 8.],
        hour: 15.6,
        ..ANY
    },
];
