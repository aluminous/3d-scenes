//! Everything that stands or moves in the city, as the graphics card holds it, and how it is drawn.

use std::ops::Range;

use bytemuck::Zeroable;
use tabletop_gen::actors::tree;
use tabletop_gen::builder::{Buf, Vertex};
use tabletop_gen::draw::*;
use tabletop_gen::world::World;
use wgpu::*;

use crate::gpu::*;
use crate::math::*;

/// Trees closer than this show their finer shape.
const FINE: f64 = 820.0;

/// A ball round something.
#[derive(Clone, Copy, Debug, Default)]
struct Ball {
    p: P3,
    r: f64,
}
impl Ball {
    /// Round all these places.
    fn round(points: impl Iterator<Item = [f32; 3]> + Clone) -> Self {
        let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in points.clone() {
            for k in 0..3 {
                low[k] = low[k].min(p[k].into());
                high[k] = high[k].max(p[k].into());
            }
        }
        let p: P3 = std::array::from_fn(|k| (low[k] + high[k]) / 2.0);
        Self { p, r: points.map(|q| length(sub(q.map(f64::from), p))).fold(0.0, f64::max) }
    }
    /// Grows until it holds another ball.
    fn hold(&mut self, o: Ball) {
        let d = sub(o.p, self.p);
        let l = length(d);
        if l == 0.0 {
            self.r = self.r.max(o.r);
            return;
        }
        for side in [1.0, -1.0] {
            let v = sub(add(o.p, d, side * o.r / l), self.p);
            let l = length(v);
            if l > self.r {
                let grow = (l - self.r) / 2.0;
                self.p = add(self.p, v, grow / l);
                self.r += grow;
            }
        }
    }
    /// The same ball round something that has been moved, turned and stretched.
    fn placed(&self, at: &Placed) -> Self {
        let m = at.m.map(|r| r.map(f64::from));
        let p = m.map(|r| r[0] * self.p[0] + r[1] * self.p[1] + r[2] * self.p[2] + r[3]);
        let stretch = (0..3).map(|k| m[0][k] * m[0][k] + m[1][k] * m[1][k] + m[2][k] * m[2][k]);
        Self { p, r: self.r * stretch.fold(0.0, f64::max).sqrt() }
    }
}

/// Which part of the buffers a shape takes up.
#[derive(Clone, Debug, Default)]
struct Shape {
    indices: Range<u32>,
    base: i32,
}
/// A shape that stays where it is.
struct Block {
    shape: Shape,
    ball: Ball,
}
/// Trees of one kind that stand close together: one shape for close by, one for further away.
struct Grove {
    shapes: [Shape; 2],
    ball: Ball,
    places: Range<u32>,
}

/// Collects shapes for the big buffers.
#[derive(Default)]
struct Shapes {
    corners: Vec<Vertex>,
    bark: Vec<TreeVertex>,
    leaves: Vec<LeafVertex>,
    indices: Vec<u32>,
}
impl Shapes {
    fn put<V: Copy>(to: &mut Vec<V>, indices: &mut Vec<u32>, corners: &[V], order: &[u32]) -> Shape {
        let shape = Shape { indices: indices.len() as u32..(indices.len() + order.len()) as u32, base: to.len() as i32 };
        to.extend_from_slice(corners);
        indices.extend_from_slice(order);
        shape
    }
    fn solid(&mut self, b: &Buf) -> Shape {
        Self::put(&mut self.corners, &mut self.indices, &b.v, &b.idx)
    }
    fn block(&mut self, b: &Buf) -> Option<Block> {
        let ball = || Ball::round(b.v.iter().map(|v| v.pos));
        (!b.is_empty()).then(|| Block { shape: self.solid(b), ball: ball() })
    }
}

/// Things of one kind that move or come and go: their shape, and where in the list of this frame they are.
#[derive(Clone, Default)]
struct Crew {
    shape: Shape,
    list: Range<u32>,
}

