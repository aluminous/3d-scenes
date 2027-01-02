//! The eye and what it sees: directions, the sides of the picture, and what lies under a point of it.

use crate::land::Land;

pub type V3 = [f32; 3];

pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-9);
    a.map(|v| v / l)
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// A direction from an angle from x toward y and one upward, in radians.
pub fn direction(turn: f32, high: f32) -> V3 {
    [turn.cos() * high.cos(), turn.sin() * high.cos(), high.sin()]
}

/// Where somebody stands and looks. Lengths are meters from the middle of a place; angles are in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub at: [f32; 2],
    /// How high the eye is above the ground.
    pub up: f32,
    /// The way we look, from x toward y, and up.
    pub to: f32,
    pub pitch: f32,
}

/// Places are made for tall pictures. A wide one shows less above and below: turned up by this pitch, in degrees, it has
/// the horizon at the same share of its height.
pub fn fit(pitch: f32, size: [f32; 2]) -> f32 {
    (pitch.to_radians().tan() * size[1] / size[0].max(size[1]).max(1.)).atan().to_degrees()
}

/// The angle that the longer side of the picture takes through another lens, in degrees. `view`: through the one that a place is
/// known with; `closer`: how often the focal length doubles, or halves if it is less than 0.
pub fn through(view: f32, closer: f32) -> f32 {
    2. * ((view.to_radians() / 2.).tan() / closer.exp2()).atan().to_degrees()
}

/// `closer` of `Now` for the setting "Focal length": so many times as long as the lens of the place.
pub fn closer(times: f32) -> f32 {
    times.clamp(0.5, 3.).log2()
}

/// So much sand, in meters, the longer side of a picture shows where it is nearest to the eye. With less of it the largest
/// grains look like pebbles.
const SAND: f32 = 0.0265;

/// How high the eye has to be above the grains, so that they get this large at the lower edge of the picture and no larger.
/// `pitch` is that of a tall picture. A wide one sees less of what lies right before the eye, so there the eye goes lower.
pub fn over_grains(pitch: f32, view: f32, size: [f32; 2]) -> f32 {
    let half = (view.to_radians() / 2.).tan();
    let below = half * size[1] / size[0].max(size[1]).max(1.);
    let (s, c) = (-fit(pitch, size)).to_radians().sin_cos();
    (SAND / 2. / half * (s + below * c)).max(0.004)
}

/// An eye that takes a picture.
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    /// Where it is, and the same as exactly as somebody has to know it who lies on the sand.
    pub eye: V3,
    pub exact: [f64; 3],
    pub right: V3,
    pub above: V3,
    pub ahead: V3,
    /// How far the picture reaches to the side and up, against how far it is away.
    pub half: [f32; 2],
}

impl Lens {
    /// `view`: the angle that the longer side of the picture takes, in degrees. `size`: of the picture.
    pub fn new(exact: [f64; 3], to: f32, pitch: f32, view: f32, size: [f32; 2]) -> Self {
        let ahead = direction(to.to_radians(), pitch.to_radians());
        let right = unit(cross(ahead, [0., 0., 1.]));
        let half = (view.to_radians() / 2.).tan() / size[0].max(size[1]).max(1.);
        Self {
            eye: exact.map(|v| v as f32),
            exact,
            right,
            above: cross(right, ahead),
            ahead,
            half: size.map(|n| n * half),
        }
    }

    /// The way to a point of the picture, from 0 to 1 from the upper left.
    pub fn ray(&self, t: [f32; 2]) -> V3 {
        let (a, b) = ((t[0] * 2. - 1.) * self.half[0], (1. - t[1] * 2.) * self.half[1]);
        unit([0, 1, 2].map(|i| self.ahead[i] + self.right[i] * a + self.above[i] * b))
    }

    /// The sides of the picture, as planes through the eye with what is seen before them.
    pub fn planes(&self) -> [V3; 4] {
        let side = |v: V3, half: f32| unit([0, 1, 2].map(|i| self.ahead[i] * half + v[i]));
        let back = |v: V3| v.map(|c| -c);
        [
            side(self.right, self.half[0]),
            side(back(self.right), self.half[0]),
            side(self.above, self.half[1]),
            side(back(self.above), self.half[1]),
        ]
    }

