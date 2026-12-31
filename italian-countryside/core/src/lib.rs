//! Italian countryside: a gravel track through poppies and over a green hill to a waterfall, under a clear sky.
//!
//! The shell gives a graphics device, pictures and input; the crate knows of no browser, window or clock.

mod afar;
pub mod assets;
#[allow(dead_code)] // the sheets hold more than what grows here
mod atlas;
mod camera;
mod cliff;
mod engine;
mod falls;
mod frame;
pub mod gfx;
mod ground;
pub mod land;
mod meadow;
mod mesh;
pub mod noise;
mod plants;
mod post;
mod props;
mod rocks;
mod shadows;
mod shared;
mod sight;
mod sky;
mod stage;
mod trees;
mod visitor;
mod water;
mod wgsl;
mod woods;

pub use camera::Camera;
pub use engine::{Engine, HOURS, Quality, Settings, Sounds};
pub use glam;
pub use timer::Timer;
pub use visitor::{Input, Shot, VIEWS, View, camera};
