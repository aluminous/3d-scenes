//! The part of the app below Java that is the same for every scene: the drawing thread, its pace, time of day, motion and fingers.
//! It loads one scene library by name and knows nothing about graphics.
#[path = "../../adapter/abi.rs"]
pub mod abi;
pub mod bench;
pub mod hand;
pub mod motion;
pub mod player;
pub mod window;

#[cfg(target_os = "android")]
mod java;
