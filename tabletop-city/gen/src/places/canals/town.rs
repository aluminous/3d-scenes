//! The old town: belts of narrow houses with ring canals between them.

use super::works::{has_mill, Fort};
use super::FAR;
use crate::prelude::*;

/// The middle of the ring streets, on the waterfront.
pub const CENTRE: P2 = [0.0, 360.0];
/// Half the width of the main streets.
pub const WIDE: f64 = 8.0;
/// z of the quay wall along the harbour.
pub const FRONT: f64 = CENTRE[1] + WIDE;
/// Width of a canal.
pub const CANAL: f64 = 26.0;
/// Colour of the brick paving.
pub const BRICKROAD: Rgb = [172.0, 134.0, 114.0];

/// A spot by its distance from the middle of the town and its angle: 0 is east, a quarter turn is north.
pub fn on_arc(r: f64, a: f64) -> P2 {
    [CENTRE[0] + cos(a) * r, CENTRE[1] - sin(a) * r]
}
/// Half a circle of n + 1 points from east to west.
pub fn half_circle(r: f64, n: usize) -> Vec<P2> {
    (0..=n).map(|i| on_arc(r, i as f64 / n as f64 * PI)).collect()
}
/// A shore whose walls the town builds itself.
pub fn built_shore(pts: Vec<P2>) -> Loop {
    Loop { step: 10.0, own: true, ..Loop::new(pts, |_, _, _| Coast::Low) }
}

/// The plan of the old town.
pub struct Town {
    /// radii of the ring streets of each belt, from the inside out
    pub lines: Vec<Vec<f64>>,
    /// radius of the quay wall outside each belt
    pub banks: Vec<f64>,
    /// main streets divide it into this many sectors
    pub sectors: usize,
    /// angle of a sector
    pub angle: f64,
    /// where the streets end, where the ramparts stand, and where the open country begins
    pub end: f64,
    pub wall: f64,
    pub ring: f64,
    pub fort: Fort,
    /// the direction that mills and turbines face
    pub wind: f64,
}
/// A main street that runs on into the country.
pub struct CountryRoad {
    /// how far from the middle of the town it runs; 0 if it ends at the ramparts
    pub reach: f64,
    /// the street that it meets there
    pub meets: Option<Meeting>,
}
/// Where a road from the town comes upon another street: distance from the middle of the town, height, and half the
/// width of that street.
pub struct Meeting {
    pub r: f64,
    pub y: f64,
    pub w: f64,
}

