//! The whole scene: what time does to it, and how one frame is drawn.

use crate::atlas::{Atlas, FRAME_SLOT};
use crate::blooms::Blooms;
use crate::camera::*;
use crate::crops::Crops;
use crate::crowns::Crown;
use crate::flight::{gulls, Flocks, GULLS};
use crate::flowers::{Flowers, KINDS};
use crate::gpu::*;
use crate::ground::in_sight;
use crate::lamps::{self, Lamps};
use crate::land::{tarn, TARN};
use crate::math::*;
use crate::mist::Mist;
use crate::page::{Page, Press};
use crate::palette::{hours_between, palette, Palette};
use crate::panorama::{Panorama, RISE};
use crate::patches::{Patches, VIEWS as PASSES};
use crate::petals::{self, Petals};
use crate::programs::*;
use crate::props::*;
use crate::spray::{Spray, DROPS};
use crate::stage::*;
use crate::starlings::{Roost, Starlings};
use crate::stir::Stir;
use crate::views::VIEWS;
use crate::visit::Visit;
use crate::world::World;
use wgpu::*;

/// How much work goes into a picture.
#[derive(Clone, Copy, PartialEq)]
pub struct Effort {
    /// Pixels in the panorama of clouds, all the way round.
    pub panorama: u32,
    /// Tiles of it painted in a second; it has 192. With fewer the clouds move less smoothly, with 0 they stay as they are.
    pub tiles: f64,
    /// Share of the blades of grass that are drawn.
    pub blades: f64,
    /// Samples to a pixel: 1 or 4.
    pub samples: u32,
    /// For strong graphics cards: rocks that are large on the page are carved out of 80 000 triangles, not 20 000, which takes 40 MB,
    /// and marks on slanted ground are sharper.
    pub fine: bool,
    /// How many starlings gather at dusk.
    pub starlings: u32,
    /// What the original did not have either: mist, the light of fireflies, spray at the cliff, grass out to the fields.
    pub extras: bool,
}

/// What goes on by itself.
pub struct Air {
    /// False: everything stands still.
    pub moves: bool,
    /// False: the camera does not sway.
    pub sways: bool,
    /// Seconds since the beginning.
    pub time: f64,
    /// Strength of the wind, 0 to 1, and how far it has travelled.
    pub wind: f64,
    pub travelled: f64,
    /// How far the sky has turned, and how many metres the clouds have risen.
    pub turned: f64,
    risen: f64,
    gust: Gust,
    /// The one that sets out as soon as this one has died down.
    next: Option<Gust>,
    /// Time and way of the wind from which the shaders count. Their numbers are too coarse to count for days.
    since: [f64; 2],
    /// The hour, from 0 noon over 1 night to 2, and where it is going.
    pub hour: f64,
    hour_to: f64,
    /// Each place has its hour, until the visitor picks one.
    picked: bool,
}

/// A gust that was sent off: a front that runs over the hill, on top of the wind.
#[derive(Clone, Copy, Default)]
struct Gust {
    /// Where it goes, one metre long.
    way: [f64; 2],
    strength: f64,
    /// Where the visitor was when it was sent off, in metres along its way, and how far its front is past there.
    from: f64,
    front: f64,
}

impl Gust {
    /// Metres before the visitor where it begins, and past the visitor where nothing is left of it.
    const REACH: [f64; 2] = [18., 130.];
    /// Metres a second.
    const PACE: f64 = 16.;

    /// How strong it is now: it rises before it reaches the visitor, and dies down before it ends.
    fn now(&self) -> f64 {
        let [before, past] = Gust::REACH;
        self.strength * sstep(-before, 8. - before, self.front) * sstep(past, past - 40., self.front)
    }
}

/// What `drift.wgsl` has to know of it.
pub const GUST_PACE: f64 = Gust::PACE;

/// One of the two shadow maps: half its width in metres, how far ahead of us it lies, and the smallest rock it shows.
struct Shadow {
    half: f64,
    ahead: f64,
    least: f64,
}

const SHADOWS: [Shadow; 2] =
    [Shadow { half: 34., ahead: 24., least: 0.10 }, Shadow { half: 210., ahead: 150., least: 0.42 }];
/// Pixels along the side of a shadow map.
const SHADOW_SIZE: u32 = 2048;

/// Which view is which, and where its frame lies in the buffer of all frames.
const PAGE: u32 = 0;
const MIRROR: u32 = 1;
const DARK: [u32; 2] = [2, 3];
/// No view, but what the air is like while time passes.
const BETWEEN: u32 = PASSES as u32;

/// Which way it blows.
const WIND: [f64; 2] = [0.86, -0.51];

