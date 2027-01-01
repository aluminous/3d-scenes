//! What can be seen: from the eye, or from the sun by what stands between it and something in view.

use glam::{Mat4, Vec3, Vec4};

/// Nothing lies lower than this.
const LOWEST: f32 = -14.0;

pub struct Sight {
    /// Sides of what the eye sees, and the plane in front of it.
    planes: [Vec4; 5],
    light: Option<Light>,
}

struct Light {
    /// Towards the sun.
    to: Vec3,
    map: Mat4,
    /// A finer map: what lies whole inside it casts its shadow there.
    finer: Option<Mat4>,
    /// Everything in the map counts, in view or not.
    all: bool,
}

/// How far a box reaches in the direction of a row of a matrix.
fn reach(m: &Mat4, row: usize, half: Vec3) -> f32 {
    m.row(row).truncate().abs().dot(half)
}

impl Sight {
    /// `vp`: of the camera, with an infinite far plane.
    pub fn eye(vp: &Mat4) -> Self {
        let (x, y, z, w) = (vp.row(0), vp.row(1), vp.row(2), vp.row(3));
        Self { planes: [w + x, w - x, w + y, w - y, w - z].map(|p| p / p.truncate().length().max(1e-9)), light: None }
    }

    /// What a shadow map has to hold for the picture of the camera `vp`, or with `None` all that lies in it.
    pub fn sun(vp: Option<&Mat4>, to: Vec3, map: Mat4, finer: Option<Mat4>) -> Self {
        let planes = vp.map_or([Vec4::ZERO; 5], |vp| Self::eye(vp).planes);
        Self { planes, light: Some(Light { to, map, finer, all: vp.is_none() }) }
    }

    /// Whether any of a box may be in sight: its middle and half its size.
    pub fn sees_box(&self, c: Vec3, half: Vec3) -> bool {
        let far = |p: &Vec4| p.truncate().dot(c) + p.w + p.truncate().abs().dot(half);
        let Some(l) = &self.light else {
            return self.planes.iter().all(|p| far(p) > 0.0);
        };
        let at = l.map.transform_point3(c);
        if at.x.abs() - reach(&l.map, 0, half) > 1.0 || at.y.abs() - reach(&l.map, 1, half) > 1.0 {
            return false;
        }
        if let Some(f) = &l.finer {
            let at = f.transform_point3(c);
            if at.x.abs() + reach(f, 0, half) < 0.95 && at.y.abs() + reach(f, 1, half) < 0.95 {
                return false;
            }
        }
        // follow the shadow down to the lowest ground
        let end = l.to * -((c.y + half.y - LOWEST).max(0.0) / l.to.y.max(0.05));
        l.all || self.planes.iter().all(|p| far(p) + p.truncate().dot(end).max(0.0) > -1.0)
    }

    pub fn sees_ball(&self, c: Vec3, r: f32) -> bool {
        self.sees_box(c, Vec3::splat(r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Camera;
    use glam::{Vec2, vec3};

    #[test]
    fn a_shadow_that_falls_into_the_picture_counts() {
        let cam = Camera::looking(Vec3::ZERO, vec3(0.0, 0.0, -10.0), 50.0);
        let vp = cam.proj(1.6, Vec2::ZERO) * cam.view();
        let eye = Sight::eye(&vp);
        assert!(eye.sees_ball(vec3(0.0, 0.0, -30.0), 1.0));
        assert!(!eye.sees_ball(vec3(0.0, 60.0, -30.0), 1.0));
        assert!(!eye.sees_ball(vec3(0.0, 0.0, 30.0), 1.0));
        // a tree behind the visitor, with the sun behind it
        let to = vec3(0.0, 0.5, 1.0).normalize();
        let map = Mat4::from_scale(Vec3::splat(0.01));
        let sun = Sight::sun(Some(&vp), to, map, None);
        assert!(sun.sees_ball(vec3(0.0, 8.0, 12.0), 2.0));
        assert!(!sun.sees_ball(vec3(0.0, 0.0, 60.0), 2.0));
        assert!(!sun.sees_ball(vec3(200.0, 0.0, -30.0), 2.0));
    }
}
