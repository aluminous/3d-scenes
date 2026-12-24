//! The inside of the bus: floors, ceilings with their lights, seats, poles, the driver's place.

use super::{ARCH, DOORWAY, FLAT, HALF_LENGTH, HALF_WIDTH, LOWER_WINDOWS, TOP_HALF, UPPER_WINDOWS, arch};
use crate::cars::SIDES;
use crate::cars::inside::{SteeringWheel, flat_back, steering_wheel};
use crate::fleet::bus::{LOW, TOP, WHEELS, seats};
use crate::kit::{Detail, Finish, Kit, Pad, Sheet, Uv, grid, thick, towards};
use crate::math::{PI, Vec3, unit, v3};
use crate::props::finish::*;

/// Height of the two ceilings.
const LOW_CEILING: f64 = TOP - 0.06;
const TOP_CEILING: f64 = 4.24;

pub fn inside(kit: &mut Kit, detail: Detail) {
    let fine = detail == Detail::Fine;
    floors(kit);
    for side in SIDES {
        lower_lining(kit, side);
        let upper = grid([TOP, UPPER_WINDOWS[0]], [0.05 - FLAT, FLAT - 0.05], |y, z| lining(side, y, z));
        kit.sheet(&upper, BUS_LINING, towards(-Vec3::X * side));
    }
    for at in seats() {
        seat(kit, fine, at.into());
    }
    if fine {
        poles(kit);
    }
    drivers_place(kit, fine);
}

// -------------------------------------------------------------------- floors, ceilings, walls

/// A floor or a ceiling. Its outline is given along the left side: how far ahead, how far to the side.
fn level(kit: &mut Kit, y: f64, facing: Vec3, outline: &[[f64; 2]], finish: Finish) {
    let plane = grid(outline, [1., 0., -1.], |&[z, x], side| v3(x * side, y, z));
    kit.sheet(&plane, finish, Sheet { uv: Uv::Xz, ..towards(facing) });
}

fn floors(kit: &mut Kit) {
    const DECK: f64 = HALF_WIDTH - 0.02;
    const END: f64 = FLAT - 0.02;
    let deck = [[-END, DECK], [0., DECK], [END, DECK]];
    // the lower floor is narrower between the wheels
    let [front, back] = WHEELS;
    let mut low = vec![[-END, DECK]];
    for axle in [back, front] {
        let narrow = HALF_WIDTH - 0.41;
        low.extend([[axle - ARCH, DECK], [axle - ARCH, narrow], [axle + ARCH, narrow], [axle + ARCH, DECK]]);
    }
    low.push([END, DECK]);
    let (half, end) = (TOP_HALF - 0.02, FLAT - 0.22);
    let ceiling = [[-end, half], [0., half], [end, half]];

    level(kit, 0.43, -Vec3::Y, &low, DARK);
    level(kit, LOW, Vec3::Y, &low, BUS_FLOOR);
    level(kit, LOW_CEILING, -Vec3::Y, &deck, BUS_CEILING);
    level(kit, TOP, Vec3::Y, &deck, BUS_FLOOR);
    level(kit, TOP_CEILING, -Vec3::Y, &ceiling, BUS_CEILING);
    // the step behind the door
    let step = grid(DOORWAY, [0.02 - HALF_WIDTH, 0.62 - HALF_WIDTH], |z, x| v3(x, 0.40, z));
    kit.sheet(&step, BUS_FLOOR, towards(Vec3::Y));
}

/// A point of the inner side of a wall.
fn lining(side: f64, y: f64, z: f64) -> Vec3 {
    v3(side * (HALF_WIDTH - 0.03), y, z)
}

/// The inner side of the lower wall, up to the windows. It leaves out the wheels.
fn lower_lining(kit: &mut Kit, side: f64) {
    const GAP: f64 = ARCH * 1.03;
    let end = if side < 0. { DOORWAY[0] } else { FLAT };
    let mut ribs = vec![-FLAT, end];
    for axle in WHEELS {
        ribs.extend((0..=8).map(|i| axle - GAP * (f64::from(i) / 8. * PI).cos()));
    }
    ribs.sort_by(f64::total_cmp);
    let foot = |z: f64| {
        let by_wheel = WHEELS.iter().any(|axle| (z - axle).abs() < GAP);
        (arch(z, 0.34) + if by_wheel { 0.03 } else { 0. }).max(LOW)
    };
    let wall = grid([None, Some(LOWER_WINDOWS[0])], &ribs, |top: Option<f64>, &z| {
        lining(side, top.unwrap_or_else(|| foot(z)), z)
    });
    kit.sheet(&wall, BUS_LINING, towards(-Vec3::X * side));
}

// -------------------------------------------------------------------- seats and poles

/// A seat for one, on a foot. `at` is where its passenger is.
fn seat(kit: &mut Kit, fine: bool, at: Vec3) {
    if !fine {
        return flat_back(kit, at, 0.2, [[0.40, -0.16], [1.0, -0.27]], 0.03, BUS_SEAT);
    }
    let cushion = Pad::new(at + v3(0., 0.41, 0.06), [0.20, 0.05, 0.21], 0.03);
    let back = Pad::new(at + v3(0., 0.72, -0.225), [0.20, 0.30, 0.035], 0.025);
    kit.pad(Pad { steps: 1, ..cushion }, BUS_SEAT);
    kit.pad(Pad { steps: 1, up: unit(v3(0., 1., -0.18)), ..back }, BUS_SEAT);
    kit.slab((at + v3(-0.02, 0., -0.04)).into(), (at + v3(0.02, 0.38, 0.10)).into(), BLACK_PLASTIC);
    // the bar along the top, to hold on to
    kit.pipe(&[-0.18, 0.18].map(|x| thick(at + v3(x, 1.03, -0.29), 0.011)), 4, POLE);
}

/// Poles from floor to ceiling, on both decks. There is none upstairs over the stairs and the driver.
fn poles(kit: &mut Kit) {
    for [x, z] in [[0.34, -2.8], [-0.34, -1.1], [0.34, 0.5], [-0.34, 1.5], [-0.45, 2.55], [-0.45, 3.75]] {
        kit.pipe(&[[x, LOW, z, 0.016], [x, LOW_CEILING, z, 0.016]], 6, POLE);
        if z < 2. {
            kit.pipe(&[[x, TOP, z, 0.016], [x, TOP_CEILING - 0.02, z, 0.016]], 6, POLE);
        }
    }
}

/// The driver sits a little higher than everybody else, with a wall behind.
fn drivers_place(kit: &mut Kit, fine: bool) {
    kit.slab([0.10, LOW, 3.0], [HALF_WIDTH - 0.05, LOWER_WINDOWS[0], 3.06], BUS_LINING);
    let at = v3(0.62, LOW + 0.10, 3.55);
    kit.pad(Pad::new(at + v3(0., 0.40, 0.06), [0.24, 0.05, 0.22], 0.03), CAR_SEAT);
    kit.pad(Pad::new(at + v3(0., 0.76, -0.24), [0.24, 0.33, 0.05], 0.035), CAR_SEAT);
    if fine {
        let middle = at + v3(0., 0.82, 0.40);
        steering_wheel(kit, SteeringWheel { middle, up: v3(0., 0.55, 0.83), radius: 0.22, bar: 0.014, steps: 16 });
        kit.slab([0.30, LOW, HALF_LENGTH - 0.42], [HALF_WIDTH - 0.06, 1.22, HALF_LENGTH - 0.18], BLACK_PLASTIC);
    }
}