pub struct Scene {
    pub gpu: Gpu,
    pub world: World,
    pub visit: Visit,
    pub air: Air,
    /// How the picture is shown: 0 finished, 1 without ink, 2 ink alone, 3 normals, 4 depth, 5 the light on the clouds.
    pub layer: u32,
    /// Where a finger or a pointer is, from 0 to 1 from the upper left.
    pub pointer: Option<[f64; 2]>,
    effort: Effort,
    layouts: Layouts,
    programs: Programs,
    press: Press,
    atlas: Atlas,
    stage: Stage,
    patches: Patches,
    panorama: Panorama,
    mist: Mist,
    lamps: Lamps,
    page: Page,
    spray: Spray,
    bursts: Stream,
    flowers: Flowers,
    flocks: Flocks,
    crops: Crops,
    stir: Stir,
    starlings: Starlings,
    roost: Roost,
    petals: Petals,
    frames: Buffer,
    copies: Stream,
    blooms: Blooms,
    birds: Stream,
    gulls: Stream,
    /// The shadow maps, and how the world lies in them.
    shades: [TextureView; 2],
    shaded: [Mat4; 2],
    tick: u32,
    /// The shadow maps and the clouds, by which panorama is shown first.
    skies: [BindGroup; 3],
}

/// What one pass draws of all that stands about.
#[derive(Default)]
struct List {
    rocks: Vec<Draw>,
    trunks: Vec<Draw>,
    leaves: Vec<Draw>,
    things: Vec<Draw>,
}

impl List {
    /// `out` begins with one copy of each thing made by hand.
    fn new<S: Fn(V3, f64) -> bool>(stage: &Stage, sight: &Sight<S>, out: &mut Vec<Copied>) -> Self {
        let mut list = Self::default();
        for (herds, draws) in [
            (&stage.quarry.rocks, &mut list.rocks),
            (&stage.trunks, &mut list.trunks),
            (&stage.shrubs, &mut list.leaves),
        ] {
            for herd in herds {
                herd.pick(sight, out, draws);
            }
        }
        for crown in &stage.crowns {
            crown.herd(sight.grain > 0.).pick(sight, out, &mut list.leaves);
        }
        for (i, (thing, part)) in stage.things.iter().enumerate() {
            if (sight.seen)(out[i].place(), thing.reach) {
                list.things.push(Draw { part: part.clone(), copies: i as u32..i as u32 + 1 });
            }
        }
        // the nearest hide the others
        let away = |d: &Draw| {
            let copies = &out[d.copies.start as usize..d.copies.end as usize];
            copies.iter().map(|c| len(sub(c.place(), sight.from))).fold(f64::MAX, f64::min)
        };
        list.rocks.sort_by_cached_key(|d| (away(d) * 100.) as u32);
        list
    }
}

/// Where the world is painted.
#[derive(Clone, Copy)]
enum Canvas {
    /// In the tarn: without what only matters underfoot, and without the tarn itself.
    Mirror,
    /// On the page. `reflected`: the tarn has its picture.
    Page { reflected: bool },
}

/// How one frame is seen.
struct Shown {
    frustum: Frustum,
    from: V3,
    /// Angle of one pixel.
    pixel: f64,
    /// The tarn is in sight.
    tarn: bool,
    palette: Palette,
}

impl Air {
    /// The hour that it is or soon will be.
    pub fn hour_to(&self) -> f64 {
        self.hour_to
    }
}

impl Scene {
    /// Makes everything but the clouds: call [`Scene::prepare`] until it returns 1. `view`: where to begin. `hour`: 0 noon,
    /// 1 night, 2 noon again; without one, the hour of that place.
    pub fn new(
        gpu: Gpu,
        format: TextureFormat,
        effort: Effort,
        size: [u32; 2],
        view: usize,
        hour: Option<f64>,
    ) -> Self {
        let world = World::new();
        let layouts = Layouts::new(&gpu);
        let programs = Programs::new(&gpu, &layouts, effort.samples);
        let press = Press::new(&gpu, &layouts.frame, format, effort.samples);
        let frames = gpu.buffer("frames", BufferUsages::UNIFORM, FRAME_SLOT * (PASSES as u64 + 1));
        let stir = Stir::new(&gpu);
        let atlas = Atlas::new(&gpu, &layouts, &frames, &world, &stir.field, effort.fine);
        let flowers = Flowers::new(atlas.noise.clone(), atlas.mask.clone());
        let spray = Spray::new(&atlas.shore, atlas.noise.clone());
        let stage = Stage::new(&gpu, &layouts, &atlas.frame, &world, &flowers.lilies(), effort.fine);
        let panorama = Panorama::new(&gpu, &atlas.billows, &atlas.repeat, effort.panorama);
        let mist = Mist::new(&gpu, &layouts);
        let lamps = Lamps::new(&gpu, &layouts);
        let page = Page::new(&gpu, &layouts, &press, &mist, &lamps.near, size, 1.);
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let shades = [0, 1].map(|_| {
            gpu.texture("shadow", [SHADOW_SIZE, SHADOW_SIZE, 1], SHADE, usage, 1, 1).create_view(&Default::default())
        });
        let copies = Stream::new(&gpu, "copies", 1 << 16);
        let skies = bind_world(&gpu, &layouts, &shades, &panorama);
        let patches = Patches::new(&gpu, &layouts, &stage.quarry, &copies);
        let view = view.min(VIEWS.len() - 1);
        let hour = hour.unwrap_or(VIEWS[view].tod);
        let visit = Visit::new(&world, view);
        Self {
            roost: roost(&world, &visit),
            visit,
            air: Air {
                moves: true,
                sways: true,
                time: 0.,
                wind: 0.5,
                travelled: 0.,
                turned: 0.,
                risen: 2. * RISE,
                gust: Gust::default(),
                next: None,
                since: [0.; 2],
                hour,
                hour_to: hour,
                picked: false,
            },
            layer: 0,
            pointer: None,
            effort,
            flocks: Flocks::new(),
            crops: Crops::new(&gpu, &layouts, &world),
            stir,
            starlings: Starlings::new(&gpu, &layouts.starlings, effort.starlings),
            petals: Petals::new(&gpu, &layouts),
            copies,
            blooms: Blooms::new(&gpu, &layouts),
            birds: Stream::new(&gpu, "birds", 1 << 12),
            gulls: Stream::new(&gpu, "gulls", GULLS * 48),
            spray,
            bursts: Stream::new(&gpu, "bursts", 1 << 12),
            shaded: [[0.; 16]; 2],
            tick: 0,
            gpu,
            world,
            layouts,
            programs,
            press,
            atlas,
            stage,
            patches,
            panorama,
            mist,
            lamps,
            page,
            flowers,
            frames,
            shades,
            skies,
        }
    }

