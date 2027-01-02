//! The scene: loads the land of a place, and draws a frame.

use crate::ahead::{Gaze, Way};
use crate::camera::Camera;
use crate::charts::{shrink, Atlas, Chart, Filling, Pictures};
use crate::crests::Crests;
use crate::flights::{self, Flights, Next, Plan};
use crate::gpu::*;
use crate::ground::{self, runs, Chosen, Ground, Needs, View};
use crate::haze::Haze;
use crate::hops::Hops;
use crate::land::{self, Land, LEVELS};
use crate::lens::{fit, mix, through, Lens, Stand, V3};
use crate::make::{Origin, Recipe};
use crate::map::Map;
use crate::marks::{self, Marks};
use crate::outcrops::{self, Outcrops, Sight};
use crate::places::{Place, Which, PLACES};
use crate::plume::Plume;
use crate::relief::Relief;
use crate::shadows::Shadows;
use crate::sites::Site;
use crate::sky::{self, Lamps, Sky};
use crate::slides::Slides;
use crate::streamers::Streamers;
use crate::terrain::{self, Rush, Terrain};
use crate::track::{Kind as Sort, Track, LIGHTS};
use crate::upscale::{Small, Upscale};
use crate::work::{now, together, Work};
use crate::{air, day, moon, pack, tile};
use controls::Moves;
use std::rc::Rc;
use std::sync::Arc;
use wgpu::*;

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug, Default)]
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
    /// How often the focal length is doubled, against that of the lens each place is known with. -1: halved.
    pub closer: f32,
    /// More contrast than the picture has by itself, or less: 0 as it is, 1 half as much again, -1 a third less.
    pub contrast: f32,
    /// How much the shape of the land shows in light from all over: 0 as in life, 1 as the scene is meant to be.
    pub relief: f32,
    /// How far we have gone to the side from the viewpoint of the place, and are turned, -1 to 1.
    pub aside: f32,
    /// How far the view leans to the right and up there, in degrees.
    pub lean: [f32; 2],
    /// Somebody who goes where they like stands here, and this is the height of their eye (`camera.rs`).
    pub stand: Option<(Stand, f64)>,
    /// Where a finger draws a furrow, from 0 to 1 from the upper left.
    pub touch: Option<[f32; 2]>,
    /// 1, or less while one place fades and the next one comes, down to 0: black.
    pub light: f32,
}

/// `Now::dt` while everything stands still. As good as nothing, but not the 0 that says the last picture is long ago.
pub const PAUSE: f32 = 1e-6;

/// How much work goes into a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effort {
    /// How large 32 cells of ground may be, against how far away they are.
    pub fine: f32,
    pub samples: u32,
    /// How many times larger each way the picture is than the land is drawn. 1: just as large. Otherwise there is one
    /// sample a pixel, and GSR 2 puts many small pictures together (`upscale.rs`).
    pub upscale: f32,
    /// Whether Apple's MetalFX does that in its place, where it can.
    pub metalfx: bool,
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
    levels: [[f32; 4]; LEVELS],
    windows: [[f32; 4]; LEVELS],
    dims: [f32; 4],
    ripples: [f32; 4],
    look: [f32; 4],
    white: [f32; 4],
    size: [f32; 4],
    sand: [f32; 4],
    touch: [f32; 4],
    middle: [f32; 4],
    slide: [[f32; 4]; 2],
    face: [f32; 4],
    shown: [f32; 4],
    exact: [f32; 4],
    relief: [f32; 4],
    marks: [[f32; 4]; marks::MOST],
}

/// How long it takes to go dark between a land as it grows and a place on it, or between two flights, and to get light again.
const FADE: f32 = 0.8;

fn light_after(left: f32) -> f32 {
    let t = 1. - (left / FADE).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn four(a: V3, w: f32) -> [f32; 4] {
    [a[0], a[1], a[2], w]
}

/// What belongs to the place we are at.
struct Here {
    /// On which land (`terrain.rs`).
    origin: Origin,
    place: usize,
    as_it_is: Place,
    land: Land,
    ground: Ground,
    /// Where one may look from on the way from the first page of a home screen to the last.
    eyes: Vec<V3>,
    charts: Vec<Arc<Chart>>,
    crests: Crests,
    crest_pieces: Buffer,
    pictures: Pictures,
    group: BindGroup,
    shadows: Shadows,
    /// Which levels of `shade` have rows where the land has columns.
    turned: [bool; LEVELS],
    marks: Marks,
    slides: Option<Slides>,
    /// One flies here.
    flight: Option<Box<Flying>>,
    /// `hollows`.
    hollows: [f32; 2],
}

/// Somebody flies over a land, and then over the next one.
struct Flying {
    plan: Plan,
    /// How many seconds of it have passed.
    time: f32,
    /// Somebody wants to go on to the next one.
    enough: bool,
    /// What comes after that. Nothing: it is the only one.
    flights: Option<Flights>,
    /// How long all flights over this land took before this one, in seconds.
    since: f32,
    /// How fast it goes, against how it is usually, and how fast it should.
    haste: f32,
    wanted_haste: f32,
}

impl Flying {
    fn new(plan: Plan, flights: Option<Flights>) -> Box<Self> {
        Self { plan, time: 0., enough: false, flights, since: 0., haste: 1., wanted_haste: 1. }.into()
    }

    /// What somebody will see by this second of all flights over this land, as far as that is known. `closer`: see
    /// `Now`; `at`: the middle of the place; `size`: of the picture.
    fn gaze(&self, closer: f32, time: f32, at: [f32; 2], size: [f32; 2]) -> Option<Gaze> {
        let (time, long) = (time - self.since, self.plan.track.long());
        if time < long {
            return Some(self.plan.gaze_through(closer, time, at, size));
        }
        let next = self.flights.as_ref()?.after(long - self.time)?;
        (time < long + next.track.long()).then(|| next.gaze_through(closer, time - long, at, size))
    }

    /// Whether it is time to let it go dark.
    fn over(&self) -> bool {
        let known = self.flights.as_ref().is_none_or(Flights::planned);
        self.time > self.plan.track.long() - FADE || self.enough && known
    }
}

/// The land in full size, and what reads it.
struct Side {
    light: TextureView,
    smoke_group: BindGroup,
    soft_group: BindGroup,
    blur_group: BindGroup,
    down_group: BindGroup,
    last_group: BindGroup,
}

struct Screen {
    size: [u32; 2],
    /// Two that take turns, if each picture is made with the help of the one before.
    sides: Vec<Side>,
    small: Option<Small>,
    many: Option<TextureView>,
    depth: TextureView,
    /// As it is drawn, with the dots of its steps, and without them.
    smoke: [TextureView; 2],
    /// Ever smaller pictures of what is out of focus, and what the lens makes of it.
    halves: [TextureView; 3],
    discs: TextureView,
    /// Ever smaller pictures, and the same on their way back.
    down: Vec<TextureView>,
    back: Vec<TextureView>,
    /// The same for the steps after the first, which begin with the land.
    blur_groups: [BindGroup; 3],
    down_groups: Vec<BindGroup>,
    /// Instead of that of the land, where some of the picture is out of focus.
    down_blurred: BindGroup,
    back_groups: Vec<BindGroup>,
}

pub struct Scene {
    pub gpu: Gpu,
    effort: Effort,
    sky: Sky,
    haze: Haze,
    frame: Buffer,
    layout: BindGroupLayout,
    one: BindGroupLayout,
    two: BindGroupLayout,
    four: BindGroupLayout,
    samplers: [Sampler; 3],
    /// The ripples, noise, single grains, and the face of the moon.
    patterns: [TextureView; 4],
    /// The ground, by what it `Needs`, the sky and rock, with several samples a pixel and with one. Each is made when it is needed.
    modules: [ShaderModule; 4],
    land: [Option<[RenderPipeline; 6]>; 2],
    up: Option<Upscale>,
    outcrops: Outcrops,
    /// The triangles of a square of ground, how many corners they have, and where the squares lie.
    corners: Buffer,
    corner_count: u32,
    squares: Buffer,
    chosen: Vec<Chosen>,
    /// The smoke, and what takes the dots out of it.
    smoke: [RenderPipeline; 2],
    plume: Plume,
    streamers: Streamers,
    hops: Hops,
    blur: [RenderPipeline; 3],
    glare: [RenderPipeline; 2],
    last: RenderPipeline,
    here: Here,
    /// The land that is wanted, and the place on it: as long as that is not made, we stay where we are.
    terrain: Terrain,
    wanted: usize,
    /// Whether the new land is shown as it grows, or only when it is there.
    open: bool,
    map: Option<Map>,
    /// How dark it is while a new land comes: seconds since the old one began to go, or until the new one is light.
    fade: f32,
    format: TextureFormat,
    screen: Screen,
    /// Seconds that the wind has blown, going round after some hours.
    clock: f32,
    crept: f32,
    /// The time of the grains that hop: slow for an eye close to the sand.
    hopped: f32,
    /// See `passed`.
    passed: Option<f32>,
    /// How far away things are sharp when one lies on the sand.
    focus: Option<f32>,
    /// The hour, the eye in the last frame, and the lamp.
    hour: f32,
    eye: V3,
    lamp: V3,
}

/// So many pixels the ground may lie beside where it should be, before its cells get smaller.
const EVEN: f32 = 1.5;
/// At most so many squares of ground are in a picture.
const SQUARES: usize = 2048;
/// After so many seconds of their time all of them start anew. The numbers of the shader would get coarse.
const FILM: f32 = 40.;

/// After so many seconds the pictures of noise fit again.
const ROUND: f32 = 8192.;

const COMMON: &str = concat!(include_str!("shaders/grain.wgsl"), include_str!("shaders/common.wgsl"));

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
    let levels: Vec<Vec<u8>> = now(shrink(all, n, 4, &mut Work::default())).iter().map(|l| halves(l)).collect();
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
    let levels: Vec<Vec<u8>> = now(shrink(all, N, 4, &mut Work::default()))
        .iter()
        .map(|l| l.iter().map(|v| (v.clamp(0., 1.) * 255.).round() as u8).collect())
        .collect();
    let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    let t = gpu.texture("noise", [N as u32, N as u32, 1], TextureFormat::Rgba8Unorm, usage, levels.len() as u32, 1);
    gpu.fill(&t, 0, &levels.iter().map(|l| &l[..]).collect::<Vec<_>>());
    t.create_view(&Default::default())
}

