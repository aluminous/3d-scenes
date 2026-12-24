//! Front and back of the bus: panels with the glass let into them, lamps, plates, bumpers, mirrors.

use super::{EAVES, HALF_LENGTH, HALF_WIDTH, LOWER_WINDOWS, RIDGE, TOP_HALF, UPPER_WINDOWS, nose, roof};
use crate::builder::M;
use crate::cars::lamp::{Lamp, round_lamp};
use crate::cars::{End, SIDES, span};
use crate::kit::{Detail, Finish, Kit, Pad, Sheet, Uv, away_from, grid, thick, towards};
use crate::math::{Vec3, along, lerp, v3};
use crate::props::finish::*;

/// Two windows of the same size with a post between them.
struct Pair {
    /// How far to the side they reach, as a share of half the width of the bus.
    reach: f64,
    y: [f64; 2],
    /// The number of the one on the right, by which the shader tells them apart; the one on the left comes next.
    first: u8,
}

const UPSTAIRS: Pair = Pair { reach: 0.87, y: UPPER_WINDOWS, first: 200 };
const WINDSCREEN: Pair = Pair { reach: 0.87, y: [1.30, 2.28], first: 202 };
const BACK_WINDOWS: Pair = Pair { reach: 0.6, y: LOWER_WINDOWS, first: 204 };
/// Half the width of the post, as a share of half the width of the bus.
const POST: f64 = 0.03;

impl Pair {
    /// Whether there is glass at a place across, as a share of half the width, and at a height.
    fn is_glass(&self, across: f64, y: f64) -> bool {
        (POST..self.reach).contains(&across.abs()) && (self.y[0]..self.y[1]).contains(&y)
    }
}

pub fn end(kit: &mut Kit, detail: Detail, end: End) {
    let downstairs = if end == End::Front { WINDSCREEN } else { BACK_WINDOWS };
    let mut panel = Panel { kit, detail, end, windows: [UPSTAIRS, downstairs] };
    panel.wall();
    panel.glass();
    panel.cover([-0.74, 0.74], [2.50, 2.82], 0.014, 3, DESTINATION);
    for side in SIDES {
        match end {
            End::Front => panel.front_lamps(side),
            End::Back => panel.back_lamps(side),
        }
    }
    if detail != Detail::Coarse {
        let plate = if end == End::Front { [0.56, 0.67] } else { [1.12, 1.23] };
        panel.cover([-0.26, 0.26], plate, 0.018, 1, NUMBER_PLATE);
        panel.bumper();
    }
    if detail == Detail::Fine && end == End::Front {
        panel.wipers();
        for side in SIDES {
            mirror(kit, side);
        }
    }
}

/// The front or the back at work.
struct Panel<'a> {
    kit: &'a mut Kit,
    detail: Detail,
    end: End,
    windows: [Pair; 2],
}

/// The point of the front or the back at `x` and `y`, `out` meters in front of it.
fn on(end: End, x: f64, y: f64, out: f64) -> Vec3 {
    v3(x, y, end.sign() * (nose(x, y) + out))
}