    /// Puts the visitor at a place at once. The clouds have to be painted anew after this: call [`Scene::prepare`]. `hour`: see
    /// [`Scene::new`].
    pub fn begin(&mut self, view: usize, hour: Option<f64>) {
        let view = view.min(VIEWS.len() - 1);
        let hour = hour.unwrap_or(VIEWS[view].tod);
        self.visit = Visit::new(&self.world, view);
        let air = &mut self.air;
        (air.hour_to, air.picked, air.turned, air.risen) = (hour, false, 0., 2. * RISE);
        self.arrive();
        self.panorama.restart();
    }

    /// Paints a little of the first clouds. Returns how much of them is there, from 0 to 1.
    pub fn prepare(&mut self) -> f64 {
        if self.panorama.begun() < 1. {
            let mut encoder = self.gpu.encoder("clouds");
            self.paint_clouds(&mut encoder);
            self.gpu.submit(encoder);
        }
        self.panorama.begun()
    }

    fn paint_clouds(&mut self, encoder: &mut CommandEncoder) {
        let air = &self.air;
        self.panorama.paint(&self.gpu, encoder, palette(air.hour).dir, air.risen, air.turned);
    }

    /// Sets out for another place.
    pub fn go(&mut self, view: usize) {
        self.visit.go(&self.world, view);
        self.keep_hour();
    }

    /// Is at another place at once.
    pub fn jump(&mut self, view: usize) {
        self.visit.jump(&self.world, view);
        self.keep_hour();
        self.arrive();
    }

    /// The hour is at once what it was going to be, and grass and water are at rest. For a moment that nobody sees.
    pub fn arrive(&mut self) {
        self.air.hour = self.air.hour_to;
        self.panorama.catch_up();
        self.stir.rest();
        self.starlings.leave();
        self.petals.rest();
        (self.air.gust, self.air.next) = Default::default();
        // both shadow maps are out of date
        self.tick = 0;
    }

    /// Picks an hour. From now on it no longer depends on the place.
    pub fn pick_hour(&mut self, hour: f64) {
        self.air.picked = true;
        self.pass_to(hour.rem_euclid(2.));
    }

    /// Turns the head as the view is dragged, by parts of the page's height.
    pub fn drag(&mut self, [right, down]: [f64; 2]) {
        let height = self.eye().height;
        let [yaw, pitch] = &mut self.visit.turn_to;
        *yaw -= right * height;
        *pitch = clamp(*pitch + down * height, -1., 0.8);
    }

    /// How strong the wind is where the visitor is, 0 to 1. It comes in gusts.
    pub fn gust(&self) -> f64 {
        let ([x, _, z], Air { wind, travelled, gust, .. }) = (self.visit.pose.at, &self.air);
        if !self.air.moves {
            return 0.;
        }
        let air = fbm((x - travelled * WIND[0]) / 34., (z - travelled * WIND[1]) / 34., 3, 3);
        let past = gust.from + gust.front - gust.way[0] * x - gust.way[1] * z;
        let sent = gust.now() * clamp(past * 0.2, 0., 1.) * (-past.max(0.) * 0.11).exp();
        (wind * sstep(0.4, 0.7, air) + sent).min(1.)
    }

    /// Sends a gust over the hill, `right` and `ahead` as the visitor looks, with a strength from 0 to 1.
    pub fn blow(&mut self, [right, ahead]: [f64; 2], strength: f64) {
        let eye = self.eye();
        let way = [0, 2].map(|i| eye.right[i] * right + eye.ahead[i] * ahead);
        let l = hypot(way[0], way[1]);
        if l > 0. && self.air.moves {
            let way = way.map(|v| v / l);
            let from = way[0] * eye.at[0] + way[1] * eye.at[2];
            self.air.next = Some(Gust { way, strength, from, front: -Gust::REACH[0] });
            self.petals.gust();
        }
    }

    /// The hour comes with the place.
    fn keep_hour(&mut self) {
        if !self.air.picked {
            self.pass_to(VIEWS[self.visit.view].tod);
        }
    }

    /// Lets the hours pass until this one. The clouds are painted faster then, because their light changes.
    fn pass_to(&mut self, hour: f64) {
        if hours_between(self.air.hour, hour).abs() > 0.02 && hour != self.air.hour_to {
            self.panorama.follow();
        }
        self.air.hour_to = hour;
    }

