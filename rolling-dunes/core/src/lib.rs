//! Rolling dunes: the land, the light and the renderer. No browser code, no window, no clock of its own.
mod ahead;
pub mod air;
pub mod bedrock;
pub mod camera;
mod cast;
mod charts;
mod crags;
mod crests;
mod crowd;
mod day;
mod desk;
mod drifts;
pub mod film;
mod flights;
mod gpu;
mod ground;
pub mod guide;
mod haze;
mod hops;
pub mod land;
pub mod lens;
pub mod lookouts;
pub mod make;
mod map;
mod marks;
mod mood;
mod moon;
pub mod numbers;
mod outcrops;
pub mod pack;
mod picture;
mod piles;
pub mod places;
mod plume;
mod pool;
pub mod relief;
pub mod resolution;
pub mod riders;
mod ridge;
pub mod rocks;
mod scene;
mod shadows;
pub mod sites;
mod sky;
mod slides;
mod speeds;
mod spots;
mod streamers;
mod terrain;
mod tile;
pub mod track;
mod upscale;
pub mod wallpaper;
pub mod walls;
pub mod wind;
pub mod work;

pub use day::lucky;
pub use gpu::{Gpu, Timer};
pub use scene::{load, Effort, Now, Scene, PAUSE};

/// The best way of a kind near a site, and how badly it goes, 0 if well. For `blow` (`native`).
pub fn best_way(
    land: &land::Land,
    relief: &relief::Relief,
    site: &sites::Site,
    kind: track::Kind,
    chance: u32,
) -> Option<(f32, track::Track)> {
    let chart = track::Chart { land, relief };
    work::now(track::best(kind, &chart, site, chance, 160, &mut work::Work::default())).into_iter().next()
}

/// How high the rocks near a point of a land reach (`Land::rocks`). For `blow` (`native`).
pub use crowd::tops;

/// What the scene has to know about its own land to find places on others. `blow` (`native`) writes it down.
pub fn sights() -> Vec<u8> {
    spots::sights(scene::load)
}

/// How good each place looks through the day. `blow` (`native`) writes that down, too.
pub fn worths() -> Vec<u8> {
    day::worths(|p| {
        let mut land = scene::load(p.land);
        land.rocks = tops(&land, p.at);
        land
    })
}
