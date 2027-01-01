//! Draws the city: shadow maps and a map of heights, then everything solid into four pictures, then the light on it, fog, clear
//! glass, lamps, rain, and what a camera makes of it all. The shaders of each part are in `shaders/`.

mod bake;
mod baked;
mod bounce;
mod frame;
mod gpu;
mod grass;
mod hidden;
mod numbers;
mod petals;
mod proof;
mod rays;
mod screen;
mod shadows;
mod solid;
mod things;
mod view;

pub use gpu::{Gpu, Timer};
pub use rays::{Traced, limits_for_rays};
pub use solid::{PAINTERS, painter};
pub use view::Camera;

use crate::body::Net;
use crate::builder::{Chunk, Light, M, Vertex};
use crate::climate::Climate;
use crate::env::{Env, Weather};
use crate::gait;
use crate::kinds::Kind;
use crate::life::{Beam, Mover, lights};
use crate::math::{Vec3, modulo, v3};
use crate::path::{waves, wrap};
use crate::people::{self, item};
use crate::props;
use crate::stretch::Key;
use baked::{Baker, Site};
use frame::{Frame, mat};
use gpu::{Holds, depths, slot};
use grass::Grass;
use hidden::{Bounds, Hidden, MOST_STRETCHES, PIECE, Seen};
use petals::Fallen;
use rays::{FOLK_MET, LampsAlong, Rays, THINGS_MET};
use screen::{Air, Context, Layouts, MOST_LAMPS, Screen, Sizes};
use shadows::{HeightMap, Placed, ShadowMap};
use solid::Solids;
use std::ops::Range;
use things::{Batch, Detail, Entry, Instance, Stock};
use view::{FAR, NEAR, View, from_texture, to_card};
use wgpu::*;

/// Matrices for the camera, the four shadow maps, the map of heights and that of lawns, one after the other.
const VIEWS: usize = 7;
const FROM_ABOVE: usize = 5;
const OVER_LAWNS: usize = 6;
const VIEW_SLOT: u64 = 256;
/// Bytes that belong to a stretch: see `solid::STRETCH`.
const STRETCH_DATA: u64 = 24;
const BIRDS: u32 = 46;
/// The shaders' clock starts again after so many seconds, as they don't have many digits.
const LAP: f64 = 28_800.;

/// How much work the picture may take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// How many pixels the finished picture has at most. Up to four for each one that is drawn: earlier frames fill them.
    pub pixels: f64,
    /// Texels across a shadow map.
    pub shadow: u32,
    /// How many steps a ray takes through the clouds.
    pub clouds: u32,
    pub lamps: usize,
    /// How far away lamps are lit, in meters.
    pub lamp_range: f64,
    /// Share of the drops, and of the people and cars.
    pub rain: f64,
    pub crowd: f64,
    /// How many stretches of city there are ahead of the camera.
    pub ahead: i32,
    /// Shadow maps are drawn again after that many times as many frames.
    pub lazy: u32,
    /// What rays find out, on a card that can trace them. Looked at only when the renderer is made.
    pub traced: Traced,
    /// About how many texels of baked light are filled in a frame, while any are left to fill. See baked.rs.
    pub baked: u32,
    /// Whether Qualcomm's GSR 2 puts the frames together, shaders/gsr2.wgsl, or shaders/steady.wgsl. Looked at only when the
    /// renderer is made, too.
    pub gsr2: bool,
    /// Whether Apple's MetalFX does so in its place, where it can. Looked at only when the renderer is made, too.
    pub metalfx: bool,
}

impl Quality {
    pub const HIGH: Self = Self {
        pixels: 5e6,
        shadow: 2048,
        clouds: 11,
        lamps: 220,
        lamp_range: 420.,
        rain: 1.,
        crowd: 1.,
        ahead: 15,
        lazy: 1,
        traced: Traced::ALL,
        baked: 1024,
        gsr2: false,
        metalfx: false,
    };
    /// In between.
    pub const MEDIUM: Self = Self { shadow: 1536, clouds: 9, lamps: 140, crowd: 0.8, ..Self::LOW };
    /// For phones.
    pub const LOW: Self = Self {
        pixels: 2.4e6,
        shadow: 1024,
        clouds: 7,
        lamps: 90,
        lamp_range: 260.,
        rain: 0.5,
        crowd: 0.6,
        ahead: 11,
        lazy: 2,
        traced: Traced::NONE,
        baked: 512,
        gsr2: false,
        metalfx: false,
    };
}

/// A stretch of the city that has arrived.
struct Stretch {
    key: Key,
    /// Its place among all stretches. It keeps that as long as it is there.
    place: usize,
    /// Everything in it. Its vertices are on the graphics card and not here any more.
    chunk: Chunk,
    /// Where along the avenue it begins.
    z: f64,
    vertices: Buffer,
    count: u32,
    /// The corners of its solid faces, by the shader that paints them.
    painted: [Range<u32>; PAINTERS],
    /// The pieces of these, each with the box around it.
    pieces: Vec<(Range<u32>, Bounds)>,
    /// The box around its lawn, if it has one at street level.
    lawn: Option<Bounds>,
    /// How far it has appeared, 0 to 1.
    shown: f64,
    /// How rays meet it.
    met: Option<rays::Stretch>,
}

/// Some of the faces of a stretch: its place in the list, and which corners.
type Part = (u32, Range<u32>);

impl Stretch {
    fn is_far(&self) -> bool {
        self.key.is_far()
    }

    /// The box around it, seen from the camera.
    fn bounds(&self, eye: Vec3) -> [Vec3; 2] {
        [self.chunk.min, self.chunk.max].map(|p| place(p, self.z, eye))
    }

    /// The corners of its solid faces that can cast a shadow into a map.
    fn casters(&self, map: &Placed) -> Vec<Range<u32>> {
        let mut parts: Vec<Range<u32>> = Vec::new();
        for (corners, bounds) in &self.pieces {
            if !map.reaches_box(bounds.map(|p| place(p, self.z, Vec3::ZERO))) {
                continue;
            }
            match parts.last_mut() {
                // a small gap costs less than another call
                Some(last) if corners.start - last.end <= 512 => last.end = corners.end,
                _ => parts.push(corners.clone()),
            }
        }
        parts
    }
}

/// The box around some corners.
fn box_around<'a>(corners: impl IntoIterator<Item = &'a Vertex>) -> Option<Bounds> {
    corners.into_iter().map(|v| [v.pos; 2]).reduce(|[min, max], [low, high]| {
        [std::array::from_fn(|i| min[i].min(low[i])), std::array::from_fn(|i| max[i].max(high[i]))]
    })
}

/// The solid corners of a stretch: those that each painter gets, and these again in pieces with a box around each.
fn in_pieces(chunk: &Chunk) -> ([Range<u32>; PAINTERS], Vec<(Range<u32>, Bounds)>) {
    let (faces, _) = chunk.verts[..chunk.solid as usize].as_chunks::<4>();
    debug_assert!(faces.is_sorted_by_key(|f| painter(f[0].mat)), "only what comes from Key::build is in order");
    let begins = |who| faces.partition_point(|f| painter(f[0].mat) < who) as u32 * 4;
    let painted: [Range<u32>; PAINTERS] = std::array::from_fn(|who| begins(who)..begins(who + 1));
    let pieces = painted
        .iter()
        .flat_map(|all| all.clone().step_by(PIECE * 4).map(|from| from..all.end.min(from + PIECE as u32 * 4)))
        .filter_map(|corners| {
            let bounds = box_around(&chunk.verts[corners.start as usize..corners.end as usize])?;
            Some((corners, bounds))
        })
        .collect();
    (painted, pieces)
}

