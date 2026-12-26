//! The scene: loads the land of a place, and draws a frame.

use crate::gpu::*;
use crate::land::{self, Land, Sweep, N};
use crate::marks::{self, Marks};
use crate::mesh::{self, Patch, PER_PATCH};
use crate::places::{Place, Which, PLACES};
use crate::sky::{self, Lamps, Sky};
use crate::{air, pack};
use wgpu::*;

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    /// Seconds since the last frame.
    pub dt: f32,
    /// 0 to 24.
    pub hour: f32,
    /// 0 still to 1 storm.
    pub wind: f32,
    /// 0 none, 0.25 as usual, 1 storm.
    pub dust: f32,
    /// 0 true color to 1 the look of the photos.
    pub photo: f32,
    /// How far we have gone to the side, and are turned, -1 to 1.
    pub aside: f32,
    /// How far the view leans to the right and up, in degrees.
    pub lean: [f32; 2],
    /// Where a finger is, from 0 to 1 from the upper left.
    pub touch: Option<[f32; 2]>,
}

/// How much work goes into a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effort {
    /// How large a patch of ground may be, against how far away it is.
    pub fine: f32,
    pub samples: u32,
    /// How far `Now::lean` may turn the view to either side, in degrees.
    pub turn: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Frame {
    clip: [[f32; 4]; 4],
    right: [f32; 4],
    up: [f32; 4],
    ahead: [f32; 4],
    eye: [f32; 4],
    sun: [f32; 4],
    moon: [f32; 4],
    lamp: [f32; 4],
    wind: [f32; 4],
    levels: [[f32; 4]; 3],
    dims: [f32; 4],
    ripples: [f32; 4],
    look: [f32; 4],
    white: [f32; 4],
    size: [f32; 4],
    sand: [f32; 4],
    touch: [f32; 4],
    middle: [f32; 4],
    marks: [[f32; 4]; marks::MOST],
}

type V3 = [f32; 3];
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-9);
    a.map(|v| v / l)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn four(a: V3, w: f32) -> [f32; 4] {
    [a[0], a[1], a[2], w]
}

/// A piece of a crest from which sand blows.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Crest {
    /// Its middle, and how wide it is.
    at: [f32; 4],
    /// How far above the ground its height is on the way of the wind.
    over: [f32; 4],
    /// How thick, how far, a number of its own, the cell.
    own: [f32; 4],
}

/// What belongs to the place we are at.
struct Here {
    place: usize,
    as_it_is: Place,
    land: Land,
    points: Buffer,
    slopes: Buffer,
    corners: Buffer,
    count: u32,
    patches: Vec<Patch>,
    crests: Buffer,
    crest_count: u32,
    group: BindGroup,
    shade: Texture,
    /// What the shadows were made for, and which square of the land comes next.
    lamp: Option<V3>,
    next: usize,
    wider: Option<Sweep>,
    marks: Marks,
}

struct Screen {
    size: [u32; 2],
    light: TextureView,
    many: Option<TextureView>,
    depth: TextureView,
    smoke: TextureView,
    /// Ever smaller pictures, and the same on their way back.
    down: Vec<TextureView>,
    back: Vec<TextureView>,
    smoke_group: BindGroup,
    down_groups: Vec<BindGroup>,
    back_groups: Vec<BindGroup>,
    last_group: BindGroup,
}

pub struct Scene {
    /// Whether the finger was on sand near enough to be marked, in the last frame.
    pub struck: bool,
    pub gpu: Gpu,
    effort: Effort,
    sky: Sky,
    frame: Buffer,
    layout: BindGroupLayout,
    one: BindGroupLayout,
    two: BindGroupLayout,
    three: BindGroupLayout,
    samplers: [Sampler; 2],
    ripples: TextureView,
    noise: TextureView,
    ground: RenderPipeline,
    behind: RenderPipeline,
    smoke: RenderPipeline,
    hops: RenderPipeline,
    glare: [RenderPipeline; 2],
    last: RenderPipeline,
    here: Here,
    screen: Screen,
    /// Seconds that the wind has blown, going round after some hours.
    clock: f32,
    crept: f32,
}

/// After so many seconds the pictures of noise fit again.
const ROUND: f32 = 8192.;

const COMMON: &str = include_str!("shaders/common.wgsl");

