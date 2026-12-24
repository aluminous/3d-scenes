//! What stands on the pavements, along the curb and over it.

mod curb;
mod footbridge;
mod lamps;
mod shelter;
mod trees;
mod walkway;

pub use lamps::{Bulb, lamp};

use super::site::Site;
use crate::builder::Builder;
use crate::math::{PI, Rng};
use crate::path::{Crossing, District, L, Place, bridged, bus_stop, cross_at, crossing, district, legs, place};

/// The pavements of a chunk, and what they have to keep clear of.
struct Street<'a> {
    site: &'a Site,
    district: District,
    place: Place,
    crossing: Option<Crossing>,
}

/// Verges, trees and bus stops come in bays of this length.
const BAY: f64 = 8.;
const BAYS: i32 = 8;

pub fn street(b: &mut Builder, rng: &mut Rng, site: &Site) {
    let i = site.i;
    let street = Street { site, district: district(i), place: place(i), crossing: crossing(i) };
    street.lamps(b, rng);
    for side in [-1., 1.] {
        match street.place {
            Place::Street => {
                street.verge(b, rng, side);
                street.parked_cars(b, rng, side);
            }
            Place::Canal => street.boats(b, rng, side),
            Place::Garden | Place::Hall => {}
        }
        street.trees(b, rng, side);
    }
    if bridged(i) {
        street.footbridge(b, rng);
    }
    street.raised_walkway(b, rng);
}

impl Street<'_> {
    /// How high the pavement lies.
    fn pavement(&self) -> f64 {
        match self.place {
            Place::Canal => 0.15,
            Place::Garden => 0.1,
            Place::Street | Place::Hall => 0.16,
        }
    }

    /// Lets `b` work on the pavement `o` meters from the center line, until its `pop`. Whichever side that is, x points
    /// at the middle of the avenue.
    fn stand(&self, b: &mut Builder, o: f64, z: f64) {
        self.site.stand(b, [o, self.pavement(), z], if o > 0. { PI } else { 0. });
    }

    /// The middle of a bay.
    fn bay(&self, k: i32) -> f64 {
        self.site.z0 + (f64::from(k) + 0.5) * BAY
    }

    /// How far it is from here to the middle of the chunk, where the crossing structures stand.
    fn past_middle(&self, z: f64) -> f64 {
        z - self.site.z0 - L / 2.
    }

    /// Whether the legs of a structure over the avenue leave at least `room` here.
    fn clear_of_legs(&self, z: f64, room: f64) -> bool {
        self.crossing.and_then(legs).is_none_or(|legs| self.past_middle(z).abs() > legs + room)
    }

    /// Whether people cross the road here or within `more` meters.
    fn on_zebra(&self, z: f64, more: f64) -> bool {
        let here = |middle: f64| (z - middle).abs() < 8. + more;
        self.place == Place::Street && cross_at((z / 128.).floor() as i32).is_some_and(here)
    }

    /// The bay with the bus stop, if there is one on this side, and where in it the bus stops.
    fn bus_bay(&self, side: f64) -> Option<(i32, f64)> {
        bus_stop(self.site.i, side).map(|z| (((z - self.site.z0) / BAY).floor() as i32, z))
    }
}
