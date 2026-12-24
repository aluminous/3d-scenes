//! Things in and on the water. A kind is one model and as many copies of it as are needed; twenty numbers
//! place each copy and bend it into shape, so that the graphics chip can do the rest (see things.wgsl).

use std::f64::consts::TAU;

use crate::math::{M3, V3};
use crate::shape::Model;

/// Pivot and axis.
pub type Joint = (V3, V3);

/// How the copies of a model move.
#[derive(Clone, Copy)]
pub enum Rig {
    /// One copy, already in place. Only what grows there sways.
    Still,
    /// Rigid, with up to four joints.
    Solid([Joint; 4]),
    /// Follows a spine. lag: how far the tail's swing is behind the head's (radians).
    /// sideways: swings like a fish, and not up and down like a whale.
    Spine { lag: f32, sideways: bool },
}
/// For a solid without joints.
pub const RIGID: Rig = Rig::Solid([(V3::ZERO, V3::X); 4]);

/// What a surface is like. The numbers are known to things.wgsl.
#[derive(Clone, Copy)]
pub enum Skin {
    Plain = 0,
    Whale = 1,
    Coral = 2,
    Ice = 3,
    Fish = 4,
}

/// Copies that the graphics chip moves by itself, see shoal.wgsl.
pub struct Shoal {
    /// A multiple of 64.
    pub count: u32,
    /// Length of a fish.
    pub size: f64,
    /// The lowest that they go.
    pub floor: f64,
    /// Of the swings that make up their path, in radians a second.
    pub rates: [f64; 4],
    /// What they keep clear of: where it is, and from how far away it is felt. There is room for 16.
    pub threats: Vec<[f32; 4]>,
}

pub struct Kind {
    pub model: Model,
    pub rig: Rig,
    pub skin: Skin,
    /// Strength and roughness of its shine, and how much light comes through it.
    pub gloss: [f32; 3],
    /// Whether it can be seen in the water, and above it.
    pub under: bool,
    pub over: bool,
    /// For each copy: what places it, as things.wgsl reads it.
    pub copies: Vec<[[f32; 4]; 5]>,
    /// Takes the place of the copies.
    pub shoal: Option<Shoal>,
}

pub fn row(v: V3, w: f64) -> [f32; 4] {
    [v.x as f32, v.y as f32, v.z as f32, w as f32]
}

impl Kind {
    pub fn new(model: Model, rig: Rig, skin: Skin, gloss: [f32; 3]) -> Self {
        let copies = if matches!(rig, Rig::Still) { vec![[[0.0; 4]; 5]] } else { vec![] };
        Kind { model, rig, skin, gloss, under: true, over: true, copies, shoal: None }
    }

    /// Adds a copy of a solid: rotation, position, size, the angles of its joints, and four numbers of its own.
    pub fn solid(&mut self, r: &M3, p: V3, size: V3, joints: [f64; 4], own: [f64; 4]) {
        self.copies.push([row(r.x_axis * size.x, p.x), row(r.y_axis * size.y, p.y), row(r.z_axis * size.z, p.z), joints.map(|a| a as f32), own.map(|a| a as f32)]);
    }

    /// Adds a copy of a swimmer: four points along its spine from nose to tail, the direction of its back, its length,
    /// where the tail is in its stroke (radians) and how far that swings, how far the fins are raised, and a number of its own.
    #[allow(clippy::too_many_arguments)]
    pub fn swimmer(&mut self, spine: [V3; 4], up: V3, size: f64, stroke: f64, swing: f64, fins: f64, own: f64) {
        let [a, b, c, d] = spine;
        self.copies.push([row(a, stroke % TAU), row(b, swing), row(c, fins), row(d, own), row(up, size)]);
    }
}