/// Half the size again and again, down to one pixel. `size` and `parts` numbers for each pixel.
fn shrink(first: Vec<f32>, size: usize, parts: usize) -> Vec<Vec<f32>> {
    let mut all = vec![first];
    let mut n = size;
    while n > 1 {
        let from = &all[all.len() - 1];
        let m = n / 2;
        let mut to = vec![0.; m * m * parts];
        for y in 0..m {
            for x in 0..m {
                for p in 0..parts {
                    let at = |a: usize, b: usize| from[((y * 2 + b) * n + x * 2 + a) * parts + p];
                    to[(y * m + x) * parts + p] = (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4.;
                }
            }
        }
        all.push(to);
        n = m;
    }
    all
}

/// The ripples of `grow`, as slopes along and across the wind, the square of the first, and height.
fn ripples(gpu: &Gpu) -> TextureView {
    let mut bytes: &[u8] = include_bytes!("../data/ripples.bin");
    let grid = pack::unpack(&mut bytes);
    let (n, h) = (grid.n, grid.numbers());
    // height goes from -1 to 1 for 4 % of the 10.9 cells from crest to crest
    let by = 0.02 * 10.9 / 2.;
    let mut all = vec![];
    for i in 0..n * n {
        let (x, y) = (i % n, i / n);
        let at = |x: usize, y: usize| h[y % n * n + x % n].clamp(-1.4, 1.4);
        let sx = (at(x + 1, y) - at(x + n - 1, y)) * by;
        let sy = (at(x, y + 1) - at(x, y + n - 1)) * by;
        all.extend([sx, sy, sx * sx, at(x, y)]);
    }
    let levels: Vec<Vec<u8>> = shrink(all, n, 4).iter().map(|l| halves(l)).collect();
    let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    let t = gpu.texture("ripples", [n as u32, n as u32, 1], LIGHT, usage, levels.len() as u32, 1);
    gpu.fill(&t, 0, &levels.iter().map(|l| &l[..]).collect::<Vec<_>>());
    t.create_view(&Default::default())
}

/// Two kinds of soft noise and two of specks, that join at the edges.
fn noise(gpu: &Gpu) -> TextureView {
    const N: usize = 256;
    let hash = |x: usize, y: usize, k: u32| {
        let mut n =
            (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ k.wrapping_mul(0xcb1a_b31f);
        n = (n ^ (n >> 13)).wrapping_mul(0x5bd1_e995);
        n = (n ^ (n >> 15)).wrapping_mul(0x5bd1_e995);
        ((n ^ (n >> 13)) & 0xffff) as f32 / 65535.
    };
    let soft = |x: usize, y: usize, k: u32| {
        let (mut sum, mut much) = (0.5, 0.42);
        for o in 0..6 {
            let cells = 4usize << o;
            let step = N / cells;
            let (i, j) = (x / step, y / step);
            let (u, v) = ((x % step) as f32 / step as f32, (y % step) as f32 / step as f32);
            // gradient noise: no spots on the points of the grid
            let g = |a: usize, b: usize| {
                let t = hash((i + a) % cells, (j + b) % cells, k + o as u32) * std::f32::consts::TAU;
                t.cos() * (u - a as f32) + t.sin() * (v - b as f32)
            };
            let s = |t: f32| t * t * t * (t * (t * 6. - 15.) + 10.);
            let a = g(0, 0) + (g(1, 0) - g(0, 0)) * s(u);
            let b = g(0, 1) + (g(1, 1) - g(0, 1)) * s(u);
            sum += much * (a + (b - a) * s(v));
            much *= 0.52;
        }
        sum
    };
    let mut all = vec![];
    for i in 0..N * N {
        let (x, y) = (i % N, i / N);
        let speck = |a: usize, b: usize| hash((x + a) % N, (y + b) % N, 91);
        let blur = (0..9).map(|k| speck(k % 3, k / 3)).sum::<f32>() / 9.;
        all.extend([soft(x, y, 1), soft(x, y, 41), hash(x, y, 90), (blur - 0.5) * 2.2 + 0.5]);
    }
    let levels: Vec<Vec<u8>> =
        shrink(all, N, 4).iter().map(|l| l.iter().map(|v| (v.clamp(0., 1.) * 255.).round() as u8).collect()).collect();
    let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    let t = gpu.texture("noise", [N as u32, N as u32, 1], TextureFormat::Rgba8Unorm, usage, levels.len() as u32, 1);
    gpu.fill(&t, 0, &levels.iter().map(|l| &l[..]).collect::<Vec<_>>());
    t.create_view(&Default::default())
}

pub(crate) fn load(which: Which) -> Land {
    const ERG: &[u8] = include_bytes!("../data/erg.bin");
    let (files, to): (&[&[u8]], f32) = match which {
        Which::Crest => (&[ERG, include_bytes!("../data/erg-near.bin"), include_bytes!("../data/erg-feet.bin")], 35.),
        Which::Top => (&[ERG, include_bytes!("../data/erg-top.bin")], 35.),
        Which::Star => (&[ERG, include_bytes!("../data/erg-star.bin")], 35.),
        Which::Pan => (&[include_bytes!("../data/pan.bin"), include_bytes!("../data/pan-near.bin")], 80.),
    };
    let to = f32::to_radians(to);
    Land { levels: files.iter().map(|f| land::read(f)).collect(), wind: [to.cos(), to.sin()] }
}

/// Finds the crests behind which the air stands still.
fn crests(land: &Land, still: &[Sweep], anchor: [f32; 2], eye: V3, seen: impl Fn(f32, f32) -> bool) -> Vec<Crest> {
    let mut all = vec![];
    let w = land.wind;
    for (k, level) in land.levels.iter().enumerate() {
        for i in 0..N * N {
            let s = &still[k];
            if s.over[i] > 0. {
                continue;
            }
            let (x, y) = (i % N, i / N);
            // the next point downwind: does it lie in still air?
            let (a, b) = (x as f32 + w[0] * 1.5, y as f32 + w[1] * 1.5);
            let j = (b.round() as usize % N) * N + a.round() as usize % N;
            if s.over[j] <= 0. {
                continue;
            }
            let at = [level.corner[0] + x as f32 * level.cell, level.corner[1] + y as f32 * level.cell];
            // finer squares have their own
            if land.levels[k + 1..].iter().any(|l| l.weight(at[0], at[1]) > 0.5)
                || k > 0 && level.weight(at[0], at[1]) <= 0.5
            {
                continue;
            }
            let mut p = [at[0] - anchor[0], at[1] - anchor[1]];
            if k == 0 {
                p = p.map(|v| v - (v / level.side()).round() * level.side());
            }
            let far = (p[0] - eye[0]).hypot(p[1] - eye[1]);
            if far > 2200. || far > 60. && !seen((p[1] - eye[1]).atan2(p[0] - eye[0]), 0.06) {
                continue;
            }
            // far away and in fine squares not every point is needed
            let own = ((i as u32).wrapping_mul(0x9e37_79b9) >> 8 & 0xffff) as f32 / 65535.;
            let wanted = (far * 0.004).max(0.6);
            let share = (level.cell / wanted).min(1.);
            if own > share {
                continue;
            }
            let own = own / share;
            let high = land.height(at[0], at[1]);
            // how long the slope is behind it: small steps do not smoke
            let below = |s: f32| high - land.height(at[0] + w[0] * s, at[1] + w[1] * s);
            let drop = below(12.).max(below(30.) * 0.8);
            let strong = ((drop - 1.) / 6.).clamp(0., 1.);
            if strong <= 0. {
                continue;
            }
            let long = 9. + 30. * strong * (0.6 + 0.8 * own);
            let over = [0., 1., 2., 3.].map(|t: f32| below(long * t / 3.));
            all.push(Crest {
                at: [p[0], p[1], high, level.cell.max(wanted)],
                over,
                own: [strong, long, own, level.cell],
            });
        }
    }
    all
}

impl Scene {
    pub fn new(gpu: Gpu, format: TextureFormat, effort: Effort, size: [u32; 2], place: usize) -> Self {
        let sky = Sky::new(&gpu);
        let frame = gpu.buffer("frame", BufferUsages::UNIFORM, std::mem::size_of::<Frame>());
        use Kind::{Layers, Texture, Uniform};
        let both = ShaderStages::VERTEX_FRAGMENT;
        let sampler = Kind::Sampler;
        let layout = gpu.layout(
            "all",
            both,
            &[Uniform, Uniform, sampler, sampler, Layers, Texture, Layers, Layers, Layers, Layers, Texture, Texture],
        );
        let one = gpu.layout("one", ShaderStages::FRAGMENT, &[Texture]);
        let two = gpu.layout("two", ShaderStages::FRAGMENT, &[Texture; 2]);
        let three = gpu.layout("three", ShaderStages::FRAGMENT, &[Texture; 3]);
        let samplers = [AddressMode::ClampToEdge, AddressMode::Repeat].map(|mode| {
            gpu.device.create_sampler(&SamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: MipmapFilterMode::Linear,
                anisotropy_clamp: if mode == AddressMode::Repeat { 8 } else { 1 },
                ..Default::default()
            })
        });
        let module = |name: &str, text: &str| gpu.module(name, &format!("{COMMON}{text}"));
        let [ground, behind, smoke, hops, glare, last] = [
            ("ground", include_str!("shaders/ground.wgsl")),
            ("sky", include_str!("shaders/sky.wgsl")),
            ("smoke", include_str!("shaders/smoke.wgsl")),
            ("hops", include_str!("shaders/hops.wgsl")),
            ("glare", include_str!("shaders/glare.wgsl")),
            ("last", include_str!("shaders/final.wgsl")),
        ]
        .map(|(n, t)| module(n, t));
        let plain = Look {
            label: "",
            module: &ground,
            vertex: "vs",
            fragment: "fs",
            layouts: &[&layout],
            buffers: &[],
            strip: false,
            target: LIGHT,
            blend: None,
            depth: None,
            samples: 1,
        };
        let samples = effort.samples;
        let ground = gpu.pipeline(&Look {
            label: "ground",
            buffers: &[
                VertexBufferLayout {
                    array_stride: 16,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &vertex_attr_array![0 => Float32x4],
                },
                VertexBufferLayout {
                    array_stride: 4,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &vertex_attr_array![1 => Snorm16x2],
                },
            ],
            depth: Some((CompareFunction::Greater, true)),
            samples,
            ..plain
        });
        let behind = gpu.pipeline(&Look {
            label: "sky",
            module: &behind,
            depth: Some((CompareFunction::GreaterEqual, false)),
            samples,
            ..plain
        });
        let smoke = gpu.pipeline(&Look {
            label: "smoke",
            module: &smoke,
            layouts: &[&layout, &one],
            buffers: &[VertexBufferLayout {
                array_stride: 48,
                step_mode: VertexStepMode::Instance,
                attributes: &vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4],
            }],
            strip: true,
            blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            ..plain
        });
        // how far away the ground is stays as it was
        let keep = BlendComponent {
            src_factor: BlendFactor::Zero,
            dst_factor: BlendFactor::One,
            operation: BlendOperation::Add,
        };
        let hops = gpu.pipeline(&Look {
            label: "hops",
            module: &hops,
            strip: true,
            blend: Some(BlendState { alpha: keep, ..BlendState::ALPHA_BLENDING }),
            depth: Some((CompareFunction::Greater, false)),
            samples,
            ..plain
        });
        let glare = ["fs_down", "fs_up"].map(|fragment| {
            gpu.pipeline(&Look { label: "glare", module: &glare, fragment, layouts: &[&layout, &two], ..plain })
        });
        let last =
            gpu.pipeline(&Look { label: "last", module: &last, layouts: &[&layout, &three], target: format, ..plain });
        let (ripples, noise) = (ripples(&gpu), noise(&gpu));
        let place = place.min(PLACES.len() - 1);
        let here =
            Self::go(&gpu, &layout, &sky, &frame, &samplers, &ripples, &noise, effort, place, PLACES[place], None);
        let screen = Self::screen(&gpu, [&one, &two, &three], effort, size);
        Self {
            struck: false,
            gpu,
            effort,
            sky,
            frame,
            layout,
            one,
            two,
            three,
            samplers,
            ripples,
            noise,
            ground,
            behind,
            smoke,
            hops,
            glare,
            last,
            here,
            screen,
            clock: 700.,
            crept: 0.,
        }
    }

    fn screen(gpu: &Gpu, [one, two, three]: [&BindGroupLayout; 3], effort: Effort, size: [u32; 2]) -> Screen {
        let size = size.map(|n| n.max(1));
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let make = |by: u32, format, samples| {
            let [w, h] = size.map(|n| n.div_ceil(by).max(1));
            let usage = if samples > 1 || format == DEPTH { TextureUsages::RENDER_ATTACHMENT } else { usage };
            gpu.texture("picture", [w, h, 1], format, usage, 1, samples).create_view(&Default::default())
        };
        let light = make(1, LIGHT, 1);
        let many = (effort.samples > 1).then(|| make(1, LIGHT, effort.samples));
        let depth = make(1, DEPTH, effort.samples);
        let smoke = make(2, LIGHT, 1);
        let down: Vec<_> = [4, 8, 16, 32, 64].map(|by| make(by, LIGHT, 1)).into();
        let back: Vec<_> = [4, 8, 16, 32].map(|by| make(by, LIGHT, 1)).into();
        let pair = |a: &TextureView, b: &TextureView| gpu.bind("glare", two, &[seen(a), seen(b)]);
        let down_groups = (0..down.len()).map(|i| pair(if i == 0 { &light } else { &down[i - 1] }, &smoke)).collect();
        let back_groups = (0..back.len()).map(|i| pair(back.get(i + 1).unwrap_or(&down[i + 1]), &down[i])).collect();
        let smoke_group = gpu.bind("smoke", one, &[seen(&light)]);
        let last_group = gpu.bind("last", three, &[seen(&light), seen(&smoke), seen(&back[0])]);
        Screen { size, light, many, depth, smoke, down, back, smoke_group, down_groups, back_groups, last_group }
    }

    pub fn size(&self) -> [u32; 2] {
        self.screen.size
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if size != self.screen.size {
            self.screen = Self::screen(&self.gpu, [&self.one, &self.two, &self.three], self.effort, size);
        }
    }

    /// Only how fine the ground is can change later.
    pub fn set_fine(&mut self, fine: f32) {
        if fine != self.effort.fine {
            self.effort.fine = fine;
            let place = self.here.place;
            let as_it_is = self.here.as_it_is;
            self.enter(place, as_it_is);
        }
    }

    pub fn place(&self) -> usize {
        self.here.place
    }

    pub fn visit(&mut self, place: usize) {
        let place = place.min(PLACES.len() - 1);
        if place != self.here.place {
            self.enter(place, PLACES[place]);
        }
    }

    /// Goes to a place that is a little different from the one in the list. To find better ones.
    pub fn try_out(&mut self, place: usize, as_it_is: Place) {
        self.enter(place, as_it_is);
    }

    fn enter(&mut self, place: usize, as_it_is: Place) {
        let land = std::mem::replace(&mut self.here.land, Land { levels: vec![], wind: [1., 0.] });
        let old = (self.here.as_it_is.land, land);
        self.here = Self::go(
            &self.gpu,
            &self.layout,
            &self.sky,
            &self.frame,
            &self.samplers,
            &self.ripples,
            &self.noise,
            self.effort,
            place,
            as_it_is,
            Some(old),
        );
    }

    /// Makes everything that belongs to a place.
    #[allow(clippy::too_many_arguments)]
    fn go(
        gpu: &Gpu,
        layout: &BindGroupLayout,
        sky: &Sky,
        frame: &Buffer,
        samplers: &[Sampler; 2],
        ripples: &TextureView,
        noise: &TextureView,
        effort: Effort,
        place: usize,
        p: Place,
        old: Option<(Which, Land)>,
    ) -> Here {
        let land = match old {
            Some((which, land)) if which == p.land => land,
            _ => load(p.land),
        };
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let n = N as u32;
        let slopes = gpu.texture("slopes", [n, n, 3], TextureFormat::Rg16Float, usage, 9, 1);
        let marks = gpu.texture("marks", [n / 2, n / 2, 3], TextureFormat::Rg8Unorm, usage, 1, 1);
        let shade = gpu.texture("shade", [n, n, 3], TextureFormat::Rg16Float, usage, 1, 1);
        let still_t = gpu.texture("still air", [n / 2, n / 2, 3], TextureFormat::Rg16Float, usage, 1, 1);
        let mut still: Vec<Sweep> = vec![];
        for (k, level) in land.levels.iter().enumerate() {
            let s: Vec<f32> = level.slopes().iter().flatten().copied().collect();
            let mips: Vec<Vec<u8>> = shrink(s, N, 2).iter().take(9).map(|l| halves(l)).collect();
            gpu.fill(&slopes, k as u32, &mips.iter().map(|l| &l[..]).collect::<Vec<_>>());
            let open = level.open();
            let m = N / 2;
            let marks_: Vec<u8> = (0..m * m)
                .flat_map(|i| {
                    let (x, y) = (i % m, i / m);
                    let q = N / 4;
                    let o = |a: usize, b: usize| open[((y + b) / 2).min(q - 1) * q + ((x + a) / 2).min(q - 1)];
                    let open = (o(0, 0) + o(1, 0) + o(0, 1) + o(1, 1)) / 4.;
                    [level.sand[y * 2 * N + x * 2], open].map(|v| (v.clamp(0., 1.) * 255.).round() as u8)
                })
                .collect();
            gpu.fill(&marks, k as u32, &[&marks_]);
            // the wind leaves the air behind a crest alone, up to a line that falls by 14 degrees
            let s = land.sweep(k, land.wind, 0.249, still.last());
            let half_: Vec<f32> = (0..m * m)
                .flat_map(|i| {
                    let i = i / m * 2 * N + i % m * 2;
                    [s.over[i].max(0.), if s.over[i] > 0. { s.far[i] } else { 0. }]
                })
                .collect();
            gpu.fill(&still_t, k as u32, &[&halves(&half_)]);
            still.push(s);
        }

        // what may be seen from here
        let eye = [0., 0., land.height(p.at[0], p.at[1]) + p.up];
        let above = [0., 0., p.up];
        let (to, wide) = (p.to.to_radians(), (p.view * 0.5 + p.page[1] + effort.turn + 6.).to_radians());
        let seen_ = |turn: f32, radius: f32| {
            let off = (turn - to).rem_euclid(std::f32::consts::TAU);
            off.min(std::f32::consts::TAU - off) < wide + radius
        };
        // one may stand anywhere on the way from the first page to the last
        let eyes = [-1., -0.5, 0., 0.5, 1.].map(|s: f32| {
            let (x, y) = (s * p.page[0] * to.sin(), -s * p.page[0] * to.cos());
            [x, y, eye[2].max(land.height(p.at[0] + x, p.at[1] + y) + p.up * 0.7)]
        });
        let mesh = mesh::build(&land, p.at, above, effort.fine, p.smallest, seen_, &eyes);
        let crests = crests(&land, &still, p.at, eye, seen_);
        let group = gpu.bind(
            "all",
            layout,
            &[
                frame.as_entire_binding(),
                sky.light.as_entire_binding(),
                BindingResource::Sampler(&samplers[0]),
                BindingResource::Sampler(&samplers[1]),
                seen(&sky.picture),
                seen(&sky.into),
                seen(&layers(&slopes)),
                seen(&layers(&marks)),
                seen(&layers(&shade)),
                seen(&layers(&still_t)),
                seen(ripples),
                seen(noise),
            ],
        );
        Here {
            place,
            as_it_is: p,
            points: gpu.filled("ground", BufferUsages::VERTEX, &mesh.points),
            slopes: gpu.filled("how steep it is", BufferUsages::VERTEX, &mesh.slopes),
            corners: gpu.filled("corners", BufferUsages::INDEX, &mesh.corners),
            count: mesh.corners.len() as u32,
            patches: mesh.patches,
            crest_count: crests.len() as u32,
            crests: gpu.filled("crests", BufferUsages::VERTEX, &crests),
            group,
            shade,
            lamp: None,
            next: 0,
            wider: None,
            marks: Marks::default(),
            land,
        }
    }

    /// Finds the shadows, one square of the land after the other.
    fn shadows(&mut self, lamp: V3) {
        let here = &mut self.here;
        let off = here.lamp.map_or(9., |l| (0..3).map(|i| (l[i] - lamp[i]).abs()).fold(0., f32::max));
        let all = off > 0.05;
        if here.next == 0 {
            if off < 0.0015 {
                return;
            }
            here.lamp = Some(lamp);
        } else if all {
            here.lamp = Some(lamp);
            here.next = 0;
        }
        let Some(l) = here.lamp else { return };
        loop {
            let k = here.next;
            let steep = l[2].max(0.004) / l[0].hypot(l[1]).max(1e-4);
            let s = here.land.sweep(k, [-l[0], -l[1]], steep, here.wider.as_ref());
            let both: Vec<u8> = (0..N * N).flat_map(|i| halves(&[s.over[i], s.far[i]])).collect();
            self.gpu.fill(&here.shade, k as u32, &[&both]);
            here.next = (k + 1) % here.land.levels.len();
            here.wider = (here.next > 0).then_some(s);
            if here.next == 0 || !all {
                break;
            }
        }
    }

    pub fn frame(&mut self, target: &TextureView, now: &Now) {
        let p = self.here.as_it_is;
        self.clock = (self.clock + now.dt * (0.4 + 0.9 * now.wind)) % ROUND;
        self.crept = (self.crept + now.dt * 0.0006 * now.wind) % (p.ripples[0] * 512. / 10.9);

        // light
        let lamps: Lamps = sky::lamps(now.hour, p.noon.to_radians());
        let up = lamps.sun[2].asin();
        // what is in the way of the sun, and what colors the sky
        let clear = sky::thickness(up, now.dust, p.dust);
        let dust = clear.max(mix(0.22, 0.50, now.photo) * p.dust * (now.dust * 4.).min(1.));
        self.sky.update(&self.gpu, lamps, dust, dust - clear);
        let moonlit = lamps.moonlight > 0.5 || lamps.sun[2] < -0.02;
        let lamp = if moonlit { lamps.moon } else { lamps.sun };
        self.shadows(lamp);

        // where we look
        let [w, h] = self.screen.size.map(|n| n as f32);
        let to = (p.to - now.aside * p.page[1] - now.lean[0]).to_radians();
        let pitch = (p.pitch + now.lean[1]).to_radians();
        let ahead = sky::direction(to, pitch);
        let right = unit(cross(ahead, [0., 0., 1.]));
        let above = cross(right, ahead);
        let half = (p.view.to_radians() / 2.).tan();
        let (tx, ty) = (half * w / w.max(h), half * h / w.max(h));
        let side = [right[0] * now.aside * p.page[0], right[1] * now.aside * p.page[0]];
        let ground = |x: f32, y: f32| self.here.land.height(p.at[0] + x, p.at[1] + y);
        let eye = [side[0], side[1], (ground(0., 0.) + p.up).max(ground(side[0], side[1]) + p.up * 0.7)];
        let near = (p.up * 0.1).clamp(0.004, 0.5);
        let mut clip = [[0.; 4]; 4];
        for i in 0..3 {
            clip[i] = [right[i] / tx, above[i] / ty, 0., ahead[i]];
        }
        clip[3] = [-dot(right, eye) / tx, -dot(above, eye) / ty, near, -dot(ahead, eye)];

        // from the finger into the picture, until the ground is there
        let strike = |t: [f32; 2]| {
            let (a, b) = ((t[0] * 2. - 1.) * tx, (1. - t[1] * 2.) * ty);
            let d = unit(std::array::from_fn(|i| ahead[i] + right[i] * a + above[i] * b));
            let (mut far, mut before) = (p.up * 0.5, 0.);
            while far < p.up * 40. + 20. {
                let q: V3 = std::array::from_fn(|i| eye[i] + d[i] * far);
                let over = q[2] - ground(q[0], q[1]);
                if over < 0. {
                    let far = (before + far) / 2.;
                    return Some(([eye[0] + d[0] * far, eye[1] + d[1] * far], far));
                }
                before = far;
                far += (over * 0.7).max(far * 0.01);
            }
            None
        };
        let point = now.touch.and_then(strike);
        self.struck = point.is_some();
        let steep = |q: [f32; 2]| {
            (ground(q[0] + 0.3, q[1]) - ground(q[0] - 0.3, q[1]))
                .hypot(ground(q[0], q[1] + 0.3) - ground(q[0], q[1] - 0.3))
                / 0.6
        };
        // sand slides by itself where what we see is steep, rather high up in the picture
        let slide = self.here.marks.due(now.dt, now.wind, p.slides).and_then(|n| {
            (n * 9..n * 9 + 9).find_map(|n| {
                let t = [0.618, 0.755].map(|k| (n as f32 * k).fract());
                strike([0.2 + 0.7 * t[0], 0.2 + 0.4 * t[1]]).filter(|(q, _)| steep(*q) > 0.5)
            })
        });
        let steep = point.is_some_and(|(q, _)| steep(q) > 0.5);
        let under = ground(side[0], side[1]);
        let here = &mut self.here;
        if let Some((q, far)) = point {
            here.marks.touch(q, (far * 0.035).max(p.up * 0.03), steep);
        }
        if let Some((q, far)) = slide {
            here.marks.touch(q, (far * 0.04).max(p.up * 0.05), true);
        }
        here.marks.step(now.dt, now.wind);
        let drawn = here.marks.draw();

        let here = &self.here;
        let land = &here.land;
        let mut levels = [[0.; 4]; 3];
        for (to, l) in levels.iter_mut().zip(&land.levels) {
            *to = [l.corner[0] - p.at[0], l.corner[1] - p.at[1], 1. / l.side(), l.cell];
        }
        let sand = air::sums(&air::to_color(), &air::sand());
        let white = air::white_balance(mix(5900., 7900., now.photo));
        let dusk = (1. - ((lamps.sun[2] + 0.03) / 0.09).abs()).max(0.);
        let day = ((lamps.sun[2] + 0.13) / 0.16).clamp(0., 1.);
        let high = ((lamps.sun[2] - 0.35) / 0.5).clamp(0., 1.);
        let frame = Frame {
            clip,
            right: four(right.map(|v| v * tx), tx),
            up: four(above.map(|v| v * ty), ty),
            ahead: four(ahead, 0.),
            eye: four(eye, 2. * half / w.max(h)),
            sun: four(lamps.sun, if lamps.sun[2] > -0.02 { 1. } else { 0. }),
            moon: four(lamps.moon, 1. - day),
            lamp: four(lamp, lamp[2].max(0.004) / lamp[0].hypot(lamp[1]).max(1e-4)),
            wind: [land.wind[0], land.wind[1], now.wind, self.clock],
            levels,
            dims: four(self.sky.dims(dust), sky::DUST),
            ripples: [p.ripples[0], p.ripples[1], self.crept, self.effort.fine / 32.],
            look: [
                mix(0.05, 0.14, day) * (1. + 0.6 * high),
                mix(1., mix(0.80, 1.15, dusk), now.photo),
                now.photo,
                (1. - day) * (1. - day),
            ],
            white: four(white, 0.),
            size: [w, h, now.wind * now.wind * 0.0012, if p.focus[0] > 0. { p.focus[0] } else { 0. }],
            sand: four(sand, p.focus[1] * h),
            touch: [drawn.count as f32, drawn.reach, p.smoke, dusk],
            middle: [drawn.middle[0], drawn.middle[1], under, 0.],
            marks: drawn.marks,
        };
        self.gpu.queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));

        let (gpu, screen, here) = (&self.gpu, &self.screen, &self.here);
        let mut encoder = gpu.encoder("frame");
        {
            let mut pass = gpu.draw(&mut encoder, "land", &screen.light, screen.many.as_ref(), Some(&screen.depth));
            pass.set_bind_group(0, &here.group, &[]);
            pass.set_pipeline(&self.ground);
            pass.set_vertex_buffer(0, here.points.slice(..));
            pass.set_vertex_buffer(1, here.slopes.slice(..));
            pass.set_index_buffer(here.corners.slice(..), IndexFormat::Uint32);
            // the sides of the view, as planes through the eye
            let planes: Vec<V3> = [(right, tx), (above, ty)]
                .iter()
                .flat_map(|(v, t)| [1., -1.].map(|s| unit(std::array::from_fn(|i| ahead[i] * t + v[i] * s))))
                .collect();
            for (i, patch) in here.patches.iter().enumerate() {
                let to = std::array::from_fn(|k| patch.middle[k] - eye[k]);
                if planes.iter().all(|n| dot(*n, to) > -patch.radius) {
                    pass.draw_indexed(0..here.count, (i * PER_PATCH) as i32, 0..1);
                }
            }
            pass.set_pipeline(&self.behind);
            pass.draw(0..3, 0..1);
            if p.hops && now.wind > 0.05 {
                pass.set_pipeline(&self.hops);
                pass.draw(0..4, 0..700);
            }
        }
        {
            let mut pass = gpu.draw(&mut encoder, "smoke", &screen.smoke, None, None);
            if now.wind * p.smoke > 0.05 && here.crest_count > 0 {
                pass.set_bind_group(0, &here.group, &[]);
                pass.set_bind_group(1, &screen.smoke_group, &[]);
                pass.set_pipeline(&self.smoke);
                pass.set_vertex_buffer(0, here.crests.slice(..));
                pass.draw(0..16, 0..here.crest_count);
            }
        }
        let steps = (screen.down.iter().zip(&screen.down_groups).map(|s| (s, 0)))
            .chain(screen.back.iter().zip(&screen.back_groups).rev().map(|s| (s, 1)));
        for ((to, group), way) in steps {
            let mut pass = gpu.draw(&mut encoder, "glare", to, None, None);
            pass.set_bind_group(0, &here.group, &[]);
            pass.set_bind_group(1, group, &[]);
            pass.set_pipeline(&self.glare[way]);
            pass.draw(0..3, 0..1);
        }
        {
            let mut pass = gpu.draw(&mut encoder, "last", target, None, None);
            pass.set_bind_group(0, &here.group, &[]);
            pass.set_bind_group(1, &screen.last_group, &[]);
            pass.set_pipeline(&self.last);
            pass.draw(0..3, 0..1);
        }
        gpu.submit(encoder);
    }
}