    pub fn effort(&self) -> Effort {
        self.effort
    }

    /// Changes how much work goes into a picture. Another size of the clouds paints them anew at once; the samples, the rocks
    /// and the starlings stay as they were.
    pub fn set_effort(&mut self, effort: Effort) {
        let again = effort.panorama != self.effort.panorama;
        let Effort { samples, fine, starlings, .. } = self.effort;
        self.effort = Effort { samples, fine, starlings, ..effort };
        if again {
            self.panorama = Panorama::new(&self.gpu, &self.atlas.billows, &self.atlas.repeat, effort.panorama);
            self.skies = bind_world(&self.gpu, &self.layouts, &self.shades, &self.panorama);
            while self.prepare() < 1. {}
        }
    }

    /// What the visitor sees now.
    fn eye(&self) -> Eye {
        let [w, h] = self.page.size.map(f64::from);
        self.visit.eye((self.air.sways && self.air.moves).then_some(self.air.time), w / h)
    }

    pub fn size(&self) -> [u32; 2] {
        self.page.size
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        self.scale(size, 1.);
    }

    /// Draws at this size as if the page had `finer` times as many pixels along an edge: ink, glow and grain keep their measure.
    /// Only the pictures that are drawn into are made anew.
    pub fn scale(&mut self, size: [u32; 2], finer: f64) {
        if (size, finer) != (self.page.size, self.page.finer) {
            self.page = Page::new(&self.gpu, &self.layouts, &self.press, &self.mist, &self.lamps.near, size, finer);
        }
    }

    /// Lets time pass.
    pub fn step(&mut self, dt: f64) {
        let air = &mut self.air;
        if air.moves {
            air.time += dt;
            // `sway.wgsl` has the same
            air.travelled += dt * (1.5 + 15. * air.wind);
            air.turned += dt * 0.00035 * (0.4 + air.wind * 1.2);
            // from time to time from the ground up: the shader's numbers get coarse with height
            air.risen = if air.risen > 5e5 { 2. * RISE } else { air.risen + dt * 16.25 * (0.35 + air.wind) };
            air.gust.front += dt * Gust::PACE;
            if let Some(next) = air.next {
                air.gust.strength *= (-dt * 6.).exp();
                if air.gust.now() < 0.02 {
                    (air.gust, air.next) = (next, None);
                }
            }
            if air.gust.front > Gust::REACH[1] {
                air.gust = Gust::default();
            }
        }
        self.panorama.step(dt * self.effort.tiles, !air.moves);
        // grass and the shadows of clouds jump then, so best when nobody has seen the frame before
        let count = air.time - air.since[0];
        if count > 4. * 3600. || dt == 0. && count > 600. {
            air.since = [air.time, air.travelled];
        }
        let rate = if self.visit.on_the_way() { 0.75 } else { 2.4 };
        let left = hours_between(air.hour, air.hour_to) * (-dt * rate).exp();
        air.hour = if left.abs() < 0.0005 { air.hour_to } else { (air.hour_to - left).rem_euclid(2.) };
        let view = self.visit.view;
        self.visit.step(&self.world, dt, air.moves);
        if self.visit.view != view {
            self.keep_hour();
        }
        let touched = [self.touched(), self.visit.feet()];
        let [x, _, z] = self.visit.pose.at;
        let mut encoder = self.gpu.encoder("step");
        let stirred = self.stir.step(&self.gpu, &mut encoder, dt, [x, z], touched);
        // they stay where they are until the visitor has arrived somewhere else
        if !self.visit.on_the_way() {
            self.roost = roost(&self.world, &self.visit);
        }
        let time = if self.air.moves { dt } else { 0. };
        let flying = self.starlings.step(&self.gpu, &mut encoder, time, self.air.hour, &self.roost);
        // out of the water nothing flies up
        let struck = touched[0].filter(|p| tarn(p[0], p[1]) > 0.);
        let blown = self.petals.wake(time, struck) && time > 0.;
        if blown {
            let mut frame: Frame = bytemuck::Zeroable::zeroed();
            self.breathe(&mut frame);
            let at = u64::from(BETWEEN) * FRAME_SLOT;
            self.gpu.queue.write_buffer(&self.frames, at, bytemuck::bytes_of(&frame));
            let away = |c: &&Crown| hypot(c.middle()[0] - x, c.middle()[2] - z);
            let crown = self.stage.crowns.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
            let crown = crown.filter(|c| away(c) < 60.).map(|c| c.bounds);
            let ahead = self.eye().ahead;
            let middle = [x + ahead[0] * 8., z + ahead[2] * 8.];
            self.petals.step(&self.gpu, &mut encoder, time, (&self.atlas.frame, at as u32), middle, crown);
        }
        if stirred || flying || blown {
            self.gpu.queue.submit([encoder.finish()]);
        }
    }

    /// Notes what the air is like: the time, the wind, a gust, and what has been stirred.
    fn breathe(&self, frame: &mut Frame) {
        let air = &self.air;
        frame.cam[3] = (air.time - air.since[0]) as f32;
        frame.wind = [WIND[0], WIND[1], air.wind, air.travelled - air.since[1]].map(|v| v as f32);
        frame.stir = self.stir.place();
        let Gust { way: [x, z], from, front, .. } = air.gust;
        frame.gust = [x, z, air.gust.now(), from + front].map(|v| v as f32);
    }

