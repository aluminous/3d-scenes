//! A bicycle that fits its rider: saddle, grips and pedals are where the clips for riding put them.

use super::{SIDES, span};
use crate::gait::bicycle::{CRANK, GRIP, PEDALS, SADDLE};
use crate::kit::{Detail, Finish, Joint, Kit, Motion, Pad, Sheet, away_from, grid, thick, towards};
use crate::math::{TAU, Vec3, lerp, v3};
use crate::props::finish::*;

const WHEEL: f64 = 0.34;
const BACK_AXLE: f64 = -0.50;
const FRONT_AXLE: f64 = 0.55;

/// A place in the middle of the bicycle.
fn middle(y: f64, z: f64) -> Vec3 {
    v3(0., y, z)
}

pub fn bicycle(kit: &mut Kit, detail: Detail) {
    let fine = detail == Detail::Fine;
    // the mudguards reach round the wheels between two angles, counted from the top forwards
    wheel(kit, fine, BACK_AXLE, [-2.35, 1.0]);
    wheel(kit, fine, FRONT_AXLE, [-1.5, 0.55]);
    let mut bike = Bicycle { kit, fine };
    bike.frame();
    bike.saddle();
    bike.handlebar();
    bike.pedals();
    if fine {
        bike.chain();
        bike.lamp(middle(0.93, 0.420), 1., 0.034, HEADLAMP);
        bike.lamp(middle(0.70, -0.665), -1., 0.024, RED_LAMP);
        bike.rack();
    }
}

fn wheel(kit: &mut Kit, fine: bool, axle: f64, mudguard: [f64; 2]) {
    let joint = Joint { motion: Motion::Rolls, hub: v3(0., WHEEL, axle) };
    let (tire, metal) = (RUBBER.joint(joint), CHROME.joint(joint));
    let place = |angle: f64, radius: f64, x: f64| {
        let (sin, cos) = angle.sin_cos();
        v3(x, WHEEL + cos * radius, axle + sin * radius)
    };
    let steps = if fine { 26 } else { 12 };
    let ring = |radius: f64, bar: f64| {
        (0..=steps).map(|i| thick(place(f64::from(i) / f64::from(steps) * TAU, radius, 0.), bar)).collect::<Vec<_>>()
    };
    kit.pipe(&ring(WHEEL - 0.016, 0.0165), if fine { 6 } else { 4 }, tire);
    if fine {
        kit.pipe(&ring(WHEEL - 0.038, 0.0085), 4, metal);
    }
    let (spokes, bar) = if fine { (14, 0.0016) } else { (5, 0.0028) };
    for i in 0..spokes {
        let angle = f64::from(i) / f64::from(spokes) * TAU;
        let side = if i % 2 == 0 { -0.022 } else { 0.022 };
        let spoke = [place(angle + 0.25, 0.02, side), place(angle, WHEEL - 0.04, 0.)];
        kit.pipe(&spoke.map(|p| thick(p, bar)), 3, metal);
    }
    if fine {
        kit.pipe(&[[-0.045, WHEEL, axle, 0.016], [0.045, WHEEL, axle, 0.016]], 6, metal);
        // how far from the tire, how far to the side
        let profile = [[0.020, 0.024], [0.032, 0.013], [0.032, -0.013], [0.020, -0.024]];
        let [from, to] = mudguard;
        let guard = grid(profile, 0..=12, |[out, x], i| place(lerp(from, to, f64::from(i) / 12.), WHEEL + out, x));
        kit.sheet(&guard, BICYCLE_FRAME, away_from(v3(0., WHEEL, axle)));
    }
}

/// The rest of the bicycle at work.
struct Bicycle<'a> {
    kit: &'a mut Kit,
    fine: bool,
}

