//! The surfaces of a car that all its parts are laid on: the body, and the cabin on top of it.
//!
//! The body is built like a boat. Upright ribs stand along the outline of its left half, from the middle of the tail round the
//! side to the middle of the nose; each has the same curve, from the sill up to the waist. The right half is its mirror image.

use super::End;
use super::plans::{Body, Plan, Trim};
use crate::fleet::Vehicle;
use crate::kit::{Detail, Finish, Grid, grid};
use crate::math::{PI, Vec3, along, lerp, sat, smooth, unit, v3};
use crate::props::finish::{CHROME, CHROME_TRIM, DARK, RUBBER};

/// Radius of the corners of the outline.
const CORNER: f64 = 0.15;
/// How far nose and tail stand out in the middle.
const BOW: f64 = 0.045;
/// Height of the lower edge at the sides, and at nose and tail.
const SILL: f64 = 0.225;
const CHIN: f64 = 0.245;

/// A rib, by the point where the outline passes it.
#[derive(Clone, Copy, Debug)]
pub struct Rib {
    pub x: f64,
    pub z: f64,
    /// Which way the body faces there, as seen from above: x and z.
    pub out: [f64; 2],
    /// The end of the car it is at; none along the sides.
    pub end: Option<End>,
    /// How much of the lean of that end it has: all in the middle, less and less round the corner.
    lean: f64,
    /// Height of the lower edge of the body.
    pub foot: f64,
}

/// A level of the body: at a fixed height, or this much above the waist.
#[derive(Clone, Copy, Debug)]
enum Level {
    /// Wherever the lower edge is.
    Foot,
    At(f64),
    Waist(f64),
}
use Level::{At, Foot, Waist};

/// From the lower edge up to where the lids and the cabin begin.
const FINE_LEVELS: [Level; 9] =
    [Foot, At(0.27), At(0.44), Waist(-0.30), Waist(-0.17), Waist(-0.05), Waist(-0.012), Waist(0.), Waist(0.012)];
const MEDIUM_LEVELS: [Level; 6] = [Foot, At(0.44), Waist(-0.17), Waist(-0.04), Waist(0.), Waist(0.012)];
const COARSE_LEVELS: [Level; 4] = [Foot, Waist(-0.17), Waist(-0.012), Waist(0.012)];

/// A car at work.
pub struct Shape {
    pub plan: &'static Plan,
    pub detail: Detail,
    pub half_length: f64,
    pub half_width: f64,
    /// Where its driver sits: to the left, up, ahead.
    pub seat: [f64; 3],
    /// Where the front and the back wheels are.
    pub axles: [f64; 2],
    pub ribs: Vec<Rib>,
}

impl Shape {
    pub fn new(vehicle: &Vehicle, plan: &'static Plan, detail: Detail) -> Self {
        let mut car = Self {
            plan,
            detail,
            half_length: vehicle.length / 2.,
            half_width: vehicle.width / 2.,
            seat: vehicle.seat,
            axles: [plan.front_axle, plan.front_axle - vehicle.wheelbase],
            ribs: Vec::new(),
        };
        car.ribs = car.outline();
        car
    }

    pub fn is_van(&self) -> bool {
        self.plan.body == Body::Van
    }

    /// What small parts are made of: window frames, handles, mirrors.
    pub fn trim(&self) -> Finish {
        match self.plan.trim {
            Trim::Chrome => CHROME_TRIM,
            Trim::Black => RUBBER,
        }
    }

    /// The same for the frames of lamps.
    pub fn lamp_trim(&self) -> Finish {
        match self.plan.trim {
            Trim::Chrome => CHROME,
            Trim::Black => DARK,
        }
    }

    // ---------------------------------------------------------------- the outline

    /// Half the width of the body at `z`. It narrows a little towards both ends.
    pub fn half_width_at(&self, z: f64) -> f64 {
        let l = self.half_length;
        self.half_width - 0.055 * smooth(0.15 * l, l, z) - 0.045 * smooth(0.3 * l, l, -z)
    }

    /// The same at an end.
    pub fn half_width_of(&self, end: End) -> f64 {
        self.half_width_at(end.sign() * self.half_length)
    }

    /// Height of the waist at `z`.
    pub fn waist(&self, z: f64) -> f64 {
        along(self.plan.waist, z)
    }

    pub fn waist_of(&self, end: End) -> f64 {
        self.waist(end.sign() * self.half_length)
    }

