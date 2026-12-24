//! The city with its light, its camera and the lens: puts together what each frame shows.

use bytemuck::Zeroable;
use indexmap::IndexMap;
use tabletop_gen::city::{View as Spot, DEFAULT_SEED};
use tabletop_gen::world::{Amount, World};
use wgpu::*;

use crate::camera::{Camera, Pose, FAR};
use crate::forest::Detail;
use crate::frame::Frame;
use crate::gpu::*;
use crate::lens::{Canvas, Focus, Lens};
use crate::light::{Hour, Light};
use crate::maps::Maps;
use crate::math::*;
use crate::shade::Shades;
use crate::sky::Sky;
use crate::stage::{Looks, Part, Stage, View};

/// How much detail there is.
#[derive(Clone, Copy, Debug)]
pub struct Quality {
    /// pixels along a tile of the material maps
    pub maps: u32,
    /// samples to the pixel: 1 or 4
    pub samples: u32,
    /// pixels along the shadow maps: of what is in view, and of the whole city
    pub shade: [u32; 2],
    /// size of the picture of the clouds, and in how many strips it is traced
    pub sky: [u32; 2],
    pub strips: u32,
    pub much: Amount,
    /// how far apart the samples for the blur lie
    pub blur_step: f64,
    /// more than these are not drawn
    pub most_pixels: f64,
}
impl Quality {
    pub const LARGE: Quality = Quality {
        maps: 512,
        samples: 4,
        shade: [4096; 2],
        sky: [6144, 1280],
        strips: 32,
        much: Amount { trees: 1.0, cars: 1.0, people: 1.0, card: 1.0 },
        blur_step: 1.0,
        most_pixels: 2.6e6,
    };
    /// For phones.
    pub const SMALL: Quality = Quality {
        maps: 256,
        shade: [2048; 2],
        sky: [3072, 768],
        much: Amount { trees: 0.6, cars: 0.6, people: 0.5, card: 1.6 },
        blur_step: 1.3,
        most_pixels: 1.1e6,
        ..Quality::LARGE
    };
}

/// Paper or realistic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Paper,
    Real,
}
impl Style {
    fn value(self) -> f64 {
        f64::from(u8::from(self == Style::Real))
    }
}

/// The new look spreads in a circle from here.
struct Wipe {
    x: f64,
    z: f64,
    age: f64,
    /// the mixture of looks when it began
    from: f64,
    to: f64,
}
/// The light changes from one to the other.
struct Fade {
    from: Light,
    to: Light,
    age: f64,
}

/// Trees whose radius is less than this many pixels show their simplest shape.
const TREE_PIXELS: f64 = 3.0;

/// One camera's matrix lies in each slot: for the picture, both shadow maps, and the sky.
const EYES: usize = 4;
const DOME: usize = 3;
/// After so many seconds the clock of the shaders starts again, long before it gets coarse. All that they move fits into
/// it a whole number of times, so nobody sees it.
const LOOP: f64 = 10_000.0;

pub struct Scene {
    pub gpu: Gpu,
    quality: Quality,
    pub world: World,
    /// the places for the camera that this city offers
    pub views: IndexMap<String, Spot>,
    pub camera: Camera,
    /// strength of the blur; 13 is usual
    pub blur: f64,
    /// 0 the finished picture, 1 colours, 2 relief, 3 reflectivity
    pub map: u32,

    time: f64,
    style: Style,
    hour: Hour,
    /// 0 paper to 1 realistic, for all that cannot be split by the circle
    look: f64,
    wipe: Option<Wipe>,
    /// the light that was reached last, and what is on the way to another
    light: Light,
    settled: Light,
    tracing: Option<(Light, Light)>,
    fade: Option<Fade>,

    frame: Frame,
    frame_buffer: Buffer,
    eyes: Buffer,
    frame_layout: BindGroupLayout,
    eye_groups: Vec<BindGroup>,
    around_layout: BindGroupLayout,
    around: BindGroup,
    /// of these, what the sky alone needs
    clouds_layout: BindGroupLayout,
    clouds: BindGroup,
    samplers: [Sampler; 5],
    maps: Maps,
    sky: Sky,
    shades: Shades,
    ground_maps: GroundMaps,
    stage: Stage,
    picture: Looks,
    shadows: Looks,
    dome: RenderPipeline,
    mirror: RenderPipeline,
    lens: Lens,
    canvas: Option<Canvas>,
    /// the mirrored sky must be drawn anew
    sky_due: bool,
}

