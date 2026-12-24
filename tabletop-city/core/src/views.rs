//! The places for the camera that a city offers.

use indexmap::IndexMap;
use tabletop_gen::city::{View, DEFAULT_SEED};
use tabletop_gen::world::World;

use crate::math::clamp;

/// In the order in which they are offered.
pub fn views(world: &World) -> IndexMap<String, View> {
    let city = &world.city;
    let mut all = IndexMap::new();
    let river = world.cx.river.as_ref();
    let overview = match river {
        Some(r) => {
            let usual = city.seed == DEFAULT_SEED;
            let x = if usual { 40.0 } else { (r.river.f(-250.0, 0.0) + r.river.f(300.0, 0.0)) / 2.0 };
            let az = if usual { -0.27 } else { clamp((r.river.f(850.0, 0.0) - x).atan2(1100.0), -0.5, 0.5) };
            View { label: "Overview".into(), target: [x, 10.0, -200.0], az, el: 0.225, dist: 1240.0, was: None }
        }
        None => View { label: "Overview".into(), ..world.cx.facts.view.clone() },
    };
    all.insert("overview".to_owned(), overview);
    all.extend(world.scenes.iter().map(|(k, v)| (k.clone(), v.clone())));
    if river.is_some() {
        for k in ["river", "downtown", "bridge", "wheel", "tower", "dome", "stadium", "station", "park"] {
            all.extend(city.views.get(k).map(|v| (k.to_owned(), v.clone())));
        }
    } else {
        all.extend(city.views.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    let dist = if river.is_some() { 1150.0 } else { 1400.0 };
    let above = View { label: "Straight down".into(), target: [0.0, 0.0, -300.0], az: 0.0, el: 1.42, dist, was: None };
    all.insert("above".to_owned(), above);
    all
}
