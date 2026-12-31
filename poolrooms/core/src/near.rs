//! The part of the maze that is near: 8 x 8 chunks around whoever looks at it. They are built, lit and thrown away as one walks.

use crate::bake::*;
use crate::faces::{faces, water};
use crate::finish::{shine, Shine};
use crate::gpu::*;
use crate::lists::{slot, Lists, ACROSS, PROBE_BYTES};
use crate::math::*;
use crate::mesh::{mesh, Glowing, Mesh};
use crate::scene::Eye;
use crate::site::{Lamp, Spot, Works};
use crate::solid::stack;
use crate::things::Thing;
use crate::tiles::*;
use crate::walk::{march, Ground};
use wgpu::*;

/// Whatever the maze is made of: everything built in the chunk at this place, counted in chunks.
pub trait Maze {
    fn build(&self, at: [i32; 2]) -> Works;
    fn sun(&self) -> Option<Sun>;
}

/// A chunk that has been built.
pub struct Chunk {
    /// In chunks.
    pub at: [i32; 2],
    /// Its solid tiles, a bit for each, the columns row by row.
    columns: Vec<u128>,
    pub lamps: Vec<Lamp>,
    pub lights: Vec<Glowing>,
    pub things: Vec<Thing>,
    pub spots: Vec<Spot>,
    pub corners: Buffer,
    pub indices: Buffer,
    /// How many of them are for what is above the water. The others are for what is under it.
    pub above: u32,
    pub under: u32,
    /// The surface of its water: x and z of the corners of so many triangles.
    pub water: Buffer,
    pub wet: u32,
    /// From where to where what is drawn of it reaches: something bent may end beyond its edge.
    pub lo: V3,
    pub hi: V3,
    /// Whether the open sky is above some of it.
    pub sky: bool,
    open: Buffer,
    open_count: u32,
    samples: Buffer,
    count: u32,
    /// How far apart they are, in tiles.
    spacing: f64,
    shining: Buffer,
    /// Flat lights and lamps that shine on it, and whether that is worked out for all of its neighbours.
    shine: [u32; 2],
    bound: Option<Bound>,
    /// How often light has been handed on in it.
    rounds: u32,
    /// Where its light is, once it has been measured, and how far it is switched on: from 0 to 1.
    pub layer: Option<u32>,
    pub awake: f64,
}

impl Chunk {
    fn new(gpu: &Gpu, works: Works, at: [i32; 2], care: Care, lists: &Lists) -> Self {
        let Works { solid, sheets, lamps, things, spots, paints, .. } = works;
        let mut all = faces(&solid, &paints);
        all.extend(sheets);
        let Mesh { corners, mut above, under, samples, lights, spacing } =
            mesh(solid.at, &all, &lamps, care.side, care.spacing);
        let (above_count, under_count) = (above.len() as u32, under.len() as u32);
        above.extend(under);
        let corner = [solid.at[0], 0, solid.at[1]].map(f64::from);
        let own = [corner, [corner[0] + f64::from(CHUNK), 0., corner[2] + f64::from(CHUNK)]];
        let [lo, hi] = corners.iter().fold(own, |[lo, hi], c| {
            let at: V3 = std::array::from_fn(|k| corner[k] + f64::from(c.at[k]) / 256.);
            [std::array::from_fn(|k| lo[k].min(at[k])), std::array::from_fn(|k| hi[k].max(at[k]))]
        });
        let triangles = |[x, z, u, v]: [i32; 4]| [[x, z], [u, z], [u, v], [x, z], [u, v], [x, v]];
        let pools: Vec<_> = water(&solid).into_iter().flat_map(triangles).map(|c| c.map(|n| n as f32)).collect();
        let [x0, z0] = solid.at;
        let columns = (0..CHUNK * CHUNK).map(|i| solid.column(x0 + i % CHUNK, z0 + i / CHUNK)).collect();
        Self {
            at,
            columns,
            lamps,
            things,
            spots,
            corners: gpu.filled("corners", BufferUsages::VERTEX, &corners),
            indices: gpu.filled("indices", BufferUsages::INDEX, &above),
            above: above_count,
            under: under_count,
            water: gpu.filled("water", BufferUsages::VERTEX, &pools),
            wet: pools.len() as u32,
            lo,
            hi,
            sky: lights.iter().any(|l| shine(l.glow) == Shine::Sky),
            open: gpu.filled("open", BufferUsages::STORAGE, &padded(&lists.open)),
            open_count: lists.open.len() as u32,
            samples: gpu.filled("samples", BufferUsages::STORAGE, &samples),
            count: samples.len() as u32,
            spacing,
            shining: gpu.buffer("shining", BufferUsages::UNIFORM, ((FLAT + LAMPS) * size_of::<Light>()) as u64),
            lights,
            shine: [0; 2],
            bound: None,
            rounds: 0,
            layer: None,
            awake: 0.,
        }
    }
    /// Its corner in tiles.
    pub fn corner(&self) -> [i32; 2] {
        self.at.map(|n| n * CHUNK)
    }
    /// Whether something of it may be drawn at a place.
    fn reaches(&self, at: V3) -> bool {
        (0..3).all(|k| (self.lo[k] - 1. ..self.hi[k] + 1.).contains(&at[k]))
    }
}

