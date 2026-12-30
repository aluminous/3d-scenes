//! Owns every pass and runs a frame.

use crate::camera::{Camera, NEAR};
use crate::floats::Floats;
use crate::frame::*;
use crate::gfx::*;
use crate::glow::Glow;
use crate::leaves;
use crate::materials;
use crate::noise::smooth;
use crate::post::*;
use crate::scene::{self, Plenty};
use crate::sea::{Sea, SeaQuality};
use crate::shared::Shared;
use crate::sky::{self, Sky, SkyQuality};
use crate::terrain::*;
use crate::visitor::{Input, VIEWS, View, Visitor};
use crate::water::{Water, WaterQuality};
use crate::world::{Stage, World, WorldInputs, WorldQuality};
use glam::{UVec4, Vec2, Vec3, vec2, vec3, vec4};
use std::future::Future;
use std::task::{Context, Poll, Waker};
use wgpu::*;

/// What the visitor can change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Local solar time, 0..24.
    pub hour: f32,
    /// m/s
    pub wind: f32,
    /// Offshore swell, about metres from trough to crest.
    pub swell: f32,
    /// 0 clear .. 1 overcast
    pub cloud: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { hour: 9.4, wind: 5.0, swell: 0.7, cloud: 0.38 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// Render size as a share of the output size.
    pub scale: f32,
    pub pano: (u32, u32),
    pub cloud_steps: f32,
    pub cloud_volume: u32,
    pub shadow: u32,
    pub detail: u32,
    pub reach: f32,
    pub shafts: u32,
    pub water: WaterQuality,
    pub sectors: u32,
    pub drops: u32,
    pub plenty: Plenty,
    /// Seconds of surf to run before the first frame.
    pub warm: f32,
}

impl Quality {
    /// Phones and small integrated graphics.
    pub fn low() -> Self {
        Self {
            scale: 0.75,
            pano: (1920, 480),
            cloud_steps: 0.65,
            cloud_volume: 64,
            shadow: 1024,
            detail: 512,
            reach: 0.62,
            shafts: 8,
            water: WaterQuality { sim: 256, fft: 128, caustic: 128 },
            sectors: 160,
            drops: 3072,
            plenty: Plenty { leaves: 0.65, cover: 0.55 },
            warm: 14.0,
        }
    }
    pub fn medium() -> Self {
        Self {
            scale: 0.85,
            pano: (2560, 640),
            cloud_steps: 0.85,
            cloud_volume: 128,
            shadow: 1536,
            detail: 1024,
            reach: 0.85,
            shafts: 12,
            water: WaterQuality { sim: 384, fft: 256, caustic: 256 },
            sectors: 224,
            drops: 8192,
            plenty: Plenty { leaves: 0.85, cover: 0.85 },
            warm: 16.0,
        }
    }
    pub fn high() -> Self {
        Self {
            scale: 1.0,
            pano: (3840, 960),
            cloud_steps: 1.0,
            cloud_volume: 128,
            shadow: 2048,
            detail: 1024,
            reach: 1.0,
            shafts: 16,
            water: WaterQuality { sim: 512, fft: 256, caustic: 256 },
            sectors: 288,
            drops: 12288,
            plenty: Plenty { leaves: 1.0, cover: 1.0 },
            warm: 16.0,
        }
    }
    pub fn test() -> Self {
        Self {
            scale: 1.0,
            pano: (1920, 480),
            cloud_steps: 0.8,
            cloud_volume: 64,
            shadow: 2048,
            detail: 512,
            reach: 1.0,
            shafts: 12,
            water: WaterQuality { sim: 512, fft: 128, caustic: 256 },
            sectors: 224,
            drops: 8192,
            plenty: Plenty { leaves: 1.0, cover: 1.0 },
            warm: 0.0,
        }
    }
}

