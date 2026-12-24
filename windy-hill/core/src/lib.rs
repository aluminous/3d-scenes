//! Windy hill: the world, the camera and the renderer. No browser code, no window, no clock of its own.

mod atlas;
mod camera;
mod clouds;
mod country;
mod craft;
mod crops;
mod fields;
mod flight;
mod flowers;
mod geometry;
mod gpu;
mod ground;
mod land;
mod leaves;
mod math;
mod page;
mod palette;
mod panorama;
mod places;
mod programs;
mod props;
mod rocks;
mod scene;
mod shaders;
mod stage;
mod starlings;
mod stir;
mod textures;
pub mod views;
mod visit;
pub mod wallpaper;
mod world;

pub use gpu::{Gpu, Timer};
pub use scene::{Air, Effort, Scene};
pub use visit::{Aside, Steps, Visit};
pub use wgpu;