/// Pictures of the plan: heights, shore, light of the street lamps.
struct GroundMaps {
    heights: TextureView,
    shore: TextureView,
    lamps: TextureView,
}
impl Drop for GroundMaps {
    fn drop(&mut self) {
        for v in [&self.heights, &self.shore, &self.lamps] {
            v.texture().destroy();
        }
    }
}
impl GroundMaps {
    fn new(gpu: &Gpu, world: &World) -> Self {
        let (h, l) = (&world.heights, &world.lamps);
        let shore = tabletop_gen::land::shore_map(&world.cx);
        // a single point where there is nothing
        let picture = |label, size: [usize; 2], format, data: &[u8]| {
            let [w, h] = size.map(|s| s.max(1) as u32);
            let full = (w * h * format_size(format)) as usize;
            if data.len() == full {
                gpu.image(label, [w, h], format, data)
            } else {
                gpu.image(label, [1, 1], format, &[0; 8][..format_size(format) as usize])
            }
        };
        Self {
            heights: picture("heights", [h.n; 2], TextureFormat::Rgba16Float, bytemuck::cast_slice(&h.half)),
            shore: picture("shore", [shore.nx, shore.nz], TextureFormat::Rg16Float, bytemuck::cast_slice(&shore.data)),
            lamps: picture("lamps", [l.size; 2], TextureFormat::R8Unorm, &l.data),
        }
    }
}
fn format_size(format: TextureFormat) -> u32 {
    format.block_copy_size(None).unwrap_or(4)
}

impl Scene {
    /// `format` is that of the pictures it will paint on.
    pub fn new(gpu: Gpu, format: TextureFormat, mut world: World, quality: Quality) -> Self {
        // the largest pictures are wider than some devices allow
        let most = gpu.device.limits().max_texture_dimension_2d;
        let [shade, sky] = [quality.shade, quality.sky].map(|size| size.map(|s| s.min(most)));
        let quality = Quality { shade, sky, ..quality };
        let maps = Maps::paint(&gpu, quality.maps);
        let sky = Sky::new(&gpu, &maps.noise, quality.sky, quality.strips);
        let lens = Lens::new(&gpu, format, quality.samples);

        let stages = ShaderStages::VERTEX_FRAGMENT;
        let frame_layout = gpu.layout("frame", stages, &[Kind::Uniform, Kind::Uniform, Kind::List]);
        let frame_buffer = gpu.buffer("frame", BufferUsages::UNIFORM, size_of::<Frame>() as u64);
        let eyes = gpu.buffer("eyes", BufferUsages::UNIFORM, SLOT * EYES as u64);
        let stage = Stage::new(&gpu, &mut world);
        let eye_groups = eye_groups(&gpu, &frame_layout, &frame_buffer, &eyes, &stage);

        // in the order of the shaders: sky, around, surface
        let kinds = [
            Kind::Sampler,
            Kind::Texture,
            Kind::Texture,
            Kind::Sampler,
            Kind::Sampler,
            Kind::Compare,
            Kind::Volume,
            Kind::Depth,
            Kind::Depth,
            Kind::Texture,
            Kind::Texture,
            Kind::Texture,
            Kind::Sampler,
            Kind::Layers,
            Kind::Layers,
            Kind::Layers,
            Kind::Texture,
        ];
        let around_layout = gpu.layout("around", ShaderStages::FRAGMENT, &kinds);
        let clouds_layout = gpu.layout("clouds", ShaderStages::FRAGMENT, &kinds[..3]);
        let samplers = [
            gpu.sampler("sky", [true, false], true, 1),
            gpu.sampler("tiled", [true; 2], false, 1),
            gpu.sampler("smooth", [false; 2], false, 1),
            gpu.device.create_sampler(&SamplerDescriptor {
                label: Some("shade"),
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                compare: Some(CompareFunction::LessEqual),
                ..Default::default()
            }),
            gpu.sampler("maps", [true; 2], true, 8),
        ];
        let shades = Shades::new(&gpu, quality.shade);
        let ground_maps = GroundMaps::new(&gpu, &world);
        let around = around(&gpu, &around_layout, &samplers, &maps, &sky, &shades.views, &ground_maps);
        let clouds = clouds(&gpu, &clouds_layout, &samplers[0], &sky);

        let parts = [
            include_str!("shaders/frame.wgsl"),
            include_str!("shaders/sky.wgsl"),
            include_str!("shaders/dome.wgsl"),
        ];
        let module = gpu.module("sky", &parts);
        let look = Look {
            label: "sky",
            module: &module,
            vertex: "vs",
            fragment: Some("fs"),
            layouts: &[&frame_layout, &around_layout],
            buffers: &[],
            targets: &[COLOUR],
            depth: Some(Hides::Never),
            closed: false,
            samples: quality.samples,
        };
        let dome = gpu.pipeline(&look);
        let mirrored = Look { label: "mirrored sky", vertex: "vs_mirrored", fragment: Some("fs_mirrored"), ..look };
        let layouts = &[&frame_layout, &clouds_layout];
        let mirror = gpu.pipeline(&Look { layouts, depth: None, samples: 1, ..mirrored });

        let light = light_of(&world, Hour::Day);
        let mut scene = Self {
            stage,
            picture: Looks::picture(&gpu, &frame_layout, &around_layout, quality.samples),
            shadows: Looks::shadows(&gpu, &frame_layout),
            quality,
            views: IndexMap::new(),
            camera: Camera::new(Pose::default()),
            world,
            blur: 13.0,
            map: 0,
            time: 0.0,
            style: Style::Paper,
            hour: Hour::Day,
            look: 0.0,
            wipe: None,
            light,
            settled: light,
            tracing: None,
            fade: None,
            frame: Frame::zeroed(),
            frame_buffer,
            eyes,
            frame_layout,
            eye_groups,
            around_layout,
            around,
            clouds_layout,
            clouds,
            samplers,
            maps,
            sky,
            shades,
            ground_maps,
            dome,
            mirror,
            lens,
            canvas: None,
            sky_due: true,
            gpu,
        };
        scene.sky.begin(&scene.gpu, &light);
        scene.settle_in();
        scene.camera.stand_at(Pose::of(&scene.views["overview"]));
        scene
    }

