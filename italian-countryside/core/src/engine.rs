//! Owns every pass and runs a frame.

use crate::assets::{Loader, Pictures, Set};
use crate::bike::Bike;
use crate::camera::{Camera, NEAR};
use crate::cliff::{Cliff, Wall};
use crate::falls::Falls;
use crate::frame::*;
use crate::gfx::*;
use crate::ground::{Ground, Maps};
use crate::land::{self, LIP, Land, POOL};
use crate::meadow::{self, Meadow};
use crate::noise::smooth;
use crate::plants;
use crate::post::*;
use crate::props;
use crate::rocks::Rocks;
use crate::shadows::Shadows;
use crate::shared::Shared;
use crate::sight::Sight;
use crate::sky::{self, Sky};
use crate::stage::{Copies, Stage, World};
use crate::visitor::{Input, VIEWS, Visitor, camera};
use crate::water::Water;
use crate::{afar, trees, woods};
use glam::{Mat4, UVec4, Vec2, Vec3, vec2, vec3, vec4};
use wgpu::*;

/// What the visitor can change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Local solar time. The sun is always up: see [`HOURS`].
    pub hour: f32,
    /// 0 to 1.
    pub wind: f32,
    /// High thin clouds, from 0, none, to 1, strands all over the sky.
    pub clouds: f32,
}

/// The hours of the day that the scene can show.
pub const HOURS: std::ops::RangeInclusive<f32> = 6.2..=17.9;

impl Default for Settings {
    fn default() -> Self {
        Self { hour: 14.9, wind: 0.35, clouds: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// Render size as a share of the output size.
    pub scale: f32,
    pub shadow: u32,
    /// How often the scanned pictures are halved.
    pub less: u32,
    /// Share of the grass and flowers that is sown, and how far they reach.
    pub thick: f32,
    pub reach: f32,
    /// How finely trees and everything else is drawn, as a share of the finest.
    pub fine: f32,
}

impl Quality {
    /// Phones and small integrated graphics.
    pub fn low() -> Self {
        Self { scale: 0.75, shadow: 1024, less: 1, thick: 0.85, reach: 0.75, fine: 0.5 }
    }
    pub fn medium() -> Self {
        Self { scale: 0.85, shadow: 1536, less: 0, thick: 0.9, reach: 0.9, fine: 0.7 }
    }
    pub fn high() -> Self {
        Self { scale: 1.0, shadow: 2048, less: 0, thick: 1.0, reach: 1.0, fine: 1.0 }
    }
}

/// How loud everything is where the visitor is, each from 0 to 1 but for the last ones.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sounds {
    pub falls: f32,
    pub brook: f32,
    /// Leaves overhead.
    pub wood: f32,
    /// Crickets and larks: how near the ground is.
    pub grass: f32,
    /// How fast the bicycle rolls and how fast the visitor walks, in metres a second, and whether that is on the gravel.
    pub wheels: f32,
    pub steps: f32,
    pub track: f32,
}

/// What a scene goes on with when it is made again, for another quality.
pub struct Moment {
    visitor: Visitor,
    camera: Camera,
    settings: Settings,
    time: f64,
    gone: Vec2,
}

pub struct Engine {
    g: Gfx,
    s: Shared,
    mips: MipGen,
    sky: Sky,
    land: Land,
    maps: Maps,
    ground: Ground,
    cliff: Cliff,
    water: Water,
    falls: Falls,
    /// The middle of the edge that the water falls from.
    edge: Vec3,
    world: World,
    meadow: Meadow,
    bike: Bike,
    shadows: Shadows,
    light: Light,
    post: Post,
    t: Targets,
    quality: Quality,
    /// Share of the small detail that is kept for now, to go easy on the graphics card.
    trim: f32,
    pub camera: Camera,
    pub settings: Settings,
    /// How far the head is turned to the right and up on top of what the visitor does, in radians; it moves a little, too.
    pub lean: Vec2,
    time: f64,
    /// How far the gusts have travelled, going round where their pattern repeats.
    gone: Vec2,
    /// Clouds come and go by and by.
    clouds: f32,
    /// From 0, the picture stands still, to 1, it moves.
    stir: f32,
    frame: Frame,
    scatter: [[UVec4; 32]; 2],
    count: u32,
    visitor: Visitor,
    /// What the scene is made of, for a log.
    pub built: String,
    /// The scans, kept for whoever wants to look at them.
    pub scans: [Set; 2],
}

/// By how many pixels, on average, two points beside `mid` have moved in a picture of this size.
fn shift(before: &Mat4, now: &Mat4, mid: Vec3, side: Vec3, size: Vec2) -> f32 {
    let far = |p: Vec3| ((now.project_point3(p) - before.project_point3(p)).truncate() * size * 0.5).length();
    (far(mid - side) + far(mid + side)) * 0.5
}

fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}