    /// Radius of the arches over the wheels.
    pub fn arch(&self) -> f64 {
        self.plan.wheel + 0.062
    }

    /// Height of the lower edge along the side, with the arches cut out.
    fn foot(&self, z: f64) -> f64 {
        let (wheel, arch) = (self.plan.wheel, self.arch());
        let over = |axle: f64| {
            let d = (z - axle).abs();
            if d < arch { wheel + (arch * arch - d * d).sqrt() * 0.96 } else { SILL }
        };
        self.axles.into_iter().map(over).fold(SILL, f64::max)
    }

    fn outline(&self) -> Vec<Rib> {
        let tail = self.ribs_at(End::Back);
        let mut nose = self.ribs_at(End::Front);
        nose.reverse();
        let sides = self.ribs_between(tail[tail.len() - 1].z, nose[0].z);
        [tail, sides, nose].concat()
    }

    /// The ribs of one end, from the middle round the corner.
    fn ribs_at(&self, end: End) -> Vec<Rib> {
        let e = end.sign();
        let width = self.half_width_of(end);
        let flat = width - CORNER;
        let front = |x: f64| self.half_length - BOW * (x / width).powi(2);
        let (across, round) = (self.detail.of([4, 2, 2]), self.detail.of([4, 2, 1]));
        let middle = (0..across).map(|i| {
            let x = flat * f64::from(i) / f64::from(across);
            Rib { x, z: e * front(x), out: [0., e], end: Some(end), lean: 1., foot: CHIN }
        });
        let corner = (0..=round).map(|i| {
            let (sin, cos) = (PI / 2. * (1. - f64::from(i) / f64::from(round))).sin_cos();
            let (x, z) = (flat + cos * CORNER, front(flat) - CORNER + sin * CORNER);
            Rib { x, z: e * z, out: [cos, e * sin], end: Some(end), lean: sin, foot: CHIN }
        });
        middle.chain(corner).collect()
    }

    /// The ribs along the side: at the feet of the windows, where the waist bends, closely round the arches, and evenly in
    /// between.
    fn ribs_between(&self, from: f64, to: f64) -> Vec<Rib> {
        let Plan { cabin, waist, .. } = self.plan;
        let (front, back, arch) = (cabin.windscreen.foot, cabin.back_window.foot, self.arch());
        let mut all = vec![front, front + 0.14, back, back - 0.10];
        all.extend(waist.iter().map(|p| p[0]));
        let steps = self.detail.of([9, 5, 3]);
        for axle in self.axles {
            all.extend((0..=steps).map(|i| axle - arch * 0.9999 * (f64::from(i) / f64::from(steps) * PI).cos()));
            all.extend([axle - arch - 0.006, axle + arch + 0.006]);
        }
        let mut z = from + 0.3;
        while z < to {
            all.push(z);
            z += self.detail.of([0.34, 0.95, 9.]);
        }
        all.retain(|&z| z > from + 0.02 && z < to - 0.02);
        all.sort_by(f64::total_cmp);

        // two that all but coincide become one, except at the upright edges of the arches
        let at_arch = |z: f64| self.axles.iter().any(|axle| ((z - axle).abs() - arch).abs() < 0.012);
        let needed = |i: &usize| {
            let gap = if *i > 0 { all[*i] - all[i - 1] } else { f64::MAX };
            gap > 0.03 || (gap > 0.003 && at_arch(all[*i]))
        };
        (0..all.len())
            .filter(needed)
            .map(|i| {
                let z = all[i];
                Rib { x: self.half_width_at(z), z, out: [1., 0.], end: None, lean: 0., foot: self.foot(z) }
            })
            .collect()
    }

    // ---------------------------------------------------------------- the body

    /// How far in from the outline the body stands at the height `y`, where the waist is at `waist`.
    pub fn inset(y: f64, waist: f64) -> f64 {
        let curve = [
            [0.20, 0.055],
            [0.27, 0.010],
            [0.44, 0.],
            [waist - 0.17, -0.004],
            [waist - 0.05, 0.010],
            [waist - 0.012, 0.026],
            [waist, 0.042],
            [waist + 0.012, 0.080],
        ];
        along(&curve, y)
    }

