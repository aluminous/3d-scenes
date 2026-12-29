//! One step of the scene: lets time pass, then works out every number the drawing code needs for the next picture.
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::ops::Range;
use std::sync::Arc;

use bytemuck::Zeroable;
use glam::{DMat3, DMat4, DVec2, DVec3, DVec4, EulerRot, Mat4, Vec4, dvec2, dvec3, dvec4};
use grow::noise::{Rng, clamp01, lerp, smooth};
use grow::world::{HALF, Lamp, World};

use crate::camera::{Lens, Mode, Rig, facing};
use crate::frame::Frame;
use crate::sky::{LATITUDE, Light, MOON_E, SUN_E, lighting};
use crate::state::{Air, Quality, State, Tier, Weather, ease};

/// The snowy country, by its place in `grow::world::BIOMES`.
const BOREAL: usize = 3;
/// Which way the wind blows, along x and z.
const WIND: DVec2 = dvec2(0.8, 0.6);

/// Everything the drawing code needs for one picture.
pub struct Step {
    /// For the scene, and for the picture that is made from it, which may have more pixels.
    pub frame: Frame,
    pub picture: Frame,
    /// The size that the picture would have if no share had taken pixels from it.
    pub whole: (u32, u32),
    pub quality: Quality,
    /// Seconds since the last picture.
    pub dt: f64,
    pub cam: DVec3,
    /// The edges of the view as normal and offset, positive inside: left, right, bottom, top, near, far.
    pub planes: [DVec4; 6],
    /// For the near and the far shadow map that are being drawn: world to clip space with y turned over, and world to
    /// the light's own axes.
    pub shadow_vp: [Mat4; 2],
    pub shadow_view: [DMat4; 2],
    pub shadows: ShadowWork,
    /// Nothing from the last picture can be used again.
    pub snap: bool,
    pub birds: bool,
    /// The triangles of a new bolt of lightning, and whether the last one still shows.
    pub bolt: Option<Vec<[f32; 3]>>,
    pub show_bolt: bool,
    /// Whether snowflakes are in the air, and the share of them that is drawn.
    pub snowing: bool,
    pub flakes: f32,
    pub thunder: Option<Thunder>,
}

/// Metres from the middle of the near and of the far shadow map to its edge.
pub const SHADOW_REACH: [f64; 2] = [30.0, 165.0];

/// What is to be drawn of the shadow maps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShadowWork {
    pub near: bool,
    /// The far map is drawn in several frames: this is the share of it for this frame, from 0 to 1. A new one starts at
    /// 0, and takes the place of the old one when it reaches 1.
    pub far: Range<f32>,
}

/// Whether a picture of one size, made larger or smaller, is one of the other. Sizes are rounded to whole pixels.
fn same_shape((w, h): (u32, u32), (width, height): (u32, u32)) -> bool {
    let [w, h, width, height] = [w, h, width, height].map(f64::from);
    w > 0.0 && (w * height - h * width).abs() <= (w + h + width + height) * 0.5 + 0.5
}

impl ShadowWork {
    pub fn starts_far(&self) -> bool {
        self.far.start == 0.0 && self.far.end > 0.0
    }

    pub fn finishes_far(&self) -> bool {
        self.far.end == 1.0
    }
}

/// A clap of thunder, to be heard `delay` seconds from now. `near` is 1 overhead and 0 far away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thunder {
    pub delay: f64,
    pub near: f64,
}

/// What there is to hear, most of it from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundMix {
    pub wind: f64,
    pub gust: f64,
    pub rain: f64,
    pub snow: f64,
    pub wet: f64,
    pub day: f64,
    pub night: f64,
    pub morning: bool,
    pub water: f64,
}

/// One exact moment, for tests and thumbnails: everything that otherwise comes from time passing.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub pos: DVec3,
    pub yaw: f64,
    pub pitch: f64,
    pub lens: Lens,
    pub focus: f64,
    pub hour: f64,
    pub weather: Weather,
    pub air: Air,
    pub wet: f64,
    pub pool: f64,
    pub snow: f64,
    pub ev: f64,
    pub time: f64,
    pub gust: DVec2,
    /// Frames drawn so far; only their remainder by 64 matters.
    pub jit: u32,
    pub flown: f64,
    pub drift: DVec2,
    pub shut: f64,
}

/// The scene: its state, its camera and the light, moving on one picture at a time.
pub struct Engine {
    pub s: State,
    pub rig: Rig,
    pub quality: Quality,
    /// How many pixels to draw, as a share along an edge: of what the scene has by itself at this quality or, if `native`,
    /// of what the screen has. Whoever shows the scene decides, and may change it between any two pictures.
    pub share: f64,
    pub native: bool,
    /// Whatever moves by itself stands still: wind, weather, and the camera on tour. One can still walk and look around.
    pub paused: bool,
    /// How many pixels the screen has for one point of the page.
    pub dpr: f64,
    /// Somebody has decided how many pixels to draw: all that `dpr` asks for, however long that takes.
    pub exact: bool,
    /// What a live wallpaper gets to know: which page of the home screen shows, from the first (0) to the last (1), and
    /// how far the device is tilted to the right and up, -1 to 1. The view follows both a little.
    pub page: f64,
    pub tilt: [f64; 2],
    /// How far it has followed them to the right and up. On the first and the last page that is 1 to the side, and a
    /// tilt adds less than that.
    sway: DVec2,

    world: Arc<World>,
    rng: Rng,
    light: Light,
    /// The hour and cloud cover that `light` belongs to.
    lit: (i64, i64),
    /// Frames since the start.
    frames: u32,
    flow: Flow,
    /// Where the shaders begin to count, see `count_afresh`.
    origin: Flow,
    /// Exposure time for streaks of rain and snow, in seconds.
    shut: f64,
    aurora: f64,
    chill: f64,
    storm: Storm,
    /// Seconds until the weather changes by itself.
    change: f64,
    /// The near and the far shadow map in use, and the far one that is being drawn.
    shadows: [Shadow; 2],
    coming: Shadow,
    /// Frames since work on that one began, how many the near map lasts meanwhile (`Quality::near`, or more), and whether
    /// there was a light to cast shadows in the last frame.
    turn: u32,
    near: u32,
    sun_was_on: bool,
    snap: bool,
    /// Pictures blended into the current one.
    age: u32,
    last: Last,
}

/// All that keeps growing: seconds since the start, and how far the wind has carried the gusts, blown leaves and snow.
#[derive(Clone, Copy, Debug, Default)]
struct Flow {
    time: f64,
    gust: DVec2,
    drift: DVec2,
    flown: f64,
}

impl Flow {
    fn since(&self, start: &Flow) -> Flow {
        Flow {
            time: self.time - start.time,
            gust: self.gust - start.gust,
            drift: self.drift - start.drift,
            flown: self.flown - start.flown,
        }
    }
}