/// A point of a stretch that begins at `z`, seen from the camera.
fn place(p: [f32; 3], z: f64, eye: Vec3) -> Vec3 {
    v3(f64::from(p[0]) - eye.x, f64::from(p[1]) - eye.y, f64::from(p[2]) + z - eye.z)
}

/// What a picture shows, apart from the stretches of the city.
pub struct Shot<'a> {
    pub camera: Camera,
    /// Seconds since the scene began, and since the picture before.
    pub time: f64,
    pub dt: f64,
    /// Time stands still, whatever `dt` says.
    pub still: bool,
    pub climate: &'a Climate,
    pub env: &'a Env,
    pub movers: &'a [Mover],
    pub beams: &'a [Beam],
    /// The middle of a flock.
    pub birds: Vec3,
}

pub struct Renderer {
    pub gpu: Gpu,
    pub quality: Quality,
    frame: Buffer,
    base: BindGroup,
    views: Buffer,
    view_group: BindGroup,
    base_layout: BindGroupLayout,
    surfaces: BindGroup,
    poses: TextureView,
    solids: Solids,
    hidden: Hidden,
    screen: Screen,
    /// Light that is found out once and for all, if there is any.
    baked: Option<Baker>,
    /// Corners of quads, for all meshes that are made of these.
    quads: Buffer,
    stretch_data: Buffer,
    instances: Buffer,
    stretches: Vec<Stretch>,
    things: Stock,
    /// People arrive a little later than the rest.
    folk: Option<Stock>,
    shadows: [ShadowMap; 4],
    heights: Option<HeightMap>,
    fallen: Fallen,
    grass: Grass,
    /// Frames drawn so far.
    count: u64,
    /// Nothing from earlier frames can be used.
    restart: bool,
    /// Nothing was in the air in the frame before.
    clear_air: bool,
    /// The view and the place of the camera in the frame before.
    before: Option<(View, Vec3)>,
    /// For how many frames the camera has not moved.
    calm: u32,
    /// Whether the last frame still looked for light that stays.
    baking: bool,
    aspect: f64,
}

/// What goes into one of the maps of depth.
struct DepthPlan {
    /// Which view it is drawn with: see `VIEWS`.
    view: usize,
    stretches: Vec<Part>,
    things: Vec<Batch>,
    folk: Vec<Batch>,
    /// Trees with something below them, for the map of heights only.
    trees: Range<u32>,
}

/// What goes into the picture.
struct Plan {
    /// Places in the list of stretches, the nearest first.
    stretches: Vec<u32>,
    things: Vec<Batch>,
    movers: Vec<Batch>,
    folk: Vec<Batch>,
    /// Trees close by that something falls from, and fountains.
    trees: Range<u32>,
    fountains: Range<u32>,
}

impl Renderer {
    /// `size`: of what one sees, in pixels.
    pub fn new(gpu: Gpu, format: TextureFormat, quality: Quality, size: [u32; 2]) -> Self {
        let poses = gait::bake();
        let fallen = petals::map(&gpu);
        let bakes = gpu.traces() && quality.traced.bakes();
        let baked = bakes.then(|| Baker::picture(&gpu, quality.shadow));
        let all = TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() };
        let baked_view = baked.as_ref().map(|t| t.create_view(&all));
        let (noise, surfaces) = bake::bake(&gpu, &poses, &fallen, baked_view.as_ref());

        let frame_size = size_of::<Frame>() as u64;
        let mut kinds = vec![(0, Holds::Uniform(frame_size)), (4, Holds::Nearest)];
        kinds.extend([1, 2, 3].map(|i| (i, Holds::Sampler)));
        kinds.extend([5, 6, 7].map(|i| (i, Holds::Texture)));
        let base_layout = gpu.layout("frame", ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE, &kinds);
        let sampler = |label, u, v, filter| {
            let mipmap =
                if filter == FilterMode::Linear { MipmapFilterMode::Linear } else { MipmapFilterMode::Nearest };
            gpu.device.create_sampler(&SamplerDescriptor {
                label: Some(label),
                address_mode_u: u,
                address_mode_v: v,
                mag_filter: filter,
                min_filter: filter,
                mipmap_filter: mipmap,
                ..Default::default()
            })
        };
        let (repeat, stop, blend) = (AddressMode::Repeat, AddressMode::ClampToEdge, FilterMode::Linear);
        let frame = gpu.buffer("frame", BufferUsages::UNIFORM, frame_size);
        let base = gpu.bind(
            "frame",
            &base_layout,
            &[
                (0, frame.as_entire_binding()),
                (1, BindingResource::Sampler(&sampler("repeating", repeat, repeat, blend))),
                (2, BindingResource::Sampler(&sampler("clamped", stop, stop, blend))),
                (3, BindingResource::Sampler(&sampler("around", repeat, stop, blend))),
                (4, BindingResource::Sampler(&sampler("nearest", stop, stop, FilterMode::Nearest))),
                (5, BindingResource::TextureView(&noise.white)),
                (6, BindingResource::TextureView(&noise.blue)),
                (7, BindingResource::TextureView(&noise.clouds)),
            ],
        );

        let view_layout = gpu.layout("view", ShaderStages::VERTEX, &[(0, Holds::Slot(64))]);
        let views = gpu.buffer("views", BufferUsages::UNIFORM, VIEWS as u64 * VIEW_SLOT);
        let view_group = gpu.bind("view", &view_layout, &[(0, slot(&views, 64))]);

