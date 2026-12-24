//! What the simulation has to know about each vehicle: how much room it needs, how it drives and where people sit.

use crate::kinds::Kind;

#[derive(Clone, Copy, Debug)]
pub struct Vehicle {
    pub kind: Kind,
    /// How common it is.
    pub share: f64,
    pub length: f64,
    pub width: f64,
    pub wheelbase: f64,
    /// Meters a second on an empty road, and how fast it gets there.
    pub speed: f64,
    pub acc: f64,
    /// How far the nose goes down when braking.
    pub dip: f64,
    /// Where the driver sits: to the left, up, ahead.
    pub seat: [f64; 3],
    /// Whether somebody may ride along in front.
    pub company: bool,
}

const fn row(
    kind: Kind,
    share: f64,
    [length, width, wheelbase]: [f64; 3],
    [speed, acc, dip]: [f64; 3],
    seat: [f64; 3],
    company: bool,
) -> Vehicle {
    Vehicle { kind, share, length, width, wheelbase, speed, acc, dip, seat, company }
}

/// Buses come last: whoever picks from the list can leave them out.
#[rustfmt::skip]
pub const FLEET: [Vehicle; 8] = [
    row(Kind::Saloon, 22., [4.44, 1.70, 2.60], [11.8, 1.7, 0.0075], [0.36, 0.035, -0.22], true),
    row(Kind::Hatch, 24., [3.70, 1.60, 2.35], [11.6, 1.6, 0.0080], [0.34, 0.035, -0.26], true),
    row(Kind::Estate, 13., [4.56, 1.70, 2.70], [11.4, 1.6, 0.0070], [0.36, 0.045, -0.18], true),
    row(Kind::Coupe, 8., [4.36, 1.68, 2.50], [12.6, 2.1, 0.0060], [0.35, -0.035, -0.40], true),
    row(Kind::Van, 10., [4.50, 1.76, 2.80], [11.0, 1.4, 0.0070], [0.42, 0.40, 0.92], false),
    row(Kind::Taxi, 9., [4.44, 1.70, 2.60], [12.0, 1.9, 0.0075], [0.36, 0.035, -0.22], false),
    row(Kind::Lorry, 5., [6.2, 2.12, 3.8], [10.2, 1.0, 0.0040], [0.50, 0.59, 1.62], false),
    row(Kind::Bus, 9., [bus::LENGTH, bus::WIDTH, 5.6], [10.4, 1.05, 0.0030], [0.62, bus::LOW + 0.10, 3.55], false),
];

pub const BIKE: Vehicle = row(Kind::Bike, 1., [1.8, 0.62, 1.05], [5., 0.75, 0.], [0.; 3], false);

/// What stands parked along the street.
pub const PARKED: [Kind; 9] = [
    Kind::Saloon,
    Kind::Hatch,
    Kind::Hatch,
    Kind::Estate,
    Kind::Coupe,
    Kind::Saloon,
    Kind::Van,
    Kind::Hatch,
    Kind::Estate,
];

pub mod bus {
    pub const LENGTH: f64 = 9.4;
    pub const WIDTH: f64 = 2.46;
    /// Height of the two floors.
    pub const LOW: f64 = 0.50;
    pub const TOP: f64 = 2.42;
    pub const WHEELS: [f64; 2] = [2.7, -2.9];
    /// How far ahead of the middle the door is.
    pub const DOOR: f64 = LENGTH / 2. - 1.1;

    /// Where the seats are: to the left, up, ahead.
    pub fn seats() -> Vec<[f64; 3]> {
        let mut all = Vec::new();
        for i in 0..9 {
            for x in [0.98f64, 0.56, -0.56, -0.98] {
                let z = -3.95 + f64::from(i) * 0.82;
                let over_wheel = x.abs() > 0.7 && WHEELS.iter().any(|w| (z - w).abs() < 0.80);
                let by_the_stairs = z > 1.2 && x < 0.;
                if z < 2.1 && !by_the_stairs && !over_wheel {
                    all.push([x, LOW, z]);
                }
                if z < 3.4 {
                    all.push([x, TOP, z + 0.25]);
                }
            }
        }
        all
    }
}