/// What has to be remembered from one picture to the next.
#[derive(Clone, Copy, Default)]
struct Last {
    size: (u32, u32),
    eye: DVec3,
    vel: DVec3,
    /// `View::steady`.
    steady: DMat4,
}

impl Engine {
    /// `chance` decides what the tour shows, how the weather changes, and where lightning strikes.
    pub fn new(world: Arc<World>, tier: Tier, chance: u32) -> Self {
        let s = State::new(tier);
        Engine {
            s,
            rig: Rig::new(world.clone(), chance.wrapping_add(1)),
            quality: tier.quality(),
            share: 1.0,
            native: false,
            paused: false,
            dpr: 1.0,
            exact: false,
            page: 0.5,
            tilt: [0.0; 2],
            sway: DVec2::ZERO,
            world,
            rng: Rng::new(chance),
            light: lighting(s.hour, s.air.cover),
            lit: light_key(&s),
            frames: 0,
            flow: Flow::default(),
            origin: Flow::default(),
            shut: 0.02,
            aurora: 0.0,
            chill: 0.0,
            storm: Storm::default(),
            change: 40.0,
            shadows: [Shadow::default(); 2],
            coming: Shadow::default(),
            turn: 0,
            near: 1,
            sun_was_on: false,
            snap: true,
            age: 0,
            last: Last::default(),
        }
    }

    pub fn world(&self) -> &Arc<World> {
        &self.world
    }

    pub fn light(&self) -> &Light {
        &self.light
    }

    pub fn set_world(&mut self, world: Arc<World>) {
        self.rig.set_world(world.clone());
        self.world = world;
        self.snap();
    }

    /// Changes how much work goes into the picture. Maps and textures keep the sizes they were made with.
    pub fn set_tier(&mut self, tier: Tier) {
        let Quality { shadow_size, cloud_size, texture_size, effects, .. } = self.quality;
        self.quality = Quality { shadow_size, cloud_size, texture_size, effects, ..tier.quality() };
        self.s.tier = tier;
        self.turn = 0;
    }

    /// How many pixels the picture and the scene have for one point of the page. A smaller share takes them from the
    /// scene, and by its square root from the picture too, as the lens and the film cost the same for every pixel of that.
    /// A native share leaves the picture as it is, or lets it grow where it asks for a scene that is larger.
    fn densities(&self) -> (f64, f64) {
        if self.exact {
            return (self.dpr, self.dpr);
        }
        let Quality { dpr, scene_dpr, scale, .. } = self.quality;
        let picture = self.dpr.min(dpr);
        if self.native {
            let scene = self.dpr * self.share;
            (picture.max(scene), scene)
        } else {
            let scene = self.dpr.min(scene_dpr) * scale * self.share;
            ((picture * self.share.sqrt()).max(scene), scene)
        }
    }

    /// The size of the picture in pixels, for a view of `width` by `height` points.
    pub fn resolution(&self, width: f64, height: f64) -> (u32, u32) {
        let (k, _) = self.densities();
        (pixels(width * k), pixels(height * k))
    }

    /// The size of the scene for a picture of such a size.
    fn scene_size(&self, (width, height): (u32, u32)) -> (u32, u32) {
        let (picture, scene) = self.densities();
        let share = scene / picture;
        (pixels(f64::from(width) * share), pixels(f64::from(height) * share))
    }

    /// The size of such a picture if the share took nothing from it.
    fn whole_size(&self, size: (u32, u32)) -> (u32, u32) {
        let more = if self.native || self.exact { 1.0 } else { self.dpr.min(self.quality.dpr) / self.densities().0 };
        let [width, height] = [size.0, size.1].map(|side| pixels(f64::from(side) * more.max(1.0)));
        (width, height)
    }

    /// Starts the next picture afresh, after a jump in place or time.
    pub fn snap(&mut self) {
        self.snap = true;
    }

    /// Goes to one exact moment and stops the clock there.
    pub fn pose(&mut self, p: &Pose) {
        self.rig.hold(p.pos, p.yaw, p.pitch, p.lens, p.focus);
        self.s = State {
            hour: p.hour,
            play: false,
            weather: p.weather,
            auto: false,
            air: p.air,
            wet: p.wet,
            pool: p.pool,
            snow: p.snow,
            flash: 0.0,
            ev: p.ev,
            ..self.s
        };
        self.frames = p.jit;
        self.flow = Flow { time: p.time, gust: p.gust, drift: p.drift, flown: p.flown };
        self.origin = Flow::default();
        self.shut = p.shut;
        self.storm = Storm::default();
        self.snap();
    }

    /// Lets `dt` seconds pass and works out the next picture, `width` by `height` pixels (see `resolution`).
    pub fn update(&mut self, dt: f64, width: u32, height: u32) -> Step {
        let dt = if dt > 0.0 { dt.min(0.1) } else { 0.0 }; // some clocks step back a little
        self.frames = self.frames.wrapping_add(1);
        let passing = if self.paused { 0.0 } else { dt };
        self.wander(passing);
        self.s.pass(passing);
        self.blow(passing);
        self.follow_light();

        let on_tour = self.rig.mode == Mode::Tour;
        self.rig.update(if on_tour { passing } else { dt }, self.light.dir, self.s.calm);
        if self.rig.cut {
            self.snap();
        }
        self.arrive(dt);
        self.follow_screen(dt);
        let Strike { bolt, thunder } = self.lightning(passing);
        self.count_afresh();

        let size = (width, height);
        self.age = if self.snap || !same_shape(self.last.size, size) { 0 } else { self.age + 1 };
        let view = View::new(&self.rig, self.sway, size, self.scene_size(size), self.frames);
        let now = self.remember(&view, dt);
        let last = if self.snap { now } else { self.last };
        self.last = now;

        let sun_on = self.light.key.element_sum() > 0.0005 && self.s.air.cover < 0.95;
        let shadows = if sun_on { self.aim_shadows() } else { ShadowWork::default() };
        self.sun_was_on = sun_on;

        let air = &self.s.air;
        let frame = self.frame(&view, &last, sun_on, dt);
        Step {
            frame,
            picture: view.of_picture(frame),
            whole: self.whole_size(size),
            quality: Quality { near: self.near, ..self.quality },
            dt,
            cam: view.eye,
            planes: view.planes(),
            shadow_vp: [self.shadows[0], self.coming].map(|s| turned_over(s.clip).as_mat4()),
            shadow_view: [self.shadows[0], self.coming].map(|s| s.view),
            shadows,
            snap: std::mem::take(&mut self.snap),
            birds: self.light.day > 0.12 && air.rain + air.snow < 0.7,
            bolt,
            show_bolt: self.s.flash > 0.03 && !self.storm.hidden,
            snowing: air.snow > 0.01 || air.rain > 0.02 && self.chill > 0.05,
            flakes: lerp(0.42, 1.0, smooth(0.6, 1.35, air.wind)) as f32,
            thunder,
        }
    }

