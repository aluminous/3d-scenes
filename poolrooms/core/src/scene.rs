//! Draws the maze: what is near, its water, and everything on the way to the finished picture.

use crate::bake::{Baker, Care, Sun};
use crate::gpu::*;
use crate::lists::slot;
use crate::math::*;
use crate::mesh::Corner;
use crate::near::{Chunk, Maze, Near};
use crate::post::{Develop, Film, Post};
use crate::ride::{self, Tube};
use crate::rings::{Rings, RINGS};
use crate::shade::Shade;
use crate::shapes::{Point, Shapes};
use crate::things::{self, Drawn, Things};
use crate::waves::Waves;
use wgpu::*;

/// Who looks, and which way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub at: V3,
    /// To the right from `-z`, and up.
    pub turn: f64,
    pub up: f64,
    /// Height of view, in radians.
    pub fov: f64,
}
impl Eye {
    pub fn looking(at: V3, to: V3, fov: f64) -> Self {
        let [turn, up] = turns(sub(to, at));
        Self { at, turn, up, fov }
    }
}

/// `View` in `scene.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct View {
    clip: Mat4,
    eye: [f32; 4],
    ahead: [f32; 4],
    sun: [f32; 4],
    sun_under: [f32; 4],
    sunlight: [f32; 4],
    shade: Mat4,
    size: [f32; 4],
    ways: [f32; 4],
    known: [f32; 4],
}

/// How much effort goes into the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    pub care: Care,
    /// Pixels along the side of the shadow maps, and how many of them are looked at for the edge of a shadow.
    pub shade: u32,
    pub taps: u32,
    /// Whether glazed walls can mirror the room, see [`Scene::mirrors`].
    pub mirrors: bool,
    /// Pixels along the side of the nets of light.
    pub nets: u32,
    /// How many rays there may be in a second for the light of what comes near.
    pub pace: f64,
}
/// For small phones, for phones and laptops, and for large graphics cards.
pub const QUALITIES: [Quality; 3] = [
    Quality {
        care: Care { side: 96, spacing: 2., rays: 96, spread: 32 },
        shade: 1024,
        taps: 4,
        mirrors: false,
        nets: 256,
        pace: 8e6,
    },
    Quality {
        care: Care { side: 128, spacing: 1.5, rays: 128, spread: 48 },
        shade: 1536,
        taps: 5,
        mirrors: false,
        nets: 512,
        pace: 18e6,
    },
    Quality {
        care: Care { side: 192, spacing: 1., rays: 256, spread: 64 },
        shade: 2048,
        taps: 9,
        mirrors: true,
        nets: 512,
        pace: 50e6,
    },
];

/// How near something can be and still be seen, in tiles. Also in `scene.wgsl`.
pub const NEAREST: f64 = 0.4;

/// The pictures that are drawn into, as large as the finished one asks for.
struct Canvases {
    size: [u32; 2],
    many: TextureView,
    many_depth: TextureView,
    whole: Texture,
    whole_view: TextureView,
    mirror: [TextureView; 2],
    under: [TextureView; 2],
    water: BindGroup,
    film: Film,
}

pub struct Scene {
    pub gpu: Gpu,
    pub quality: Quality,
    baker: Baker,
    pub near: Near,
    /// Another place that is made ready out of sight, and who is to look at it.
    next: Option<(Near, Eye)>,
    waves: Waves,
    pub eye: Eye,
    pub time: f64,
    /// How high the waves are, how damp the air, and how strong the nets of light: 1 as usual.
    pub wind: f64,
    pub damp: f64,
    pub nets: f64,
    pub exposure: f64,
    pub rings: Rings,
    /// What floats on the water, or stands beside it.
    pub things: Things,
    shapes: Shapes,
    thing_shapes: (Buffer, Buffer),
    thing_list: Buffer,
    /// In the picture, and in those for the water.
    thing_look: [RenderPipeline; 2],
    /// Whether glazed walls mirror the room. That takes a ray through it for every pixel of them.
    pub mirrors: bool,
    /// The slide around somebody who is in one, whether nothing but that can be seen, and otherwise from where on the maze is.
    pub tube: Option<Tube>,
    pub hidden: bool,
    pub nearest: f64,
    /// How far the head of whoever looks is tipped over to the left.
    pub roll: f64,
    /// How wet their eyes are: 1 just after a splash, 0 a little later.
    pub wet: f64,
    /// How much of the picture from before [`Scene::turn_over`] is still to be seen, and how bright all is, 0 for black.
    pub before: f64,
    pub shown: f64,
    canvases: Canvases,
    views: Buffer,
    places: Buffer,
    ring_list: Buffer,
    shade: Shade,
    post: Post,
    /// How far the light meter gets with this frame.
    pub ease: f64,
    frame: BindGroup,
    /// Tiles as they are, in the pictures for the water, and with the room in them.
    surface_look: [RenderPipeline; 2],
    mirror_look: Option<RenderPipeline>,
    water_look: RenderPipeline,
    tube_look: RenderPipeline,
    tube_data: (Buffer, BindGroup),
    water_layout: BindGroupLayout,
    near_layout: BindGroupLayout,
}