    /// Where the pointer touches grass or water, if that is near.
    fn touched(&self) -> Option<[f64; 2]> {
        let eye = self.eye();
        let ahead = eye.through(self.pointer?);
        // among the poppies it is those that are in focus
        if self.visit.lens > 0.5 {
            let [x, y, z] = add(eye.at, mul(ahead, self.visit.focus));
            return (y - self.world.land.height(x, z) < 1.1).then_some([x, z]);
        }
        let mut d = 0.5;
        // how far the last step was from us, and from the ground
        let mut last = (0., 1.);
        for _ in 0..70 {
            let p = add(eye.at, mul(ahead, d));
            let ground = if tarn(p[0], p[2]) < 0. { TARN.y - 0.02 } else { self.world.land.height(p[0], p[2]) + 0.25 };
            let gap = p[1] - ground;
            if gap < 0.03 {
                // between the last two steps, or the spot would jump while the eye sways
                let d = last.0 + (d - last.0) * (last.1 - 0.03) / (last.1 - gap);
                let [x, _, z] = add(eye.at, mul(ahead, d));
                return Some([x, z]);
            }
            last = (d, gap);
            d += (gap * 0.55).max(0.04);
            if d > 26. {
                break;
            }
        }
        None
    }

    /// Draws one frame.
    pub fn draw(&mut self, target: &TextureView) {
        let mut encoder = self.gpu.encoder("frame");
        self.paint_clouds(&mut encoder);
        self.show(encoder, target);
    }