    /// What there is to hear where the camera is.
    pub fn sound(&self) -> SoundMix {
        let (air, cold, p) = (&self.s.air, self.cold(), self.rig.pos);
        SoundMix {
            wind: air.wind,
            gust: self.squall(),
            rain: air.rain * (1.0 - cold),
            snow: air.snow.max(air.rain * cold),
            wet: self.s.wet * (1.0 - cold),
            day: self.light.day,
            night: 1.0 - self.light.day,
            morning: self.s.hour > 4.5 && self.s.hour < 9.0,
            water: clamp01(1.0 - (self.world.height_at(p.x, p.z) - 0.5) / 4.0),
        }
    }

    /// Focuses on whatever is at a point of the last picture, -1 to 1 with y up, and holds that distance. On tour the
    /// focus belongs to the director.
    pub fn focus_at(&mut self, x: f64, y: f64) -> Option<f64> {
        if self.rig.mode == Mode::Tour {
            return None;
        }
        let d = self.last.steady.inverse().project_point3(dvec3(x, y, 0.5)).normalize();
        self.rig.manual_focus = Some(self.rig.ray(d));
        self.rig.manual_focus
    }

    // ------------------------------------------------------------------------------------------------ time passing

    /// Every now and then lets the shaders count time from zero again, and all that the wind has moved: after some hours
    /// their short numbers could not tell one moment from the next. Clouds and rain jump then, so this waits for a cut,
    /// but not forever.
    fn count_afresh(&mut self) {
        let hours = (self.flow.time - self.origin.time) / 3600.0;
        if hours > 6.0 || hours > 1.0 && self.snap {
            self.origin = self.flow;
            self.snap();
        }
    }

    /// Lets the view follow the pages of the home screen and the tilt of the device, without a jerk.
    fn follow_screen(&mut self, dt: f64) {
        let page = dvec2(self.page.clamp(0.0, 1.0) * 2.0 - 1.0, 0.0);
        let tilt = if self.s.calm { DVec2::ZERO } else { DVec2::from(self.tilt).clamp(-DVec2::ONE, DVec2::ONE) };
        let wish = page + tilt * dvec2(0.6, 1.0);
        self.sway = if self.snap { wish } else { self.sway.lerp(wish, ease(5.0, dt)) };
    }

    /// Changes the weather now and then, if it is left to itself.
    fn wander(&mut self, dt: f64) {
        if !self.s.auto {
            return;
        }
        self.change -= dt;
        if self.change < 0.0 {
            self.change = 45.0 + self.rng.next() * 30.0;
            let next = self.s.weather.next();
            self.s.weather = next[self.rng.below(next.len())];
        }
    }

    /// Moves everything the wind carries.
    fn blow(&mut self, dt: f64) {
        let wind = self.s.air.wind;
        self.flow.time += dt;
        self.flow.gust += WIND * (2.0 + wind * 9.0) * dt;
        self.flow.drift += WIND * wind * dt;
        self.flow.flown += self.snow_speed() * dt;
        // streaks as long as the frame, so that they join up at low frame rates
        self.shut = lerp(self.shut, dt.clamp(1.0 / 55.0, 1.0 / 24.0), ease(6.32, dt));
    }

    /// Metres a second: a flake idles in a breeze and tears past in a gale.
    fn snow_speed(&self) -> f64 {
        let wind = self.s.air.wind;
        1.7 * wind + 2.5 * wind.powf(3.5)
    }

    /// The squall everyone shares, 0 to 1: it thickens the fog, and one hears it howl.
    fn squall(&self) -> f64 {
        let t = self.flow.time;
        0.5 + 0.5 * (t * 0.37 + 1.7 * (t * 0.16).sin()).sin()
    }

    fn lightning(&mut self, dt: f64) -> Strike {
        let overhead = self.s.weather == Weather::Storm && self.s.air.cover > 0.85;
        let strike =
            if overhead { self.storm.strike(dt, &self.rig, &self.world, &mut self.rng) } else { Strike::default() };
        let strength = if self.s.calm { 0.12 } else { 0.55 };
        self.s.flash = self.s.flash.max(self.storm.flicker(dt, &mut self.rng) * strength);
        strike
    }

    /// Finds the light for the hour and the clouds, and tells the director about it.
    fn follow_light(&mut self) {
        let key = light_key(&self.s);
        if key != self.lit {
            self.lit = key;
            self.light = lighting(self.s.hour, self.s.air.cover);
        }
        let sun = self.light.sun;
        self.rig.dusk = sun.y < 0.1;
        // the sky glows where the sun goes down, and long afterwards the lightest part of it is in the west
        self.rig.glow = if sun.y > -0.22 { sun.with_y(0.0).normalize() } else { dvec3(-0.96, 0.0, -0.05) };
    }

    /// Looks up which country the camera is in now, and how cold it is there. The snowy one has an aurora at night.
    fn arrive(&mut self, dt: f64) {
        self.s.biome = self.world.biome_of(self.rig.pos.x, self.rig.pos.z);
        let hour = self.s.hour;
        let late = if hour > 12.0 { smooth(21.2, 23.2, hour) } else { smooth(4.2, 2.6, hour) };
        let aurora = if self.s.biome == BOREAL { late * (1.0 - self.s.air.cover * 0.6) } else { 0.0 };
        let p = self.rig.pos;
        let chill = self.world.bio_at(p.x, p.z, BOREAL) + smooth(55.0, 75.0, self.world.height_at(p.x, p.z));
        let share = if self.snap { 1.0 } else { ease(3.08, dt) };
        self.aurora = lerp(self.aurora, aurora, share);
        self.chill = lerp(self.chill, chill, share);
    }

    /// How cold it is where the camera is: above about 0.5 rain falls as snow.
    pub fn chill(&self) -> f64 {
        self.chill
    }

    /// The share of the rain that falls as snow.
    fn cold(&self) -> f64 {
        clamp01((self.chill - 0.35) * 4.0)
    }

    /// Decides which part of the shadow maps is due, and points them at the land in front of the camera.
    fn aim_shadows(&mut self) -> ShadowWork {
        let work = if self.snap || !self.sun_was_on {
            self.turn = 0;
            ShadowWork { near: true, far: 0.0..1.0 }
        } else {
            let Quality { near, far, .. } = self.quality;
            if self.turn == 0 {
                // Only here, or a part of the far map would be left out. With fewer pixels than usual the near one takes
                // turns with it at every quality, as shadow maps have no pixels to save
                let fewer = self.share < 1.0 && !self.native && !self.exact;
                self.near = if fewer { near.max(2) } else { near };
            }
            let near = self.near;
            let (turn, part, parts) = (self.turn, self.turn / near, far / near);
            self.turn = (turn + 1) % far;
            let share = |parts_done: u32| parts_done as f32 / parts as f32;
            let far_is_due = turn % near == near - 1;
            ShadowWork { near: turn % near == 0, far: if far_is_due { share(part)..share(part + 1) } else { 0.0..0.0 } }
        };
        let (eye, ahead) = (self.rig.pos, facing(self.rig.yaw) * 0.62);
        let ground = |p: DVec3| self.world.height_at(p.x, p.z);
        let anchor = (eye / 24.0).round() * 24.0;
        let anchor = anchor.with_y(ground(anchor).round());
        let cover = |middle, half| Shadow::new(middle, half, self.light.dir, anchor, self.quality.shadow_size);

        let [near_reach, far_reach] = SHADOW_REACH;
        let near = eye + ahead * near_reach;
        let near = work.near.then(|| cover(near.with_y(eye.y.min(ground(near) + 14.0)), near_reach));
        let far = eye + ahead * far_reach;
        let far = work.starts_far().then(|| cover(far.with_y(ground(far) + 8.0), far_reach));
        self.shadows[0] = near.unwrap_or(self.shadows[0]);
        self.coming = far.unwrap_or(self.coming);
        if work.finishes_far() {
            self.shadows[1] = self.coming;
        }
        work
    }

