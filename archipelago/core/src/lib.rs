//! Above the archipelago: the shared scene. Draws into any wgpu texture view, so the same code serves
//! a web canvas, an Android wallpaper surface and a macOS window.
mod gpu;
mod land;
#[rustfmt::skip]
mod programs;
mod scene;
mod sky;

pub use gpu::Gpu;
pub use scene::{Scene, State};
pub use wgpu;
