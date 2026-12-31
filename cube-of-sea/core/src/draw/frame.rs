//! What all shaders need to know about a moment.

use std::f64::consts::TAU;

use bytemuck::{Pod, Zeroable};

use crate::camera::View;
use crate::cubes::Cube;
use crate::math::{M4, V3, clamp01, look_at, mix, orthographic, smooth, v3};
use crate::ocean::{HALF, SIDE};
use crate::quality::Fineness;
use crate::reach::INDEX;
use crate::world::World;
use crate::yacht::Field;

type Matrix = [[f32; 4]; 4];

/// See its namesake in common.wgsl, which it has to match to the byte.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Frame {
    view: Matrix,
    back: Matrix,
    near: Matrix,
    to_boat: Matrix,
    from_boat: Matrix,
    to_shadow: Matrix,
    to_cast: Matrix,
    to_sunk: Matrix,
    to_world: [[f32; 4]; 3],
    apart: [[f32; 4]; 2],

    eye: [f32; 3],
    aspect: f32,
    sun: [f32; 3],
    dt: f32,
    sun_world: [f32; 3],
    ahead: f32,
    up: [f32; 3],
    floor_at: f32,
    ray: [f32; 3],
    base: f32,
    ray_x: [f32; 3],
    seam: f32,
    beam: [f32; 3],
    wash: f32,
    beam_x: [f32; 3],
    hull_foam: f32,
    field_min: [f32; 3],
    chop: f32,
    field_size: [f32; 3],
    fine: f32,

    sunlight: [f32; 3],
    focus: f32,
    sky_up: [f32; 3],
    sides: f32,
    sky_side: [f32; 3],
    break_at: f32,
    sky_down: [f32; 3],
    ripple: f32,
    horizon: [f32; 3],
    side_drift: f32,
    zenith: [f32; 3],
    stuff: u32,
    ground: [f32; 3],
    things: u32,
    glow: [f32; 3],
    splash_count: u32,
    absorb: [f32; 3],
    bounces: u32,
    scatter: [f32; 3],
    haze: u32,
    bounce: [f32; 3],
    land: u32,
    pool: [f32; 3],
    search: u32,
    pool_far: [f32; 3],
    shell: u32,
    back_light: [f32; 3],
    grid: u32,
    back_mid: [f32; 3],
    texel: f32,
    back_dark: [f32; 3],
    froth: f32,
    shadow_tint: [f32; 3],
    _gap: f32,

    share: [f32; 2],
    bed: [f32; 2],
    drift: [f32; 2],
    gust: [f32; 2],
    churn: [f32; 2],
    wavelets: [f32; 2],
    wavelets_across: [f32; 2],
    flag: [f32; 2],
    sway: [f32; 2],
    begin: [f32; 2],
    splashes: [[f32; 4]; 12],
}

/// Sizes in pixels: of the picture, of the water and the ground in it, and which part of those the block is on.
pub struct Sizes {
    pub picture: [u32; 2],
    pub water: [u32; 2],
    pub part: Part,
}
#[derive(Clone, Copy)]
pub struct Part {
    pub from: [u32; 2],
    pub size: [u32; 2],
}
/// Parts begin and end in steps of this many pixels, so that the pixels of ever smaller copies cover the same places in all.
pub const STEP: u32 = 16;

impl Part {
    /// The part that shows all of the block, with a step around it that stays empty. clip: from block to clip space.
    pub fn around(cube: &Cube, clip: M4, [w, h]: [u32; 2]) -> Self {
        let (low, high) = bounds(clip, HALF, [cube.base, 1.6]);
        let steps = |clip: f64, room: f64, n: u32| ((0.5 + 0.5 * clip) * f64::from(n) / f64::from(STEP) + room).clamp(0.0, f64::from(n.div_ceil(STEP)));
        let from = [steps(low.x, -1.0, w), steps(-high.y, -1.0, h)].map(|v| v as u32);
        let to = [steps(high.x, 1.0, w), steps(-low.y, 1.0, h)].map(|v| v.ceil() as u32);
        Part { from: from.map(|v| v * STEP), size: [0, 1].map(|k| to[k].saturating_sub(from[k]).max(1) * STEP) }
    }
    /// From clip space of the whole picture, of this size, to that of the part.
    fn zoom(&self, whole: [u32; 2]) -> M4 {
        let [x, y] = [0, 1].map(|k| {
            let [whole, from, size] = [whole[k], self.from[k], self.size[k]].map(f64::from);
            [whole / size, (whole - 2.0 * from) / size - 1.0]
        });
        M4::from_translation(v3(x[1], -y[1], 0.0)) * M4::from_scale(v3(x[0], y[0], 1.0))
    }
}

