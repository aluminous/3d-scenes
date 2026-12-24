//! What one sees through the windows of a car: seats, the dashboard, the steering wheel, the lining of the doors.

use super::plans::Body;
use super::shape::Shape;
use super::{SIDES, on_side};
use crate::kit::{Detail, Finish, Kit, Pad, grid, thick, towards};
use crate::math::{TAU, Vec3, v3};
use crate::props::finish::*;

/// Height of the floor.
const FLOOR: f64 = 0.27;

pub fn inside(kit: &mut Kit, car: &Shape) {
    if car.detail != Detail::Fine {
        // one dark block instead of a floor and what is under the hood
        let (half, length) = (car.half_width - 0.22, car.half_length - 0.15);
        let top = if car.detail == Detail::Medium { 0.62 } else { 0.72 };
        kit.slab([-half, 0.20, -length], [half, top, length], DARK);
    } else {
        floor(kit, car);
    }
    if car.detail == Detail::Coarse {
        return;
    }
    seats(kit, car);
    dashboard(kit, car);
    if car.detail == Detail::Fine {
        steering(kit, car);
        rear_view_mirror(kit, car);
    }
    for side in SIDES {
        door_lining(kit, car, side);
    }
    if car.is_van() && car.detail == Detail::Fine {
        // the wall between the seats and the load
        let wall = grid([FLOOR, car.plan.cabin.height - 0.1], [-0.7, 0.7], |y, x| v3(x, y, 0.42));
        kit.sheet(&wall, BLACK_PLASTIC, towards(Vec3::Z));
    }
}

/// The floor, and dark blocks under the hood and under the luggage, so that nobody looks through the car.
fn floor(kit: &mut Kit, car: &Shape) {
    let (half, length) = (car.half_width - 0.22, car.half_length - 0.15);
    kit.slab([-half, 0.19, -length], [half, FLOOR, length], DARK);
    if car.is_van() {
        return;
    }
    let half = car.half_width - 0.17;
    let (front, back) = (car.plan.cabin.windscreen.foot, car.plan.cabin.back_window.foot);
    kit.slab([-half, FLOOR, front - 0.02], [half, car.waist(front) - 0.10, length - 0.05], DARK);
    // the luggage is right behind the seat, or in a trunk that ends behind the window
    let end = match (car.plan.body, car.plan.back_seat) {
        (Body::Hatchback, Some(seat)) => seat - 0.42,
        _ => back + 0.12,
    };
    kit.slab([-half, FLOOR, 0.24 - car.half_length], [half, car.waist(back) - 0.06, end], DARK);
}

// -------------------------------------------------------------------- seats

fn seats(kit: &mut Kit, car: &Shape) {
    let fine = car.detail == Detail::Fine;
    let [x, y, z] = car.seat;
    for side in SIDES {
        seat(kit, fine, v3(side * x, y, z), 0.235);
        if fine && !car.is_van() {
            let headrest = v3(side * x, y + 1.075, z - 0.415);
            kit.pad(Pad::new(headrest, [0.115, 0.065, 0.040], 0.030), CAR_SEAT);
        }
    }
    let Some(back) = car.plan.back_seat else { return };
    seat(kit, fine, v3(0., y, back + 0.02), car.half_width - 0.235);
    if fine {
        // the shelf behind it
        let (half, waist) = (car.half_width - 0.20, car.waist(back));
        let end = (car.plan.cabin.back_window.foot + 0.04).max(0.2 - car.half_length);
        kit.slab([-half, waist - 0.06, end], [half, waist - 0.035, back - 0.42], BLACK_PLASTIC);
    }
}

/// A seat with a back that leans. `at` is given like the place of a driver, `half` is half its width.
fn seat(kit: &mut Kit, fine: bool, at: Vec3, half: f64) {
    if fine {
        let (sin, cos) = 0.33f64.sin_cos();
        let cushion = Pad::new(at + v3(0., 0.375, 0.115), [half, 0.062, 0.235], 0.045);
        let back = Pad::new(at + v3(0., 0.70, -0.270), [half, 0.290, 0.060], 0.045);
        kit.pad(cushion, CAR_SEAT);
        kit.pad(Pad { up: v3(0., cos, -sin), ..back }, CAR_SEAT);
    } else {
        kit.slab((at + v3(-half, 0.32, -0.12)).into(), (at + v3(half, 0.44, 0.35)).into(), CAR_SEAT);
        flat_back(kit, at, half, [[0.40, -0.16], [1.0, -0.38]], 0.08, CAR_SEAT);
    }
}

