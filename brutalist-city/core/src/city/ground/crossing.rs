//! At a crossing the pavement reaches out to the lanes: a dropped curb with studded slabs in the middle, rounded
//! corners, and a bed of flowers on either hand.

use super::laid;
use crate::builder::{Builder, Face, M};
use crate::city::planting::bed;
use crate::city::shapes::map_pattern;
use crate::city::site::{Site, heading};
use crate::kinds::{Kind, Plant};
use crate::math::{PI, Rng, hash};
use crate::path::cross_at;
use std::f64::consts::FRAC_PI_2;

/// The height of the pavement; how high the dropped curb is at the road and where it goes over into the slabs.
const TOP: f64 = 0.16;
const LOW: f64 = 0.018;
const RAMP: f64 = 0.045;
/// Meters from the middle of the road: the new curb, and the old one behind it.
const CURB: f64 = 5.45;
const BACK: f64 = 8.02;
/// The width of the curbstones.
const STONE: f64 = 0.3;
/// Half the width of the dropped part, and how far from the middle it has come up again.
const HALF: f64 = 2.2;
const FLARE: f64 = 3.3;
/// Where the curb begins to turn back to the old line, and how wide that corner is.
const CORNER: f64 = 5.3;
const RADIUS: f64 = 1.7;

/// Meters from the middle of the road, meters along from the middle of the crossing, height.
type Spot = [f64; 3];

/// A corner of a face and its place on the pattern.
type Pinned = (Spot, [f64; 2]);

/// One end of the crossing.
struct End<'a> {
    site: &'a Site,
    /// How far along the avenue the crossing is.
    z: f64,
    /// 1 to the left of the road, -1 to the right.
    side: f64,
    /// The seed that chooses the kind of slabs.
    paving: f64,
}

pub fn crossing(b: &mut Builder, rng: &mut Rng, site: &Site, paving: f64) {
    if site.i & 1 == 0 {
        return;
    }
    let Some(z) = cross_at((site.i - 1) / 2) else { return };
    for side in [1., -1.] {
        let end = End { site, z, side, paving };
        end.dropped_curb(b);
        for way in [1., -1.] {
            end.flank(b, way);
            end.flowers(b, rng, way);
        }
        // the beacon stands where the traffic comes from
        let at = site.at(side * 5.98, z + side * 3.55);
        b.prop(Kind::Beacon, [at.x, TOP, at.y], 0., 1., hash(site.i, 97), 1.);
    }
    b.tone = laid::SLABS;
}

