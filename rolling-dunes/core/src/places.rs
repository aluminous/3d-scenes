//! The places one can look from.

/// A landscape and its finer parts (`grow`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    /// The sand sea, finer round the long crest, round a high top, and before a star dune.
    Crest,
    Top,
    Star,
    /// Barchans.
    Pan,
}

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub name: &'static str,
    pub land: Which,
    /// Where the viewer stands, in meters from the corner of the land, and how high above the ground.
    pub at: [f32; 2],
    pub up: f32,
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
    /// Smallest cells of the ground, in meters.
    pub smallest: f32,
    /// Dust, against what is usual for the height of the sun.
    pub dust: f32,
    /// How far away things are sharp, or 0 if everything is, and how much the rest is blurred, in parts of the picture.
    pub focus: [f32; 2],
    /// How far a page of the home screen moves us sideways, in meters, and turns us, in degrees.
    pub page: [f32; 2],
    /// How much sand blows off the crests, against what the wind does elsewhere.
    pub smoke: f32,
    /// Whether single grains can be seen to hop, and how often sand slides down by itself, in seconds.
    pub hops: bool,
    pub slides: f32,
}

const ANY: Place = Place {
    name: "",
    land: Which::Crest,
    at: [0.; 2],
    up: 2.,
    to: 0.,
    pitch: 0.,
    view: 50.,
    noon: 270.,
    hour: 17.,
    ripples: [0.12, 1.5],
    smallest: 0.03,
    dust: 1.,
    focus: [0.; 2],
    page: [2., 5.],
    smoke: 1.,
    hops: false,
    slides: 0.,
};

pub static PLACES: [Place; 8] = [
    Place {
        name: "The great dune",
        land: Which::Star,
        at: [1180., 536.],
        up: 4.,
        to: 200.,
        pitch: -1.,
        view: 46.,
        noon: 310.,
        hour: 16.7,
        ..ANY
    },
    Place {
        name: "Sun over the erg",
        land: Which::Top,
        at: [1700., 1700.],
        up: 4.,
        to: 25.,
        pitch: -3.,
        view: 50.,
        noon: 110.,
        hour: 17.3,
        ..ANY
    },
    Place {
        name: "Smoking crests",
        at: [2197.2, 1256.5],
        up: 2.,
        to: 60.,
        pitch: 0.,
        view: 46.,
        noon: 150.,
        smoke: 1.4,
        ..ANY
    },
    Place {
        name: "Barchans",
        land: Which::Pan,
        at: [1000., 1250.],
        up: 80.,
        to: 160.,
        pitch: -15.,
        view: 46.,
        noon: 220.,
        page: [6., 5.],
        hour: 16.6,
        ..ANY
    },
    Place {
        name: "Along the crest",
        at: [2226.1, 1235.7],
        up: 1.7,
        to: 114.,
        pitch: -6.,
        view: 60.,
        noon: 174.,
        hour: 16.9,
        ..ANY
    },
    Place {
        name: "Ripple field",
        at: [2141.4, 1294.],
        up: 0.55,
        to: 20.,
        pitch: -9.,
        view: 56.,
        noon: 190.,
        ripples: [0.13, 1.8],
        page: [0.1, 3.],
        hops: true,
        hour: 16.7,
        ..ANY
    },
    Place {
        name: "Slip face",
        at: [2250., 1248.],
        up: 1.6,
        to: 294.,
        pitch: 5.,
        view: 58.,
        noon: 354.,
        page: [0.5, 4.],
        slides: 7.,
        hour: 16.,
        ..ANY
    },
    Place {
        name: "Grains",
        at: [2221., 1233.7],
        up: 0.05,
        to: 60.,
        pitch: -18.,
        view: 40.,
        noon: 120.,
        smallest: 0.002,
        focus: [0.13, 0.012],
        page: [0.01, 2.],
        hops: true,
        hour: 16.8,
        ..ANY
    },
];