/// How the light and the view lie, for the choice of what to draw.
pub struct Lie {
    /// The eye in block space.
    pub eye: V3,
    /// Block to clip space: of the picture, of the part of it around the block, and of the shadow maps for things in the air
    /// and in the water.
    pub view: M4,
    pub near: M4,
    pub cast: M4,
    pub sunk: M4,
}

fn matrix(m: M4) -> Matrix {
    m.as_mat4().to_cols_array_2d()
}
fn vector(v: V3) -> [f32; 3] {
    v.as_vec3().to_array()
}
/// Phases that go on for days would grow too coarse for the shaders. They repeat with every whole number.
fn wrapped(time: f64, speeds: [f64; 2]) -> [f32; 2] {
    speeds.map(|s| (time * s).rem_euclid(1.0) as f32)
}
fn turning(time: f64, speeds: [f64; 2]) -> [f32; 2] {
    speeds.map(|s| (time * s).rem_euclid(TAU) as f32)
}

/// What becomes of sunlight that enters the water through a plane that faces n: its direction, and how much of it there is.
fn bend(sun: V3, n: V3) -> (V3, f64) {
    let eta = 1.0 / INDEX;
    let c = n.dot(sun);
    let k = (1.0 - eta * eta * (1.0 - c * c)).sqrt();
    let (s, p) = ((eta * c - k) / (eta * c + k), (c - eta * k) / (c + eta * k));
    let ray = -sun * eta - n * (k - eta * c);
    (ray, if c > 0.0 { (1.0 - 0.5 * (s * s + p * p)) * c / k } else { 0.0 })
}

/// From clip space to a place on a map, from its top left, and a depth.
fn on_map() -> M4 {
    M4::from_translation(v3(0.5, 0.5, 0.0)) * M4::from_scale(v3(0.5, -0.5, 1.0))
}
fn look_along(towards: V3, eye: V3, at: V3) -> M4 {
    look_at(eye, at, if towards.y.abs() > 0.95 { V3::X } else { V3::Y })
}
/// Where the corners of the block end up, at the least and at the most.
fn bounds(way: M4, edge: f64, heights: [f64; 2]) -> (V3, V3) {
    let (mut low, mut high) = (V3::INFINITY, V3::NEG_INFINITY);
    for x in [-edge, edge] {
        for z in [-edge, edge] {
            for y in heights {
                let p = way.project_point3(v3(x, y, z));
                (low, high) = (low.min(p), high.max(p));
            }
        }
    }
    (low, high)
}
/// A view of the whole block from one direction, for its shadows.
fn around(towards: V3, heights: [f64; 2]) -> M4 {
    let look = look_along(towards, towards * 20.0, V3::ZERO);
    let (a, b) = bounds(look, HALF + 0.05, heights);
    orthographic(a.x, b.x, a.y, b.y, -b.z, -a.z) * look
}