impl End<'_> {
    fn face(&self, b: &mut Builder, corners: [Pinned; 4], seed: f64, e: f64, tone: i32) {
        b.tone = tone;
        let at = corners.map(|([o, d, y], _)| self.site.point(self.side * o, y, self.z + d));
        b.quad(at, Face::new([0.; 4], [-2.4; 2], M::Pave, seed).e([e, 0., 0., e]));
        map_pattern(b, corners.map(|(_, uv)| uv));
    }

    /// A piece of pavement. The corners are the near and the far one at the greater distance along the road, then the
    /// far and the near one at the lesser. `mirrored` says that this order has to be turned round to face up.
    fn slabs(&self, b: &mut Builder, corners: [Spot; 4], mirrored: bool, tone: i32) {
        let start = self.site.pattern(self.z);
        let pinned = corners.map(|spot| (spot, [self.side * spot[0], start + spot[1]]));
        self.face(b, turned(pinned, mirrored), self.paving, 1., tone);
    }

    /// The same as a rectangle: `y` is the height of its corners.
    fn rectangle(&self, b: &mut Builder, [o0, o1]: [f64; 2], [d0, d1]: [f64; 2], y: [f64; 4], tone: i32) {
        let corners = [[o0, d1, y[0]], [o1, d1, y[1]], [o1, d0, y[2]], [o0, d0, y[3]]];
        self.slabs(b, corners, self.side < 0., tone);
    }

    /// The face of the curb between two points on its upper edge, as one sees it from the road. `u` is how far along
    /// the curbstones they are.
    fn curb_face(&self, b: &mut Builder, from: Spot, to: Spot, [u0, u1]: [f64; 2]) {
        let foot = |[o, d, _]: Spot| [o, d, 0.];
        let mut corners = [(from, [TOP, u0]), (foot(from), [0., u0]), (foot(to), [0., u1]), (to, [TOP, u1])];
        if self.side < 0. {
            corners.reverse();
        }
        self.face(b, corners, 0.99, 0.9, laid::CURB);
    }

    fn dropped_curb(&self, b: &mut Builder) {
        let across = [-HALF, HALF];
        let stud = CURB + 0.75;
        self.rectangle(b, [CURB, CURB + 0.15], across, [LOW, RAMP, RAMP, LOW], laid::CURB);
        self.rectangle(b, [CURB + 0.15, stud], across, [RAMP, TOP, TOP, RAMP], laid::STUDS);
        self.rectangle(b, [stud, stud + 0.8], across, [TOP; 4], laid::STUDS);
        self.rectangle(b, [stud + 0.8, BACK], across, [TOP; 4], laid::SLABS);
        self.curb_face(b, [CURB, -HALF, LOW], [CURB, HALF, LOW], across);
    }

    /// What lies to one side of the dropped part: it comes up again, goes on straight and turns back round a corner.
    fn flank(&self, b: &mut Builder, way: f64) {
        let mut rising = |o: [f64; 2], [low, high]: [f64; 2], tone: i32| {
            let (d, y) = if way > 0. {
                ([HALF, FLARE], [TOP, TOP, high, low])
            } else {
                ([-FLARE, -HALF], [low, high, TOP, TOP])
            };
            self.rectangle(b, o, d, y, tone);
        };
        rising([CURB, CURB + 0.15], [LOW, RAMP], laid::CURB);
        rising([CURB + 0.15, CURB + 0.75], [RAMP, TOP], laid::SLABS);
        rising([CURB + 0.75, BACK], [TOP, TOP], laid::SLABS);

        let (low, high) = ([CURB, way * HALF, LOW], [CURB, way * FLARE, TOP]);
        let [from, to] = if way > 0. { [low, high] } else { [high, low] };
        self.curb_face(b, from, to, [0., FLARE - HALF]);
        let mirrored = self.side * way < 0.;
        let mut u = 0.;
        let line = curb_line(way);
        for pair in line.windows(2) {
            let ([outer0, inner0], [outer1, inner1]) = (pair[0], pair[1]);
            let next = u + (outer1[0] - outer0[0]).hypot(outer1[1] - outer0[1]);
            if way > 0. {
                self.curb_face(b, outer0, outer1, [u, next]);
            } else {
                self.curb_face(b, outer1, outer0, [next, u]);
            }
            let stone = [(outer1, [0., next]), (inner1, [STONE, next]), (inner0, [STONE, u]), (outer0, [0., u])];
            self.face(b, turned(stone, mirrored), 0.99, 1., laid::CURB);
            // the pavement behind it, unless the curb runs straight back here
            if (inner1[1] - inner0[1]).abs() > 1e-3 {
                let corners = [inner1, [BACK, inner1[1], TOP], [BACK, inner0[1], TOP], inner0];
                self.slabs(b, corners, mirrored, laid::SLABS);
            }
            u = next;
        }
    }

    fn flowers(&self, b: &mut Builder, rng: &mut Rng, way: f64) {
        use Plant::{Fern, Flowers, Grass};
        const MIXES: [&[Plant]; 3] = [&[Flowers, Grass], &[Flowers, Flowers], &[Grass, Flowers, Fern]];
        let z = self.z + way * 4.85;
        let at = self.site.at(self.side * 7.12, z);
        b.tone = laid::SLABS;
        b.push(at.x, TOP, at.y, heading(self.z) + if self.side > 0. { PI } else { 0. });
        let mix = rng.pick(&MIXES);
        bed(b, rng, [-0.62, 0.62], [0., 0.36], [-1.05, 1.05], mix, 2.2);
        b.pop();
    }
}

/// Puts the corners in the order in which they face up on the other side of the road.
fn turned([a, b, c, d]: [Pinned; 4], mirrored: bool) -> [Pinned; 4] {
    if mirrored { [b, a, d, c] } else { [a, b, c, d] }
}

/// The outer and the inner edge of the curbstones, from where the curb has come up to where it meets the old one.
fn curb_line(way: f64) -> Vec<[Spot; 2]> {
    const STEPS: i32 = 6;
    let center = CURB + RADIUS;
    let mut line =
        vec![[[CURB, FLARE, TOP], [CURB + STONE, FLARE, TOP]], [[CURB, CORNER, TOP], [CURB + STONE, CORNER, TOP]]];
    for k in 1..=STEPS {
        let (s, c) = (f64::from(k) / f64::from(STEPS) * FRAC_PI_2).sin_cos();
        line.push([RADIUS, RADIUS - STONE].map(|r| [center - r * c, CORNER + r * s, TOP]));
    }
    line.push([RADIUS, RADIUS - STONE].map(|r| [BACK, CORNER + r, TOP]));
    line.into_iter().map(|edges| edges.map(|[o, d, y]| [o, way * d, y])).collect()
}
