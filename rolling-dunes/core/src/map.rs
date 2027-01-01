//! Shows a land from above while it is being made (`terrain.rs`).

use crate::gpu::*;
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    size: [f32; 2],
    middle: [f32; 2],
    scale: f32,
    cell: f32,
    share: f32,
    light: f32,
    floor: f32,
    tall: f32,
}

/// How somebody looks down on a land, who gets under way gently and comes to rest gently. What they are after moves straight to
/// the middle of the picture.
#[derive(Clone, Copy)]
struct Eye {
    /// What they are after, and how far it is from the middle of the picture, in widths of the picture.
    to: [f32; 2],
    aside: [f32; 2],
    /// How wide the picture is, in meters, as a logarithm: how it is, and how it should be.
    wide: f32,
    wanted: f32,
    /// How fast these change each second.
    slides: [f32; 2],
    widens: f32,
}

/// How soon they are there: nine tenths of the way after 2.4 s.
const HASTE: f32 = 1.6;

impl Eye {
    fn new(to: [f32; 2], wide: f32) -> Self {
        Self { to, aside: [0.; 2], wide: wide.ln(), wanted: wide.ln(), slides: [0.; 2], widens: 0. }
    }

    /// What lies in the middle, and how wide the picture is, in meters.
    fn sees(&self) -> ([f32; 2], f32) {
        let wide = self.wide.exp();
        ([0, 1].map(|k| self.to[k] - self.aside[k] * wide), wide)
    }

    /// From now on they are after this, on a land that goes round. No picture jumps, and nothing starts or stops at once.
    fn go(&mut self, to: [f32; 2], wide: f32, side: f32) {
        self.wanted = wide.ln();
        if to != self.to {
            let (at, now) = self.sees();
            for k in 0..2 {
                let far = to[k] - at[k];
                let aside = (far - (far / side).round() * side) / now;
                self.slides[k] += (self.aside[k] - aside) * self.widens;
                self.aside[k] = aside;
            }
            self.to = to;
        }
    }

    /// `dt` seconds pass, few or many.
    fn step(&mut self, dt: f32) {
        let less = (-HASTE * dt).exp();
        let near = |far: &mut f32, fast: &mut f32| {
            let push = *fast + HASTE * *far;
            (*far, *fast) = ((*far + push * dt) * less, (*fast - HASTE * push * dt) * less);
        };
        let mut far = self.wide - self.wanted;
        near(&mut far, &mut self.widens);
        self.wide = self.wanted + far;
        self.aside.iter_mut().zip(&mut self.slides).for_each(|(far, fast)| near(far, fast));
    }

    /// Whether no more than so much of the picture is left to go.
    fn is_near(&self, much: f32) -> bool {
        self.aside.iter().chain([&(self.wide - self.wanted)]).all(|far| far.abs() < much)
    }
}

pub struct Map {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
    params: Buffer,
    eye: Option<Eye>,
    last: Option<Sight>,
}

/// What there is to see: a land that goes round, how large its cells are, and where one will stand, if that is known.
#[derive(Clone)]
pub struct Sight {
    pub land: Texture,
    pub cell: f32,
    pub to: Option<[f32; 2]>,
    pub share: f32,
    /// How high the flat ground between the dunes lies, if it shows.
    pub floor: Option<f32>,
    /// How high the walls of its tableland are.
    pub tall: f32,
}

