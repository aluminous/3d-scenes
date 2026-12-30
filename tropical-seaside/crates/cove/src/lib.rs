//! Castaway cove: a procedural seaside scene with simulated water, drawn with wgpu.
//!
//! The crate has no platform code. A shell supplies a device, a surface view and input.

pub mod camera;
mod engine;
mod floats;
mod flora;
mod frame;
mod gfx;
mod glow;
mod leaves;
mod materials;
mod mesh;
pub mod noise;
mod post;
mod props;
mod scene;
mod sea;
mod shared;
mod sky;
pub mod terrain;
mod visitor;
pub mod wallpaper;
mod water;
mod wgsl;
mod world;

pub use camera::Camera;
pub use engine::{Engine, Quality, Settings};
pub use gfx::clock;
pub use glam;
pub use scene::Plenty;
pub use visitor::{Input, VIEWS, View};
pub use water::WaterQuality;
