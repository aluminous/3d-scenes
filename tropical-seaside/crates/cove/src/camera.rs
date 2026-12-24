//! Camera state and projection.

use glam::{Mat4, Vec2, Vec3, vec3, vec4};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub pos: Vec3,
    /// 0 looks out to sea (-Z); positive turns right.
    pub yaw: f32,
    pub pitch: f32,
    /// Vertical field of view in radians.
    pub fov: f32,
}

pub const NEAR: f32 = 0.06;

impl Camera {
    pub fn new(pos: Vec3, yaw: f32, pitch: f32, fov_deg: f32) -> Self {
        Self { pos, yaw, pitch, fov: fov_deg.to_radians() }
    }
    pub fn looking(pos: Vec3, at: Vec3, fov_deg: f32) -> Self {
        let d = (at - pos).normalize();
        Self::new(pos, d.x.atan2(-d.z), d.y.asin(), fov_deg)
    }
    pub fn fwd(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        vec3(sy * cp, sp, -cy * cp)
    }
    pub fn right(&self) -> Vec3 {
        vec3(self.yaw.cos(), 0.0, self.yaw.sin())
    }
    pub fn up(&self) -> Vec3 {
        self.right().cross(self.fwd())
    }
    /// Tangents of the half angles.
    pub fn tans(&self, aspect: f32) -> Vec2 {
        // tall screens get as wide a view as a square one, narrowing with it when the visitor zooms in
        let ty = (self.fov * 0.5).tan();
        let tx = (ty * aspect).max(ty.min(0.52));
        Vec2::new(tx, tx / aspect)
    }
    pub fn view(&self) -> Mat4 {
        Mat4::look_to_rh(self.pos, self.fwd(), self.up())
    }
    /// Reversed depth, infinite far plane.
    pub fn proj(&self, aspect: f32, jitter: Vec2) -> Mat4 {
        let t = self.tans(aspect);
        Mat4::from_cols(
            vec4(1.0 / t.x, 0.0, 0.0, 0.0),
            vec4(0.0, 1.0 / t.y, 0.0, 0.0),
            vec4(-jitter.x, -jitter.y, 0.0, -1.0),
            vec4(0.0, 0.0, NEAR, 0.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooming_in_narrows_the_view_on_any_screen() {
        for aspect in [0.46, 1.0, 1.78] {
            let wide = |deg: f32| Camera::looking(Vec3::ZERO, Vec3::NEG_Z, deg).tans(aspect);
            assert!(wide(27.0).x < wide(55.0).x * 0.5, "aspect {aspect}");
            assert!((wide(55.0).x / wide(55.0).y - aspect).abs() < 1e-3);
        }
    }
}