impl Map {
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        let entry = |binding, ty| BindGroupLayoutEntry { binding, visibility: ShaderStages::FRAGMENT, ty, count: None };
        let layout = gpu.device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("map"),
            entries: &[
                entry(
                    0,
                    BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: false },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
            ],
        });
        let module = gpu.module("map", include_str!("shaders/map.wgsl"));
        let pipeline = gpu.pipeline(&Look {
            label: "map",
            module: &module,
            vertex: "vs",
            fragment: "fs",
            layouts: &[&layout],
            buffers: &[],
            strip: false,
            inside: false,
            target: format,
            blend: None,
            depth: None,
            samples: 1,
        });
        let params = gpu.buffer("map", BufferUsages::UNIFORM, std::mem::size_of::<Params>());
        Self { layout, pipeline, params, eye: None, last: None }
    }

    /// What lies in the middle and how wide the picture is, in meters, as was shown last. For tests.
    pub fn seen(&self) -> Option<([f32; 2], f32)> {
        self.eye.as_ref().map(Eye::sees)
    }

    /// Whether the view still moves so that one sees it.
    pub fn moves(&self) -> bool {
        self.eye.is_some_and(|e| !e.is_near(0.01))
    }

    /// Whether we are nearly there where the view goes to.
    pub fn arrived(&self) -> bool {
        self.eye.is_none_or(|e| e.is_near(0.12))
    }

    /// What comes next is another land.
    pub fn forget(&mut self) {
        (self.eye, self.last) = (None, None);
    }

    /// `size`: of the picture, in pixels; `light`: 1, or less while it fades. If there is nothing new, what was there last is
    /// shown again.
    pub fn draw(&mut self, gpu: &Gpu, target: &TextureView, size: [u32; 2], dt: f32, light: f32, now: Option<Sight>) {
        let side = |s: &Sight| s.land.width() as f32 * s.cell;
        if now.is_some() && now.as_ref().map(side) != self.last.as_ref().map(side) {
            self.eye = None;
        }
        self.last = now.or(self.last.take());
        let Some(s) = &self.last else { return };
        let side = side(s);
        let size = size.map(|n| n as f32);
        // all of it, or as much as fits, and then down to where one will stand
        let all = side * size[0] / size[0].max(size[1]);
        let (middle, wide) = match s.to {
            Some(to) => (to, 0.16 * all),
            None => ([side / 2.; 2], all),
        };
        let eye = self.eye.get_or_insert_with(|| Eye::new(middle, wide));
        eye.go(middle, wide, side);
        eye.step(dt);
        let now = eye.sees();
        let params = Params {
            size,
            middle: now.0.map(|v| v / s.cell),
            scale: now.1 / s.cell / size[0],
            cell: s.cell,
            share: s.share,
            light,
            floor: s.floor.unwrap_or(f32::MIN),
            tall: s.tall,
        };
        gpu.queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&params));
        let view = s.land.create_view(&Default::default());
        let group = gpu.bind("map", &self.layout, &[self.params.as_entire_binding(), seen(&view)]);
        let mut encoder = gpu.encoder("map");
        {
            let mut pass = gpu.draw(&mut encoder, "map", target, None, None);
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.submit(encoder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numbers::{layout, ours};

    /// Where a point of the land is in the picture, in widths of it.
    fn shown(e: &Eye, p: [f32; 2]) -> [f32; 2] {
        let (at, wide) = e.sees();
        [0, 1].map(|k| (p[k] - at[k]) / wide)
    }

    #[test]
    fn the_view_comes_down_evenly() {
        let (side, dt) = (8192f32, 1. / 60.);
        let mut e = Eye::new([side / 2.; 2], side);
        let to = [6100f32, 1500.];
        let first = shown(&e, to);
        let (mut last, mut fast) = ((first, e.wide), 0f32);
        let mut longest = 0f32;
        for i in 0..240 {
            // what they are after gets known more exactly on the way
            e.go(if i < 60 { to } else { [to[0] + 12., to[1] - 9.] }, 0.16 * side, side);
            e.step(dt);
            let now = shown(&e, to);
            let by = (e.wide - last.1).abs().max((now[0] - last.0[0]).hypot(now[1] - last.0[1]));
            // a picture moves by hardly more or less than the one before
            assert!((by - fast).abs() < 0.0015, "picture {i}: {by} after {fast}");
            // straight to the middle, and no farther away on the way
            let aside = (now[0] * first[1] - now[1] * first[0]).abs();
            assert!(aside < 0.012 && now[0].hypot(now[1]) < last.0[0].hypot(last.0[1]) + 0.001, "picture {i}");
            (last, fast, longest) = ((now, e.wide), by, longest.max(by));
        }
        assert!(e.is_near(0.03) && longest < 0.02, "{longest}");
    }

    #[test]
    fn late_pictures_do_not_change_the_way() {
        let side = 2048f32;
        let mut both = [Eye::new([side / 2.; 2], side); 2];
        both.iter_mut().for_each(|e| e.go([200., 1900.], 0.16 * side, side));
        (0..120).for_each(|_| both[0].step(1. / 60.));
        [0.02, 0.3, 0.05, 0.7, 0.93].iter().for_each(|dt| both[1].step(*dt));
        assert!((both[0].wide - both[1].wide).abs() < 1e-3);
        // over the edge, where it is nearer
        assert!((both[0].sees().0[0] - both[1].sees().0[0]).abs() < 0.5 && both[0].aside[0] > -1.);
    }

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn what_the_map_needs_is_the_same_for_the_shader() {
        let ours = ours! { super::Params: size, middle, scale, cell, share, light, floor, tall };
        assert_eq!(layout(include_str!("shaders/map.wgsl"), "Map"), ours);
    }
}
