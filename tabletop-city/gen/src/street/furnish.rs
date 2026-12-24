//! Puts up what stands along the streets and paths.

use super::site::{tree_cells, Site};
use super::{Kit, Prop};
use crate::people::Folk;
use crate::prelude::*;
use crate::roads::RoadNet;
use crate::walks::cells::Cells;
use crate::walks::{Roofs, Ways};

/// Trees stand at least this far apart where people walk.
const ROOM: f64 = 2.8;
/// Height of the paving round a kiosk.
pub const PAD: f64 = 0.46;

/// Puts up signals, lamps, benches, cafés and parked cars. Bus stops go into `net.stop`.
pub fn furnish(city: &mut City, cx: &Ctx, net: &mut RoadNet, ways: &Ways, roofs: &Roofs, seed: f64) -> Kit {
    step!("furnish", Kit::default());
    let cells = tree_cells(&city.trees);
    thin_trees(&mut city.trees, &cells, ways);
    let mut crew = Crew {
        cx,
        site: Site::new(net, ways, roofs, &city.trees, cells),
        rng: Rng::new(seed + 707.0),
        kit: Kit::default(),
        stops: vec![0.0; net.n],
        pads: Vec::new(),
    };
    crew.signals();
    crew.along_streets();
    crew.along_ways();
    crew.lots(&city.lots);
    let Crew { kit, stops, pads, .. } = crew;
    for p in &pads {
        city.g.at(p[0][0], p[0][1]).cap(p, PAD, &city.mats.walk);
    }
    net.stop = stops;
    kit
}
/// Of trees crowded together where people walk, one stays.
fn thin_trees(trees: &mut [Tree], cells: &Cells, ways: &Ways) {
    for i in 0..trees.len() {
        let t = trees[i];
        let crowds = |k: usize| {
            let o = &trees[k];
            k != i && !o.gone && hypot(o.x - t.x, o.z - t.z) < ROOM
        };
        if t.gone || !cells.at(t.x, t.z).any(crowds) {
            continue;
        }
        let way = ways.nearest([t.x, t.y() + 0.2, t.z], 3.0, None);
        if way.is_some_and(|b| b.d < ways.w[b.w].w + 0.7) {
            // without a size its crown no longer hides anything either
            trees[i] = Tree { gone: true, s: 0.0, ..t };
        }
    }
}

/// Those who put things up, and what they have put up so far.
pub struct Crew<'a> {
    pub cx: &'a Ctx,
    pub site: Site<'a>,
    pub rng: Rng,
    pub kit: Kit,
    /// for each lane how far from its start the bus stops, or 0
    pub stops: Vec<f32>,
    /// paving below the kiosks
    pub pads: Vec<Vec<P2>>,
}
impl Crew<'_> {
    pub fn add(&mut self, kind: &'static str, prop: Prop) {
        self.kit.list.entry(kind).or_default().push(prop);
    }
    /// Somebody who sits or stands there.
    pub fn stay(&mut self, p: P3, h: P2, sits: bool) {
        let look = self.rng.int(0, 2047) as usize;
        let size = 1.1 * self.rng.range(0.95, 1.05);
        self.kit.folk.push(Folk { p, h, gait: if sits { -1.0 } else { 0.0 }, look, size });
    }
    /// Cars that the places park themselves: along the canals, at the airport.
    fn lots(&mut self, lots: &[Lot]) {
        for lot in lots {
            let ([x, y, z], [ux, uz]) = (lot.p, lot.u);
            let k = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            if [-1.9, 0.0, 1.9].iter().any(|t| self.site.driven([x + ux * t, y, z + uz * t], 2.15)) {
                continue;
            }
            let kind = if self.rng.chance(0.56) { "lot0" } else { "lot4" };
            self.add(kind, Prop { col: Some(lot.tint), ..Prop::new(lot.p, [ux * k, 0.0, uz * k], 0.97) });
        }
    }
}
