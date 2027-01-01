//! Where the sun and the moon stand, how much dust there is, and the pictures of the sky that follow from it (`air.wgsl`).

use crate::air::{self, WAVES};
use crate::gpu::*;
use crate::lens::direction;
use wgpu::*;

/// Up to which height dust thins out, in meters.
pub const DUST: f32 = 2200.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamps {
    pub sun: [f32; 3],
    pub moon: [f32; 3],
    /// Against the sun by day.
    pub moonlight: f32,
    /// Brightness of the numbers in the pictures against real light: at night they would be too small for them.
    pub scale: f32,
}

/// Which way the sun is on its way, -1 at midnight to 1 at noon, and how high it stands, in radians.
fn high(hour: f32) -> f32 {
    let s = ((hour - 6.) / 12. * std::f32::consts::PI).sin();
    // it stays low for longer than it does in life: noon is flat and pale
    if s > 0. {
        56f32.to_radians() * s.powf(1.55) + 0.012 * (s * 20.).min(1.)
    } else {
        -35f32.to_radians() * (-s).powf(1.15)
    }
}

/// `noon`: where the sun is at noon, as an angle from x toward y.
pub fn lamps(hour: f32, noon: f32) -> Lamps {
    let turn = |hour: f32| {
        // from east over south to west
        let t = (hour - 12.) / 6.;
        noon - t * 100f32.to_radians()
    };
    let up = high(hour);
    let night = ((-up - 0.03) / 0.12).clamp(0., 1.);
    // a full moon goes where the sun was half a day ago, but not as high
    let moon_up = 0.72 * high((hour + 12.) % 24.) + 0.03;
    let sun = direction(turn(hour), up);
    let moon = direction(turn(if hour < 12. { hour + 12. } else { hour - 12. }), moon_up);
    let moonlight = 2.5e-5 * night * night * (3. - 2. * night);
    // twilight fades by some powers of ten
    let scale = 10f32.powf(4.2 * ((0.02 - up) / 0.21).clamp(0., 1.));
    Lamps { sun, moon, moonlight, scale }
}

/// Which of both casts the shadows, and where it is.
pub fn lamp(lamps: &Lamps) -> [f32; 3] {
    if lamps.moonlight > 0.5 || lamps.sun[2] < -0.02 {
        lamps.moon
    } else {
        lamps.sun
    }
}

/// How the face of the moon lies: which way its north is, to the right and up. It turns as the moon goes over the sky, seen
/// from where the sun stands `noon` at noon and the pole of the sky opposite to it, 23 degrees high.
pub fn face(moon: [f32; 3], noon: f32) -> [f32; 4] {
    let pole = direction(noon + std::f32::consts::PI, 23f32.to_radians());
    let flat = moon[0].hypot(moon[1]).max(1e-4);
    let side = [moon[1] / flat, -moon[0] / flat, 0.];
    let over = [side[1] * moon[2], -side[0] * moon[2], side[0] * moon[1] - side[1] * moon[0]];
    let dot = |a: [f32; 3]| a[0] * pole[0] + a[1] * pole[1] + a[2] * pole[2];
    let (x, y) = (dot(side), dot(over));
    let long = x.hypot(y).max(1e-4);
    [x / long, y / long, 0., 0.]
}

