//! An orbiting camera that keeps the whole block inside the free part of the picture.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use crate::math::{M4, V3, ease, look_at, mix, perspective, v3};
use crate::ocean::HALF;
use crate::reach::Ray;

/// Direction and height that it looks from at first, radians.
pub const HOME: [f64; 2] = [FRAC_PI_4, 0.56];
/// From just above the waterline to nearly overhead.
const HEIGHTS: [f64; 2] = [-0.02, 1.45];
const REACH: f64 = 36.0;
/// How far a drag over the shorter side of the picture turns the view, radians.
pub const DRAG: f64 = 3.4;

/// Room along the edges of the picture that the controls take up.
#[derive(Clone, Copy, Debug, Default)]
pub struct Margins {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// What the renderer needs to know.
#[derive(Clone, Copy, Default)]
pub struct View {
    pub eye: V3,
    /// World to clip space, with depths from 0 to 1.
    pub clip: M4,
}

pub struct Camera {
    w: f64,
    h: f64,
    margins: Margins,
    /// Underside of the block.
    base: f64,
    /// The highest thing on it, if it stands out.
    peak: Option<V3>,
    reach: f64,
    shift: [f64; 2],
    turn: [f64; 2],
    was: [f64; 2],
    spin: [f64; 2],
    zoom: f64,
    zoom_want: f64,
    /// Whether fingers move it.
    pub held: bool,
    /// Whether it did not stand still in the last update.
    pub moving: bool,
    /// A turn that dies away by itself, for the arrival of another cube.
    pub sweep: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Camera { w: 1.0, h: 1.0, margins: Margins::default(), base: -6.1, peak: None, reach: REACH, shift: [0.0; 2], turn: HOME, was: HOME, spin: [0.0; 2], zoom: 1.0, zoom_want: 1.0, held: false, moving: true, sweep: 0.0 }
    }
}

impl Camera {
    pub fn home(&mut self) {
        (self.turn, self.spin, self.held, self.moving) = (HOME, [0.0; 2], false, true);
        (self.zoom, self.zoom_want) = (1.0, 1.0);
    }

    /// Looks from another direction and height (radians), and from nearer or farther, at once.
    pub fn look(&mut self, turn: [f64; 2], zoom: f64) {
        self.home();
        (self.turn, self.was) = (turn, turn);
        (self.zoom, self.zoom_want) = (zoom, zoom);
    }

    /// Size of the picture and its margins, in points. All other places on the screen are in points, too.
    pub fn layout(&mut self, w: f64, h: f64, margins: Margins) {
        (self.w, self.h, self.margins) = (w.max(1.0), h.max(1.0), margins);
        self.fit();
    }
    pub fn size(&self) -> [f64; 2] {
        [self.w, self.h]
    }
    /// Turns to a block with this underside, and with this highest thing on it if it stands out.
    pub fn show(&mut self, base: f64, peak: Option<V3>) {
        (self.base, self.peak) = (base, peak);
        self.fit();
    }
    fn fit(&mut self) {
        let (w, h, m) = (self.w, self.h, self.margins);
        let mut corners = Vec::from_iter(self.peak);
        for x in [-HALF, HALF] {
            for z in [-HALF, HALF] {
                corners.extend([v3(x, self.base, z), v3(x, 0.55, z)]);
            }
        }
        let room = v3((w - m.left - m.right).max(1.0) / w, (h - m.top - m.bottom).max(1.0) / h, 1.0);
        let mut reach = REACH;
        let (mut lo, mut hi) = (V3::ZERO, V3::ZERO);
        for _ in 0..12 {
            let clip = self.view(HOME, reach, [0.0; 2]).clip;
            (lo, hi) = (V3::INFINITY, V3::NEG_INFINITY);
            for c in &corners {
                let p = clip.project_point3(*c);
                (lo, hi) = (lo.min(p), hi.max(p));
            }
            let over = (hi - lo) / 2.0 / room;
            reach *= mix(1.0, over.x.max(over.y), 0.95);
        }
        self.reach = reach;
        self.shift = [(m.left - m.right) / w - (lo.x + hi.x) / 2.0, (m.bottom - m.top) / h - (lo.y + hi.y) / 2.0];
        self.moving = true;
    }

