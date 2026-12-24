//! Tabletop city: the generator.
//!
//! `world::World::build` makes a place: geometry, trees, streets, views. From its streets come the road network
//! (`roads`), the traffic (`traffic`), the paths people walk along (`walks`) and the people (`people`).
//! There is no graphics code here, only numbers.

pub mod actors;
pub mod blocks;
pub mod builder;
pub mod buildings;
pub mod city;
pub mod draw;
pub mod earcut;
pub mod field;
pub mod grid;
pub mod ground;
pub mod land;
pub mod landmarks;
pub mod lay;
pub mod leaves;
pub mod lines;
pub mod mat;
pub mod math;
pub mod parts;
pub mod path;
pub mod people;
pub mod place;
pub mod places;
pub mod probe;
pub mod river;
pub mod roads;
#[cfg(feature = "tools")]
pub mod same_maths;
pub mod ships;
pub mod street;
pub mod streets;
pub mod traffic;
pub mod vehicles;
pub mod walks;
pub mod wild;
pub mod world;

#[cfg(feature = "tools")]
pub mod cases;
#[cfg(feature = "tools")]
pub mod check;

/// What nearly every builder needs.
pub mod prelude {
    pub use crate::builder::*;
    pub use crate::city::*;
    pub use crate::field::*;
    pub use crate::grid::*;
    pub use crate::mat::*;
    pub use crate::math::*;
    pub use crate::parts::*;
    pub use crate::path::*;
    pub use crate::place::*;
    pub use crate::{step, unported};
    pub use std::rc::Rc;
}