impl Frame {
    /// span: time since the last picture. things: whether there are any in the water, and above it.
    pub fn new(cube: &Cube, world: &World, view: &View, sizes: Sizes, span: f64, field: &Field, things: [bool; 2], q: &Fineness) -> (Frame, Lie) {
        let look = &cube.look;
        let ahead = world.left; // the picture is for now, not for the last whole step
        let time = world.time + ahead;
        let (sea, wind) = (world.ocean.sea, world.ocean.wind);

        let to_world = world.matrix(ahead);
        let to_block = to_world.inverse();
        let from_boat = world.boat.matrix(ahead);
        let sun_world = V3::from_array(look.sun_dir).normalize();
        let sun = to_block.transform_vector3(sun_world).normalize();
        let eye = to_block.transform_point3(view.eye);
        let clip = view.clip * to_world;
        let back = clip.inverse();
        let near = sizes.part.zoom(sizes.water) * clip;
        let [[width, height], [w, h]] = [sizes.picture, sizes.water].map(|s| s.map(f64::from));
        let far = |x, y| back.project_point3(v3(x, y, 1.0));
        let reach = (clip * far(0.0, 0.0).extend(1.0)).w;

        let (ray, power) = bend(sun, V3::Y);
        let (ray_x, power_x) = bend(sun, if sun.x < 0.0 { V3::NEG_X } else { V3::X });
        let sunlight = V3::from_array(look.sun.map(f64::from));

        let boat = from_boat.transform_point3(v3(0.0, 0.35, 0.0));
        let shadow = orthographic(-1.9, 1.9, -1.9, 1.9, 1.0, 14.0) * look_along(sun, boat + sun * 6.0, boat);
        let cast = around(sun, [-0.5, cube.tall]);
        let sunk = around(-ray, [cube.base, 0.5]);

        let speed = world.boat.speed().abs();
        let mut splashes = [[0.0; 4]; 12];
        splashes[..world.splashes.len()].copy_from_slice(&world.splashes);

        let frame = Frame {
            view: matrix(clip),
            back: matrix(back),
            near: matrix(near),
            to_boat: matrix(from_boat.inverse()),
            from_boat: matrix(from_boat),
            to_shadow: matrix(on_map() * shadow),
            to_cast: matrix(on_map() * cast),
            to_sunk: matrix(on_map() * sunk),
            to_world: [to_world.x_axis, to_world.y_axis, to_world.z_axis].map(|a| a.as_vec4().to_array()),
            apart: [(far(1.0, 0.0) - far(-1.0, 0.0)) / (w * reach), (far(0.0, -1.0) - far(0.0, 1.0)) / (h * reach)].map(|v| v.extend(0.0).as_vec4().to_array()),

            eye: vector(eye),
            aspect: (width / height) as f32,
            sun: vector(sun),
            dt: span as f32,
            sun_world: vector(sun_world),
            ahead: ahead as f32,
            up: vector(to_block.transform_vector3(V3::Y)),
            floor_at: world.floor as f32,
            ray: vector(ray),
            base: cube.base as f32,
            ray_x: vector(ray_x),
            seam: cube.seam,
            beam: vector(sunlight * power),
            wash: world.wash as f32,
            beam_x: vector(sunlight * power_x),
            hull_foam: (clamp01(world.boat.afloat) * (0.16 + 0.35 * sea + 1.5 * clamp01((speed - 0.5) / 1.6))) as f32,
            field_min: vector(field.min),
            chop: mix(0.72, 1.0, sea) as f32, // the rougher the sea, the sharper its crests,
            field_size: vector(field.size),
            fine: mix(0.42, 1.0, sea) as f32,

            sunlight: look.sun,
            focus: look.focus,
            sky_up: look.up,
            sides: look.sides,
            sky_side: look.side,
            break_at: mix(0.5, 0.68, sea) as f32, // and the more of them break
            sky_down: look.down,
            ripple: (2.0 * smooth(0.0, 0.3, sea)) as f32,
            horizon: look.horizon,
            side_drift: (time * 0.006).rem_euclid(1.0) as f32,
            zenith: look.zenith,
            stuff: cube.stuff,
            ground: look.floor,
            things: things[0] as u32 + 2 * things[1] as u32,
            glow: look.glow,
            splash_count: world.splashes.len() as u32,
            absorb: look.absorb,
            bounces: q.bounces,
            scatter: look.scatter,
            haze: q.haze,
            bounce: look.bounce,
            land: q.land,
            pool: look.pool[0],
            search: q.search,
            pool_far: look.pool[1],
            shell: q.shell,
            back_light: look.back[0],
            grid: q.caustic_grid,
            back_mid: look.back[1],
            texel: SIDE as f32 / q.caustic as f32,
            back_dark: look.back[2],
            froth: (time * 0.02).rem_euclid(1.0) as f32,
            shadow_tint: look.shadow,
            _gap: 0.0,

            share: [w / width, h / height].map(|v| v as f32),
            bed: look.bed,
            drift: [wind.cos(), wind.sin()].map(|k| (0.09 * sea * k) as f32),
            gust: wrapped(time, [0.011, -0.016]),
            churn: wrapped(time, [0.55, -0.4]),
            wavelets: wrapped(time, [0.045, -0.060]),
            wavelets_across: wrapped(time, [0.050, -0.035]),
            flag: turning(time, [9.0, 7.3]),
            sway: turning(time, [0.83, 0.71]),
            begin: sizes.part.from.map(|v| v as f32),
            splashes,
        };
        (frame, Lie { eye, view: clip, near, cast, sunk })
    }
}

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use wgpu::naga;

    use super::Frame;

    /// Name and offset of each field, in order.
    macro_rules! layout {
        ($($field:ident)*) => { [$((stringify!($field), offset_of!(Frame, $field))),*] };
    }

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn layout_matches_the_shaders() {
        let module = naga::front::wgsl::parse_str(include_str!("common.wgsl")).expect("common.wgsl");
        let (_, theirs) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Frame")).expect("the struct");
        let naga::TypeInner::Struct { members, span } = &theirs.inner else { panic!("Frame is not a struct") };
        let theirs: Vec<_> = members.iter().map(|m| (m.name.as_deref().unwrap(), m.offset as usize)).collect();
        #[rustfmt::skip]
        let ours = layout! {
            view back near to_boat from_boat to_shadow to_cast to_sunk to_world apart eye aspect sun dt
            sun_world ahead up floor_at ray base ray_x seam beam wash beam_x hull_foam field_min chop
            field_size fine sunlight focus sky_up sides sky_side break_at sky_down ripple horizon side_drift
            zenith stuff ground things glow splash_count absorb bounces scatter haze bounce land pool search
            pool_far shell back_light grid back_mid texel back_dark froth shadow_tint share bed drift gust
            churn wavelets wavelets_across flag sway begin splashes
        };
        assert_eq!(theirs, ours);
        assert_eq!(*span as usize, size_of::<Frame>());
    }
}