impl Town {
    /// `rows` tells how many rows of blocks each belt has.
    pub fn new(sectors: usize, rows: &[usize], wind: f64) -> Self {
        let (mut lines, mut banks, mut r) = (Vec::new(), Vec::new(), 70.0);
        for &n in rows {
            let mut belt = vec![r];
            for _ in 0..n {
                r += 59.0;
                belt.push(r);
            }
            lines.push(belt);
            banks.push(r + 5.6);
            r += 5.6 + CANAL + 6.2;
        }
        let end = lines[lines.len() - 1][rows[rows.len() - 1]] + 5.0;
        let wall = end + 44.0;
        Self {
            lines,
            banks,
            sectors,
            angle: PI / sectors as f64,
            end,
            wall,
            ring: wall + 178.0,
            fort: Fort::new(wall, sectors),
            wind,
        }
    }
    /// How far from the middle the outer bridges to the station's island stand: beside the mouths of the first canal.
    pub fn side_bridges(&self) -> f64 {
        if self.banks[0] > 160.0 {
            150.0
        } else {
            180.0
        }
    }
    /// A spot halfway between the inner and the outer street of a belt.
    pub fn within(&self, belt: usize, a: f64) -> P2 {
        let l = &self.lines[belt];
        on_arc(lerp(l[0], l[l.len() - 1], 0.5), a)
    }
    /// The town with its works and the grass round them.
    pub fn outline(&self) -> Vec<P2> {
        let r = self.ring;
        let mut p = vec![[CENTRE[0] - r, FRONT + 2.0], [CENTRE[0] - r, CENTRE[1]]];
        p.extend(half_circle(r, 40)[1..40].iter().rev());
        p.extend([[CENTRE[0] + r, CENTRE[1]], [CENTRE[0] + r, FRONT + 2.0]]);
        orient(p)
    }
    /// The coast, the ring canals, and the moat with its islands.
    pub fn shores(&self) -> Vec<Loop> {
        let (x, far) = (CENTRE[0], self.ring + 30.0);
        let mut list =
            vec![Loop { own: true, ..Loop::new(self.coast(), move |x, _, _| Coast::beach_if(x.abs() >= far)) }];
        for &r in &self.banks[..self.banks.len() - 1] {
            let mut p = vec![[x + r, FRONT]];
            p.extend(half_circle(r, 26));
            p.extend([[x - r, FRONT], [x - (r + CANAL), FRONT]]);
            p.extend(half_circle(r + CANAL, 26).iter().rev());
            p.push([x + (r + CANAL), FRONT]);
            list.push(built_shore(p));
        }
        let r = self.wall;
        let mut moat = vec![[x + r, FRONT]];
        moat.extend(&self.fort.inner);
        moat.extend([[x - r, FRONT], [x - r - 52.0, FRONT]]);
        moat.extend(self.fort.outer.iter().rev());
        moat.push([x + r + 52.0, FRONT]);
        list.push(built_shore(moat));
        list.extend(self.fort.ravelins.iter().map(|p| built_shore(p.to_vec())));
        list
    }
    fn coast(&self) -> Vec<P2> {
        let r = self.ring;
        vec![
            [-FAR, 1700.0],
            [-4200.0, 1120.0],
            [-2600.0, 830.0],
            [-1700.0, 590.0],
            [-1250.0, 440.0],
            [-1040.0, 384.0],
            [-r - 44.0, FRONT - 6.0],
            [-r - 6.0, FRONT - 9.0],
            [-600.0, FRONT],
            [-300.0, FRONT],
            [0.0, FRONT],
            [300.0, FRONT],
            [600.0, FRONT],
            [r + 6.0, FRONT - 9.0],
            [r + 44.0, FRONT - 6.0],
            [1040.0, 384.0],
            [1250.0, 450.0],
            [1700.0, 610.0],
            [2600.0, 850.0],
            [4200.0, 1120.0],
            [FAR, 1700.0],
            [FAR, -FAR],
            [-FAR, -FAR],
        ]
    }
    /// The street grids of its belts: one way they count along the ring, the other way outwards.
    pub fn belts(&self) -> Vec<GridPlan> {
        let last = self.lines.len() - 1;
        let belt = |(t, l): (usize, &Vec<f64>)| {
            let len = (l[0] + l[l.len() - 1]) / 2.0 * self.angle;
            let (join, block) = if t == 0 { (3, 100.0) } else { (2, 88.0) };
            let n = join * round(len / block).max(1.0) as usize;
            GridPlan {
                b0: l[0],
                si: vec![self.angle / n as f64; self.sectors * n],
                sj: l.windows(2).map(|w| w[1] - w[0]).collect(),
                map: Box::new(|a, r| on_arc(r, a)),
                av_i: Box::new(move |i| i % n == 0),
                half: 5.0,
                wide: WIDE,
                min_area: 300.0,
                no_shore: true,
                no_long: true,
                old: true,
                first: t == 0,
                last: t == last,
                join,
                brick: Some(BRICKROAD),
                ..GridPlan::default()
            }
        };
        self.lines.iter().enumerate().map(belt).collect()
    }
    /// Places worth a look, for the menu.
    pub fn views(&self, city: &mut City) {
        let (canal, a) = (self.banks[1] + CANAL / 2.0, PI * 0.69);
        let p = on_arc(canal, a);
        city.view("canal", "Ring canal", [p[0], 5.0, p[1]], atan2(-sin(a), -cos(a)) + 0.12, 0.34, 185.0);
        let (fort, last) = (&self.fort, self.sectors - 1);
        let mid = fort.platforms[if has_mill(last) { last } else { last - 1 }].mid;
        let (p, inward) = (fort.at(mid, 30.0), atan2(cos(mid), -sin(mid)));
        city.view("mill", "Windmill", [p[0], 19.0, p[1]], inward + 0.75, 0.24, 170.0);
        let p = fort.at(fort.platforms[last - 1].mid, 40.0);
        city.view("moat", "Star moat", [p[0], 4.0, p[1]], inward + 0.1, 0.62, 560.0);
        let p = on_arc(canal, PI);
        city.view("drawbridge", "Drawbridge", [p[0], 6.0, p[1]], -0.45, 0.34, 120.0);
    }
}
