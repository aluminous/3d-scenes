//! The city with its light, its camera and the lens: puts together what each frame shows.

use bytemuck::Zeroable;
use indexmap::IndexMap;
use tabletop_gen::city::View as Spot;
use tabletop_gen::people::People;
use tabletop_gen::traffic::Traffic;
use tabletop_gen::world::{Amount, World};
use wgpu::*;

use crate::baked::{self, Baker};
use crate::bindings::{Around, Bindings, EYES};
use crate::camera::{Camera, Pose, Shot, FAR};
use crate::finder::Finder;
use crate::forest::Detail;
use crate::frame::Frame;
use crate::gpu::*;
use crate::lens::{Canvas, Focus, Lens};
use crate::light::Hour;
use crate::maps::Maps;
use crate::math::*;
use crate::mood::Mood;
pub use crate::mood::Style;
use crate::plan::Plan;
use crate::rays::Traced;
use crate::series::Series;
use crate::shade::Shades;
use crate::sky::{Dome, Sky};
use crate::stage::{Looks, Paces, Part, Stage, View};
use crate::views::views;

/// How much detail there is.
#[derive(Clone, Copy, Debug)]
pub struct Quality {
    /// pixels along a tile of the material maps, and how often they are looked up where a surface is seen from the side
    pub maps: u32,
    pub slant: u16,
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
    /// what is found out with rays, if the graphics card can trace them
    pub traced: Traced,
    /// how much goes into light that is baked
    pub baked: baked::Effort,
    /// whether Qualcomm's GSR 2 fills in what is not drawn, see `Scene::resize_from`. There is one sample to the pixel then
    pub gsr2: bool,
    /// and whether Apple's MetalFX does so in its place, where it can
    pub metalfx: bool,
}
impl Quality {
    pub const LARGE: Quality = Quality {
        maps: 512,
        slant: 8,
        samples: 4,
        shade: [4096; 2],
        sky: [6144, 1280],
        strips: 32,
        much: Amount { trees: 1.0, cars: 1.0, people: 1.0, card: 1.0 },
        blur_step: 1.0,
        traced: Traced::ALL,
        baked: baked::Effort { pages: 4, texels: 8192 },
        gsr2: false,
        metalfx: false,
    };
    /// For phones.
    pub const SMALL: Quality = Quality {
        maps: 256,
        slant: 4,
        shade: [2048; 2],
        sky: [3072, 768],
        much: Amount { trees: 0.6, cars: 0.6, people: 0.5, card: 1.6 },
        blur_step: 1.3,
        traced: Traced::NONE,
        baked: baked::Effort { pages: 2, texels: 2048 },
        ..Quality::LARGE
    };
}

/// How much more bright spots count in the blur at night.
const SPARKLE: f64 = 4.0;
/// Trees whose radius is less than this many pixels show their simplest shape.
const TREE_PIXELS: f64 = 3.0;

/// The cameras: for the picture, for both shadow maps (1 and 2), and for the sky.
const PICTURE: usize = 0;
const DOME: usize = EYES - 1;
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
    /// traffic, people, ships and clouds stand still; the camera can still be moved
    pub paused: bool,

    time: f64,
    mood: Mood,
    frame: Frame,
    bindings: Bindings,
    maps: Maps,
    sky: Sky,
    dome: Dome,
    shades: Shades,
    plan: Plan,
    stage: Stage,
    picture: Looks,
    shadows: Looks,
    /// only for GSR 2
    paces: Option<Paces>,
    /// where rays are traced
    finder: Option<Finder>,
    /// or where they have been traced once and for all
    baker: Option<Baker>,
    lens: Lens,
    canvas: Option<Canvas>,
    series: Series,
    /// the mirrored sky must be drawn anew
    sky_due: bool,
}

/// How things stand in a city: what another scene of the same city needs to go on from there.
pub struct Moment {
    camera: Camera,
    time: f64,
    much: Amount,
    traffic: Traffic,
    people: People,
}