    fn remember(&self, view: &View, dt: f64) -> Last {
        let moved = view.eye - self.last.eye;
        let jumped = self.snap || moved.length() > 4.0;
        let vel = self.last.vel.lerp(moved / dt.max(0.004), ease(12.0, dt)).clamp_length_max(12.0);
        Last {
            size: (view.picture.x as u32, view.picture.y as u32),
            eye: view.eye,
            vel: if jumped { DVec3::ZERO } else { vel },
            steady: view.steady,
        }
    }

    // ------------------------------------------------------------------------------------------ filling in the frame

    fn frame(&self, view: &View, last: &Last, sun_on: bool, dt: f64) -> Frame {
        let mut frame = Frame::zeroed();
        self.put_view(&mut frame, view, last);
        self.put_light(&mut frame, sun_on);
        self.put_weather(&mut frame);
        self.put_lens(&mut frame, view, dt);
        self.put_sun(&mut frame, view);
        self.put_effects(&mut frame);
        self.put_flow(&mut frame);
        frame
    }

    fn put_view(&self, f: &mut Frame, v: &View, last: &Last) {
        f.view_proj = turned_over(v.world_to_clip()).as_mat4();
        f.inv = v.clip.inverse().as_mat4();
        f.vp = v.clip.as_mat4();
        f.cur = v.steady.as_mat4();
        f.prev = last.steady.as_mat4();
        f.shift = (v.eye - last.eye).as_vec3();
        f.cam = v.eye.as_vec3();
        f.cam_v = self.last.vel.as_vec3();
        f.fwd = v.ahead.as_vec3();
        f.half_cot = (0.5 / v.tan) as f32;
        v.measure(f, v.size);
        f.aspect = (v.picture.x / v.picture.y) as f32;
        f.jit = (self.frames % 64) as f32;
        f.jitter = v.jitter.as_vec2();
        f.sharp = (v.size.y / v.picture.y) as f32;
        f.bias = f.sharp.log2();
        f.reset = f32::from(self.age == 0);
        f.age = self.age as f32;
    }

    fn put_light(&self, f: &mut Frame, sun_on: bool) {
        let l = &self.light;
        f.l = l.dir.as_vec3();
        f.sun = l.key.as_vec3();
        f.s = l.sun.as_vec3();
        f.m = l.moon.as_vec3();
        f.sun_e = SUN_E.as_vec3();
        f.moon_e = MOON_E.as_vec3();
        f.sun_disc = l.sun_disc.as_vec3();
        f.cloud_l = l.cloud_dir.as_vec3();
        f.cloud_sun = l.cloud_key.as_vec3();
        f.cirrus = l.cirrus.as_vec3();
        f.amb = l.amb.map(padded);
        f.fog_amb = ([0, 1, 2, 4, 5].map(|side| l.amb[side]).into_iter().sum::<DVec3>() * 0.115).as_vec3();
        f.night = (1.0 - l.day) as f32;
        f.dark = l.stars as f32;
        f.aurora = self.aurora as f32;
        let pole = dvec3(0.0, LATITUDE.sin(), -LATITUDE.cos());
        let stars = DMat3::from_axis_angle(pole, l.turn);
        f.star = [stars.x_axis, stars.y_axis, stars.z_axis].map(padded);

        f.shadow_on = f32::from(sun_on);
        [f.m0, f.m1] = self.shadows.map(|s| s.to_texture().as_mat4());
        let dusk = smooth(0.07, -0.06, l.sun.y);
        let gloom = smooth(0.9, 1.0, self.s.air.cover) * 0.5;
        f.lamp_on = (dusk.max(gloom) * 2.4) as f32;
        f.lamp = nearest_lamps(&self.world.lamps, self.rig.pos);
    }

    fn put_weather(&self, f: &mut Frame) {
        let Air { cover, fog, fog_height, mist, haze, rain, snow, wind } = self.s.air;
        f.wind = WIND.extend(wind).as_vec3();
        f.wet = self.s.wet as f32;
        f.pool = self.s.pool as f32;
        f.snow = self.s.snow as f32;
        f.rain = rain as f32;
        f.cover = cover as f32;
        f.cold = self.cold() as f32;
        f.flash_dir = self.storm.towards.as_vec3();
        // at night the eye is wide open, so lightning needs far less light to dazzle
        f.flash = (self.s.flash * (self.light.meter * 30.0).clamp(0.05, 1.0)) as f32;
        f.bolt = f.flash;

        // in a blizzard each gust closes the view and lets it open again
        let gale = smooth(0.75, 1.4, wind);
        let wall = 1.0 + gale * snow * (1.7 * self.squall().powi(2) - 0.5);
        let morning = smooth(4.5, 6.0, self.s.hour) * smooth(9.5, 7.2, self.s.hour);
        f.blow = gale as f32;
        f.fog = dvec4(fog * wall, fog_height, mist + morning * 0.003, 0.0).as_vec4();
        f.haze = (haze + morning * 0.0012) as f32;
        f.vol_max = 190.0;
        f.vol_steps = self.quality.vol as f32;

        // a rainbow needs drops in the air, a gap in the clouds and the sun up
        let shower = clamp01(rain * 1.6) * smooth(0.8, 0.55, cover);
        let after = smooth(0.35, 0.8, self.s.wet) * smooth(0.6, 0.45, cover) * 0.5;
        f.bow = ((shower + after) * smooth(0.01, 0.06, self.light.sun.y)) as f32;
    }