    /// Follows a ray until it meets the ground. Returns where, and how far away that is. `middle`: where the middle of
    /// everything lies on the land. `up`: how high the eye is above the ground, for the size of the first step.
    pub fn strike(&self, land: &Land, middle: [f32; 2], ray: V3, up: f32, reach: f32) -> Option<(V3, f32)> {
        let over = |far: f32| {
            let q = [0, 1, 2].map(|i| self.exact[i] + f64::from(ray[i] * far));
            (q[2] - land.exact_floor([0, 1].map(|i| f64::from(middle[i]) + q[i]))) as f32
        };
        let (mut far, mut before) = (up * 0.5, 0.);
        while far < reach {
            let high = over(far);
            if high < 0. {
                // between the last two
                let (mut a, mut b) = (before, far);
                for _ in 0..8 {
                    let mid = (a + b) / 2.;
                    if over(mid) < 0. {
                        b = mid;
                    } else {
                        a = mid;
                    }
                }
                return Some(([0, 1, 2].map(|i| self.eye[i] + ray[i] * b), b));
            }
            before = far;
            // on even for an eye that touches the ground
            far += (high * 0.7).max(far * 0.01).max(1e-4);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::{Level, Skin, N};
    use crate::places::PLACES;

    /// Whatever height the eye is told to have, the ground before it is found, and soon.
    #[test]
    fn an_eye_on_the_ground_sees_it() {
        let level = Level { cell: 1., corner: [0.; 2], heights: vec![0.; N * N], skin: Skin::default() };
        let land = Land::new(vec![level.into()], [].into(), [1., 0.]);
        for up in [0., 1e-6, 0.02, 2., 60.] {
            let lens = Lens::new([0., 0., up], 30., -20., 50., [1080., 2340.]);
            let ray = lens.ray([0.5; 2]);
            let (_, far) = lens.strike(&land, [500.; 2], ray, up as f32, 1000.).expect("the ground");
            assert!((far + up as f32 / ray[2]).abs() < 0.02 * up as f32 + 1e-3, "{far} m from {up} m");
        }
        assert!(Lens::new([0.; 3], 30., 20., 50., [1080., 2340.])
            .strike(&land, [500.; 2], [0., 0., 1.], 0., 1000.)
            .is_none());
    }

    /// A lens twice as long shows everything twice as large, and one as long as before the same picture.
    #[test]
    fn a_longer_lens_shows_things_larger() {
        for p in PLACES {
            assert!((through(p.view, 0.) - p.view).abs() < 1e-3);
            let wide = |closer: f32| (through(p.view, closer).to_radians() / 2.).tan();
            assert!((wide(0.) / wide(1.) - 2.).abs() < 1e-3 && (wide(-1.) / wide(0.) - 2.).abs() < 1e-3);
        }
    }

    /// Grains get as large in a tall picture as in a wide one, at the viewpoint and at the end of a flight.
    #[test]
    fn grains_are_as_large_in_any_picture() {
        let p = PLACES.iter().find(|p| p.grains).expect("grains");
        for size in [[1080., 2340.], [2340., 1080.], [1200., 1600.], [1920., 1080.], [1000., 1000.]] {
            for (pitch, view) in [(p.pitch, p.view), (-21., 32.)] {
                let up = over_grains(pitch, view, size);
                let lens = Lens::new([0., 0., up.into()], 0., fit(pitch, size), view, size);
                // how far the ground is at the lower edge, straight ahead, and how much of it the longer side takes there
                let ray = lens.ray([0.5, 1.]);
                let far = -up / ray[2] * (0..3).map(|i| ray[i] * lens.ahead[i]).sum::<f32>();
                let sand = 2. * far * lens.half[0].max(lens.half[1]);
                assert!((sand / SAND - 1.).abs() < 1e-3, "{size:?}: {sand} m of sand, from {up} m");
            }
        }
    }
}