impl Panel<'_> {
    /// The painted wall with its holes for the windows, and what closes the gap up to the roof.
    fn wall(&mut self) {
        let (coarse, end, windows) = (self.detail == Detail::Coarse, self.end, &self.windows);
        let across: &[f64] = if coarse {
            &[1., 0.5, 0., -0.5, -1.]
        } else {
            &[1., 0.96, 0.87, 0.6, POST, -POST, -0.6, -0.87, -0.96, -1.]
        };
        // the upper rows have the outline of the roof
        let ([y2, y3], [y0, y1]) = (windows[0].y, windows[1].y);
        let levels = [0.34, 0.80, y0, y1, 2.46, 2.86, y2, y3, 4.02, 4.13, 4.22];
        let half = |y: f64| {
            along(&[[4.02, HALF_WIDTH], [4.13, HALF_WIDTH - 0.03], [4.22, HALF_WIDTH - 0.10], [EAVES, TOP_HALF]], y)
        };
        let point = |y: f64, u: f64| on(end, u * HALF_WIDTH, y, 0.).with_x(u * half(y));
        let wall = grid(levels.into_iter().map(Some).chain([None]), across, |level, &u| {
            point(level.unwrap_or_else(|| roof(u)), u)
        });
        let cells = |row: usize, column: usize| {
            // the row above the last level is the one below the roof
            let y = levels.get(row + 1).map_or(EAVES, |above| (levels[row] + above) / 2.);
            let u = (across[column] + across[column + 1]) / 2.;
            (coarse || !windows.iter().any(|pair| pair.is_glass(u, y))).then_some(M::Paint)
        };
        self.kit.sheet(&wall, BUS_SIDE, Sheet { cells: Some(&cells), uv: Uv::Xy, ..towards(end.way()) });

        // the edge is bowed, the roof ends in straight lines
        let gap = grid([true, false], across, |edge, &u| {
            let p = point(roof(u), u);
            let straight = lerp(nose(0., RIDGE), nose(HALF_WIDTH, EAVES), u.abs());
            if edge { p } else { p.with_z(end.sign() * straight) }
        });
        self.kit.sheet(&gap, BUS_ROOF, Sheet { uv: Uv::Zx, ..towards(Vec3::Y) });
    }

    fn glass(&mut self) {
        for side in [-1., 1.] {
            for i in 0..2 {
                let Pair { reach, y, first } = self.windows[i];
                let x = span(side, [0.035, HALF_WIDTH * reach]);
                if self.detail == Detail::Coarse {
                    self.cover(x, y, 0.02, 3, lit_window(first + u8::from(side > 0.)));
                } else {
                    self.cover(x, y, -0.012, 3, CLEAR_GLASS);
                }
            }
        }
    }

    /// Covers a rectangle, `out` meters in front of the wall. It bends in as many parts as `steps` says.
    fn cover(&mut self, [x0, x1]: [f64; 2], y: [f64; 2], out: f64, steps: u32, finish: Finish) {
        let patch = grid(y, 0..=steps, |y, i| on(self.end, lerp(x0, x1, f64::from(i) / f64::from(steps)), y, out));
        // the pattern reads from left to right for whoever stands in front of it
        let x = if self.end == End::Front { [x0, x1] } else { [x1, x0] };
        let sheet = Sheet { uv: Uv::Within { x, y }, ..towards(self.end.way()) };
        self.kit.sheet(&patch, finish.size(x1 - x0, y[1] - y[0]), sheet);
    }

    fn front_lamps(&mut self, side: f64) {
        let lamp = Lamp {
            at: [side * 0.84, 0.86],
            sides: if self.detail == Detail::Fine { 18 } else { 8 },
            ring: &[[0.135, -0.02], [0.13, 0.022], [0.116, 0.024], [0.112, 0.010]],
            glass: &[[0.112, 0.012], [0.06, 0.026], [0.001, 0.030]],
            finish: HEADLAMP.size(0.11, 0.11),
        };
        round_lamp(self.kit, &lamp, |x, y, out| on(End::Front, x, y, out));
        self.cover(span(side, [0.98, 1.08]), [0.80, 0.92], 0.02, 1, AMBER_LAMP);
    }

    fn back_lamps(&mut self, side: f64) {
        let x = span(side, [0.86, 1.02]);
        self.cover(x, [0.70, 0.86], 0.02, 1, RED_LAMP);
        self.cover(x, [0.88, 0.98], 0.02, 1, AMBER_LAMP);
    }

    fn bumper(&mut self) {
        let across = [1., 0.93, 0.6, 0., -0.6, -0.93, -1.];
        let bar = grid([[0.33, -0.02], [0.35, 0.05], [0.50, 0.06], [0.53, -0.02]], across, |[y, out], u| {
            on(self.end, u * HALF_WIDTH, y, out).with_x(u * (HALF_WIDTH + 0.01))
        });
        self.kit.sheet(&bar, RUBBER, away_from(v3(0., 0.42, 0.)));
    }

    /// Two wipers at rest.
    fn wipers(&mut self) {
        for foot in [0.62, -0.12] {
            let points = [[foot, 1.31], [foot - 0.18, 1.36], [foot - 0.60, 1.40]];
            let points = points.map(|[x, y]| thick(on(self.end, x, y, 0.016), 0.008));
            self.kit.pipe(&points, 4, RUBBER);
        }
    }
}

/// An outside mirror on a long arm.
fn mirror(kit: &mut Kit, side: f64) {
    let out = side * (HALF_WIDTH + 0.16);
    let arm = [
        [side * (HALF_WIDTH - 0.05), 2.36, HALF_LENGTH - 0.08, 0.013],
        [out, 2.38, HALF_LENGTH + 0.10, 0.013],
        [out, 2.10, HALF_LENGTH + 0.12, 0.013],
    ];
    kit.pipe(&arm, 5, RUBBER);
    let middle = v3(out, 1.98, HALF_LENGTH + 0.12);
    kit.pad(Pad::new(middle, [0.085, 0.15, 0.03], 0.025), RUBBER);
    let glass = grid([-0.13, 0.13], [-0.07, 0.07], |y, x| middle + v3(x, y, -0.032));
    kit.sheet(&glass, MIRROR, towards(-Vec3::Z));
}
