//! What is fixed to the outside of a car: bumpers, gutters, mirrors, handles, the strip along the side, wheels and the arches
//! over them.

use super::plans::Trim;
use super::shape::{Rib, Shape};
use super::wheel::{Wheel, wheel};
use super::{End, SIDES, on_side};
use crate::builder::M;
use crate::kit::{Detail, Kit, Pad, Sheet, Uv, away_from, grid, thick, towards};
use crate::math::{PI, Vec3, v3};
use crate::props::finish::*;

// -------------------------------------------------------------------- bumpers

/// Bumpers wrap round the corners.
pub fn bumpers(kit: &mut Kit, car: &Shape) {
    if car.detail == Detail::Coarse {
        return;
    }
    for end in End::BOTH {
        bumper(kit, car, end);
    }
}

fn bumper(kit: &mut Kit, car: &Shape, end: End) {
    /// From the upper edge over the front to the lower edge: how far out, how high.
    const PROFILE: [[f64; 2]; 7] = [
        [-0.03, 0.055],
        [0.035, 0.060],
        [0.062, 0.030],
        [0.066, 0.],
        [0.062, -0.030],
        [0.035, -0.060],
        [-0.03, -0.055],
    ];
    let y = if car.is_van() { 0.47 } else { 0.475 };
    let (fine, chrome) = (car.detail == Detail::Fine, car.plan.trim == Trim::Chrome);

    // from the left side to the middle, and on to the right side
    let mut left = ribs_behind_bumper(car, end);
    if end == End::Back {
        left.reverse();
    }
    let around = left.iter().map(|rib| (1., rib)).chain(left.iter().rev().skip(1).map(|rib| (-1., rib)));
    let bar = grid(PROFILE, around, |[out, up], (side, rib)| {
        on_side(side, v3(rib.x + rib.out[0] * out, y + up, rib.z + rib.out[1] * out))
    });
    // close by, a rubber strip runs along the middle
    let is_rubber = |row: usize| !chrome || (fine && (row == 2 || row == 3));
    let mat = |row: usize, _: usize| Some(if is_rubber(row) { M::Tyre } else { M::Chrome });
    let middle = v3(0., y, end.sign() * (car.half_length - 0.4));
    kit.sheet(&bar, CHROME_TRIM, Sheet { cells: Some(&mat), uv: Uv::Xy, ..away_from(middle) });

    if fine && chrome {
        for side in SIDES {
            let guard = car.on_end(end, side * 0.42, y, 0.075) - Vec3::Y * 0.005;
            kit.pad(Pad::new(guard, [0.024, 0.085, 0.022], 0.012), CHROME);
        }
    }
}

/// The ribs of one end and of the sides close to it, as far as the wheel arch.
fn ribs_behind_bumper(car: &Shape, end: End) -> Vec<Rib> {
    let close = |rib: &Rib| match rib.end {
        Some(e) => e == end,
        None => end.sign() * rib.z > car.half_length - 0.52,
    };
    let clear_of_wheels = |rib: &Rib| {
        rib.foot < car.plan.wheel + 0.02 && car.axles.iter().all(|axle| (rib.z - axle).abs() >= car.arch() + 0.05)
    };
    car.ribs.iter().filter(|rib| close(rib) && clear_of_wheels(rib)).copied().collect()
}

// -------------------------------------------------------------------- along the sides

/// Everything on one side.
pub fn side(kit: &mut Kit, car: &Shape, side: f64) {
    if car.detail == Detail::Fine {
        gutter(kit, car, side);
        mirror(kit, car, side);
        handles(kit, car, side);
    }
    if car.detail != Detail::Coarse {
        if !car.is_van() {
            strip(kit, car, side);
        }
        for axle in car.axles {
            arch(kit, car, side, axle);
        }
    }
}

/// A thin bar over the windows.
fn gutter(kit: &mut Kit, car: &Shape, side: f64) {
    let points = [0., 0.5, 1.].map(|s| {
        let p = car.on_cabin(s, 1., 0.);
        [side * (p.x + 0.006), p.y - 0.004, p.z, 0.007]
    });
    kit.pipe(&points, 4, car.trim());
}

