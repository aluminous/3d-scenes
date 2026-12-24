//! Grows the land and every plant on it from a seed. No graphics, no platform code.
//!
//! The same seed gives the same forest on every machine: everything follows from the numbers that [`noise::Rng`] deals
//! out, and sines and powers come from `libm`, because those of the system differ in the last digit from one to the
//! next.
mod maths;
pub mod mesh;
pub mod noise;
pub mod scans;
pub mod small;
pub mod species;
pub mod trees;
mod vec3;
pub mod volume;
pub mod world;
