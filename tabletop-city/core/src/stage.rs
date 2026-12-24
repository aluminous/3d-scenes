//! Everything that stands or moves in the city, as the graphics card holds it, and how it is drawn.

use std::ops::Range;

use tabletop_gen::actors::{warning_lamp, warning_lights};
use tabletop_gen::builder::Buf;
use tabletop_gen::draw::*;
use tabletop_gen::world::World;
use wgpu::*;

use crate::code::FRAME;
use crate::forest::Forest;
use crate::gpu::*;
use crate::math::*;
use crate::shapes::*;

/// Things of one kind that move or come and go: their shape, and where in the list of this frame they are.
#[derive(Clone, Default)]
struct Crew {
    shape: Shape,
    list: Range<u32>,
    /// they do stay where they are
    stay: bool,
}

/// One set of pipelines: for the picture, or for shadows.
pub struct Looks {
    still: RenderPipeline,
    land: RenderPipeline,
    /// the ground of both looks at once, while one spreads
    split: RenderPipeline,
    placed: RenderPipeline,
    tree: RenderPipeline,
    leaf: RenderPipeline,
    thing: RenderPipeline,
    figure: RenderPipeline,
    rest: Option<Rest>,
}
/// What throws no shadows.
struct Rest {
    water: RenderPipeline,
    /// hills in the haze
    horizon: RenderPipeline,
    /// light of vehicles on the road
    beam: RenderPipeline,
}

const PLACE: [VertexAttribute; 1] = vertex_attr_array![0 => Float32x3];
const FINISH: [VertexAttribute; 4] = vertex_attr_array![1 => Snorm8x4, 2 => Float32x2, 3 => Uint8x4, 4 => Unorm8x4];
const BARK: [VertexAttribute; 2] = vertex_attr_array![1 => Float32x3, 2 => Float32x2];
const LEAF: [VertexAttribute; 4] = vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x2];
const PLACED: [VertexAttribute; 4] = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x2];
const TREE: [VertexAttribute; 1] = vertex_attr_array![5 => Uint32];
const THING: [VertexAttribute; 3] = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Unorm8x4];
const FIGURE: [VertexAttribute; 4] = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Unorm8x4, 8 => Unorm8x4];

type Slot = Option<VertexBufferLayout<'static>>;
fn corners<V>(attributes: &'static [VertexAttribute]) -> Slot {
    Some(VertexBufferLayout { array_stride: size_of::<V>() as u64, step_mode: VertexStepMode::Vertex, attributes })
}
fn copies<V>(attributes: &'static [VertexAttribute]) -> Slot {
    Some(VertexBufferLayout { array_stride: size_of::<V>() as u64, step_mode: VertexStepMode::Instance, attributes })
}