/// How high the ground is in the hollows, and how high above that dust hangs that only strong wind lifts, in meters: it fills
/// the lower half of a sea of large dunes.
fn hollows(land: &Land) -> [f32; 2] {
    let mut all: Vec<f32> = land.levels[0].heights.iter().step_by(211).copied().collect();
    all.sort_unstable_by(f32::total_cmp);
    let low = all[all.len() / 20];
    [low, (all[all.len() / 2] - low).clamp(16., 45.)]
}

/// The squares of the land that was there from the beginning, from the widest on.
pub(crate) fn files(which: Which) -> &'static [&'static [u8]] {
    const ERG: &[u8] = include_bytes!("../data/erg.bin");
    const PAN: &[u8] = include_bytes!("../data/pan.bin");
    match which {
        Which::Crest => &[
            ERG,
            include_bytes!("../data/erg-near.bin"),
            include_bytes!("../data/erg-near-fine.bin"),
            include_bytes!("../data/erg-feet.bin"),
        ],
        Which::Star => &[ERG, include_bytes!("../data/erg-star.bin"), include_bytes!("../data/erg-star-fine.bin")],
        Which::Pan => &[PAN, include_bytes!("../data/pan-near.bin")],
        Which::Rocks => &[PAN, include_bytes!("../data/pan-rocks.bin")],
    }
}

pub fn load(which: Which) -> Land {
    let recipe = Recipe::first(terrain::kind(which));
    let to = recipe.today().to_radians();
    let levels = files(which).iter().map(|f| land::read(f).into()).collect();
    Land::new(levels, recipe.rocks, [to.cos(), to.sin()])
}

/// What every land needs for its pictures.
type Shared<'a> = (&'a BindGroupLayout, &'a Sky, &'a Buffer, &'a [Sampler; 3], &'a [TextureView; 4]);

