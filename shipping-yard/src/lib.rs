//! An overgrown container yard: procedural geometry, a wgpu renderer and the
//! scene logic. Platform shells (web page, headless tool) sit on top.
#![allow(clippy::too_many_arguments)] // builders take places, sizes and colours as plain numbers

pub mod app;
pub mod flora;
pub mod grow;
pub mod hard;
pub mod mesh;
pub mod noisetex;
pub mod pace;
pub mod render;
pub mod scene;
pub mod text;
pub mod util;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod world;
