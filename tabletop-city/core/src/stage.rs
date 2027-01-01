//! Everything that stands or moves in the city, as the graphics card holds it, and how it is drawn.

use std::ops::Range;

use tabletop_gen::actors::{warning_lamp, warning_lights};
use tabletop_gen::builder::Buf;
use tabletop_gen::draw::*;
use tabletop_gen::world::World;
use wgpu::*;

use crate::baked::{self, Tiles};
use crate::code::*;
use crate::forest::Forest;
use crate::gpu::*;
use crate::math::*;
use crate::moves::{Listed, Steps};
use crate::rays::{self, moves, sort, stands, Net, Rays, Traced};
use crate::shapes::*;
use crate::views::views;

/// Things of one kind that move or come and go: their shape, and where in the list of this frame they are.
#[derive(Clone, Default)]
struct Crew {
    shape: Shape,
    list: Range<u32>,
    /// and in that of the frame before
    was: Range<u32>,
    /// they do stay where they are
    stay: bool,
    /// How rays meet them. People have several, see `rays::POSES`.
    nets: Vec<Net>,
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
    /// throws no shadows
    water: Option<RenderPipeline>,
    rest: Option<Rest>,
}
/// What is only in the picture.
struct Rest {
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
const THING: [VertexAttribute; 3] = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Unorm8x4];
const STEP: [VertexAttribute; 1] = vertex_attr_array![9 => Float32x3];
/// Where the light of a corner lies.
const TILE: [VertexAttribute; 1] = vertex_attr_array![10 => Unorm16x2];
const FIGURE: [VertexAttribute; 4] = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Unorm8x4, 8 => Unorm8x4];

/// The corners of everything, and what surfaces need to know of them.
const POINTS: &str = concat!(
    include_str!("shaders/shapes.wgsl"),
    include_str!("shaders/point_plain.wgsl"),
    include_str!("shaders/points.wgsl")
);
/// The same where light has been baked.
const BAKED_POINTS: &str = concat!(
    include_str!("shaders/shapes.wgsl"),
    include_str!("shaders/point_baked.wgsl"),
    include_str!("shaders/points.wgsl")
);

type Slot = Option<VertexBufferLayout<'static>>;
fn corners<V>(attributes: &'static [VertexAttribute]) -> Slot {
    Some(VertexBufferLayout { array_stride: size_of::<V>() as u64, step_mode: VertexStepMode::Vertex, attributes })
}
fn copies<V>(attributes: &'static [VertexAttribute]) -> Slot {
    Some(VertexBufferLayout { array_stride: size_of::<V>() as u64, step_mode: VertexStepMode::Instance, attributes })
}