    fn put_lens(&self, f: &mut Frame, v: &View, dt: f64) {
        let (rig, light, air) = (&self.rig, &self.light, &self.s.air);
        let focal = rig.focal / 1000.0;
        // pixels of blur for something far behind the focus, on film 24 mm high
        let blur = focal * focal / rig.f / (rig.focus - focal).max(0.05) * (v.picture.y / 0.024) * 0.5;
        let widest = v.picture.y * 0.0125;
        f.focus = rig.focus as f32;
        f.aperture = (blur / widest) as f32;
        f.max_coc = widest as f32;
        f.tile = ((widest + 1.0) * 2.0).log2().ceil().exp2() as f32;
        f.coc_k = if self.quality.dof { blur as f32 } else { 0.0 };
        f.ao_on = f32::from(self.quality.ao);
        f.parallax = f.ao_on;
        f.black = rig.black as f32;

        f.tone = (0.25 / light.meter) as f32;
        f.meter_k = if self.snap { 1.0 } else { ease(0.9, dt) as f32 };
        f.meter_hint = light.meter as f32;
        f.key = light.key18 as f32;
        f.night_eye = light.night_eye as f32;
        f.grain = lerp(0.026, 0.009, light.day) as f32;
        let gloom = smooth(0.7, 1.0, air.cover) * 0.45 + air.rain * 0.25;
        f.ev = (self.s.ev + (self.s.snow * 0.75 - gloom) * light.day) as f32;
        // on tour someone wipes the lens
        let wiped = if rig.mode == Mode::Tour { 0.45 } else { 0.8 };
        let drops = clamp01(air.rain * 1.3 - 0.35 - self.cold() * 0.5) * wiped;
        f.drops = if self.s.calm { 0.0 } else { drops as f32 };
    }

    /// The sun on the picture, and the star it makes there when the lens is stopped down.
    fn put_sun(&self, f: &mut Frame, v: &View) {
        let light = &self.light;
        f.sun_k = (light.meter * 9.0) as f32;
        let p = v.clip * light.sun.extend(0.0);
        if p.w <= 0.0 || light.sun.y <= -0.012 {
            return;
        }
        let (x, y) = (p.x / p.w * 0.5 + 0.5, p.y / p.w * 0.5 + 0.5);
        let inside = smooth(-0.02, 0.03, x.min(1.0 - x).min(y).min(1.0 - y));
        let disc = light.sun_disc;
        let tint = disc / disc.max_element().max(1e-4) * dvec3(1.0, 0.97, 0.9) + dvec3(0.0, 0.03, 0.1);
        f.sun_px = dvec3(x, y, inside * smooth(4.0, 11.0, self.rig.f)).as_vec3();
        f.sun_c = (tint * light.meter * 150.0).as_vec3();
        f.sun_full = (disc * 420.0).as_vec3();
    }

    /// How much there is of each falling or drifting thing.
    fn put_effects(&self, f: &mut Frame) {
        let Air { rain, snow, wind, .. } = self.s.air;
        let bare = 1.0 - self.s.snow;
        f.shut = self.shut as f32;
        f.fly = self.snow_speed() as f32;
        f.amt_leaf = 1.0;
        f.amt_rain = rain.powf(0.8) as f32;
        f.amt_drip = (self.s.wet * if rain > 0.05 { 0.9 } else { 0.7 } * bare) as f32;
        f.amt_snow = snow as f32;
        f.amt_drift = smooth(0.7, 1.35, wind) as f32;
        f.amt_fire = ((1.0 - self.light.day) * (1.0 - rain) * bare) as f32;
    }

    fn put_flow(&self, f: &mut Frame) {
        let Flow { time, gust, drift, flown } = self.flow.since(&self.origin);
        f.time = time as f32;
        f.gust = dvec3(gust.x, 0.0, gust.y).as_vec3();
        f.drift = drift.as_vec2();
        f.flown = flown as f32;
    }
}

/// The hour and the clouds, rounded to steps too small to see.
fn light_key(s: &State) -> (i64, i64) {
    ((s.hour * 1e4).round() as i64, (s.air.cover * 1e4).round() as i64)
}

fn padded(v: DVec3) -> Vec4 {
    v.as_vec3().extend(0.0)
}

/// Turns the picture over: see `Frame::view_proj`.
fn turned_over(clip: DMat4) -> DMat4 {
    DMat4::from_scale(dvec3(1.0, -1.0, 1.0)) * clip
}

/// The four lamps nearest to the eye and how brightly each lights the scene, less and less from 40 to 70 metres.
fn nearest_lamps(lamps: &[Lamp], eye: DVec3) -> [Vec4; 4] {
    let mut nearest = [(f64::INFINITY, DVec3::ZERO); 4];
    for lamp in lamps {
        let place = dvec3(lamp.x, lamp.y - 0.1, lamp.z);
        let d = (dvec3(lamp.x, lamp.y, lamp.z) - eye).length_squared();
        let at = nearest.partition_point(|n| n.0 <= d);
        if at < nearest.len() {
            nearest[at..].rotate_right(1);
            nearest[at] = (d, place);
        }
    }
    nearest.map(|(d, place)| place.as_vec3().extend(smooth(70.0 * 70.0, 40.0 * 40.0, d) as f32))
}

// ----------------------------------------------------------------------------------------------------------- the view

/// The camera's matrices for one frame. They work on places relative to the eye, and to clip space with y up and depth
/// from 0 to 1.
struct View {
    eye: DVec3,
    /// Size of the picture and of the scene in pixels, and the tangent of half the angle they show from top to bottom.
    picture: DVec2,
    size: DVec2,
    tan: f64,
    /// `clip` moves the scene by a different fraction of a pixel each time, and `steady` does not.
    clip: DMat4,
    steady: DMat4,
    /// By how many of its pixels.
    jitter: DVec2,
    /// Where the camera looks.
    ahead: DVec3,
}

impl View {
    /// `sway` is how far the view follows the hand that holds the device, see `Engine::sway`.
    fn new(rig: &Rig, sway: DVec2, picture: (u32, u32), scene: (u32, u32), frame: u32) -> Self {
        let [picture, size] = [picture, scene].map(|(width, height)| dvec2(width.into(), height.into()));
        let aspect = picture.x / picture.y;
        let widen = if aspect < 1.0 { 1.25 } else { 1.0 }; // or an upright screen would see too little of the sides
        let tan = ((12.0 / rig.focal).atan() * widen).tan();
        // a small step to the side makes near things slide past those farther away
        let right = facing(rig.yaw - FRAC_PI_2);
        let step = right * sway.x * 0.35 + DVec3::Y * sway.y * 0.12;
        let (yaw, pitch) = (rig.yaw - sway.x * 0.09, rig.pitch + sway.y * 0.05);
        // the camera looks along its own -z
        let turn = DMat4::from_euler(EulerRot::YXZ, yaw + PI, pitch, rig.roll).transpose();
        // everywhere within a pixel, until each pixel of the picture has been looked at some 16 times
        let count = (16.0 * (picture.y / size.y).powi(2)).ceil() as u32;
        let i = frame % count + 1;
        let jitter = dvec2(halton(i, 2), halton(i, 3));
        View {
            eye: rig.pos + step,
            picture,
            size,
            tan,
            clip: perspective(tan, aspect, jitter * 2.0 / size) * turn,
            steady: perspective(tan, aspect, DVec2::ZERO) * turn,
            jitter,
            ahead: -turn.row(2).truncate(),
        }
    }

    /// Notes how many pixels there are, and what they measure a metre away.
    fn measure(&self, f: &mut Frame, size: DVec2) {
        f.res = size.as_vec2();
        f.px = size.recip().as_vec2();
        f.pix = (2.0 * self.tan / size.y) as f32;
    }