    /// What depends on the city alone.
    fn settle_in(&mut self) {
        let (city, facts) = (&self.world.city, &self.world.cx.facts);
        let (h, f) = (&self.world.heights, &mut self.frame);
        let single = |v: [f64; 4]| v.map(|v| v as f32);
        f.sea = city.sea as f32;
        f.heights = single([h.x0, h.z0, 1.0 / h.side, 1.0 / h.side]);
        let card = facts.card * self.quality.much.card;
        f.relief = single([card, facts.snow, facts.pine_tone, facts.crags]);
        let d = &self.world.cx.d;
        f.has_shore = u32::from(self.world.cx.land.is_some());
        if f.has_shore > 0 {
            let w = d.nx as f64 * d.cell;
            f.shore = single([d.x0 - d.cell / 2.0, d.z0 - d.cell / 2.0, 1.0 / w, 1.0 / w]);
        }
        self.views = views(&self.world);
        self.camera.farthest = self.views["overview"].dist * 1.3;
        self.shades.outdate();
    }
    /// Comes into view from a little further away.
    pub fn enter(&mut self) {
        let mut to = Pose::of(&self.views["overview"]);
        to.d *= self.camera.entrance();
        self.camera.stand_at(to);
        if !self.camera.calm {
            self.camera.now = Pose { az: to.az + 0.32, el: to.el + 0.30, d: to.d * 1.45, ..to };
        }
    }
    /// Shows another city and flies to where it is best seen.
    pub fn show(&mut self, world: World) {
        let moved = world.city.place != self.world.city.place;
        self.world = world;
        self.stage = Stage::new(&self.gpu, &mut self.world);
        self.eye_groups =
            eye_groups(&self.gpu, &self.frame_layout, &self.frame_buffer, &self.eyes, &self.stage);
        self.ground_maps = GroundMaps::new(&self.gpu, &self.world);
        self.bind_around();
        self.settle_in();
        // some places have a sun of their own
        let light = light_of(&self.world, self.hour);
        if self.tracing.is_some() || length(sub(normal(self.settled.sun), normal(light.sun))) > 1e-3 {
            self.trace(self.settled);
        }
        let v = &self.views["overview"];
        if moved {
            let at = Pose { az: v.az + 0.34, el: (v.el + 0.24).min(1.1), d: v.dist * 1.3, ..Pose::of(v) };
            self.camera.stand_at(at);
        }
        self.camera.fly(v, if moved { 3.2 } else { 2.2 });
    }
    /// How many there are: buildings, trees, vehicles, people.
    pub fn counts(&self) -> [u32; 4] {
        let w = &self.world;
        let trees = w.groves.iter().map(|g| g.list.len()).sum();
        [w.city.tops.len(), trees, w.traffic.vehicles.len() + w.furniture.parked, w.people.figures].map(|n| n as u32)
    }
    fn bind_around(&mut self) {
        self.around = around(
            &self.gpu,
            &self.around_layout,
            &self.samplers,
            &self.maps,
            &self.sky,
            &self.shades.views,
            &self.ground_maps,
        );
        self.clouds = clouds(&self.gpu, &self.clouds_layout, &self.samplers[0], &self.sky);
    }

