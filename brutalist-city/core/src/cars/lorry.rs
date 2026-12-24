//! A delivery lorry: a cab, and a box with the name of a shop on it.

use super::ends::{Bars, grille};
use super::inside::{SteeringWheel, steering_wheel};
use super::lamp::{Lamp, round_lamp};
use super::wheel::{Wheel, wheel};
use super::{SIDES, on_side, span};
use crate::builder::M;
use crate::kit::{Detail, Kit, Pad, Sheet, Uv, away_from, grid, towards};
use crate::math::{PI, Vec3, sat, v3};
use crate::props::finish::*;

/// Half the width of the lorry.
const HALF: f64 = 1.05;
/// Where the cab begins and ends, and its height.
const FRONT: f64 = 3.05;
const CAB_BACK: f64 = 1.18;
const CAB_TOP: f64 = 2.36;
/// Lower and upper edge of its windows.
const WINDOWS: [f64; 2] = [1.30, 2.12];
/// The box: from the back to the front, from its floor to its roof.
const BOX_Z: [f64; 2] = [-3.05, 1.10];
const BOX_Y: [f64; 2] = [0.88, 2.92];
const WHEEL: f64 = 0.40;
const AXLES: [f64; 2] = [2.10, -1.70];

pub fn lorry(kit: &mut Kit, detail: Detail) {
    let (close, fine) = (detail != Detail::Coarse, detail == Detail::Fine);
    cab_front(kit, close);
    for side in SIDES {
        cab_side(kit, side, close);
        box_side(kit, side, close);
        wheels(kit, detail, side);
        if close {
            headlamp(kit, side, if fine { 16 } else { 8 });
        }
        tail_lamps(kit, side);
        if fine {
            mirror(kit, side);
        }
    }
    box_ends_and_roof(kit);
    cab_roof_and_back(kit, close);
    kit.slab([-0.80, 0.50, -3.0], [0.80, 0.87, 2.75], DARK);
    let bumper = HALF - 0.02;
    kit.slab([-bumper, 0.36, FRONT - 0.10], [bumper, 0.56, FRONT + 0.08], RUBBER);
    if close {
        plates_and_grille(kit);
        inside(kit, fine);
    }
}

// -------------------------------------------------------------------- the cab

/// Half the width of the cab, which narrows a little from the windows up.
fn half_width(y: f64) -> f64 {
    HALF - 0.015 - 0.10 * sat((y - 1.25) / 1.1)
}

/// How far ahead the front of the cab is.
fn front(x: f64, y: f64) -> f64 {
    FRONT - 0.06 * (x / HALF).powi(2) - 0.16 * sat((y - 1.25) / 1.1).powf(1.2)
}

/// The point of the front at a share of half the width, -1 to 1. The corners are rounded off.
fn on_front(share: f64, y: f64) -> Vec3 {
    v3(share * half_width(y), y, front(share * HALF, y) - 0.10 * share.abs().powi(9))
}

/// Places across the front, as shares of half its width.
fn across(close: bool) -> &'static [f64] {
    if close { &[1., 0.95, 0.88, 0.4, 0., -0.4, -0.88, -0.95, -1.] } else { &[1., 0., -1.] }
}

fn cab_front(kit: &mut Kit, close: bool) {
    let levels = [0.42, 0.80, 1.22, WINDOWS[0], WINDOWS[1], 2.28, CAB_TOP];
    let wall = grid(levels, across(close), |y, &share| on_front(share, y));
    let is_glass = |row: usize, column: usize| close && row == 3 && (2..=5).contains(&column);
    let cells = |row: usize, column: usize| (!is_glass(row, column)).then_some(M::Paint);
    let sheet = Sheet { cells: Some(&cells), uv: Uv::Xy, ..towards(Vec3::Z) };
    kit.sheet(&wall, CABIN_FRAME.size(NO_GAP, 1.), sheet);

    let (finish, out) = if close { (CLEAR_GLASS, -0.012) } else { (DARK_SCREEN, 0.01) };
    let glass = grid([WINDOWS[0], 1.7, WINDOWS[1]], [0.88, 0.4, 0., -0.4, -0.88], |y, share| {
        v3(share * half_width(y), y, front(share * HALF, y) + out)
    });
    kit.sheet(&glass, finish.size(1.7, 0.8), Sheet { uv: Uv::Whole, ..towards(Vec3::Z) });
}