    /// Draws the world as it stands.
    fn show(&mut self, mut encoder: CommandEncoder, target: &TextureView) {
        let air = &self.air;
        let palette = palette(air.hour);
        let [_, h] = self.page.size;
        let eye = self.eye();
        let (vp, ivp) = {
            let m = mul4(&eye.projection(), &eye.view());
            (m, inverse(&m))
        };
        let frustum = Frustum::new(&vp);
        let pixel = eye.height / f64::from(h);
        let from = self.visit.pose.at;
        let (picture, first) = self.panorama.shown();
        let sky = &self.skies[picture];

        let mut frame: Frame = bytemuck::Zeroable::zeroed();
        frame.look(&eye, vp, ivp, self.page.size);
        self.breathe(&mut frame);
        frame.up[3] = self.layer as f32;
        frame.sun = four(palette.dir, palette.night);
        frame.disc = four(palette.dir, palette.disc);
        frame.misc = [NEAR, FAR, air.turned % TAU, first].map(|v| v as f32);
        let p = &palette;
        let [a, b, c, d, e] = p.cloud;
        frame.colors = [p.sun, p.shade, p.fog, p.top, p.mid, p.hor, a, b, c, d, e, p.ink, p.air].map(|c| four(c, 1.));
        let mist = if self.effort.extras { palette.mist * (1.25 - air.wind * 0.8) } else { 0. };
        let lamps = if self.effort.extras { sstep(0.08, 0.18, palette.night) } else { 0. };
        frame.mist = [mist, lamps, self.page.finer, 0.].map(|v| v as f32);

        for crown in &mut self.stage.crowns {
            crown.sort(&self.gpu, &self.stage.index, from, palette.dir);
        }

        // everything that stands about, for every pass one after the other
        let mut copies: Vec<Copied> = Vec::with_capacity(1024);
        for (thing, _) in &self.stage.things {
            copies.push(Copied { pose: thing.pose(air.time, air.wind), own: [0.; 4] });
        }

        // the shadow maps move in whole pixels, so that their edges hold still
        let light = palette.dir;
        let right = norm(cross([0., 1., 0.], light));
        let up = cross(light, right);
        let far_too = self.tick.is_multiple_of(3);
        self.tick = self.tick.wrapping_add(1);
        let mut dark = Vec::new();
        self.patches.clear();
        for (i, s) in SHADOWS.iter().enumerate().take(if far_too { 2 } else { 1 }) {
            let mut q = add(eye.at, mul(norm([eye.ahead[0], 0., eye.ahead[2]]), s.ahead));
            q[1] = self.world.land.height(q[0], q[2]);
            let grid = 2. * s.half / f64::from(SHADOW_SIZE);
            let (x, y) = (round(dot(q, right) / grid) * grid, round(dot(q, up) / grid) * grid);
            let o = add(add(mul(right, x), mul(up, y)), mul(light, dot(q, light) + 400.));
            self.shaded[i] = mul4(&ortho(s.half, 0., 800.), &view(o, right, up, mul(light, -1.)));
            // the view may turn before the far one is drawn again
            let slack = |p: V3| if i == 0 { 0. } else { 5. + 0.15 * len(sub(p, eye.at)) };
            let seen = |p: V3, r: f64| {
                (dot(p, right) - x).abs() < s.half + r
                    && (dot(p, up) - y).abs() < s.half + r
                    && frustum.shadow(p, r + slack(p), light)
            };
            let sight = Sight { seen, from, pixel, grain: grid, least: s.least };
            let list = List::new(&self.stage, &sight, &mut copies);
            self.patches.list(DARK[i], &list.rocks);
            dark.push(list);
        }
        frame.shadows = self.shaded;

        // the tarn holds the world upside down: seen from as far below the water as we stand above it
        let place = [TARN.x, TARN.y, TARN.z];
        let tarn = eye.at[1] > TARN.y + 0.05 && frustum.ball(place, 42.);
        let mirrored = (tarn && len(sub(eye.at, place)) < 230.).then(|| {
            let (below, cut) = eye.mirrored(TARN.y);
            let view = below.view();
            let whole = mul4(&below.projection(), &view);
            let mut f = frame;
            f.look(&below, mul4(&cut, &view), inverse(&whole), self.page.mirror_size());
            f.up[3] = 0.;
            let frustum = Frustum::new(&whole);
            let sight = Sight { seen: |p, r| frustum.ball(p, r), from, pixel: pixel * 2., grain: 0., least: 0.3 };
            let list = List::new(&self.stage, &sight, &mut copies);
            self.patches.list(MIRROR, &list.rocks);
            (f, Shown { frustum, from: below.at, pixel: pixel * 2., tarn, palette }, list)
        });

        // where the sun stands on the page, if it is low and in front of us
        let ([x, y], ahead) = eye.on_page(light);
        let off = ((x - 0.5).abs() - 0.5).max((y - 0.5).abs() - 0.5).max(0.);
        let rays = if ahead > 0.1 { palette.disc * sstep(0.60, 0.28, light[1]) * sstep(0.35, 0., off) } else { 0. };
        let rays = if rays > 0.01 { rays } else { 0. };
        frame.shaft = [x, y, rays, 0.].map(|v| v as f32);
        let lens = self.visit.lens;
        let sharp = lens > 0.01;
        frame.lens =
            [self.visit.focus, 1.5, lens * f64::from(h) * 0.015, if sharp { 1. } else { 0. }].map(|v| v as f32);

        let sight = Sight { seen: |p, r| frustum.ball(p, r), from, pixel, grain: 0., least: 0. };
        let list = List::new(&self.stage, &sight, &mut copies);
        self.patches.list(PAGE, &list.rocks);
        self.crops.sow(&self.gpu, &self.layouts, &self.world.land, &frustum, from, &self.effort);
        let gathered = self.flowers.gather(&self.world.land, eye.at, &frustum);
        let gulls = gulls(&self.world.route, air.time, eye.at, self.visit.flight());
        let birds = self.flocks.at(air.time);
        let mut bursts = Vec::new();
        if self.effort.extras {
            bursts = self.spray.at(air.time - air.since[0], air.wind, &frustum, from, pixel);
        }

        let slots = {
            let mut bytes = vec![0u8; FRAME_SLOT as usize * PASSES];
            let mut put = |view: u32, f: &Frame| {
                let at = view as usize * FRAME_SLOT as usize;
                let f = Frame { rocks: self.patches.view(view), ..*f };
                bytes[at..at + size_of::<Frame>()].copy_from_slice(bytemuck::bytes_of(&f));
            };
            put(PAGE, &frame);
            if let Some((f, ..)) = &mirrored {
                put(MIRROR, f);
            }
            for (view, m) in DARK.iter().zip(&self.shaded) {
                let mut f = frame;
                f.vp = *m;
                f.right = four(right, 0.);
                f.up = four(up, 0.);
                put(*view, &f);
            }
            bytes
        };
        let gpu = &self.gpu;
        gpu.queue.write_buffer(&self.frames, 0, &slots);
        let moved = self.copies.write(gpu, &copies);
        self.patches.write(gpu, &self.layouts, &self.stage.quarry, &self.copies, moved);
        self.birds.write(gpu, &birds);
        self.gulls.write(gpu, &gulls);
        self.bursts.write(gpu, &bursts);

        self.patches.pick(gpu, &mut encoder, &self.programs, &self.atlas.frame);
        for (i, list) in dark.iter().enumerate() {
            let depth = depths(&self.shades[i], StoreOp::Store);
            let mut pass = gpu.draw(&mut encoder, "shadow", &[], Some(depth));
            self.darken(&mut pass, DARK[i], list);
        }
        let blooms = self.blooms.bend(gpu, &mut encoder, &self.atlas.frame, &gathered);
        self.crops.grow(gpu, &mut encoder, &self.programs, |pass| {
            pass.set_bind_group(0, &self.atlas.frame, &[PAGE * FRAME_SLOT as u32]);
            pass.set_bind_group(1, sky, &[]);
        });
        if lamps > 0. {
            self.lamps.gather(gpu, &mut encoder, &self.atlas.frame);
        }
        if mist > 0. {
            self.mist.settle(gpu, &mut encoder, &self.atlas.frame, sky, &self.page.veil);
        }
        let starlings = self.starlings.seen(gpu);
        let (birds, gulls) = (birds.len() as u32, gulls.len() as u32);
        let count = Counts { birds, gulls, bursts: bursts.len() as u32, starlings, petals: self.petals.seen(), blooms };
        if let Some((_, shown, list)) = &mirrored {
            let mut pass = self.page.draw_mirror(gpu, &mut encoder);
            self.paint(&mut pass, Canvas::Mirror, sky, shown, list, &count);
        }
        if !list.rocks.is_empty() {
            let mut pass = self.page.lay(gpu, &mut encoder);
            pass.set_pipeline(&self.programs.near.rock_lay);
            pass.set_bind_group(0, &self.atlas.frame, &[PAGE * FRAME_SLOT as u32]);
            pass.set_bind_group(1, &self.patches.nothing, &[]);
            self.patches.draw(&mut pass, PAGE);
        }
        {
            let mut pass = self.page.draw(gpu, &mut encoder);
            let shown = Shown { frustum, from: eye.at, pixel, tarn, palette };
            let canvas = Canvas::Page { reflected: mirrored.is_some() };
            self.paint(&mut pass, canvas, sky, &shown, &list, &count);
        }
        self.page.print(gpu, &self.press, &mut encoder, &self.atlas.frame, rays > 0., sharp, target);
        gpu.submit(encoder);
    }

