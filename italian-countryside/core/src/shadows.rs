//! Shadow maps of the sun: four that follow the eye, and a coarse one of the whole land that lasts until the sun moves.

use crate::camera::Camera;
use crate::frame::{CASCADES, Frame};
use crate::gfx::*;
use crate::sight::Sight;
use glam::{Mat4, Vec3, Vec4, vec3, vec4};
use wgpu::*;

/// Where one map hands over to the next, in metres from the eye.
const SPLIT: [f32; CASCADES] = [0.0, 9.0, 32.0, 105.0, 340.0];
/// How far beyond the picture each map reaches, for what sways and for soft edges.
const ROOM: [f32; CASCADES - 1] = [0.4, 0.8, 2.0, 5.0];
/// The part of the land that the last map covers.
const LAND: (Vec3, f32) = (vec3(40.0, 40.0, -140.0), 1000.0);

/// Offsets that keep surfaces from shading themselves.
pub const BIAS: DepthBiasState = DepthBiasState { constant: -2, slope_scale: -1.8, clamp: 0.0 };

pub struct Shadows {
    /// All maps.
    pub view: TextureView,
    layers: [TextureView; CASCADES],
    buf: Buffer,
    pub layout: BindGroupLayout,
    bind: BindGroup,
    fits: [(Mat4, Vec4); CASCADES],
    due: [bool; CASCADES],
    size: f32,
    sun: Vec3,
}

impl Shadows {
    pub fn new(g: &Gfx, size: u32) -> Self {
        let all = Extent3d { width: size, height: size, depth_or_array_layers: CASCADES as u32 };
        let map = g.tex_full("shadow maps", all, 1, DEPTH, RT, TextureDimension::D2);
        let buf = g.buffer("light matrices", 256 * CASCADES as u64, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let layout = g.layout(ShaderStages::VERTEX, &[B::UniDyn]);
        Self {
            view: map.array(),
            layers: std::array::from_fn(|i| map.layer(i as u32)),
            bind: g.bind("light", &layout, &[R::Win(&buf, 64)]),
            buf,
            layout,
            fits: [(Mat4::IDENTITY, Vec4::ZERO); CASCADES],
            due: [true; CASCADES],
            size: size as f32,
            sun: Vec3::ZERO,
        }
    }

    /// Fits those maps to the view that are drawn anew, and tells what they have to hold.
    pub fn fit(&mut self, g: &Gfx, f: &mut Frame, cam: &Camera, aspect: f32, frame: u32) -> [Option<Sight>; CASCADES] {
        let l = f.sun.truncate();
        let moved = self.sun.distance(l) > 1e-4;
        self.sun = l;
        let t = cam.tans(aspect);
        let right = Vec3::Y.cross(l).normalize_or(Vec3::X);
        let up = l.cross(right);
        for i in 0..CASCADES {
            // a map may be a little late: it is looked up with the matrix that it was drawn with
            self.due[i] = frame < 2 || moved || [true, frame % 2 == 1, frame.is_multiple_of(4), frame % 4 == 2, false][i];
            if self.due[i] {
                let (c, r, range) = if i + 1 < CASCADES {
                    let (a, b) = (SPLIT[i], SPLIT[i + 1]);
                    // smallest ball round the slice of the view
                    let k = t.length_squared();
                    let mid = ((a + b) * 0.5 * (1.0 + k)).min(b);
                    let r = ((b - mid).powi(2) + b * b * k).sqrt().max(((mid - a).powi(2) + a * a * k).sqrt());
                    (cam.pos + cam.fwd() * mid, ((r + ROOM[i]) * 8.0).ceil() / 8.0, 900.0)
                } else {
                    (LAND.0, LAND.1, 2600.0)
                };
                let texel = 2.0 * r / self.size;
                let snap = |x: f32| (x / texel).floor() * texel;
                let (cx, cy, cz) = (snap(c.dot(right)), snap(c.dot(up)), c.dot(l));
                let row = |v: Vec3, s: f32, o: f32| vec4(v.x * s, v.y * s, v.z * s, o);
                let m = Mat4::from_cols(
                    row(right, 1.0 / r, -cx / r),
                    row(up, 1.0 / r, -cy / r),
                    row(l, 1.0 / range, 0.5 - cz / range),
                    Vec4::W,
                )
                .transpose();
                self.fits[i] = (m, vec4(texel, range, 1.0 / self.size, 0.0));
                g.queue.write_buffer(&self.buf, 256 * i as u64, bytemuck::bytes_of(&m));
            }
            f.csm[i] = self.fits[i].0;
            f.csm_info[i] = self.fits[i].1;
        }
        std::array::from_fn(|i| {
            let map = self.fits[i].0;
            let whole = i + 1 == CASCADES;
            let finer = (i > 0 && !whole).then(|| self.fits[i - 1].0);
            self.due[i].then(|| Sight::sun((!whole).then_some(&f.vp_cur), l, map, finer))
        })
    }

    /// For the picture and for each map: from how far away the picture shows things as coarsely as the map does.
    pub fn coarse(&self) -> [f32; CASCADES + 1] {
        std::array::from_fn(|v| if v == 0 { 0.0 } else { self.fits[v - 1].1.x * 1000.0 })
    }

    /// Draws the maps that are due. `draw` gets a pass with the light at group 2, and the number of the map.
    pub fn draw(&self, g: &Gfx, enc: &mut CommandEncoder, shared: &BindGroup, mut draw: impl FnMut(&mut RenderPass, usize)) {
        const NAMES: [&str; CASCADES] = ["shadows 0", "shadows 1", "shadows 2", "shadows 3", "shadows of the land"];
        for i in 0..CASCADES {
            if self.due[i] {
                let mut p = g.color_pass(enc, NAMES[i], &[], Some((&self.layers[i], Some(0.0))));
                p.set_bind_group(0, shared, &[]);
                p.set_bind_group(2, &self.bind, &[256 * i as u32]);
                draw(&mut p, i);
            }
        }
    }
}