fn cab_side(kit: &mut Kit, side: f64, close: bool) {
    let outside = away_from(v3(0., 1., 2.));
    let at = |y: f64, z: f64, out: f64| v3(side * (half_width(y) + out), y, z);
    // where the side meets the front
    let edge = |y: f64| front(HALF, y) - 0.10;

    // the door, and the panel over the wheel
    let columns = [(Some(CAB_BACK), false), (Some(1.62), true), (Some(2.55), true), (None, false)];
    let lower = grid([0.42, WINDOWS[0]], columns, |y, (z, over_wheel)| {
        at(if over_wheel { y.max(0.86) } else { y }, z.unwrap_or_else(|| edge(y)), 0.)
    });
    kit.sheet(&lower, CAR_SIDE.size(1.52, 2.62), outside);

    // the frame of the window: behind it, in front of it, above it
    const WINDOW_BACK: f64 = 1.60;
    let window_front = |y: f64| edge(y) - 0.07;
    let frame = CABIN_FRAME.size(NO_GAP, 1.);
    kit.sheet(&grid(WINDOWS, [CAB_BACK, WINDOW_BACK], |y, z| at(y, z, 0.)), frame, outside);
    kit.sheet(&grid(WINDOWS, [0.07, 0.], |y, back| at(y, edge(y) - back, 0.)), frame, outside);
    let above = grid([WINDOWS[1], CAB_TOP], [true, false], |y, back| at(y, if back { CAB_BACK } else { edge(y) }, 0.));
    kit.sheet(&above, frame, outside);

    let (finish, out) = if close { (CLEAR_GLASS, -0.01) } else { (DARK_GLASS, 0.01) };
    let glass = grid(WINDOWS, [true, false], |y, back| at(y, if back { WINDOW_BACK } else { window_front(y) }, out));
    kit.sheet(&glass, finish.size(1., 0.8), Sheet { uv: Uv::Whole, ..outside });
}

fn cab_roof_and_back(kit: &mut Kit, close: bool) {
    // it begins at the upper edge of the front
    let across: &[f64] = if close { across(close) } else { &[1., 0.9, 0., -0.9, -1.] };
    let roof = grid([None, Some(FRONT - 0.5), Some(CAB_BACK)], across, |z: Option<f64>, &share| {
        let edge = on_front(share, CAB_TOP);
        let rolled = 0.5 * (share.abs() - 0.9).max(0.);
        z.map_or(edge, |z| v3(edge.x, CAB_TOP + 0.05 - rolled, z))
    });
    kit.sheet(&roof, CAR_ROOF, Sheet { uv: Uv::Zx, ..towards(Vec3::Y) });
    let back = grid([0.5, 2.4], SIDES, |y, side| v3(side * half_width(y), y, CAB_BACK));
    kit.sheet(&back, PLAIN_PAINT, towards(-Vec3::Z));
}

/// What one sees through the windows.
fn inside(kit: &mut Kit, fine: bool) {
    let pad = |middle: Vec3, half: [f64; 3], edge: f64| Pad { steps: 1, ..Pad::new(middle, half, edge) };
    kit.pad(pad(v3(0., 1.16, 2.55), [0.92, 0.12, 0.22], 0.05), BLACK_PLASTIC);
    for side in SIDES {
        kit.pad(pad(v3(side * 0.50, 1.02, 1.62), [0.24, 0.06, 0.23], 0.04), CAR_SEAT);
        kit.pad(pad(v3(side * 0.50, 1.36, 1.32), [0.24, 0.30, 0.06], 0.04), CAR_SEAT);
    }
    if fine {
        let middle = v3(0.50, 1.47, 2.02);
        steering_wheel(kit, SteeringWheel { middle, up: v3(0., 0.6, 0.8), radius: 0.20, bar: 0.013, steps: 14 });
    }
}

// -------------------------------------------------------------------- the box

fn box_side(kit: &mut Kit, side: f64, close: bool) {
    let [back, front] = BOX_Z;
    let wall = grid(BOX_Y, [back, (back + front) / 2., front], |y, z| v3(side * HALF, y, z));
    // along the wall from left to right, as somebody beside it sees it
    let uv = |p: Vec3, _, _| [side * p.z, p.y];
    let sheet = Sheet { uv: Uv::By(&uv), ..away_from(v3(0., 2., 0.)) };
    kit.sheet(&wall, SHOP_SIDE.size((front - back) / 2., 3.), sheet);
    if close {
        // a guard behind the wheels
        let [x0, x1] = span(side, [HALF - 0.05, HALF]);
        kit.slab([x0, 0.52, back + 0.1], [x1, 0.70, -2.35], RUBBER);
    }
}

