//! Which of the things on the streets are drawn, and how finely.

use indexmap::IndexMap;

use super::shapes::prop;
use super::{Kit, Prop, PropKind, Signal};
use crate::draw::*;
use crate::prelude::*;
use crate::roads::{RoadNet, CYCLE};
use crate::traffic::Traffic;

/// Side of the squares into which the things are sorted.
const SIDE: f64 = 90.0;

/// The things that are near enough to be drawn.
#[derive(Default)]
pub struct Furniture {
    pub sets: Vec<PropSet>,
    /// number of parked cars
    pub parked: usize,
    /// the camera for which the lists were made
    seen: Option<Eye>,
}
/// All things of a kind.
pub struct PropSet {
    pub kind: PropKind,
    /// close by, further away
    pub near: Crowd<Thing>,
    pub far: Option<Crowd<Thing>>,
    squares: Vec<Square>,
    /// see `Facts`
    reach: P2,
    /// the signals in both lists
    shown: [Vec<Signal>; 2],
}
struct Square {
    c: P3,
    /// with a random number for each
    things: Vec<(u8, Prop)>,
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
        Self {
            sets: kit.list.iter().map(|(kind, list)| PropSet::new(*kind, list)).collect(),
            parked: kit.list.iter().filter(|(kind, _)| kind.parked()).map(|(_, list)| list.len()).sum(),
            seen: None,
        }
    }
    /// Lists what can be seen if the view has changed; otherwise only the signals change.
    pub fn update(&mut self, net: &RoadNet, traffic: &Traffic, eye: &Eye) {
        let lights = |s: &Signal| lights(net, traffic, s);
        if self.seen.is_some_and(|was| eye.stays(&was)) {
            return self.sets.iter_mut().for_each(|s| s.relight(lights));
        }
        self.seen = Some(*eye);
        self.sets.iter_mut().for_each(|s| s.gather(eye, lights));
    }
}

impl PropSet {
    fn new(kind: PropKind, list: &[Prop]) -> Self {
        let mut squares: IndexMap<[i32; 2], Square> = IndexMap::new();
        for (i, o) in list.iter().enumerate() {
            let [x, y, z] = o.p;
            let [u, v] = [x, z].map(|v| (v / SIDE).floor());
            let c = [(u + 0.5) * SIDE, y, (v + 0.5) * SIDE];
            let square = squares.entry([u as i32, v as i32]).or_insert_with(|| Square { c, things: Vec::new() });
            square.things.push(((i * 41) as u8, *o));
        }
        let reach = kind.facts().reach;
        let most = if kind.parked() { 500 } else { 700 };
        Self {
            kind,
            near: Crowd::new(prop(kind, true), list.len().min(most)),
            far: reach[0].is_finite().then(|| Crowd::new(prop(kind, false), list.len().min(9000))),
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
                thing.b[3] = lights(signal);
            }
        }
    }
}
