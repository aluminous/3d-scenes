//! The mountains.

use super::*;

pub struct Mountains {
    facts: Facts,
}
impl Mountains {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let _ = (rng, tuned);
        Self { facts: Facts::default() }
    }
}
impl Place for Mountains {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn dens(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
}