fn box_ends_and_roof(kit: &mut Kit) {
    let [back, front] = BOX_Z;
    let roof = grid(BOX_Z, SIDES, |z, side| v3(side * HALF, BOX_Y[1], z));
    kit.sheet(&roof, PLAIN_PAINT, towards(Vec3::Y));
    let doors = grid(BOX_Y, SIDES, |y, side| v3(side * HALF, y, back));
    kit.sheet(&doors, BACK_DOORS, Sheet { uv: Uv::Xy, ..towards(-Vec3::Z) });
    let front = grid(BOX_Y, SIDES, |y, side| v3(side * HALF, y, front));
    kit.sheet(&front, PLAIN_PAINT, towards(Vec3::Z));
}

// -------------------------------------------------------------------- wheels, lamps and other parts

fn wheels(kit: &mut Kit, detail: Detail, side: f64) {
    for (axle, steers) in AXLES.into_iter().zip([true, false]) {
        let place = Wheel { side, x: HALF - 0.15, z: axle, radius: WHEEL, width: 0.24, steers, heavy: true };
        wheel(kit, detail, place);
    }
    if detail != Detail::Coarse {
        // the arch under the cab
        let arch = grid([HALF - 0.02, HALF - 0.4], 0..=8, |x, i| {
            let (sin, cos) = (f64::from(i) / 8. * PI).sin_cos();
            v3(side * x, WHEEL + sin * 0.49, AXLES[0] - cos * 0.49)
        });
        kit.sheet(&arch, DARK, away_from(v3(side * HALF, 5., AXLES[0])));
    }
}

fn headlamp(kit: &mut Kit, side: f64, sides: usize) {
    let at @ [x, y] = [side * 0.74, 0.72];
    let lamp = Lamp {
        at,
        sides,
        ring: &[[0.118, -0.01], [0.114, 0.02], [0.10, 0.022], [0.098, 0.01]],
        glass: &[[0.098, 0.012], [0.001, 0.026]],
        finish: HEADLAMP.size(0.1, 0.1),
    };
    let flat = front(x, y);
    round_lamp(kit, &lamp, |x, y, out| v3(x, y, flat + out));
}

fn tail_lamps(kit: &mut Kit, side: f64) {
    for (x, width, finish) in [(0.78, 0.12, RED_LAMP), (0.91, 0.10, AMBER_LAMP)] {
        let lamp = grid([0.66, 0.78], [x, x + width], |y, x| v3(side * x, y, BOX_Z[0] - 0.012));
        kit.sheet(&lamp, finish.size(width, 0.12), Sheet { uv: Uv::Whole, ..towards(-Vec3::Z) });
    }
}

fn mirror(kit: &mut Kit, side: f64) {
    let arm = [[side * (HALF - 0.05), 1.5, FRONT - 0.24, 0.011], [side * (HALF + 0.17), 1.62, FRONT - 0.12, 0.011]];
    kit.pipe(&arm, 4, RUBBER);
    let middle = on_side(side, v3(HALF + 0.17, 1.74, FRONT - 0.12));
    kit.pad(Pad::new(middle, [0.07, 0.14, 0.025], 0.02), RUBBER);
}

fn plates_and_grille(kit: &mut Kit) {
    let whole = Sheet { uv: Uv::Whole, ..towards(Vec3::Z) };
    let plate = NUMBER_PLATE.size(0.52, 0.11);
    kit.sheet(&grid([0.38, 0.49], [-0.26, 0.26], |y, x| v3(x, y, FRONT + 0.085)), plate, whole);
    let behind = Sheet { uv: Uv::Whole, ..towards(-Vec3::Z) };
    kit.sheet(&grid([0.60, 0.71], [0.26, -0.26], |y, x| v3(x, y, -3.02)), plate, behind);
    let bars = grid([0.62, 1.10], [0.5, 0., -0.5], |y, x| v3(x, y, front(x, y) + 0.006));
    kit.sheet(&bars, grille(1., Bars::Slats), whole);
}