    fn darken(&self, pass: &mut RenderPass, view: u32, list: &List) {
        let (stage, shadows) = (&self.stage, &self.programs.shadows);
        pass.set_bind_group(0, &self.atlas.frame, &[view * FRAME_SLOT as u32]);
        if !list.rocks.is_empty() {
            pass.set_pipeline(&shadows.rock);
            pass.set_bind_group(1, &self.patches.nothing, &[]);
            self.patches.draw(pass, view);
        }
        pass.set_index_buffer(stage.index.slice(..), IndexFormat::Uint32);
        pass.set_vertex_buffer(1, self.copies.buffer.slice(..));
        for (pipeline, corners, draws) in [
            (&shadows.wood, &stage.wood, &list.trunks),
            (&shadows.leaf, &stage.full, &list.leaves),
            (&shadows.full, &stage.full, &list.things),
        ] {
            pass.set_pipeline(pipeline);
            pass.set_vertex_buffer(0, corners.slice(..));
            for d in draws {
                pass.draw_indexed(d.part.index.clone(), d.part.base, d.copies.clone());
            }
        }
    }

    /// Everything there is to see.
    fn paint(
        &self,
        pass: &mut RenderPass,
        canvas: Canvas,
        world: &BindGroup,
        shown: &Shown,
        list: &List,
        count: &Counts,
    ) {
        let stage = &self.stage;
        let (set, view, on_page) = match canvas {
            Canvas::Mirror => (&self.programs.mirror, MIRROR, false),
            Canvas::Page { .. } => (&self.programs.page, PAGE, true),
        };
        pass.set_bind_group(0, &self.atlas.frame, &[view * FRAME_SLOT as u32]);
        pass.set_bind_group(1, world, &[]);

        // from what is quickly painted to what takes long, so that the latter is only painted where it shows
        if on_page {
            self.crops.draw(pass, &self.programs);
            pass.set_vertex_buffer(0, self.blooms.buffer().slice(..));
            pass.set_index_buffer(stage.bloom_index.slice(..), IndexFormat::Uint16);
            for (i, pipeline) in self.programs.near.bloom.iter().enumerate() {
                let flowers = count.blooms[i]..count.blooms[i + 1];
                if !flowers.is_empty() {
                    pass.set_pipeline(pipeline);
                    pass.draw_indexed(stage.blooms[i].clone(), 0, flowers);
                }
            }
        }
        if shown.tarn {
            pass.set_pipeline(&set.lily);
            pass.set_vertex_buffer(0, stage.lilies.slice(..));
            pass.set_index_buffer(stage.bloom_index.slice(..), IndexFormat::Uint16);
            pass.draw_indexed(stage.blooms[KINDS].clone(), 0, 0..stage.lily_count);
            let reeds = if on_page { 3400. } else { 1500. } * (self.effort.blades * 1.25).min(1.);
            pass.set_pipeline(&set.reed);
            pass.draw(0..19, 0..round(reeds) as u32);
        }
        pass.set_index_buffer(stage.index.slice(..), IndexFormat::Uint32);
        pass.set_vertex_buffer(1, self.copies.buffer.slice(..));
        for (pipeline, corners, draws) in [
            (&set.leaf, &stage.full, &list.leaves),
            (&set.bark, &stage.wood, &list.trunks),
            (&set.craft, &stage.full, &list.things),
        ] {
            pass.set_pipeline(pipeline);
            pass.set_vertex_buffer(0, corners.slice(..));
            for d in draws {
                pass.draw_indexed(d.part.index.clone(), d.part.base, d.copies.clone());
            }
        }
        if !list.rocks.is_empty() {
            pass.set_pipeline(&set.rock);
            if on_page {
                pass.set_bind_group(2, &self.patches.stone, &[]);
                pass.set_bind_group(3, &self.page.rocks, &[]);
                pass.draw(0..3, 0..1);
            } else {
                self.patches.draw(pass, view);
            }
        }

        pass.set_pipeline(&set.hill);
        pass.set_index_buffer(stage.hill_index.slice(..), IndexFormat::Uint16);
        for p in stage.hill.in_sight(&shown.frustum, shown.from, shown.pixel) {
            pass.draw_indexed(p.triangles, p.corner, p.block..p.block + 1);
        }
        pass.set_bind_group(2, &self.atlas.trees, &[]);
        let groves = |pass: &mut RenderPass, only_near: bool| {
            pass.set_vertex_buffer(0, stage.plants.slice(..));
            for b in stage.groves.iter().filter(|b| (b.part.1 || !only_near) && shown.frustum.block(b.bounds)) {
                pass.draw(0..6, b.part.0.clone());
            }
        };
        pass.set_pipeline(&set.far);
        groves(pass, false);
        if on_page && shown.frustum.block(stage.isles.bounds) {
            let isles = &stage.isles.part;
            pass.set_pipeline(&self.programs.near.isle);
            pass.set_vertex_buffer(0, stage.wood.slice(..));
            pass.set_index_buffer(stage.index.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(isles.index.clone(), isles.base, 0..1);
        }
        pass.set_pipeline(&set.plain);
        pass.set_vertex_buffer(0, stage.plain_corners.slice(..));
        pass.set_index_buffer(stage.plain_index.slice(..), IndexFormat::Uint32);
        for b in in_sight(&stage.plain, &shown.frustum, shown.from) {
            pass.draw_indexed(b.part.clone(), 0, 0..1);
        }
        if on_page {
            pass.set_pipeline(&self.programs.near.far_shade);
            groves(pass, true);
        }

        pass.set_pipeline(&set.bird);
        pass.set_vertex_buffer(0, stage.bird.slice(..));
        pass.set_vertex_buffer(1, self.birds.buffer.slice(..));
        pass.set_index_buffer(stage.bird_index.slice(..), IndexFormat::Uint16);
        pass.draw_indexed(0..BIRD_INDEX.len() as u32, 0, 0..count.birds);
        if count.gulls > 0 {
            pass.set_pipeline(&set.gull);
            pass.set_vertex_buffer(0, self.gulls.buffer.slice(..));
            pass.draw(0..2880, 0..count.gulls);
        }
        if on_page && count.bursts > 0 {
            pass.set_pipeline(&self.programs.near.spray);
            pass.set_vertex_buffer(0, self.bursts.buffer.slice(..));
            pass.draw(0..6 * DROPS, 0..count.bursts);
        }
        if let (1.., flock) = count.starlings {
            pass.set_pipeline(&set.starling);
            pass.set_bind_group(2, flock, &[]);
            pass.draw(0..18, 0..count.starlings.0);
        }
        if let Some(petals) = count.petals {
            pass.set_pipeline(&set.petal);
            pass.set_bind_group(2, petals, &[]);
            pass.draw(0..6, 0..petals::COUNT);
        }
        if let (true, Canvas::Page { reflected }) = (shown.tarn, canvas) {
            pass.set_pipeline(&self.programs.near.tarn[usize::from(reflected)]);
            pass.set_bind_group(2, &self.page.mirrored, &[]);
            pass.draw(0..6, 0..1);
        }
        pass.set_pipeline(&set.sky);
        pass.draw(0..3, 0..1);
        pass.set_pipeline(&set.mote);
        let p = &shown.palette;
        // `swarm.wgsl` goes by the same numbers, so that none comes or goes at once
        let motes = if p.night > 0.1 {
            lamps::FLIES
        } else if p.dir[1] < 0.4 {
            lamps::FLIES_LOW
        } else {
            lamps::FLIES_DAY
        };
        pass.draw(0..6, 0..motes);
        // from where on it shines: `lamp.wgsl` has the same number
        if on_page && self.effort.extras && p.night > 0.12 {
            pass.set_pipeline(&self.programs.near.lamp);
            pass.draw(0..6, 0..4);
        }
    }
}

/// Where starlings gather, so that they are seen from the place where the visitor is.
fn roost(world: &World, visit: &Visit) -> Roost {
    let v = &VIEWS[visit.view];
    let (s, c) = (v.yaw + visit.aside.framed).sin_cos();
    let (x, z) = (v.x + s * 170., v.z - c * 170.);
    let ground = (world.land.height(v.x, v.z) + v.eye).max(world.land.height(x, z));
    Roost { at: [x, ground + 20. + 100. * v.pitch.max(0.), z], right: [c, s] }
}

/// How many there are in the buffers of a frame.
struct Counts<'a> {
    birds: u32,
    gulls: u32,
    bursts: u32,
    starlings: (u32, &'a BindGroup),
    petals: Option<&'a BindGroup>,
    /// Where each kind of flower begins, and where the last one ends.
    blooms: [u32; KINDS + 1],
}

fn bind_world(gpu: &Gpu, layouts: &Layouts, shades: &[TextureView; 2], panorama: &Panorama) -> [BindGroup; 3] {
    let shadow = gpu.device.create_sampler(&SamplerDescriptor {
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        compare: Some(CompareFunction::LessEqual),
        ..Default::default()
    });
    let round = gpu.device.create_sampler(&SamplerDescriptor {
        address_mode_u: AddressMode::Repeat,
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        ..Default::default()
    });
    [0, 1, 2].map(|i| {
        gpu.bind(
            "world",
            &layouts.world,
            &[
                (0, BindingResource::Sampler(&shadow)),
                (1, BindingResource::TextureView(&shades[0])),
                (2, BindingResource::TextureView(&shades[1])),
                (3, BindingResource::Sampler(&round)),
                (4, BindingResource::TextureView(&panorama.views[i])),
                (5, BindingResource::TextureView(&panorama.views[(i + 1) % 3])),
            ],
        )
    })
}
