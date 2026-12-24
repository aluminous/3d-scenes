//! A level street: lanes and cycle tracks, and along each curb parking or a bus stop.

use super::laid;
use crate::builder::{Builder, M};
use crate::city::site::Site;
use crate::math::round;
use crate::path::bus_stop;

/// How far from the center line the lanes and cycle tracks end and the parking begins, and where that ends.
const TRACK: f64 = 5.34;
const CURB: f64 = 8.;
const PIECE: f64 = 8.;

pub fn level(b: &mut Builder, site: &Site) {
    let sides = [1., -1.].map(|side| (side, [-1, 0, 1].map(|k| bus_stop(site.i + k, side))));
    for k in 0..8 {
        let from = site.z0 + f64::from(k) * PIECE;
        let z = [from, from + PIECE];
        piece(b, site, [-TRACK, TRACK], z, laid::SLABS);
        for (side, stops) in &sides {
            let o = if *side > 0. { [TRACK, CURB] } else { [-CURB, -TRACK] };
            piece(b, site, o, z, along_the_curb(from + PIECE / 2., *side, stops));
        }
    }
    b.tone = laid::SLABS;
}

fn piece(b: &mut Builder, site: &Site, o: [f64; 2], z: [f64; 2], tone: i32) {
    b.tone = tone;
    b.quad(site.patch(o, [0.; 2], z), site.paving(o, z, M::Asphalt, 0.5));
}

/// The tone of the piece at `z`. In a bus stop it is 200 plus the number of pieces past the stop, the way the bus goes.
fn along_the_curb(z: f64, side: f64, stops: &[Option<f64>]) -> i32 {
    let past = |stop: &f64| round(-side * (z - stop) / PIECE) as i32;
    let mut here = stops.iter().flatten().map(past).filter(|past| (-2..=1).contains(past));
    here.next_back().map_or(laid::SLABS, |past| 200 + past)
}
