//! The buildings along the avenue.

mod cantilever;
mod coffered;
mod details;
mod drums;
mod finned;
mod monolith;
mod plaza;
mod pods;
mod slab;
mod ziggurat;

use super::style::Style;
use crate::builder::Builder;
use crate::math::{Rng, hash};
use crate::path::District;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Building {
    /// Rooms that hang on a plain wall.
    Pods,
    /// Masses stacked so that every other one juts far out.
    Cantilever,
    /// A finned body on a colonnade, a heavy attic and a blind stair tower.
    Finned,
    /// A grid of sun-breakers on a colonnade.
    Coffered,
    /// Blind ribbed towers with a few huge glowing openings.
    Monolith,
    /// Stepped housing that recedes from the street or leans over it.
    Ziggurat,
    /// A tall slab with a detached stair tower and bridges between them.
    Slab,
    /// Round towers with a balcony all round on every floor.
    Drums,
    /// Open ground with a monument.
    Plaza,
}

/// The ground a building stands on. x runs along the street, z out towards it and y up; the front edge is at z = 0.
#[derive(Clone, Copy, Debug)]
pub struct Lot {
    pub w: f64,
    pub d: f64,
    /// Whether it lies well back from the street, so that there is room for upper floors to jut out.
    pub set_back: bool,
}

impl Building {
    /// What is built in a district, the common ones several times.
    fn choice(district: District) -> &'static [Building] {
        use Building::*;
        match district {
            District::Housing => &[Pods, Pods, Pods, Slab, Ziggurat, Drums, Plaza, Cantilever],
            District::Ministry => &[Finned, Finned, Coffered, Coffered, Ziggurat, Plaza, Monolith],
            District::Monolith => &[Cantilever, Cantilever, Cantilever, Monolith, Pods, Finned],
            District::Water => &[Ziggurat, Coffered, Drums, Pods, Plaza, Finned],
            District::Garden => &[Monolith, Monolith, Monolith, Cantilever, Plaza, Slab],
        }
    }

    /// The first choice for one side of chunk `i`.
    pub fn at(i: i32, left: bool, district: District) -> Self {
        let choice = Self::choice(district);
        choice[(hash(i * 2 + i32::from(left), 41) * choice.len() as f64) as usize]
    }

    /// Another one that fits the district.
    pub fn instead(self, district: District) -> Self {
        let choice = Self::choice(district);
        let here = choice.iter().position(|&other| other == self).unwrap_or(0);
        choice[(here + 3) % choice.len()]
    }

    /// Tall ones let their neighbors behind them rise higher, too.
    pub fn tall(self) -> bool {
        matches!(self, Building::Pods | Building::Slab | Building::Cantilever | Building::Monolith)
    }

    /// Whether there may be beds along its foot.
    pub fn beds(self) -> bool {
        matches!(self, Building::Cantilever | Building::Monolith | Building::Ziggurat)
    }

    pub fn build(self, b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
        match self {
            Building::Pods => pods::build(b, rng, lot, style),
            Building::Cantilever => cantilever::build(b, rng, lot, style),
            Building::Finned => finned::build(b, rng, lot, style),
            Building::Coffered => coffered::build(b, rng, lot, style),
            Building::Monolith => monolith::build(b, rng, lot, style),
            Building::Ziggurat => ziggurat::build(b, rng, lot, style),
            Building::Slab => slab::build(b, rng, lot, style),
            Building::Drums => drums::build(b, rng, lot, style),
            Building::Plaza => plaza::build(b, rng, lot, style),
        }
    }
}