    /// Prepares for pictures of this size.
    pub fn resize(&mut self, size: [u32; 2]) {
        let size = size.map(|s| s.max(2));
        if self.canvas.as_ref().is_none_or(|c| c.size != size) {
            // the old one goes first: both at once may be too much for a phone
            self.canvas = None;
            self.canvas = Some(self.lens.canvas(&self.gpu, size, &self.maps.noise));
            self.camera.set_aspect(f64::from(size[0]) / f64::from(size[1]));
        }
    }

    /// Seconds that have passed in the city.
    pub fn time(&self) -> f64 {
        self.time
    }
    /// Puts the clock back to 0: trains, boats and clouds are again where they began.
    pub fn rewind(&mut self) {
        self.time = 0.0;
    }
    pub fn style(&self) -> Style {
        self.style
    }
    pub fn hour(&self) -> Hour {
        self.hour
    }
    /// Changes the look, in a circle that spreads from the spot in view.
    pub fn set_style(&mut self, style: Style, at_once: bool) {
        if at_once {
            self.style = style;
            self.look = style.value();
            self.wipe = None;
            self.sky_due = true;
            // the ground is another one, too
            self.shades.outdate();
            return;
        }
        if style == self.style {
            return;
        }
        let [x, _, z] = self.camera.pick.unwrap_or(self.camera.goal.t);
        self.style = style;
        self.wipe = Some(Wipe { x, z, age: 0.0, from: self.look, to: style.value() });
    }
    /// Changes the light; the clouds for it are traced first.
    pub fn set_hour(&mut self, hour: Hour) {
        if hour != self.hour {
            self.hour = hour;
            self.trace(self.settled);
        }
    }
    /// The light with which the scene begins.
    pub fn begin_at(&mut self, hour: Hour) {
        self.hour = hour;
        self.light = light_of(&self.world, hour);
        self.settled = self.light;
        (self.tracing, self.fade) = (None, None);
        self.sky.begin(&self.gpu, &self.light);
    }
    fn trace(&mut self, from: Light) {
        let to = light_of(&self.world, self.hour);
        self.sky.begin(&self.gpu, &to);
        self.tracing = Some((from, to));
    }

    /// Traces a part of the first clouds; returns how much of them is there, from 0 to 1. Call it until it is 1.
    pub fn load(&mut self) -> f64 {
        let mut encoder = self.gpu.encoder("load");
        let share = self.sky.advance(&self.gpu, &mut encoder);
        self.gpu.submit(encoder);
        if share >= 1.0 {
            self.frame.cloud_mix = 1.0;
            self.bind_around();
            self.sky_due = true;
        }
        share
    }
    /// The clouds for another light are on their way: frames take longer than usual.
    pub fn tracing(&self) -> bool {
        self.tracing.is_some()
    }

