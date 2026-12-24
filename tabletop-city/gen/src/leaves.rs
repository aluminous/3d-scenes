//! Leaves.
//!
//! From far away a tree is a smooth crown. Close to the camera it also grows leaves: small folded cards over the same
//! crown, which come out as you approach and fold away as you leave.

use crate::draw::*;
use crate::prelude::*;

/// The leaves of one tree of a kind.
pub fn leaves_of(kind: u8, seed: f64) -> Mesh<LeafVertex> {
    let _ = (kind, seed);
    unported!("leafGeometry", Mesh::default())
}

/// For each kind of tree, if there are any: the leaves of one tree, and the trees that carry them.
pub struct Leaves {
    pub sets: [Option<Crowd<Placed, Mesh<LeafVertex>>>; 3],
}
impl Leaves {
    /// `share` is the part of the trees that is drawn at all.
    pub fn new(trees: &[Tree], share: f64) -> Self {
        let _ = (trees, share);
        unported!("growLeaves", Self { sets: [None, None, None] })
    }
    pub fn update(&mut self, eye: &Eye) {
        let _ = eye;
    }
}