/// One set of pipelines: for the picture, or for shadows.
pub struct Looks {
    still: RenderPipeline,
    land: RenderPipeline,
    placed: RenderPipeline,
    tree: RenderPipeline,
    leaf: RenderPipeline,
    thing: RenderPipeline,
    figure: RenderPipeline,
    /// Water and the hills on the horizon throw no shadows.
    rest: Option<(RenderPipeline, RenderPipeline)>,
}

const CORNER: [VertexAttribute; 5] =
    vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Float32x2, 3 => Uint8x4, 4 => Unorm8x4];
const BARK: [VertexAttribute; 3] = vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
const LEAF: [VertexAttribute; 4] = vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x2];
const PLACED: [VertexAttribute; 4] = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x2];
const THING: [VertexAttribute; 3] = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Unorm8x4];
const FIGURE: [VertexAttribute; 4] = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Unorm8x4, 8 => Unorm8x4];

fn corners<V>(attributes: &'static [VertexAttribute]) -> VertexBufferLayout<'static> {
    VertexBufferLayout { array_stride: size_of::<V>() as u64, step_mode: VertexStepMode::Vertex, attributes }
}
fn copies<V>(attributes: &'static [VertexAttribute]) -> VertexBufferLayout<'static> {
    VertexBufferLayout { step_mode: VertexStepMode::Instance, ..corners::<V>(attributes) }
}

impl Looks {
    /// For the picture itself. `frame` and `around` are the layouts of the two groups of bindings.
    pub fn picture(gpu: &Gpu, frame: &BindGroupLayout, around: &BindGroupLayout, samples: u32) -> Self {
        const FRAME: &str = include_str!("shaders/frame.wgsl");
        const SKY: &str = include_str!("shaders/sky.wgsl");
        const AROUND: &str = include_str!("shaders/around.wgsl");
        const SHAPES: &str = concat!(include_str!("shaders/shapes.wgsl"), include_str!("shaders/points.wgsl"));
        const SURFACE: &str = include_str!("shaders/surface.wgsl");
        const WAVES: &str = include_str!("shaders/waves.wgsl");
        let surface = |name, own| gpu.module(name, &[FRAME, SKY, AROUND, SHAPES, SURFACE, own]);
        let city = surface("city", include_str!("shaders/city.wgsl"));
        let land = surface("land", include_str!("shaders/land.wgsl"));
        let tree = surface("tree", include_str!("shaders/tree.wgsl"));
        let water = gpu.module("water", &[FRAME, SKY, AROUND, SHAPES, WAVES, include_str!("shaders/water.wgsl")]);
        let make = |label, module, vertex, fragment, buffers: &[VertexBufferLayout], closed| {
            gpu.pipeline(&Look {
                label,
                module,
                vertex,
                fragment: Some(fragment),
                layouts: &[frame, around],
                buffers,
                targets: &[COLOUR],
                depth: Some(Hides::Yes),
                closed,
                samples,
            })
        };
        let corner = corners::<Vertex>(&CORNER);
        let placed = copies::<Placed>(&PLACED);
        let bark = [corners::<TreeVertex>(&BARK), placed.clone()];
        let leaf = [corners::<LeafVertex>(&LEAF), placed.clone()];
        let thing = [corner.clone(), copies::<Thing>(&THING)];
        let figure = [corner.clone(), copies::<Figure>(&FIGURE)];
        let still = std::slice::from_ref(&corner);
        Self {
            still: make("city", &city, "vs_still", "fs", still, true),
            land: make("land", &land, "vs_still", "fs", still, true),
            placed: make("placed", &city, "vs_placed", "fs", &[corner.clone(), placed], true),
            tree: make("tree", &tree, "vs_tree", "fs", &bark, true),
            leaf: make("leaf", &tree, "vs_leaf", "fs_leaf", &leaf, false),
            thing: make("thing", &city, "vs_thing", "fs", &thing, true),
            figure: make("figure", &city, "vs_figure", "fs", &figure, true),
            rest: Some((
                make("water", &water, "vs_still", "fs", still, true),
                make("horizon", &city, "vs_still", "fs", still, false),
            )),
        }
    }
    /// For the maps of shadows: depth only.
    pub fn shadows(gpu: &Gpu, frame: &BindGroupLayout) -> Self {
        let parts = [
            include_str!("shaders/frame.wgsl"),
            include_str!("shaders/shapes.wgsl"),
            include_str!("shaders/shadows.wgsl"),
        ];
        let module = gpu.module("shadows", &parts);
        let make = |label, vertex, buffers: &[VertexBufferLayout]| {
            gpu.pipeline(&Look {
                label,
                module: &module,
                vertex,
                fragment: None,
                layouts: &[frame],
                buffers,
                targets: &[],
                depth: Some(Hides::Shadow),
                closed: false,
                samples: 1,
            })
        };
        let corner = corners::<Vertex>(&CORNER);
        let placed = copies::<Placed>(&PLACED);
        let still = make("city", "vs_still", std::slice::from_ref(&corner));
        Self {
            land: still.clone(),
            still,
            placed: make("placed", "vs_placed", &[corner.clone(), placed.clone()]),
            tree: make("tree", "vs_placed", &[corners::<TreeVertex>(&BARK), placed.clone()]),
            leaf: make("leaf", "vs_leaf", &[corners::<LeafVertex>(&LEAF), placed]),
            thing: make("thing", "vs_thing", &[corner.clone(), copies::<Thing>(&THING)]),
            figure: make("figure", "vs_figure", &[corner, copies::<Figure>(&FIGURE)]),
            rest: None,
        }
    }
}

/// What to leave out of a pass.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// only what lies within these sides
    pub seen: Sides,
    pub eye: P3,
    /// sheets of card belong to the paper look, soft ground to the realistic one
    pub paper: bool,
    pub real: bool,
    /// cars, people and all else that moves about in the streets
    pub movers: bool,
}

pub struct Stage {
    corners: Buffer,
    bark: Buffer,
    leaves: Buffer,
    indices: Buffer,
    blocks: Vec<Block>,
    soft: Option<Block>,
    cards: Vec<Block>,
    water: Option<Block>,
    horizon: Option<Block>,
    groves: Vec<Grove>,
    trees: Buffer,
    /// this frame's lists of all that moves, one buffer for each layout
    placed: Moving<Placed>,
    things: Moving<Thing>,
    figures: Moving<Figure>,
    /// the first belong to `placed`: actors, then leaves
    actors: Vec<Crew>,
    foliage: Vec<Crew>,
    cars: Vec<Crew>,
    furniture: Vec<Crew>,
    people: Vec<Crew>,
}

/// A buffer that is filled anew whenever something has moved.
struct Moving<T> {
    buffer: Buffer,
    list: Vec<T>,
}
impl<T: Zeroable + bytemuck::NoUninit> Moving<T> {
    fn new(gpu: &Gpu, label: &str, most: usize) -> Self {
        let size = (most.max(1) * size_of::<T>()) as u64;
        Self { buffer: gpu.buffer(label, BufferUsages::VERTEX, size), list: Vec::with_capacity(most) }
    }
    fn put(&mut self, crew: &mut Crew, list: &[T]) {
        let start = self.list.len();
        let room = self.buffer.size() as usize / size_of::<T>() - start;
        self.list.extend_from_slice(&list[..list.len().min(room)]);
        crew.list = start as u32..self.list.len() as u32;
    }
}

impl Stage {
    pub fn new(gpu: &Gpu, world: &World) -> Self {
        let mut shapes = Shapes::default();
        let city = world.city.b.chunks.iter().chain(&world.city.g.chunks);
        let blocks = city.filter_map(|(_, b)| shapes.block(b)).collect();
        let water = shapes.block(&world.water);
        let horizon = world.horizon.as_ref().and_then(|b| shapes.block(b));
        let soft = world.land.as_ref().and_then(|l| shapes.block(&l.soft));
        let cards = world.land.iter().flat_map(|l| &l.cards.chunks).filter_map(|(_, b)| shapes.block(b)).collect();

        let mut crew = |b: &Buf| Crew { shape: shapes.solid(b), list: 0..0 };
        let actors: Vec<_> = world.actors.sets.iter().map(|s| crew(&s.mesh)).collect();
        let cars = world.cars.sets.iter().map(|s| s.as_ref().map_or_else(Crew::default, |s| crew(&s.mesh))).collect();
        let furniture = world.furniture.sets.iter().flat_map(|s| [Some(&s.near), s.far.as_ref()]);
        let furniture = furniture.map(|s| s.map_or_else(Crew::default, |s| crew(&s.mesh))).collect();
        let folk = &world.people.sets;
        let people = [&folk.fine, &folk.plain, &folk.dog].map(|s| crew(&s.mesh)).to_vec();

        // trees: two shapes for each kind
        let meshes: [[_; 2]; 3] =
            std::array::from_fn(|kind| [2, 1].map(|detail| tree(detail, kind as u8, 5.0 + kind as f64)));
        let kinds = meshes.each_ref().map(|pair| {
            pair.each_ref().map(|m| Shapes::put(&mut shapes.bark, &mut shapes.indices, &m.v, &m.idx))
        });
        let balls = meshes.each_ref().map(|pair| Ball::round(pair[0].v.iter().map(|v| v.pos)));
        let mut trees: Vec<Placed> = Vec::new();
        let mut groves = Vec::new();
        for g in &world.groves {
            let kind = usize::from(g.kind).min(2);
            let mut around = g.list.iter().map(|t| balls[kind].placed(t));
            let Some(mut ball) = around.next() else { continue };
            around.for_each(|b| ball.hold(b));
            let start = trees.len() as u32;
            trees.extend_from_slice(&g.list);
            groves.push(Grove { shapes: kinds[kind].clone(), ball, places: start..trees.len() as u32 });
        }
        let foliage = world.leaves.sets.iter().map(|s| match s {
            Some(s) => {
                let shape = Shapes::put(&mut shapes.leaves, &mut shapes.indices, &s.mesh.v, &s.mesh.idx);
                Crew { shape, list: 0..0 }
            }
            None => Crew::default(),
        });
        let foliage = foliage.collect();

        let most = |n: usize| n.max(1);
        let placed = world.actors.sets.iter().map(|s| s.max).sum::<usize>()
            + world.leaves.sets.iter().flatten().map(|s| s.max).sum::<usize>();
        let things = world.cars.sets.iter().flatten().map(|s| s.max).sum::<usize>()
            + world.furniture.sets.iter().map(|s| s.near.max + s.far.as_ref().map_or(0, |f| f.max)).sum::<usize>();
        let figures = folk.fine.max + folk.plain.max + folk.dog.max;
        Self {
            corners: gpu.filled("corners", BufferUsages::VERTEX, &shapes.corners),
            bark: gpu.filled("bark", BufferUsages::VERTEX, &shapes.bark),
            leaves: gpu.filled("leaves", BufferUsages::VERTEX, &shapes.leaves),
            indices: gpu.filled("indices", BufferUsages::INDEX, &shapes.indices),
            blocks,
            soft,
            cards,
            water,
            horizon,
            groves,
            trees: gpu.filled("trees", BufferUsages::VERTEX, &trees),
            placed: Moving::new(gpu, "placed", most(placed)),
            things: Moving::new(gpu, "things", most(things)),
            figures: Moving::new(gpu, "figures", most(figures)),
            actors,
            foliage,
            cars,
            furniture,
            people,
        }
    }

    /// Takes over where everything is at the moment.
    pub fn update(&mut self, gpu: &Gpu, world: &World) {
        self.placed.list.clear();
        for (crew, set) in self.actors.iter_mut().zip(&world.actors.sets) {
            self.placed.put(crew, &set.list);
        }
        for (crew, set) in self.foliage.iter_mut().zip(&world.leaves.sets) {
            self.placed.put(crew, set.as_ref().map_or(&[], |s| &s.list));
        }
        self.things.list.clear();
        for (crew, set) in self.cars.iter_mut().zip(&world.cars.sets) {
            self.things.put(crew, set.as_ref().map_or(&[], |s| &s.list));
        }
        let furniture = world.furniture.sets.iter().flat_map(|s| [Some(&s.near), s.far.as_ref()]);
        for (crew, set) in self.furniture.iter_mut().zip(furniture) {
            self.things.put(crew, set.map_or(&[], |s| &s.list));
        }
        self.figures.list.clear();
        let folk = &world.people.sets;
        for (crew, set) in self.people.iter_mut().zip([&folk.fine, &folk.plain, &folk.dog]) {
            self.figures.put(crew, &set.list);
        }
        gpu.write(&self.placed.buffer, &self.placed.list);
        gpu.write(&self.things.buffer, &self.things.list);
        gpu.write(&self.figures.buffer, &self.figures.list);
    }

    pub fn draw(&self, pass: &mut RenderPass, looks: &Looks, view: &View) {
        let one = |pass: &mut RenderPass, b: &Block| {
            if view.seen.meets(b.ball.p, b.ball.r) {
                pass.draw_indexed(b.shape.indices.clone(), b.shape.base, 0..1);
            }
        };
        // near ones first: they hide much of the others, which then need no painting
        let sorted = |pass: &mut RenderPass, blocks: &mut dyn Iterator<Item = &Block>| {
            let mut seen: Vec<_> = blocks
                .filter(|b| view.seen.meets(b.ball.p, b.ball.r))
                .map(|b| (length(sub(b.ball.p, view.eye)), &b.shape))
                .collect();
            seen.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, shape) in seen {
                pass.draw_indexed(shape.indices.clone(), shape.base, 0..1);
            }
        };
        let crews = |pass: &mut RenderPass, look: &RenderPipeline, places: &Buffer, crews: &mut dyn Iterator<Item = &Crew>| {
            pass.set_pipeline(look);
            pass.set_vertex_buffer(1, places.slice(..));
            for c in crews.filter(|c| !c.list.is_empty()) {
                pass.draw_indexed(c.shape.indices.clone(), c.shape.base, c.list.clone());
            }
        };
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.set_vertex_buffer(0, self.corners.slice(..));
        pass.set_pipeline(&looks.still);
        sorted(pass, &mut self.blocks.iter());
        crews(pass, &looks.placed, &self.placed.buffer, &mut self.actors.iter());
        if let (Some((_, look)), Some(b)) = (&looks.rest, &self.horizon) {
            pass.set_pipeline(look);
            one(pass, b);
        }
        if self.soft.is_some() {
            pass.set_pipeline(&looks.land);
            let cards = self.cards.iter().filter(|_| view.paper);
            sorted(pass, &mut self.soft.iter().filter(|_| view.real).chain(cards));
        }

        pass.set_pipeline(&looks.tree);
        pass.set_vertex_buffer(0, self.bark.slice(..));
        pass.set_vertex_buffer(1, self.trees.slice(..));
        let mut seen: Vec<_> = self.groves.iter().filter(|g| view.seen.meets(g.ball.p, g.ball.r)).collect();
        let away = |g: &Grove| length(sub(g.ball.p, view.eye));
        seen.sort_by(|a, b| away(a).total_cmp(&away(b)));
        for g in seen {
            let shape = &g.shapes[usize::from(away(g) >= FINE)];
            pass.draw_indexed(shape.indices.clone(), shape.base, g.places.clone());
        }
        if view.movers {
            pass.set_vertex_buffer(0, self.leaves.slice(..));
            crews(pass, &looks.leaf, &self.placed.buffer, &mut self.foliage.iter());
        }
        pass.set_vertex_buffer(0, self.corners.slice(..));
        if view.movers {
            crews(pass, &looks.thing, &self.things.buffer, &mut self.cars.iter().chain(&self.furniture));
            crews(pass, &looks.figure, &self.figures.buffer, &mut self.people.iter());
        }
        if let (Some((look, _)), Some(b)) = (&looks.rest, &self.water) {
            pass.set_pipeline(look);
            one(pass, b);
        }
    }
}
