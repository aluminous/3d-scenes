//! All that stands where it stands, worked out once.

use crate::flight::Route;
use crate::land::{Land, Paths};
use crate::places::{places, Places};

pub struct World {
    pub land: Land,
    pub paths: Paths,
    pub places: Places,
    pub route: Route,
}

impl World {
    pub fn new() -> Self {
        let land = Land::new();
        let paths = Paths::new();
        let places = places(&land, &paths);
        Self { land, paths, places, route: Route::new() }
    }
}