impl Looks {
    /// For the picture itself. `frame` and `around` are the layouts of the two groups of bindings.
    pub fn picture(gpu: &Gpu, frame: &BindGroupLayout, around: &BindGroupLayout, samples: u32) -> Self {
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
        let beams = gpu.module("beams", &[FRAME, SKY, AROUND, SHAPES, include_str!("shaders/beams.wgsl")]);
        let make = |label, module, vertex, fragment, buffers: &[Slot], hides, closed| {
            gpu.pipeline(&Look {
                label,
                module,
                vertex,
                fragment: Some(fragment),
                layouts: &[frame, around],
                buffers,
                targets: &[COLOUR],
                depth: Some(hides),
                closed,
                samples,
            })
        };
        // places, all the rest, and where each copy is
        let (place, finish) = (corners::<[f32; 3]>(&PLACE), corners::<Finish>(&FINISH));
        let solid = |copies| [place.clone(), finish.clone(), copies];
        let still = &solid(None)[..2];
        let bark = [place.clone(), corners::<Bark>(&BARK), copies::<u32>(&TREE)];
        let leaf = [corners::<LeafVertex>(&LEAF), None, copies::<Placed>(&PLACED)];
        let placed = solid(copies::<Placed>(&PLACED));
        let (thing, figure) = (solid(copies::<Thing>(&THING)), solid(copies::<Figure>(&FIGURE)));
        Self {
            still: make("city", &city, "vs_still", "fs", still, Hides::First, true),
            land: make("land", &land, "vs_still", "fs", still, Hides::First, true),
            split: make("land", &land, "vs_still", "fs_split", still, Hides::First, true),
            placed: make("placed", &city, "vs_placed", "fs", &placed, Hides::Yes, true),
            tree: make("tree", &tree, "vs_tree", "fs", &bark, Hides::Yes, true),
            leaf: make("leaf", &tree, "vs_leaf", "fs_leaf", &leaf, Hides::Yes, false),
            thing: make("thing", &city, "vs_thing", "fs", &thing, Hides::Yes, true),
            figure: make("figure", &city, "vs_figure", "fs", &figure, Hides::Yes, true),
            rest: Some(Rest {
                water: make("water", &water, "vs_still", "fs", still, Hides::Yes, true),
                horizon: make("horizon", &city, "vs_still", "fs", still, Hides::Yes, false),
                beam: make(
                    "beam",
                    &beams,
                    "vs_beam",
                    "fs",
                    &[None, None, copies::<Thing>(&THING)],
                    Hides::Light,
                    false,
                ),
            }),
        }
    }
    /// For the maps of shadows: depth only.
    pub fn shadows(gpu: &Gpu, frame: &BindGroupLayout) -> Self {
        let parts = [FRAME, include_str!("shaders/shapes.wgsl"), include_str!("shaders/shadows.wgsl")];
        let module = gpu.module("shadows", &parts);
        let make = |label, vertex, buffers: &[Slot]| {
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
        let (place, finish) = (corners::<[f32; 3]>(&PLACE), corners::<Finish>(&FINISH));
        let still = make("city", "vs_still", std::slice::from_ref(&place));
        let placed = copies::<Placed>(&PLACED);
        Self {
            land: still.clone(),
            split: still.clone(),
            still,
            placed: make("placed", "vs_placed", &[place.clone(), None, placed.clone()]),
            tree: make("tree", "vs_tree", &[place.clone(), None, copies::<u32>(&TREE)]),
            leaf: make("leaf", "vs_leaf", &[corners::<LeafVertex>(&LEAF), None, placed]),
            thing: make("thing", "vs_thing", &[place.clone(), finish.clone(), copies::<Thing>(&THING)]),
            figure: make("figure", "vs_figure", &[place, finish, copies::<Figure>(&FIGURE)]),
            rest: None,
        }
    }
}

/// Which things a pass draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// all that the eye can see
    Picture,
    /// what stands still, for the shadows close by
    Still,
    /// and all that moves
    Movers,
    /// what never leaves its place, for the shadows of the whole city
    Lasting,
}

/// How a pass sees the city.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub part: Part,
    /// only what lies within these sides
    pub seen: Sides,
    pub eye: P3,
    /// sheets of card belong to the paper look, soft ground to the realistic one
    pub paper: bool,
    pub real: bool,
    /// it is dark enough for warning lights and for the light that vehicles throw on the road
    pub lights: bool,
}

pub struct Stage {
    corners: Buffers,
    houses: Vec<Block>,
    ground: Vec<Block>,
    soft: Option<Block>,
    cards: Vec<Block>,
    water: Option<Block>,
    horizon: Option<Block>,
    pub forest: Forest,
    /// this frame's lists of all that moves, one buffer for each layout
    placed: Moving<Placed>,
    things: Moving<Thing>,
    figures: Moving<Figure>,
    /// the first belong to `placed`: actors, leaves, red lights on masts and high roofs
    actors: Vec<Crew>,
    foliage: Vec<Crew>,
    lamps: Crew,
    lights: Vec<Placed>,
    cars: Vec<Crew>,
    furniture: Vec<Crew>,
    people: Vec<Crew>,
}