/// Fills up a list that shaders read by fours.
fn padded(list: &[u32]) -> Vec<u32> {
    let mut list = list.to_vec();
    list.resize(list.len().next_multiple_of(4).max(4), 0);
    list
}

/// What a chunk's light is being measured with.
struct Measuring {
    slot: usize,
    layer: u32,
    gathered: u32,
    glinted: u32,
}

pub struct Near {
    /// The first of the chunks that are near.
    corner: [i32; 2],
    chunks: Vec<Option<Chunk>>,
    pictures: Pictures,
    /// All that shaders have to know of it.
    pub group: BindGroup,
    /// Layers of the pictures that nobody uses.
    spare: Vec<u32>,
    measuring: Option<Measuring>,
    /// The only chunks that need light, for somebody who does not move.
    wanted: Option<Vec<[i32; 2]>>,
}

/// Nothing is to be seen that is farther away, in tiles: it grows dark there (`known_yet` in `scene.wgsl`).
pub const FARTHEST: f64 = 206.;
/// Chunks up to this many rows from the edge of the window have only the light in the air: more needs all that is around them.
const RIM: i32 = 1;
/// Layers for all others, and a few more for those that linger.
const LAYERS: u32 = ((ACROSS - 2 * RIM) * (ACROSS - 2 * RIM) + 8) as u32;

impl Near {
    /// What is in `group`.
    pub fn kinds() -> [Kind; 4] {
        [Kind::Layers, Kind::Layers, Kind::List, Kind::List]
    }
    /// `layout`: of `group`, see [`Near::kinds`].
    pub fn new(gpu: &Gpu, baker: &Baker, layout: &BindGroupLayout, eye: [f64; 2]) -> Self {
        let pictures = baker.pictures(gpu, LAYERS);
        let (light, path) = (stack_of(&pictures.light), stack_of(&pictures.path));
        let all = [view(&light), view(&path), pictures.world.as_entire_binding(), pictures.probes.as_entire_binding()];
        Self {
            corner: eye.map(|v| (v / f64::from(CHUNK)).round() as i32 - ACROSS / 2),
            chunks: (0..ACROSS * ACROSS).map(|_| None).collect(),
            group: gpu.bind("near", layout, &all),
            pictures,
            spare: (0..LAYERS).rev().collect(),
            measuring: None,
            wanted: None,
        }
    }

    /// Forgets everything: another level, or a place far away.
    pub fn go(&mut self, eye: [f64; 2]) {
        self.corner = eye.map(|v| (v / f64::from(CHUNK)).round() as i32 - ACROSS / 2);
        self.chunks.iter_mut().for_each(|c| *c = None);
        self.spare = (0..LAYERS).rev().collect();
        (self.measuring, self.wanted) = (None, None);
    }

