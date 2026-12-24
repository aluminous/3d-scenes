//! The islands.

use super::*;

/// The planes: those that stand at the terminal, and the round that the others fly.
#[derive(Clone, Debug, Default)]
pub struct Airport {
    /// x, z, direction, kind, size
    pub parked: Vec<([f64; 4], u8, f64)>,
    pub path: Path,
    /// time at which a plane passes each point of the path
    pub time: Vec<f64>,
}

pub struct Islands {
    facts: Facts,
}
impl Islands {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let _ = (rng, tuned);
        Self { facts: Facts::default() }
    }
}
impl Place for Islands {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn dens(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
}

/// Colours of parked cars.
pub const LOT: [Rgb; 7] = [
    [236.0, 238.0, 240.0],
    [210.0, 214.0, 216.0],
    [52.0, 58.0, 66.0],
    [150.0, 156.0, 162.0],
    [178.0, 44.0, 38.0],
    [40.0, 86.0, 152.0],
    [226.0, 182.0, 60.0],
];
/// Parasols and people along a beach, where `ok`, about `gap` metres apart (11 as a rule).
pub fn beach_life(city: &mut City, cx: &Ctx, shore: &Shore, ok: &dyn Fn(f64, f64) -> bool, gap: f64) {
    let _ = (city, cx, shore, ok, gap);
    unported!("beachLife")
}