    /// What changes when the scene has been drawn and the picture is made from it: its size, and that it holds still.
    fn of_picture(&self, scene: Frame) -> Frame {
        let mut f = Frame { vp: scene.cur, inv: self.steady.inverse().as_mat4(), ..scene };
        self.measure(&mut f, self.picture);
        f
    }

    fn world_to_clip(&self) -> DMat4 {
        self.clip * DMat4::from_translation(-self.eye)
    }

    fn planes(&self) -> [DVec4; 6] {
        let m = self.world_to_clip();
        let (x, y, z, w) = (m.row(0), m.row(1), m.row(2), m.row(3));
        [w + x, w - x, w + y, w - y, z, w - z].map(|plane| plane / plane.truncate().length())
    }
}

/// A picture that shows `tan` up and down for each metre of distance, moved by `shift` in clip space.
fn perspective(tan: f64, aspect: f64, shift: DVec2) -> DMat4 {
    const NEAR: f64 = 0.12;
    const FAR: f64 = 9000.0;
    let depth = FAR / (NEAR - FAR);
    DMat4::from_cols(
        DVec4::X / (tan * aspect),
        DVec4::Y / tan,
        dvec4(shift.x, shift.y, depth, -1.0),
        DVec4::Z * depth * NEAR,
    )
}

/// So many whole pixels, but never too few to work with.
fn pixels(wanted: f64) -> u32 {
    wanted.round().max(16.0) as u32
}

/// The `i`th of a row of numbers from -0.5 to 0.5 that fill the range evenly however many are taken.
fn halton(mut i: u32, base: u32) -> f64 {
    let (mut share, mut sum) = (1.0, 0.0);
    while i > 0 {
        share /= f64::from(base);
        sum += share * f64::from(i % base);
        i /= base;
    }
    sum - 0.5
}

// -------------------------------------------------------------------------------------------------------- the shadows

/// What one shadow map covers: a square of land in front of the camera, seen from the light.
#[derive(Clone, Copy, Default)]
struct Shadow {
    /// World to the light's own axes, with z towards the light.
    view: DMat4,
    /// World to clip space, y up and depth from 0 to 1.
    clip: DMat4,
}

impl Shadow {
    /// Covers `half` metres to each side of `middle`. It moves in whole texels from `anchor`, a fixed point near the
    /// viewer, so that edges hold still while the sun turns.
    fn new(middle: DVec3, half: f64, light: DVec3, anchor: DVec3, texels: u32) -> Self {
        let across = DVec3::Z.cross(light).normalize();
        let up = light.cross(across);
        let texel = 2.0 * half / f64::from(texels);
        let mut eye = middle + light * 450.0;
        for axis in [across, up] {
            let off = axis.dot(eye - anchor);
            eye += axis * ((off / texel).round() * texel - off);
        }
        let turn = DMat3::from_cols(across, up, light).transpose();
        let view = DMat4::from_mat3_translation(turn, turn * -eye);
        Shadow { view, clip: orthographic(half) * view }
    }

    /// World to texture coordinates and depth.
    fn to_texture(self) -> DMat4 {
        DMat4::from_translation(dvec3(0.5, 0.5, 0.0)) * DMat4::from_scale(dvec3(0.5, 0.5, 1.0)) * self.clip
    }
}

/// A picture without perspective, `half` metres to each side.
fn orthographic(half: f64) -> DMat4 {
    const NEAR: f64 = 1.0;
    const FAR: f64 = 900.0;
    let depth = 1.0 / (NEAR - FAR);
    DMat4::from_translation(DVec3::Z * depth * NEAR) * DMat4::from_scale(dvec3(1.0 / half, 1.0 / half, depth))
}

// ------------------------------------------------------------------------------------------------------- the lightning

struct Storm {
    /// Seconds to the next strike, and to each flicker still to come from the last one.
    next: f64,
    flickers: Vec<f64>,
    /// Where the last one was: 1 overhead, 0 far away; and in which direction.
    near: f64,
    towards: DVec3,
    /// It stayed inside the clouds, and lit them up without a bolt.
    hidden: bool,
}

impl Default for Storm {
    fn default() -> Self {
        Storm { next: 6.0, flickers: Vec::new(), near: 0.0, towards: DVec3::Y, hidden: false }
    }
}

#[derive(Default)]
struct Strike {
    bolt: Option<Vec<[f32; 3]>>,
    thunder: Option<Thunder>,
}

impl Storm {
    /// Counts down to the next strike and lets it happen.
    fn strike(&mut self, dt: f64, rig: &Rig, world: &World, rng: &mut Rng) -> Strike {
        self.next -= dt;
        if self.next >= 0.0 {
            return Strike::default();
        }
        self.next = 5.0 + rng.next() * 9.0;
        self.flickers = vec![0.0, 0.11 + rng.next() * 0.08, 0.3 + rng.next() * 0.15];
        let in_view = rng.next() < 0.7;
        let heading = if in_view { rig.yaw + (rng.next() - 0.5) * 1.1 } else { rng.next() * TAU };
        let d = 380.0 + rng.next() * 900.0;
        let way = facing(heading) * d;
        self.towards = way.with_y(320.0).normalize();
        self.near = 1.0 - d / 1400.0;
        self.hidden = rng.next() < 0.35;

        const SPEED_OF_SOUND: f64 = 343.0;
        let thunder = Thunder { delay: d / SPEED_OF_SOUND, near: self.near * if self.hidden { 0.5 } else { 1.0 } };
        let foot = rig.pos + way;
        let on_map = |v: f64| v.clamp(8.0 - HALF, HALF - 8.0);
        let ground = world.height_at(on_map(foot.x), on_map(foot.z));
        let bolt = (!self.hidden).then(|| Bolt::draw(foot.with_y(ground), way, rng));
        Strike { bolt, thunder: Some(thunder) }
    }

    /// The brightest flicker that falls into these `dt` seconds.
    fn flicker(&mut self, dt: f64, rng: &mut Rng) -> f64 {
        let strength = 0.6 + self.near * 0.8;
        let mut brightest: f64 = 0.0;
        self.flickers.retain_mut(|wait| {
            *wait -= dt;
            if *wait <= 0.0 {
                brightest = brightest.max(strength * (0.6 + rng.next() * 0.4));
            }
            *wait > 0.0
        });
        brightest
    }
}

/// A bolt of lightning: a jagged path that forks on its way down, drawn as ribbons that face the viewer.
struct Bolt<'a> {
    triangles: Vec<[f32; 3]>,
    /// To the left as the viewer sees it.
    side: DVec3,
    rng: &'a mut Rng,
}