    /// Lets `dt` seconds pass and paints the city on `target`, which must have the size given to `resize`.
    pub fn frame(&mut self, target: &TextureView, dt: f64) {
        if self.canvas.is_none() {
            return;
        }
        let mut encoder = self.gpu.encoder("frame");
        self.time += dt;
        let sun = normal(self.light.sun);
        let day = 1.0 - self.light.night;
        self.camera.step(&self.world, &self.views, dt, self.time, sun, day);
        self.change_look(dt);
        self.change_light(dt, &mut encoder);
        self.live(dt);
        self.paint(target, &mut encoder, dt);
        self.gpu.submit(encoder);
    }

    fn change_look(&mut self, dt: f64) {
        let f = &mut self.frame;
        let Some(w) = &mut self.wipe else {
            f.wipe = [0.0, 0.0, 1e6, 0.0];
            (f.look_out, f.look_in) = (self.look as f32, self.look as f32);
            return;
        };
        w.age += dt;
        let k = clamp(w.age / 2.6, 0.0, 1.0);
        let radius = 40.0 + 5200.0 * k.powf(2.4);
        f.wipe = [w.x, w.z, radius, 1.0 - smooth(0.7, 1.0, k)].map(|v| v as f32);
        (f.look_out, f.look_in) = ((1.0 - w.to) as f32, w.to as f32);
        self.look = lerp(w.from, w.to, smooth(0.12, 0.8, k));
        self.sky_due = true;
        if k >= 1.0 {
            self.look = w.to;
            f.wipe = [0.0, 0.0, 1e6, 0.0];
            (f.look_out, f.look_in) = (self.look as f32, self.look as f32);
            self.wipe = None;
            self.shades.outdate();
        }
    }
    fn change_light(&mut self, dt: f64, encoder: &mut CommandEncoder) {
        // the old clouds are needed until the last change is over
        if self.fade.is_none() {
            if let Some((from, to)) = self.tracing {
                if self.sky.advance(&self.gpu, encoder) >= 1.0 {
                    self.tracing = None;
                    self.settled = to;
                    self.fade = Some(Fade { from, to, age: -dt });
                    self.bind_around();
                }
            }
        }
        if let Some(fade) = &mut self.fade {
            fade.age += dt;
            let k = if self.camera.calm { 1.0 } else { clamp(fade.age / 2.2, 0.0, 1.0) };
            let e = smooth(0.0, 1.0, k);
            self.frame.cloud_mix = e as f32;
            self.light = fade.from.toward(&fade.to, e);
            self.sky_due = true;
            if k >= 1.0 {
                self.fade = None;
            }
        }
    }
    /// Lets everything in the city move on.
    fn live(&mut self, dt: f64) {
        let w = &mut self.world;
        let eye = self.camera.shot.eye();
        w.traffic.step(&w.net, dt);
        w.cars.update(&w.net, &w.traffic, &eye);
        w.people.update(&w.net, &w.ways, &mut w.traffic, &eye, dt);
        w.furniture.update(&w.net, &w.traffic, &eye);
        w.leaves.update(&eye);
        w.actors.update(&w.city, &w.cx, self.time);
        self.stage.update(&self.gpu, w);
    }