        let quads: Vec<u32> = (0..120_000).flat_map(|q| [2, 0, 1, 3, 0, 2].map(|i| q * 4 + i)).collect();
        let quads = gpu.filled("quads", BufferUsages::INDEX | gpu.for_rays(), &quads);
        let layouts = Layouts { base: &base_layout, view: &view_layout };
        let solid = [&base_layout, &surfaces.layout, &view_layout];
        let mut things = things_stock(&gpu, &quads);
        let baked = baked.map(|picture| Baker::new(&gpu, &base_layout, &quads, &mut things, &surfaces.leaves, picture));
        let rays = (gpu.traces() && !bakes && quality.traced != Traced::NONE)
            .then(|| (Rays::new(&gpu, quality.traced, &quads, &mut things, &surfaces.leaves), quality.traced));
        Self {
            solids: Solids::new(&gpu, &solid, bakes),
            grass: Grass::new(&gpu, &solid),
            hidden: Hidden::new(&gpu, &base_layout),
            fallen: Fallen::new(&gpu, &base_layout, fallen),
            screen: {
                let sizes = sizes(&gpu, size, 1., quality.pixels);
                Screen::new(&gpu, &layouts, format, quality.shadow, sizes, rays, bakes, quality.gsr2, quality.metalfx)
            },
            baked,
            things,
            surfaces: surfaces.group,
            poses: surfaces.poses,
            frame,
            base,
            views,
            view_group,
            quads,
            base_layout,
            stretch_data: gpu.buffer("stretches", BufferUsages::VERTEX, MOST_STRETCHES as u64 * STRETCH_DATA),
            instances: gpu.buffer("instances", BufferUsages::VERTEX | gpu.for_rays(), 4096 * 80),
            stretches: Vec::new(),
            folk: None,
            shadows: Default::default(),
            heights: None,
            count: 0,
            restart: true,
            clear_air: true,
            before: None,
            calm: 0,
            baking: false,
            aspect: ratio(size),
            gpu,
            quality,
        }
    }

    /// `size`: of what one sees, in pixels. `share`: how many are drawn for each of these, along an edge.
    pub fn resize(&mut self, size: [u32; 2], share: f64) {
        let sizes = sizes(&self.gpu, size, share, self.quality.pixels);
        if sizes != self.screen.sizes() {
            // earlier frames are still good if there are only fewer or more pixels
            let same_view = ratio(size) == self.aspect;
            self.screen.resize(&self.gpu, sizes, same_view);
            self.restart |= !same_view;
        }
        self.aspect = ratio(size);
    }

    /// Pixels that the finished picture has with this size and share. It fills whatever it is drawn to.
    pub fn size_for(&self, size: [u32; 2], share: f64) -> [u32; 2] {
        sizes(&self.gpu, size, share, self.quality.pixels).kept
    }

    /// Width of the picture, compared with its height.
    pub fn aspect(&self) -> f64 {
        self.aspect
    }

    /// Uses nothing of earlier frames in the next one, as after a cut in a film.
    pub fn cut(&mut self) {
        self.restart = true;
    }

    /// Puts more or less work into the next pictures.
    pub fn set_quality(&mut self, quality: Quality) {
        if quality.shadow != self.quality.shadow {
            self.screen.resize_shadows(&self.gpu, quality.shadow);
            self.restart = true;
        }
        self.quality = quality;
    }

    /// Forgets all earlier frames.
    pub fn begin_again(&mut self) {
        self.count = 0;
        self.restart = true;
        self.before = None;
        self.shadows = Default::default();
        self.heights = None;
        self.grass.forget();
    }

    /// Every picture on the way to the finished one, for tests.
    pub fn pictures(&self) -> Vec<(&'static str, &TextureView)> {
        let mut all = self.screen.pictures((self.count & 1) as usize);
        all.push(("fallen", self.fallen.map()));
        all
    }

    /// The meshes of people and of what they carry.
    pub fn add_folk(&mut self, nets: &[Vec<Net>]) {
        let entries: Vec<_> = nets.iter().enumerate().map(|(who, levels)| Entry::person(who, levels)).collect();
        let stock = Stock::new(&self.gpu, "folk", &entries, &self.quads);
        if let Some(rays) = &mut self.screen.rays {
            rays.add_folk(&self.gpu, &self.base_layout, &stock, &self.poses);
        }
        self.folk = Some(stock);
    }

    /// What is odd about how the graphics card draws from lists, if anything. The city is complete all the same.
    pub fn trouble(&self) -> Option<&str> {
        self.hidden.trouble()
    }

    pub fn has(&self, key: Key) -> bool {
        self.stretches.iter().any(|s| s.key == key)
    }

    pub fn add(&mut self, key: Key, mut chunk: Chunk) {
        let (painted, pieces) = in_pieces(&chunk);
        let lawn = box_around(chunk.verts.iter().filter(|v| v.mat == M::Lawn as u8 && v.pos[1] < grass::GROUND));
        let vertices = self.gpu.filled("stretch", BufferUsages::VERTEX | self.gpu.for_rays(), &chunk.verts);
        let solid = &chunk.verts[..chunk.solid as usize];
        let rays = self.screen.rays.as_mut().or(self.baked.as_mut().map(|b| &mut b.rays));
        let met = rays.and_then(|rays| rays.learn(&self.gpu, solid, &vertices));
        let count = chunk.verts.len() as u32;
        let free = |place: &usize| self.stretches.iter().all(|s| s.place != *place);
        let place = (0..MOST_STRETCHES).find(free).expect("no more stretches than there is room for");
        self.hidden.learn(&self.gpu, place, pieces.iter().map(|(_, bounds)| bounds));
        if let Some(baker) = self.baked.as_mut().filter(|_| !key.is_far()) {
            baker.learn(&self.gpu, place, solid, &vertices);
        }
        chunk.verts = Vec::new();
        let z = key.begins();
        self.stretches.push(Stretch { key, place, chunk, z, vertices, count, painted, pieces, lawn, shown: 0., met });
        self.heights = None;
        if lawn.is_some() {
            self.grass.forget();
        }
    }

    /// Lets go of all stretches that are not worth keeping.
    pub fn keep(&mut self, worth: impl Fn(Key) -> bool) {
        self.stretches.retain(|s| {
            let stays = worth(s.key);
            if !stays {
                let rays = self.screen.rays.as_mut().or(self.baked.as_mut().map(|b| &mut b.rays));
                if let (Some(rays), Some(met)) = (rays, &s.met) {
                    rays.forget(met);
                }
                if let Some(baker) = &mut self.baked {
                    baker.forget(s.place);
                }
                // a browser does not take back what is only let go of
                s.vertices.destroy();
            }
            stays
        });
    }

    /// Shows whatever is there at once, without letting it appear bit by bit, as after a cut in a film.
    pub fn show_all(&mut self) {
        for s in &mut self.stretches {
            s.shown = 1.;
        }
        if let Some(baker) = &mut self.baked {
            baker.appear(1.);
        }
        self.cut();
    }

    /// Stretches of the street, each with the place where it begins.
    pub fn near_stretches(&self) -> impl Iterator<Item = (f64, &Chunk)> {
        self.stretches.iter().filter(|s| !s.is_far()).map(|s| (s.z, &s.chunk))
    }

    /// Draws a picture.
    pub fn render(&mut self, to: &TextureView, shot: &Shot) {
        let number = self.count;
        self.count += 1;
        let sizes = self.screen.sizes();
        let size = sizes.drawn.map(f64::from);
        let fine = size[0] / f64::from(sizes.kept[0]);
        let camera = &shot.camera;
        let eye = camera.at;
        // the more pixels there are to fill, the more places it takes
        let turn = number % ((16. / (fine * fine)).round() as u64) + 1;
        let jitter = [halton(turn, 2) - 0.5, halton(turn, 3) - 0.5];
        let view = View::new(camera, self.aspect, [jitter[0] * 2. / size[0], jitter[1] * 2. / size[1]]);
        let (last_view, last_eye) = self.before.as_ref().map_or((view.steady, eye), |(v, e)| (v.steady, *e));
        let step = eye - last_eye;
        self.restart |= step.length() > 40.;
        let moves = self.before.is_none() || step != Vec3::ZERO || last_view != view.steady;
        self.calm = if moves { 0 } else { self.calm + 1 };

        for s in &mut self.stretches {
            s.shown = (s.shown + shot.dt * if s.is_far() { 2. } else { 0.9 }).min(1.);
        }
        if let Some(baker) = &mut self.baked {
            baker.appear(shot.dt);
        }
        let mut instances = Vec::new();
        let maps = self.plan_maps(shot, &mut instances);
        let plan = self.plan(shot, &view, &mut instances);
        let (lamps, seen_lamps) = self.light_lamps(shot, &view);
        self.plan_rays(shot, &lamps, &mut instances);
        let lawns: Vec<_> = self.lawns(eye).map(|(_, bounds)| bounds).collect();
        let new_lawns = self.grass.prepare(&self.gpu, eye, &view, &lawns);
        let heights = self.heights.get_or_insert_with(|| HeightMap::new(eye, camera.ahead));

        // what the shaders need to know
        let mut views = vec![[[[0_f32; 4]; 4]; 4]; VIEWS];
        views[0][0] = mat(to_card(view.shifted));
        for (i, map) in self.shadows.iter().enumerate() {
            views[1 + i][0] = map.placed.map_or(Default::default(), |p| mat(to_card(p.matrix(eye))));
        }
        views[FROM_ABOVE][0] = mat(to_card(heights.matrix(eye)));
        views[OVER_LAWNS][0] = mat(to_card(self.grass.matrix(eye)));
        let offset = |s: &Stretch| place([0.; 3], s.z, eye).as_vec3().to_array();
        let baked = |s: &Stretch| self.baked.as_ref().map_or(-1., |b| b.about(s.place));
        let stretches: Vec<[f32; 6]> = self
            .stretches
            .iter()
            .map(|s| {
                let [x, y, z] = offset(s);
                [x, y, z, s.shown as f32, wrap(s.z) as f32, baked(s)]
            })
            .collect();
        let candidates = plan.stretches.iter().map(|&i| &self.stretches[i as usize]);
        let candidates = candidates.map(|s| Seen { place: s.place, offset: offset(s), painted: &s.painted });
        self.hidden.prepare(&self.gpu, candidates, self.screen.depth());
        let light = (shot.env.light_color.max_element() > 1e-4).then_some(shot.env.light);
        let bounced = self.screen.bounce().prepare(&self.gpu, eye, camera.ahead, light, self.restart);
        let frame = Frame {
            view: views[0][0],
            steady_view: mat(view.steady),
            last_view: mat(last_view),
            unview: mat(from_texture(view.shifted)),
            shadow_views: self.shadows.map(|s| s.placed.map_or(Default::default(), |p| mat(p.texture_matrix(eye)))),
            shadow_texel: self.shadows.map(|s| s.placed.map_or(1., |p| p.texel as f32)),
            camera_step: step.as_vec3().into(),
            size: size.map(|v| v as f32),
            jitter: jitter.map(|v| v as f32),
            number: (number % 65_536) as f32,
            restart: f32::from(u8::from(self.restart)),
            map: [heights.middle[0] - eye.x, heights.middle[1] - eye.z, HeightMap::SIZE, eye.y].map(|v| v as f32),
            zoom: view.zoom as f32,
            fine: fine as f32,
            lamps: seen_lamps as f32,
            bounced,
            waves: waves(eye.z).map(|v| v as f32),
            calm: self.calm.min(1000) as f32,
            lawns: {
                let [x, z, size] = self.grass.place(eye);
                [x, z, size, self.quality.rain].map(|v| v as f32)
            },
            cloud_steps: self.quality.clouds as f32,
            ..frame_of(shot, self.restart)
        };
        let queue = &self.gpu.queue;
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        queue.write_buffer(&self.views, 0, bytemuck::cast_slice(&views));
        queue.write_buffer(&self.stretch_data, 0, bytemuck::cast_slice(&stretches));
        queue.write_buffer(self.screen.lamps(), 0, bytemuck::cast_slice(&lamps));
        let bytes: &[u8] = bytemuck::cast_slice(&instances);
        if bytes.len() as u64 > self.instances.size() {
            self.instances.destroy();
            let usage = BufferUsages::VERTEX | self.gpu.for_rays();
            self.instances = self.gpu.buffer("instances", usage, bytes.len() as u64 * 3 / 2 / 4 * 4);
        }
        queue.write_buffer(&self.instances, 0, bytes);

        // and the work itself
        let mut encoder = self.gpu.encoder("city");
        let odd = (number & 1) as usize;
        let (jitter, restart) = (frame.jitter, self.restart);
        self.baking = self.bake(shot, &mut encoder);
        let f = Context { gpu: &self.gpu, base: &self.base, odd, lamps: seen_lamps > 0, jitter, restart };
        for map in &maps {
            self.draw_map(&mut encoder, map);
            if map.view == FROM_ABOVE {
                self.fallen.draw(&self.gpu, &self.base, &mut encoder, &self.instances, map.trees.clone());
            }
        }
        if new_lawns {
            self.draw_lawns(&mut encoder, eye);
        }
        self.grass.list(&f, &mut encoder);
        // the lists are tried out in a frame in which nothing is still appearing
        let look = self.hidden.is_new() && plan.stretches.iter().all(|&i| self.stretches[i as usize].shown >= 1.);
        if look {
            self.hidden.look(&self.gpu);
        }
        self.hidden.list_known(&f, &mut encoder);
        if look {
            self.hidden.note_known(&mut encoder);
        }
        self.draw_first(&mut encoder, &plan, look);
        self.hidden.list_seen(&f, &mut encoder);
        if look {
            self.hidden.note_seen(&mut encoder);
        }
        self.draw_solids(&mut encoder, shot, &plan, look);
        if look {
            self.hidden.note_counts(&mut encoder);
        }
        if number.is_multiple_of(3) || self.restart || shot.climate.lightning.flash > 0.02 {
            self.screen.sky(&f, &mut encoder);
        }
        if let Some(rays) = &mut self.screen.rays {
            rays.build(&self.gpu, &self.base, &self.instances, &mut encoder);
        }
        self.screen.throw_back(&f, &mut encoder);
        self.screen.prepare(&f, &mut encoder);
        if f.lamps {
            self.screen.find_lamps(&f, &mut encoder);
        }
        self.screen.compose(&f, &mut encoder, |pass| {
            pass.set_bind_group(2, &self.view_group, &[0]);
            pass.set_vertex_buffer(1, self.instances.slice(..));
            self.things.draw_clear(pass, &plan.things);
            self.things.draw_clear(pass, &plan.movers);
        });
        let drops = self.drops(&shot.climate.now);
        let (trees, fountains) = (plan.trees, plan.fountains);
        let share = self.quality.rain * mild(&shot.climate.now);
        let air = Air { drops, trees, fountains, instances: &self.instances, share };
        // the last drops have to be wiped away
        let was_clear = std::mem::replace(&mut self.clear_air, air.is_clear());
        self.screen.finish(&f, &mut encoder, (!air.is_clear() || !was_clear).then_some(air), to);
        self.gpu.submit(encoder);

        self.before = Some((view, eye));
        self.restart = false;
    }

    /// Looks for the light of a few more walls, if any still lack it. Says whether there was something to do.
    fn bake(&mut self, shot: &Shot, encoder: &mut CommandEncoder) -> bool {
        let Some(baker) = &mut self.baked else { return false };
        let eye = shot.camera.at;
        let here = crate::path::chunk(eye.z);
        let near = |i: i32| self.stretches.iter().any(|s| s.key == Key::Near(i));
        // whatever stands two stretches farther on still counts. Nothing is built more than two behind the camera
        let is_complete = |i: i32| (i - 2..=i + 2).all(|k| k < here - 2 || near(k));
        let sites: Vec<_> = (self.stretches.iter())
            .filter_map(|s| {
                let Key::Near(i) = s.key else { return None };
                let offset = place([0.; 3], s.z, eye);
                let middle = offset.z + crate::path::L / 2.;
                // those behind come later
                let away = if middle < 0. { -3. * middle } else { middle };
                Some(Site { stretch: s.place, away, offset, complete: is_complete(i) })
            })
            .collect();
        let stretches = &self.stretches;
        let gather = |rays: &mut Rays, z: f64| {
            for s in stretches {
                if let Some(met) = &s.met {
                    rays.put_stretch(met, place([0.; 3], s.z, eye).as_vec3().to_array(), s.is_far());
                }
                for p in &s.chunk.props {
                    let at = place(p.at, s.z, eye);
                    if baked::is_near(at, z) {
                        rays.put_thing(p.kind as usize, &thing(p, at));
                    }
                }
            }
        };
        baker.run(&self.gpu, &self.base, encoder, shot.env, self.quality.baked, &sites, &self.instances, gather)
    }

    /// Whether the last frame still had to look for light that stays, see baked.rs.
    pub fn is_baking(&self) -> bool {
        self.baking
    }

    /// Finds out which maps of depth have to be drawn again, and what goes into them.
    fn plan_maps(&mut self, shot: &Shot, instances: &mut Vec<Instance>) -> Vec<DepthPlan> {
        let mut plans = Vec::new();
        let (eye, ahead) = (shot.camera.at, shot.camera.ahead);
        if shot.env.light_color.max_element() > 1e-4 {
            // moonlight is so weak beside the lamps that nobody sees how old its shadows are
            let lazy = self.quality.lazy * if shot.env.night > 0.5 { 3 } else { 1 };
            let texels = self.quality.shadow;
            for i in 0..4 {
                if self.shadows[i].follow(i, eye, ahead, shot.env.light, texels, lazy, self.restart) {
                    plans.push(self.plan_shadow(i, shot, instances));
                }
            }
        }
        if self.restart || self.heights.is_none_or(|h| (eye.z - h.drawn_at).abs() > 12.) {
            self.heights = Some(HeightMap::new(eye, ahead));
            // roofs of glass count only here: they keep the rain out
            let near = (0..).zip(&self.stretches).filter(|(_, s)| !s.is_far()).map(|(i, s)| (i, 0..s.count)).collect();
            let from = instances.len() as u32;
            for s in self.stretches.iter().filter(|s| !s.is_far()) {
                // what stands on a roof loses its petals up there
                let trees = s.chunk.props.iter().filter(|p| p.at[1] < 2.);
                instances.extend(trees.filter_map(|p| shedding(p, place(p.at, s.z, eye), 1.)));
            }
            let trees = from..instances.len() as u32;
            plans.push(DepthPlan { view: FROM_ABOVE, stretches: near, things: Vec::new(), folk: Vec::new(), trees });
        }
        plans
    }

    fn plan_shadow(&mut self, i: usize, shot: &Shot, instances: &mut Vec<Instance>) -> DepthPlan {
        let eye = shot.camera.at;
        let map = self.shadows[i].placed.expect("it has just been placed");
        let far = shot.lens();
        let mut lists = Lists { things: &mut self.things, folk: self.folk.as_mut() };
        let mut stretches = Vec::new();
        for (k, s) in (0..).zip(&self.stretches).filter(|(_, s)| !s.is_far()) {
            if !map.reaches_box(s.bounds(Vec3::ZERO)) {
                continue;
            }
            stretches.extend(s.casters(&map).into_iter().map(|part| (k, part)));
            for p in &s.chunk.props {
                let kind = p.kind as usize;
                let at = place(p.at, s.z, eye);
                let model = &lists.things.models[kind];
                if model.shade > i && map.reaches_ball(eye, at, model.radius * f64::from(p.size)) {
                    lists.things.put(kind, at.length() * far, Detail::Shadow(i.min(2)), 1., &thing(p, at));
                }
            }
            if i < 2 {
                for p in &s.chunk.folk {
                    let at = place(p.at, s.z, eye);
                    if map.reaches_ball(eye, at, 2.) {
                        lists.figure(
                            p.who as usize,
                            p.items,
                            at.length() * far,
                            Detail::Shadow(i + 1),
                            1.,
                            &someone(p, at),
                        );
                    }
                }
            }
        }
        for m in shot.movers {
            let at = m.at();
            match m.kind() {
                Some(kind) => {
                    let model = &lists.things.models[kind];
                    if model.shade > i && map.reaches_ball(eye, at, model.radius) {
                        lists.things.put(kind, at.length() * far, Detail::Shadow(i.min(1)), 1., m.instance());
                    }
                }
                None => {
                    if i < 2 && map.reaches_ball(eye, at, 2.) {
                        lists.figure(m.who(), m.items(), at.length() * far, Detail::Shadow(i + 1), 1., m.instance());
                    }
                }
            }
        }
        let [things, folk] = lists.take(instances);
        DepthPlan { view: 1 + i, stretches, things, folk, trees: 0..0 }
    }

    /// Finds out what can be seen.
    fn plan(&mut self, shot: &Shot, view: &View, instances: &mut Vec<Instance>) -> Plan {
        let eye = shot.camera.at;
        let far = shot.lens();
        let mut seen: Vec<(f64, u32)> = Vec::new();
        for (i, s) in (0..).zip(&self.stretches) {
            let [min, max] = s.bounds(eye);
            if view.sees_box(min, max) {
                seen.push((min.z.max(-max.z).max(0.) + if s.is_far() { 1e4 } else { 0. }, i));
            }
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut lists = Lists { things: &mut self.things, folk: self.folk.as_mut() };
        let first_tree = instances.len();
        for s in seen.iter().map(|(_, i)| &self.stretches[*i as usize]).filter(|s| !s.is_far()) {
            for p in &s.chunk.props {
                let kind = p.kind as usize;
                let at = place(p.at, s.z, eye);
                if !view.sees_ball(at + Vec3::Y, lists.things.models[kind].radius * f64::from(p.size) + 1.) {
                    continue;
                }
                lists.things.put(kind, at.length() * far, Detail::Smooth, s.shown, &thing(p, at));
                if at.length() < petals::SEEN && instances.len() - first_tree < petals::MOST_TREES {
                    instances.extend(shedding(p, at, s.shown));
                }
            }
            for p in &s.chunk.folk {
                let at = place(p.at, s.z, eye);
                if view.sees_ball(at + Vec3::Y, 1.6) {
                    lists.figure(p.who as usize, p.items, at.length() * far, Detail::Smooth, s.shown, &someone(p, at));
                }
            }
        }
        // blossoms are over when it snows, and fountains frozen
        let mild = mild(&shot.climate.now);
        if mild == 0. {
            instances.truncate(first_tree);
        }
        let trees = first_tree as u32..instances.len() as u32;
        for s in seen.iter().map(|(_, i)| &self.stretches[*i as usize]).filter(|_| mild > 0.) {
            for at in s.chunk.fountains.iter().map(|p| place(*p, s.z, eye)) {
                if at.length() < petals::FOUNTAIN_SEEN && view.sees_ball(at + Vec3::Y, 2.) {
                    instances.push(fountain(at, s.shown.min(mild)));
                }
            }
        }
        let fountains = trees.end..instances.len() as u32;
        let things = lists.things.take(instances);
        for m in shot.movers {
            let at = m.at();
            let radius = m.kind().map_or(1.6, |kind| lists.things.models[kind].radius + 1.);
            if !view.sees_ball(at + Vec3::Y, radius) {
                continue;
            }
            let away = at.length() * far;
            match m.kind() {
                Some(kind) => lists.things.put(kind, away, Detail::Smooth, m.shown(), m.instance()),
                None => lists.figure(m.who(), m.items(), away, Detail::Smooth, m.shown(), m.instance()),
            }
        }
        let [movers, folk] = lists.take(instances);
        Plan { stretches: seen.into_iter().map(|(_, i)| i).collect(), things, movers, folk, trees, fountains }
    }

    /// Puts together what rays may meet in this frame, on a card that traces any.
    fn plan_rays(&mut self, shot: &Shot, lamps: &[[f32; 8]], instances: &mut Vec<Instance>) {
        let Some(rays) = &mut self.screen.rays else { return };
        let eye = shot.camera.at;
        rays.begin();
        self.gpu.queue.write_buffer(&rays.lamps, 0, LampsAlong::new(lamps).bytes());
        for s in &self.stretches {
            if let Some(met) = &s.met {
                rays.put_stretch(met, place([0.; 3], s.z, eye).as_vec3().to_array(), s.is_far());
            }
            for p in &s.chunk.props {
                let at = place(p.at, s.z, eye);
                if at.length() < THINGS_MET {
                    rays.put_thing(p.kind as usize, &thing(p, at));
                }
            }
        }
        for m in shot.movers {
            if let Some(kind) = m.kind().filter(|_| m.at().length() < THINGS_MET) {
                rays.put_thing(kind, m.instance());
            }
        }

        // people have to be posed first. The nearest come first, in case there are too many
        let Some(folk) = &self.folk else { return };
        let staying = self.stretches.iter().flat_map(|s| s.chunk.folk.iter().map(move |p| (p, place(p.at, s.z, eye))));
        let staying = staying.map(|(p, at)| (at.length(), p.who as usize, p.items, someone(p, at)));
        let going = shot.movers.iter().filter(|m| m.kind().is_none());
        let going = going.map(|m| (m.at().length(), m.who(), m.items(), *m.instance()));
        let mut all: Vec<_> = staying.chain(going).filter(|(away, ..)| *away < FOLK_MET).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (away, who, items, it) in all {
            let number = instances.len() as u32;
            instances.push(it);
            rays.put_somebody(folk, who, number, away);
            for i in (0..item::COUNT).filter(|i| items as u8 >> i & 1 == 1) {
                rays.put_somebody(folk, people::FIGURES + i, number, away);
            }
        }
    }

    /// Lamps that are near enough, those of cars last, and how many there are. If rays may meet what they light, some follow that
    /// shine only on what lies outside of the picture.
    fn light_lamps(&self, shot: &Shot, view: &View) -> (Vec<[f32; 8]>, usize) {
        let (eye, env) = (shot.camera.at, shot.env);
        let range = self.quality.lamp_range;
        let mut lamps = Vec::new();
        let mut unseen = Vec::new();
        for s in self.stretches.iter().filter(|s| !s.is_far()) {
            let [min, max] = s.bounds(eye);
            if min.z > range || max.z < -30. {
                continue;
            }
            for l in &s.chunk.lights {
                let at = place(l.at, s.z, eye);
                let away = at.length();
                if away > range || lamps.len() >= self.quality.lamps {
                    continue;
                }
                let glow = brightness(l, shot) * ((range - away) / 60.).min(1.) * s.shown;
                if glow < 0.01 {
                    continue;
                }
                let to = if view.sees_ball(at, f64::from(l.radius)) { &mut lamps } else { &mut unseen };
                to.push(lamp(at, l.radius, l.color, glow * 0.19, l.kind));
            }
        }
        if env.lamp > 0.2 {
            for b in shot.beams.iter().filter(|b| b.at().length_squared() < 1.4e4) {
                if lamps.len() < MOST_LAMPS && view.sees_ball(b.at(), f64::from(b.radius)) {
                    lamps.push(lamp(b.at(), b.radius, b.color, env.lamp * 0.19, b.kind));
                }
            }
        }
        let seen = lamps.len();
        if self.screen.rays.is_some() {
            lamps.extend(unseen.into_iter().take(MOST_LAMPS - seen));
        }
        (lamps, seen)
    }

    /// How many drops or flakes are in the air.
    fn drops(&self, w: &Weather) -> u32 {
        let most = if w.snow > 0.02 {
            9000. * w.snow
        } else if w.rain > 0.02 {
            8000. * w.rain
        } else {
            0.
        };
        (most * self.quality.rain).round() as u32
    }

    fn draw_map(&self, encoder: &mut CommandEncoder, plan: &DepthPlan) {
        let from_above = plan.view == FROM_ABOVE;
        let (label, to) = if from_above {
            ("map of heights", self.screen.height_map())
        } else {
            (["shadow 1", "shadow 2", "shadow 3", "shadow 4"][plan.view - 1], self.screen.shadow_map(plan.view - 1))
        };
        let pass = &mut self.gpu.draw(encoder, label, &[], depths(to));
        self.bind(pass, plan.view);
        let shadows = &self.solids.shadows;
        pass.set_pipeline(if from_above { &self.solids.heights } else { &shadows.city });
        self.draw_stretches(pass, plan.stretches.iter().cloned());
        pass.set_vertex_buffer(1, self.instances.slice(..));
        if !plan.things.is_empty() {
            pass.set_pipeline(&shadows.things);
            self.things.draw_hard(pass, &plan.things);
            pass.set_pipeline(&shadows.leaves);
            self.things.draw_leaves(pass, &plan.things);
        }
        if let Some(folk) = self.folk.as_ref().filter(|_| !plan.folk.is_empty()) {
            pass.set_pipeline(&shadows.folk);
            folk.draw(pass, &plan.folk);
        }
    }

    /// The lawns at street level, each with the place of its stretch and the box around it.
    fn lawns(&self, eye: Vec3) -> impl Iterator<Item = (u32, [Vec3; 2])> {
        (0..).zip(&self.stretches).filter_map(move |(i, s)| Some((i, s.lawn?.map(|p| place(p, s.z, eye)))))
    }

    /// The map of the lawns, with all that lies on them.
    fn draw_lawns(&self, encoder: &mut CommandEncoder, eye: Vec3) {
        let pass = &mut self.grass.map(&self.gpu, encoder);
        self.bind(pass, OVER_LAWNS);
        pass.set_pipeline(&self.solids.lawns);
        let solid = |i: u32| (i, 0..self.stretches[i as usize].chunk.solid);
        self.draw_stretches(pass, self.lawns(eye).map(|(i, _)| solid(i)));
    }

    /// The depth of what was seen before. Stretches that are still appearing have holes, so they cannot hide anything.
    /// `look`: draws from the lists and directly, and counts both.
    fn draw_first(&self, encoder: &mut CommandEncoder, plan: &Plan, look: bool) {
        let pass = &mut self.screen.first(&self.gpu, encoder, look.then_some(self.hidden.counts()));
        self.bind(pass, 0);
        pass.set_pipeline(&self.solids.city_first);
        if look {
            for (count, listed) in [(0, true), (1, false)] {
                pass.begin_occlusion_query(count);
                self.draw_listed(pass, plan, true, listed, 0..PAINTERS);
                pass.end_occlusion_query();
            }
        } else {
            self.draw_listed(pass, plan, true, self.hidden.is_of_use(), 0..PAINTERS);
        }
    }

    /// `look`: draws the city from the lists and counts that, and then once more as usual.
    fn draw_solids(&self, encoder: &mut CommandEncoder, shot: &Shot, plan: &Plan, look: bool) {
        let pass = &mut self.screen.solids(&self.gpu, encoder, look.then_some(self.hidden.counts()));
        self.bind(pass, 0);
        // before the ground, which is not painted where grass hides it
        self.grass.draw(pass);
        if look {
            pass.begin_occlusion_query(2);
            for (who, pipeline) in self.solids.city.iter().enumerate() {
                pass.set_pipeline(pipeline);
                self.draw_listed(pass, plan, true, true, who..who + 1);
            }
            pass.end_occlusion_query();
        }
        for (whole, pipelines) in [(true, &self.solids.city), (false, &self.solids.appearing)] {
            for (who, pipeline) in pipelines.iter().enumerate() {
                pass.set_pipeline(pipeline);
                self.draw_listed(pass, plan, whole, self.hidden.is_of_use(), who..who + 1);
            }
        }

        pass.set_vertex_buffer(1, self.instances.slice(..));
        pass.set_pipeline(&self.solids.things);
        self.things.draw_hard(pass, &plan.things);
        pass.set_pipeline(&self.solids.leaves);
        self.things.draw_leaves(pass, &plan.things);
        pass.set_pipeline(&self.solids.movers);
        self.things.draw(pass, &plan.movers);
        if let Some(folk) = &self.folk {
            pass.set_pipeline(&self.solids.folk);
            folk.draw(pass, &plan.folk);
        }
        if shot.climate.now.rain < 0.3 && shot.env.night < 0.5 {
            pass.set_pipeline(&self.solids.birds);
            pass.draw(0..BIRDS * 6, 0..1);
        }
    }

    /// The groups that all solid things need.
    fn bind(&self, pass: &mut RenderPass, view: usize) {
        pass.set_bind_group(0, &self.base, &[]);
        pass.set_bind_group(1, &self.surfaces, &[]);
        pass.set_bind_group(2, &self.view_group, &[view as u32 * VIEW_SLOT as u32]);
    }

    /// Draws what is on the lists of what can be seen: stretches that are all there, or those that are still appearing.
    /// `listed`: from the lists, otherwise directly.
    fn draw_listed(&self, pass: &mut RenderPass, plan: &Plan, whole: bool, listed: bool, painters: Range<usize>) {
        if listed {
            self.hidden.begin(pass);
        } else {
            pass.set_index_buffer(self.quads.slice(..), IndexFormat::Uint32);
        }
        for (number, &i) in plan.stretches.iter().enumerate() {
            let stretch = &self.stretches[i as usize];
            if (stretch.shown >= 1.) != whole {
                continue;
            }
            pass.set_vertex_buffer(0, stretch.vertices.slice(..));
            pass.set_vertex_buffer(1, self.stretch_data.slice(u64::from(i) * STRETCH_DATA..));
            if let Some(baker) = &self.baked {
                // those without any get other numbers, which nobody looks at
                pass.set_vertex_buffer(2, baker.places(stretch.place).unwrap_or(&stretch.vertices).slice(..));
            }
            for who in painters.clone().filter(|who| !stretch.painted[*who].is_empty()) {
                if listed {
                    self.hidden.draw(pass, number, who);
                } else {
                    let corners = &stretch.painted[who];
                    pass.draw_indexed(corners.start / 4 * 6..corners.end / 4 * 6, 0, 0..1);
                }
            }
        }
    }

    fn draw_stretches(&self, pass: &mut RenderPass, parts: impl Iterator<Item = Part>) {
        pass.set_index_buffer(self.quads.slice(..), IndexFormat::Uint32);
        pass.set_vertex_buffer(1, self.stretch_data.slice(..));
        let mut bound = None;
        for (i, corners) in parts.filter(|(_, corners)| !corners.is_empty()) {
            if bound.replace(i) != Some(i) {
                pass.set_vertex_buffer(0, self.stretches[i as usize].vertices.slice(..));
            }
            pass.draw_indexed(corners.start / 4 * 6..corners.end / 4 * 6, 0, i..i + 1);
        }
    }
}