/// How thick the dust is (optical depth at 550 nm) if nobody has a wish: thinner under a low sun, or it would have no shadows.
/// `wish`: 0 none to 1 storm. A quarter of the way is what is usual.
pub fn thickness(up: f32, wish: f32, place: f32) -> f32 {
    let t = ((up.to_degrees().abs() - 3.) / 25.).clamp(0., 1.);
    let usual = (0.10 + 0.20 * t * t * (3. - 2. * t)) * place;
    if wish < 0.25 {
        0.02 + (usual - 0.02) * wish * 4.
    } else {
        let t = (wish - 0.25) / 0.75;
        usual + (1.7 - usual) * t.powf(1.6)
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Air {
    clean: [f32; 12],
    ozone: [f32; 12],
    dims: [f32; 12],
    scatters: [f32; 12],
    sand: [f32; 12],
    color: [[f32; 12]; 3],
    sun: [f32; 4],
    moon: [f32; 4],
    dust: [f32; 4],
}

pub struct Sky {
    what: air::Dust,
    air: Buffer,
    steps: [ComputePipeline; 4],
    /// For each step what it reads, and what it writes.
    bound: [[BindGroup; 2]; 4],
    pub all: Texture,
    pub picture: TextureView,
    /// How much light dust sends which way, in three colors.
    pub into: TextureView,
    /// What the ground gets: `Light` in `common.wgsl`.
    pub light: Buffer,
    /// What it was last made for.
    last: Option<(Lamps, f32, f32)>,
}

/// How many points the picture of the sky has. In its layer number `HAZE` is what `haze.rs` puts there.
pub const PICTURE: [u32; 2] = [192, 96];
pub const HAZE: u32 = 3;
const SIZES: [[u32; 3]; 3] = [[128, 48, 3], [32, 32, 3], [PICTURE[0], PICTURE[1], HAZE + 1]];

impl Sky {
    pub fn new(gpu: &Gpu) -> Self {
        let what = air::dust();
        let to_color = air::to_color();
        // in three colors, each with its share of the wavelengths
        let mut into = vec![];
        for i in 0..air::ANGLES {
            for row in &to_color {
                let sum: f32 = row.iter().sum();
                let v: f32 = (0..WAVES.len()).map(|w| row[w] * what.into[w * air::ANGLES + i]).sum();
                into.push((v / sum).max(0.));
            }
            into.push(1.);
        }
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let short = gpu.texture("dust", [air::ANGLES as u32, 1, 1], LIGHT, usage, 1, 1);
        gpu.fill(&short, 0, &[&halves(&into)]);
        let into = short.create_view(&Default::default());

        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING;
        let all = SIZES.map(|s| gpu.texture("air", s, LIGHT, usage, 1, 1));
        let made = all.each_ref().map(layers);
        // stands in for what is not there yet
        let none = [0, 1].map(|_| layers(&gpu.texture("nothing", [1, 1, 3], LIGHT, usage, 1, 1)));
        let light = gpu.buffer("light", BufferUsages::UNIFORM | BufferUsages::STORAGE, 7 * 16);
        let air = gpu.buffer("what is in the air", BufferUsages::UNIFORM, std::mem::size_of::<Air>());
        let sampler = gpu.device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });

        use Kind::{Canvas, Layers, Output, Sampler, Texture, Uniform};
        let reads = gpu.layout("air", ShaderStages::COMPUTE, &[Uniform, Sampler, Layers, Layers, Layers, Texture]);
        let writes = gpu.layout("air out", ShaderStages::COMPUTE, &[Canvas, Output]);
        let bound = std::array::from_fn(|k| {
            let input = |i: usize| seen(if i < k { &made[i] } else { &none[0] });
            let read = gpu.bind(
                "air",
                &reads,
                &[
                    air.as_entire_binding(),
                    BindingResource::Sampler(&sampler),
                    input(0),
                    input(1),
                    input(2),
                    seen(&into),
                ],
            );
            [read, gpu.bind("air out", &writes, &[seen(made.get(k).unwrap_or(&none[1])), light.as_entire_binding()])]
        });
        let steps = gpu.steps(
            "air",
            include_str!("shaders/air.wgsl"),
            &[&reads, &writes],
            ["cs_through", "cs_often", "cs_sky", "cs_light"],
        );
        let ([.., all], [.., picture]) = (all, made);
        Self { what, air, steps, bound, all, picture, into, light, last: None }
    }

    /// Paints the sky anew if something has changed that one could see. `aside`: how much of the dust is not in the way of the sun.
    pub fn update(&mut self, gpu: &Gpu, lamps: Lamps, dust: f32, aside: f32) {
        let same = self.last.is_some_and(|(l, d, a)| {
            let off = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).abs()).fold(0., f32::max);
            off(l.sun, lamps.sun) < 0.0012
                && off(l.moon, lamps.moon) < 0.003
                && (l.scale / lamps.scale - 1.).abs() < 0.01
                && (d / dust - 1.).abs() < 0.01
                && (a - aside).abs() < 0.005
        });
        if same {
            return;
        }
        self.last = Some((lamps, dust, aside));
        let at = |v: [f32; 3], w: f32| [v[0], v[1], v[2], w];
        let air = Air {
            clean: air::clean(),
            ozone: air::ozone(),
            dims: self.what.dims.map(|d| d * dust / DUST),
            scatters: self.what.scatters,
            sand: air::sand(),
            color: air::to_color(),
            sun: at(lamps.sun, if lamps.sun[2] > -0.4 { 1. } else { 0. }),
            moon: at(lamps.moon, lamps.moonlight),
            dust: [DUST, lamps.scale, aside, 0.],
        };
        gpu.queue.write_buffer(&self.air, 0, bytemuck::bytes_of(&air));
        let mut encoder = gpu.encoder("sky");
        for (k, step) in self.steps.iter().enumerate() {
            let mut pass = gpu.work(&mut encoder, "sky");
            pass.set_pipeline(step);
            pass.set_bind_group(0, &self.bound[k][0], &[]);
            pass.set_bind_group(1, &self.bound[k][1], &[]);
            let group = if k == 1 { 4 } else { 8 };
            let [w, h, _] = SIZES.get(k).copied().unwrap_or([1, 1, 1]);
            pass.dispatch_workgroups(w.div_ceil(group), h.div_ceil(group), 1);
        }
        gpu.submit(encoder);
    }

    /// How much of each color a meter of air takes at the ground.
    pub fn dims(&self, dust: f32) -> [f32; 3] {
        let (clean, m) = (air::clean(), air::to_color());
        // over a way on which it matters
        const FAR: f32 = 3000.;
        let left: [f32; 12] = std::array::from_fn(|i| (-(clean[i] + self.what.dims[i] * dust / DUST) * FAR).exp());
        air::sums(&m, &left).map(|v| -v.max(1e-6).ln() / FAR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numbers::{layout, ours};

    #[test]
    fn days_go_round() {
        for i in 0..2400 {
            let (a, b) = (lamps(i as f32 / 100., 1.), lamps((i + 1) as f32 / 100. % 24., 1.));
            assert!((a.sun[2] - b.sun[2]).abs() < 0.02, "{i}: {} {}", a.sun[2], b.sun[2]);
            assert!((a.moon[2] - b.moon[2]).abs() < 0.02);
            for v in [a.sun, a.moon] {
                assert!((v.iter().map(|c| c * c).sum::<f32>() - 1.).abs() < 1e-4);
            }
            // something always shines, or has just set
            assert!(a.sun[2] > -0.12 || a.moon[2] > 0.);
        }
        assert!(lamps(12., 0.).sun[2] > 0.8 && lamps(0., 0.).moon[2] > 0.5);
    }

    #[test]
    fn dust_follows_the_wish() {
        for up in [0.05, 0.3, 1.] {
            let all: Vec<f32> = (0..=20).map(|i| thickness(up, i as f32 / 20., 1.)).collect();
            assert!(all.windows(2).all(|w| w[0] < w[1]) && all[20] > 1.6);
        }
        assert!(thickness(0.1, 0.25, 1.) < 0.15);
    }

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn air_is_the_same_for_the_shader() {
        let ours = ours! { super::Air:
            clean, ozone, dims, scatters, sand, red = color + 0, green = color + 3, blue = color + 6, sun, moon, dust,
        };
        assert_eq!(layout(include_str!("shaders/air.wgsl"), "Air"), ours);
    }
}