const SAMPLES: u32 = 4;
const VIEW: u64 = size_of::<View>() as u64;

const CORNER: VertexBufferLayout<'static> = VertexBufferLayout {
    array_stride: size_of::<Corner>() as u64,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0 => Sint16x4, 1 => Snorm8x4, 2 => Snorm8x4, 3 => Sint16x2, 4 => Uint16x2, 5 => Uint8x4],
};

impl Scene {
    pub fn new(gpu: Gpu, format: TextureFormat, quality: Quality, size: [u32; 2], eye: Eye) -> Self {
        let baker = Baker::new(&gpu, quality.care);
        let both = ShaderStages::VERTEX_FRAGMENT;
        let near_layout = gpu.layout("near", both, &Near::kinds());
        let near = Near::new(&gpu, &baker, &near_layout, [eye.at[0], eye.at[2]]);
        let waves = Waves::new(&gpu, quality.nets, 160);
        let module = gpu.module("scene", &shader(quality).each_ref().map(|s| s.as_str()));

        let frame_layout = gpu.layout(
            "frame",
            both,
            &[
                Kind::Slot(VIEW),
                Kind::Uniform,
                Kind::Uniform,
                Kind::Texture,
                Kind::Texture,
                Kind::Texture,
                Kind::Texture,
                Kind::DepthLayers,
                Kind::Depth,
                Kind::Sampler,
                Kind::Sampler,
                Kind::Compare,
                Kind::Uniform,
                Kind::Depth,
                Kind::Uniform,
            ],
        );
        let water_layout =
            gpu.layout("water", ShaderStages::FRAGMENT, &[Kind::Texture, Kind::Depth, Kind::Texture, Kind::Depth]);

        let views = gpu.buffer("views", BufferUsages::UNIFORM, 3 * SLOT);
        let places = gpu.buffer("places", BufferUsages::UNIFORM, 64 * 16);
        let ring_list = gpu.buffer("rings", BufferUsages::UNIFORM, (RINGS as u64 + 1) * 16);
        let thing_list = gpu.buffer("things", BufferUsages::UNIFORM, size_of::<things::List>() as u64);
        let shade = Shade::new(&gpu, &baker.tables, &places, quality.shade);
        let post = Post::new(&gpu, format);
        let (smooth, again) = (gpu.sampler("smooth", false, 1), gpu.sampler("again", true, 1));
        let compare = gpu.device.create_sampler(&SamplerDescriptor {
            label: Some("compare"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            compare: Some(CompareFunction::GreaterEqual),
            ..Default::default()
        });
        let frame = gpu.bind(
            "frame",
            &frame_layout,
            &[
                part(&views, 0, VIEW),
                baker.tables.as_entire_binding(),
                places.as_entire_binding(),
                view(&waves.nets[0]),
                view(&waves.nets[1]),
                view(&waves.slopes[0]),
                view(&waves.slopes[1]),
                view(&shade.depth),
                view(&shade.heights()[1]),
                sampler(&smooth),
                sampler(&again),
                sampler(&compare),
                ring_list.as_entire_binding(),
                view(&shade.heights()[0]),
                thing_list.as_entire_binding(),
            ],
        );
        let surfaces = |label, fragment, layouts, samples| {
            gpu.pipeline(&Look {
                label,
                module: &module,
                vertex: "surface",
                fragment: Some(fragment),
                layouts,
                buffers: &[Some(CORNER)],
                targets: &[COLOUR],
                depth: Some(Hides::Yes),
                blend: Blend::Over,
                closed: false,
                samples,
            })
        };
        let all = [&frame_layout, &near_layout, &water_layout];
        let surface_look =
            [surfaces("tiles", "glazed", &all, SAMPLES), surfaces("tiles for the water", "tiles", &all[..2], 1)];
        let mirror_look = quality.mirrors.then(|| surfaces("tiles that mirror", "mirrors", &all, SAMPLES));
        let toys = gpu.module("things", &toy_shader(quality).each_ref().map(|s| s.as_str()));
        let shapes = Shapes::new();
        let point = VertexBufferLayout {
            array_stride: size_of::<Point>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0 => Float32x3, 1 => Snorm8x4],
        };
        let thing_look = [("things", "toy", SAMPLES), ("things for the water", "toy_for_water", 1)].map(|look| {
            let (label, fragment, samples) = look;
            gpu.pipeline(&Look {
                label,
                module: &toys,
                vertex: "thing",
                fragment: Some(fragment),
                layouts: &all[..2],
                buffers: &[Some(point.clone())],
                targets: &[COLOUR],
                depth: Some(Hides::Yes),
                blend: Blend::Over,
                closed: false,
                samples,
            })
        });
        let thing_shapes = (
            gpu.filled("corners of things", BufferUsages::VERTEX, &shapes.points),
            gpu.filled("indices of things", BufferUsages::INDEX, &shapes.indices),
        );
        let flat = VertexBufferLayout {
            array_stride: 8,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0 => Float32x2],
        };
        let water_look = gpu.pipeline(&Look {
            label: "water",
            module: &module,
            vertex: "pool",
            fragment: Some("water"),
            layouts: &[&frame_layout, &near_layout, &water_layout],
            buffers: &[Some(flat)],
            targets: &[COLOUR],
            depth: Some(Hides::Yes),
            blend: Blend::Over,
            closed: false,
            samples: SAMPLES,
        });
        let tube_layout = gpu.layout("tube", both, &[Kind::Uniform]);
        let tube_look = gpu.pipeline(&Look {
            label: "tube",
            module: &gpu.module("ride", &ride_shader()),
            vertex: "wall",
            fragment: Some("plastic"),
            layouts: &[&frame_layout, &tube_layout],
            buffers: &[],
            targets: &[COLOUR],
            depth: Some(Hides::Yes),
            blend: Blend::Veil,
            closed: false,
            samples: SAMPLES,
        });
        let tube = gpu.buffer("tube", BufferUsages::UNIFORM, size_of::<Tube>() as u64);
        let bound = gpu.bind("tube", &tube_layout, &[tube.as_entire_binding()]);
        let canvases = Canvases::new(&gpu, size, &water_layout, &post);
        Self {
            gpu,
            quality,
            baker,
            near,
            next: None,
            waves,
            eye,
            time: 0.,
            wind: 1.,
            damp: 1.,
            nets: 1.,
            exposure: 1.,
            rings: Rings::default(),
            things: Things::default(),
            shapes,
            thing_shapes,
            thing_list,
            thing_look,
            mirrors: quality.mirrors,
            tube: None,
            hidden: false,
            nearest: NEAREST,
            roll: 0.,
            wet: 0.,
            before: 0.,
            shown: 1.,
            canvases,
            views,
            places,
            ring_list,
            shade,
            post,
            ease: 1.,
            frame,
            surface_look,
            mirror_look,
            water_look,
            tube_look,
            tube_data: (tube, bound),
            water_layout,
            near_layout,
        }
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if size == self.canvases.size {
            return;
        }
        self.canvases = Canvases::new(&self.gpu, size, &self.water_layout, &self.post);
        // another form of picture may show more
        let aspect = self.aspect();
        if self.near.stays() {
            self.near.stay(Some((&self.eye, aspect)));
        }
        if let Some((next, eye)) = self.next.as_mut().filter(|n| n.0.stays()) {
            next.stay(Some((eye, aspect)));
        }
    }
    pub fn whole(&self) -> &Texture {
        &self.canvases.whole
    }
    /// How many pixels are drawn.
    pub fn size(&self) -> [u32; 2] {
        self.canvases.size
    }
    fn aspect(&self) -> f64 {
        let [w, h] = self.canvases.size.map(f64::from);
        w / h
    }

    /// Goes somewhere at once. What was near is forgotten.
    pub fn go(&mut self, eye: Eye) {
        self.eye = eye;
        self.near.go([eye.at[0], eye.at[2]]);
        self.shade.forget();
        self.rings.forget();
        self.things.forget();
        self.ease = 1.;
    }

    /// Builds and lights what is near a place, x and z. `rays`: how much work to do. Returns whether there was any.
    pub fn prepare(&mut self, maze: &dyn Maze, at: [f64; 2], rays: f64) -> bool {
        self.near.step(&self.gpu, &self.baker, maze, at, rays)
    }

    /// Makes another place ready while this one is shown, for somebody who does not move there. Returns whether it is.
    pub fn prepare_next(&mut self, maze: &dyn Maze, eye: Eye, rays: f64) -> bool {
        let (gpu, at, aspect) = (&self.gpu, [eye.at[0], eye.at[2]], self.aspect());
        let new = || (Near::new(gpu, &self.baker, &self.near_layout, at), eye);
        let (near, asked) = self.next.get_or_insert_with(new);
        if *asked != eye {
            near.go(at);
            *asked = eye;
        }
        if !near.stays() && near.built() {
            near.stay(Some((&eye, aspect)));
        }
        !near.step(gpu, &self.baker, maze, at, rays) && near.stays()
    }
    /// Shows that other place. The picture dissolves as `before` goes from 1 to 0.
    pub fn turn_over(&mut self) {
        self.keep();
        self.slip_over();
    }
    /// Keeps the picture that is shown now: whatever comes next, it dissolves into that.
    pub fn keep(&mut self) {
        self.post.keep(&self.gpu, &self.canvases.whole, &self.canvases.film);
        (self.before, self.ease) = (1., 1.);
    }
    /// The same while nothing is to be seen of either place.
    pub fn slip_over(&mut self) {
        let Some((near, eye)) = &mut self.next else { return };
        std::mem::swap(&mut self.near, near);
        std::mem::swap(&mut self.eye, eye);
        self.near.wake(1.);
        self.shade.forget();
        self.rings.forget();
        self.things.forget();
    }
    /// Somebody begins to walk where they only looked, or the other way round.
    pub fn stay(&mut self, still: bool) {
        let aspect = self.aspect();
        self.near.stay(still.then_some((&self.eye, aspect)));
    }
    /// Lets go of what only [`Scene::prepare_next`] needs.
    pub fn no_next(&mut self) {
        self.next = None;
    }
    /// The picture from before is gone.
    pub fn dissolved(&mut self) {
        self.before = 0.;
        self.post.forget(&self.gpu);
    }

    pub fn draw(&mut self, to: &TextureView, sun: Option<Sun>) {
        let gpu = &self.gpu;
        let base = self.near.base();
        let local = |p: V3| [p[0] - base[0], p[1], p[2] - base[1]];
        let eye = local(self.eye.at);
        let mut places = [[0f32; 4]; 64];
        let mut seen: Vec<&Chunk> = self.near.chunks().filter(|_| !self.hidden).collect();
        for c in &seen {
            let [x, z] = c.corner();
            let own = f64::from(c.at[0].rem_euclid(97) * 31 + c.at[1].rem_euclid(89) * 17);
            let layer = f64::from(c.layer.unwrap_or(0));
            places[slot(c.at)] =
                [f64::from(x) - base[0], f64::from(z) - base[1], layer, own + 0.998 * c.awake].map(|v| v as f32);
        }
        gpu.write(&self.places, 0, &places);
        gpu.write(&self.ring_list, 0, &self.rings.list(base, self.time));
        let (list, things) = self.things.list(&self.shapes, self.eye.at, base, self.time, self.wind);
        let things = if self.hidden { vec![] } else { things };
        gpu.write(&self.thing_list, 0, &[list]);

        let [w, h] = self.canvases.size.map(f64::from);
        let ahead = ahead(self.eye.turn, self.eye.up);
        let level = norm(cross(ahead, [0., 1., 0.]));
        let (sin, cos) = self.roll.sin_cos();
        let right = add(mul(level, cos), mul(cross(level, ahead), sin));
        let clip = mul4(&persp(self.eye.fov, w / h, self.nearest), &seen_from(eye, right, cross(right, ahead), ahead));
        // what is near hides what is far, so it is drawn first
        let far = |c: &Chunk| {
            let [x, z] = c.corner().map(|n| f64::from(n) + 32.);
            (x - self.eye.at[0]).powi(2) + (z - self.eye.at[2]).powi(2)
        };
        seen.sort_by(|a, b| far(a).total_cmp(&far(b)));
        // chunks from one height to another, or None if nothing of that is in the picture
        let shown = |c: &Chunk, [y0, y1]: [f64; 2]| {
            let lo = [f64::from(c.corner()[0]) - base[0] - 1., y0, f64::from(c.corner()[1]) - base[1] - 1.];
            let hi = [lo[0] + 66., y1, lo[2] + 66.];
            let off = |i: usize| (lo[i] - eye[i]).max(eye[i] - hi[i]).max(0.);
            off(0).hypot(off(2)) < FARTHEST && in_sight(&clip, lo, hi)
        };

        // `flip`: as they are in the mirror
        let draw_things = |pass: &mut RenderPass, look: &RenderPipeline, flip: bool| {
            let seen = |t: &Drawn| {
                let ys = if flip { [-t.hi[1], -t.lo[1]] } else { [t.lo[1], t.hi[1]] };
                in_sight(&clip, [t.lo[0], ys[0], t.lo[2]], [t.hi[0], ys[1], t.hi[2]])
            };
            if !things.iter().any(seen) {
                return;
            }
            pass.set_pipeline(look);
            pass.set_vertex_buffer(0, self.thing_shapes.0.slice(..));
            pass.set_index_buffer(self.thing_shapes.1.slice(..), IndexFormat::Uint32);
            for (i, thing) in (0..).zip(&things).filter(|t| seen(t.1)) {
                pass.draw_indexed(thing.indices.clone(), 0, i..i + 1);
            }
        };

        let mut encoder = gpu.encoder("frame");
        if !self.hidden {
            self.waves.draw(gpu, &mut encoder, self.time, self.wind);
        }
        let sun = sun.filter(|_| !self.hidden);

        let mut shade = [0f32; 16];
        if let Some(sun) = sun {
            shade = self.shade.draw(gpu, &mut encoder, sun, [self.eye.at[0], self.eye.at[2]], base, &seen);
        }

        let four = |[x, y, z]: V3, w: f64| [x, y, z, w].map(|v| v as f32);
        let mut one = View {
            clip,
            eye: four(eye, 2. * (self.eye.fov / 2.).tan() / h),
            ahead: four(ahead, 0.),
            shade,
            size: [w, h, 1. / w, 1. / h].map(|v| v as f32),
            ways: [self.wind, 0.0034 * self.damp, self.nets, self.time % 1024.].map(|v| v as f32),
            known: self.near.known(),
            ..View::default()
        };
        one.sun[3] = self.nearest as f32;
        if let Some(sun) = sun {
            one.sun = four(sun.to, self.nearest);
            one.sun_under = four(sun.under(), 0.);
            one.sunlight = four(sun.light, 1.);
        }
        for i in 0..3 {
            one.ahead[3] = i as f32;
            gpu.write(&self.views, i * SLOT, &[one]);
        }

        let c = &self.canvases;
        let below = [(1u32, "mirror", &c.mirror), (2, "under water", &c.under)];
        for (i, name, [colour, depth]) in below.into_iter().filter(|_| !self.hidden) {
            let mut pass = gpu.draw(&mut encoder, name, &[Some(paint(colour, None))], Some(depths(depth, true)));
            pass.set_pipeline(&self.surface_look[1]);
            pass.set_bind_group(0, &self.frame, &[i * SLOT as u32]);
            pass.set_bind_group(1, &self.near.group, &[]);
            for c in &seen {
                let (range, ys) = match i {
                    1 => (0..c.above, [-c.tall[1], 0.]),
                    _ => (c.above..c.above + c.under, [c.tall[0], 0.]),
                };
                if shown(c, ys) {
                    draw_chunk(&mut pass, c, range);
                }
            }
            draw_things(&mut pass, &self.thing_look[1], i == 1);
        }
        let colours = [Some(paint(&c.many, Some(&c.whole_view)))];
        let mut pass = gpu.draw(&mut encoder, "scene", &colours, Some(depths(&c.many_depth, false)));
        pass.set_pipeline(self.mirror_look.as_ref().filter(|_| self.mirrors).unwrap_or(&self.surface_look[0]));
        pass.set_bind_group(0, &self.frame, &[0]);
        pass.set_bind_group(1, &self.near.group, &[]);
        pass.set_bind_group(2, &c.water, &[]);
        if self.tube.is_some() {
            // whoever is in a slide sees nothing of the maze but through its ends: that lies in front of all else
            pass.set_viewport(0., 0., w as f32, h as f32, 0., 0.5);
        }
        for c in seen.iter().filter(|c| shown(c, [0., c.tall[1]])) {
            draw_chunk(&mut pass, c, 0..c.above);
        }
        draw_things(&mut pass, &self.thing_look[0], false);
        pass.set_pipeline(&self.water_look);
        for c in seen.iter().filter(|c| c.wet > 0 && shown(c, [0.; 2])) {
            pass.set_vertex_buffer(0, c.water.slice(..));
            let i = slot(c.at) as u32;
            pass.draw(0..c.wet, i..i + 1);
        }
        if let Some(tube) = &self.tube {
            gpu.write(&self.tube_data.0, 0, &[*tube]);
            pass.set_viewport(0., 0., w as f32, h as f32, 0.5, 1.);
            pass.set_pipeline(&self.tube_look);
            pass.set_bind_group(1, &self.tube_data.1, &[]);
            pass.draw(0..ride::CORNERS, 0..1);
        }
        drop(pass);

        let (before, shown) = (self.before, self.shown);
        let how = Develop {
            ease: self.ease,
            exposure: self.exposure,
            time: self.time,
            glow: 0.10,
            before,
            shown,
            wet: self.wet,
        };
        self.post.draw(gpu, &mut encoder, &c.film, to, how);
        gpu.submit(encoder);
    }
}