impl Shot<'_> {
    /// How much farther away everything looks through the lens. Then it needs less detail.
    fn lens(&self) -> f64 {
        self.camera.angle / 0.98
    }
}

/// Things and people that are sorted into lists together.
struct Lists<'a> {
    things: &'a mut Stock,
    folk: Option<&'a mut Stock>,
}

impl Lists<'_> {
    /// Somebody and what they have with them. `items` is a set of bits, and its fraction says how far the umbrella is put away.
    fn figure(&mut self, who: usize, items: f32, away: f64, detail: Detail, shown: f64, it: &Instance) {
        let Some(folk) = &mut self.folk else { return };
        folk.put(who, away, detail, shown, it);
        for i in (0..item::COUNT).filter(|i| items as u8 >> i & 1 == 1) {
            let left = if 1 << i == item::BROLLY { shown * (1. - f64::from(items.fract())) } else { shown };
            folk.put(people::FIGURES + i, away, detail, left, it);
        }
    }

    fn take(&mut self, all: &mut Vec<Instance>) -> [Vec<Batch>; 2] {
        [self.things.take(all), self.folk.as_mut().map_or(Vec::new(), |f| f.take(all))]
    }
}

/// The numbers for something that stands somewhere.
fn thing(p: &crate::builder::Prop, at: Vec3) -> Instance {
    let [x, y, z] = at.as_vec3().to_array();
    let mut i = [0.; 20];
    i[..10].copy_from_slice(&[x, y, z, p.yaw, p.size, p.seed, p.tall, 0., p.light[0], p.light[1]]);
    i[19] = f32::from(lights::PARKED);
    i
}