fn mirror(kit: &mut Kit, car: &Shape, side: f64) {
    let foot = car.on_cabin(0.10, 0.10, 0.);
    let at = |out: f64, up: f64, ahead: f64| on_side(side, foot + v3(out, up, ahead));
    kit.pad(Pad::new(at(0.115, 0.055, 0.02), [0.062, 0.046, 0.030], 0.018), car.trim());
    kit.pipe(&[thick(at(-0.01, 0., 0.03), 0.009), thick(at(0.09, 0.02, 0.02), 0.009)], 4, car.trim());
    let glass = grid([0.017, 0.091], [0.062, 0.168], |up, out| at(out, up, -0.0115));
    kit.sheet(&glass, MIRROR, towards(-Vec3::Z));
}

/// One at the back of each door.
fn handles(kit: &mut Kit, car: &Shape, side: f64) {
    for gap in &car.plan.gaps[1..] {
        let z = gap + 0.13;
        let (waist, half) = (car.waist(z), car.half_width_at(z));
        let y = waist - 0.115;
        let x = half - Shape::inset(y, waist) + 0.014;
        kit.pad(Pad::new(v3(side * x, y, z), [0.012, 0.011, 0.068], 0.006), car.trim());
    }
}

/// A strip along the side, between the wheels and beyond them.
fn strip(kit: &mut Kit, car: &Shape, side: f64) {
    const Y: f64 = 0.515;
    let finish = if car.plan.trim == Trim::Chrome { CHROME } else { RUBBER };
    let profile = [[-0.017, 0.001], [-0.010, 0.012], [0.010, 0.012], [0.017, 0.001]];
    let carries = |rib: &&Rib| rib.end.is_none() && rib.foot < Y - 0.03 && rib.z.abs() < car.half_length - 0.2;
    let ribs: Vec<_> = car.ribs.iter().filter(carries).collect();
    for pair in ribs.windows(2) {
        let [a, b] = [pair[0].z, pair[1].z];
        let across_wheel = car.axles.iter().any(|axle| (a - axle) * (b - axle) < 0.);
        if b - a < 1.2 && !across_wheel {
            let piece = grid(profile, pair, |[up, out], rib| v3(side * (rib.x + out), Y + up, rib.z));
            kit.sheet(&piece, finish, away_from(v3(0., Y, 0.)));
        }
    }
}

/// The arch over a wheel: a turned lip, and the dark inside.
fn arch(kit: &mut Kit, car: &Shape, side: f64, axle: f64) {
    let fine = car.detail == Detail::Fine;
    let steps = if fine { 14 } else { 7 };
    let (wheel, arch, half) = (car.plan.wheel, car.arch(), car.half_width_at(axle));
    // half rings, each with its radius and how far out it is
    let rings = |rings: &[[f64; 2]]| {
        grid(rings, 0..=steps, |&[radius, x], i| {
            let (sin, cos) = (f64::from(i) / f64::from(steps) * PI).sin_cos();
            v3(side * x, wheel + sin * radius * 0.96, axle - cos * radius)
        })
    };
    if fine {
        let lip = [
            [arch + 0.024, half - 0.002],
            [arch + 0.012, half + 0.009],
            [arch - 0.004, half + 0.006],
            [arch - 0.004, half - 0.03],
        ];
        kit.sheet(&rings(&lip), ARCH_LIP, away_from(v3(0., wheel + 0.1, axle)));
    }
    let tunnel = [[arch - 0.003, half - 0.015], [arch - 0.003, half - 0.27]];
    kit.sheet(&rings(&tunnel), DARK, away_from(v3(side * half, wheel + 3., axle)));
    let back = [[arch, half - 0.26], [0.02, half - 0.26]];
    kit.sheet(&rings(&back), DARK, towards(Vec3::X * side));
}

// -------------------------------------------------------------------- wheels

/// The wheels, and the exhaust pipe.
pub fn wheels(kit: &mut Kit, car: &Shape) {
    for (axle, steers) in car.axles.into_iter().zip([true, false]) {
        let x = car.half_width_at(axle) - 0.115;
        for side in SIDES {
            let radius = car.plan.wheel;
            wheel(kit, car.detail, Wheel { side, x, z: axle, radius, width: 0.175, steers, heavy: false });
        }
    }
    if car.detail == Detail::Fine && !car.is_van() {
        let l = car.half_length;
        kit.pipe(&[[-0.46, 0.235, -l + 0.15, 0.021], [-0.46, 0.235, -l - 0.035, 0.021]], 7, CHROME_TRIM);
    }
}