    /// The point of a rib at the height `y`.
    pub fn on_rib(&self, rib: &Rib, y: f64) -> Vec3 {
        let waist = self.waist(rib.z);
        let inset = Self::inset(y, waist);
        let lean = self.plan.lean * sat((y - 0.50) / (waist - 0.50)).powf(1.3);
        let back = rib.end.map_or(0., End::sign) * rib.lean * lean;
        v3(rib.x - rib.out[0] * inset, y, rib.z - rib.out[1] * inset - back)
    }

    /// The heights of the levels of the body, where its lower edge is at `foot` and the waist at `waist`.
    pub fn levels(&self, foot: f64, waist: f64) -> impl Iterator<Item = f64> {
        let levels: &[Level] = match self.detail {
            Detail::Fine => &FINE_LEVELS,
            Detail::Medium => &MEDIUM_LEVELS,
            Detail::Coarse => &COARSE_LEVELS,
        };
        levels.iter().map(move |level| match level {
            Foot => foot,
            At(y) => y.max(foot),
            Waist(up) => (waist + up).max(foot),
        })
    }

    /// The left half of the body. Its rows are the levels, its columns the ribs.
    pub fn body(&self) -> Grid {
        let heights: Vec<Vec<f64>> =
            self.ribs.iter().map(|rib| self.levels(rib.foot, self.waist(rib.z)).collect()).collect();
        grid(0..heights[0].len(), 0..self.ribs.len(), |level, i| self.on_rib(&self.ribs[i], heights[i][level]))
    }

    /// The point of the nose or the tail at `x` and `y`, `out` meters in front of it.
    pub fn on_end(&self, end: End, x: f64, y: f64, out: f64) -> Vec3 {
        let ribs = self.ribs.iter().filter(|rib| rib.end == Some(end));
        let mut panel: Vec<_> = ribs.map(|rib| self.on_rib(rib, y)).map(|p| [p.x, p.z]).collect();
        panel.sort_by(|a, b| a[0].total_cmp(&b[0]));
        v3(x, y, along(&panel, x.abs()) + end.sign() * out)
    }

    // ---------------------------------------------------------------- the cabin

    /// A point in the middle of the cabin, which its windows face away from.
    pub fn heart(&self) -> Vec3 {
        let cabin = &self.plan.cabin;
        v3(0., 1., (cabin.windscreen.top + cabin.back_window.top) / 2.)
    }

    /// Where the foot of the cabin stands on the body at `z`: half its width there, and its height.
    fn cabin_foot(&self, z: f64) -> [f64; 2] {
        [self.half_width_at(z) - 0.080, self.waist(z) + 0.012]
    }

    /// How far the windows bulge at the share `t` of their height.
    fn bulge(&self, t: f64) -> f64 {
        (if self.is_van() { 0.035 } else { 0.020 }) * (PI * t).sin()
    }

    /// The point of the left side of the cabin at the share `s` of the way from its front to its back and at the share `t`
    /// of the way up, `out` meters outside.
    pub fn on_cabin(&self, s: f64, t: f64, out: f64) -> Vec3 {
        let cabin = &self.plan.cabin;
        let foot = lerp(cabin.windscreen.foot, cabin.back_window.foot, s);
        let top = lerp(cabin.windscreen.top, cabin.back_window.top, s);
        let [x, y] = self.cabin_foot(foot);
        v3(lerp(x, cabin.roof, t) + self.bulge(t) + out, lerp(y, cabin.height - 0.050, t), lerp(foot, top, t))
    }

    /// The point of the windscreen or of the back window at `u`, which runs from 1 on the left to -1 on the right, and at the
    /// share `t` of the way up, `out` meters in front of it.
    pub fn on_screen(&self, end: End, u: f64, t: f64, out: f64) -> Vec3 {
        let cabin = &self.plan.cabin;
        // how far the middle stands out at the foot; at the top it is the same for both
        let (screen, bow) = match end {
            End::Front => (cabin.windscreen, 0.055),
            End::Back => (cabin.back_window, 0.035),
        };
        let [x, y] = self.cabin_foot(screen.foot);
        let middle = 1. - u * u;
        let flat = if self.is_van() { 0.2 } else { 1. };
        let way = unit(v3(0., (screen.foot - screen.top).abs(), cabin.height - y));
        let ahead = lerp(bow, 0.030, t) * middle + out * way.z;
        v3(
            u * (lerp(x, cabin.roof, t) + self.bulge(t)),
            lerp(y + 0.030 * middle * flat, cabin.height - 0.045 + 0.006 * middle, t) + out * way.y,
            lerp(screen.foot, screen.top, t) + end.sign() * ahead,
        )
    }
}