    /// Where the graphics card begins to count tiles. What it knows repeats after [`WINDOW`], so this only changes by that much.
    pub fn base(&self) -> [f64; 2] {
        self.corner.map(|n| f64::from((n * CHUNK).div_euclid(WINDOW) * WINDOW))
    }
    /// From where to where the maze is known, seen from there: x, z, x, z.
    pub fn known(&self) -> [f32; 4] {
        let base = self.base();
        let local = |n: i32, i: usize| (f64::from(n * CHUNK) - base[i]) as f32;
        let [x, z] = self.corner;
        [local(x, 0), local(z, 1), local(x + ACROSS, 0), local(z + ACROSS, 1)]
    }
    /// Light that has been measured does not appear at once. `share`: how much of the way it gets with this step.
    pub fn wake(&mut self, share: f64) {
        for c in self.chunks.iter_mut().flatten().filter(|c| c.layer.is_some()) {
            c.awake = (c.awake + share).min(1.);
        }
    }
    pub fn chunks(&self) -> impl Iterator<Item = &Chunk> {
        self.chunks.iter().flatten()
    }
    /// The solid tiles of a column. All of them where nothing is known.
    pub fn column(&self, x: i32, z: i32) -> u128 {
        let at = [x, z].map(|n| n.div_euclid(CHUNK));
        match &self.chunks[slot(at)] {
            Some(c) if c.at == at => c.columns[(z.rem_euclid(CHUNK) * CHUNK + x.rem_euclid(CHUNK)) as usize],
            _ => u128::MAX,
        }
    }
    pub fn solid(&self, [x, y, z]: [i32; 3]) -> bool {
        self.column(x, z) & stack(y, y + 1) != 0 || !(LOW..HIGH).contains(&y)
    }

    /// Whether there is light at a place, x and z.
    pub fn lit(&self, at: [f64; 2]) -> bool {
        self.there(at.map(|v| (v / f64::from(CHUNK)).floor() as i32)).is_some_and(|c| c.layer.is_some())
    }

    fn within(&self, at: [i32; 2], rim: i32) -> bool {
        (0..2).all(|i| (rim..ACROSS - rim).contains(&(at[i] - self.corner[i])))
    }
    fn there(&self, at: [i32; 2]) -> Option<&Chunk> {
        self.chunks[slot(at)].as_ref().filter(|c| c.at == at)
    }
    fn around(at: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
        (0..9).map(move |i| [at[0] + i % 3 - 1, at[1] + i / 3 - 1])
    }

    /// Builds and lights what is near. `eye`: x and z, in tiles. `rays`: about how much work to do. Returns whether there was any.
    pub fn step(&mut self, gpu: &Gpu, baker: &Baker, maze: &dyn Maze, eye: [f64; 2], rays: f64) -> bool {
        for i in 0..2 {
            // the window waits until one is well past its middle, so that going to and fro does not build everything again
            let off = eye[i] / f64::from(CHUNK) - f64::from(self.corner[i] + ACROSS / 2);
            if off.abs() > 0.7 {
                self.corner[i] += off.round() as i32;
            }
        }
        let far = |at: [i32; 2]| -> f64 {
            (0..2).map(|i| ((f64::from(at[i]) + 0.5) * f64::from(CHUNK) - eye[i]).powi(2)).sum()
        };
        let missing = self.window().filter(|at| self.there(*at).is_none()).min_by(|a, b| far(*a).total_cmp(&far(*b)));
        if let Some(at) = missing {
            self.build(gpu, baker, maze, at);
            return true;
        }
        self.light(gpu, baker, maze.sun(), far, rays)
    }

