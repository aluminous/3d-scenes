//! The cabin of a car: pillars and frames round open windows, the glass in them, and the roof.

use super::shape::Shape;
use super::{End, SIDES, on_side};
use crate::builder::M;
use crate::kit::{Detail, Finish, Kit, Pad, Sheet, Uv, away_from, grid, thick, towards};
use crate::math::{Vec3, lerp, v3};
use crate::props::finish::*;

/// Where the glass ends at the sides, and at the front and the back, as a share of the height of the cabin.
const SIDE_HEAD: f64 = 0.915;
const SCREEN_HEAD: f64 = 0.94;

/// Where the glass begins.
fn sill(car: &Shape) -> f64 {
    if car.is_van() { 0.10 } else { 0.045 }
}

// -------------------------------------------------------------------- the sides

/// The pillars and the windows of one side.
pub fn side(kit: &mut Kit, car: &Shape, side: f64) {
    let gap = car.plan.gaps[1];
    let (frame, last) = if car.is_van() {
        // its last pillar is a whole wall, with the name of a shop on it
        (CABIN_FRAME.size(gap, 7.), SHOP_SIDE.size(gap, 7.))
    } else {
        (CABIN_FRAME.size(gap, 1.), CABIN_FRAME.size(gap, 1.))
    };
    let mut wall = Wall { kit, car, side, frame };
    let mut from = 0.;
    for &[front, back] in car.plan.windows {
        wall.pillar([from, front], frame);
        wall.window([front, back]);
        from = back;
    }
    wall.pillar([from, 1.], last);
}

/// One side of the cabin at work. Places along it are shares of the way from the front to the back, heights are shares of its
/// height.
struct Wall<'a> {
    kit: &'a mut Kit,
    car: &'a Shape,
    side: f64,
    frame: Finish,
}

impl Wall<'_> {
    /// Where pillars and glass bend on their way up.
    fn bends(&self) -> &'static [f64] {
        if self.car.detail == Detail::Fine { &[0., 0.33, 0.66, 1.] } else { &[0., 1.] }
    }

    fn pillar(&mut self, along: [f64; 2], finish: Finish) {
        self.cover(along, [0., 1.], self.bends(), finish);
    }

    fn cover(&mut self, [front, back]: [f64; 2], [low, high]: [f64; 2], bends: &[f64], finish: Finish) {
        let wide = back - front > 0.3 && self.car.detail != Detail::Coarse;
        let steps: &[f64] = if wide { &[0., 0.33, 0.67, 1.] } else { &[0., 1.] };
        let wall = grid(bends, steps, |t, s| self.at(lerp(front, back, *s), lerp(low, high, *t), 0.));
        self.kit.sheet(&wall, finish, away_from(self.car.heart()));
    }

    /// A window with the wall below and above it.
    fn window(&mut self, along: [f64; 2]) {
        let sill = sill(self.car);
        self.cover(along, [0., sill], &[0., 1.], self.frame);
        self.cover(along, [SIDE_HEAD, 1.], &[0., 1.], self.frame);
        self.glass(along, sill);
        if self.car.detail == Detail::Fine {
            self.seal(along, sill);
        }
    }

    fn glass(&mut self, [front, back]: [f64; 2], sill: f64) {
        // far away one does not see through the glass, and it lies in front of the frame
        let coarse = self.car.detail == Detail::Coarse;
        let (finish, out) = if coarse { (DARK_GLASS, 0.004) } else { (CLEAR_GLASS, -0.012) };
        let width = self.at(front, 0.5, 0.).z - self.at(back, 0.5, 0.).z;
        let pane =
            grid(self.bends(), [0., 0.5, 1.], |t, s| self.at(lerp(front, back, s), lerp(sill, SIDE_HEAD, *t), out));
        let sheet = Sheet { uv: Uv::Whole, ..away_from(self.car.heart()) };
        self.kit.sheet(&pane, finish.size(width, 0.42), sheet);
    }

    /// The trim round the glass.
    fn seal(&mut self, [front, back]: [f64; 2], sill: f64) {
        let whole = [sill, SIDE_HEAD];
        for (along, up) in [
            ([front, back], [sill, sill + 0.035]),
            ([front, back], [SIDE_HEAD - 0.03, SIDE_HEAD]),
            ([front, front + 0.008], whole),
            ([back - 0.008, back], whole),
        ] {
            let bar = grid(up, along, |t, s| self.at(s, t, 0.003));
            self.kit.sheet(&bar, self.car.trim(), away_from(self.car.heart()));
        }
    }

    fn at(&self, s: f64, t: f64, out: f64) -> Vec3 {
        on_side(self.side, self.car.on_cabin(s, t, out))
    }
}