/// A tree that something falls from, for shaders/petals.wgsl.
fn shedding(p: &crate::builder::Prop, at: Vec3, shown: f64) -> Option<Instance> {
    let sort = petals::sheds(Kind::ALL[p.kind as usize], p.seed).filter(|_| p.light[0] < 0.)?;
    let mut i = thing(p, at);
    (i[7], i[10]) = (sort, shown as f32);
    Some(i)
}

/// Where one stands, for shaders/fountain.wgsl.
fn fountain(at: Vec3, shown: f64) -> Instance {
    let [x, y, z] = at.as_vec3().to_array();
    let mut i = [0.; 20];
    i[..8].copy_from_slice(&[x, y, z, 0., 1., 0.5, 1., shown as f32]);
    i
}

/// The numbers for somebody who stays there.
fn someone(p: &crate::builder::Person, at: Vec3) -> Instance {
    let [x, y, z] = at.as_vec3().to_array();
    let build = 0.96 + 0.07 * (f64::from(p.seed) * 313.).fract();
    let mut i = [0.; 20];
    i[..10].copy_from_slice(&[x, y, z, p.yaw, p.size, p.seed, build as f32, 0., p.light[0], p.light[1]]);
    i[17..].copy_from_slice(&[p.clip, 1., p.look]);
    i
}