impl Scene {
    /// `format` is that of the pictures it will paint on.
    pub fn new(gpu: Gpu, format: TextureFormat, mut world: World, quality: Quality) -> Self {
        // the largest pictures are wider than some devices allow
        let most = gpu.device.limits().max_texture_dimension_2d;
        let [shade, sky] = [quality.shade, quality.sky].map(|size| size.map(|s| s.min(most)));
        let traced = if gpu.traces() { quality.traced } else { Traced::NONE };
        let samples = if quality.gsr2 { 1 } else { quality.samples };
        let quality = Quality { shade, sky, traced, samples, ..quality };
        let maps = Maps::paint(&gpu, quality.maps);
        let sky = Sky::new(&gpu, &maps.noise, quality.sky, quality.strips);
        let lens = Lens::new(&gpu, format, samples, quality.gsr2, quality.metalfx);

        let shades = Shades::new(&gpu, quality.shade);
        let plan = Plan::new(&gpu, &world);
        let stage = Stage::new(&gpu, &mut world, traced, quality.baked, quality.gsr2);
        let around = Around { maps: &maps, sky: &sky, shades: &shades, plan: &plan };
        let bindings = Bindings::new(&gpu, &stage, around, quality.slant);
        let light = Hour::Day.light_of(&world);
        let [frame, around] = [&bindings.frame_layout, &bindings.around_layout];
        let rays = stage.rays.as_ref().map(|r| [frame, around, &r.layout]);
        let finder = rays.filter(|_| traced.seeks()).map(|layouts| Finder::new(&gpu, layouts, traced));
        let baker = rays.filter(|_| traced.bakes()).map(|layouts| Baker::new(&gpu, layouts, quality.baked));
        let found = finder.as_ref().map(|f| &f.found_layout).or(baker.as_ref().map(|b| &b.known_layout));
        let layouts: Vec<_> = [frame, around].into_iter().chain(found).collect();
        let mut scene = Self {
            picture: Looks::picture(&gpu, &layouts, quality.samples, traced),
            shadows: Looks::shadows(&gpu, &bindings.frame_layout),
            paces: quality.gsr2.then(|| Paces::new(&gpu, &bindings.frame_layout)),
            dome: Dome::new(&gpu, &bindings, quality.samples),
            quality,
            views: IndexMap::new(),
            camera: Camera::new(Pose::default()),
            world,
            blur: 13.0,
            map: 0,
            paused: false,
            time: 0.0,
            mood: Mood::new(light),
            frame: Frame::zeroed(),
            bindings,
            maps,
            sky,
            shades,
            plan,
            stage,
            finder,
            baker,
            lens,
            canvas: None,
            series: Series::default(),
            sky_due: true,
            gpu,
        };
        scene.sky.begin(&scene.gpu, &light);
        scene.settle_in();
        scene.camera.stand_at(Pose::of(&scene.views["overview"]));
        scene
    }