// -------------------------------------------------------------------- the front and the back

/// The windscreen and the back window, or the doors that a van has there.
pub fn screens(kit: &mut Kit, car: &Shape) {
    screen(kit, car, End::Front);
    if car.detail == Detail::Fine {
        wipers(kit, car);
    }
    if car.is_van() { back_doors(kit, car) } else { screen(kit, car, End::Back) }
}

/// Places across a window and its frame, 1 at the left side and -1 at the right.
const ACROSS: [f64; 7] = [1., 0.94, 0.55, 0., -0.55, -0.94, -1.];

fn screen(kit: &mut Kit, car: &Shape, end: End) {
    let out_of_cabin = away_from(car.heart());
    let frame = CABIN_FRAME.size(NO_GAP, 1.);
    let glazed = [sill(car), 0.36, 0.68, SCREEN_HEAD];
    let [below, above] = [0., 1.];
    if car.detail == Detail::Coarse {
        let wall = grid([below, above], [1., -1.], |t, u| car.on_screen(end, u, t, 0.));
        kit.sheet(&wall, frame, out_of_cabin);
    } else {
        let levels = [below, glazed[0], glazed[1], glazed[2], glazed[3], above];
        let wall = grid(levels, ACROSS, |t, u| car.on_screen(end, u, t, 0.));
        let hole = |row, column| (1..=3).contains(&row) && (1..=4).contains(&column);
        let cells = |row: usize, column: usize| (!hole(row, column)).then_some(M::Paint);
        kit.sheet(&wall, frame, Sheet { cells: Some(&cells), ..out_of_cabin });
    }
    if car.detail == Detail::Fine {
        seal(kit, car, end);
    }
    let (finish, out) = if car.detail == Detail::Coarse { (DARK_SCREEN, 0.006) } else { (CLEAR_SCREEN, -0.006) };
    let glass = grid(glazed, &ACROSS[1..6], |t, &u| car.on_screen(end, u, t, out));
    kit.sheet(&glass, finish.size(1.2, 0.5), Sheet { uv: Uv::Whole, ..out_of_cabin });
}

/// The rubber round a windscreen or a back window.
fn seal(kit: &mut Kit, car: &Shape, end: End) {
    let sill = sill(car);
    let upright = [sill, SCREEN_HEAD];
    for ([left, right], [low, high]) in [
        ([-0.945, 0.945], [sill - 0.012, sill + 0.030]),
        ([-0.945, 0.945], [SCREEN_HEAD - 0.020, SCREEN_HEAD + 0.005]),
        ([-0.945, -0.915], upright),
        ([0.915, 0.945], upright),
    ] {
        let bar = grid([low, (low + high) / 2., high], [0., 0.25, 0.5, 0.75, 1.], |t, share| {
            car.on_screen(end, lerp(left, right, share), t, 0.003)
        });
        kit.sheet(&bar, RUBBER, away_from(car.heart()));
    }
}

/// Two wipers at rest.
fn wipers(kit: &mut Kit, car: &Shape) {
    for foot in [0.72, -0.10] {
        let at = |u: f64, t: f64, radius: f64| thick(car.on_screen(End::Front, u, t, 0.014), radius);
        let points = [at(foot, 0.015, 0.008), at(foot - 0.20, 0.050, 0.0055), at(foot - 0.62, 0.062, 0.0055)];
        kit.pipe(&points, 4, RUBBER);
    }
}