    fn paint(&mut self, target: &TextureView, encoder: &mut CommandEncoder, dt: f64) {
        let Some(canvas) = &self.canvas else { return };
        let (gpu, camera) = (&self.gpu, &self.camera);
        let shot = camera.shot;
        let day = 1.0 - self.light.night;
        let sun = normal(self.light.sun);

        // the maps of shadows: one follows the camera, one covers the whole city
        let [x, _, z] = camera.now.t;
        let ahead = camera.now.d * 0.22 * if shot.close > 0.0 { shot.el.cos() } else { 1.0 };
        let (x, z) = (x - shot.az.sin() * ahead, z - shot.az.cos() * ahead);
        let half = clamp(camera.now.d * 0.72, 125.0, 1250.0);
        self.shades.aim(sun, [x, z], half, self.fade.is_some());
        let [near, far] = self.shades.shown;

        let f = &mut self.frame;
        f.set_light(&self.light);
        f.near_shade = near.lookup.single();
        f.far_shade = far.lookup.single();
        f.shade_step = [(near.grain * 1.3).max(0.12) as f32, (far.grain * 1.4) as f32];
        let size = self.quality.shade.map(f64::from);
        let spread = clamp(0.55 / (near.grain * size[0]), 1.1 / size[0], 3.0 / size[0]);
        f.shade_spread = [spread as f32, (1.1 / size[1]) as f32];
        f.eye = shot.stand.p.map(|v| v as f32);
        let time = (self.time % LOOP) as f32;
        f.time = time;
        f.drift = (self.time * 0.00006).fract() as f32;
        let air = self.world.cx.facts.air;
        f.haze = [air[0].max(camera.now.d * 1.55) as f32, air[1] as f32];
        f.sky_look = self.look as f32;
        f.close = (shot.close * (0.4 + 0.6 * day)) as f32;
        f.relief_reach = 520.0;
        f.map = self.map;
        f.boats = self.world.actors.boats;
        gpu.write(&self.frame_buffer, std::slice::from_ref(f));

        let eyes = [shot.clip, near.clip, far.clip, ways(&shot.stand, shot.spread)];
        let mut slots = [0u8; SLOT as usize * EYES];
        for (slot, m) in slots.chunks_exact_mut(SLOT as usize).zip(&eyes) {
            slot[..64].copy_from_slice(bytemuck::bytes_of(&m.single()));
        }
        gpu.write(&self.eyes, &slots);

        if self.sky_due {
            self.sky.mirror(gpu, encoder, &self.mirror, [&self.eye_groups[DOME], &self.clouds]);
            self.sky_due = false;
        }
        let view = View {
            part: Part::Picture,
            seen: Sides::of(&shot.clip),
            eye: shot.stand.p,
            paper: self.look < 0.999 || self.wipe.is_some(),
            real: self.look > 0.001 || self.wipe.is_some(),
        };
        // the size of a pixel, seen from the eye
        let pixel = 2.0 * shot.spread[1] / f64::from(canvas.size[1]);
        let detail = Detail { eye: shot.stand.p, fine: 820.0, small: TREE_PIXELS * pixel };
        let clock = [self.time, dt];
        self.shades.draw(gpu, encoder, &self.stage, &self.shadows, &self.eye_groups[1..], &view, &detail, clock);
        self.stage.forest.pick(gpu, encoder, Part::Picture, &view.seen, &detail);

        let colour = match &canvas.samples {
            Some(samples) => paint(samples, Some(&canvas.colour)),
            None => paint(&canvas.colour, None),
        };
        let mut pass = gpu.draw(encoder, "city", &[Some(colour)], Some(depths(&canvas.depth)));
        pass.set_bind_group(0, &self.eye_groups[0], &[]);
        pass.set_bind_group(1, &self.around, &[]);
        self.stage.draw(&mut pass, &self.picture, &view);
        pass.set_pipeline(&self.dome);
        pass.set_bind_group(0, &self.eye_groups[DOME], &[]);
        pass.draw(0..3, 0..1);
        drop(pass);

        // the lens
        let blur = self.blur * f64::from(canvas.size[1]) / 1080.0;
        let mixed = |v: [f64; 2]| lerp(v[0], v[1], self.look) as f32;
        let single = |v: f64| v as f32;
        let focus = Focus {
            to_world: shot.stand.outward().single(),
            spread: shot.spread.map(single),
            near: single(shot.near),
            far: single(FAR),
            sky: single(shot.near * FAR / (FAR - 0.99999 * (FAR - shot.near))),
            reach: single(clamp(camera.now.d * 0.05, 3.0, 13.0)),
            focus: single(shot.focus),
            band: single(shot.band),
            blur: single(blur),
            max_blur: single((blur * 0.5 * 1.25).max(0.01)),
            step: single(self.quality.blur_step),
            threshold: single(self.light.threshold),
            bloom: mixed(self.light.bloom),
            exposure: mixed(self.light.exposure) * single(shot.lift),
            saturation: mixed(self.light.saturation),
            time,
            map: self.map,
            _pad: [0; 3],
        };
        self.lens.run(gpu, encoder, canvas, &focus, target);
    }
}

