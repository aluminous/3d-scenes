//! Light from all sides, found out with rays once and then only looked up: how much of the sky every wall and floor of the street
//! gets, straight or thrown back by others, what sunny places throw to it, and what lit windows do. Buildings stand still, so all
//! this holds until the sun has moved on or other lamps are lit. For cards that can trace rays, see rays.rs, but it takes far
//! fewer than looking from every pixel in every frame.
//!
//! Every face outdoors has a tile of its own in a large picture, with a texel in each of its corners at least. A layer of that
//! picture belongs to a stretch of the city. In every frame some tiles of one stretch are filled, the nearest stretch first,
//! until nothing is left to do. A stretch is worked on out of sight, and what was found is smoothed before it counts.
//!
//! Shaders: baking.wgsl fills the tiles, settle.wgsl smooths them, baked_find.wgsl looks them up while the city is painted, and all_round_baked.wgsl makes
//! light of it.

use super::gpu::{BYTES, Gpu, Holds, LIGHT, Look, paint, part, slot, target, wgsl};
use super::rays::{Rays, Traced};
use super::things::Stock;
use crate::builder::{Vertex, flag};
use crate::env::Env;
use crate::math::Vec3;
use wgpu::*;

/// Stretches of the street that have room in the picture.
const LAYERS: u32 = 20;
/// Meters from one texel of a face to the next, if there is room, and how many there are along an edge at most.
const FINEST: f32 = 1.;
const MOST: u32 = 48;
/// Farther away than that what is guessed is good enough, in meters.
const REACH: f64 = 330.;
/// Things closer than that to a stretch throw their shade on it, in meters.
const THINGS_COUNT: f64 = 40.;
/// How far the sun moves until it is worth another look, as the cosine of the angle: 2 degrees.
const MOVED: f64 = 0.9994;
/// And how many more windows have to be lit, of 1.
const RELIT: f64 = 0.08;

/// Puts some of the new in place of the old.
const MIX: BlendState = {
    let mix = BlendComponent {
        src_factor: BlendFactor::Constant,
        dst_factor: BlendFactor::OneMinusConstant,
        operation: BlendOperation::Add,
    };
    BlendState { color: mix, alpha: mix }
};

/// Where the texels of a face are, `Tile` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct Tile {
    at: [u16; 2],
    size: [u16; 2],
    face: u32,
}

/// What a part of the work has to know, `Job` in the shader.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Job {
    /// From where the scene was put together to where the stretch begins.
    offset: [f32; 3],
    /// Whether there is a sun or a moon.
    lit: f32,
    light: [f32; 3],
    round: f32,
    size: [f32; 2],
    unused_too: [f32; 2],
}

/// How often rays go out from each texel, to other sides every time. The first time counts at once.
const ROUNDS: u32 = 4;

/// The light under which something was looked at.
#[derive(Clone, Copy, Debug)]
struct Hour {
    light: Option<Vec3>,
    night: bool,
    /// Share of the windows that are lit.
    windows: f64,
}

impl Hour {
    fn of(env: &Env) -> Self {
        let light = (env.light_color.max_element() > 1e-4).then_some(env.light);
        Self { light, night: env.night > 0.5, windows: env.lit }
    }

    /// Whether what was found then is still good enough.
    fn does_for(&self, now: &Self) -> bool {
        let same_sun = match (self.light, now.light) {
            (Some(then), Some(now)) => then.dot(now) > MOVED,
            (then, now) => then.is_some() == now.is_some(),
        };
        // at night nobody sees what the moon throws back, and by day nobody sees what the windows do
        self.night == now.night && if now.night { (self.windows - now.windows).abs() < RELIT } else { same_sun }
    }

    /// The less they are alike, the sooner it is worth another look: 0 to 1.
    fn likeness(&self, now: &Self) -> f64 {
        match (self.light, now.light) {
            (Some(then), Some(now)) => then.dot(now).max(0.),
            _ => 0.99,
        }
    }
}

/// The tiles of a stretch.
struct Tiles {
    /// The place of the stretch among all, `Stretch::place`.
    stretch: usize,
    layer: u32,
    /// Where in the picture each corner is, along with the vertices of the stretch.
    places: Buffer,
    group: BindGroup,
    settle: BindGroup,
    /// How many texels there are up to the end of each tile.
    ends: Vec<u32>,
    found: Option<Hour>,
    /// How often rays have gone out under that light, and whether other light was there before.
    rounds: u32,
    again: bool,
    /// How far it has taken the place of what is guessed, 0 to 1.
    share: f64,
}

/// What the baker has to know of a stretch.
pub struct Site {
    /// Its place among all stretches.
    pub stretch: usize,
    /// How far it is, where it begins as seen from the camera, and whether the stretches around it are there.
    pub away: f64,
    pub offset: Vec3,
    pub complete: bool,
}

