//! Where the camera stands, what it can see, and the matrices that go with it. Everything is relative to the camera, so that
//! small numbers stay exact however far down the avenue it is.

use crate::math::{Vec3, v3};
use glam::{DMat4 as Mat4, DVec4 as Vec4, dvec4 as v4};

/// Nothing nearer than this is seen, and nothing farther away.
pub const NEAR: f64 = 0.35;
pub const FAR: f64 = 6500.;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub at: Vec3,
    pub ahead: Vec3,
    pub up: Vec3,
    /// Meters a second.
    pub velocity: Vec3,
    /// From the lower to the upper edge of the picture.
    pub angle: f64,
}

/// A camera with everything that follows from it and the shape of the picture.
pub struct View {
    /// Height of the picture in units of half its distance.
    pub zoom: f64,
    /// To a place in the picture, -1 to 1, with its lowest row first, and a depth of -1 to 1.
    pub steady: Mat4,
    /// The same, moved by a part of a pixel.
    pub shifted: Mat4,
    /// Left, right, below, above, behind: positive on the side that is seen.
    planes: [Vec4; 5],
}

impl View {
    /// `shift` goes from -1 to 1 across the picture.
    pub fn new(camera: &Camera, aspect: f64, shift: [f64; 2]) -> Self {
        let right = camera.ahead.cross(camera.up).normalize();
        let up = right.cross(camera.ahead);
        let back = -camera.ahead;
        let turn = Mat4::from_cols(
            v4(right.x, up.x, back.x, 0.),
            v4(right.y, up.y, back.y, 0.),
            v4(right.z, up.z, back.z, 0.),
            Vec4::W,
        );
        let zoom = 1. / (camera.angle / 2.).tan();
        let lens = |x, y| {
            let depth = -(FAR + NEAR) / (FAR - NEAR);
            Mat4::from_cols(
                v4(zoom / aspect, 0., 0., 0.),
                v4(0., zoom, 0., 0.),
                v4(x, y, depth, -1.),
                v4(0., 0., -2. * FAR * NEAR / (FAR - NEAR), 0.),
            )
        };
        let steady = lens(0., 0.) * turn;
        let row = |i| steady.row(i);
        Self {
            zoom,
            steady,
            shifted: lens(shift[0], shift[1]) * turn,
            planes: [row(3) + row(0), row(3) - row(0), row(3) + row(1), row(3) - row(1), row(3) + row(2)],
        }
    }

    /// Whether any part of a box can be seen.
    pub fn sees_box(&self, min: Vec3, max: Vec3) -> bool {
        self.planes.iter().all(|p| {
            let n = p.truncate();
            let nearest = Vec3::select(n.cmpgt(Vec3::ZERO), max, min);
            n.dot(nearest) + p.w >= 0.
        })
    }

    /// Whether any part of a ball can be seen.
    pub fn sees_ball(&self, middle: Vec3, radius: f64) -> bool {
        self.planes.iter().all(|p| {
            let n = p.truncate();
            n.dot(middle) + p.w >= -radius * n.length()
        })
    }
}

/// From places in a picture of -1 to 1 to those that the graphics card wants: it counts rows from the other side, as every
/// picture is drawn with its lowest row first, and depth from 0 to 1.
pub fn to_card(m: Mat4) -> Mat4 {
    Mat4::from_cols(v4(1., 0., 0., 0.), v4(0., -1., 0., 0.), v4(0., 0., 0.5, 0.), v4(0., 0., 0.5, 1.)) * m
}

/// From places of -1 to 1 to places in a texture, 0 to 1, with a depth of 0 to 1.
pub fn to_texture(m: Mat4) -> Mat4 {
    Mat4::from_translation(v3(0.5, 0.5, 0.5)) * Mat4::from_scale(v3(0.5, 0.5, 0.5)) * m
}

/// The way back from a place in a texture and its depth.
pub fn from_texture(m: Mat4) -> Mat4 {
    m.inverse() * Mat4::from_translation(v3(-1., -1., -1.)) * Mat4::from_scale(v3(2., 2., 2.))
}
