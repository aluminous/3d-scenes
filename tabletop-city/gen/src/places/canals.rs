//! The canals.

use super::*;

pub struct Canals {
    facts: Facts,
}
impl Canals {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let _ = (rng, tuned);
        Self { facts: Facts::default() }
    }
}
impl Place for Canals {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn dens(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
}