/// What is being worked on: a stretch, the first tile that is still to be filled, and all that stays the same meanwhile.
struct Work {
    stretch: usize,
    next: usize,
    /// How much of it counts, beside what was found before.
    share: f64,
    hour: Hour,
}

pub struct Baker {
    pub rays: Rays,
    picture: Texture,
    layers: Vec<TextureView>,
    tiles: Vec<Tiles>,
    /// Where the tiles of a stretch are filled.
    fresh: TextureView,
    pipeline: RenderPipeline,
    layout: BindGroupLayout,
    settle: RenderPipeline,
    settle_layout: BindGroupLayout,
    job: Buffer,
    work: Option<Work>,
}

impl Baker {
    /// The picture that light is looked up in. It has fewer texels where shadow maps have, too.
    pub fn picture(gpu: &Gpu, shadow_texels: u32) -> Texture {
        gpu.canvas("baked light", [1024, shadow_texels / 4, LAYERS], BYTES, 1)
    }

    pub fn new(
        gpu: &Gpu,
        base: &BindGroupLayout,
        quads: &Buffer,
        things: &mut Stock,
        sheets: &TextureView,
        picture: Texture,
    ) -> Self {
        let rays = Rays::new(gpu, Traced { people: false, ..Traced::ALL }, quads, things, sheets);
        let kinds = [
            (24, Holds::Scene),
            (25, Holds::List),
            (26, Holds::List),
            (27, Holds::Layers),
            (30, Holds::Slot(size_of::<Job>() as u64)),
            (31, Holds::List),
            (32, Holds::List),
        ];
        let layout = gpu.layout("baking", ShaderStages::VERTEX_FRAGMENT, &kinds);
        let source = wgsl!("ray_query" "common" "frame" "panes" "side" "rays" "shine" "baking");
        let module = gpu.module("baking", source);
        let pipeline = gpu.pipeline(&Look {
            layouts: &[base, &layout],
            targets: &[target(LIGHT, None)],
            ..Look::new("baking", &module, "tile", Some("find_light"))
        });
        let settle_layout =
            gpu.layout("settle", ShaderStages::VERTEX_FRAGMENT, &[(0, Holds::Texture), (1, Holds::List)]);
        let module = gpu.module("settle", wgsl!("settle"));
        let settle = gpu.pipeline(&Look {
            layouts: &[&settle_layout],
            targets: &[target(BYTES, Some(MIX))],
            ..Look::new("settle", &module, "tile", Some("settle"))
        });
        let fresh = gpu.canvas("fresh light", [picture.width(), picture.height(), 1], LIGHT, 1);
        Self {
            fresh: part(&fresh, 0, 0),
            settle,
            settle_layout,
            layers: (0..LAYERS).map(|i| part(&picture, i, 0)).collect(),
            job: gpu.buffer("baking", BufferUsages::UNIFORM, size_of::<Job>() as u64),
            rays,
            tiles: Vec::new(),
            picture,
            pipeline,
            layout,
            work: None,
        }
    }

    /// Finds room for the faces of a stretch that has arrived, if there is any. `stretch`: its place among all.
    pub fn learn(&mut self, gpu: &Gpu, stretch: usize, solid: &[Vertex], vertices: &Buffer) {
        let Some(layer) = (0..LAYERS).find(|i| self.tiles.iter().all(|t| t.layer != *i)) else { return };
        let size = [self.picture.width(), self.picture.height()];
        let tiles = arrange(solid, size);
        if tiles.is_empty() {
            return;
        }
        let ends = tiles.iter().scan(0, |sum, t| {
            *sum += u32::from(t.size[0]) * u32::from(t.size[1]);
            Some(*sum)
        });
        let list = gpu.filled("tiles", BufferUsages::STORAGE, &tiles);
        let group = gpu.bind(
            "baking",
            &self.layout,
            &[
                (24, self.rays.scene.as_binding()),
                (25, self.rays.sides.as_entire_binding()),
                (26, self.rays.members.as_entire_binding()),
                (27, BindingResource::TextureView(&self.rays.sheets)),
                (30, slot(&self.job, size_of::<Job>() as u64)),
                (31, list.as_entire_binding()),
                (32, vertices.as_entire_binding()),
            ],
        );
        let fresh = BindingResource::TextureView(&self.fresh);
        let settle = gpu.bind("settle", &self.settle_layout, &[(0, fresh), (1, list.as_entire_binding())]);
        self.tiles.push(Tiles {
            stretch,
            layer,
            places: gpu.filled("places in baked light", BufferUsages::VERTEX, &places(&tiles, solid.len(), size)),
            group,
            settle,
            ends: ends.collect(),
            found: None,
            rounds: 0,
            again: false,
            share: 0.,
        });
    }