impl Engine {
    /// Build in steps. `tick` hears how far along the work is, 0 to 1, and what comes next; a shell can let its window
    /// repaint there, and wait for the graphics card.
    pub async fn build(
        g: Gfx,
        out_format: TextureFormat,
        size: (u32, u32),
        q: Quality,
        pictures: &impl Pictures,
        mut tick: impl AsyncFnMut(f32, &'static str),
    ) -> Self {
        tick(0.01, "Clearing the sky").await;
        let mips = MipGen::new(&g);
        let s = Shared::new(&g, &mips);
        let sky = Sky::new(&g, &s, &mips);
        tick(0.03, "Raising the hills").await;
        let land = Land::raise(async |k| tick(0.03 + 0.07 * k, "Raising the hills").await).await;
        let loader = Loader::new(&g);
        let ground = loader.ground(&g, &mips, pictures, q.less, async |k| tick(0.10 + 0.30 * k, "Spreading gravel and soil").await).await;
        let plants =
            loader.plants(&g, &mips, pictures, q.less, async |k| tick(0.40 + 0.15 * k, "Gathering leaves and flowers").await).await;
        tick(0.56, "Growing trees").await;
        let mut stage = Stage::default();
        let grown = trees::grow_all(&mut stage);
        tick(0.66, "Planting woods and hedges").await;
        let far = afar::paint(&g, &mips, &ground, &plants, &grown.portraits);
        let mut fixed = woods::plant(&land, &grown);
        let shade = under_trees(&fixed, &stage);
        tick(0.70, "Breaking the rock").await;
        let wall = Wall::new(&land);
        let sown = plants::grow(&mut stage);
        let rocks = Rocks::new(&mut stage);
        fixed.extend(rocks.place(&land, &wall, &grown, &sown));
        fixed.extend(props::place(&mut stage, &land));
        stage.name = "bicycle";
        let bike = Bike::meshes(&mut stage);
        tick(0.72, "Sowing the meadow").await;
        let built = format!("{}, {} trees and bushes", stage.stats(), fixed.len());
        let meadow = Meadow::new(sown, fixed.len(), q.thick);
        let bike = Bike::new(bike, fixed.len() + meadow.room());
        let copies = Copies::new(&g, fixed.len() + meadow.room() + Bike::ROOM);
        let maps = Maps::new(&g, &s, &land, &shade, &ground, &plants, &far, &copies);
        let shadows = Shadows::new(&g, q.shadow);
        let rings = Ground::new(&g, &s, &maps, &land, &shadows.layout);
        let cliff = Cliff::new(&g, &s, &maps, &shadows.layout, &wall);
        let (edge, brink) = wall.brink();
        let water = Water::new(&g, &s, &maps, &land, edge, &brink);
        let world = World::new(&g, &s, &maps.layout, &shadows.layout, stage, copies, fixed);
        tick(0.9, "Letting in the sun").await;
        let light = Light::new(&g, &sky, &shadows.view);
        let post = Post::new(&g, &s, &light, out_format);
        let t = post.targets(&g, &s, size, q.scale, None);
        let mut falls = Falls::new(&g, &s, &mips, &light, &brink);
        falls.resize(&g, &t);
        let tall = size.0 < size.1;
        let camera = camera(&VIEWS[0].shot(tall), &land);
        let mut visitor = Visitor::new(&camera);
        (visitor.place, visitor.tall) = (Some(0), tall);
        Self {
            g,
            s,
            mips,
            sky,
            visitor,
            land,
            maps,
            ground: rings,
            cliff,
            water,
            falls,
            edge,
            world,
            meadow,
            bike,
            lean: Vec2::ZERO,
            built,
            shadows,
            light,
            post,
            t,
            quality: q,
            trim: 1.0,
            camera,
            settings: Settings::default(),
            time: 0.0,
            gone: Vec2::ZERO,
            clouds: 0.0,
            stir: 0.0,
            frame: Frame::default(),
            scatter: scatter(),
            count: 0,
            scans: [ground, plants],
        }
    }

    /// Ends this scene. Another one can go on from there.
    pub fn leave(self) -> Moment {
        Moment { visitor: self.visitor, camera: self.camera, settings: self.settings, time: self.time, gone: self.gone }
    }

    pub fn go_on(&mut self, from: Moment) {
        (self.visitor, self.camera, self.settings) = (from.visitor, from.camera, from.settings);
        (self.time, self.gone, self.count) = (from.time, from.gone, 0);
    }

    fn fill_frame(&mut self, dt: f32) {
        let c = self.camera;
        let (w, h) = (self.t.size.0 as f32, self.t.size.1 as f32);
        let (ow, oh) = (self.t.out.0 as f32, self.t.out.1 as f32);
        let aspect = ow / oh;
        let prev = self.frame;
        let f = &mut self.frame;
        let t = c.tans(aspect);
        let view = c.view();
        // more jitter positions when several output pixels share a rendered one
        let n = (8.0 * (ow / w) * (ow / w)).ceil() as u32;
        let k = self.count % n + 1;
        let jitter = vec2(halton(k, 2) - 0.5, halton(k, 3) - 0.5) * 2.0 / vec2(w, h);
        // the temporal filter puts together what several frames show, so that pictures may be finer than the pixels
        let finer = (w / ow).log2() - 0.7;
        f.jitter = vec4(jitter.x, jitter.y, finer, finer.exp2());
        f.vp = c.proj(aspect, jitter) * view;
        f.vp_cur = c.proj(aspect, Vec2::ZERO) * view;
        f.vp_prev = if self.count == 0 { f.vp_cur } else { prev.vp_cur };
        // a clock that stays exact, however long this runs: the ripples' patterns end where it begins again
        const AGAIN: f64 = 2.6 * 4000.0;
        f.cam = c.pos.extend((self.time % AGAIN) as f32);
        f.cam_prev = if self.count == 0 { f.cam } else { prev.cam };
        if f.cam_prev.w > f.cam.w {
            f.cam_prev.w -= AGAIN as f32;
        }
        f.right = c.right().extend(t.x);
        f.up = c.up().extend(t.y);
        f.fwd = c.fwd().extend(NEAR);
        f.res = vec4(w, h, 1.0 / w, 1.0 / h);
        f.out_res = vec4(ow, oh, 1.0 / ow, 1.0 / oh);
        let sun = sky::sun_dir(self.settings.hour.clamp(*HOURS.start(), *HOURS.end()));
        f.sun = sun.extend(0.0);
        let clouds = self.settings.clouds.clamp(0.0, 1.0);
        let step = if self.count == 0 { 1.0 } else { dt / 3.0 };
        self.clouds += (clouds - self.clouds).clamp(-step, step);
        const TOP: f32 = 10.0;
        f.sun_col = (TOP * sky::sun_at_ground(sun.y)).extend(TOP);
        // from the west-south-west
        let wd = vec2(0.88, -0.47).normalize();
        let strength = self.settings.wind;
        // clouds up there move at some 40 m/s, and their pattern repeats after 200 km
        f.wind = vec4(wd.x, wd.y, strength, (self.time * 0.04 % 200.0) as f32);
        // both scales of their pattern repeat after a kilometre
        let was = self.gone;
        self.gone = (was + wd * (2.0 + strength * 7.0) * dt) % 1000.0;
        f.gust = vec4(self.gone.x, self.gone.y, was.x, was.y);
        // where less grass is sown its blades are wider, and the ground below them greener
        let thin = 1.0 - self.quality.thick;
        f.misc = vec4(self.count as f32, dt, 1.0 + thin, thin);
        f.fall = vec4(self.edge.x, POOL.y, self.edge.z + 14.5, LIP.y);
        f.lip = self.edge.extend(land::LIP_WIDE * 0.5);
        // whole turns of each pattern, so that it stays exact however long the page is open
        let turn = |every: f64| (self.time / every).fract() as f32;
        f.flow = vec4(turn(2.4), turn(1.7), 46.0 * turn(46.0 / 2.6), 46.0 * turn(46.0 / (0.8 + 5.0 * 0.35)));
        f.reach = meadow::reach(self.quality.reach * self.trim).into();
        // what moves loses fine detail in the temporal filter, which some more sharpening makes up for
        let moved = shift(&f.vp_prev, &f.vp_cur, c.pos + c.fwd() * 25.0, c.right() * t.x * 15.0, vec2(ow, oh));
        self.stir += (smooth(0.02, 0.25, moved) - self.stir) * (1.0 - (-dt / 0.2).exp());
        f.look = vec4(self.stir, self.clouds, 1.6 / 255.0, 1.0);
        f.scatter = self.scatter;
    }

    pub fn resize(&mut self, size: (u32, u32), scale: f32) {
        if (self.t.out, self.quality.scale) == (size, scale) {
            return;
        }
        if !self.t.same_shape(size) {
            self.count = 0;
        }
        self.quality.scale = scale;
        self.t = self.post.targets(&self.g, &self.s, size, scale, Some(&self.t));
        self.falls.resize(&self.g, &self.t);
        // whoever still stands at a place sees it framed for the screen as it is now
        let tall = size.0 < size.1;
        if tall != self.visitor.tall {
            self.visitor.tall = tall;
            if let Some(k) = self.visitor.place.filter(|_| !self.visitor.gliding()) {
                self.visitor.stand(camera(&VIEWS[k].shot(tall), &self.land), &mut self.camera);
                self.visitor.place = Some(k);
            }
        }
    }

    /// Move the visitor. Call before `render`.
    pub fn act(&mut self, input: &Input, dt: f32) {
        self.visitor.step(input, dt, &mut self.camera, &self.land);
    }

    /// Glide to one of [`VIEWS`], or cut to it when the visitor wants calm.
    pub fn go(&mut self, view: usize) {
        let k = view % VIEWS.len();
        self.visitor.go(camera(&VIEWS[k].shot(self.visitor.tall), &self.land), &mut self.camera);
        self.visitor.place = Some(k);
        if self.visitor.calm {
            self.count = 0;
        }
    }

    /// Be at one of [`VIEWS`] at once.
    pub fn cut(&mut self, view: usize) {
        let calm = std::mem::replace(&mut self.visitor.calm, true);
        self.go(view);
        self.visitor.calm = calm;
    }

    /// On the way to a place.
    pub fn gliding(&self) -> bool {
        self.visitor.gliding()
    }

    /// Be on the bicycle at once, as if one had been riding for a while.
    pub fn ride_at_once(&mut self) {
        self.visitor.mount_at_once(&self.camera, &self.land);
        self.count = 0;
    }

    /// Get on the bicycle, or off it.
    pub fn ride(&mut self, on: bool) {
        self.visitor.mount(on, &self.camera, &self.land);
    }

    pub fn riding(&self) -> bool {
        self.visitor.riding()
    }

    /// Put the visitor somewhere at once: x, y, z, yaw, pitch and field of view, as [`Engine::place`] gives them.
    pub fn stand(&mut self, at: [f32; 6]) {
        if at.iter().all(|v| v.is_finite()) {
            let to = Camera { pos: vec3(at[0], at[1], at[2]), yaw: at[3], pitch: at[4], fov: at[5].clamp(0.05, 1.5) };
            self.visitor.stand(to, &mut self.camera);
            self.count = 0;
        }
    }

    pub fn place(&self) -> [f32; 6] {
        let c = self.visitor.steady(&self.camera);
        [c.pos.x, c.pos.y, c.pos.z, c.yaw, c.pitch, c.fov]
    }

    /// Let the eye adapt at once, after a jump to another time of day.
    pub fn settle(&mut self) {
        self.count = 0;
    }

    /// Keep camera movement to what the visitor does.
    pub fn set_calm(&mut self, calm: bool) {
        self.visitor.calm = calm;
    }

    /// Draw the picture `dt` seconds after the last one.
    pub fn render(&mut self, view: &TextureView, dt: f32) {
        // a number that stays exact in the shaders; whatever counts frames does so in powers of two
        if self.count >= 1 << 21 {
            self.count -= 1 << 20;
        }
        self.time += dt as f64;
        let own = self.camera;
        self.camera.yaw += self.lean.x;
        self.camera.pitch = (own.pitch + self.lean.y).clamp(-1.45, 1.45);
        self.camera.pos += own.right() * self.lean.x;
        self.fill_frame(dt);
        let aspect = self.t.out.0 as f32 / self.t.out.1 as f32;
        let suns = self.shadows.fit(&self.g, &mut self.frame, &self.camera, aspect, self.count);
        let eye = Sight::eye(&self.frame.vp_cur);
        let (at, share) = (self.camera.pos, self.quality.reach * self.trim);
        // who looks closer sees finer things
        let t = self.camera.tans(aspect);
        let narrow = (t.x * t.y).sqrt() / (0.62 * self.quality.fine * self.trim);
        self.ground.choose(&self.g, at, &eye, &suns);
        self.cliff.choose(at, &eye, &suns);
        self.water.choose(&eye);
        self.bike.put(self.visitor.bike.as_ref(), self.count == 0, &self.g.queue, &self.world.insts);
        self.meadow.sow(&self.land, at, &self.g.queue, &self.world.insts, self.count == 0);
        self.world.choose(&self.g, at, narrow, self.shadows.coarse(), &eye, &suns, |view, sight, lists| {
            self.meadow.list(view, at, share, sight, lists);
            self.bike.list(at, sight, lists);
        });
        self.g.queue.write_buffer(&self.s.frame, 0, bytemuck::bytes_of(&self.frame));

        let mut enc = self.g.device.create_command_encoder(&Default::default());
        self.sky.update(&self.g, &self.s, &self.mips, &mut enc, &self.frame);
        self.shadows.draw(&self.g, &mut enc, &self.s.bind, |p, i| {
            p.set_bind_group(1, &self.maps.bind, &[]);
            self.world.draw(p, i + 1);
            self.cliff.draw(p, i + 1);
            self.ground.draw(p, i + 1);
        });
        let t = &self.t;
        {
            let c = Some(Color::TRANSPARENT);
            let colors = [0, 1, 2, 3].map(|i| (&t.gbuf[i].v, c));
            let mut p = self.g.color_pass(&mut enc, "g-buffer", &colors, Some((&t.depth.v, Some(0.0))));
            p.set_bind_group(0, &self.s.bind, &[]);
            p.set_bind_group(1, &self.maps.bind, &[]);
            self.world.draw(&mut p, 0);
            self.cliff.draw(&mut p, 0);
            self.ground.draw(&mut p, 0);
            self.water.draw(&mut p);
        }
        self.post.light(&self.g, &mut enc, &self.s, t, &self.light);
        self.falls.draw(&self.g, &mut enc, &self.s, &self.light, t, &self.frame);
        self.post.finish(&self.g, &mut enc, &self.s, t, view, self.count as usize & 1);
        if let Some(t) = &self.g.timer {
            t.collect(&mut enc);
        }
        self.g.queue.submit([enc.finish()]);
        self.count += 1;
        self.camera = own;
    }

    /// Render size as a share of the output size.
    pub fn scale(&self) -> f32 {
        self.quality.scale
    }

    /// Keep this share of the small detail from now on: grass that reaches less far, and coarser trees.
    pub fn trim(&mut self, share: f32) {
        self.trim = share.clamp(0.4, 1.0);
    }

    /// Number of the place in [`VIEWS`] where the visitor stands, until the first step or look round.
    pub fn view(&self) -> Option<usize> {
        self.visitor.place
    }

    /// Half the angle of view across the picture and upright, as tangents.
    pub fn tans(&self) -> Vec2 {
        self.camera.tans(self.t.out.0 as f32 / self.t.out.1 as f32)
    }

    /// What there is to hear where the visitor is.
    pub fn sounds(&self) -> Sounds {
        let at = self.camera.pos;
        let p = vec2(at.x, at.z);
        let high = (at.y - self.land.smooth_height(p)).max(0.0);
        let near = smooth(60.0, 0.0, high);
        let (off, t) = land::stream_at(p);
        // hills in between take away the upper part of it
        let far = at.distance(vec3(self.edge.x, POOL.y + 8.0, self.edge.z + 14.0));
        Sounds {
            falls: (1.0 + (far / 70.0).powi(2)).recip(),
            brook: smooth(70.0, 4.0, off.hypot(high)) * smooth(11.0, 6.5, t),
            wood: self.land.cover_at(p).wood * near,
            grass: near,
            wheels: if self.riding() { self.visitor.pace } else { 0.0 },
            steps: if self.riding() || high > 2.4 { 0.0 } else { self.visitor.pace },
            track: smooth(2.6, 1.6, self.land.lane(p).abs()),
        }
    }

    /// Time every pass from now on.
    pub fn time_with(&mut self, timer: Option<timer::Timer>) {
        self.g.timer = timer;
    }

    pub fn gfx(&self) -> &Gfx {
        &self.g
    }

    pub fn land(&self) -> &Land {
        &self.land
    }

    /// Triangles in the last frame, for a log: in view, of ground and rock in view, and in the shadow maps drawn anew.
    pub fn drawn(&self) -> [usize; 3] {
        let [seen, cast] = self.world.drawn;
        [seen, self.ground.drawn as usize + self.cliff.drawn, cast]
    }

    /// The same by name and level of detail: in view, and in the shadow maps.
    pub fn count(&self) -> Vec<(String, [usize; 2])> {
        self.world.count()
    }

    pub fn eye(&self) -> Vec3 {
        self.camera.pos
    }
}

/// How much of the sky trees leave to the ground beneath them, for every cell of the near map.
fn under_trees(trees: &[(u16, crate::mesh::Copy)], stage: &Stage) -> Vec<f32> {
    let mut shade = vec![1.0f32; land::N * land::N];
    for (kind, c) in trees {
        let (mid, r) = stage.ball(*kind);
        // tall narrow ones have a large ball and a small crown
        let wide = (stage.width(*kind) * c.scale * 1.25).max(1.0);
        let high = ((mid.y - r * 0.3) * c.scale).max(0.3);
        let at = (glam::vec2(c.pos.x, c.pos.z) + land::NEAR_HALF) / land::NEAR_STEP - 0.5;
        let n = (wide * 1.6 / land::NEAR_STEP).ceil() as i32;
        let deep = 0.62 / (1.0 + high / wide * 0.35);
        for dy in -n..=n {
            for dx in -n..=n {
                let q = at.round().as_ivec2() + glam::ivec2(dx, dy);
                if q.min_element() < 0 || q.max_element() >= land::N as i32 {
                    continue;
                }
                let d = q.as_vec2().distance(at) * land::NEAR_STEP / wide;
                shade[q.y as usize * land::N + q.x as usize] *= 1.0 - deep * (1.0 - smooth(0.25, 1.6, d));
            }
        }
    }
    shade.iter_mut().for_each(|s| *s = s.max(0.16));
    shade
}
