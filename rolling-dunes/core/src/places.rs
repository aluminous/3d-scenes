//! The places one can look from.

/// A landscape and its finer parts (`grow`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    Erg,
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
    land: Which::Erg,
    at: [0.; 2],
    up: 2.,
    to: 0.,
    pitch: 0.,
    view: 50.,
    noon: 270.,
    ripples: [0.12, 1.],
    smallest: 0.03,
    dust: 1.,
    focus: [0.; 2],
    page: [2., 5.],
    smoke: 1.,
};

pub static PLACES: [Place; 8] = [
    Place { name: "The great dune", at: [2790., 1090.], up: 6., to: 168., pitch: 2., view: 46., noon: 250., ..ANY },
    Place { name: "Sun over the erg", at: [2010., 1640.], up: 8., to: 215., pitch: -1., view: 50., noon: 125., ..ANY },
    Place { name: "Smoking crests", at: [2330., 1190.], up: 3., to: 130., pitch: 4., view: 44., noon: 40., ..ANY },
    Place { name: "Barchans", land: Which::Pan, at: [900., 700.], up: 45., to: 100., pitch: -8., view: 50., noon: 190., ..ANY },
    Place { name: "Along the crest", at: [2185., 1330.], up: 1.7, to: 300., pitch: -6., view: 62., noon: 210., ..ANY },
    Place { name: "Ripple field", at: [2170., 1240.], up: 0.55, to: 120., pitch: -10., view: 56., noon: 30., ripples: [0.13, 1.2], smallest: 0.012, ..ANY },
    Place { name: "Slip face", at: [2300., 1330.], up: 1.6, to: 190., pitch: 8., view: 60., noon: 300., ..ANY },
    Place { name: "Grains", at: [2170., 1240.], up: 0.07, to: 120., pitch: -14., view: 40., noon: 30., smallest: 0.002, focus: [0.22, 0.02], page: [0.01, 2.], ..ANY },
];
