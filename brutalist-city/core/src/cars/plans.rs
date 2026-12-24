//! What each car looks like.
//!
//! A new car needs a name in `Kind` (kinds.rs), a line in `FLEET` (fleet.rs) that says how long and wide it is, a plan here,
//! and its name beside those of the other cars in props.rs. Nothing else has to know about it.
//!
//! All lengths are in meters; places along the car are counted from its middle, ahead is above zero.

use crate::kinds::Kind;

/// How a car looks.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub body: Body,
    /// Radius of the wheels.
    pub wheel: f64,
    /// Where the front wheels are. The back ones follow at the distance that `FLEET` gives.
    pub front_axle: f64,
    /// Height of the waist, the edge below the windows, along the car: [ahead, up] from the tail to the nose.
    pub waist: &'static [[f64; 2]],
    /// How far nose and tail lean in, up to the waist.
    pub lean: f64,
    pub cabin: Cabin,
    /// The side windows, each as shares of the way from the front of the cabin to the back.
    pub windows: &'static [[f64; 2]],
    /// Where the gaps beside the doors are, from the front to the back.
    pub gaps: &'static [f64],
    pub face: Face,
    /// Width of the lamps at the back.
    pub tail_lamps: f64,
    pub trim: Trim,
    /// Where the back seat is, if there is one.
    pub back_seat: Option<f64>,
    /// Whether it is a taxi, with a sign on the roof.
    pub taxi: bool,
}

/// What sort of body it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// With a trunk of its own.
    Saloon,
    /// The space for the luggage is behind the back seat, under the same roof.
    Hatchback,
    /// Tall and flat, with doors at the back and the name of a shop on its sides.
    Van,
}

/// The part with the windows, on top of the body.
#[derive(Clone, Copy, Debug)]
pub struct Cabin {
    pub windscreen: Screen,
    pub back_window: Screen,
    pub height: f64,
    /// Half the width of the roof.
    pub roof: f64,
}

/// How far ahead the lower and the upper edge of a window are.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub foot: f64,
    pub top: f64,
}

/// What is at the front: see ends.rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// Two round lamps on either side, in a grille that goes all across.
    TwinLamps,
    /// Square lamps beside the grille.
    SquareLamps,
    /// One round lamp on either side, in a grille that goes all across.
    RoundLamps,
    /// Round lamps low down, a small grille between them.
    Van,
}

/// What bumpers, window frames, handles and mirrors are made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trim {
    Chrome,
    Black,
}

pub fn plan(kind: Kind) -> &'static Plan {
    match kind {
        Kind::Saloon => &SALOON,
        Kind::Estate => &ESTATE,
        Kind::Hatch => &HATCH,
        Kind::Coupe => &COUPE,
        Kind::Van => &VAN,
        Kind::Taxi => &TAXI,
        _ => panic!("{kind:?} is not a car"),
    }
}

const SALOON: Plan = Plan {
    body: Body::Saloon,
    wheel: 0.31,
    front_axle: 1.35,
    waist: &[[-2.22, 0.845], [-2.05, 0.905], [-1.2, 0.930], [0.80, 0.915], [1.95, 0.845], [2.22, 0.800]],
    lean: 0.07,
    cabin: Cabin {
        windscreen: Screen { foot: 0.92, top: 0.30 },
        back_window: Screen { foot: -1.38, top: -0.92 },
        height: 1.41,
        roof: 0.575,
    },
    windows: &[[0.055, 0.455], [0.505, 0.895]],
    gaps: &[0.74, -0.18, -1.02],
    face: Face::TwinLamps,
    tail_lamps: 0.36,
    trim: Trim::Chrome,
    back_seat: Some(-0.86),
    taxi: false,
};

const TAXI: Plan = Plan { taxi: true, ..SALOON };

const ESTATE: Plan = Plan {
    body: Body::Hatchback,
    wheel: 0.31,
    front_axle: 1.40,
    waist: &[[-2.28, 0.885], [-2.20, 0.930], [-1.2, 0.935], [0.80, 0.915], [2.0, 0.845], [2.28, 0.800]],
    lean: 0.07,
    cabin: Cabin {
        windscreen: Screen { foot: 0.96, top: 0.36 },
        back_window: Screen { foot: -2.20, top: -1.98 },
        height: 1.44,
        roof: 0.600,
    },
    windows: &[[0.045, 0.325], [0.360, 0.625], [0.665, 0.950]],
    gaps: &[0.78, -0.14, -0.98],
    face: Face::SquareLamps,
    tail_lamps: 0.36,
    trim: Trim::Chrome,
    back_seat: Some(-1.00),
    taxi: false,
};

const HATCH: Plan = Plan {
    body: Body::Hatchback,
    wheel: 0.29,
    front_axle: 1.20,
    waist: &[[-1.85, 0.820], [-1.76, 0.905], [0.72, 0.895], [1.60, 0.815], [1.85, 0.755]],
    lean: 0.07,
    cabin: Cabin {
        windscreen: Screen { foot: 0.84, top: 0.30 },
        back_window: Screen { foot: -1.66, top: -1.18 },
        height: 1.41,
        roof: 0.550,
    },
    windows: &[[0.055, 0.505], [0.555, 0.905]],
    gaps: &[0.62, -0.42],
    face: Face::RoundLamps,
    tail_lamps: 0.30,
    trim: Trim::Black,
    back_seat: Some(-0.94),
    taxi: false,
};

const COUPE: Plan = Plan {
    body: Body::Saloon,
    wheel: 0.31,
    front_axle: 1.30,
    waist: &[[-2.18, 0.790], [-2.05, 0.850], [-1.2, 0.885], [0.70, 0.865], [1.85, 0.770], [2.18, 0.715]],
    lean: 0.07,
    cabin: Cabin {
        windscreen: Screen { foot: 0.74, top: 0.08 },
        back_window: Screen { foot: -1.62, top: -0.78 },
        height: 1.325,
        roof: 0.535,
    },
    windows: &[[0.060, 0.565], [0.615, 0.870]],
    gaps: &[0.56, -0.60],
    face: Face::TwinLamps,
    tail_lamps: 0.36,
    trim: Trim::Chrome,
    back_seat: Some(-1.06),
    taxi: false,
};

const VAN: Plan = Plan {
    body: Body::Van,
    wheel: 0.32,
    front_axle: 1.45,
    waist: &[[-2.25, 1.050], [-2.15, 1.070], [2.05, 1.070], [2.25, 1.020]],
    lean: 0.03,
    cabin: Cabin {
        windscreen: Screen { foot: 2.10, top: 1.70 },
        back_window: Screen { foot: -2.19, top: -2.10 },
        height: 2.02,
        roof: 0.735,
    },
    windows: &[[0.018, 0.235]],
    gaps: &[1.72, 0.72, -0.62],
    face: Face::Van,
    tail_lamps: 0.12,
    trim: Trim::Black,
    back_seat: None,
    taxi: false,
};
