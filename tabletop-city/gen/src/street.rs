//! What stands along the streets: signals, lamps, benches, cafés, parked cars.

use indexmap::IndexMap;

use crate::draw::*;
use crate::people::Folk;
use crate::prelude::*;
use crate::roads::*;
use crate::traffic::Traffic;
use crate::walks::*;

/// Kinds of things that are not cars.
pub const PROPS: [&str; 12] =
    ["mast", "mastL", "stand", "lamp", "banner", "lantern", "post", "bench", "cafe", "stop", "kiosk", "bike"];

/// Shape of a thing; `fine` for close by.
pub fn prop(kind: &str, fine: bool) -> Buf {
    let _ = (kind, fine);
    unported!("propGeometry", Buf::default())
}

/// Which lights a signal shows: junction, phase, when its green begins for people on foot, how long they may start and
/// how long they have to finish.
#[derive(Clone, Copy, Debug)]
pub struct Signal {
    pub j: usize,
    pub g: usize,
    pub from: f64,
    pub go: f64,
    pub end: f64,
}
/// One thing on the street.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub p: P3,
    pub h: P3,
    pub size: f64,
    pub col: Option<Rgb>,
    pub more: Option<Signal>,
}
/// All of it by kind of thing, in the order in which the kinds first came up.
#[derive(Clone, Debug, Default)]
pub struct Kit {
    pub list: IndexMap<&'static str, Vec<Prop>>,
    pub folk: Vec<Folk>,
}
/// Puts them up. Bus stops go into `net.stop`.
pub fn furnish(city: &mut City, cx: &Ctx, net: &mut RoadNet, ways: &Ways, roofs: &Roofs, seed: f64) -> Kit {
    let _ = (city, cx, net, ways, roofs, seed);
    unported!("furnish", Kit::default())
}
/// Views at eye level: a street and a crossroads.
pub fn scenes(city: &City, cx: &Ctx, net: &RoadNet, roofs: &Roofs, kit: &Kit) -> IndexMap<String, View> {
    let _ = (city, cx, net, roofs, kit);
    unported!("scenes", IndexMap::new())
}
/// Pools of light below the street lamps, seen from above: a square picture with one byte to the point.
#[derive(Clone, Debug, Default)]
pub struct LampMap {
    pub size: usize,
    pub data: Vec<u8>,
}
pub fn lamp_map(kit: &Kit, net: &RoadNet) -> LampMap {
    let _ = (kit, net);
    unported!("lampTexture", LampMap::default())
}

/// The things that are near enough to be drawn.
pub struct Furniture {
    pub sets: Vec<PropSet>,
    /// number of parked cars
    pub parked: usize,
}
pub struct PropSet {
    pub kind: &'static str,
    /// close by, further away
    pub near: Crowd<Thing>,
    pub far: Option<Crowd<Thing>>,
}
impl Furniture {
    pub fn new(kit: &Kit) -> Self {
        let _ = kit;
        unported!("drawStreet", Self { sets: Vec::new(), parked: 0 })
    }
    pub fn update(&mut self, net: &RoadNet, traffic: &Traffic, eye: &Eye) {
        let _ = (net, traffic, eye);
    }
}
