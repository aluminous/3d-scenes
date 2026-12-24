//! Cars, vans, buses and lorries: their shapes, and which are drawn where.

use crate::draw::*;
use crate::prelude::*;
use crate::roads::RoadNet;
use crate::traffic::Traffic;

/// How many kinds of vehicle there are.
pub const KINDS: usize = 5;

/// Shape of a vehicle; `fine` for close by. Kind 4 is a parked taxi or whatever else is only parked.
pub fn vehicle(kind: usize, fine: bool) -> Buf {
    let _ = (kind, fine);
    unported!("vehicleGeometry", Buf::default())
}
/// Colours of parked cars.
pub const CARS: &[Rgb] = &[];

/// The moving traffic.
pub struct Cars {
    /// for each kind: close by, further away
    pub sets: Vec<Option<Crowd<Thing>>>,
}
impl Cars {
    pub fn new(traffic: &Traffic) -> Self {
        let _ = traffic;
        unported!("drawTraffic", Self { sets: Vec::new() })
    }
    pub fn update(&mut self, net: &RoadNet, traffic: &Traffic, eye: &Eye) {
        let _ = (net, traffic, eye);
    }
}