fn things_stock(gpu: &Gpu, quads: &Buffer) -> Stock {
    let all = props::build();
    let entries: Vec<_> = Kind::ALL.iter().zip(&all).map(|(kind, levels)| Entry::thing(*kind, levels)).collect();
    Stock::new(gpu, "things", &entries, quads)
}

/// How bright a lamp of the street is just now.
fn brightness(l: &Light, shot: &Shot) -> f64 {
    let env = shot.env;
    match l.kind as i32 {
        1 => env.glow * 0.55 * (0.3 + 0.7 * env.lamp),
        2 => env.lamp * (shot.time * 2.2 + f64::from(l.at[0])).sin().max(0.),
        _ => env.lamp,
    }
}

fn lamp(at: Vec3, radius: f32, color: [f32; 3], glow: f64, kind: f32) -> [f32; 8] {
    let [x, y, z] = at.as_vec3().to_array();
    let [r, g, b] = color.map(|v| (f64::from(v) * glow) as f32);
    [x, y, z, radius, r, g, b, kind]
}

/// 1 as long as it does not snow, and soon 0 when it does.
fn mild(w: &Weather) -> f64 {
    (1. - w.snow / 0.02).max(0.)
}

/// The part of a frame that follows from what is shown alone.
fn frame_of(shot: &Shot, restart: bool) -> Frame {
    let (climate, e) = (shot.climate, shot.env);
    let (w, lightning) = (&climate.now, &climate.lightning);
    let one = |v: f64| v as f32;
    let three = |v: Vec3| v.as_vec3().to_array();
    let snowing = w.snow > 0.02;
    let eye = shot.camera.at;
    let drops = e.over * if snowing { 1.7 } else { 1.5 }
        + e.cloud_shade * 0.4
        + v3(1., 0.7, 0.45) * 0.03 * e.lamp
        + Vec3::splat(lightning.flash * 1.5);
    Frame {
        camera: three(v3(eye.x, eye.y, wrap(eye.z))),
        time: one(modulo(shot.time, LAP)),
        dt: if shot.still { 0. } else { one(shot.dt) },
        near: one(NEAR),
        far: one(FAR),
        cloud_drift: climate.clouds.map(one),
        wind: one(0.4 + w.wind),
        fog: [w.fog, w.fog_height, w.haze, e.scatter].map(one),
        fog_tint: three(e.fog_tint),
        flash: one(lightning.flash),
        flash_dir: three(lightning.from),
        night: one(e.night),
        sun: three(e.sun),
        disc: one(e.disc),
        sun_color: three(e.sun_color),
        stars: one(e.stars),
        moon: three(e.moon),
        cool: one(e.cool * 0.85),
        light: three(e.light),
        cloud_shadow: one((w.cover * 1.5).min(1.) * (1. - w.over) * 0.75),
        light_color: three(e.light_color),
        cover: one(e.cover),
        cloud_light: three(if e.sun.y < -0.05 { e.moon } else { e.sun }),
        cloud_dark: one(w.dark),
        cloud_sun: three(e.cloud_sun),
        wet: one(w.wet),
        cloud_shade: three(e.cloud_shade),
        rain: one(w.rain),
        ground: three(e.ground),
        snow: one(climate.snow),
        ambient: three(e.ambient),
        lamp: one(e.lamp),
        lamp_indoors: three(e.lamp_indoors),
        lit: one(e.lit),
        window_glow: one(e.window_glow),
        glow: one(e.glow),
        shop: one(e.shop),
        adapt: if restart { 1. } else { one((shot.dt * 1.6).min(1.)) },
        night_color: three(e.night_color),
        mie: one(w.mie),
        sun_tint: three(e.sun_tint),
        sun_power: one(e.sun_power),
        overcast: three(e.over),
        over: one(w.over),
        wash: one(e.wash),
        evening: one(e.cool),
        pale: one(e.pale),
        snowing: f32::from(u8::from(snowing)),
        velocity: three(shot.camera.velocity),
        bias: one(e.bias),
        rain_color: three(drops),
        bloom: one(e.bloom * 0.36),
        rain_wind: climate.rain_wind().map(one),
        rain_shift: climate.rain.map(one),
        saturation: one(e.saturation),
        contrast: one(e.contrast),
        shadow_tint: three(e.shadow_tint),
        light_tint: three(e.light_tint),
        birds: three(shot.birds - eye),
        ..bytemuck::Zeroable::zeroed()
    }
}

