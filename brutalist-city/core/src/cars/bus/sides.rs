//! The sides of the bus: panels, two rows of windows, wheels in their arches. Each comes with its half of the roof.

use super::{
    ARCH, DOORWAY, EAVES, FLAT, HALF_LENGTH, HALF_WIDTH, LOWER_WINDOWS, RIDGE, TOP_HALF, UPPER_WINDOWS, WHEEL, arch,
    nose,
};
use crate::cars::wheel::{Wheel, wheel};
use crate::fleet::bus::WHEELS;
use crate::kit::{Detail, Finish, Kit, Sheet, Uv, away_from, grid, towards};
use crate::math::{PI, Vec3, lerp, round, v3};
use crate::props::finish::*;

/// Windows side by side.
struct Row {
    y: [f64; 2],
    z: [f64; 2],
    count: u8,
    /// The number of its first window, by which the shader tells them apart.
    first: u8,
}

const LOWER: Row = Row { y: LOWER_WINDOWS, z: [0.50 - HALF_LENGTH, HALF_LENGTH - 1.86], count: 5, first: 0 };
const UPPER: Row = Row { y: UPPER_WINDOWS, z: [0.34 - HALF_LENGTH, HALF_LENGTH - 0.34], count: 7, first: 100 };
/// A narrow one between the door and the front.
const BEFORE_DOOR: Row = Row { y: LOWER_WINDOWS, z: [DOORWAY[1], FLAT], count: 1, first: 200 };

/// `side` is 1 on the left, -1 on the right, where the door is.
pub fn side(kit: &mut Kit, detail: Detail, side: f64) {
    let has_door = side < 0.;
    let mut wall = Wall { kit, detail, side };
    wall.skirt(has_door);
    wall.row(&LOWER, if has_door { DOORWAY[0] } else { FLAT });
    wall.row(&UPPER, FLAT);
    if has_door {
        wall.windows(&BEFORE_DOOR);
    }
    wall.panel([LOWER_WINDOWS[1], 2.42], [-FLAT, FLAT]);
    wall.panel([2.42, UPPER_WINDOWS[0]], [-FLAT, FLAT]);
    wall.panel([UPPER_WINDOWS[1], 4.02], [-FLAT, FLAT]);
    wall.roof();
    for axle in WHEELS {
        if detail != Detail::Coarse {
            wall.arch(axle);
        }
        let place =
            Wheel { side, x: HALF_WIDTH - 0.16, z: axle, radius: WHEEL, width: 0.27, steers: axle > 0., heavy: true };
        wheel(wall.kit, detail, place);
    }
}

/// One side at work.
struct Wall<'a> {
    kit: &'a mut Kit,
    detail: Detail,
    side: f64,
}

/// A point inside, which all of the walls face away from.
const HEART: Vec3 = v3(0., 2., 0.);

