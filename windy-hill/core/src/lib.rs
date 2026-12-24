//! Windy hill: the world, the camera and the renderer. No browser code, no window, no clock of its own.

mod atlas;
mod camera;
pub mod clouds;
pub mod country;
pub mod craft;
mod crops;
pub mod fields;
pub mod flight;
pub mod flowers;
pub mod geometry;
mod gpu;
mod ground;
pub mod land;
pub mod leaves;
pub mod math;
mod page;
pub mod palette;
mod panorama;
pub mod places;
mod programs;
mod props;
pub mod rocks;
mod scene;
mod shaders;
mod stage;
pub mod textures;
pub mod views;
mod visit;
pub mod wallpaper;
mod world;

pub use gpu::{Gpu, Timer};
pub use scene::{Air, Effort, Scene};
pub use visit::{Aside, Steps, Visit};
pub use wgpu;
