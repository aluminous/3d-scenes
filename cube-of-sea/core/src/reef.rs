//! Stand-in until the real one is ported.

use std::rc::Rc;

use crate::Quality;
use crate::terrain::{Baked, Spot};
use crate::work::Job;
use crate::world::Life;

pub fn height(x: f64, z: f64) -> f64 {
    crate::sand::height(x, z)
}
pub fn relief(x: f64, z: f64, h: f64, slope: f64) -> f64 {
    crate::sand::relief(x, z, h, slope)
}
pub fn tint(_x: f64, _z: f64, _spot: &Spot) -> [f64; 4] {
    [0.0; 4]
}
pub fn fill(_ground: Rc<Baked>, _quality: Quality) -> Job<Box<dyn Life>> {
    todo!()
}
