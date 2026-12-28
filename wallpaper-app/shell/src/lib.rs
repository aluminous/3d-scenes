//! The part of the app below Java that is the same for every scene: the drawing thread, its pace, time of day and motion.
//! It loads one scene library by name and knows nothing about graphics.
pub use controls;
#[path = "../../adapter/abi.rs"]
pub mod abi;
pub mod bench;
pub mod motion;
pub mod player;
pub mod share;
pub mod still;
pub mod tempo;
pub mod window;

#[cfg(target_os = "android")]
mod java;
