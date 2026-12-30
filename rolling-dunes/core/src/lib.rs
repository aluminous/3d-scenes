//! Rolling dunes: the land, the light and the renderer. No browser code, no window, no clock of its own.
pub mod air;
pub mod bedrock;
pub mod camera;
mod cast;
mod charts;
mod crests;
mod desk;
mod drifts;
pub mod film;
mod flights;
mod gpu;
mod ground;
mod haze;
mod hops;
pub mod land;
pub mod lens;
pub mod lookouts;
pub mod make;
mod map;
mod marks;
mod moon;
mod outcrops;
pub mod pack;
pub mod places;
mod plume;
mod pool;
pub mod resolution;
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

pub use gpu::{Gpu, Timer};
pub use scene::{load, Effort, Now, Scene, PAUSE};

/// What the scene has to know about its own land to find places on others. `blow` (`native`) writes it down.
pub fn sights() -> Vec<u8> {
    spots::sights(scene::load)
}