    fn build(&mut self, gpu: &Gpu, baker: &Baker, maze: &dyn Maze, at: [i32; 2]) {
        let i = slot(at);
        if self.measuring.as_ref().is_some_and(|m| m.slot == i) {
            self.spare.extend(self.measuring.take().map(|m| m.layer));
        }
        if let Some(old) = self.chunks[i].take() {
            self.spare.extend(old.layer);
        }
        let works = maze.build(at);
        let lists = Lists::new(&works.solid);
        for (offset, bytes) in lists.parts(i) {
            gpu.write(&self.pictures.world, offset, bytes);
        }
        gpu.write(&self.pictures.probes, i as u64 * PROBE_BYTES, &lists.dark);
        let mut chunk = Chunk::new(gpu, works, at, baker.care, &lists);
        chunk.bound = Some(baker.bound(gpu, &self.pictures, &chunk.open, &chunk.samples, &chunk.shining));
        self.chunks[i] = Some(chunk);
        // light has to go to and fro between it and those around it
        for beside in Self::around(at) {
            if let Some(c) = self.chunks[slot(beside)].as_mut().filter(|c| c.at == beside) {
                c.shine = [0; 2];
                c.rounds = c.rounds.min(ROUNDS / 3);
            }
        }
    }

    /// Finds the lights that matter to a chunk, and tells the graphics card.
    fn shine(&mut self, gpu: &Gpu, at: [i32; 2]) {
        let base = self.base();
        let corner = at.map(|n| f64::from(n * CHUNK));
        let (lo, hi) = ([corner[0], 0., corner[1]], [corner[0], 0., corner[1]].map(|v| v + f64::from(CHUNK)));
        let mut flat: Vec<(f64, Light)> = Vec::new();
        let mut lamps = Vec::new();
        for c in (0..25).filter_map(|i| self.there([at[0] + i % 5 - 2, at[1] + i / 5 - 2])) {
            for l in &c.lights {
                let area = 4. * len(l.u) * len(l.v) / PI;
                flat.push((arrives(l.at, power(l.glow, area), lo, hi), Light::flat(l, base)));
            }
            for l in &c.lamps {
                lamps.push((arrives(l.at, power(l.glow, l.radius * l.radius), lo, hi), Light::lamp(l, base)));
            }
        }
        for list in [&mut flat, &mut lamps] {
            list.retain(|l| l.0 > 0.0004);
            list.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        flat.truncate(FLAT);
        lamps.truncate(LAMPS);
        let all: Vec<Light> = flat.iter().chain(&lamps).map(|l| l.1).collect();
        let chunk = self.chunks[slot(at)].as_mut().expect("it is there");
        gpu.write(&chunk.shining, 0, &all);
        chunk.shine = [flat.len() as u32, all.len() as u32];
    }

    fn job(&self, chunk: &Chunk, sun: Option<Sun>, counts: [u32; 4]) -> Job {
        let base = self.base();
        let local = |n: i32, i: usize| (f64::from(n * CHUNK) - base[i]) as f32;
        let mut job = Job {
            corner: [local(chunk.at[0], 0), 0., local(chunk.at[1], 1), 0.],
            known: self.known(),
            counts,
            lights: [chunk.shine[0], chunk.shine[1], 0, (slot(chunk.at) * crate::lists::PROBES) as u32],
            ..Job::default()
        };
        job.set_sun(sun);
        job
    }

    fn light(&mut self, gpu: &Gpu, baker: &Baker, sun: Option<Sun>, far: impl Fn([i32; 2]) -> f64, rays: f64) -> bool {
        let mut encoder = gpu.encoder("light");
        let (mut left, mut jobs) = (rays, 0);
        while left > 0. && jobs + 3 < JOBS {
            let done = self.spread(gpu, baker, &mut encoder, sun, &far, jobs);
            let done = done.or_else(|| self.measure(gpu, baker, &mut encoder, sun, &far, left, jobs));
            let Some(done) = done else { break };
            left -= done;
            jobs += 3;
        }
        gpu.submit(encoder);
        jobs > 0
    }

    /// The chunk that is to be measured next: the nearest one that has no light yet.
    fn next(&self, far: &impl Fn([i32; 2]) -> f64) -> Option<[i32; 2]> {
        let wanted = |at: [i32; 2]| self.wanted.as_ref().is_none_or(|w| w.contains(&at));
        let dark = self.chunks().filter(|c| c.layer.is_none() && self.within(c.at, RIM) && wanted(c.at));
        dark.map(|c| c.at).min_by(|a, b| far(*a).total_cmp(&far(*b)))
    }

    /// One more round of light in the air of a chunk: of those around the one that is measured next, the one that has seen the
    /// fewest. Returns how many rays that took.
    fn spread(
        &mut self,
        gpu: &Gpu,
        baker: &Baker,
        encoder: &mut CommandEncoder,
        sun: Option<Sun>,
        far: &impl Fn([i32; 2]) -> f64,
        i: u64,
    ) -> Option<f64> {
        let next = match &self.measuring {
            Some(m) => self.chunks[m.slot].as_ref()?.at,
            None => self.next(far)?,
        };
        let behind = Self::around(next).filter_map(|at| self.there(at)).filter(|c| c.rounds < ROUNDS);
        let at = behind.min_by(|a, b| a.rounds.cmp(&b.rounds).then(far(a.at).total_cmp(&far(b.at))))?.at;
        if self.there(at)?.shine == [0; 2] {
            self.shine(gpu, at);
        }
        let chunk = self.there(at)?;
        let mut job = self.job(chunk, sun, [0, chunk.open_count, baker.care.spread, chunk.rounds]);
        // the first rounds only bring the light there, the others are made one, so that no single one stands out
        job.corner[3] = if chunk.rounds < 5 { 1. } else { 1. / (chunk.rounds - 3) as f32 };
        job.turn = turned(chunk.rounds);
        if let (Some(bound), true) = (&chunk.bound, chunk.open_count > 0) {
            baker.work(gpu, encoder, &self.pictures, bound, Work::Spread, i, job);
        }
        let took = f64::from(chunk.open_count) * f64::from(baker.care.spread) * 1.5;
        self.chunks[slot(at)].as_mut()?.rounds += 1;
        Some(took + 1.)
    }

    /// Measures the light in the chunk that is nearest and has none yet.
    #[allow(clippy::too_many_arguments)]
    fn measure(
        &mut self,
        gpu: &Gpu,
        baker: &Baker,
        encoder: &mut CommandEncoder,
        sun: Option<Sun>,
        far: &impl Fn([i32; 2]) -> f64,
        left: f64,
        i: u64,
    ) -> Option<f64> {
        if self.measuring.is_none() {
            let at = self.next(far)?;
            if self.spare.is_empty() {
                let farthest = self.chunks().filter(|c| c.layer.is_some() && !self.within(c.at, RIM));
                let old = farthest.max_by(|a, b| far(a.at).total_cmp(&far(b.at)))?.at;
                self.spare.extend(self.chunks[slot(old)].as_mut()?.layer.take());
            }
            self.measuring = Some(Measuring { slot: slot(at), layer: self.spare.pop()?, gathered: 0, glinted: 0 });
        }
        let m = self.measuring.as_ref()?;
        let chunk = self.chunks[m.slot].as_ref()?;
        let rays = baker.care.rays;
        let (what, from, each) = if m.gathered < chunk.count {
            (Work::Gather, m.gathered, f64::from(rays) * 1.4)
        } else if m.glinted < chunk.count {
            (Work::Glint, m.glinted, 90.)
        } else {
            (Work::Smooth, 0, 0.1)
        };
        let slice = ((left / each) as u32).next_multiple_of(64).clamp(256, 8192);
        let to = if what == Work::Smooth { chunk.count } else { (from + slice).min(chunk.count) };
        let mut job = self.job(chunk, sun, [from, to, rays, (chunk.spacing * 256.) as u32]);
        job.corner[3] = m.layer as f32;
        baker.work(gpu, encoder, &self.pictures, chunk.bound.as_ref()?, what, i, job);
        let took = f64::from(to - from) * each;
        match (what, self.measuring.as_mut()?) {
            (Work::Gather, m) => m.gathered = to,
            (Work::Glint, m) => m.glinted = to,
            _ => {
                let m = self.measuring.take()?;
                self.chunks[m.slot].as_mut()?.layer = Some(m.layer);
            }
        }
        Some(took + 1.)
    }

    /// Whether all chunks are there.
    pub fn built(&self) -> bool {
        self.chunks.iter().zip(self.window()).all(|(_, at)| self.there(at).is_some())
    }
    fn window(&self) -> impl Iterator<Item = [i32; 2]> {
        let [x, z] = self.corner;
        (0..ACROSS * ACROSS).map(move |i| [x + i % ACROSS, z + i / ACROSS])
    }

    /// How much of what is within `radius` tiles has its light, from 0 to 1.
    pub fn ready(&self, eye: [f64; 2], radius: f64) -> f64 {
        let near = |i: usize, n: i32| {
            let lo = f64::from(n * CHUNK);
            (lo - eye[i]).max(eye[i] - lo - f64::from(CHUNK)) < radius
        };
        let asked: Vec<_> = match &self.wanted {
            Some(all) => all.clone(),
            None => self.window().filter(|at| self.within(*at, RIM) && near(0, at[0]) && near(1, at[1])).collect(),
        };
        let done = asked.iter().filter(|at| self.there(**at).is_some_and(|c| c.layer.is_some())).count();
        done as f64 / asked.len().max(1) as f64
    }

    /// From now on only what can be seen from one place gets its light, or everything near again.
    pub fn stay(&mut self, eye: Option<(&Eye, f64)>) {
        self.wanted = eye.map(|(eye, aspect)| self.visible(eye, aspect));
    }
    pub fn stays(&self) -> bool {
        self.wanted.is_some()
    }
    /// The chunks that somebody sees, also in the water. `aspect`: how many times as wide as high the picture is.
    fn visible(&self, eye: &Eye, aspect: f64) -> Vec<[i32; 2]> {
        let mut seen: Vec<[i32; 2]> = Vec::new();
        // follows a line, and returns how far it goes
        let mut look = |from: V3, way: V3, most: f64| {
            let mut note = |at: [i32; 2]| {
                if !seen.contains(&at) {
                    seen.push(at);
                }
            };
            let far = march(self, from, way, most, |at| note(at.map(|n| n.div_euclid(CHUNK))));
            // what is bent may belong to a chunk beside the one it is in
            if let Some(far) = far {
                let end = add(from, mul(way, far));
                let at = [end[0], end[2]].map(|v| v.floor() as i32).map(|n| n.div_euclid(CHUNK));
                Self::around(at).filter_map(|at| self.there(at)).filter(|c| c.reaches(end)).for_each(|c| note(c.at));
            }
            far.unwrap_or(most)
        };
        let ahead = ahead(eye.turn, eye.up);
        let right = norm(cross(ahead, [0., 1., 0.]));
        let up = cross(right, ahead);
        // a little more, as the view may turn a little
        let high = (eye.fov / 2. + 0.1).tan();
        const ROWS: i32 = 56;
        let across = (f64::from(ROWS) * aspect.clamp(0.3, 4.)) as i32;
        for j in 0..=ROWS {
            for i in 0..=across {
                let [x, y] = [(i, across), (j, ROWS)].map(|(n, of)| 2. * f64::from(n) / f64::from(of) - 1.);
                let way = add(ahead, add(mul(right, x * high * aspect), mul(up, y * high)));
                let way = norm(way);
                let far = look(eye.at, way, FARTHEST);
                // and once more where water throws it back
                let water = -eye.at[1] / way[1].min(-1e-9);
                if way[1] < 0. && water < far {
                    let from = add(eye.at, mul(way, water));
                    look(from, [way[0], -way[1], way[2]], FARTHEST - water);
                }
            }
        }
        seen.retain(|at| self.within(*at, RIM));
        seen
    }
}

impl Ground for Near {
    fn column(&self, x: i32, z: i32) -> u128 {
        Near::column(self, x, z)
    }
}

/// Turns the rays of a round some other way than those of all other rounds.
fn turned(round: u32) -> [[f32; 4]; 3] {
    let mut c = crate::chance::Chance::at(7, &[round as i32]);
    let a = norm([c.between(-1., 1.), c.between(-1., 1.), c.between(-1., 1.) + 0.01]);
    let b = norm(cross(a, if a[1].abs() < 0.8 { [0., 1., 0.] } else { [1., 0., 0.] }));
    [a, b, cross(a, b)].map(|[x, y, z]| [x as f32, y as f32, z as f32, 0.])
}
