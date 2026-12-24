//! Cameras that look along the sunlight: what they see is lit, everything behind it lies in shadow.

use crate::math::*;

/// Between these distances from the camera things throw shadows; the city lies in the middle.
const NEAR: f64 = 10.0;
const FAR: f64 = 9000.0;

/// One shadow map as it is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Shade {
    /// from the world to the picture that is drawn
    pub clip: Mat,
    /// from the world to places in the finished map
    pub lookup: Mat,
    /// size of a pixel in metres
    pub grain: f64,
}
impl Shade {
    /// Covers `half` metres each way round a spot; `pixels` is the size of the map.
    pub fn new(sun: P3, x: f64, z: f64, half: f64, pixels: u32) -> Self {
        let grain = 2.0 * half / f64::from(pixels);
        let middle = Stand::looking(add([0.0; 3], sun, FAR / 2.0), [0.0; 3]);
        // move in whole pixels, so that edges of shadows do not crawl
        let p = middle.from_world([x, 0.0, z]);
        let on_grid = |v: f64| (v / grain + 0.5).floor() * grain;
        let p = middle.to_world([on_grid(p[0]), on_grid(p[1]), -FAR / 2.0]);
        let clip = orthographic(half, NEAR, FAR).mul(&Stand { p: add(p, sun, FAR / 2.0), ..middle }.inward());
        // maps lie upside down like all pictures: undo it
        let to_map = Mat([[0.5, 0.0, 0.0, 0.0], [0.0, -0.5, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.5, 0.5, 0.0, 1.0]]);
        Self { clip, lookup: to_map.mul(&clip), grain }
    }
}