/// The back of a seat for further off: only the faces in front and behind, from the lower edge to the upper one, both given
/// as [up, ahead].
pub fn flat_back(kit: &mut Kit, at: Vec3, half: f64, edges: [[f64; 2]; 2], thickness: f64, finish: Finish) {
    for (facing, behind) in [(Vec3::Z, 0.), (-Vec3::Z, thickness)] {
        let face = grid(edges, [-half, half], |[up, ahead], x| at + v3(x, up, ahead - behind));
        kit.sheet(&face, finish, towards(facing));
    }
}

// -------------------------------------------------------------------- in front of the driver

fn dashboard(kit: &mut Kit, car: &Shape) {
    let fine = car.detail == Detail::Fine;
    let front = car.plan.cabin.windscreen.foot;
    let top = car.waist(front) - 0.02;
    let (edge, steps) = if fine { (0.05, 2) } else { (0.03, 1) };
    let middle = v3(0., top - 0.10, front - 0.21);
    kit.pad(Pad { steps, ..Pad::new(middle, [car.half_width - 0.13, 0.105, 0.17], edge) }, BLACK_PLASTIC);
    if fine {
        let instruments = v3(car.seat[0], top + 0.035, front - 0.27);
        kit.pad(Pad::new(instruments, [0.20, 0.045, 0.09], 0.03), BLACK_PLASTIC);
    }
}

/// The steering wheel, its spokes and the column.
fn steering(kit: &mut Kit, car: &Shape) {
    let middle = Vec3::from(car.seat) + v3(0., 0.822, 0.372);
    let (sin, cos) = 0.42f64.sin_cos();
    steering_wheel(kit, SteeringWheel { middle, up: v3(0., cos, sin), radius: 0.178, bar: 0.0125, steps: 16 });
    let down = v3(0., -sin, cos);
    let column = [thick(middle, 0.05), thick(middle + down * 0.06, 0.045), thick(middle + down * 0.30, 0.03)];
    kit.pipe(&column, 7, BLACK_PLASTIC);
    for side in SIDES {
        kit.pipe(&[thick(middle, 0.016), thick(middle + Vec3::X * (side * 0.17), 0.013)], 4, BLACK_PLASTIC);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SteeringWheel {
    pub middle: Vec3,
    /// Which way its upper end is.
    pub up: Vec3,
    pub radius: f64,
    /// Radius of the bar that it is bent from.
    pub bar: f64,
    pub steps: usize,
}

/// A steering wheel without its spokes.
pub fn steering_wheel(kit: &mut Kit, wheel: SteeringWheel) {
    let SteeringWheel { middle, up, radius, bar, steps } = wheel;
    let point = |i: usize| {
        let (sin, cos) = (i as f64 / steps as f64 * TAU).sin_cos();
        thick(middle + (Vec3::X * cos + up * sin) * radius, bar)
    };
    kit.pipe(&(0..=steps).map(point).collect::<Vec<_>>(), 5, BLACK_PLASTIC);
}

fn rear_view_mirror(kit: &mut Kit, car: &Shape) {
    let cabin = &car.plan.cabin;
    let at = v3(0., cabin.height - 0.115, cabin.windscreen.top + 0.015);
    kit.pad(Pad::new(at, [0.10, 0.026, 0.010], 0.008), BLACK_PLASTIC);
}

// -------------------------------------------------------------------- the doors

/// The inner side of the doors, from the floor to the waist.
fn door_lining(kit: &mut Kit, car: &Shape, side: f64) {
    let (front, back) = (car.plan.cabin.windscreen.foot, car.plan.cabin.back_window.foot);
    let along = [front - 0.02, (front + back) / 2., back.max(0.2 - car.half_length)];
    let halfway = (FLOOR + car.waist(0.)) / 2.;
    let wall = grid([Some(FLOOR), Some(halfway), None], along, |height, z| {
        let half = car.half_width_at(z);
        let p = height.map_or(v3(half - 0.086, car.waist(z) + 0.006, z), |y| v3(half - 0.115, y, z));
        on_side(side, p)
    });
    kit.sheet(&wall, DOOR_LINING, towards(-Vec3::X * side));
}
