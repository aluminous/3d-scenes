//! Traffic.
//!
//! Every vehicle follows the one ahead of it. Before a junction it asks for its turn: that needs a green light, a path
//! that nobody else is using, a crossing without people on it, and room to leave on the other side. Nothing ever
//! appears or disappears in view.

use crate::prelude::*;
use crate::roads::*;

/// Length, pull and pace of cars, vans, buses and lorries.
pub const VEHICLE: [P3; 4] = [[5.4, 2.3, 1.0], [6.4, 1.9, 0.94], [13.2, 1.25, 0.86], [10.0, 1.35, 0.86]];
/// Length of one step of the simulation, in seconds.
pub const TICK: f64 = 0.1;

#[derive(Clone, Debug, Default)]
pub struct Traffic {
    /// number of vehicles
    pub n: usize,
    pub kind: Vec<u8>,
    /// length
    pub l: Vec<f32>,
    pub v: Vec<f32>,
    /// the track it is on, and how far along
    pub tr: Vec<i32>,
    pub s: Vec<f32>,
    pub brake: Vec<u8>,
    /// -1 left, 1 right
    pub blink: Vec<i8>,
    pub wait: Vec<f32>,
    /// for each cell of the zebra crossings: how many vehicles and how many people hold it
    pub cell_car: Vec<u8>,
    pub cell_ped: Vec<u8>,
    /// for each zebra crossing: when somebody last wanted to walk, and when a vehicle last insisted on going first
    pub want: Vec<f32>,
    pub held: Vec<f32>,
    /// for each junction, the lights of the main road and the side road: 2 green, 1 amber, 0 red
    pub sig: Vec<u8>,
    /// time of the last step
    pub time: f64,
    /// the share of the current step that has passed, and the time shown
    pub f: f64,
    pub now: f64,
}

impl Traffic {
    /// `share` is the part of the usual traffic.
    pub fn new(city: &City, net: &RoadNet, share: f64, seed: f64) -> Self {
        let _ = (city, net, share, seed);
        unported!("makeTraffic", Self::default())
    }
    /// Lets `dt` seconds pass.
    pub fn step(&mut self, net: &RoadNet, dt: f64) {
        let _ = (net, dt);
    }
    /// Point and direction on the path of vehicle c, `back` metres behind its front bumper: x, y, z, direction x and z.
    pub fn at(&self, net: &RoadNet, c: usize, back: f64) -> [f64; 5] {
        let _ = (net, c, back);
        [0.0; 5]
    }
}