impl Bolt<'_> {
    const VERTICES: usize = 700 * 6;

    /// Strikes the ground at `foot`, which lies in direction `way` from the viewer.
    fn draw(foot: DVec3, way: DVec3, rng: &mut Rng) -> Vec<[f32; 3]> {
        let mut bolt = Bolt { triangles: Vec::new(), side: DVec3::Y.cross(way).normalize(), rng };
        bolt.run(foot.with_y(960.0), foot.y, 1.7, 0.0);
        bolt.triangles
    }

    /// Goes down from `p` to height `end`. `lean` is 0 for the main stroke; its forks lean to one side, 1 or -1, and
    /// taper off.
    fn run(&mut self, mut p: DVec3, end: f64, half_width: f64, lean: f64) {
        let fork = lean != 0.0;
        let steps = if fork { 14 } else { 46 };
        let drop = (p.y - end) / f64::from(steps);
        for i in 0..steps {
            if self.triangles.len() >= Self::VERTICES {
                return;
            }
            let jag = dvec3(self.rng.next() - 0.5, 0.0, self.rng.next() - 0.5) * drop * 1.5;
            let q = p - DVec3::Y * drop + jag + self.side * lean * drop * 0.6;
            self.ribbon(p, q, if fork { half_width * (1.0 - f64::from(i) / f64::from(steps)) } else { half_width });
            p = q;
            if !fork && self.rng.next() < 0.16 {
                let end = p.y - (p.y - end) * (0.2 + self.rng.next() * 0.4);
                let lean = if self.rng.next() < 0.5 { -1.0 } else { 1.0 };
                self.run(p, end, half_width * 0.45, lean);
            }
        }
    }

    fn ribbon(&mut self, a: DVec3, b: DVec3, half_width: f64) {
        let s = self.side * half_width;
        self.triangles.extend([a - s, a + s, b + s, a - s, b + s, b - s].map(|p| p.as_vec3().to_array()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grow::world::generate;

    /// Whatever the sun does, a fixed point near the viewer stays on the corner of a texel.
    #[test]
    fn shadows_move_in_whole_texels() {
        let anchor = dvec3(48.0, 20.0, -24.0);
        for hour in [6.5, 7.0, 7.01, 12.0, 17.5] {
            let light = lighting(hour, 0.0).dir;
            let shadow = Shadow::new(dvec3(55.3, 21.7, -20.1), SHADOW_REACH[0], light, anchor, 1024);
            let p = shadow.to_texture().project_point3(anchor) * 1024.0;
            assert!((p.x - p.x.round()).abs() < 1e-6 && (p.y - p.y.round()).abs() < 1e-6, "{hour} h: {p}");
        }
    }

    fn pose() -> Pose {
        Pose {
            pos: dvec3(40.0, 30.0, -300.0),
            yaw: 1.0,
            pitch: 0.1,
            lens: Lens { focal: 28.0, f: 4.0 },
            focus: 12.0,
            hour: 21.0,
            weather: Weather::Clear,
            air: Weather::Clear.air(),
            wet: 1.0,
            pool: 0.5,
            snow: 0.0,
            ev: 0.0,
            time: 3.0,
            gust: DVec2::ZERO,
            jit: 5,
            flown: 0.0,
            drift: DVec2::ZERO,
            shut: 0.02,
        }
    }

    /// The picture gets as many pixels as the screen has, up to a limit; the scene only its share of them. With a smaller
    /// one the picture shrinks as well, but less, and goes on being filled in.
    #[test]
    fn a_smaller_share_takes_pixels_from_the_scene_most_of_all() {
        let mut engine = Engine::new(Arc::new(generate(42)), Tier::High, 1);
        assert_eq!(engine.resolution(300.0, 200.0), (300, 200));
        assert_eq!(engine.scene_size((300, 200)), (300, 200));
        engine.dpr = 3.0;
        let picture = engine.resolution(300.0, 200.0);
        assert_eq!(picture, (600, 400));
        engine.update(0.016, 600, 400);
        engine.share = 0.5;
        let (width, height) = engine.resolution(300.0, 200.0);
        assert_eq!((width, height), (424, 283));
        let Step { frame, picture, whole, .. } = engine.update(0.016, width, height);
        assert_eq!(whole, (600, 400));
        assert_eq!(frame.res.y, (200.0 * engine.quality.scene_dpr * 0.5).round() as f32);
        assert_eq!((picture.res.y, picture.age, picture.reset), (283.0, 1.0, 0.0));
        let share = engine.quality.scene_dpr / engine.quality.dpr * 0.5f64.sqrt();
        assert!((f64::from(frame.sharp) - share).abs() < 3e-3);
        assert!(f64::from((frame.pix * frame.sharp - picture.pix).abs()) < 1e-5);
        engine.share = 0.01;
        let (width, _) = engine.resolution(300.0, 200.0);
        assert!(width >= engine.scene_size((width, 200)).0, "never fewer than the scene");
    }

    /// A window that is turned starts afresh, and one that is only larger or smaller does not.
    #[test]
    fn the_last_picture_serves_as_long_as_it_has_the_same_shape() {
        for (w, h) in [(1080, 2400), (2560, 1600), (333, 217)] {
            for share in [0.2f64, 0.42, 0.5, 0.58, 0.67, 0.77, 0.88, 0.99] {
                let small = [w, h].map(|side| pixels(f64::from(side) * share.sqrt()));
                assert!(same_shape((w, h), small.into()) && same_shape(small.into(), (w, h)));
            }
            assert!(!same_shape((w, h), (h, w)) && !same_shape((w, h), (w, h * 9 / 10)));
        }
        assert!(!same_shape((0, 0), (100, 100)));
    }

    /// A share of the screen's own pixels knows no limit of the scene's.
    #[test]
    fn a_native_share_is_one_of_the_screen() {
        for tier in Tier::ALL {
            let mut engine = Engine::new(Arc::new(generate(42)), tier, 1);
            (engine.dpr, engine.native) = (3.0, true);
            assert_eq!(engine.resolution(300.0, 200.0), (900, 600));
            assert_eq!(engine.scene_size((900, 600)), (900, 600));
            engine.share = 0.2;
            let picture = engine.resolution(300.0, 200.0);
            engine.native = false;
            engine.share = 1.0;
            assert_eq!(engine.resolution(300.0, 200.0), picture, "it takes no fewer pixels than usual to fill in");
            (engine.share, engine.native) = (0.2, true);
            assert_eq!(engine.scene_size(picture), (180, 120));
        }
    }

    /// Whoever has decided on the pixels gets just as many, whatever else there is to say about them.
    #[test]
    fn an_exact_picture_is_drawn_pixel_for_pixel() {
        let mut engine = Engine::new(Arc::new(generate(42)), Tier::Low, 1);
        (engine.dpr, engine.exact, engine.share) = (3.0, true, 0.5);
        assert_eq!(engine.resolution(300.0, 200.0), (900, 600));
        assert_eq!(engine.scene_size((900, 600)), (900, 600));
    }

    /// Whoever changes the share while the scene plays sees the same things happen, only with fewer pixels.
    #[test]
    fn a_share_moves_nothing() {
        let world = Arc::new(generate(42));
        let play = |shares: [(f64, bool); 3]| {
            let mut engine = Engine::new(world.clone(), Tier::Low, 1);
            engine.dpr = 2.0;
            for frame in 0..90 {
                (engine.share, engine.native) = shares[frame / 30];
                let (width, height) = engine.resolution(240.0, 160.0);
                let step = engine.update(1.0 / 60.0, width, height);
                assert!(!step.snap || frame == 0);
            }
            (engine.rig.pos, engine.rig.dir(), engine.s.hour, engine.flow.time, engine.last.steady)
        };
        assert_eq!(play([(1.0, false); 3]), play([(1.0, false), (0.2, false), (1.0, true)]));
    }

    /// Whatever happened before, a pose starts afresh.
    #[test]
    fn a_pose_always_gives_the_same_picture() {
        let stormy = Pose { weather: Weather::Storm, air: Weather::Storm.air(), ..pose() };
        let mut engine = Engine::new(Arc::new(generate(42)), Tier::High, 1);
        let mut pictures = || {
            engine.pose(&stormy);
            let frames: Vec<_> = (0..20).map(|_| engine.update(0.016, 480, 270).frame).collect();
            engine.rig.take(Mode::Tour);
            while engine.update(0.016, 480, 270).thunder.is_none() {} // the next pose comes in the middle of a strike
            bytemuck::cast_slice::<_, u8>(&frames).to_vec()
        };
        assert!(pictures() == pictures());
    }

    /// One bad step of time must not spoil all the pictures after it.
    #[test]
    fn odd_steps_of_time_do_no_harm() {
        let mut engine = Engine::new(Arc::new(generate(42)), Tier::Low, 1);
        engine.rig.take(Mode::Walk);
        for odd in [0.0, 600.0, -5.0, f64::NAN] {
            for dt in [odd].into_iter().chain([1.0 / 60.0; 60]) {
                let frame = engine.update(dt, 480, 270).frame;
                assert!(bytemuck::cast_slice::<_, f32>(&[frame]).iter().all(|x| x.is_finite()), "after {odd} s");
            }
        }
    }

    #[test]
    fn the_view_follows_the_home_screen_and_comes_back() {
        let mut engine = Engine::new(Arc::new(generate(42)), Tier::High, 1);
        engine.pose(&pose());
        let mut look = |page| {
            engine.page = page;
            let steps: Vec<_> = (0..200).map(|_| engine.update(0.016, 480, 270)).collect();
            let (first, last) = (&steps[0], &steps[199]);
            assert!((first.cam - last.cam).length() < 0.8, "too far");
            assert!(first.snap || (first.frame.shift.length() < 0.05), "a jerk");
            (last.cam, last.frame.fwd.as_dvec3())
        };
        let (before, right) = (look(0.5), look(1.0));
        let side = facing(pose().yaw - FRAC_PI_2);
        assert!((right.0 - before.0).dot(side) > 0.2 && right.1.dot(side) > 0.05, "{before:?} {right:?}");
        assert!((look(0.5).0 - before.0).length() < 1e-3);
    }

    #[test]
    fn a_visitor_walks_through_a_forest_that_stands_still() {
        let mut engine = Engine::new(Arc::new(generate(42)), Tier::High, 1);
        engine.update(0.016, 480, 270);
        engine.paused = true;
        let look = |engine: &mut Engine| {
            let frame = (0..30).map(|_| engine.update(0.016, 480, 270).frame).last().unwrap();
            (frame.time, frame.gust, engine.rig.pos)
        };
        let (first, second) = (look(&mut engine), look(&mut engine));
        assert_eq!(first, second);
        engine.rig.take(Mode::Walk);
        engine.rig.stick = -DVec2::Y;
        let third = look(&mut engine);
        assert_eq!((first.0, first.1), (third.0, third.1));
        assert!(third.2.distance(first.2) > 0.3);
    }

    /// However long it runs, the shaders get numbers small enough to be exact, and the squalls go on as they were.
    #[test]
    fn hours_do_not_add_up() {
        let mut engine = Engine::new(Arc::new(generate(42)), Tier::High, 1);
        engine.pose(&pose());
        drop(engine.update(0.016, 480, 270));
        engine.flow.time += 2.0 * 3600.0;
        let mut look = |cut: bool| {
            if cut {
                engine.snap();
            }
            let before = engine.sound().gust;
            let step = engine.update(0.016, 480, 270);
            assert!((engine.sound().gust - before).abs() < 0.02);
            (step.frame.time, step.snap)
        };
        assert!(matches!(look(false), (7203.0..7204.0, false)));
        assert_eq!(look(true), (0.0, true));
        assert_eq!(look(false), (0.016, false));
    }

    /// The parts of the far shadow map add up to all of it, and never come together with the near one if that rests.
    #[test]
    fn shadow_maps_take_turns() {
        for tier in [Tier::High, Tier::Medium, Tier::Low] {
            let mut engine = Engine::new(Arc::new(generate(42)), tier, 1);
            engine.pose(&Pose { hour: 12.0, ..pose() });
            let Quality { near, far, .. } = engine.quality;
            let work: Vec<_> = (0..=3 * far).map(|_| engine.update(0.016, 480, 270).shadows).collect();
            assert_eq!(work[0], ShadowWork { near: true, far: 0.0..1.0 });
            for round in work[1..].chunks(far as usize) {
                let mut done = 0.0;
                for (i, ShadowWork { near: is_due, far: share }) in round.iter().enumerate() {
                    assert_eq!(*is_due, (i as u32).is_multiple_of(near));
                    assert!(near == 1 || !is_due || share.is_empty());
                    if !share.is_empty() {
                        assert_eq!(share.start, done);
                        done = share.end;
                    }
                }
                assert_eq!(done, 1.0);
            }
        }
    }

    /// Whenever the share changes, each far map gets all of its parts, one after another.
    #[test]
    fn no_part_of_a_shadow_map_is_left_out() {
        let world = Arc::new(generate(42));
        for tier in Tier::ALL {
            for change in 1..=2 * tier.quality().far {
                let mut engine = Engine::new(world.clone(), tier, 1);
                engine.pose(&Pose { hour: 12.0, ..pose() });
                let (mut done, mut whole, mut since) = (0.0, 0, 0);
                for frame in 0..60 {
                    engine.share = if (change..change + 25).contains(&frame) { 0.5 } else { 1.0 };
                    let Step { shadows: ShadowWork { near, far }, quality, .. } = engine.update(0.016, 480, 270);
                    since = if near { 0 } else { since + 1 };
                    assert!(since < quality.near, "the near map is {since} frames old");
                    if frame == change + 20 {
                        assert!(quality.near == 2);
                    }
                    if !far.is_empty() {
                        assert_eq!(far.start, if done == 1.0 { 0.0 } else { done });
                        done = far.end;
                        whole += u32::from(done == 1.0);
                    }
                }
                assert!(whole >= 60 / tier.quality().far - 1);
            }
        }
    }
}