    pub fn leave(self) -> Moment {
        let Self { camera, time, quality, world: World { traffic, people, .. }, .. } = self;
        Moment { camera, time, much: quality.much, traffic, people }
    }
    /// Goes on from there. It must be the same city.
    pub fn go_on(&mut self, from: Moment) {
        (self.camera, self.time) = (from.camera, from.time);
        // if there are more or fewer of them now, they begin anew
        if from.much == self.quality.much {
            (self.world.traffic, self.world.people) = (from.traffic, from.people);
        }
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
        if let (Some(baker), Some(tiles)) = (&mut self.baker, &self.stage.tiles) {
            baker.settle_in(&self.gpu, &self.bindings.frame_layout, &self.stage.forest.places, tiles);
        }
        self.views = views(&self.world);
        self.camera.farthest = self.views["overview"].dist * 1.3;
        self.outdate();
    }
    /// Shadows and light from all sides are not what they were.
    fn outdate(&mut self) {
        self.shades.outdate();
        self.finder.iter_mut().for_each(Finder::forget);
        self.series.forget();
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
        let Quality { traced, baked, gsr2, .. } = self.quality;
        self.stage = Stage::new(&self.gpu, &mut self.world, traced, baked, gsr2);
        self.bindings.settle(&self.gpu, &self.stage);
        self.plan = Plan::new(&self.gpu, &self.world);
        self.look_round();
        self.settle_in();
        // some places have a sun of their own
        let light = self.hour().light_of(&self.world);
        if self.tracing() || length(sub(self.mood.settled.sun, light.sun)) > 1e-3 {
            self.expect(self.hour());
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
    /// Lets the shaders see new pictures of sky or plan.
    fn look_round(&mut self) {
        let around = Around { maps: &self.maps, sky: &self.sky, shades: &self.shades, plan: &self.plan };
        self.bindings.look_round(&self.gpu, around);
    }

    /// Prepares for pictures of this size.
    pub fn resize(&mut self, size: [u32; 2]) {
        self.resize_from(1.0, size);
    }
    /// The same, but fewer pixels are drawn: so many for each one of the finished picture, along an edge. Only GSR 2 can fill
    /// in the others, so without it all of them are.
    pub fn resize_from(&mut self, share: f64, size: [u32; 2]) {
        self.draw_from(share, size);
        let [w, h] = size.map(|s| f64::from(s.max(2)));
        self.camera.set_aspect(w / h);
    }
    /// The same for a window that keeps its shape: the camera is left alone.
    pub fn draw_from(&mut self, share: f64, size: [u32; 2]) {
        let shown = size.map(|s| s.max(2));
        let share = if self.quality.gsr2 { clamp(share, 0.25, 1.0) } else { 1.0 };
        let drawn = shown.map(|s| ((f64::from(s) * share).round() as u32).max(2));
        if self.canvas.as_ref().is_none_or(|c| (c.drawn, c.shown) != (drawn, shown)) {
            // the old one goes first: both at once may be too much for a phone. Where as much is shown as before, the pictures
            // so far still help
            let old = self.canvas.take().filter(|c| c.shown == shown);
            if old.is_none() {
                self.series.forget();
            }
            self.canvas = Some(self.lens.canvas(&self.gpu, drawn, shown, &self.maps.noise, old));
            self.finder.iter_mut().for_each(|f| f.resize(&self.gpu, drawn));
        }
    }

    /// How large the city is drawn, before GSR 2 fills in the rest.
    pub fn drawn(&self) -> [u32; 2] {
        self.canvas.as_ref().map_or([0; 2], |c| c.drawn)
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
        self.mood.style
    }
    pub fn hour(&self) -> Hour {
        self.mood.hour
    }
    /// Changes the look, in a circle that spreads from the spot in view.
    pub fn set_style(&mut self, style: Style, at_once: bool) {
        if at_once {
            self.mood.wear(style);
            self.sky_due = true;
            // the ground is another one, too
            self.outdate();
        } else {
            let [x, _, z] = self.camera.pick.unwrap_or(self.camera.goal.t);
            self.mood.spread(style, [x, z]);
        }
    }
    /// Changes the light; the clouds for it are traced first.
    pub fn set_hour(&mut self, hour: Hour) {
        if hour != self.hour() {
            self.expect(hour);
        }
    }
    fn expect(&mut self, hour: Hour) {
        let light = hour.light_of(&self.world);
        self.sky.begin(&self.gpu, &light);
        self.mood.expect(hour, light);
    }
    /// The light with which the scene begins.
    pub fn begin_at(&mut self, hour: Hour) {
        let light = hour.light_of(&self.world);
        self.sky.begin(&self.gpu, &light);
        self.mood.begin(hour, light);
    }

    /// Traces a part of the first clouds; returns how much of them is there, from 0 to 1. Call it until it is 1.
    pub fn load(&mut self) -> f64 {
        let mut encoder = self.gpu.encoder("load");
        let share = self.sky.advance(&self.gpu, &mut encoder);
        self.gpu.submit(encoder);
        if share >= 1.0 {
            self.show_clouds(1.0);
        }
        share
    }
    /// For pictures of a city that stands still: finds all the light that is baked. It takes the graphics card a few seconds.
    pub fn bake(&mut self, rounds: u32) {
        while let (Some(baker), Some(rays), Some(tiles)) = (&mut self.baker, &mut self.stage.rays, &self.stage.tiles) {
            let now = (self.mood.settled.sun, self.mood.style);
            if baker.is_done(tiles, now, rounds) {
                break;
            }
            let mut encoder = self.gpu.encoder("bake");
            if !rays.stands() {
                rays.build(&self.gpu, &mut encoder);
            }
            baker.run(&self.gpu, &mut encoder, tiles, &self.frame, [&self.bindings.around, &rays.group], now, 1.0);
            self.gpu.submit(encoder);
            let wait = PollType::Wait { submission_index: None, timeout: None };
            self.gpu.device.poll(wait).expect("the graphics card is there");
        }
    }
    /// The clouds for another light are on their way: frames take longer than usual.
    pub fn tracing(&self) -> bool {
        self.mood.expects()
    }

    /// Lets `dt` seconds pass and paints the city on `target`, which must have the size given to `resize`.
    pub fn frame(&mut self, target: &TextureView, dt: f64) {
        if self.canvas.is_none() {
            return;
        }
        let mut encoder = self.gpu.encoder("frame");
        let passes = if self.paused { 0.0 } else { dt };
        self.time += passes;
        if dt == 0.0 {
            // nobody has looked for a while
            self.series.forget();
        }
        let light = &self.mood.light;
        self.camera.still = self.paused;
        self.camera.step(&self.world, &self.views, dt, self.time, light.sun, 1.0 - light.night);
        self.change(dt, &mut encoder);
        self.live(passes);
        self.paint(target, &mut encoder, dt);
        self.gpu.submit(encoder);
    }

    /// Lets look and light go on to change.
    fn change(&mut self, dt: f64, encoder: &mut CommandEncoder) {
        if self.mood.spreads() {
            self.mood.grow(dt);
            self.sky_due = true;
            if !self.mood.spreads() {
                self.shades.outdate();
            }
        }
        // the old clouds are needed until the last change is over
        if self.mood.expects() && !self.mood.fades() && self.sky.advance(&self.gpu, encoder) >= 1.0 {
            self.mood.turn();
            self.look_round();
        }
        if let Some(share) = self.mood.shine(dt, self.camera.calm) {
            self.show_clouds(share);
        }
    }
    /// Shows this much of the new clouds; at 1 the old ones are forgotten.
    fn show_clouds(&mut self, share: f64) {
        self.frame.cloud_mix = share as f32;
        self.sky_due = true;
        if share >= 1.0 {
            self.sky.forget();
            self.look_round();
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
        let turn = self.series.next(&camera.shot, canvas.drawn, canvas.shown);
        let shot = if self.quality.gsr2 { camera.shot.beside(turn.shift) } else { camera.shot };
        let (look, light) = (self.mood.look, &self.mood.light);

        // the maps of shadows: one follows the camera, one covers the whole city
        let [x, _, z] = camera.now.t;
        let ahead = camera.now.d * 0.22 * if shot.close > 0.0 { shot.el.cos() } else { 1.0 };
        let (x, z) = (x - shot.az.sin() * ahead, z - shot.az.cos() * ahead);
        let half = clamp(camera.now.d * 0.72, 125.0, 1250.0);
        self.shades.aim(light.sun, [x, z], half, self.mood.fades());
        let [near, far] = self.shades.shown;

        let f = &mut self.frame;
        f.set_light(light);
        (f.wipe, [f.look_out, f.look_in]) = self.mood.circle();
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
        f.sky_look = look as f32;
        f.close = (shot.close * (1.0 - 0.6 * light.night)) as f32;
        f.map = self.map;
        // the size of a pixel, seen from the eye, of those that are drawn and those that are shown
        let [drawn, pixel] = [canvas.drawn, canvas.shown].map(|size| 2.0 * shot.spread[1] / f64::from(size[1]));
        (f.grain, f.fine) = (drawn as f32, (pixel / drawn) as f32);
        f.wakes = self.world.actors.wakes;
        self.bindings.tell(gpu, f, &[shot.clip, near.clip, far.clip, ways(&shot)]);

        if self.sky_due {
            self.sky.mirror(gpu, encoder, &self.dome.mirrored, [&self.bindings.eyes[DOME], &self.bindings.clouds]);
            self.sky_due = false;
        }
        let [paper, real] = self.mood.both();
        let lights = light.night > 0.0 && self.map == 0;
        let view = View { part: Part::Picture, seen: Sides::of(&shot.clip), eye: shot.stand.p, paper, real, lights };
        let detail = Detail { eye: shot.stand.p, fine: 820.0, small: TREE_PIXELS * pixel };
        let clock = [self.time, dt];
        let eyes = &self.bindings.eyes;
        self.shades.draw(gpu, encoder, &mut self.stage, &self.shadows, &eyes[1..], &view, &detail, clock);
        self.stage.forest.pick(gpu, Part::Picture, &view.seen, &detail);
        let baker = self.baker.as_mut();
        if let Some(rays) = self.stage.rays.as_mut().filter(|r| baker.is_none() || !r.stands()) {
            rays.build(gpu, encoder);
        }
        if let (Some(baker), Some(rays), Some(tiles)) = (baker, &self.stage.rays, &self.stage.tiles) {
            let groups = [&self.bindings.around, &rays.group];
            baker.run(gpu, encoder, tiles, &self.frame, groups, (self.mood.settled.sun, self.mood.style), dt);
        }
        if let (Some(finder), Some(rays)) = (&mut self.finder, &self.stage.rays) {
            let groups = [&eyes[PICTURE], &self.bindings.around, &rays.group];
            let changes = self.mood.spreads() || self.mood.fades();
            finder.find(gpu, encoder, &self.stage, &view, &shot, groups, changes);
        }

        let colour = match &canvas.samples {
            Some(samples) => paint(samples, Some(canvas.colour())),
            None => paint(canvas.colour(), None),
        };
        let mut pass = gpu.draw(encoder, "city", &[Some(colour)], Some(depths(canvas.depth())));
        pass.set_bind_group(0, &eyes[PICTURE], &[]);
        pass.set_bind_group(1, &self.bindings.around, &[]);
        if let Some(found) =
            self.finder.as_ref().and_then(Finder::found).or(self.baker.as_ref().map(|b| &b.known_group))
        {
            pass.set_bind_group(2, found, &[]);
        }
        self.stage.draw(&mut pass, &self.picture, &view);
        pass.set_pipeline(&self.dome.wide);
        pass.set_bind_group(0, &eyes[DOME], &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        if let (Some(paces), Some(moves)) = (&self.paces, canvas.moves()) {
            let depths = Some(same_depths(canvas.depth()));
            let mut pass = gpu.draw(encoder, "moves", &[Some(paint(moves, None))], depths);
            pass.set_bind_group(0, &eyes[PICTURE], &[]);
            self.stage.draw_steps(&mut pass, paces);
        }

        // the lens
        let blur = self.blur * f64::from(canvas.shown[1]) / 1080.0;
        let mixed = |v: [f64; 2]| lerp(v[0], v[1], look) as f32;
        let single = |v: f64| v as f32;
        let focus = Focus {
            to_world: shot.stand.outward().single(),
            before: turn.before.single(),
            spread: shot.spread.map(single),
            shift: shot.shift.map(single),
            near: single(shot.near),
            far: single(FAR),
            sky: single(shot.near * FAR / (FAR - 0.99999 * (FAR - shot.near))),
            reach: single(clamp(camera.now.d * 0.05, 3.0, 13.0)),
            focus: single(shot.focus),
            band: single(shot.band),
            blur: single(blur),
            max_blur: single((blur * 0.5 * 1.25).max(0.01)),
            step: single(self.quality.blur_step),
            threshold: single(light.threshold),
            bloom: mixed(light.bloom),
            exposure: mixed(light.exposure) * single(shot.lift),
            saturation: mixed(light.saturation),
            time,
            map: self.map,
            sparkle: single(lerp(0.5, SPARKLE, light.night)),
            shaded: u32::from(self.quality.traced.sky),
            calm: turn.calm,
            fresh: u32::from(turn.fresh),
            _pad: 0,
        };
        self.lens.run(gpu, encoder, canvas, &focus, turn.odd, target);
    }
}

/// From corners of the picture to directions.
fn ways(shot: &Shot) -> Mat {
    let Shot { stand: Stand { x, y, z, .. }, spread: [wide, high], shift: [right, up], .. } = *shot;
    let col = |v: P3, k: f64, w: f64| [v[0] * k, v[1] * k, v[2] * k, w];
    let middle = add(add(z.map(|v| -v), x, wide * right), y, high * up);
    Mat([col(x, wide, 0.0), col(y, -high, 0.0), [0.0; 4], col(middle, 1.0, 1.0)])
}
