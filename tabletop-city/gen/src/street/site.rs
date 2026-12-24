//! What is in the way of a thing that is to be put up.

use crate::cells::{Bounds, Cells};
use crate::prelude::*;
use crate::roads::RoadNet;
use crate::walks::{Roofs, Ways};

/// Side of the squares by which trees and lanes are found.
const SIDE: f64 = 8.0;
/// Trees and lanes are found up to this distance.
const REACH: f64 = 3.5;
/// So many steps of a track are looked up together.
const RUN: usize = 4;

/// Knows where trees and houses stand and where vehicles pass.
pub struct Site<'a> {
    pub net: &'a RoadNet,
    pub ways: &'a Ways,
    roofs: &'a Roofs,
    trees: &'a [Tree],
    tree_cells: Cells,
    /// steps of the tracks in the city: number of the first point, and how many steps follow
    runs: Vec<(usize, usize)>,
    run_cells: Cells,
}

/// Finds trees by their place, also those that are taken out later.
pub fn tree_cells(trees: &[Tree]) -> Cells {
    Cells::new(SIDE, &trees.iter().map(|t| Bounds::of([[t.x, t.z]]).grown(REACH)).collect::<Vec<_>>())
}

impl<'a> Site<'a> {
    /// `tree_cells` belongs to the trees, see there.
    pub fn new(net: &'a RoadNet, ways: &'a Ways, roofs: &'a Roofs, trees: &'a [Tree], tree_cells: Cells) -> Self {
        let runs: Vec<_> = net
            .tracks
            .iter()
            .filter(|t| !t.expressway)
            .flat_map(|t| {
                let (first, last) = (t.points.first as usize, t.points.range().end - 1);
                (first..last).step_by(RUN).map(move |i| (i, (last - i).min(RUN)))
            })
            .collect();
        let spot = |i: usize| [net.points[i].p[0] as f64, net.points[i].p[2] as f64];
        let bounds: Vec<_> = runs.iter().map(|&(i, n)| Bounds::of((i..=i + n).map(spot)).grown(REACH)).collect();
        Self { net, ways, roofs, trees, tree_cells, runs, run_cells: Cells::new(SIDE, &bounds) }
    }
    /// A tree stands closer than m metres.
    pub fn shaded(&self, p: P3, m: f64) -> bool {
        let close = |t: &Tree| !t.gone && hypot(t.x - p[0], t.z - p[2]) < m;
        self.tree_cells.at(p[0], p[2]).any(|i| close(&self.trees[i]))
    }
    /// A house stands here.
    pub fn built(&self, [x, y, z]: P3) -> bool {
        self.roofs.built(x, y, z)
    }
    /// A pond lies here.
    pub fn wet(&self, [x, y, z]: P3) -> bool {
        self.roofs.wet_at(x, y, z)
    }
    /// A road covers this spot.
    pub fn on_road(&self, [x, y, z]: P3) -> bool {
        self.ways.on_road(x, y, z)
    }
    /// The middle of a vehicle passes closer than m metres.
    pub fn driven(&self, [x, y, z]: P3, m: f64) -> bool {
        let point = |i: usize| self.net.points[i].p.map(f64::from);
        let passes = |i: usize| {
            let ([x0, y0, z0], [x1, y1, z1]) = (point(i), point(i + 1));
            let (ex, ez) = (x1 - x0, z1 - z0);
            let t = clamp(((x - x0) * ex + (z - z0) * ez) / or1(ex * ex + ez * ez), 0.0, 1.0);
            (lerp(y0, y1, t) - y).abs() <= 3.0 && hypot(x - x0 - ex * t, z - z0 - ez * t) < m
        };
        self.run_cells.at(x, z).map(|r| self.runs[r]).any(|(i, n)| (i..i + n).any(passes))
    }
}