/// A buffer that is filled anew whenever something has moved.
struct Moving<T> {
    buffer: Buffer,
    list: Vec<T>,
}
impl<T: bytemuck::NoUninit> Moving<T> {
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

impl<T> Drop for Moving<T> {
    fn drop(&mut self) {
        self.buffer.destroy();
    }
}

impl Stage {
    /// Takes the large shapes out of the world: from here on only the graphics card needs them.
    pub fn new(gpu: &Gpu, world: &mut World) -> Self {
        let [houses, ground] = [&mut world.city.b, &mut world.city.g].map(|b| std::mem::take(&mut b.chunks));
        let (soft, cards) = world.land.take().map(|l| (l.soft, l.cards.chunks)).unwrap_or_default();
        let squares = [&houses, &ground, &cards].into_iter().flatten().map(|(_, b)| b);
        let mut shapes = Shapes::with_room(squares.chain([&soft]));
        let houses = houses.into_iter().filter_map(|(_, b)| shapes.block(&b, Order::OutsideIn)).collect();
        // what lies further up in the pile comes later in the list, also from square to square
        let ground = ground.into_iter().rev().filter_map(|(_, b)| shapes.block(&b, Order::TopDown)).collect();
        let water = shapes.block(&std::mem::take(&mut world.water), Order::Given);
        let horizon = world.horizon.take().and_then(|b| shapes.block(&b, Order::Given));
        let soft = shapes.block(&soft, Order::TopDown);
        let cards = cards.into_iter().filter_map(|(_, b)| shapes.block(&b, Order::OutsideIn)).collect();

        let mut crew = |b: &Buf| Crew { shape: shapes.solid(b), ..Crew::default() };
        let actors = world.actors.sets.iter().enumerate();
        let actors = actors.map(|(i, s)| Crew { stay: world.actors.stay(i), ..crew(&s.mesh) }).collect();
        let cars = world.cars.sets.iter().map(|s| s.as_ref().map_or_else(Crew::default, |s| crew(&s.mesh))).collect();
        let furniture = world.furniture.sets.iter().flat_map(|s| [Some(&s.near), s.far.as_ref()]);
        let furniture = furniture.map(|s| s.map_or_else(Crew::default, |s| crew(&s.mesh))).collect();
        let folk = &world.people.sets;
        let people = [&folk.fine, &folk.plain, &folk.dog].map(|s| crew(&s.mesh)).to_vec();
        let lamps = crew(&warning_lamp());
        let lights = warning_lights(&world.city);

        let forest = Forest::new(gpu, &world.groves, &mut shapes);
        let foliage = world.leaves.sets.iter().map(|s| Crew {
            shape: s.as_ref().map_or_else(Shape::default, |s| shapes.leaves(&s.mesh)),
            ..Crew::default()
        });
        let foliage = foliage.collect();

        let most = |n: usize| n.max(1);
        let placed = world.actors.sets.iter().map(|s| s.max).sum::<usize>()
            + world.leaves.sets.iter().flatten().map(|s| s.max).sum::<usize>()
            + lights.len();
        let things = world.cars.sets.iter().flatten().map(|s| s.max).sum::<usize>()
            + world.furniture.sets.iter().map(|s| s.near.max + s.far.as_ref().map_or(0, |f| f.max)).sum::<usize>();
        let figures = folk.fine.max + folk.plain.max + folk.dog.max;
        Self {
            corners: shapes.filled(gpu),
            houses,
            ground,
            soft,
            cards,
            water,
            horizon,
            forest,
            placed: Moving::new(gpu, "placed", most(placed)),
            things: Moving::new(gpu, "things", most(things)),
            figures: Moving::new(gpu, "figures", most(figures)),
            actors,
            foliage,
            cars,
            furniture,
            people,
            lamps,
            lights,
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
        self.placed.put(&mut self.lamps, &self.lights);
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
        pass.set_index_buffer(self.corners.indices.slice(..), IndexFormat::Uint32);
        self.corners(pass, &self.corners.solid);
        if view.part != Part::Movers {
            self.blocks(pass, &looks.still, view, &mut self.houses.iter());
            pass.set_pipeline(&looks.tree);
            self.corners(pass, &self.corners.trees);
            self.forest.draw(pass, view.part);
            // the ground after what stands on it
            self.corners(pass, &self.corners.solid);
            pass.set_pipeline(&looks.still);
            self.ground.iter().filter(|b| view.seen.meets(b.ball.p, b.ball.r)).for_each(|b| b.draw(pass, None));
            if let Some(rest) = &looks.rest {
                self.blocks(pass, &rest.horizon, view, &mut self.horizon.iter());
            }
            let look = if view.real && view.paper { &looks.split } else { &looks.land };
            let cards = self.cards.iter().filter(|_| view.paper);
            self.blocks(pass, look, view, &mut self.soft.iter().filter(|_| view.real).chain(cards));
        }
        let actors = self.actors.iter().filter(|c| match view.part {
            Part::Picture | Part::Movers => true,
            Part::Still => false,
            Part::Lasting => c.stay,
        });
        self.crews(pass, &looks.placed, &self.placed.buffer, &mut { actors });
        if matches!(view.part, Part::Picture | Part::Movers) {
            self.crews(pass, &looks.thing, &self.things.buffer, &mut self.cars.iter().chain(&self.furniture));
            self.crews(pass, &looks.figure, &self.figures.buffer, &mut self.people.iter());
            pass.set_vertex_buffer(0, self.corners.leaves.slice(..));
            self.crews(pass, &looks.leaf, &self.placed.buffer, &mut self.foliage.iter());
        }
        if let (Part::Picture, Some(rest)) = (view.part, &looks.rest) {
            self.corners(pass, &self.corners.solid);
            if view.lights {
                self.crews(pass, &looks.placed, &self.placed.buffer, &mut std::iter::once(&self.lamps));
            }
            self.blocks(pass, &rest.water, view, &mut self.water.iter());
            if view.lights {
                self.beams(pass, &rest.beam);
            }
        }
    }
    /// The light that moving vehicles throw on the road.
    fn beams(&self, pass: &mut RenderPass, look: &RenderPipeline) {
        pass.set_pipeline(look);
        pass.set_vertex_buffer(2, self.things.buffer.slice(..));
        for (i, c) in self.cars.iter().enumerate().filter(|(_, c)| !c.list.is_empty()) {
            // each kind has two lists, near and far; the shader makes twelve corners for each kind
            let first = i as u32 / 2 * 12;
            pass.draw(first..first + 12, c.list.clone());
        }
    }
    fn corners(&self, pass: &mut RenderPass, [places, rest]: &[Buffer; 2]) {
        pass.set_vertex_buffer(0, places.slice(..));
        pass.set_vertex_buffer(1, rest.slice(..));
    }
    /// Near ones first: they hide much of the others, which then need no painting.
    fn blocks(
        &self,
        pass: &mut RenderPass,
        look: &RenderPipeline,
        view: &View,
        blocks: &mut dyn Iterator<Item = &Block>,
    ) {
        let blocks = blocks.filter(|b| view.seen.meets(b.ball.p, b.ball.r));
        let mut blocks: Vec<_> = blocks.map(|b| (length(sub(b.ball.p, view.eye)), b)).collect();
        blocks.sort_by(|a, b| a.0.total_cmp(&b.0));
        // what turns its back on the eye may still throw a shadow
        let eye = (view.part == Part::Picture).then_some(view.eye);
        pass.set_pipeline(look);
        blocks.iter().for_each(|(_, b)| b.draw(pass, eye));
    }
    fn crews(
        &self,
        pass: &mut RenderPass,
        look: &RenderPipeline,
        places: &Buffer,
        crews: &mut dyn Iterator<Item = &Crew>,
    ) {
        pass.set_pipeline(look);
        pass.set_vertex_buffer(2, places.slice(..));
        for c in crews.filter(|c| !c.list.is_empty()) {
            pass.draw_indexed(c.shape.indices.clone(), c.shape.base, c.list.clone());
        }
    }
}
