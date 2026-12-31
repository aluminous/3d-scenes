//! What a camera sees, and what every shader has to know about a pass.

use crate::math::*;

/// Nearest and farthest distance that is drawn.
pub const NEAR: f64 = 0.12;
pub const FAR: f64 = 42000.;

/// A camera: its place, its three directions, how much it sees.
#[derive(Clone, Copy)]
pub struct Eye {
    pub at: V3,
    pub right: V3,
    pub up: V3,
    pub ahead: V3,
    /// Angle between the lower and the upper edge.
    pub height: f64,
    /// Width to height.
    pub aspect: f64,
}

impl Eye {
    pub fn view(&self) -> Mat4 {
        view(self.at, self.right, self.up, self.ahead)
    }

    pub fn projection(&self) -> Mat4 {
        persp(self.height, self.aspect, NEAR, FAR)
    }

    /// The way through a point of the page, given from 0 to 1 from its upper left corner.
    pub fn through(&self, [x, y]: [f64; 2]) -> V3 {
        let t = (self.height / 2.).tan();
        norm(add(self.ahead, add(mul(self.right, (x * 2. - 1.) * t * self.aspect), mul(self.up, (1. - y * 2.) * t))))
    }

    /// Where a direction leaves the page, given from 0 to 1 from its lower left corner, and how far it is ahead of us.
    pub fn on_page(&self, d: V3) -> ([f64; 2], f64) {
        let ahead = dot(d, self.ahead);
        let t = ahead * (self.height / 2.).tan();
        ([0.5 + 0.5 * dot(d, self.right) / (t * self.aspect), 0.5 + 0.5 * dot(d, self.up) / t], ahead)
    }

    /// This camera as the water at height `y` shows it, and a projection that cuts away all that is under water.
    pub fn mirrored(&self, y: f64) -> (Eye, Mat4) {
        let over = |v: V3| [v[0], -v[1], v[2]];
        let up = [-self.up[0], self.up[1], -self.up[2]];
        let at = [self.at[0], 2. * y - self.at[1], self.at[2]];
        let eye = Eye { at, right: over(self.right), up, ahead: over(self.ahead), ..*self };
        let mut m = eye.projection();
        let p = m.map(f64::from);
        // the surface, seen from there, takes the place of the near plane
        let c = [eye.right[1], eye.up[1], -eye.ahead[1], at[1] - y + 0.03];
        let q = [sign(c[0]) / p[0], sign(c[1]) / p[5], -1., (1. + p[10]) / p[14]];
        let k = 2. / (0..4).map(|i| c[i] * q[i]).sum::<f64>();
        (m[2], m[6], m[10], m[14]) = ((c[0] * k) as f32, (c[1] * k) as f32, (c[2] * k + 1.) as f32, (c[3] * k) as f32);
        (eye, m)
    }
}

/// 0 for 0.
fn sign(x: f64) -> f64 {
    if x == 0. {
        0.
    } else {
        x.signum()
    }
}

/// What lies between the edges of the page and in front of us: left, right, bottom, top and near plane.
pub struct Frustum([[f64; 4]; 5]);

impl Frustum {
    pub fn new(m: &Mat4) -> Self {
        let row = |i: usize| [m[i], m[4 + i], m[8 + i], m[12 + i]].map(f64::from);
        let w = row(3);
        let plane = |i: usize, s: f64| {
            let a = row(i);
            unit(std::array::from_fn(|k| w[k] + s * a[k]))
        };
        Self([plane(0, 1.), plane(0, -1.), plane(1, 1.), plane(1, -1.), unit(w)])
    }

    /// Is any of this ball to be seen?
    pub fn ball(&self, c: V3, r: f64) -> bool {
        self.0.iter().all(|p| p[0] * c[0] + p[1] * c[1] + p[2] * c[2] + p[3] >= -r)
    }

    /// Can the shadow of this ball be seen, wherever it falls? Not if it lies beyond an edge and `light`, the way toward the sun, does
    /// not lead over that edge.
    pub fn shadow(&self, c: V3, r: f64, light: V3) -> bool {
        let n = |p: &[f64; 4]| [p[0], p[1], p[2]];
        self.0.iter().all(|p| dot(n(p), c) + p[3] >= -r || dot(n(p), light) < 0.)
    }

