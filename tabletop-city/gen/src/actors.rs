//! Trees, trains, balloons, the big wheel, and the water: shapes that are not part of the city's own geometry, and
//! where the moving ones are at a given time.

use crate::draw::*;
use crate::prelude::*;

/// Shape of a tree: kind as in `Tree`; detail 2 close by, 1 further away.
pub fn tree(detail: u32, kind: u8, seed: f64) -> Mesh<TreeVertex> {
    let _ = (detail, kind, seed);
    unported!("treeGeometry", Mesh::default())
}
/// One tree as it stands.
pub fn stand(t: &Tree) -> Placed {
    let s = t.s * if t.kind > 0 { 1.15 } else { 1.0 };
    let size = [s * (0.9 + t.r * 0.25), s * (0.85 + ((t.r * 7.0) % 1.0) * 0.35), s];
    Placed { own: [t.r as f32, t.kind as f32], ..Placed::turned([t.x, t.y(), t.z], t.r * TAU, size) }
}
/// Trees of one kind that stand close together.
pub struct Grove {
    pub kind: u8,
    pub list: Vec<Placed>,
    /// highest foot
    pub y: f64,
}
/// Sorts the trees into squares of 480 m; `share` is the part of them that is drawn.
pub fn groves(trees: &[Tree], share: f64) -> Vec<Grove> {
    let _ = (trees, share);
    unported!("plantTrees", Vec::new())
}

/// Everything that moves on its own course: trains, boats, balloons, the wheel, cabins, planes, turbines and mills.
pub struct Actors {
    pub sets: Vec<Crowd<Placed>>,
    /// bow waves: x, z, direction times speed, for the first eight boats
    pub boats: [[f32; 4]; 8],
}
impl Actors {
    pub fn new(city: &City, cx: &Ctx) -> Self {
        let _ = (city, cx);
        unported!("makeActors", Self { sets: Vec::new(), boats: [[0.0; 4]; 8] })
    }
    /// Puts everything where it is after t seconds.
    pub fn update(&mut self, city: &City, cx: &Ctx, t: f64) {
        let _ = (city, cx, t);
    }
}

/// The surface of the sea or the river, and of the ponds.
pub fn water(city: &City, cx: &Ctx) -> Buf {
    let _ = (city, cx);
    unported!("waterMesh", Buf::default())
}
/// Hazy hills that close off the horizon of the river city.
pub fn horizon(city: &City, cx: &Ctx) -> Buf {
    let _ = (city, cx);
    unported!("hillMesh", Buf::default())
}
/// The skyline seen from above, for shade between buildings and reflections in glass.
#[derive(Clone, Debug, Default)]
pub struct HeightMap {
    /// points along one side
    pub n: usize,
    pub x0: f64,
    pub z0: f64,
    pub side: f64,
    /// height of roofs or ground in metres
    pub roof: Vec<f32>,
    /// For the shaders, four half floats to the point: that height, the same softened, height of the ground, 1.
    /// All heights are divided by 360.
    pub half: Vec<u16>,
}
pub fn height_map(city: &City, cx: &Ctx) -> HeightMap {
    let _ = (city, cx);
    unported!("heightTexture", HeightMap::default())
}
impl HeightMap {
    pub fn at(&self, cx: &Ctx, x: f64, z: f64) -> f64 {
        let _ = (cx, x, z);
        0.0
    }
}
