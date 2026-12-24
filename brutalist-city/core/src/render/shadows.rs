//! Four shadow maps, each covering a larger part of the street more coarsely. The large ones are drawn less often and carried
//! along in between.

use super::view::to_texture;
use crate::math::{Vec3, round};
use glam::{DMat4 as Mat4, dvec4 as v4};

/// How far each map reaches from its middle, in meters.
pub const REACH: [f64; 4] = [22., 72., 235., 640.];
/// After how many frames each is drawn again.
const EVERY: [u32; 4] = [1, 2, 5, 11];
/// How far towards the sun something can stand and still cast a shadow into the map.
const CASTERS: f64 = 760.;

#[derive(Clone, Copy, Debug, Default)]
pub struct ShadowMap {
    /// Frames since it was drawn.
    age: u32,
    pub placed: Option<Placed>,
}

/// Where a map lies.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    /// Towards the light, and across the map.
    light: Vec3,
    right: Vec3,
    up: Vec3,
    /// Its middle along these directions, counted in whole texels, so that edges of shadows don't crawl.
    middle: [f64; 2],
    depth: f64,
    reach: f64,
    /// Meters that a texel covers.
    pub texel: f64,
}

impl ShadowMap {
    /// Lies down anew if it is time to. `i` is its number, `lazy` stretches the time between.
    pub fn follow(
        &mut self,
        i: usize,
        eye: Vec3,
        ahead: Vec3,
        light: Vec3,
        texels: u32,
        lazy: u32,
        restart: bool,
    ) -> bool {
        self.age = self.age.saturating_add(1);
        let turned = self.placed.is_none_or(|p| p.light.dot(light) < 0.99999);
        let due = self.age >= EVERY[i] * lazy || restart || self.placed.is_none() || (turned && self.age > 1);
        if due {
            // the small map takes the even frames when each is drawn less often, so the others take the odd ones
            self.age = if restart && i > 0 { lazy - 1 } else { 0 };
            self.placed = Some(Placed::new(i, eye, ahead, light, texels));
        }
        due
    }
}

impl Placed {
    fn new(i: usize, eye: Vec3, ahead: Vec3, light: Vec3, texels: u32) -> Self {
        let reach = REACH[i];
        let right = if light.y.abs() > 0.98 { Vec3::X } else { Vec3::Y }.cross(light).normalize();
        let up = light.cross(right);
        let texel = reach * 2. / f64::from(texels);
        let middle = eye + ahead * reach * if i == 0 { 0.6 } else { 0.72 };
        let snap = |along: Vec3| round(middle.dot(along) / texel) * texel;
        Self { light, right, up, middle: [snap(right), snap(up)], depth: middle.dot(light), reach, texel }
    }

    /// From a point relative to the camera to a place in the map, -1 to 1, and a depth of -1 to 1.
    pub fn matrix(&self, eye: Vec3) -> Mat4 {
        let (near, deep) = (1. / self.reach, 2. / (2. * self.reach + CASTERS + 100.));
        let (x, y, z) = (self.right * near, self.up * near, -self.light * deep);
        let depth = self.depth - eye.dot(self.light) + self.reach + CASTERS;
        Mat4::from_cols(
            v4(x.x, y.x, z.x, 0.),
            v4(x.y, y.y, z.y, 0.),
            v4(x.z, y.z, z.z, 0.),
            v4(self.off(eye, self.right, 0) * near, self.off(eye, self.up, 1) * near, depth * deep - 1., 1.),
        )
    }

    /// The same to a place in the texture.
    pub fn texture_matrix(&self, eye: Vec3) -> Mat4 {
        to_texture(self.matrix(eye))
    }

    fn off(&self, eye: Vec3, along: Vec3, i: usize) -> f64 {
        eye.dot(along) - self.middle[i]
    }

    /// Whether the shadow of a box can fall into the map.
    pub fn reaches_box(&self, [min, max]: [Vec3; 2]) -> bool {
        let (middle, half) = ((min + max) / 2., (max - min) / 2.);
        [self.right, self.up].iter().zip(self.middle).all(|(along, center)| {
            let wide = half.dot(along.abs());
            (middle.dot(*along) - center).abs() < self.reach + wide
        })
    }

    /// Whether that of a ball can. `p` is relative to the camera.
    pub fn reaches_ball(&self, eye: Vec3, p: Vec3, radius: f64) -> bool {
        let far = self.reach + radius;
        (p.dot(self.right) + self.off(eye, self.right, 0)).abs() < far
            && (p.dot(self.up) + self.off(eye, self.up, 1)).abs() < far
    }
}

/// The city from above: a square map of heights that moves along in steps.
#[derive(Clone, Copy, Debug)]
pub struct HeightMap {
    /// Its middle, across the avenue and along it.
    pub middle: [f64; 2],
    /// Where the camera was when it was drawn.
    pub drawn_at: f64,
}

impl HeightMap {
    /// Meters across, and texels.
    pub const SIZE: f64 = 640.;
    pub const TEXELS: u32 = 1024;
    /// It looks down from here, as deep as this: see shaders/height.wgsl.
    const TOP: f64 = 420.;
    const DEEP: f64 = 440.;

    pub fn new(eye: Vec3, ahead: Vec3) -> Self {
        let texel = Self::SIZE / f64::from(Self::TEXELS);
        let snap = |v: f64| round(v / texel) * texel;
        Self { middle: [snap(eye.x + ahead.x * 190.), snap(eye.z + ahead.z * 190.)], drawn_at: eye.z }
    }

    /// From a point relative to the camera to a place in the map, -1 to 1, and a depth of -1 to 1.
    pub fn matrix(&self, eye: Vec3) -> Mat4 {
        from_above(eye, self.middle, Self::SIZE, Self::TOP, Self::DEEP)
    }
}

/// Looks straight down on a square of the city, from the height `top` and as deep as `deep`: from a point relative to the camera
/// to a place of -1 to 1, and a depth of -1 to 1.
pub fn from_above(eye: Vec3, middle: [f64; 2], size: f64, top: f64, deep: f64) -> Mat4 {
    let (k, d) = (2. / size, 2. / deep);
    Mat4::from_cols(
        v4(k, 0., 0., 0.),
        v4(0., 0., -d, 0.),
        v4(0., k, 0., 0.),
        v4((eye.x - middle[0]) * k, (eye.z - middle[1]) * k, (top - eye.y) * d - 1., 1.),
    )
}
