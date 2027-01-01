//! Tabletop city: a miniature city that is built anew from a number, seen through a lens with little depth of field.
//!
//! The crate `tabletop-gen` lays out the city; this one lights it, moves the camera and paints it with WebGPU.
//! There is no browser code here, no window, no thread and no clock: whoever shows the city passes the time in.

pub mod baked;
mod bindings;
pub mod camera;
mod code;
mod finder;
mod forest;
mod frame;
pub mod gpu;
mod lens;
pub mod light;
mod maps;
mod math;
mod mood;
mod moves;
mod plan;
pub mod rays;
pub mod scene;
mod series;
mod shade;
mod shapes;
mod shrink;
mod sky;
mod stage;
pub use timer;
mod views;
pub mod wallpaper;

pub use tabletop_gen as gen;