    /// Is any of this box to be seen? Its lower, then its upper corner.
    pub fn block(&self, [lo, hi]: [V3; 2]) -> bool {
        self.0.iter().all(|p| (0..3).map(|i| p[i] * if p[i] > 0. { hi[i] } else { lo[i] }).sum::<f64>() + p[3] >= 0.)
    }
}

fn unit(p: [f64; 4]) -> [f64; 4] {
    let l = 1. / len([p[0], p[1], p[2]]);
    p.map(|v| v * l)
}

/// The same as `Frame` in `frame.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Frame {
    /// World to clip space, and back.
    pub vp: Mat4,
    pub ivp: Mat4,
    /// World to the two shadow maps.
    pub shadows: [Mat4; 2],
    /// Place, time.
    pub cam: [f32; 4],
    /// To the right, angle of one pixel.
    pub right: [f32; 4],
    /// Up, which layer is shown.
    pub up: [f32; 4],
    pub sun: [f32; 4],
    pub disc: [f32; 4],
    pub wind: [f32; 4],
    pub res: [f32; 4],
    pub misc: [f32; 4],
    /// Sun, shade, fog; the sky from top to horizon; the clouds from light to dark; ink, air.
    pub colors: [[f32; 4]; 13],
    pub stir: [f32; 4],
    pub gust: [f32; 4],
    pub shaft: [f32; 4],
    pub lens: [f32; 4],
    pub mist: [f32; 4],
    /// See [`Patches::view`](crate::patches::Patches::view).
    pub rocks: [u32; 4],
}

impl Frame {
    /// Looks through another camera at a picture of this size.
    pub fn look(&mut self, eye: &Eye, vp: Mat4, ivp: Mat4, [w, h]: [u32; 2]) {
        (self.vp, self.ivp) = (vp, ivp);
        let set = |to: &mut [f32; 4], v: V3| (0..3).for_each(|i| to[i] = v[i] as f32);
        set(&mut self.cam, eye.at);
        set(&mut self.right, eye.right);
        set(&mut self.up, eye.up);
        self.right[3] = (eye.height / f64::from(h)) as f32;
        self.res = [w as f32, h as f32, 1. / w as f32, 1. / h as f32];
    }
}

pub fn four(v: V3, w: f64) -> [f32; 4] {
    [v[0], v[1], v[2], w].map(|v| v as f32)
}

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use wgpu::naga;

    use super::Frame;

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn layout_matches_the_shaders() {
        let module = naga::front::wgsl::parse_str(include_str!("shaders/frame.wgsl")).expect("frame.wgsl");
        let (_, theirs) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Frame")).expect("the struct");
        let naga::TypeInner::Struct { members, span } = &theirs.inner else { panic!("Frame is not a struct") };
        let theirs: Vec<_> = members.iter().map(|m| (m.name.as_deref().unwrap(), m.offset as usize)).collect();
        /// Name and offset of each field, in order.
        macro_rules! layout {
            ($($field:ident)*) => { [$((stringify!($field), offset_of!(Frame, $field))),*] };
        }
        let mut ours = layout! { vp ivp }.to_vec();
        // the shaders have a name for each part of these two
        ours.extend(["s0", "s1"].into_iter().enumerate().map(|(i, n)| (n, offset_of!(Frame, shadows) + i * 64)));
        ours.extend(layout! { cam right up sun disc wind res misc });
        let colors = "c_sun c_shade c_fog c_top c_mid c_hor c_c0 c_c1 c_c2 c_c3 c_c4 c_ink c_air".split(' ');
        ours.extend(colors.enumerate().map(|(i, n)| (n, offset_of!(Frame, colors) + i * 16)));
        ours.extend(layout! { stir gust shaft lens mist rocks });
        assert_eq!(theirs, ours);
        assert_eq!(*span as usize, size_of::<Frame>());
    }
}