impl Wall<'_> {
    /// The point at `y` and `z`, `out` meters outside.
    fn at(&self, y: f64, z: f64, out: f64) -> Vec3 {
        v3(self.side * (HALF_WIDTH + out), y, z)
    }

    /// A painted panel. Where it reaches the front or the back it ends where that stands.
    fn panel(&mut self, y: [f64; 2], [back, front]: [f64; 2]) {
        let tip = |y: f64, z: f64| if z.abs() < FLAT { z } else { z.signum() * nose(HALF_WIDTH, y) };
        let steps = if self.detail == Detail::Coarse { 1. } else { round((front - back) / 1.6).max(1.) };
        let wall =
            grid(y, 0..=steps as u32, |y, i| self.at(y, lerp(tip(y, back), tip(y, front), f64::from(i) / steps), 0.));
        self.kit.sheet(&wall, BUS_SIDE, away_from(HEART));
    }

    /// The panels below the windows, with the arches cut out.
    fn skirt(&mut self, has_door: bool) {
        let steps = if self.detail == Detail::Coarse { 3 } else { 8 };
        let mut ribs = vec![-FLAT, FLAT];
        for axle in WHEELS {
            ribs.extend((0..=steps).map(|i| axle - ARCH * 0.999 * (f64::from(i) / f64::from(steps) * PI).cos()));
        }
        if has_door {
            ribs.extend(DOORWAY);
        }
        ribs.sort_by(f64::total_cmp);
        for pair in ribs.windows(2) {
            let (back, front) = (pair[0], pair[1]);
            let in_doorway = has_door && back >= DOORWAY[0] - 0.001 && front <= DOORWAY[1] + 0.001;
            if in_doorway || front - back <= 0.004 {
                continue;
            }
            let strip = grid([None, Some(LOWER_WINDOWS[0])], [back, front], |top: Option<f64>, z| {
                self.at(top.unwrap_or_else(|| arch(z, 0.34)), z, 0.)
            });
            self.kit.sheet(&strip, BUS_SIDE, away_from(HEART));
        }
    }

    /// The windows of a deck, and the wall behind and in front of them up to `end`.
    fn row(&mut self, row: &Row, end: f64) {
        self.panel(row.y, [-FLAT, row.z[0]]);
        self.panel(row.y, [row.z[1], end]);
        self.windows(row);
    }

    fn windows(&mut self, row: &Row) {
        const POST: f64 = 0.045;
        let ([low, high], [back, front]) = (row.y, row.z);
        let width = (front - back) / f64::from(row.count);
        let size = |finish: Finish| finish.size(width - 2. * POST, high - low);
        if self.detail == Detail::Coarse {
            // a whole wall, and the windows in front of it, lit from within
            self.panel(row.y, row.z);
        }
        for i in 0..row.count {
            let start = back + f64::from(i) * width;
            let end = start + width;
            if self.detail == Detail::Coarse {
                self.pane(row.y, [start + 0.03, end - 0.03], 0.010, size(lit_window(row.first + i)));
                continue;
            }
            self.panel(row.y, [start, start + POST]);
            self.panel(row.y, [end - POST, end]);
            let between = [start + POST, end - POST];
            self.pane(row.y, between, -0.015, size(CLEAR_GLASS));
            if self.detail == Detail::Fine {
                // the frame, and the bar below the part that opens
                for y in [[low, low + 0.018], [high - 0.018, high], [high - 0.235, high - 0.215]] {
                    let bar = grid(y, between, |y, z| self.at(y, z, 0.002));
                    self.kit.sheet(&bar, RUBBER, away_from(HEART));
                }
            }
        }
    }

    fn pane(&mut self, y: [f64; 2], z: [f64; 2], out: f64, finish: Finish) {
        let pane = grid(y, z, |y, z| self.at(y, z, out));
        self.kit.sheet(&pane, finish, Sheet { uv: Uv::Whole, ..away_from(HEART) });
    }

    /// Half of the roof, from the edge to the middle.
    fn roof(&mut self) {
        // how far out, how high
        let profile =
            [[HALF_WIDTH, 4.02], [HALF_WIDTH - 0.03, 4.13], [HALF_WIDTH - 0.10, 4.22], [TOP_HALF, EAVES], [0., RIDGE]];
        let roof = grid(profile, [-1., 0., 1.], |[x, y], end: f64| {
            // its middle reaches out as far as the bow of the front and of the back
            let reach = nose(if x == 0. { 0. } else { HALF_WIDTH }, y);
            v3(self.side * x, y, end * reach)
        });
        self.kit.sheet(&roof, BUS_ROOF, Sheet { uv: Uv::Zx, ..away_from(v3(0., 3., 0.)) });
    }

    /// The arch over a wheel: the dark inside, and a rubber lip.
    fn arch(&mut self, axle: f64) {
        let steps = if self.detail == Detail::Fine { 14 } else { 7 };
        // half rings, each with its radius and how far out it is
        let rings = |rings: &[[f64; 2]]| {
            grid(rings, 0..=steps, |&[radius, out], i| {
                let (sin, cos) = (f64::from(i) / f64::from(steps) * PI).sin_cos();
                self.at(WHEEL + sin * radius, axle - cos * radius, out)
            })
        };
        let tunnel = rings(&[[ARCH, -0.01], [ARCH, -0.42]]);
        let back = rings(&[[ARCH, -0.40], [0.02, -0.40]]);
        let lip = rings(&[[ARCH + 0.03, 0.002], [ARCH + 0.015, 0.012], [ARCH - 0.004, 0.008]]);
        self.kit.sheet(&tunnel, DARK, away_from(self.at(WHEEL + 4., axle, 0.)));
        self.kit.sheet(&back, DARK, towards(Vec3::X * self.side));
        self.kit.sheet(&lip, RUBBER, away_from(v3(0., WHEEL, axle)));
    }
}
