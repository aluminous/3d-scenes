//! Nose and tail of a car: grilles, lamps and number plates.

use super::lamp::{Lamp, round_lamp};
use super::plans::Face;
use super::shape::Shape;
use super::{End, SIDES};
use crate::kit::{Detail, Finish, Kit, Sheet, Uv, grid, towards};
use crate::props::finish::*;

/// What a grille is made of. The shader knows them by number.
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum Bars {
    Slats = 1,
    Upright = 2,
    Mesh = 3,
}

pub fn grille(width: f64, bars: Bars) -> Finish {
    GRILLE.size(width, f64::from(bars as u8))
}

pub fn ends(kit: &mut Kit, car: &Shape) {
    let mut nose = Panel { kit, car, end: End::Front };
    match car.plan.face {
        Face::TwinLamps => nose.twin_lamps(),
        Face::SquareLamps => nose.square_lamps(),
        Face::RoundLamps => nose.round_lamps(),
        Face::Van => nose.van_lamps(),
    }
    let foot = if car.is_van() { 0.74 } else { car.waist_of(End::Back) - 0.225 };
    let mut tail = Panel { kit, car, end: End::Back };
    for side in SIDES {
        if car.is_van() {
            tail.stacked_lamps(side, foot);
        } else {
            tail.lamps_in_a_row(side, foot);
        }
    }
    plates(kit, car, foot);
}

/// Number plates, and the strip above the one at the back, by which the lid is opened. `foot` is the lower edge of the lamps
/// at the back.
fn plates(kit: &mut Kit, car: &Shape, foot: f64) {
    if car.detail != Detail::Coarse {
        let mut tail = Panel { kit, car, end: End::Back };
        tail.cover_flat([-0.265, 0.265], [foot + 0.004, foot + 0.114], 0.016, NUMBER_PLATE);
        let mut nose = Panel { kit, car, end: End::Front };
        nose.cover_flat([-0.262, 0.262], [0.312, 0.408], 0.026, NUMBER_PLATE);
    }
    if car.detail == Detail::Fine {
        let mut tail = Panel { kit, car, end: End::Back };
        tail.cover([-0.18, 0.18], [foot + 0.135, foot + 0.155], 0.022, car.lamp_trim());
    }
}

/// The nose or the tail at work. Places on it are given by x, to the left of the driver, and y.
struct Panel<'a> {
    kit: &'a mut Kit,
    car: &'a Shape,
    end: End,
}

