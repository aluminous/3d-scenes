//! Landmarks, parks, bridges, viaducts and stations.

use crate::prelude::*;

/// Builds a landmark on a block; kinds that nobody knows become a pocket park. `site` is what was reserved for it, and
/// gf the height of the ground where the block follows the slope.
#[allow(clippy::too_many_arguments)]
pub fn landmark(city: &mut City, cx: &Ctx, kind: &str, p: &[P2], c: P2, site: Option<&Site>, gf: Option<Slope>) {
    let _ = (city, cx, kind, p, c, site, gf);
    unported!("landmark")
}
/// Lawn, winding paths and trees; `holes` are ellipses without trees: x, z, rx, rz.
pub fn park_ground(city: &mut City, cx: &Ctx, p: &[P2], dense: f64, holes: &[[f64; 4]]) {
    let _ = (city, cx, p, dense, holes);
    unported!("parkGround")
}
/// An open square: people circle its middle and cross it from side to side.
pub fn plaza(city: &mut City, p: &[P2], c: P2, r: f64, y: f64) {
    let _ = (city, p, c, r, y);
    unported!("plaza")
}
/// The expressway on its columns. `skip` tells where something else carries it: point and distance along it.
pub fn expressway(city: &mut City, cx: &Ctx, path: &Line, skip: &dyn Fn(P3, f64) -> bool) {
    let _ = (city, cx, path, skip);
    unported!("expressway")
}
/// The railway on its columns.
pub fn railway(city: &mut City, cx: &Ctx, path: &Line, skip: &dyn Fn(f64) -> bool) {
    let _ = (city, cx, path, skip);
    unported!("railway")
}
/// Distances along the railway of up to n good places for stations.
pub fn pick_stations(cx: &Ctx, path: &Line, n: usize, clear: &dyn Fn(P3, f64) -> bool) -> Vec<f64> {
    let _ = (cx, path, n, clear);
    unported!("pickStations", Vec::new())
}
/// Glazed barrel vault over the track; usually 170 m long in 22 bays.
pub fn station(city: &mut City, cx: &Ctx, path: &Line, d: f64, len: f64, n: usize) {
    let _ = (city, cx, path, d, len, n);
    unported!("station")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bridge {
    Suspension,
    Arch,
    Cable,
    Girder,
}
/// A bridge along a path from bank to bank.
#[derive(Clone, Debug)]
pub struct BridgePlan {
    pub kind: Bridge,
    pub deck: Line,
    pub a: P2,
    pub b: P2,
    /// half its width, 13.5 as a rule
    pub w: f64,
    /// height of towers and arches for longer spans, 1 as a rule
    pub s: f64,
    /// posts of the railing (60) and piers (4)
    pub posts: usize,
    pub piers: usize,
}
pub fn bridge(city: &mut City, cx: &Ctx, plan: &BridgePlan) {
    let _ = (city, cx, plan);
    unported!("bridge")
}
/// How much of each end of a bridge belongs to the junction with the road along the bank.
pub fn bridge_end(l: f64) -> f64 {
    (l * 0.24).min(14.5)
}
/// Bridges, expressway, railway and stations of the river city.
pub fn infrastructure(city: &mut City, cx: &mut Ctx) {
    let _ = (city, cx);
    unported!("infrastructure")
}