pub fn draw_chunk(pass: &mut RenderPass, c: &Chunk, range: std::ops::Range<u32>) {
    if range.is_empty() {
        return;
    }
    pass.set_vertex_buffer(0, c.corners.slice(..));
    pass.set_index_buffer(c.indices.slice(..), IndexFormat::Uint32);
    let i = slot(c.at) as u32;
    pass.draw_indexed(range, 0, i..i + 1);
}

/// Nothing is to be seen that is farther away, in tiles. `haze` in `scene.wgsl` sees to that.
const FARTHEST: f64 = 206.;

/// Whether some of a box may be in the picture.
pub fn in_sight(clip: &Mat4, lo: V3, hi: V3) -> bool {
    let mut beyond = [true; 5];
    for k in 0..8 {
        let [x, y, _, w] = put(clip, std::array::from_fn(|i| if k >> i & 1 == 0 { lo[i] } else { hi[i] }));
        for (all, one) in beyond.iter_mut().zip([x < -w, x > w, y < -w, y > w, w < 0.]) {
            *all &= one;
        }
    }
    !beyond.contains(&true)
}

/// The parts of the shader for the inside of a slide.
pub fn ride_shader() -> [&'static str; 3] {
    [include_str!("shaders/common.wgsl"), include_str!("shaders/view.wgsl"), include_str!("shaders/ride.wgsl")]
}
/// The parts of the shader that draws the maze.
pub fn shader(quality: Quality) -> [String; 6] {
    [
        format!("const TAPS = {};\n", quality.taps),
        include_str!("shaders/common.wgsl").into(),
        include_str!("shaders/view.wgsl").into(),
        include_str!("shaders/world.wgsl").into(),
        include_str!("shaders/scene.wgsl").into(),
        include_str!("shaders/things.wgsl").into(),
    ]
}
/// The same for what lies around in it.
pub fn toy_shader(quality: Quality) -> [String; 2] {
    [shader(quality).concat(), include_str!("shaders/toys.wgsl").into()]
}