impl Panel<'_> {
    /// Half its width.
    fn half(&self) -> f64 {
        self.car.half_width_of(self.end)
    }

    /// Covers a rectangle, `out` meters in front of the panel.
    fn cover(&mut self, x: [f64; 2], y: [f64; 2], out: f64, finish: Finish) {
        let (columns, rows) = self.bends(x, y);
        self.lay(&columns, &rows, out, finish.size((x[1] - x[0]).abs(), y[1] - y[0]));
    }

    /// The same, but flat, whatever the panel does behind it.
    fn cover_flat(&mut self, x: [f64; 2], y: [f64; 2], out: f64, finish: Finish) {
        self.lay(&x, &y, out, finish.size(x[1] - x[0], y[1] - y[0]));
    }

    fn grille(&mut self, x: [f64; 2], y: [f64; 2], bars: Bars) {
        let (columns, rows) = self.bends(x, y);
        self.lay(&columns, &rows, 0.004, grille(x[1] - x[0], bars));
    }

    /// A frame round a rectangle.
    fn frame(&mut self, [a, b]: [f64; 2], [y0, y1]: [f64; 2], width: f64, out: f64, finish: Finish) {
        let (left, right) = (a.min(b), a.max(b));
        let high = [y0 - width, y1 + width];
        self.cover([a, b], [y1, y1 + width], out, finish);
        self.cover([a, b], [y0 - width, y0], out, finish);
        self.cover([left - width, left], high, out, finish);
        self.cover([right, right + width], high, out, finish);
    }

    /// Where a rectangle has to bend to follow the panel: at the ribs and at the levels of the body.
    fn bends(&self, x: [f64; 2], y: [f64; 2]) -> (Vec<f64>, Vec<f64>) {
        let ribs = self.car.ribs.iter().filter(|rib| rib.end == Some(self.end)).map(|rib| rib.x);
        let both_sides = ribs.clone().chain(ribs.filter(|&x| x > 0.).map(|x| -x));
        let levels = self.car.levels(0., self.car.waist_of(self.end));
        (between(x, both_sides), between(y, levels))
    }

    fn lay(&mut self, columns: &[f64], rows: &[f64], out: f64, finish: Finish) {
        let (car, end) = (self.car, self.end);
        let patch = grid(rows, columns, |&y, &x| car.on_end(end, x, y, out));
        let (x0, x1) = (columns[0], columns[columns.len() - 1]);
        // the pattern reads from left to right for whoever stands in front of the panel
        let x = if end == End::Front { [x0, x1] } else { [x1, x0] };
        let uv = Uv::Within { x, y: [rows[0], rows[rows.len() - 1]] };
        self.kit.sheet(&patch, finish, Sheet { uv, ..towards(end.way()) });
    }

    // ---------------------------------------------------------------- at the front

    /// Height of the grille of a car, which reaches up to just below the hood.
    fn grille_height(&self) -> [f64; 2] {
        [0.555, self.car.waist_of(End::Front) - 0.055]
    }

    fn round_lamp(&mut self, x: f64, y: f64, r: f64) {
        let car = self.car;
        let ring = [[r + 0.017, -0.02], [r + 0.014, 0.016], [r + 0.002, 0.019], [r - 0.003, 0.006]];
        let glass = [[r, 0.007], [r * 0.66, 0.017], [r * 0.33, 0.022], [0.001, 0.024]];
        let lamp = Lamp {
            at: [x, y],
            sides: car.detail.of([18, 9, 5]),
            ring: if car.detail == Detail::Coarse { &[] } else { &ring },
            glass: if car.detail == Detail::Fine { &glass } else { &[[r, 0.012], [0.001, 0.022]] },
            finish: HEADLAMP.size(r, r),
        };
        round_lamp(self.kit, &lamp, |x, y, out| car.on_end(End::Front, x, y, out + 0.008));
    }

    /// The emblem of the maker.
    fn badge(&mut self, half: f64, y: [f64; 2], out: f64) {
        self.cover([-half, half], y, out, CHROME);
    }

    /// A patch at one side of the panel, from `a` to `b` meters away from its edge.
    fn at_edge(&mut self, side: f64, [a, b]: [f64; 2], y: [f64; 2], out: f64, finish: Finish) {
        let half = self.half();
        self.cover([side * (half - a), side * (half - b)], y, out, finish);
    }

    fn twin_lamps(&mut self) {
        let half = self.half();
        let (x, y) = ([-half + 0.10, half - 0.10], self.grille_height());
        let middle = (y[0] + y[1]) / 2.;
        self.grille(x, y, Bars::Slats);
        for side in SIDES {
            self.round_lamp(side * (half - 0.195), middle, 0.078);
            if self.car.detail != Detail::Coarse {
                self.round_lamp(side * (half - 0.375), middle, 0.070);
            }
        }
        if self.car.detail == Detail::Fine {
            self.frame(x, y, 0.010, 0.012, CHROME);
            self.badge(0.035, [middle - 0.03, middle + 0.03], 0.014);
        }
        for side in SIDES {
            self.at_edge(side, [0.33, 0.17], [0.40, 0.445], 0.012, AMBER_LAMP);
        }
    }

    fn square_lamps(&mut self) {
        let half = self.half();
        let y = self.grille_height();
        let fine = self.car.detail == Detail::Fine;
        self.grille([-half + 0.34, half - 0.34], y, Bars::Upright);
        for side in SIDES {
            self.at_edge(side, [0.33, 0.13], y, 0.010, SQUARE_HEADLAMP);
            self.at_edge(side, [0.12, 0.03], y, 0.008, AMBER_LAMP);
            if fine {
                self.frame([side * (half - 0.33), side * (half - 0.13)], y, 0.009, 0.015, CHROME);
            }
        }
        if fine {
            self.frame([-half + 0.35, half - 0.35], y, 0.010, 0.012, CHROME);
        }
    }

    fn round_lamps(&mut self) {
        let half = self.half();
        let [y0, y1] = self.grille_height();
        let middle = (y0 + y1) / 2.;
        self.grille([-half + 0.09, half - 0.09], [y0 - 0.01, y1], Bars::Mesh);
        for side in SIDES {
            self.round_lamp(side * (half - 0.22), middle, 0.088);
            self.at_edge(side, [0.36, 0.20], [0.395, 0.44], 0.012, AMBER_LAMP);
        }
        if self.car.detail == Detail::Fine {
            self.badge(0.030, [middle - 0.025, middle + 0.025], 0.012);
        }
    }

    fn van_lamps(&mut self) {
        let half = self.half();
        for side in SIDES {
            self.round_lamp(side * (half - 0.24), 0.71, 0.098);
            self.at_edge(side, [0.16, 0.05], [0.885, 0.945], 0.010, AMBER_LAMP);
        }
        let (x, y) = ([-0.36, 0.36], [0.60, 0.82]);
        self.grille(x, y, Bars::Slats);
        if self.car.detail == Detail::Fine {
            self.frame(x, y, 0.010, 0.010, DARK);
            self.badge(0.055, [0.90, 0.965], 0.010);
        }
    }

    // ---------------------------------------------------------------- at the back

    /// From the middle outwards: white, red, amber.
    fn lamps_in_a_row(&mut self, side: f64, foot: f64) {
        let (outer, y) = (self.half() - 0.035, [foot, foot + 0.115]);
        let width = self.car.plan.tail_lamps;
        let inner = outer - width;
        for ([a, b], finish) in [([0., 0.22], WHITE_LAMP), ([0.22, 0.68], RED_LAMP), ([0.68, 1.], AMBER_LAMP)] {
            self.cover([side * (inner + width * a), side * (inner + width * b)], y, 0.012, finish);
        }
        if self.car.detail == Detail::Fine {
            self.frame([side * inner, side * outer], y, 0.007, 0.016, self.car.lamp_trim());
        }
    }

    /// From below: red, amber, white.
    fn stacked_lamps(&mut self, side: f64, foot: f64) {
        let outer = self.half() - 0.085;
        let x = [side * (outer - self.car.plan.tail_lamps), side * outer];
        self.cover(x, [foot, foot + 0.13], 0.012, RED_LAMP);
        self.cover(x, [foot + 0.13, foot + 0.19], 0.012, AMBER_LAMP);
        self.cover(x, [foot + 0.19, foot + 0.26], 0.012, WHITE_LAMP);
    }
}

/// `a` and `b`, and the values of `list` that lie between them, in order.
fn between([a, b]: [f64; 2], list: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut inner: Vec<_> = list.filter(|v| (v - a) * (b - v) > 1e-5).collect();
    inner.sort_by(f64::total_cmp);
    if a > b {
        inner.reverse();
    }
    [vec![a], inner, vec![b]].concat()
}