    /// A stretch is gone.
    pub fn forget(&mut self, stretch: usize) {
        if self.work.as_ref().is_some_and(|w| w.stretch == stretch) {
            self.work = None;
        }
        for t in self.tiles.extract_if(.., |t| t.stretch == stretch) {
            t.places.destroy();
        }
    }

    fn of(&self, stretch: usize) -> Option<&Tiles> {
        self.tiles.iter().find(|t| t.stretch == stretch)
    }

    /// For each corner of a stretch, where its light is.
    pub fn places(&self, stretch: usize) -> Option<&Buffer> {
        self.of(stretch).map(|t| &t.places)
    }

    /// Which layer the light of a stretch is in, then how far it already counts as a fraction; below 0 there is none.
    pub fn about(&self, stretch: usize) -> f32 {
        let found = self.of(stretch).filter(|t| t.found.is_some());
        found.map_or(-1., |t| t.layer as f32 + t.share as f32 * 0.99)
    }

    /// What has been found counts more and more, and after so many seconds altogether.
    pub fn appear(&mut self, dt: f64) {
        for t in self.tiles.iter_mut().filter(|t| t.found.is_some()) {
            t.share = (t.share + dt).min(1.);
        }
    }

    /// Does a part of what is still to do, about so many texels, and says whether anything was left. `gather` puts all that
    /// stands around into the scene, as seen from the camera; only then is anything of it needed.
    #[allow(clippy::too_many_arguments)] // everything comes together here
    pub fn run(
        &mut self,
        gpu: &Gpu,
        base: &BindGroup,
        encoder: &mut CommandEncoder,
        env: &Env,
        texels: u32,
        sites: &[Site],
        instances: &Buffer,
        gather: impl FnOnce(&mut Rays, f64),
    ) -> bool {
        let now = Hour::of(env);
        if self.work.is_none() {
            // the nearest of those that have nothing yet, or else of those for which the sun has moved on
            let due = |s: &Site| {
                let tiles = self.of(s.stretch).filter(|_| s.complete && s.away < REACH)?;
                let found = tiles.found;
                let later = match found {
                    None => 0.,
                    // two degrees more count as much as 180 m, so that all have their turn while the day hurries by
                    Some(found) if !found.does_for(&now) => 1e5 * found.likeness(&now),
                    Some(_) if tiles.rounds < ROUNDS => 2e5,
                    Some(_) => return None,
                };
                Some(s.away + later)
            };
            let next = sites.iter().filter_map(|s| Some((due(s)?, s))).min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, site)) = next else { return false };
            self.rays.begin();
            gather(&mut self.rays, site.offset.z);
            self.rays.build(gpu, base, instances, encoder);
            // what has already been found stays, but if the sun has moved on, half of it goes in every round, so that no light jumps
            let tiles = self.tiles.iter_mut().find(|t| t.stretch == site.stretch).expect("one that is due");
            if tiles.found.is_some_and(|found| !found.does_for(&now)) {
                (tiles.rounds, tiles.again) = (0, true);
            }
            let number = tiles.rounds;
            let share = if tiles.again { 0.5 } else { 1. / f64::from(number + 1) };
            // the scene stays as it is until all tiles are filled, wherever the camera goes meanwhile
            let job = Job {
                offset: site.offset.as_vec3().to_array(),
                lit: f32::from(u8::from(now.light.is_some())),
                light: now.light.unwrap_or(Vec3::Y).as_vec3().to_array(),
                round: number as f32,
                size: [self.picture.width(), self.picture.height()].map(|v| v as f32),
                unused_too: [0.; 2],
            };
            gpu.queue.write_buffer(&self.job, 0, bytemuck::bytes_of(&job));
            self.work = Some(Work { stretch: site.stretch, next: 0, share, hour: now });
        }
        let Some(work) = &mut self.work else { return false };
        let Some(tiles) = self.tiles.iter_mut().find(|t| t.stretch == work.stretch) else { return false };
        let done = if work.next == 0 { 0 } else { tiles.ends[work.next - 1] };
        let to = tiles.ends.partition_point(|&end| end <= done + texels).clamp(work.next + 1, tiles.ends.len());
        let mut pass = gpu.draw(encoder, "baking", &[paint(&self.fresh, true)], None);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, base, &[]);
        pass.set_bind_group(1, &tiles.group, &[0]);
        pass.draw(0..6, work.next as u32..to as u32);
        drop(pass);
        work.next = to;
        if to == tiles.ends.len() {
            let mut pass = gpu.draw(encoder, "settle", &[paint(&self.layers[tiles.layer as usize], true)], None);
            let share = work.share;
            pass.set_blend_constant(Color { r: share, g: share, b: share, a: share });
            pass.set_pipeline(&self.settle);
            pass.set_bind_group(0, &tiles.settle, &[]);
            pass.draw(0..6, 0..to as u32);
            tiles.found = Some(work.hour);
            tiles.rounds += 1;
            self.work = None;
        }
        true
    }
}

