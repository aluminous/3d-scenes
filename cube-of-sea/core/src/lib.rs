//! A cube of sea with a yacht in it: four cubes to choose from, real waves, and water that bends light.
//!
//! This is the whole scene without any platform code. A shell gives it a wgpu device, says how large the picture is,
//! passes on what people do, and shows the frames.

pub mod boat;
pub mod camera;
pub mod cubes;
pub mod deep;
pub mod draw;
pub mod ice;
pub mod look;
pub mod math;
pub mod ocean;
pub mod pick;
pub mod quality;
pub mod reach;
pub mod reef;
pub mod sand;
pub mod shape;
pub mod spray;
pub mod swim;
pub mod terrain;
pub mod things;
pub mod work;
pub mod world;
pub mod yacht;

pub use quality::Quality;