fn ratio(size: [u32; 2]) -> f64 {
    f64::from(size[0].max(1)) / f64::from(size[1].max(1))
}

/// How large the pictures of a frame are. `size` and `share`: see `Renderer::resize`. `most`: pixels that the finished picture
/// may have.
fn sizes(gpu: &Gpu, size: [u32; 2], share: f64, most: f64) -> Sizes {
    let widest = f64::from(gpu.device.limits().max_texture_dimension_2d);
    let [w, h] = size.map(|v| f64::from(v.max(1)));
    let largest = (most / (w * h)).sqrt().min(widest / w.max(h)).min(1.);
    let share = share.min(largest);
    // an even number of rows and columns, as some pictures are half as large
    let of = |share: f64| [w, h].map(|v| ((v * share) as u32 & !1).max(16));
    // with more than four pixels to fill for each one that is drawn, it would take too long
    Sizes { drawn: of(share), kept: of(largest.min(share * 2.)) }
}

/// Numbers from 0 to 1 that fill the space between evenly.
fn halton(mut i: u64, base: u64) -> f64 {
    let (mut part, mut sum) = (1., 0.);
    while i > 0 {
        part /= base as f64;
        sum += part * (i % base) as f64;
        i /= base;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use hidden::MOST_PIECES;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    /// Solid corners, corners, lights, things, people and routes in the stretches of the test below.
    const STREET: [usize; 6] = [5_953_668, 5_956_228, 3241, 65_848, 5883, 790];
    const SKYLINE: [usize; 6] = [176_236, 176_236, 0, 0, 0, 0];

    /// A few hundred stretches. None has more pieces than there is room for, or numbers that are not finite. How much there is in
    /// them tells whether it is still the same city: one random number more or less changes all that comes after it. Whoever means
    /// to change the city puts in the numbers that the test tells.
    #[test]
    fn stretches_fit_and_stay_the_same() {
        let near = (-120..120).map(Key::Near);
        let far = (-20..20).map(Key::Far);
        for (keys, much) in [(near.collect::<Vec<_>>(), STREET), (far.collect(), SKYLINE)] {
            let next = AtomicUsize::new(0);
            let build = || {
                let mut all = [0; 6];
                while let Some(key) = keys.get(next.fetch_add(1, Relaxed)) {
                    let chunk = key.build();
                    let (_, pieces) = in_pieces(&chunk);
                    assert!(pieces.len() <= MOST_PIECES, "{key:?} has {} pieces", pieces.len());
                    let numbers = chunk.verts.iter().flat_map(|v| v.pos.iter().chain(&v.uv).chain(&v.size));
                    assert!(numbers.chain(&chunk.min).chain(&chunk.max).all(|n| n.is_finite()), "{key:?}");
                    let lists = [chunk.lights.len(), chunk.props.len(), chunk.folk.len(), chunk.ways.len()];
                    let found = [chunk.solid as usize, chunk.verts.len()].into_iter().chain(lists);
                    all.iter_mut().zip(found).for_each(|(sum, n)| *sum += n);
                }
                all
            };
            let threads = std::thread::available_parallelism().map_or(1, usize::from);
            let sums = std::thread::scope(|s| {
                let workers: Vec<_> = (0..threads).map(|_| s.spawn(build)).collect();
                workers.into_iter().map(|w| w.join().unwrap()).collect::<Vec<_>>()
            });
            let found: [usize; 6] = std::array::from_fn(|i| sums.iter().map(|all| all[i]).sum());
            assert_eq!(found, much, "another city");
        }
    }
}