/// Room for every face outdoors, in rows of tiles that are about equally high. Texels lie farther apart if there are too many.
fn arrange(corners: &[Vertex], size: [u32; 2]) -> Vec<Tile> {
    let edge = |a: &Vertex, b: &Vertex| a.pos.iter().zip(b.pos).map(|(a, b)| (a - b) * (a - b)).sum::<f32>().sqrt();
    let faces: Vec<(u32, [f32; 2])> = (0..)
        .zip(corners.as_chunks::<4>().0)
        .filter(|(_, f)| f[0].flags & flag::INSIDE == 0)
        .map(|(i, f)| (i, [edge(&f[0], &f[1]).max(edge(&f[3], &f[2])), edge(&f[1], &f[2]).max(edge(&f[0], &f[3]))]))
        .collect();
    let mut apart = FINEST;
    loop {
        let along = |meters: f32| ((meters / apart).ceil() as u32 + 1).clamp(2, MOST) as u16;
        let mut tiles: Vec<Tile> =
            faces.iter().map(|&(face, meters)| Tile { at: [0; 2], size: meters.map(along), face }).collect();
        tiles.sort_by_key(|t| std::cmp::Reverse((t.size[1], t.size[0])));
        let (mut x, mut y, mut high) = (0, 0, 0);
        for t in &mut tiles {
            let [w, h] = t.size.map(u32::from);
            if x + w > size[0] {
                (x, y, high) = (0, y + high, 0);
            }
            t.at = [x as u16, y as u16];
            (x, high) = (x + w, high.max(h));
        }
        if y + high <= size[1] {
            return tiles;
        }
        apart *= 1.15;
        if apart > 1e3 {
            return Vec::new();
        }
    }
}

/// Where in the picture each corner of these faces is, 0 to 65535: in the middle of a texel, so that nothing of the tiles beside
/// it gets in. Faces without a tile get the greatest number.
fn places(tiles: &[Tile], corners: usize, size: [u32; 2]) -> Vec<[u16; 2]> {
    let mut all = vec![[u16::MAX; 2]; corners];
    for t in tiles {
        let edge = |i: usize, far: bool| {
            let texel = f32::from(t.at[i]) + if far { f32::from(t.size[i]) - 0.5 } else { 0.5 };
            (texel / size[i] as f32 * 65535.).round() as u16
        };
        let [low, high] = [false, true].map(|far| [edge(0, far), edge(1, far)]);
        let first = t.face as usize * 4;
        all[first..first + 4].copy_from_slice(&[low, [high[0], low[1]], high, [low[0], high[1]]]);
    }
    all
}

/// Whether something is near enough to a stretch that begins at `z` to throw its shade there.
pub fn is_near(at: Vec3, z: f64) -> bool {
    (at.z - z - crate::path::L / 2.).abs() < crate::path::L / 2. + THINGS_COUNT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stretch::Key;

    #[test]
    fn every_face_outdoors_has_a_tile_of_its_own() {
        for (key, size) in [(Key::Near(0), [1024, 512]), (Key::Near(5), [1024, 256])] {
            let chunk = key.build();
            let solid = &chunk.verts[..chunk.solid as usize];
            let tiles = arrange(solid, size);
            let outdoors = solid.as_chunks::<4>().0.iter().filter(|f| f[0].flags & flag::INSIDE == 0).count();
            assert_eq!(tiles.len(), outdoors);
            let mut taken = vec![false; (size[0] * size[1]) as usize];
            for t in &tiles {
                for y in t.at[1]..t.at[1] + t.size[1] {
                    for x in t.at[0]..t.at[0] + t.size[0] {
                        let texel = &mut taken[usize::from(y) * size[0] as usize + usize::from(x)];
                        assert!(!std::mem::replace(texel, true), "two faces at {x}, {y}");
                    }
                }
            }
            let places = places(&tiles, solid.len(), size);
            assert!(places.iter().filter(|p| **p == [u16::MAX; 2]).count() == solid.len() - outdoors * 4);
        }
    }

    #[test]
    fn another_look_is_worth_it_when_the_sun_has_moved() {
        let hour = |degrees: f64, windows| {
            let (y, x) = degrees.to_radians().sin_cos();
            Hour { light: Some(Vec3::new(x, y, 0.)), night: windows > 0., windows }
        };
        assert!(hour(40., 0.).does_for(&hour(41., 0.)));
        assert!(!hour(40., 0.).does_for(&hour(43., 0.)));
        assert!(hour(40., 0.5).does_for(&hour(60., 0.52)), "the moon does not matter");
        assert!(!hour(40., 0.5).does_for(&hour(40., 0.3)));
    }
}