impl Canvases {
    fn new(gpu: &Gpu, size: [u32; 2], water: &BindGroupLayout, post: &Post) -> Self {
        let size = size.map(|n| n.max(1));
        let read = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let texture = |name, size: [u32; 2], format, usage, samples| {
            let of = plain(name, [size[0], size[1], 1], format, usage);
            gpu.texture(&TextureDescriptor { sample_count: samples, ..of })
        };
        let make = |name, size, format, usage, samples| {
            texture(name, size, format, usage, samples).create_view(&Default::default())
        };
        let once = if gpu.brief { TextureUsages::TRANSIENT_ATTACHMENT } else { TextureUsages::empty() };
        let once = TextureUsages::RENDER_ATTACHMENT | once;
        let half = size.map(|n| n.div_ceil(2));
        let two = |name, size| [make(name, size, COLOUR, read, 1), make(name, size, DEPTH, read, 1)];
        let (mirror, under) = (two("mirror", half), two("under water", size));
        let whole = texture("whole", size, COLOUR, read | TextureUsages::COPY_SRC, 1);
        let whole_view = whole.create_view(&Default::default());
        Self {
            size,
            many: make("scene", size, COLOUR, once, SAMPLES),
            many_depth: make("scene depth", size, DEPTH, once, SAMPLES),
            water: gpu.bind("water", water, &[view(&mirror[0]), view(&mirror[1]), view(&under[0]), view(&under[1])]),
            film: post.film(gpu, &whole_view, size),
            whole,
            whole_view,
            mirror,
            under,
        }
    }
}