impl Bicycle<'_> {
    /// Its own number of sides for a tube, close by and further off.
    fn sides(&self, fine: usize, coarse: usize) -> usize {
        if self.fine { fine } else { coarse }
    }

    fn tube(&mut self, from: Vec3, to: Vec3, radius: f64, finish: Finish) {
        self.kit.pipe(&[thick(from, radius), thick(to, radius)], self.sides(7, 4), finish);
    }

    fn frame(&mut self) {
        // the seat tube goes from the pedals towards the saddle
        let seat_tube = |y: f64, share: f64| middle(y, lerp(PEDALS.z, SADDLE.z, share));
        self.tube(PEDALS, seat_tube(0.905, 0.93), 0.0155, BICYCLE_FRAME);
        self.tube(seat_tube(0.80, 0.78), middle(0.86, 0.338), 0.0145, BICYCLE_FRAME);
        self.tube(PEDALS, middle(0.735, 0.372), 0.017, BICYCLE_FRAME);
        self.tube(middle(0.70, 0.382), middle(0.925, 0.322), 0.019, BICYCLE_FRAME);
        for side in SIDES {
            let axle = v3(side * 0.055, WHEEL, BACK_AXLE);
            self.tube(PEDALS.with_x(side * 0.028), axle, 0.0085, BICYCLE_FRAME);
            self.tube(seat_tube(0.79, 0.76).with_x(side * 0.015), axle, 0.0075, BICYCLE_FRAME);
            let fork = [
                [side * 0.02, 0.71, 0.380, 0.012],
                [side * 0.052, 0.58, 0.425, 0.012],
                [side * 0.052, WHEEL, FRONT_AXLE, 0.009],
            ];
            self.kit.pipe(&fork, self.sides(6, 3), BICYCLE_FRAME);
        }
    }

    fn saddle(&mut self) {
        let Vec3 { y, z, .. } = SADDLE;
        let cushion = Pad::new(middle(y - 0.035, z - 0.015), [0.075, 0.030, 0.125], 0.028);
        self.kit.pad(Pad { steps: self.sides(2, 1), ..cushion }, RUBBER);
        self.tube(middle(0.90, z + 0.018), middle(y - 0.05, z), 0.012, CHROME);
    }

    fn handlebar(&mut self) {
        let Vec3 { x, y, z } = GRIP;
        self.tube(middle(0.92, 0.324), middle(y + 0.02, 0.298), 0.011, CHROME);
        // from the right end to the middle, and back out to the left end
        let half = [
            (x + 0.045, y, z - 0.055, 0.013),
            (x - 0.02, y, z - 0.015, 0.012),
            (x * 0.55, y + 0.022, z + 0.025, 0.011),
        ];
        let right = half.iter().map(|&(x, y, z, radius)| [-x, y, z, radius]);
        let left = half.iter().rev().map(|&(x, y, z, radius)| [x, y, z, radius]);
        let bar: Vec<_> = right.chain([[0., y + 0.020, 0.300, 0.012]]).chain(left).collect();
        self.kit.pipe(&bar, self.sides(6, 3), CHROME);
        for side in SIDES {
            let grip = [[side * (x + 0.05), y, z - 0.058, 0.0165], [side * (x - 0.05), y + 0.003, z + 0.002, 0.0165]];
            self.kit.pipe(&grip, self.sides(6, 4), RUBBER);
        }
    }

    fn pedals(&mut self) {
        let Vec3 { y, z, .. } = PEDALS;
        let joint = Joint { motion: Motion::Pedals, hub: PEDALS };
        for side in SIDES {
            let pedal = y + side * CRANK;
            let crank = [[side * 0.040, y, z, 0.010], [side * 0.062, pedal, z, 0.008]];
            self.kit.pipe(&crank, self.sides(5, 3), CHROME.joint(joint));
            let [x0, x1] = span(side, [0.066, 0.146]);
            self.kit.slab([x0, pedal - 0.010, z - 0.038], [x1, pedal + 0.010, z + 0.038], RUBBER.joint(joint));
        }
    }

    /// The chain on the right side, and the wheel that pulls it.
    fn chain(&mut self) {
        const X: f64 = -0.036;
        let Vec3 { y, z, .. } = PEDALS;
        let joint = Joint { motion: Motion::Pedals, hub: PEDALS };
        let ring = grid([0.092, 0.070], 0..20, |radius, i| {
            let (sin, cos) = (f64::from(i) / 20. * TAU).sin_cos();
            v3(X, y + cos * radius, z + sin * radius)
        });
        self.kit.sheet(&ring, CHROME.joint(joint), Sheet { closed: true, ..towards(-Vec3::X) });
        for up in [1., -1.] {
            let ends = [v3(X, y + up * 0.090, z), v3(X, WHEEL + up * 0.035, BACK_AXLE)];
            self.kit.pipe(&ends.map(|p| thick(p, 0.0035)), 3, RUBBER);
        }
    }

    /// A lamp that shines ahead (1) or back (-1).
    fn lamp(&mut self, front: Vec3, way: f64, radius: f64, finish: Finish) {
        let ahead = Vec3::Z * way;
        self.kit.pipe(&[thick(front - ahead * 0.05, radius * 0.7), thick(front, radius)], 8, RUBBER);
        self.kit.disk(front + ahead * 0.002, radius * 0.9, 8, ahead, finish);
    }

    /// The rack over the back wheel.
    fn rack(&mut self) {
        const Y: f64 = 0.74;
        self.tube(middle(0.735, -0.52), middle(0.735, -0.27), 0.006, CHROME);
        for side in SIDES {
            let points = [[WHEEL, BACK_AXLE], [Y, -0.52], [Y, -0.68], [Y, -0.30]];
            let bar = points.map(|[y, z]| [side * 0.055, y, z, 0.005]);
            self.kit.pipe(&bar, 3, CHROME);
        }
    }
}
