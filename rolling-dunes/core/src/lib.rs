//! Rolling dunes: the land, the light and the renderer. No browser code, no window, no clock of its own.
pub mod air;
pub mod bedrock;
pub mod camera;
mod charts;
mod crests;
mod drifts;
pub mod film;
pub mod flight;
mod gpu;
mod ground;
pub mod land;
pub mod lens;
pub mod make;
mod map;
mod marks;
mod moon;
mod outcrops;
pub mod pack;
pub mod places;
mod plume;
pub mod rocks;
mod scene;
mod shadows;
mod sky;
mod slides;
mod spots;
mod streamers;
mod terrain;
mod tile;
mod upscale;
pub mod wallpaper;
pub mod wind;
mod work;

pub use gpu::{Gpu, Timer};
pub use scene::{Effort, Now, Scene};

/// What the scene has to know about its own land to find places on others. `blow` (`native`) writes it down.
pub fn sights() -> Vec<u8> {
    spots::sights(scene::load)
}