/// From corners of the picture to directions.
fn ways(stand: &Stand, spread: [f64; 2]) -> Mat {
    let col = |v: P3, k: f64, w: f64| [v[0] * k, v[1] * k, v[2] * k, w];
    Mat([col(stand.x, spread[0], 0.0), col(stand.y, -spread[1], 0.0), [0.0; 4], col(stand.z, -1.0, 1.0)])
}

/// The light of an hour in this place.
fn light_of(world: &World, hour: Hour) -> Light {
    let mut light = *hour.light();
    if let Some(suns) = world.cx.facts.suns {
        match hour {
            Hour::Day => light.sun = suns[0],
            Hour::Golden => light.sun = suns[1],
            Hour::Night => {}
        }
    }
    light.sun = normal(light.sun);
    light
}

/// The views in the order in which they are offered.
fn views(world: &World) -> IndexMap<String, Spot> {
    let city = &world.city;
    let mut all = IndexMap::new();
    let river = world.cx.river.as_ref();
    let overview = match river {
        Some(r) => {
            let usual = city.seed == DEFAULT_SEED;
            let x = if usual { 40.0 } else { (r.river.f(-250.0, 0.0) + r.river.f(300.0, 0.0)) / 2.0 };
            let az = if usual { -0.27 } else { clamp((r.river.f(850.0, 0.0) - x).atan2(1100.0), -0.5, 0.5) };
            Spot { label: "Overview".into(), target: [x, 10.0, -200.0], az, el: 0.225, dist: 1240.0, was: None }
        }
        None => Spot { label: "Overview".into(), ..world.cx.facts.view.clone() },
    };
    all.insert("overview".to_owned(), overview);
    all.extend(world.scenes.iter().map(|(k, v)| (k.clone(), v.clone())));
    if river.is_some() {
        for k in ["river", "downtown", "bridge", "wheel", "tower", "dome", "stadium", "station", "park"] {
            all.extend(city.views.get(k).map(|v| (k.to_owned(), v.clone())));
        }
    } else {
        all.extend(city.views.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    let dist = if river.is_some() { 1150.0 } else { 1400.0 };
    let above = Spot { label: "Straight down".into(), target: [0.0, 0.0, -300.0], az: 0.0, el: 1.42, dist, was: None };
    all.insert("above".to_owned(), above);
    all
}

/// Binds what every pass knows: the frame, one of the cameras, and where the trees stand.
fn eye_groups(gpu: &Gpu, layout: &BindGroupLayout, frame: &Buffer, eyes: &Buffer, stage: &Stage) -> Vec<BindGroup> {
    let group = |i: usize| {
        let eye = part(eyes, i as u64 * SLOT, 64);
        gpu.bind("frame", layout, &[frame.as_entire_binding(), eye, stage.forest.places.as_entire_binding()])
    };
    (0..EYES).map(group).collect()
}
/// Binds what the sky looks up.
fn clouds(gpu: &Gpu, layout: &BindGroupLayout, sampler: &Sampler, sky: &Sky) -> BindGroup {
    let [old, new] = sky.clouds().map(BindingResource::TextureView);
    gpu.bind("clouds", layout, &[BindingResource::Sampler(sampler), old, new])
}
/// Binds everything that surfaces and sky look up.
fn around(
    gpu: &Gpu,
    layout: &BindGroupLayout,
    samplers: &[Sampler; 5],
    maps: &Maps,
    sky: &Sky,
    shade_views: &[TextureView; 2],
    ground: &GroundMaps,
) -> BindGroup {
    let [s_sky, s_tiled, s_smooth, s_shade, s_maps] = samplers.each_ref().map(BindingResource::Sampler);
    let view = BindingResource::TextureView;
    let [old, new] = sky.clouds().map(view);
    let resources = [
        s_sky,
        old,
        new,
        s_tiled,
        s_smooth,
        s_shade,
        view(&maps.noise),
        view(&shade_views[0]),
        view(&shade_views[1]),
        view(&sky.mirrored),
        view(&ground.heights),
        view(&ground.shore),
        s_maps,
        view(&maps.colour),
        view(&maps.finish),
        view(&maps.relief),
        view(&ground.lamps),
    ];
    gpu.bind("around", layout, &resources)
}