/// The two doors at the back of a van, each with a small window.
fn back_doors(kit: &mut Kit, car: &Shape) {
    let coarse = car.detail == Detail::Coarse;
    let across: &[f64] = if coarse { &[1., -1.] } else { &ACROSS };
    let doors = grid([0., 0.5, 1.], across, |t, &u| car.on_screen(End::Back, u, t, 0.));
    kit.sheet(&doors, BACK_DOORS, Sheet { uv: Uv::Xy, ..away_from(car.heart()) });
    if !coarse {
        for side in SIDES {
            let window = grid([0.42, 0.84], [0.12, 0.82], |t, u| car.on_screen(End::Back, side * u, t, 0.006));
            kit.sheet(&window, DARK_GLASS.size(0.5, 0.4), Sheet { uv: Uv::Whole, ..away_from(car.heart()) });
        }
    }
}

// -------------------------------------------------------------------- the roof

/// The roof is crowned, and rolls over at its edges. What stands on it and its lining come with it.
pub fn roof(kit: &mut Kit, car: &Shape) {
    let cabin = &car.plan.cabin;
    let (front, back) = (cabin.windscreen.top, cabin.back_window.top);
    let coarse = car.detail == Detail::Coarse;
    // how far to the side, as a share of half its width, and how high
    let across: &[[f64; 2]] = if coarse {
        &[[1., -0.05], [0.95, -0.006], [0., 0.016], [-0.95, -0.006], [-1., -0.05]]
    } else {
        &[
            [1., -0.050],
            [0.984, -0.022],
            [0.93, -0.004],
            [0.6, 0.009],
            [0., 0.016],
            [-0.6, 0.009],
            [-0.93, -0.004],
            [-0.984, -0.022],
            [-1., -0.050],
        ]
    };
    // how far ahead, how much of it is rolled down there, and how much it follows the bow of the glass
    let along = [
        [front, 1., 1.],
        [front - 0.022, 0.4, 0.8],
        [front - 0.085, 0., 0.5],
        [(front + back) / 2., 0., 0.],
        [back + 0.085, 0., -0.5],
        [back + 0.022, 0.4, -0.8],
        [back, 1., -1.],
    ];
    let rows = along.iter().step_by(if coarse { 2 } else { 1 });
    let roof = grid(rows, across, |&[z, rolled, bow], &[u, y]| {
        let middle = 1. - u * u;
        let edge = y.min(-0.045 + 0.006 * middle);
        v3(u * cabin.roof, cabin.height + lerp(y, edge, rolled), z + 0.030 * bow * middle)
    });
    kit.sheet(&roof, CAR_ROOF, Sheet { uv: Uv::Zx, ..towards(Vec3::Y) });
    if car.plan.taxi {
        taxi_sign(kit, car);
    }
    if car.detail == Detail::Fine {
        let lining = grid([front, back], [0.97, -0.97], |z, u| v3(u * cabin.roof, cabin.height - 0.035, z));
        kit.sheet(&lining, HEADLINER, Sheet { uv: Uv::Xz, ..towards(-Vec3::Y) });
    }
}

/// The sign that is lit when a taxi is free.
fn taxi_sign(kit: &mut Kit, car: &Shape) {
    let middle = v3(0., car.plan.cabin.height + 0.085, -0.05);
    let steps = if car.detail == Detail::Fine { 2 } else { 1 };
    kit.pad(Pad { steps, ..Pad::new(middle, [0.20, 0.070, 0.060], 0.025) }, TAXI_SIGN);
    for end in End::BOTH {
        let way = end.sign();
        let word = grid([-0.035, 0.035], [-0.165, 0.165], |y, x| middle + v3(x * way, y, 0.0615 * way));
        kit.sheet(&word, TAXI_LETTERS.size(0.33, 0.07), Sheet { uv: Uv::Whole, ..towards(end.way()) });
    }
}