impl Looks {
    /// For the picture itself. `layouts` are those of the groups of bindings: of the frame, of the pictures around, and of what
    /// rays have found if there are any: for every pixel, or once and for all.
    pub fn picture(gpu: &Gpu, layouts: &[&BindGroupLayout], samples: u32, traced: Traced) -> Self {
        const SURFACE: &str = include_str!("shaders/surface.wgsl");
        const WAVES: &str = include_str!("shaders/waves.wgsl");
        let found = if traced.seeks() { FOUND } else { "" };
        let pick = |traced: bool, found: &'static str, guessed: &'static str| if traced { found } else { guessed };
        const SKY_GUESS: &str = concat!(include_str!("shaders/sky_open.wgsl"), include_str!("shaders/sky_guess.wgsl"));
        const SKY_TRACED: &str =
            concat!(include_str!("shaders/sky_relief.wgsl"), include_str!("shaders/sky_traced.wgsl"));
        const SKY_BAKED: &str = concat!(
            include_str!("shaders/sky_open.wgsl"),
            include_str!("shaders/sky_relief.wgsl"),
            include_str!("shaders/sky_baked.wgsl")
        );
        let bakes = traced.bakes();
        let sky = pick(traced.sky, SKY_TRACED, if bakes { SKY_BAKED } else { SKY_GUESS });
        let points = if bakes { BAKED_POINTS } else { POINTS };
        let sun = pick(traced.sun, include_str!("shaders/sun_traced.wgsl"), include_str!("shaders/sun_guess.wgsl"));
        let glass =
            pick(traced.mirrors, include_str!("shaders/glass_traced.wgsl"), include_str!("shaders/glass_guess.wgsl"));
        let pond =
            pick(traced.mirrors, include_str!("shaders/water_traced.wgsl"), include_str!("shaders/water_guess.wgsl"));
        let surface =
            |name, own| gpu.module(name, &[FRAME, AROUND, COATS, points, SURFACE, found, sky, sun, glass, own]);
        let city = surface("city", include_str!("shaders/city.wgsl"));
        let land = surface("land", include_str!("shaders/land.wgsl"));
        let tree = surface("tree", include_str!("shaders/tree.wgsl"));
        let own = include_str!("shaders/water.wgsl");
        let water = gpu.module("water", &[FRAME, AROUND, POINTS, WAVES, found, sun, pond, own]);
        let beams = gpu.module("beams", &[FRAME, AROUND, POINTS, include_str!("shaders/beams.wgsl")]);
        let make = |label, module, vertex, fragment, buffers: &[Slot], hides, closed| {
            gpu.pipeline(&Look {
                label,
                module,
                vertex,
                fragment: Some(fragment),
                layouts,
                buffers,
                targets: &[COLOUR],
                depth: Some(hides),
                closed,
                mixes: false,
                samples,
            })
        };
        let solid = |copies| [corners::<[f32; 3]>(&PLACE), corners::<Finish>(&FINISH), copies];
        let still = &solid(None)[..2];
        let tiled =
            solid(Some(VertexBufferLayout { array_stride: 4, step_mode: VertexStepMode::Vertex, attributes: &TILE }));
        let (streets, tiled): (_, &[Slot]) = if bakes { ("vs_tiled", &tiled) } else { ("vs_still", still) };
        let country = if bakes { "vs_country" } else { "vs_still" };
        let bark = [corners::<[f32; 3]>(&PLACE), corners::<Bark>(&BARK), copies::<Placed>(&PLACED)];
        let leaf = [corners::<LeafVertex>(&LEAF), None, copies::<Placed>(&PLACED)];
        let placed = solid(copies::<Placed>(&PLACED));
        let (thing, figure) = (solid(copies::<Thing>(&THING)), solid(copies::<Figure>(&FIGURE)));
        Self {
            still: make("city", &city, streets, "fs", tiled, Hides::First, true),
            land: make("land", &land, country, "fs", still, Hides::First, true),
            split: make("land", &land, country, "fs_split", still, Hides::First, true),
            placed: make("placed", &city, "vs_placed", "fs", &placed, Hides::Yes, true),
            tree: make("tree", &tree, "vs_tree", "fs", &bark, Hides::Yes, true),
            leaf: make("leaf", &tree, "vs_leaf", "fs_leaf", &leaf, Hides::Yes, false),
            thing: make("thing", &city, "vs_thing", "fs", &thing, Hides::Yes, true),
            figure: make("figure", &city, "vs_figure", "fs", &figure, Hides::Yes, true),
            water: Some(make("water", &water, "vs_still", "fs", still, Hides::Yes, true)),
            rest: Some(Rest {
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
    /// For `Finder`: how far away everything is, which way it faces and what it is.
    pub fn shapes(gpu: &Gpu, frame: &BindGroupLayout, around: &BindGroupLayout) -> Self {
        let own = include_str!("shaders/rays/shape.wgsl");
        let module = gpu.module("shapes", &[FRAME, AROUND, COATS, POINTS, PIXEL, own]);
        let make = |vertex, fragment, copies, hides| {
            let rest = if fragment == "fs_tree" { corners::<Bark>(&BARK) } else { corners::<Finish>(&FINISH) };
            gpu.pipeline(&Look {
                label: "shapes",
                module: &module,
                vertex,
                fragment: Some(fragment),
                layouts: &[frame, around],
                buffers: &[corners::<[f32; 3]>(&PLACE), rest, copies],
                targets: &[COLOUR],
                depth: Some(hides),
                closed: true,
                mixes: false,
                samples: 1,
            })
        };
        let still = make("vs_still", "fs", None, Hides::First);
        let placed = make("vs_placed", "fs", copies::<Placed>(&PLACED), Hides::Yes);
        Self {
            land: still.clone(),
            split: make("vs_still", "fs_split", None, Hides::First),
            still,
            // leaves are left out
            leaf: placed.clone(),
            placed,
            tree: make("vs_tree", "fs_tree", copies::<Placed>(&PLACED), Hides::Yes),
            thing: make("vs_thing", "fs", copies::<Thing>(&THING), Hides::Yes),
            figure: make("vs_figure", "fs", copies::<Figure>(&FIGURE), Hides::Yes),
            water: Some(make("vs_still", "fs_water", None, Hides::Yes)),
            rest: None,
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
                mixes: false,
                samples: 1,
            })
        };
        let (place, finish) = (corners::<[f32; 3]>(&PLACE), corners::<Finish>(&FINISH));
        let still = make("city", "vs_still", std::slice::from_ref(&place));
        let placed = copies::<Placed>(&PLACED);
        let trees = make("placed", "vs_placed", &[place.clone(), None, placed.clone()]);
        Self {
            land: still.clone(),
            split: still.clone(),
            still,
            tree: trees.clone(),
            placed: trees,
            leaf: make("leaf", "vs_leaf", &[corners::<LeafVertex>(&LEAF), None, placed]),
            thing: make("thing", "vs_thing", &[place.clone(), finish.clone(), copies::<Thing>(&THING)]),
            figure: make("figure", "vs_figure", &[place, finish, copies::<Figure>(&FIGURE)]),
            water: None,
            rest: None,
        }
    }
}

/// The pipelines for `Stage::draw_steps`: for where things and actors were, and for where all are.
pub struct Paces {
    placed_before: RenderPipeline,
    thing_before: RenderPipeline,
    placed: RenderPipeline,
    thing: RenderPipeline,
    figure: RenderPipeline,
}
impl Paces {
    pub fn new(gpu: &Gpu, frame: &BindGroupLayout) -> Self {
        let module = |gone| {
            const SHAPES: &str = include_str!("shaders/shapes.wgsl");
            gpu.module("moves", &[FRAME, SHAPES, gone, include_str!("shaders/moves.wgsl")])
        };
        let (gone, here) = (module("const GONE = true;\n"), module("const GONE = false;\n"));
        let make = |module, vertex, all| {
            gpu.pipeline(&Look {
                label: "moves",
                module,
                vertex,
                fragment: Some("fs"),
                layouts: &[frame],
                buffers: &[corners::<[f32; 3]>(&PLACE), corners::<Finish>(&FINISH), all, copies::<[f32; 3]>(&STEP)],
                targets: &[COLOUR],
                depth: Some(Hides::Again),
                closed: true,
                mixes: false,
                samples: 1,
            })
        };
        Self {
            placed_before: make(&gone, "vs_placed", copies::<Placed>(&PLACED)),
            thing_before: make(&gone, "vs_thing", copies::<Thing>(&THING)),
            placed: make(&here, "vs_placed", copies::<Placed>(&PLACED)),
            thing: make(&here, "vs_thing", copies::<Thing>(&THING)),
            figure: make(&here, "vs_figure", copies::<Figure>(&FIGURE)),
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
    /// all that is in the picture but lights, leaves and the horizon
    Shapes,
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
    /// the same city for rays
    pub rays: Option<Rays>,
    /// where it has its light, if that is baked
    pub tiles: Option<Tiles>,
    /// how far all that moves has come, for GSR 2
    steps: Option<[Steps; 3]>,
}

/// A buffer that is filled anew whenever something has moved.
struct Moving<T> {
    buffer: Buffer,
    list: Vec<T>,
    /// that of the frame before
    was: Vec<T>,
}
impl<T: Listed> Moving<T> {
    fn new(gpu: &Gpu, label: &str, most: usize) -> Self {
        let size = (most.max(1) * size_of::<T>()) as u64;
        Self { buffer: gpu.buffer(label, BufferUsages::VERTEX, size), list: Vec::with_capacity(most), was: Vec::new() }
    }
    fn restart(&mut self) {
        std::mem::swap(&mut self.list, &mut self.was);
        self.list.clear();
    }
    fn put(&mut self, crew: &mut Crew, list: &[T]) {
        let start = self.list.len();
        let room = self.buffer.size() as usize / size_of::<T>() - start;
        self.list.extend_from_slice(&list[..list.len().min(room)]);
        crew.was = std::mem::replace(&mut crew.list, start as u32..self.list.len() as u32);
    }
    /// What it holds of a crew, now and in the frame before.
    fn pair(&self, crew: &Crew) -> [&[T]; 2] {
        let all = |list: &Range<u32>| list.start as usize..list.end as usize;
        [&self.list[all(&crew.list)], &self.was[all(&crew.was)]]
    }
}

impl<T> Drop for Moving<T> {
    fn drop(&mut self) {
        self.buffer.destroy();
    }
}

impl Stage {
    /// Takes the large shapes out of the world: from here on only the graphics card needs them. `traced`: what
    /// rays are to find out about them; `baked`: how much goes into that if it is done once and for all. `steps`: whether it
    /// matters how far things move.
    pub fn new(gpu: &Gpu, world: &mut World, traced: Traced, baked: baked::Effort, steps: bool) -> Self {
        let middle = views(world)["overview"].target;
        let [houses, ground] = [&mut world.city.b, &mut world.city.g].map(|b| std::mem::take(&mut b.chunks));
        let (soft, cards) = world.land.take().map(|l| (l.soft, l.cards.chunks)).unwrap_or_default();
        let squares = [&houses, &ground, &cards].into_iter().flatten().map(|(_, b)| b);
        let mut shapes = Shapes::with_room(squares.chain([&soft]));
        let houses: Vec<_> = houses.into_iter().filter_map(|(_, b)| shapes.block(&b, Order::OutsideIn)).collect();
        // what lies further up in the pile comes later in the list, also from square to square
        let ground: Vec<_> = ground.into_iter().rev().filter_map(|(_, b)| shapes.block(&b, Order::TopDown)).collect();
        let water = shapes.block(&std::mem::take(&mut world.water), Order::Given);
        let horizon = world.horizon.take().and_then(|b| shapes.block(&b, Order::Given));
        let soft = shapes.block(&soft, Order::TopDown);
        let cards: Vec<_> = cards.into_iter().filter_map(|(_, b)| shapes.block(&b, Order::OutsideIn)).collect();

        let mut crew = |b: &Buf| Crew { shape: shapes.solid(b), ..Crew::default() };
        let actors = world.actors.sets.iter().enumerate();
        let mut actors: Vec<_> = actors.map(|(i, s)| Crew { stay: world.actors.stay(i), ..crew(&s.mesh) }).collect();
        let cars = world.cars.sets.iter().map(|s| s.as_ref().map_or_else(Crew::default, |s| crew(&s.mesh)));
        let mut cars: Vec<_> = cars.collect();
        let furniture = world.furniture.sets.iter().flat_map(|s| [Some(&s.near), s.far.as_ref()]);
        let mut furniture: Vec<_> = furniture.map(|s| s.map_or_else(Crew::default, |s| crew(&s.mesh))).collect();
        let folk = &world.people.sets;
        let mut people = [&folk.fine, &folk.plain, &folk.dog].map(|s| crew(&s.mesh)).to_vec();
        let lamps = crew(&warning_lamp());
        let lights = warning_lights(&world.city);

        let forest = Forest::new(gpu, &world.groves, &mut shapes);
        let foliage = world.leaves.sets.iter().map(|s| Crew {
            shape: s.as_ref().map_or_else(Shape::default, |s| shapes.leaves(&s.mesh)),
            ..Crew::default()
        });
        let mut foliage: Vec<_> = foliage.collect();

        let most = |n: usize| n.max(1);
        let placed = world.actors.sets.iter().map(|s| s.max).sum::<usize>()
            + world.leaves.sets.iter().flatten().map(|s| s.max).sum::<usize>()
            + lights.len();
        let things = world.cars.sets.iter().flatten().map(|s| s.max).sum::<usize>()
            + world.furniture.sets.iter().map(|s| s.near.max + s.far.as_ref().map_or(0, |f| f.max)).sum::<usize>();
        let figures = folk.fine.max + folk.plain.max + folk.dog.max;
        let corners = shapes.filled(gpu);
        let tiles = traced.bakes().then(|| Tiles::new(gpu, &shapes, houses.iter().chain(&ground), middle, baked));
        let rays = traced.any().then(|| {
            fn all<'a>(blocks: impl IntoIterator<Item = &'a Block>, mask: u8, sort: u32) -> Vec<(&'a Block, u8, u32)> {
                blocks.into_iter().map(|b| (b, mask, sort)).collect()
            }
            let squares = [
                all(&houses, stands::CITY, sort::SQUARE),
                all(&ground, stands::CITY, sort::SQUARE),
                all(&soft, stands::SLOPES, sort::SQUARE),
                all(&cards, stands::SHEETS, sort::SQUARE),
                all(&water, stands::WATER, sort::POND),
            ]
            .concat();
            // light that stays as it is does not care for what moves
            let most = if traced.seeks() { placed + things + figures } else { 0 };
            let mut rays = Rays::new(gpu, &corners, &squares, &forest.kinds(), &forest.list, most);
            if most == 0 {
                return rays;
            }
            for crew in actors.iter_mut().chain(&mut cars).chain(&mut furniture).filter(|c| c.shape.corners > 0) {
                crew.nets = vec![rays.net(gpu, &corners, &crew.shape, None)];
            }
            for crew in &mut people {
                let (places, finishes) = (shapes.places(&crew.shape), shapes.finishes(&crew.shape));
                let posed = |pose| rays::posed(places, finishes, pose);
                crew.nets =
                    (0..rays::POSES).map(|pose| rays.net(gpu, &corners, &crew.shape, Some(&posed(pose)))).collect();
            }
            for crew in foliage.iter_mut().filter(|c| c.shape.corners > 0) {
                crew.nets = vec![rays.net(gpu, &corners, &crew.shape, Some(&shapes.leaf_places(&crew.shape)))];
            }
            rays
        });
        Self {
            rays,
            tiles,
            steps: steps.then(|| [placed, things, figures].map(|most| Steps::new(gpu, most))),
            corners,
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
        self.placed.restart();
        for (crew, set) in self.actors.iter_mut().zip(&world.actors.sets) {
            self.placed.put(crew, &set.list);
        }
        for (crew, set) in self.foliage.iter_mut().zip(&world.leaves.sets) {
            self.placed.put(crew, set.as_ref().map_or(&[], |s| &s.list));
        }
        self.placed.put(&mut self.lamps, &self.lights);
        self.things.restart();
        for (crew, set) in self.cars.iter_mut().zip(&world.cars.sets) {
            self.things.put(crew, set.as_ref().map_or(&[], |s| &s.list));
        }
        let furniture = world.furniture.sets.iter().flat_map(|s| [Some(&s.near), s.far.as_ref()]);
        for (crew, set) in self.furniture.iter_mut().zip(furniture) {
            self.things.put(crew, set.map_or(&[], |s| &s.list));
        }
        self.figures.restart();
        let folk = &world.people.sets;
        for (crew, set) in self.people.iter_mut().zip([&folk.fine, &folk.plain, &folk.dog]) {
            self.figures.put(crew, &set.list);
        }
        gpu.write(&self.placed.buffer, &self.placed.list);
        gpu.write(&self.things.buffer, &self.things.list);
        gpu.write(&self.figures.buffer, &self.figures.list);
        if let Some([placed, things, figures]) = &mut self.steps {
            // in all three lists the first are those that move, and nobody asks for the others
            placed.tell(gpu, self.actors.iter().map(|c| self.placed.pair(c)));
            things.tell(gpu, self.cars.iter().map(|c| self.things.pair(c)));
            figures.tell(gpu, self.people.iter().map(|c| self.figures.pair(c)));
        }
        self.show_to_rays();
    }
    /// Puts all that moves into the scene that rays meet.
    fn show_to_rays(&mut self) {
        let Some(rays) = self.rays.as_mut().filter(|_| self.tiles.is_none()) else { return };
        rays.begin();
        let all = |list: &Range<u32>| list.start as usize..list.end as usize;
        let nets = |crews: &'_ [Crew]| -> Vec<(Net, Range<usize>)> {
            crews.iter().filter_map(|c| Some((c.nets.first()?.clone(), all(&c.list)))).collect()
        };
        for (net, list) in nets(&self.actors) {
            let actors = &self.placed.list[list];
            actors.iter().for_each(|p| rays.put(&net, rays::rows(&p.m), moves::THINGS, sort::SQUARE, [0; 4]));
        }
        for (net, list) in nets(&self.foliage) {
            for p in &self.placed.list[list] {
                let paint = [p.own[0] * 255.0, p.own[1] * 127.5, 0.0, 0.0].map(|v| v as u8);
                rays.put(&net, rays::rows(&p.m), moves::LEAVES, sort::LEAF, paint);
            }
        }
        for (net, list) in nets(&self.cars).into_iter().chain(nets(&self.furniture)) {
            let things = &self.things.list[list];
            things.iter().for_each(|t| rays.put(&net, rays::thing(t), moves::THINGS, sort::THING, t.col));
        }
        for crew in &self.people {
            for f in &self.figures.list[all(&crew.list)] {
                rays.put(&crew.nets[rays::pose_of(f)], rays::figure(f), moves::FOLK, sort::SOMEBODY, f.c);
            }
        }
    }

    pub fn draw(&self, pass: &mut RenderPass, looks: &Looks, view: &View) {
        pass.set_index_buffer(self.corners.indices.slice(..), IndexFormat::Uint32);
        self.corners(pass, &self.corners.solid);
        if view.part != Part::Movers {
            // trees use the same slot
            let light = || self.tiles.as_ref().filter(|_| looks.rest.is_some()).map(|t| t.places.slice(..));
            if let Some(light) = light() {
                pass.set_vertex_buffer(2, light);
            }
            self.blocks(pass, &looks.still, view, &mut self.houses.iter());
            pass.set_pipeline(&looks.tree);
            self.corners(pass, &self.corners.trees);
            self.forest.draw(pass, view.part);
            // the ground after what stands on it
            self.corners(pass, &self.corners.solid);
            if let Some(light) = light() {
                pass.set_vertex_buffer(2, light);
            }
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
            Part::Picture | Part::Movers | Part::Shapes => true,
            Part::Still => false,
            Part::Lasting => c.stay,
        });
        self.crews(pass, &looks.placed, &self.placed.buffer, &mut { actors });
        if matches!(view.part, Part::Picture | Part::Movers | Part::Shapes) {
            self.crews(pass, &looks.thing, &self.things.buffer, &mut self.cars.iter().chain(&self.furniture));
            self.crews(pass, &looks.figure, &self.figures.buffer, &mut self.people.iter());
        }
        if matches!(view.part, Part::Picture | Part::Movers) {
            pass.set_vertex_buffer(0, self.corners.leaves.slice(..));
            self.crews(pass, &looks.leaf, &self.placed.buffer, &mut self.foliage.iter());
        }
        if let Some(water) = &looks.water {
            self.corners(pass, &self.corners.solid);
            let rest = looks.rest.as_ref().filter(|_| view.lights);
            if rest.is_some() {
                self.crews(pass, &looks.placed, &self.placed.buffer, &mut std::iter::once(&self.lamps));
            }
            self.blocks(pass, water, view, &mut self.water.iter());
            if let Some(rest) = rest {
                self.beams(pass, &rest.beam);
            }
        }
    }
    /// Paints how far everything has come that moves by itself, where it shows, and what it has just uncovered.
    pub fn draw_steps(&self, pass: &mut RenderPass, looks: &Paces) {
        let Some([placed, things, figures]) = &self.steps else { return };
        pass.set_index_buffer(self.corners.indices.slice(..), IndexFormat::Uint32);
        self.corners(pass, &self.corners.solid);
        // where they are now counts more
        for (placed_look, thing_look) in [(&looks.placed_before, &looks.thing_before), (&looks.placed, &looks.thing)] {
            pass.set_vertex_buffer(3, placed.buffer.slice(..));
            self.crews(pass, placed_look, &self.placed.buffer, &mut self.actors.iter().filter(|c| !c.stay));
            pass.set_vertex_buffer(3, things.buffer.slice(..));
            self.crews(pass, thing_look, &self.things.buffer, &mut self.cars.iter());
        }
        // people take steps too small to uncover much
        pass.set_vertex_buffer(3, figures.buffer.slice(..));
        self.crews(pass, &looks.figure, &self.figures.buffer, &mut self.people.iter());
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
        let eye = matches!(view.part, Part::Picture | Part::Shapes).then_some(view.eye);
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
