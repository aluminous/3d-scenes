//! Tabletop city: the generator.
//!
//! `world::World::build` makes a place: geometry, trees, streets, views. From its streets come the road network
//! (`roads`), the traffic (`traffic`), the paths people walk along (`walks`) and the people (`people`).
//! There is no graphics code here, only numbers.
//!
//! Where to look:
//! - what everything else is made with: `math`, `random`, `plan` (polygons), `path` (long lines), `field` (rasters),
//!   `shore`, `cells` and `nearby` (what lies near a spot), `mat` (surfaces), `builder` and `shapes` (triangles),
//!   `draw` (shapes that are drawn many times)
//! - what a place is, and what is made of it: `place`, `grid`, `city`
//! - the steps that lay out a place, in their order: `lay`, `town`, `terrain`, `lines`, `streets`, `waterfront`,
//!   `blocks` with `buildings` and `landmarks`, `wild`
//! - what sets one place apart from another: `places`, and `river` for the river city, which has steps of its own
//! - what follows from streets and houses: `roads`, `walks`, `street`, `land`, `leaves`, `traffic`, `vehicles`,
//!   `people`, `ships`, `actors`

pub mod actors;
pub mod blocks;
pub mod builder;
pub mod buildings;
pub mod cells;
pub mod city;
pub mod draw;
pub mod earcut;
pub mod field;
pub mod grid;
pub mod land;
pub mod landmarks;
pub mod lay;
pub mod leaves;
pub mod lines;
pub mod mat;
pub mod math;
pub mod nearby;
pub mod path;
pub mod people;
pub mod place;
pub mod places;
pub mod plan;
pub mod probe;
pub mod random;
pub mod river;
pub mod roads;
pub mod shapes;
pub mod ships;
pub mod shore;
pub mod street;
pub mod streets;
pub mod terrain;
pub mod town;
pub mod traffic;
pub mod vehicles;
pub mod walks;
pub mod waterfront;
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
    pub use crate::nearby::*;
    pub use crate::path::*;
    pub use crate::place::*;
    pub use crate::plan::*;
    pub use crate::random::*;
    pub use crate::shapes::*;
    pub use crate::shore::*;
    pub use crate::step;
    pub use std::rc::Rc;
}