pub struct Engine {
    g: Gfx,
    s: Shared,
    mips: MipGen,
    sky: Sky,
    world: World,
    light: Light,
    post: Post,
    t: Targets,
    quality: Quality,
    pub camera: Camera,
    pub settings: Settings,
    time: f64,
    /// How far the gusts have travelled, going round where their pattern repeats.
    gone: Vec2,
    frame: Frame,
    scatter: [[UVec4; 32]; 2],
    count: u32,
    water: Water,
    sea: Sea,
    floats: Floats,
    glow: Glow,
    fire: Vec3,
    lamp: Vec3,
    /// Whether the visitor has lit the camp fire or put it out; otherwise it burns from dusk to dawn.
    pub lit: Option<bool>,
    heat: f32,
    leaf: [Tex; 2],
    terrain: Terrain,
    visitor: Visitor,
    /// What the scene is made of, for the log.
    pub built: String,
}

/// Direction of the sun for a local solar time at 17 degrees north, late in April.
/// The beach faces west-south-west, so the afternoon sun swings round over the water.
pub fn sun_dir(hour: f32) -> Vec3 {
    let lat = 17f32.to_radians();
    let dec = 14f32.to_radians();
    let ha = (hour - 12.0) * 15f32.to_radians();
    let up = lat.sin() * dec.sin() + lat.cos() * dec.cos() * ha.cos();
    let west = dec.cos() * ha.sin();
    let north = lat.cos() * dec.sin() - lat.sin() * dec.cos() * ha.cos();
    // rotate compass axes onto the scene: out to sea is -Z
    let a = 62f32.to_radians();
    let sea = west * a.cos() + north * a.sin();
    let side = -west * a.sin() + north * a.cos();
    vec3(-side, up, -sea).normalize()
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
    /// Build without pausing.
    pub fn new(device: Device, queue: Queue, out_format: TextureFormat, size: (u32, u32), q: Quality) -> Self {
        let work = std::pin::pin!(Self::build(device, queue, out_format, size, q, async |_, _| {}));
        match work.poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(e) => e,
            Poll::Pending => unreachable!("nothing here waits"),
        }
    }

    /// Build in steps. `tick` hears how far along the work is, 0..1, and what comes next; a shell can let
    /// its window repaint there.
    pub async fn build(
        device: Device,
        queue: Queue,
        out_format: TextureFormat,
        size: (u32, u32),
        q: Quality,
        mut tick: impl AsyncFnMut(f32, &'static str),
    ) -> Self {
        let g = Gfx::new(device, queue);
        tick(0.01, "Mixing the sky").await;
        let mips = MipGen::new(&g, &[TextureFormat::Rgba8Unorm, HDR]);
        let s = Shared::new(&g, &mips);
        let sky = Sky::new(&g, &s, &mips, &SkyQuality { pano: q.pano, steps: q.cloud_steps, volume: q.cloud_volume });
        let detail = materials::build(&g, &mips, q.detail);

        tick(0.06, "Raising the island").await;
        let mut terrain = Terrain::build();
        let mut stage = Stage::default();
        let camp = scene::build(&mut terrain, &mut stage, q.plenty, &mut async |k| tick(0.12 + 0.34 * k, "Growing the trees").await).await;
        let built = stage.stats();
        let bodies = g.buffer_init("floating bodies", &camp.bodies, BufferUsages::STORAGE);

        let water = Water::new(&g, &s, &mips, &terrain, q.water);
        tick(0.50, "Painting the leaves").await;
        let leaf = leaves::build(&g, &mips);
        let world = World::new(
            &g,
            &s,
            &terrain,
            stage,
            WorldInputs {
                mat: &detail.array(),
                leaf: &leaf[0].v,
                leaf_n: &leaf[1].v,
                surf: &water.surf.v,
                foam: [&water.foam[0].v, &water.foam[1].v],
                marks: &water.marks,
                bodies: &bodies,
            },
            &WorldQuality { shadow: q.shadow, reach: q.reach },
        );
        tick(0.58, "Hanging the sun").await;
        let light = Light::new(&g, &sky, &world.shadow_array);
        let post = Post::new(&g, &s, &light, out_format, q.shafts);
        let t = post.targets(&g, &s, size, q.scale, &water, None);
        let mut sea = Sea::new(&g, &s, &light, &water, &SeaQuality { sectors: q.sectors, spacing: 0.27, drops: q.drops });
        let floats = Floats::new(&g, &s, &water, &world.land.v, bodies, camp.bodies.len() as u32);
        sea.attach(&g, &water, &floats.buf, &t);
        let mut glow = Glow::new(&g, &s, &light, &terrain, camp.fire);
        glow.attach(&g, &t);
        let camera = Camera::looking(VIEWS[0].pos, VIEWS[0].at, VIEWS[0].fov);
        let mut e = Self {
            g,
            s,
            mips,
            sky,
            world,
            light,
            post,
            t,
            quality: q,
            visitor: Visitor::new(&camera),
            camera,
            terrain,
            settings: Settings::default(),
            time: 0.0,
            gone: Vec2::ZERO,
            frame: Frame::default(),
            scatter: scatter(),
            count: 0,
            water,
            sea,
            floats,
            glow,
            fire: camp.fire,
            lamp: camp.lamp,
            lit: None,
            heat: 0.0,
            leaf,
            built,
        };
        // let the surf find its rhythm, a second at a time
        let mut done = 0.0;
        while done < q.warm {
            tick(0.64 + 0.32 * done / q.warm, "Setting the sea in motion").await;
            e.warm(1.0f32.min(q.warm - done));
            done += 1.0;
        }
        tick(0.97, "Drawing the first view").await;
        e
    }

    /// Let the surf run without drawing.
    pub fn warm(&mut self, seconds: f32) {
        self.fill_frame(1.0 / 60.0);
        self.water.warm(&self.g, &self.s, &mut self.frame, seconds);
        self.time = self.water.clock();
        self.frame = Frame::default();
        // the last picture shows another moment: do not blend with it
        self.count = 0;
    }

    fn fill_frame(&mut self, dt: f32) {
        let st = self.settings;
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
        f.jitter = jitter.extend(0.0).extend(0.0);
        f.vp = c.proj(aspect, jitter) * view;
        f.vp_cur = c.proj(aspect, Vec2::ZERO) * view;
        f.vp_prev = if self.count == 0 { f.vp_cur } else { prev.vp_cur };
        f.cam = c.pos.extend(self.time as f32);
        f.cam_prev = if self.count == 0 { f.cam } else { prev.cam };
        f.right = c.right().extend(t.x);
        f.up = c.up().extend(t.y);
        f.fwd = c.fwd().extend(NEAR);
        f.res = vec4(w, h, 1.0 / w, 1.0 / h);
        f.out_res = vec4(ow, oh, 1.0 / ow, 1.0 / oh);
        let sun = sun_dir(st.hour);
        let moon = vec3(-sun.x * 0.6 + 0.25, (-sun.y).max(0.55), -0.75).normalize();
        let is_sun = sun.y > -0.03;
        let key = if is_sun { sun } else { moon };
        f.sun = sun.extend(0.0);
        f.key = key.extend(is_sun as u32 as f32);
        let night = 1.0 - smooth(-0.2, -0.02, sun.y);
        let top = if is_sun { Vec3::splat(10.0) } else { vec3(0.35, 0.5, 0.8) * 0.055 * night };
        f.top_col = top.extend(0.0);
        f.key_col = (top * sky::sun_at_ground(key.y)).extend(night);
        let wd = vec2(0.42, 0.91).normalize();
        f.wind = vec4(wd.x, wd.y, st.wind, 0.0);
        // both scales of their pattern repeat after a kilometre
        let was = self.gone;
        self.gone = (was + wd * (2.5 + st.wind * 0.7) * dt) % 1000.0;
        f.gust = vec4(self.gone.x, self.gone.y, was.x, was.y);
        f.misc = vec4(self.count as f32, dt, 0.0, 0.0);
        f.scatter = self.scatter;
        let dark = 1.0 - smooth(0.02, 0.17, sun.y);
        let burn = self.lit.map_or(dark, |b| b as u32 as f32);
        self.heat += (burn - self.heat) * (1.0 - (-dt * 0.9).exp());
        if self.count == 0 || (self.heat - burn).abs() < 1e-3 {
            self.heat = burn;
        }
        // the flames never quite settle
        let tt = self.time as f32;
        // the glow breathes, it does not blink
        let flicker = 0.90 + 0.055 * (tt * 5.1).sin() * (tt * 2.9 + 1.0).sin() + 0.025 * (tt * 11.0 + 2.0 * (tt * 2.1).sin()).sin();
        f.fire = self.fire.extend(self.heat * flicker * 1.5);
        f.lamp = (self.lamp + Vec3::Y * 0.125).extend(dark * (0.96 + 0.04 * (tt * 7.0).sin()));
        f.sim = vec4(SIM_MIN.x, SIM_MIN.y, SIM_SIZE, 1.0 / SIM_SIZE);
        f.land = vec4(LAND_MIN.x, LAND_MIN.y, LAND_SIZE, 1.0 / LAND_SIZE);
        f.sea = vec4(OFFSHORE, 0.0, 0.0, 0.0);
        self.sky.note_light(key, st.cloud);
        Water::swell(f, st.swell);
        self.world.fit_shadows(f, &c, aspect, self.count);
    }

    pub fn resize(&mut self, size: (u32, u32), scale: f32) {
        if (self.t.out, self.quality.scale) == (size, scale) {
            return;
        }
        if !self.t.same_shape(size) {
            self.count = 0;
        }
        self.quality.scale = scale;
        self.t = self.post.targets(&self.g, &self.s, size, scale, &self.water, Some(&self.t));
        self.sea.attach(&self.g, &self.water, &self.floats.buf, &self.t);
        self.glow.attach(&self.g, &self.t);
    }

    /// Move the visitor and touch the scene. Call before `render`.
    pub fn act(&mut self, input: &Input, dt: f32) {
        self.water.brush.amount = 0.0;
        let aspect = self.t.out.0 as f32 / self.t.out.1 as f32;
        self.visitor.step(input, dt, &mut self.camera, aspect, &self.terrain, &mut self.water, self.settings.swell);
        if input.tap && input.pointer.is_some_and(|p| self.visitor.points_at(&self.camera, aspect, p, self.fire + Vec3::Y * 0.3, 0.55)) {
            self.lit = Some(!self.burning());
        }
    }

    /// Whether the camp fire is lit, or about to be.
    pub fn burning(&self) -> bool {
        self.lit.unwrap_or(sun_dir(self.settings.hour).y < 0.095)
    }

    /// Glide to one of [`VIEWS`], or cut to it when the visitor wants calm.
    pub fn go(&mut self, view: usize) {
        self.glide(&VIEWS[view % VIEWS.len()], None);
    }

    /// The same to any view, and in so many seconds.
    pub fn glide(&mut self, view: &View, time: Option<f32>) {
        self.visitor.go(view, time, &mut self.camera);
        if self.visitor.calm {
            self.count = 0;
        }
    }

    /// Put the visitor somewhere at once: x, y, z, yaw, pitch and field of view, as [`Engine::place`] gives them.
    pub fn stand(&mut self, at: [f32; 6]) {
        if at.iter().all(|v| v.is_finite()) {
            let to = Camera { pos: vec3(at[0], at[1], at[2]), yaw: at[3], pitch: at[4], fov: at[5].clamp(0.24, 1.22) };
            self.visitor.stand(to, &mut self.camera);
            self.count = 0;
        }
    }

    pub fn gliding(&self) -> bool {
        self.visitor.gliding()
    }

    /// Turn the head by so much to the right and up, on top of where the visitor looks.
    pub fn turn_aside(&mut self, by: Vec2) {
        self.visitor.aside = by;
    }

    /// How much of the detail in leaves and branches to keep, for a card that has too much to do. 1 is all that the quality has.
    pub fn thin_out(&mut self, share: f32) {
        self.world.reach = self.quality.reach * share;
    }

    pub fn place(&self) -> [f32; 6] {
        let c = self.visitor.steady(&self.camera);
        [c.pos.x, c.pos.y, c.pos.z, c.yaw, c.pitch, c.fov]
    }

    /// Repaint the sky and let the eye adapt at once, after jumping to another time of day.
    pub fn settle(&mut self) {
        self.sky.renew();
        self.count = 0;
    }

    /// Keep camera movement to what the visitor does.
    pub fn set_calm(&mut self, calm: bool) {
        self.visitor.calm = calm;
    }

    /// Start the clock over after a lap: numbers that grow for days get too coarse to move anything smoothly. Sea, foam and
    /// clouds go on as they were, but gulls, falling leaves and smoke jump.
    fn lap(&mut self) {
        self.time -= LAP;
        self.frame.cam.w -= LAP as f32;
        self.water.lap();
        self.sky.lap();
        self.world.lap();
    }

    /// Draw the picture `dt` seconds after the last one. With 0 everything stands still, and it is taken that nobody has
    /// looked for a while.
    pub fn render(&mut self, view: &TextureView, dt: f32) {
        // out of sight if possible, but not after more than a few hours
        if self.time > LAP && dt == 0.0 || self.time > 4.0 * LAP {
            self.lap();
        }
        // a number that stays exact in the shaders; whatever counts frames does so in powers of two
        if self.count >= 1 << 21 {
            self.count -= 1 << 20;
        }
        // the solver keeps a fixed step; when frames are slow the whole scene slows with it
        let dt = dt.min(self.water.longest());
        self.time += dt as f64;
        self.fill_frame(dt);
        self.world.cull(&self.g, &self.frame, &self.camera, self.count);
        let mut enc = self.g.device.create_command_encoder(&Default::default());
        self.sky.update(&self.g, &self.s, &self.mips, &mut enc, &self.frame, self.settings.cloud);
        self.frame.sky = self.sky.blend();
        self.g.queue.write_buffer(&self.s.frame, 0, bytemuck::bytes_of(&self.frame));
        self.water.update(&self.g, &self.s, &self.mips, &mut enc, self.settings.wind, dt);
        self.sea.simulate(&mut enc, &self.s);
        self.floats.step(&mut enc, &self.s);
        let foam = self.water.now;
        self.world.draw_shadows(&mut enc, &self.s, foam);
        let t = &self.t;
        {
            let c = Some(Color::TRANSPARENT);
            let colors = [0, 1, 2, 3].map(|i| (&t.gbuf[i].v, c));
            let mut p = color_pass(&mut enc, "g-buffer", &colors, Some((&t.depth.v, Some(0.0))));
            self.world.draw_main(&mut p, &self.s, foam);
        }
        let light = self.light.bind(&self.sky);
        self.post.light(&mut enc, &self.s, t, light);
        self.post.copy_under(&mut enc, t);
        {
            let colors = [(&t.lit.v, None), (&t.gbuf[3].v, None)];
            let mut p = color_pass(&mut enc, "water", &colors, Some((&t.depth.v, None)));
            p.set_bind_group(0, &self.s.bind, &[]);
            p.set_bind_group(1, light, &[]);
            self.sea.draw(&mut p, &self.water);
            self.glow.draw(&mut p);
        }
        self.post.shafts(&mut enc, &self.s, t, light);
        self.post.finish(&mut enc, &self.s, t, view, self.count as usize & 1);
        self.g.queue.submit([enc.finish()]);
        self.count += 1;
    }

    /// Render size as a share of the output size.
    pub fn scale(&self) -> f32 {
        self.quality.scale
    }

    pub fn queue(&self) -> &Queue {
        &self.g.queue
    }

    /// The painted leaf textures, for inspection.
    pub fn leaf_textures(&self) -> [&Texture; 2] {
        [&self.leaf[0].t, &self.leaf[1].t]
    }

    /// Triangles in the picture and in the shadow maps of the last frame, not counting the ground.
    pub fn drawn(&self) -> [u32; 2] {
        self.world.drawn
    }
}
