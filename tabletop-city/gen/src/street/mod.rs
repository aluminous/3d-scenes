//! What stands along the streets: signals, lamps, benches, cafés, parked cars.

mod draw;
mod furnish;
mod kerbs;
mod lamps;
mod paths;
mod scenes;
mod shapes;
mod site;

use indexmap::IndexMap;

pub use draw::{Furniture, PropSet};
pub use furnish::furnish;
pub use lamps::{lamp_map, LampMap};
pub use scenes::scenes;
pub use shapes::prop;

use crate::people::Folk;
use crate::prelude::*;

/// Kinds of things that are not cars.
pub const PROPS: [&str; 12] =
    ["mast", "mastL", "stand", "lamp", "banner", "lantern", "post", "bench", "cafe", "stop", "kiosk", "bike"];

/// Which lights a signal shows: junction, phase, when its green begins for people on foot, how long they may start and
/// how long they have to finish.
#[derive(Clone, Copy, Debug)]
pub struct Signal {
    pub j: usize,
    pub g: usize,
    pub from: f64,
    pub go: f64,
    pub end: f64,
}
/// One thing on the street.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub p: P3,
    /// where it faces
    pub h: P3,
    pub size: f64,
    pub col: Option<Rgb>,
    pub more: Option<Signal>,
}
impl Prop {
    pub fn new(p: P3, h: P3, size: f64) -> Self {
        Self { p, h, size, col: None, more: None }
    }
}
/// All of it by kind of thing, in the order in which the kinds first came up.
#[derive(Clone, Debug, Default)]
pub struct Kit {
    pub list: IndexMap<&'static str, Vec<Prop>>,
    pub folk: Vec<Folk>,
}
