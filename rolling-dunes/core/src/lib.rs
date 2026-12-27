//! Rolling dunes: the land, the light and the renderer. No browser code, no window, no clock of its own.
pub mod air;
pub mod camera;
mod crests;
mod drifts;
pub mod film;
mod gpu;
mod ground;
pub mod land;
pub mod lens;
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
mod streamers;
mod tile;
mod upscale;
pub mod wallpaper;

pub use gpu::{Gpu, Timer};
pub use scene::{Effort, Now, Scene};
