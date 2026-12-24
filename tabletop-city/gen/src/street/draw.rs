//! Which of the things on the streets are drawn, and how finely.

use indexmap::IndexMap;

use super::{prop, Kit, Prop, Signal};
use crate::draw::*;
use crate::prelude::*;
use crate::roads::{RoadNet, CYCLE};
use crate::traffic::Traffic;
use crate::vehicles::vehicle;

/// Side of the squares into which the things are sorted.
const SIDE: f64 = 90.0;

/// The things that are near enough to be drawn.
#[derive(Default)]
pub struct Furniture {
    pub sets: Vec<PropSet>,
    /// number of parked cars
    pub parked: usize,
    /// place and direction of the camera when the lists were made
    seen: Option<(P3, P3)>,
}
/// All things of a kind.
pub struct PropSet {
    pub kind: &'static str,
    /// close by, further away
    pub near: Crowd<Thing>,
    pub far: Option<Crowd<Thing>>,
    squares: Vec<Square>,
    /// up to where the fine shape is drawn, and up to where any
    reach: P2,
    /// the signals in both lists
    shown: [Vec<Signal>; 2],
}
struct Square {
    c: P3,
    /// with a random number for each
    things: Vec<(u8, Prop)>,
}

/// Which vehicle a kind of thing is.
fn parked(kind: &str) -> Option<usize> {
    let digit = kind.strip_prefix("car").or_else(|| kind.strip_prefix("lot"));
    digit.and_then(|d| d.parse().ok())
}
/// Up to which distance the fine shape of a kind is drawn, and up to which any.
fn reach(kind: &str) -> P2 {
    match kind {
        "mast" | "mastL" => [95.0, 760.0],
        "stand" => [95.0, 420.0],
        "lamp" | "banner" => [95.0, 720.0],
        "lantern" | "cafe" => [95.0, 460.0],
        "post" => [95.0, 1900.0],
        "bench" => [95.0, 260.0],
        "stop" => [95.0, 560.0],
        "kiosk" => [95.0, 620.0],
        "bike" => [f64::INFINITY, 170.0],
        "lot0" | "lot4" => [170.0, 2700.0],
        _ => [170.0, 1150.0],
    }
}
/// Which lamps of a signal shine now, see `flag`.
fn lights(net: &RoadNet, traffic: &Traffic, s: &Signal) -> f32 {
    let cars = match traffic.sig[s.j * 2 + s.g] {
        2 => 4.0,
        1 => 2.0,
        _ => 1.0,
    };
    let since = ((traffic.time - net.junctions[s.j].off) % CYCLE + CYCLE) % CYCLE - s.from;
    let people = if since > 0.0 && since < s.go {
        8.0
    } else if since >= s.go && since < s.end {
        16.0
    } else {
        0.0
    };
    cars + people
}

impl Furniture {
    pub fn new(kit: &Kit) -> Self {
        step!("drawStreet", Self::default());
        Self {
            sets: kit.list.iter().map(|(kind, list)| PropSet::new(kind, list)).collect(),
            parked: kit.list.iter().filter(|(kind, _)| parked(kind).is_some()).map(|(_, list)| list.len()).sum(),
            seen: None,
        }
    }
    /// Lists what can be seen again if the camera has moved or turned; otherwise only the signals change.
    pub fn update(&mut self, net: &RoadNet, traffic: &Traffic, eye: &Eye) {
        let lights = |s: &Signal| lights(net, traffic, s);
        let still = self.seen.is_some_and(|(p, d)| {
            let way = (eye.p[0] - p[0]).abs() + (eye.p[1] - p[1]).abs() + (eye.p[2] - p[2]).abs();
            way <= 4.0 && eye.dir[0] * d[0] + eye.dir[1] * d[1] + eye.dir[2] * d[2] >= 0.9985
        });
        if still {
            return self.sets.iter_mut().for_each(|s| s.relight(lights));
        }
        self.seen = Some((eye.p, eye.dir));
        self.sets.iter_mut().for_each(|s| s.gather(eye, lights));
    }
}

impl PropSet {
    fn new(kind: &'static str, list: &[Prop]) -> Self {
        let mut squares: IndexMap<[i32; 2], Square> = IndexMap::new();
        for (i, o) in list.iter().enumerate() {
            let [x, y, z] = o.p;
            let [u, v] = [x, z].map(|v| (v / SIDE).floor());
            let c = [(u + 0.5) * SIDE, y, (v + 0.5) * SIDE];
            let square = squares.entry([u as i32, v as i32]).or_insert_with(|| Square { c, things: Vec::new() });
            square.things.push(((i * 41) as u8, *o));
        }
        let vehicle_kind = parked(kind);
        let shape = |fine| vehicle_kind.map_or_else(|| prop(kind, fine), |k| vehicle(k, fine));
        let reach = reach(kind);
        let most = if vehicle_kind.is_some() { 500 } else { 700 };
        Self {
            kind,
            near: Crowd::new(shape(true), list.len().min(most)),
            far: reach[0].is_finite().then(|| Crowd::new(shape(false), list.len().min(9000))),
            squares: squares.into_values().collect(),
            reach,
            shown: Default::default(),
        }
    }
    /// Lists all that is in view and near enough.
    fn gather(&mut self, eye: &Eye, lights: impl Fn(&Signal) -> f32) {
        let end = self.reach[1] * (28.0 / eye.fov);
        self.near.restart();
        self.far.iter_mut().for_each(Crowd::restart);
        self.shown.iter_mut().for_each(Vec::clear);
        for square in &self.squares {
            let d = dist3(square.c, eye.p);
            if d > end + 64.0 || eye.misses(square.c, 80.0 + d * 0.05) {
                continue;
            }
            for (random, o) in &square.things {
                let [dx, dy, dz] = std::array::from_fn(|k| o.p[k] - eye.p[k]);
                let l = (dx * dx + dy * dy + dz * dz).sqrt();
                if l > end || eye.misses(o.p, 11.0 + l * 0.05) {
                    continue;
                }
                let fine = l < self.reach[0] && !(self.near.full() && self.far.is_some());
                let list = match &mut self.far {
                    Some(far) if !fine => far,
                    _ => &mut self.near,
                };
                if list.full() {
                    continue;
                }
                let size = o.size * smooth(end, end * 0.76, l);
                let [r, g, b] = o.col.map_or([0; 3], |c| c.map(to_u8));
                list.put(Thing {
                    a: [o.p[0] as f32, o.p[1] as f32, o.p[2] as f32, size as f32],
                    b: [o.h[0] as f32, o.h[1] as f32, o.h[2] as f32, o.more.as_ref().map_or(0.0, &lights)],
                    col: [r, g, b, *random],
                });
                if let Some(signal) = o.more {
                    self.shown[usize::from(!fine)].push(signal);
                }
            }
        }
    }
    /// Switches the signals that are in the lists.
    fn relight(&mut self, lights: impl Fn(&Signal) -> f32) {
        for (crowd, shown) in [Some(&mut self.near), self.far.as_mut()].into_iter().zip(&self.shown) {
            let Some(crowd) = crowd else { continue };
            for (thing, signal) in crowd.list.iter_mut().zip(shown) {
                let now = lights(signal);
                if thing.b[3] != now {
                    thing.b[3] = now;
                    crowd.fresh = true;
                }
            }
        }
    }
}