    /// Turns the view by a drag.
    pub fn drag(&mut self, dx: f64, dy: f64) {
        let k = DRAG / self.w.min(self.h).min(900.0);
        self.turn([-dx * k, dy * k]);
    }
    /// Turns the view to the right and up, radians.
    pub fn turn(&mut self, [right, up]: [f64; 2]) {
        self.turn[0] += right;
        self.turn[1] += up;
        self.moving = true;
    }
    /// Lets it turn by itself, slower and slower.
    pub fn spin(&mut self, speed: [f64; 2]) {
        self.spin = speed;
        self.moving = true;
    }
    pub fn zoom(&mut self, f: f64) {
        self.zoom_to(self.zoom_want * f);
    }
    /// Comes this near before long, whatever it was before.
    pub fn zoom_to(&mut self, zoom: f64) {
        self.zoom_want = zoom.clamp(0.7, 2.6);
        self.moving = true;
    }

    pub fn update(&mut self, dt: f64) {
        if self.held {
            // Remember how fast it is going, for when it is let go
            for k in 0..2 {
                self.spin[k] = mix(self.spin[k], ((self.turn[k] - self.was[k]) / dt.max(1e-6)).clamp(-4.0, 4.0), ease(dt, 0.05));
            }
        } else {
            for (turn, spin) in self.turn.iter_mut().zip(&mut self.spin) {
                *turn += *spin * dt;
                *spin = if spin.abs() < 0.004 { 0.0 } else { *spin * (-dt / 0.28).exp() };
            }
        }
        self.was = self.turn;
        self.sweep = if self.sweep.abs() < 0.001 { 0.0 } else { self.sweep * (-dt / 0.3).exp() };
        let el = self.turn[1].clamp(HEIGHTS[0], HEIGHTS[1]); // soft limits
        if el != self.turn[1] {
            self.turn[1] = mix(self.turn[1], el, ease(dt, if self.held { 0.03 } else { 0.09 }));
            self.turn[1] = self.turn[1].clamp(HEIGHTS[0] - 0.02, FRAC_PI_2 - 0.01); // and hard ones for a brisk swipe
        }
        let zoom = mix(self.zoom, self.zoom_want, ease(dt, 0.09));
        self.moving = self.held || self.sweep != 0.0 || self.spin != [0.0; 2] || (zoom - self.zoom).abs() > 1e-4 || (el - self.turn[1]).abs() > 1e-4;
        self.zoom = zoom;
    }

    fn view(&self, [az, el]: [f64; 2], reach: f64, shift: [f64; 2]) -> View {
        let lens = 12.5f64.to_radians().tan(); // half the field of view across the shorter side
        let a = self.w / self.h;
        let mut clip = perspective(2.0 * if a > 1.0 { lens } else { lens / a }.atan(), a, (reach - 14.0).max(0.5), reach + 60.0);
        (clip.z_axis.x, clip.z_axis.y) = (-shift[0], -shift[1]);
        let target = v3(0.0, 0.3 + self.base / 2.0, 0.0);
        let eye = target + v3(az.sin() * el.cos(), el.sin(), az.cos() * el.cos()) * reach;
        View { eye, clip: clip * look_at(eye, target, V3::Y) }
    }
    pub fn now(&self) -> View {
        self.view([self.turn[0] + self.sweep, self.turn[1]], (self.reach / self.zoom).max(13.0), self.shift)
    }

    /// The ray under a point of the screen, in world space.
    pub fn ray(&self, x: f64, y: f64) -> Ray {
        let View { eye, clip } = self.now();
        let far = clip.inverse().project_point3(v3(x / self.w * 2.0 - 1.0, 1.0 - y / self.h * 2.0, 1.0));
        Ray { from: eye, to: (far - eye).normalize() }
    }

    /// A direction on the screen (right, towards the viewer) as a direction in the horizontal plane (x, z).
    pub fn flat(&self, right: f64, near: f64) -> [f64; 2] {
        let (s, c) = self.turn[0].sin_cos();
        [right * c + near * s, near * c - right * s]
    }
    /// The other way round.
    pub fn screen(&self, x: f64, z: f64) -> [f64; 2] {
        let (s, c) = self.turn[0].sin_cos();
        [x * c - z * s, x * s + z * c]
    }
}