impl Scene {
    pub fn new(gpu: Gpu, format: TextureFormat, effort: Effort, size: [u32; 2], place: usize) -> Self {
        let sky = Sky::new(&gpu);
        let frame = gpu.buffer("frame", BufferUsages::UNIFORM, std::mem::size_of::<Frame>());
        use Kind::{Exact, Layers, Texture, Uniform};
        let both = ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE;
        let sampler = Kind::Sampler;
        let layout = gpu.layout(
            "all",
            both,
            &[
                Uniform, Uniform, sampler, sampler, Layers, Texture, Layers, Layers, Layers, Layers, Texture, Texture,
                Exact, Texture, Texture, Texture, sampler,
            ],
        );
        let one = gpu.layout("one", ShaderStages::FRAGMENT, &[Texture]);
        let two = gpu.layout("two", ShaderStages::FRAGMENT, &[Texture; 2]);
        let four = gpu.layout("four", ShaderStages::FRAGMENT, &[Texture; 4]);
        let linear = SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            ..Default::default()
        };
        let mode = AddressMode::Repeat;
        let round = SamplerDescriptor { address_mode_u: mode, address_mode_v: mode, ..linear };
        // the last one is for `textureGather`: not all graphics cards leave the smaller pictures alone there by themselves
        let samplers = [
            linear,
            SamplerDescriptor { anisotropy_clamp: 8, ..round.clone() },
            SamplerDescriptor { lod_max_clamp: 0., mipmap_filter: MipmapFilterMode::Nearest, ..round },
        ]
        .map(|s| gpu.device.create_sampler(&s));
        let common = metalfx::brighter(format) + COMMON;
        let haze = Haze::new(&gpu, &common, &sky, &frame, &samplers);
        let module = |name: &str, text: &str| gpu.module(name, &format!("{common}{text}"));
        let [ground, rock, behind, upscale, smoke, blur, glare, last] = [
            (
                "ground",
                concat!(
                    include_str!("shaders/running.wgsl"),
                    include_str!("shaders/beside.wgsl"),
                    include_str!("shaders/ground.wgsl")
                ),
            ),
            ("rock", concat!(include_str!("shaders/beside.wgsl"), include_str!("shaders/rock.wgsl"))),
            ("sky", include_str!("shaders/sky.wgsl")),
            ("upscale", include_str!("shaders/upscale.wgsl")),
            (
                "smoke",
                concat!(
                    include_str!("shaders/slice.wgsl"),
                    include_str!("shaders/running.wgsl"),
                    include_str!("shaders/smoke.wgsl")
                ),
            ),
            ("blur", include_str!("shaders/blur.wgsl")),
            ("glare", include_str!("shaders/glare.wgsl")),
            (
                "last",
                concat!(
                    include_str!("shaders/final.wgsl"),
                    include_str!("shaders/hop.wgsl"),
                    include_str!("shaders/hopping.wgsl")
                ),
            ),
        ]
        .map(|(n, t)| module(n, t));
        let plain = Look {
            label: "",
            module: &smoke,
            vertex: "vs",
            fragment: "fs",
            layouts: &[&layout],
            buffers: &[],
            strip: false,
            inside: false,
            target: LIGHT,
            blend: None,
            depth: None,
            samples: 1,
        };
        let smoke = gpu.pipeline(&Look {
            label: "smoke",
            layouts: &[&layout, &one, &two, &one],
            buffers: &[VertexBufferLayout {
                array_stride: 48,
                step_mode: VertexStepMode::Instance,
                attributes: &vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4],
            }],
            strip: true,
            inside: true,
            blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            ..plain
        });
        let [soft, first, half, disc] = [("fs_smoke", &two), ("fs_first", &two), ("fs_half", &one), ("fs_disc", &one)]
            .map(|(fragment, from)| {
                gpu.pipeline(&Look { label: "blur", module: &blur, fragment, layouts: &[&layout, from], ..plain })
            });
        let (smoke, blur) = ([smoke, soft], [first, half, disc]);
        let glare = ["fs_down", "fs_up"].map(|fragment| {
            gpu.pipeline(&Look { label: "glare", module: &glare, fragment, layouts: &[&layout, &two], ..plain })
        });
        let finish = Look { label: "last", module: &last, layouts: &[&layout, &four], target: format, ..plain };
        let last = gpu.pipeline(&finish);
        let patterns: [fn(&Gpu) -> TextureView; 4] = [ripples, noise, tile::tile, moon::picture];
        let patterns = together(patterns, |make| make(&gpu)).try_into().expect("as many");
        let corners = ground::corners();
        let corner_count = corners.len() as u32;
        let corners = gpu.filled("corners", BufferUsages::INDEX, &corners);
        let squares = gpu.buffer("squares", BufferUsages::VERTEX, SQUARES * 16);
        let place = place.min(PLACES.len() - 1);
        let land = load(PLACES[place].land);
        let (p, flight) = Self::take_off(&gpu, Origin::default(), PLACES[place], &land);
        let shared = (&layout, &sky, &frame, &samplers, &patterns);
        let mut here = Self::go(&gpu, shared, (Origin::default(), place), p, land);
        here.flight = flight;
        let mut outcrops = Outcrops::new(&gpu, &rock, (&patterns[1], &samplers[2]));
        outcrops.enter(&gpu, p.at, &mut here.land);
        let hops = Hops::new(&gpu, &common, &layout, &outcrops.layout, finish);
        here.eyes = Self::eyes(&here.land, &p).into();
        let terrain = Terrain::new(Origin::default());
        let mut land = [None, None];
        let mut up = None;
        let modules = [ground, behind, upscale, rock];
        let layouts = [&layout, &one, &outcrops.layout, &outcrops.own];
        Self::prepare(&gpu, layouts, &modules, effort, &mut land, &mut up);
        let screen = Self::screen(&gpu, [&one, &two, &four], effort, up.as_ref(), size);
        let plume = Plume::new(&gpu, &two, &samplers);
        let streamers = Streamers::new(&gpu, &one, &patterns[1], &samplers[1]);
        let mut scene = Self {
            gpu,
            effort,
            sky,
            haze,
            frame,
            layout,
            one,
            two,
            four,
            samplers,
            patterns,
            modules,
            land,
            up,
            outcrops,
            corners,
            corner_count,
            squares,
            chosen: vec![],
            smoke,
            plume,
            streamers,
            hops,
            blur,
            glare,
            last,
            here,
            terrain,
            wanted: place,
            open: false,
            map: None,
            fade: 0.,
            format,
            screen,
            // somewhat gusty at every place of the first lands, and with lulls later on
            clock: 240.,
            crept: 0.,
            hopped: 0.,
            passed: None,
            focus: None,
            hour: PLACES[place].hour,
            eye: [0.; 3],
            lamp: [0.; 3],
        };
        scene.look_ahead();
        scene
    }

    /// Begins to fly, if that is what one does at this place. Returns the place as it is then.
    fn take_off(gpu: &Gpu, origin: Origin, p: Place, land: &Land) -> (Place, Option<Box<Flying>>) {
        if !p.flies {
            return (p, None);
        }
        let (flights, plan) = Flights::new(gpu, origin, land);
        let p = plan.place(flights.site(), p.hour);
        (p, Some(Flying::new(plan, Some(flights))))
    }

    /// Where somebody is who flies, and how high. `now.stand` only tells how they turn their head. What comes next is worked
    /// out on the way.
    fn fly(&mut self, now: &Now) -> Option<(Stand, f64)> {
        // one land at a time is enough to make
        let terrain = (!self.waits()).then_some(&self.terrain);
        let here = &mut self.here;
        let flying = here.flight.as_mut()?;
        let p = &mut here.as_it_is;
        let size = self.screen.size.map(|n| n as f32);
        let (turn, pitch) =
            now.stand.map_or((-now.aside * p.page[1], fit(p.pitch, size)), |(s, _)| (s.to - p.to, s.pitch));
        flying.haste += (flying.wanted_haste - flying.haste) * (1. - (-now.dt * 1.6).exp());
        flying.time += now.dt * flying.haste;
        let q = flying.plan.track.at(flying.time);
        p.view = q.view;
        let up = flying.plan.track.clear(q.up, size);
        let stand = Stand {
            at: [0, 1].map(|k| (q.at[k] - f64::from(p.at[k])) as f32),
            up,
            to: q.to + turn,
            pitch: fit(q.pitch, size) + pitch - fit(p.pitch, size),
        };
        if let Some(flights) = &mut flying.flights {
            flights.size = size;
            let there = (&here.land, &here.charts[..]);
            flights.go_on(&self.gpu, &self.outcrops.own, (self.passed.unwrap_or(now.dt), now.hour), there, terrain);
        }
        Some((stand, q.height + f64::from(up - q.up)))
    }

    /// The next flight begins, here or elsewhere.
    fn fly_on(&mut self) {
        let Some(mut flying) = self.here.flight.take() else { return };
        let hour = self.hour;
        let next = flying.flights.as_mut().map(|f| f.next(&self.here.land, hour));
        flying.since += flying.plan.track.long();
        (flying.time, flying.enough) = (0., false);
        match next {
            None => {}
            Some(Next::Here(plan)) => {
                flying.plan = plan;
                let noon = flying.plan.noon(hour);
                self.here.as_it_is.noon = noon;
            }
            Some(Next::There(stop)) => {
                let flights::Stop { site, land, atlas, pictures, rocks, plan, .. } = *stop;
                let old = &self.here;
                let shared = (&self.layout, &self.sky, &self.frame, &self.samplers, &self.patterns);
                let p = plan.place(&site, hour);
                self.here = Self::arrive(&self.gpu, shared, (old.origin, old.place), p, land, atlas, pictures);
                self.outcrops.take(&self.gpu, rocks, &mut self.here.land);
                (flying.plan, flying.since) = (plan, 0.);
            }
        }
        self.here.flight = Some(flying);
        self.focus = None;
        self.forget();
    }

    /// Whoever flies goes on to the next flight as soon as it is known which way that goes. Returns whether anybody flies.
    pub fn skip(&mut self) -> bool {
        self.here.flight.as_mut().map(|f| f.enough = true).is_some()
    }

    /// Does what a hand has done since the last picture, `dt` seconds ago: `camera` moves, or whoever flies does so faster or
    /// slower, and two taps lead on to the next flight. `glide`: see `Camera::obey`.
    pub fn obey(&mut self, m: &Moves, camera: &mut Camera, dt: f32, glide: bool) {
        if let Some(flying) = &mut self.here.flight {
            let ahead = if m.walk[1].is_finite() { m.walk[1].clamp(-1., 1.) } else { 0. };
            flying.wanted_haste = 1. + ahead * if ahead < 0. { 0.65 } else { 1. + m.run.min(1) as f32 };
        }
        let on = m.tap[2] >= 2. && self.skip();
        camera.obey(&self.here.land, &Moves { tap: if on { [0.; 3] } else { m.tap }, ..*m }, dt, glide);
    }

    /// Whether the next land to fly over is ready. For tests.
    pub fn ready(&self) -> bool {
        self.here.flight.as_ref().and_then(|f| f.flights.as_ref()).is_some_and(Flights::ready)
    }

    /// Goes on with the land that comes next as beside a picture so many seconds after the last one, but the flight itself does
    /// not go on. Returns whether that land is ready. For tests.
    pub fn hurry(&mut self, dt: f32) -> bool {
        self.fly(&Now { hour: self.hour, dt, ..Default::default() });
        if let Some(flying) = &mut self.here.flight {
            flying.time -= dt;
        }
        self.ready()
    }

    /// How a flight goes on: which way it is, and how many seconds have passed. `skip`: goes to this second first. For tests.
    pub fn flying(&mut self, skip: Option<f32>) -> Option<(&Track, f32)> {
        let flying = self.here.flight.as_ref()?;
        // whoever takes one picture after the other hardly leaps
        if skip.is_some_and(|to| (to - flying.time).abs() > 0.05) {
            self.forget();
        }
        let flying = self.here.flight.as_mut()?;
        flying.time = skip.unwrap_or(flying.time);
        Some((&flying.plan.track, flying.time))
    }

    /// Makes the pipelines that this effort needs and that are not there yet.
    fn prepare(
        gpu: &Gpu,
        [layout, one, beside, own]: [&BindGroupLayout; 4],
        [ground, behind, upscale, rock]: &[ShaderModule; 4],
        effort: Effort,
        land: &mut [Option<[RenderPipeline; 6]>; 2],
        up: &mut Option<Upscale>,
    ) {
        let small = effort.upscale > 1.;
        if small && up.is_none() {
            *up = Some(Upscale::new(gpu, upscale, layout, effort.metalfx));
        }
        land[usize::from(small)].get_or_insert_with(|| {
            let ground = Look {
                label: "ground",
                module: ground,
                vertex: "vs",
                fragment: "fs",
                layouts: &[layout, one, beside],
                buffers: &[VertexBufferLayout {
                    array_stride: 16,
                    step_mode: VertexStepMode::Instance,
                    attributes: &vertex_attr_array![0 => Float32x4],
                }],
                strip: false,
                inside: false,
                target: LIGHT,
                blend: None,
                depth: Some((CompareFunction::Greater, true)),
                samples: if small { 1 } else { effort.samples },
            };
            let depth = Some((CompareFunction::GreaterEqual, false));
            let sky = Look { label: "sky", module: behind, layouts: &[layout], buffers: &[], depth, ..ground };
            let layouts: &[_] = &[layout, own, beside];
            let rock = Look { label: "rock", module: rock, layouts, buffers: &outcrops::LAYOUT, ..ground };
            let change = Look { vertex: "vs_change", fragment: "fs_change", ..rock };
            // the first three as `Needs` has them
            let ground =
                [[0., 0.], [1., 0.], [1., 1.]].map(|[rocks, bare]| (ground, vec![("ROCKS", rocks), ("BARE", bare)]));
            let all = ground.into_iter().chain([sky, rock, change].map(|l| (l, vec![])));
            together(all, |(look, open)| gpu.pipeline_with(&look, &open)).try_into().expect("as many")
        });
    }

    fn screen(
        gpu: &Gpu,
        [one, two, four]: [&BindGroupLayout; 3],
        effort: Effort,
        up: Option<&Upscale>,
        size: [u32; 2],
    ) -> Screen {
        let size = size.map(|n| n.max(1));
        let up = up.filter(|_| effort.upscale > 1.);
        // what the land is drawn at
        let drawn = if up.is_some() { size.map(|n| ((n as f32 / effort.upscale).round() as u32).max(1)) } else { size };
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let make = |by: u32| {
            let [w, h] = size.map(|n| n.div_ceil(by).max(1));
            gpu.texture("picture", [w, h, 1], LIGHT, usage, 1, 1).create_view(&Default::default())
        };
        let samples = if up.is_some() { 1 } else { effort.samples };
        // with several samples to a pixel nothing reads it: it is needed only while the land is drawn, and stays on the
        // graphics chip if that can do so
        let mut passing = TextureUsages::RENDER_ATTACHMENT;
        passing.set(TextureUsages::TRANSIENT_ATTACHMENT, gpu.brief);
        let own = |format| {
            let size = [drawn[0], drawn[1], 1];
            let usage = if samples > 1 { passing } else { usage };
            let t = gpu.texture("land", size, format, usage, 1, samples);
            t.create_view(&Default::default())
        };
        let many = (samples > 1).then(|| own(LIGHT));
        let depth = own(DEPTH);
        let [dots, smoke] = [make(2), make(2)];
        let down: Vec<_> = [4, 8, 16, 32, 64].map(make).into();
        let back: Vec<_> = [4, 8, 16, 32].map(make).into();
        let pair = |a: &TextureView, b: &TextureView| gpu.bind("glare", two, &[seen(a), seen(b)]);
        let down_groups = (1..down.len()).map(|i| pair(&down[i - 1], &smoke)).collect();
        let back_groups = (0..back.len()).map(|i| pair(back.get(i + 1).unwrap_or(&down[i + 1]), &down[i])).collect();
        // the same picture at 1/2, 1/4 and 1/8 of the size, for what is out of focus
        let [w, h] = size.map(|n| n.div_ceil(2).max(8));
        let halves = gpu.texture("halves", [w, h, 1], LIGHT, usage, 3, 1);
        let level = |base_mip_level| {
            let one = TextureViewDescriptor { base_mip_level, mip_level_count: Some(1), ..Default::default() };
            halves.create_view(&one)
        };
        let halves_: [_; 3] = [0, 1, 2].map(level);
        let all = halves.create_view(&Default::default());
        let half = |from| gpu.bind("blur", one, &[seen(from)]);
        let blur_groups = [half(&halves_[0]), half(&halves_[1]), half(&all)];
        let discs = make(2);
        // a bright point that is out of focus has its glare round all of its disc
        let down_blurred = pair(&discs, &smoke);
        let sides: Vec<_> = (0..if up.is_some() { 2 } else { 1 })
            .map(|_| {
                let light = make(1);
                Side {
                    smoke_group: gpu.bind("smoke", one, &[seen(&light)]),
                    soft_group: pair(&light, &dots),
                    blur_group: pair(&light, &smoke),
                    down_group: pair(&light, &smoke),
                    last_group: gpu.bind("last", four, &[seen(&light), seen(&smoke), seen(&back[0]), seen(&discs)]),
                    light,
                }
            })
            .collect();
        let small = up.map(|up| up.small(gpu, drawn, &depth, [&sides[0].light, &sides[1].light]));
        Screen {
            size,
            sides,
            small,
            many,
            depth,
            smoke: [dots, smoke],
            halves: halves_,
            discs,
            down,
            back,
            blur_groups,
            down_groups,
            down_blurred,
            back_groups,
        }
    }

    /// The size that the land is drawn at, in pixels.
    pub fn drawn(&self) -> [u32; 2] {
        self.screen.small.as_ref().map_or(self.screen.size, |s| s.size)
    }

    /// How many triangles of rock were drawn last, in how many steps, how many of them for their shadows, near to far, and for
    /// how many there is room and how many there are.
    pub fn rocks(&self) -> ([usize; 2], [usize; 4], [usize; 2]) {
        self.outcrops.count()
    }

    pub fn size(&self) -> [u32; 2] {
        self.screen.size
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        self.fit(size, self.effort.upscale);
    }

    fn renew(&mut self, size: [u32; 2]) {
        let layouts = [&self.one, &self.two, &self.four];
        self.screen = Self::screen(&self.gpu, layouts, self.effort, self.up.as_ref(), size);
        self.forget();
    }

    /// The next picture has nothing to do with the last one.
    fn forget(&mut self) {
        if let Some(up) = &mut self.up {
            up.forget();
        }
        self.outcrops.leap();
    }

    /// How many times larger each way the picture is than the land is drawn (`Effort::upscale`).
    pub fn set_upscale(&mut self, by: f32) {
        self.fit(self.screen.size, by);
    }

    /// Both at once. Only the pictures that are drawn into are made again.
    pub fn fit(&mut self, size: [u32; 2], upscale: f32) {
        let upscale = if upscale.is_finite() { upscale.clamp(1., 3.) } else { 1. };
        let other = upscale != self.effort.upscale;
        if other {
            self.effort.upscale = upscale;
            let layouts = [&self.layout, &self.one, &self.outcrops.layout, &self.outcrops.own];
            Self::prepare(&self.gpu, layouts, &self.modules, self.effort, &mut self.land, &mut self.up);
        }
        if other || size != self.screen.size {
            self.renew(size);
        }
    }

    /// How large a square of ground may be (`Effort::fine`).
    pub fn set_fine(&mut self, fine: f32) {
        if fine != self.effort.fine {
            self.effort.fine = fine;
            self.here.ground.move_on();
        }
    }

    pub fn land(&self) -> &Land {
        &self.here.land
    }

    /// The place that is shown.
    pub fn place(&self) -> usize {
        self.here.place
    }

    /// The same as it is on this land.
    pub fn as_it_is(&self) -> &Place {
        &self.here.as_it_is
    }

    /// The place that is wanted. It is shown as soon as its land is made.
    pub fn wanted(&self) -> usize {
        self.wanted
    }

    /// How many squares of ground were drawn last, by what they need, and in how many steps.
    pub fn squares(&self) -> ([usize; 3], usize) {
        let of = |n: Needs| self.chosen.iter().filter(|c| c.needs == n).count();
        ([Needs::Sand, Needs::Rock, Needs::Bare].map(of), runs(&self.chosen).count())
    }

    /// Where the middle of everything lies on the land: the viewpoint of the place.
    pub fn at(&self) -> [f32; 2] {
        self.here.as_it_is.at
    }

    /// Goes to a place. If its land is still to be made, that takes a while, and until then there is the place of the first
    /// land, unless the new one is shown as it grows. Returns whether we are somewhere else now.
    pub fn visit(&mut self, place: usize) -> bool {
        self.wanted = place.min(PLACES.len() - 1);
        self.fade = 0.;
        if self.come() {
            return true;
        }
        // its land may take minutes. Until then there is the place as it was in the beginning
        let elsewhere = self.waits() && !self.above() && self.here.place != self.wanted;
        if elsewhere {
            let p = PLACES[self.wanted];
            let known = self.stands_on(Origin::default(), p.land);
            let land = if known { self.here.land.bare() } else { load(p.land) };
            self.enter(Origin::default(), self.wanted, p, land);
        }
        elsewhere
    }

    /// Makes a new land from a number, with so much sand. That takes some seconds of all that the graphics card
    /// can do. `open`: the land is shown from above meanwhile. Otherwise we stay where we are, and it takes longer. Returns whether we are
    /// there now, as nothing had to be made.
    pub fn make(&mut self, origin: Origin, open: bool) -> bool {
        if origin != self.terrain.origin {
            self.terrain = Terrain::new(origin);
            if let Some(map) = &mut self.map {
                map.forget();
            }
        }
        self.open = open;
        self.fade = 0.;
        self.come()
    }

    /// The land that is wanted.
    pub fn origin(&self) -> Origin {
        self.terrain.origin
    }

    /// How much of the land that is waited for is made, 0 to 1.
    pub fn making(&self) -> Option<f32> {
        self.waits().then(|| self.terrain.share(PLACES[self.wanted].land))
    }

    fn waits(&self) -> bool {
        (self.here.origin, self.here.place) != (self.terrain.origin, self.wanted)
    }

    /// What lies in the middle and how wide the picture is, in meters, while a new land is shown from above. For tests.
    pub fn from_above(&self) -> Option<([f32; 2], f32)> {
        self.map.as_ref().filter(|_| self.above()).and_then(Map::seen)
    }

    /// Whether a new land is shown from above, because it is still being made.
    pub(crate) fn above(&self) -> bool {
        self.waits() && self.open && !self.terrain.origin.is_first() && self.map.is_some()
    }

    /// So many seconds have passed since the last picture by a clock. Whoever lets time pass more slowly in the scene has to say
    /// so before each `work`: what is made beside the pictures has to know how quick the graphics card is.
    pub fn passed(&mut self, seconds: f32) {
        self.passed = Some(seconds);
    }

    /// Has to be called before each frame. Goes on with the land that is waited for, if there is one, and goes there once it is
    /// made. Returns whether it came just now: then everything is somewhere else.
    pub fn work(&mut self, dt: f32) -> bool {
        if self.waits() {
            let which = PLACES[self.wanted].land;
            let moves = self.above() && self.map.as_ref().is_some_and(Map::moves);
            let rush = match self.open {
                false => Rush::Beside,
                true if moves => Rush::Moving,
                true => Rush::Still,
            };
            self.terrain.go_on(&self.gpu, which, self.passed.unwrap_or(dt), rush);
            if self.open && self.map.is_none() {
                self.map = Some(Map::new(&self.gpu, self.format));
            }
            if self.terrain.has(which) {
                // who comes down from above gets there first
                if dt > 0. && self.above() && self.map.as_ref().is_some_and(|m| !m.arrived()) {
                    return false;
                }
                // what is shown now goes dark first
                self.fade += dt;
                if self.fade < FADE && dt > 0. {
                    return false;
                }
                self.fade = FADE;
                return self.come();
            }
        }
        // what is shown goes on meanwhile
        if self.here.flight.as_ref().is_some_and(|f| f.over()) && !self.above() {
            self.fade += dt;
            if self.fade >= FADE {
                self.fly_on();
                self.fade = FADE;
            }
        } else {
            self.fade = (self.fade - dt).max(0.);
        }
        false
    }

    /// Goes to the place that is wanted, if it is there. Returns whether it came just now.
    fn come(&mut self) -> bool {
        let (place, origin) = (self.wanted, self.terrain.origin);
        if !self.waits() {
            return false;
        }
        let p = self.terrain.place(place);
        let known = self.stands_on(origin, p.land);
        let land = if known { Some(self.here.land.bare()) } else { self.terrain.land(p.land) };
        let Some(land) = land else { return false };
        self.enter(origin, place, p, land);
        if let Some(map) = &mut self.map {
            map.forget();
        }
        true
    }

    /// Somebody comes to see the place at this hour, and it is shown from where it looks best then (`day.rs`). Returns whether
    /// that is somewhere else than before.
    pub fn look(&mut self, hour: f32) -> bool {
        let first = self.here.as_it_is.as_known();
        if first.others.is_empty() {
            return false;
        }
        let (to, _) = day::seen(&first, &self.here.land, hour, self.screen.size.map(|n| n as f32));
        let is = &mut self.here.as_it_is;
        if to.at != is.at {
            let (origin, place, land) = (self.here.origin, self.here.place, self.here.land.bare());
            self.enter(origin, place, to, land);
        } else if to.to != is.to {
            *is = to;
            self.here.eyes = Self::eyes(&self.here.land, &to).into();
            self.focus = None;
            self.forget();
        } else {
            return false;
        }
        true
    }

    /// Whether it is this land that is here. Flights go over other parts of it.
    fn stands_on(&self, origin: Origin, which: Which) -> bool {
        (self.here.origin, self.here.as_it_is.land) == (origin, which) && self.here.flight.is_none()
    }

    /// Goes to a place that is a little different from the one in the list. To find better ones.
    pub fn try_out(&mut self, place: usize, as_it_is: Place) {
        self.wanted = place;
        if let Some(land) = self.terrain.land(as_it_is.land) {
            self.enter(self.terrain.origin, place, as_it_is, land);
        }
    }

    fn enter(&mut self, origin: Origin, place: usize, as_it_is: Place, land: Land) {
        let (p, flight) = Self::take_off(&self.gpu, origin, as_it_is, &land);
        let shared = (&self.layout, &self.sky, &self.frame, &self.samplers, &self.patterns);
        self.here = Self::go(&self.gpu, shared, (origin, place), p, land);
        self.here.flight = flight;
        self.settle(&p);
        self.look_ahead();
    }

    /// Whoever begins to fly here finds the first rocks on the way broken.
    fn look_ahead(&mut self) {
        let Some(flying) = &self.here.flight else { return };
        let (at, size) = (self.here.as_it_is.at, self.screen.size.map(|n| n as f32));
        let way = (0..flights::READY).map(|t| flying.plan.gaze(t as f32, at, size));
        self.outcrops.ahead(&self.gpu, &mut self.here.land, way);
    }

    /// The rocks come as well.
    fn settle(&mut self, p: &Place) {
        self.outcrops.enter(&self.gpu, p.at, &mut self.here.land);
        self.here.eyes = Self::eyes(&self.here.land, p).into();
        self.focus = None;
        self.forget();
    }

    /// Makes everything that belongs to a place.
    fn go(gpu: &Gpu, shared: Shared, whose: (Origin, usize), p: Place, land: Land) -> Here {
        let atlas = now(Atlas::new(land.bare(), vec![], p.at, None));
        let pictures = Pictures::new(gpu);
        Filling::default().go_on(gpu, &pictures, &land, &atlas, usize::MAX);
        Self::arrive(gpu, shared, whose, p, land, atlas, pictures)
    }

    /// The same if all of it is known already.
    fn arrive(
        gpu: &Gpu,
        shared: Shared,
        (origin, place): (Origin, usize),
        p: Place,
        land: Land,
        atlas: Atlas,
        pictures: Pictures,
    ) -> Here {
        let (_, _, _, samplers, patterns) = shared;
        let slides = p.slides.map(|(edge, down, _)| Slides::new(gpu, &land, edge, down, &patterns[1], samplers));
        let group = Self::group(gpu, shared, &pictures, slides.as_ref());
        Here {
            origin,
            place,
            as_it_is: p,
            ground: Ground::new(atlas.charts.iter().map(|c| c.blocks.clone()).collect(), p.at),
            eyes: Self::eyes(&land, &p).into(),
            crest_pieces: gpu.filled("crests", BufferUsages::VERTEX, &atlas.crests.all),
            crests: atlas.crests,
            charts: atlas.charts,
            pictures,
            group,
            turned: std::array::from_fn(|k| atlas.shade.get(k).is_some_and(|s| s.1)),
            shadows: Shadows::of(atlas.lamp),
            marks: Marks::default(),
            slides,
            flight: None,
            hollows: hollows(&land),
            land,
        }
    }

    /// Flies over this land near a site once. `light`: from ahead, across or from behind, or as it is best. For tests.
    pub fn try_flight(&mut self, land: Land, site: Site, sort: Sort, chance: u32, light: usize, hour: f32) -> bool {
        let mut land = land;
        self.outcrops.enter(&self.gpu, site.flat, &mut land);
        let relief = Rc::new(now(Relief::new(&land, site.at, &mut Work::default())));
        let mut fresh = [0.; LIGHTS.len()];
        fresh.iter_mut().skip(light).take(1).for_each(|f| *f = 9.);
        let then = (hour, self.screen.size.map(|n| n as f32));
        let plan = now(Plan::new(land.bare(), relief, site, sort, fresh, then, chance, (160, f32::MAX)));
        let Some(plan) = plan else { return false };
        self.try_land(flights::PLACE, plan.place(&site, hour), land);
        self.here.flight = Some(Flying::new(plan, None));
        self.look_ahead();
        true
    }

    /// Goes to a place on this land. For tests.
    pub fn try_land(&mut self, place: usize, p: Place, land: Land) {
        let shared = (&self.layout, &self.sky, &self.frame, &self.samplers, &self.patterns);
        self.here = Self::go(&self.gpu, shared, (Origin::default(), place), p, land);
        self.settle(&p);
    }

    /// What the shaders read.
    fn group(
        gpu: &Gpu,
        (layout, sky, frame, samplers, [ripples, noise, grains, moon]): Shared,
        pictures: &Pictures,
        slides: Option<&Slides>,
    ) -> BindGroup {
        gpu.bind(
            "all",
            layout,
            &[
                frame.as_entire_binding(),
                sky.light.as_entire_binding(),
                BindingResource::Sampler(&samplers[0]),
                BindingResource::Sampler(&samplers[1]),
                seen(&sky.picture),
                seen(&sky.into),
                seen(&layers(&pictures.slopes)),
                seen(&layers(&pictures.skin)),
                seen(&layers(&pictures.shade)),
                seen(&layers(&pictures.still)),
                seen(ripples),
                seen(noise),
                seen(&layers(&pictures.heights)),
                seen(grains),
                seen(moon),
                // or anything, where nothing slides
                seen(slides.map_or(noise, Slides::look)),
                BindingResource::Sampler(&samplers[2]),
            ],
        )
    }

    /// The eye of somebody who has gone aside from the viewpoint: as high as there, but not in the ground.
    fn eye(land: &Land, p: &Place, aside: [f32; 2]) -> [f64; 3] {
        let [x, y] = aside.map(f64::from);
        let ground = land.exact_floor([f64::from(p.at[0]) + x, f64::from(p.at[1]) + y]);
        [x, y, (p.foot(land) + f64::from(p.up)).max(ground + f64::from(p.up) * 0.7)]
    }

    /// One may stand anywhere on the way from the first page to the last.
    fn eyes(land: &Land, p: &Place) -> [V3; 5] {
        let (s, c) = p.to.to_radians().sin_cos();
        [-1., -0.5, 0., 0.5, 1.]
            .map(|k: f32| Self::eye(land, p, [s * p.page[0] * k, -c * p.page[0] * k]).map(|v| v as f32))
    }

    /// The picture of soft noise that the gusts are made of.
    pub fn noise(&self) -> &TextureView {
        &self.patterns[1]
    }

    /// The sand that has slid here (`slides.rs`). For tests.
    pub fn slid(&self) -> Option<&Texture> {
        self.here.slides.as_ref().map(Slides::sand)
    }

    /// The sand that runs over the ground (`streamers.rs`). For tests.
    pub fn running(&self) -> &Texture {
        self.streamers.sand()
    }

    /// Lets the wind blow for so many seconds without a picture. For tests.
    pub fn blow(&mut self, seconds: f32, wind: f32) {
        let steps = (seconds * 30.) as usize;
        for k in 0..steps {
            let blown = (0.4 + 0.9 * wind) / 30.;
            self.clock = (self.clock + blown) % ROUND;
            // what was in the air longer ago has come down
            if steps - k <= 15 * 30 {
                self.plume.step(&self.gpu, blown);
                self.streamers.step(&self.gpu, blown, self.clock);
            }
            if let (Some(slides), Some((.., every))) = (&mut self.here.slides, self.here.as_it_is.slides) {
                slides.step(&self.gpu, 1. / 30., wind, every, |_| true);
            }
        }
    }

    pub fn frame(&mut self, target: &TextureView, now: &Now) {
        if self.above() {
            let map = self.map.as_mut().expect("the map");
            let light = now.light * light_after(self.fade);
            let sight = self.terrain.growing(PLACES[self.wanted].land);
            map.draw(&self.gpu, target, self.screen.size, now.dt, light, sight);
            return;
        }
        if let Some(flying) = self.here.flight.as_ref().filter(|f| f.time == 0.) {
            // nobody knew the hour before
            self.here.as_it_is.noon = flying.plan.noon(now.hour);
        }
        self.hour = now.hour;
        let mut p = self.here.as_it_is;
        let blown = now.dt * (0.4 + 0.9 * now.wind);
        self.clock = (self.clock + blown) % ROUND;
        self.crept = (self.crept + now.dt * 0.0006 * now.wind) % (p.ripples[0] * 512. / 10.9);

        // light
        let lamps: Lamps = sky::lamps(now.hour, p.noon.to_radians());
        let up = lamps.sun[2].asin();
        // what is in the way of the sun, and what colors the sky
        let clear = sky::thickness(up, now.dust, p.dust);
        let dust = clear.max(mix(0.22, 0.50, now.photo) * p.dust * (now.dust * 4.).min(1.));
        self.sky.update(&self.gpu, lamps, dust, dust - clear);
        let lamp = sky::lamp(&lamps);
        let (gpu, here) = (&self.gpu, &mut self.here);
        here.shadows.step(&here.land, lamp, |k, s| {
            gpu.fill(&here.pictures.shade, k as u32, &[bytemuck::cast_slice(&pairs(&s.over, &s.far))]);
            here.turned[k] = s.turned;
        });

        // where we look
        let stand = self.fly(now).or(now.stand);
        p.view = through(self.here.as_it_is.view, now.closer);
        let size = self.screen.size.map(|n| n as f32);
        let (lens, up_) = match stand {
            Some((s, height)) => {
                let (to, pitch) = (s.to - now.lean[0], s.pitch + now.lean[1]);
                (Lens::new([s.at[0].into(), s.at[1].into(), height], to, pitch, p.view, size), s.up)
            }
            None => {
                let to = p.to.to_radians();
                let gone = [to.sin() * now.aside * p.page[0], -to.cos() * now.aside * p.page[0]];
                p.up = p.high(size);
                let eye = Self::eye(&self.here.land, &p, gone);
                let to = p.to - now.aside * p.page[1] - now.lean[0];
                (Lens::new(eye, to, fit(p.pitch, size) + now.lean[1], p.view, size), p.up)
            }
        };
        let Lens { eye, exact, right, above, ahead, half: [tx, ty] } = lens;
        // a small picture of the land, a little shifted each time
        let went = (0..3).map(|i| (lamp[i] - self.lamp[i]).abs()).fold(0., f32::max);
        self.lamp = lamp;
        let shift = match (&mut self.up, &self.screen.small) {
            (Some(up), Some(small)) => {
                // after a jump of the clock no light is as it was
                if now.dt == 0. || went > 0.05 {
                    up.forget();
                }
                up.begin(&self.gpu, &lens, up_, small.size, self.screen.size, went < 2e-4)
            }
            _ => [0.; 2],
        };
        let near = (up_ * 0.1).clamp(0.001, 0.5);
        // what moves close by would be gone in a moment
        self.hopped = (self.hopped + now.dt * (up_ * 0.44).clamp(0.004, 0.75) * (0.6 + 0.8 * now.wind)) % FILM;
        // against the eye: far from the middle of everything the numbers would be too coarse
        let mut clip = [[0.; 4]; 4];
        for i in 0..3 {
            clip[i] = [right[i] / tx, above[i] / ty, 0., ahead[i]];
        }
        clip[3] = [0., 0., near, 0.];

        let strike = |t: [f32; 2]| {
            let (q, far) = lens.strike(&self.here.land, p.at, lens.ray(t), up_, up_ * 40. + 20.)?;
            Some(([q[0], q[1]], far))
        };
        // lying on the sand one sees only a little of it sharply
        let blur = 0.009 * (1. - ((up_ - 0.08) / 0.32).clamp(0., 1.));
        let sharp = strike([0.5, 0.6]).map_or(up_ * 20., |s| s.1).max(1e-3);
        let is = self.focus.unwrap_or(sharp);
        let focus = is * (sharp / is).powf(1. - (-now.dt * 6.).exp());
        self.focus = Some(focus);
        let point = now.touch.and_then(strike);
        let drawn_at = self.drawn();
        let here = &mut self.here;
        if let Some((q, far)) = point {
            here.marks.touch(q, (far * 0.035).max(up_ * 0.03));
        }
        here.marks.step(now.dt, now.wind);
        let drawn = here.marks.draw();
        if let (Some(slides), Some((.., every))) = (&mut here.slides, p.slides) {
            slides.step(&self.gpu, now.dt, now.wind, every, |q| {
                let to = [q[0] - p.at[0] - eye[0], q[1] - p.at[1] - eye[1]];
                let on = |way: V3| to[0] * way[0] + to[1] * way[1];
                on(ahead) > 0. && (on(right) / on(ahead)).abs() < tx * 1.1
            });
        }

        // which squares of the ground to draw
        let (fine, pixel) = (self.effort.fine * ground::SIDE as f32 / 32., 2. * tx / drawn_at[0] as f32);
        let ripples = 0.2 * p.ripples[0] * ground::SIDE as f32 / fine;
        let view = |eye: V3| View { eye, up: up_, planes: lens.planes(), fine, even: EVEN * pixel, ripples };
        if stand.is_none() {
            let (to, wide) = (p.to.to_radians(), (p.view * 0.5 + p.page[1] + self.effort.turn + 6.).to_radians());
            let seen = |turn: f32, radius: f32| {
                let off = (turn - to).rem_euclid(std::f32::consts::TAU);
                off.min(std::f32::consts::TAU - off) < wide + radius
            };
            here.ground.look_behind(&here.land, &view(here.eyes[2]), &here.eyes, seen, 12);
        } else if self.eye == eye {
            here.ground.look_behind(&here.land, &view(eye), &[eye], |_, _| true, 6);
        } else {
            here.ground.move_on();
        }
        self.eye = eye;
        let sight = Sight { gaze: Gaze { eye, planes: lens.planes() }, high: up_, pixel, lamp, dt: now.dt };
        let flying = here.flight.as_ref();
        let at = |time: f32| flying?.gaze(now.closer, time, p.at, size);
        let way = flying.map(|f| Way { now: f.since + f.time, at: &at });
        self.outcrops.choose(&self.gpu, &mut here.land, &sight, way);
        let rocky = |middle: V3, half: V3| self.outcrops.reach(middle, half);
        here.ground.choose(&here.land, &view(eye), self.outcrops.clear(), rocky, &mut self.chosen);
        self.chosen.truncate(SQUARES);
        let squares: Vec<_> = self.chosen.iter().map(|c| c.square).collect();
        self.gpu.queue.write_buffer(&self.squares, 0, bytemuck::cast_slice(&squares));

        let here = &self.here;
        let land = &here.land;
        let mut levels = [[0.; 4]; LEVELS];
        for (to, l) in levels.iter_mut().zip(land.levels.iter()) {
            *to = [l.corner[0] - p.at[0], l.corner[1] - p.at[1], 1. / l.side(), l.cell];
        }
        let mut windows = [[0.; 4]; LEVELS];
        for (to, w) in windows.iter_mut().zip(&land.windows) {
            *to = [w.from[0] - p.at[0], w.from[1] - p.at[1], w.to[0] - p.at[0], w.to[1] - p.at[1]];
        }
        let soft = land.windows.last().zip(land.levels.last()).map_or(0.05, |(w, l)| w.soft / l.side());
        let mut sand = air::sums(&air::to_color(), &air::sand());
        // as `coat` in `common.wgsl`
        for (c, takes) in sand.iter_mut().zip([0.25, 1.25, 1.35]) {
            *c *= (-0.58 * takes * here.land.red).exp();
        }
        let white = air::white_balance(mix(5900., 7900., now.photo));
        let dusk = (1. - ((lamps.sun[2] + 0.03) / 0.09).abs()).max(0.);
        let day = ((lamps.sun[2] + 0.13) / 0.16).clamp(0., 1.);
        let high = ((lamps.sun[2] - 0.35) / 0.5).clamp(0., 1.);
        let north = sky::face(lamps.moon, p.noon.to_radians());
        let frame = Frame {
            clip,
            right: four(right.map(|v| v * tx), tx),
            up: four(above.map(|v| v * ty), ty),
            ahead: four(ahead, up_),
            eye: four(eye, 2. * tx / size[0]),
            sun: four(lamps.sun, if lamps.sun[2] > -0.02 { 1. } else { 0. }),
            moon: four(lamps.moon, 1. - day),
            lamp: four(lamp, lamp[2].max(0.004) / lamp[0].hypot(lamp[1]).max(1e-4)),
            wind: [land.wind[0], land.wind[1], now.wind, self.clock],
            levels,
            windows,
            dims: four(self.sky.dims(dust), sky::DUST),
            ripples: [p.ripples[0], p.ripples[1], self.crept, self.effort.fine / 32.],
            look: [
                mix(0.05, 0.14, day) * (1. + 0.6 * high),
                mix(1., mix(0.80, 1.15, dusk), now.photo),
                now.photo,
                (1. - day) * (1. - day),
            ],
            white: four(white, 0.),
            size: [size[0], size[1], now.wind * now.wind * 0.0012, if blur > 0. { focus } else { 0. }],
            sand: four(sand, blur * size[1] * now.closer.exp2()),
            touch: [drawn.count as f32, drawn.reach, p.smoke, dusk],
            middle: [
                drawn.middle[0],
                drawn.middle[1],
                (0..LEVELS).map(|k| f32::from(here.turned[k]) * (1 << k) as f32).sum::<f32>()
                    + if self.screen.small.is_some() { 256. } else { 0. },
                self.hopped,
            ],
            slide: here.slides.as_ref().map_or([[0.; 4]; 2], |s| s.place(p.at)),
            face: [north[0], north[1], shift[0], shift[1]],
            shown: [now.light * light_after(self.fade), soft, 1. / drawn_at[0] as f32, 1. / drawn_at[1] as f32],
            exact: [
                (exact[2] - f64::from(eye[2])) as f32,
                here.hollows[0],
                here.hollows[1],
                (0.6 * now.contrast).exp2() - 1.,
            ],
            relief: [2. * now.relief, 0., 0., 0.],
            marks: drawn.marks,
        };
        self.gpu.queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));

        if now.wind > 0.05 {
            self.streamers.step(&self.gpu, blown, self.clock);
        }
        // the air behind the edges that one sees
        let mut smoking = vec![];
        if now.wind * p.smoke > 0.05 {
            smoking = here.crests.choose(eye, &lens.planes());
        }
        if !smoking.is_empty() {
            self.plume.step(&self.gpu, blown);
        }

        let (gpu, screen, here) = (&self.gpu, &self.screen, &self.here);
        let mut encoder = gpu.encoder("frame");
        if let Some(slides) = &here.slides {
            slides.draw(gpu, &mut encoder, lamp);
        }
        self.haze.draw(gpu, &mut encoder);
        self.outcrops.shade(gpu, &mut encoder);
        let up = self.up.as_ref().zip(screen.small.as_ref());
        let side = &screen.sides[up.map_or(0, |(up, _)| up.side())];
        if let Some([open, some, bare, behind, rock, change]) = &self.land[usize::from(up.is_some())] {
            let to = up.map_or(&side.light, |(_, small)| &small.light);
            let mut pass = gpu.draw(&mut encoder, "land", to, screen.many.as_ref(), Some(&screen.depth));
            pass.set_bind_group(0, &here.group, &[]);
            pass.set_bind_group(2, self.outcrops.group(), &[]);
            let ground = |pass: &mut RenderPass, behind: bool| {
                pass.set_bind_group(1, self.streamers.group(), &[]);
                pass.set_vertex_buffer(0, self.squares.slice(..));
                pass.set_index_buffer(self.corners.slice(..), IndexFormat::Uint16);
                for (like, squares) in runs(&self.chosen).filter(|(c, _)| c.behind == behind) {
                    pass.set_pipeline([open, some, bare][like.needs as usize]);
                    pass.draw_indexed(0..self.corner_count, 0, squares);
                }
            };
            // a dune may hide rocks, and what rocks hide is much of the ground
            gpu.count(&mut pass, 0, |pass| ground(pass, false));
            pass.set_pipeline(rock);
            gpu.count(&mut pass, 1, |pass| self.outcrops.draw(pass, change));
            gpu.count(&mut pass, 2, |pass| ground(pass, true));
            pass.set_pipeline(behind);
            gpu.count(&mut pass, 3, |pass| pass.draw(0..3, 0..1));
        }
        if let Some((up, small)) = up {
            up.draw(gpu, &mut encoder, &here.group, small, &side.light);
        }
        if !smoking.is_empty() {
            let mut pass = gpu.draw(&mut encoder, "smoke", &screen.smoke[0], None, None);
            pass.set_bind_group(0, &here.group, &[]);
            pass.set_bind_group(1, &side.smoke_group, &[]);
            pass.set_bind_group(2, self.plume.group(), &[]);
            pass.set_bind_group(3, self.streamers.group(), &[]);
            pass.set_pipeline(&self.smoke[0]);
            pass.set_vertex_buffer(0, here.crest_pieces.slice(..));
            for some in &smoking {
                pass.draw(0..14, some.clone());
            }
        }
        {
            let mut pass = gpu.draw(&mut encoder, "smoke", &screen.smoke[1], None, None);
            if !smoking.is_empty() {
                pass.set_bind_group(0, &here.group, &[]);
                pass.set_bind_group(1, &side.soft_group, &[]);
                pass.set_pipeline(&self.smoke[1]);
                pass.draw(0..3, 0..1);
            }
        }
        if blur > 0. {
            let groups = [&side.blur_group].into_iter().chain(&screen.blur_groups);
            for ((to, from), way) in screen.halves.iter().chain([&screen.discs]).zip(groups).zip([0, 1, 1, 2]) {
                let mut pass = gpu.draw(&mut encoder, "blur", to, None, None);
                pass.set_bind_group(0, &here.group, &[]);
                pass.set_bind_group(1, from, &[]);
                pass.set_pipeline(&self.blur[way]);
                pass.draw(0..3, 0..1);
            }
        }
        let first = if blur > 0. { &screen.down_blurred } else { &side.down_group };
        let steps = (screen.down.iter().zip([first].into_iter().chain(&screen.down_groups)).map(|s| (s, 0)))
            .chain(screen.back.iter().zip(&screen.back_groups).rev().map(|s| (s, 1)));
        for ((to, group), way) in steps {
            let mut pass = gpu.draw(&mut encoder, "glare", to, None, None);
            pass.set_bind_group(0, &here.group, &[]);
            pass.set_bind_group(1, group, &[]);
            pass.set_pipeline(&self.glare[way]);
            pass.draw(0..3, 0..1);
        }
        // none of them gets up to somebody on a rock
        let sand = here.land.exact([0, 1].map(|k| f64::from(p.at[k]) + exact[k]));
        let hop = exact[2] - sand < 5. && now.wind > 0.05;
        if hop {
            self.hops.step(gpu, &mut encoder, &here.group, self.outcrops.group());
        }
        {
            let mut pass = gpu.draw(&mut encoder, "last", target, None, None);
            pass.set_bind_group(0, &here.group, &[]);
            pass.set_bind_group(1, &side.last_group, &[]);
            pass.set_pipeline(&self.last);
            pass.draw(0..3, 0..1);
            if hop {
                self.hops.draw(&mut pass);
            }
        }
        gpu.submit(encoder);
    }
}

#[cfg(test)]
mod tests {
    use crate::numbers::{layout, ours};

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn frame_is_the_same_for_the_shaders() {
        let ours = ours! { super::Frame:
            clip, right, up, ahead, eye, sun, moon, lamp, wind, levels, windows, dims, ripples, look, white, size, sand, touch, middle,
            slide, slid = slide + 1, face, shown, exact, relief, marks,
        };
        assert_eq!(layout(super::COMMON, "Frame"), ours);
    }
}
