//! Exact roof heights and lines of sight, and where people walk.

use crate::prelude::*;
use crate::roads::*;

/// Looks up roofs, pools and tree crowns at a spot.
#[derive(Clone, Debug, Default)]
pub struct Roofs {
    /// The trees as they stand now. Sort them into cells by their number and once only: the original goes on looking
    /// for a tree in its old cell, even if it was moved or taken out.
    pub trees: Vec<Tree>,
    pub tops: Vec<Top>,
    pub pools: Vec<Pool>,
}
/// How to look for a clear view of a spot; `usual()` gives the values that hold where nothing else is said.
#[derive(Clone, Copy, Debug)]
pub struct Facing {
    /// an elevation from here on costs nothing
    pub top: f64,
    /// the present azimuth, kept if it is hardly worse than the best
    pub now: Option<f64>,
    /// number of directions to try
    pub n: usize,
    /// how much foliage in the way counts
    pub leafy: f64,
    pub calm: f64,
}
impl Facing {
    pub const fn usual() -> Self {
        Self { top: 0.62, now: None, n: 25, leafy: 0.0, calm: 0.12 }
    }
}
/// Goes through all that was built.
pub fn roof_index(city: &City, cx: &Ctx) -> Roofs {
    let _ = cx;
    let (trees, tops, pools) = (city.trees.clone(), city.tops.clone(), city.ponds.clone());
    unported!("roofIndex", Roofs { trees, tops, pools })
}
#[allow(clippy::too_many_arguments)]
impl Roofs {
    /// Something solid higher than y + 1.6 stands here.
    pub fn built(&self, x: f64, y: f64, z: f64) -> bool {
        let _ = (x, y, z);
        false
    }
    /// Height of the roof or the ground.
    pub fn roof_at(&self, cx: &Ctx, x: f64, z: f64) -> f64 {
        cx.ground(x, z).max(0.0)
    }
    /// The same with turrets, spires and bridge towers.
    pub fn tall_at(&self, cx: &Ctx, x: f64, z: f64) -> f64 {
        self.roof_at(cx, x, z)
    }
    /// Whether there is a pond at about this height.
    pub fn wet_at(&self, x: f64, y: f64, z: f64) -> bool {
        let _ = (x, y, z);
        false
    }
    /// Top of the tree crowns here, 0 if there are none.
    pub fn crown_at(&self, x: f64, z: f64) -> f64 {
        let _ = (x, z);
        0.0
    }
    /// The lowest angle from which a spot can be seen from d metres away in direction az; `bare` ignores trees.
    pub fn sight(&self, cx: &Ctx, p: P3, az: f64, el: f64, d: f64, bare: bool) -> f64 {
        let _ = (cx, p, az, d, bare);
        el
    }
    /// How much of the picture roofs and treetops hide between the camera and the spot.
    pub fn hidden(&self, cx: &Ctx, p: P3, az: f64, el: f64, d: f64) -> P2 {
        let _ = (cx, p, az, el, d);
        [0.0; 2]
    }
    /// Of the directions near the present one, the one with the clearest view of a spot.
    pub fn facing(&self, cx: &Ctx, p: P3, az: f64, el: f64, d: f64, how: Facing) -> f64 {
        let _ = (cx, p, el, d, how);
        az
    }
}

/// From one line to another: over a zebra crossing, or straight across where two lines meet.
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    /// how far along its line it lies; line and place it leads to
    pub s: f64,
    pub to: usize,
    pub ts: f64,
    /// number of the zebra crossing
    pub z: Option<usize>,
    pub side: f64,
    /// how likely people are to take it
    pub p: f64,
    pub id: usize,
    /// number of the gate that leads back
    pub mate: usize,
}
/// A line to walk along. A closed one repeats its first point at the end.
#[derive(Clone, Debug)]
pub struct WayLine {
    pub p: Vec<P3>,
    pub s: Vec<f64>,
    pub len: f64,
    pub closed: bool,
    pub w: f64,
    pub kind: WalkKind,
    pub bank: f64,
    pub gates: Vec<Gate>,
    /// the direction in which each corner widens
    pub m: Vec<P2>,
}
/// The point of a line closest to a spot.
#[derive(Clone, Copy, Debug)]
pub struct NearWay {
    pub d: f64,
    /// side of the line on which the spot lies
    pub e: f64,
    pub w: usize,
    pub s: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
/// Pavements, promenades, paths and bridge sides.
#[derive(Clone, Debug, Default)]
pub struct Ways {
    pub w: Vec<WayLine>,
    /// numbers of the zebra crossings that lead nowhere
    pub lost: Vec<usize>,
}
/// Joins all listed lines, and opens the zebra crossings that can be reached.
pub fn walk_net(city: &City, cx: &Ctx, net: &mut RoadNet, roofs: &Roofs) -> Ways {
    let _ = (city, cx, net, roofs);
    unported!("walkNet", Ways::default())
}
impl Ways {
    /// Lines whose lengths and gates are known.
    pub fn of(w: Vec<WayLine>, lost: Vec<usize>) -> Self {
        Self { w, lost }
    }
    pub fn nearest(&self, p: P3, max: f64, skip: Option<usize>) -> Option<NearWay> {
        let _ = (p, max, skip);
        None
    }
    /// Whether a road covers the spot at about this height.
    pub fn on_road(&self, x: f64, y: f64, z: f64) -> bool {
        let _ = (x, y, z);
        false
    }
}
