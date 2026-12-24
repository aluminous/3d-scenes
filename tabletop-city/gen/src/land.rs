//! The ground as a mesh: smooth for the realistic look, layers of card for the paper look.

use crate::prelude::*;
use crate::roads::RoadNet;
use crate::walks::Ways;

/// Lowers the ground below roads and paths, and the trees on it; trees left above a lowered step are marked as `gone`.
/// `coarse` is how much thicker the card is than usual.
pub fn bed_roads(city: &mut City, cx: &mut Ctx, net: &RoadNet, ways: &Ways, coarse: f64) {
    let _ = (city, cx, net, ways, coarse);
    unported!("bedRoads")
}
pub struct LandMeshes {
    pub soft: Buf,
    pub cards: Builder,
}
pub fn land_meshes(city: &City, cx: &Ctx, coarse: f64) -> LandMeshes {
    let _ = (city, cx, coarse);
    unported!("landMeshes", LandMeshes { soft: Buf::default(), cards: Builder::new(1280.0) })
}
/// Distance to the shore and share of natural shore, for the shader of the water: two half floats to the point.
#[derive(Clone, Debug, Default)]
pub struct ShoreMap {
    pub nx: usize,
    pub nz: usize,
    pub data: Vec<u16>,
}
pub fn shore_map(cx: &Ctx) -> ShoreMap {
    let _ = cx;
    unported!("shoreTexture", ShoreMap::default())
}
