//! The four cubes: how deep each one is, what its ground is like, and who lives there.

use std::rc::Rc;

use crate::look::{self, Look};
use crate::math::{V3, v3};
use crate::terrain::{Baked, Ground};
use crate::work::Job;
use crate::world::Life;
use crate::{Quality, deep, ice, reef, sand};

pub struct Cube {
    pub id: &'static str,
    pub look: Look,
    /// Underside of the block.
    pub base: f64,
    /// Mean depth, for the waves.
    pub depth: f64,
    /// How high things rise above the water.
    pub tall: f64,
    /// The highest thing at the far corner, if any.
    pub peak: Option<V3>,
    /// Where the yacht lies.
    pub home: [f64; 2],
    /// Where it comes in: position, heading, speed.
    pub from: [f64; 5],
    /// The usual state of the sea.
    pub sea: f64,
    /// What the cut shows, see cut_through() in block.wgsl.
    pub stuff: u32,
    /// Height of the seam between two layers of it.
    pub seam: f32,
    pub ground: Ground,
    /// Builds everything that lives there. The number: how far models may be off, or 0 for exactly what the original has.
    pub fill: Option<fn(Rc<Baked>, Quality, f64) -> Job<Box<dyn Life>>>,
}

const FROM: [f64; 5] = [-3.3, 3.6, 0.72, 1.1, -0.95];

pub static CUBES: [Cube; 4] = [
    Cube {
        id: "sand",
        look: look::SAND,
        base: -6.1,
        depth: 4.6,
        tall: 1.0,
        peak: None,
        home: [0.35, 0.7],
        from: FROM,
        sea: 0.36,
        stuff: 0,
        seam: 0.0,
        ground: Ground { height: sand::height, relief: sand::relief, tint: None },
        fill: None,
    },
    Cube {
        id: "reef",
        look: look::REEF,
        base: -6.1,
        depth: 4.0,
        tall: 2.0,
        peak: Some(v3(-3.8, 1.9, -3.8)),
        home: [1.2, 1.2],
        from: [-1.6, 3.4, 0.67, 0.86, -0.68],
        sea: 0.24,
        stuff: 1,
        seam: 0.0,
        ground: Ground { height: reef::height, relief: reef::relief, tint: Some(reef::tint) },
        fill: Some(reef::fill),
    },
    Cube {
        id: "deep",
        look: look::DEEP,
        base: -10.2,
        depth: 8.6,
        tall: 3.0,
        peak: None,
        home: [0.2, 0.4],
        from: FROM,
        sea: 0.42,
        stuff: 2,
        seam: 0.0,
        ground: Ground { height: deep::height, relief: deep::relief, tint: Some(deep::tint) },
        fill: Some(deep::fill),
    },
    Cube {
        id: "ice",
        look: look::ICE,
        base: -6.1,
        depth: 4.6,
        tall: 2.0,
        peak: None,
        home: [0.0, 1.35],
        from: [-2.35, 3.75, 0.72, 0.9, -0.78],
        sea: 0.22,
        stuff: 3,
        seam: -2.6,
        ground: Ground { height: ice::height, relief: ice::relief, tint: Some(ice::tint) },
        fill: Some(ice::fill),
    },
];
