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
    ripples: [0.12, 1.5],
    smallest: 0.03,
    dust: 1.,
    focus: [0.; 2],
    page: [2., 5.],
    smoke: 1.,
};

pub static PLACES: [Place; 8] = [
    Place { name: "The great dune", land: Which::Star, at: [1180., 536.], up: 4., to: 200., pitch: -1., view: 46., noon: 310., ..ANY },
    Place { name: "Sun over the erg", land: Which::Top, at: [1768., 1684.], up: 4., to: 25., pitch: -3., view: 50., noon: 110., ..ANY },
    Place { name: "Smoking crests", land: Which::Top, at: [1768., 1684.], up: 4., to: 110., pitch: -3., view: 44., noon: 200., ..ANY },
    Place { name: "Barchans", land: Which::Pan, at: [900., 700.], up: 45., to: 100., pitch: -8., view: 50., noon: 190., ..ANY },
    Place { name: "Along the crest", at: [2235.75, 1242.4], up: 1.7, to: 114., pitch: -6., view: 60., noon: 174., ..ANY },
    Place { name: "Ripple field", at: [2170., 1240.], up: 0.55, to: 120., pitch: -10., view: 56., noon: 30., ripples: [0.13, 1.8], smallest: 0.012, ..ANY },
    Place { name: "Slip face", at: [2300., 1330.], up: 1.6, to: 190., pitch: 8., view: 60., noon: 300., ..ANY },
    Place { name: "Grains", at: [2170., 1240.], up: 0.07, to: 120., pitch: -14., view: 40., noon: 30., smallest: 0.002, focus: [0.22, 0.02], page: [0.01, 2.], ..ANY },
];
