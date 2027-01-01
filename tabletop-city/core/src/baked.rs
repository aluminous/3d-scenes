//! Light from all sides, found out with rays once and then only looked up: how much of the sky's light every wall, roof and
//! street gets, straight or thrown back by others, what sunny places throw to it, and what lit windows and lamps do. The city
//! stands still, so all this holds until the sun has moved on or the look is another one. It takes far fewer rays than looking
//! from the pixels of every picture, as finder.rs does, and once all is found it takes none.
//!
//! Every flat piece of the city has a tile of its own in a large picture of several pages. Texels lie closer together in the
//! middle of the city than further out, as close as there is room for. Open country has a single map, seen from above. In every
//! frame some tiles of one page are filled, until nothing is left to do. A page is worked on out of sight, and what was found
//! is smoothed before it counts. What has no tile, trees and all that moves above all, is guessed as on other graphics cards.
//!
//! Shaders: `rays/baking.wgsl` fills the tiles, `settle.wgsl` smooths them, `point_baked.wgsl` and `sky_baked.wgsl` look them up
//! while the city is painted.

use std::cmp::Reverse;
use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use wgpu::*;

use crate::code::*;
use crate::frame::Frame;
use crate::gpu::*;
use crate::math::*;
use crate::mood::Style;
use crate::shapes::{Block, Shapes};

/// Texels of a page.
const PAGE: [u32; 2] = [2048, 512];
/// Texels along each side of the map of open country, and how many metres it covers.
pub const COUNTRY: u32 = 512;
const COUNTRY_SIDE: f32 = 3000.0;
/// Marks the tile of open country in the shader.
pub const COUNTRY_BIT: u16 = 0x8000;
/// Metres from one texel to the next in the middle of the city, if there is room, and how many there are along an edge at most.
/// Where even they would lie this many times as far apart as they should, guessing is better.
const FINEST: f32 = 1.5;
const MOST: u32 = 192;
const COARSEST: f32 = 4.0;
/// Further away than this from the middle, in metres, texels lie further and further apart, and past that there are none.
const MIDDLE: f32 = 500.0;
const REACH: f32 = 2000.0;
/// Pieces smaller than that, in square metres, are left out: there are too many of them. Further out they have to be larger.
const LEAST: f32 = 6.0;
/// How often rays go out from each texel, to other sides every time. The first time counts at once.
pub const ROUNDS: u32 = 4;
/// How many go out each time. Nobody wants to wait, so the first time there are few, from so many times more texels in a frame:
/// that is about as much work, as some rays have to find out first whether a texel can be seen at all.
const MANY: f64 = 32.0;
const FEW: f64 = 8.0;
const QUICKER: u32 = 3;
/// How far the sun moves until it is worth another look, as the cosine of the angle: 2 degrees.
const MOVED: f64 = 0.9994;
/// Seconds that it takes for all this to take the place of what was guessed.
const APPEARS: f64 = 1.5;

/// How much goes into baked light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effort {
    /// how many pages the picture has: each holds a million texels and takes up 4 MB
    pub pages: u32,
    /// about so many texels are filled in every frame
    pub texels: u32,
}

/// `Tile` in the shaders.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
struct Tile {
    at: [u16; 2],
    size: [u16; 2],
    place: [f32; 3],
    across: [f32; 3],
    up: [f32; 3],
}
/// `Job` in `rays/baking.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Job {
    page: [f32; 2],
    round: f32,
    rays: f32,
}
/// `Known` in `point_baked.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Known {
    country: [f32; 4],
    page: [f32; 2],
    pages: f32,
    share: f32,
}

/// The light under which something was looked at, and the look that it had.
#[derive(Clone, Copy, Debug)]
struct Hour {
    sun: P3,
    style: Style,
}
impl Hour {
    /// Whether what was found then is still good enough.
    fn does_for(&self, now: &Self) -> bool {
        self.style == now.style && dot(self.sun, now.sun) > MOVED
    }
}

/// Where everything in a city has its light.
pub struct Tiles {
    /// for each corner of `Buffers::solid`
    pub places: Buffer,
    list: Buffer,
    /// which of them belong to each page, and how many texels there are up to the end of each
    pages: Vec<Range<usize>>,
    ends: Vec<u32>,
    country: [f32; 4],
}
impl Drop for Tiles {
    fn drop(&mut self) {
        self.places.destroy();
        self.list.destroy();
    }
}
impl Tiles {
    /// `middle`: of the city as it is usually seen.
    pub fn new<'a>(
        gpu: &Gpu,
        shapes: &Shapes,
        blocks: impl Iterator<Item = &'a Block>,
        middle: P3,
        effort: Effort,
    ) -> Self {
        let middle = middle.map(|v| v as f32);
        let mut pieces = Pieces::default();
        let near = blocks.filter(|b| length(sub(b.ball.p, middle.map(f64::from))) < b.ball.r + f64::from(REACH));
        near.for_each(|b| pieces_of(shapes, b, middle, &mut pieces));
        let (tiles, places) = arrange(&pieces, shapes.all_places().len(), country(middle), effort.pages);
        let mut sum = 0;
        let count = |t: &(u32, Tile)| {
            sum += u32::from(t.1.size[0] & !COUNTRY_BIT) * u32::from(t.1.size[1]);
            sum
        };
        let ends = tiles.iter().map(count).collect();
        let start = |page| tiles.partition_point(|t| t.0 < page);
        let list: Vec<Tile> = tiles.iter().map(|t| t.1).collect();
        let half = COUNTRY_SIDE / 2.0;
        Self {
            places: gpu.filled("places in baked light", BufferUsages::VERTEX, &places),
            list: gpu.filled("tiles", BufferUsages::STORAGE, &list),
            pages: (0..effort.pages).map(|p| start(p)..start(p + 1)).collect(),
            ends,
            country: [middle[0] - half, middle[2] - half, 1.0 / COUNTRY_SIDE, 1.0 / COUNTRY_SIDE],
        }
    }
}

/// What is known of a page.
#[derive(Clone, Copy, Debug, Default)]
struct Page {
    found: Option<Hour>,
    /// how often rays have gone out under that light, and whether other light was there before
    rounds: u32,
    again: bool,
}
/// What is being worked on: a page, the first tile that is still to be filled, and how much of it counts beside what was found
/// before.
struct Work {
    page: usize,
    next: usize,
    share: f64,
    /// how many texels are filled in a frame
    texels: u32,
    hour: Hour,
}

pub struct Baker {
    effort: Effort,
    /// one for each page
    layers: Vec<TextureView>,
    picture: TextureView,
    /// where the tiles of a page are filled
    fresh: TextureView,
    fill: RenderPipeline,
    fill_layout: BindGroupLayout,
    settle: RenderPipeline,
    settle_layout: BindGroupLayout,
    job: Buffer,
    frame: Buffer,
    camera: Buffer,
    known: Buffer,
    /// for `point_baked.wgsl`
    pub known_layout: BindGroupLayout,
    pub known_group: BindGroup,
    /// of the city that is there: frame and trees, tiles to fill, tiles to smooth
    groups: Option<[BindGroup; 3]>,
    pages: Vec<Page>,
    work: Option<Work>,
    share: f64,
}
impl Drop for Baker {
    fn drop(&mut self) {
        [&self.picture, &self.fresh].into_iter().for_each(|v| v.texture().destroy());
    }
}

impl Baker {
    /// `layouts`: of the frame, of the pictures around, and of what rays meet.
    pub fn new(gpu: &Gpu, layouts: [&BindGroupLayout; 3], effort: Effort) -> Self {
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let [w, h] = PAGE;
        let picture = gpu.texture("baked light", [w, h, effort.pages], TextureFormat::Rgba8Unorm, usage);
        let layer = |i| {
            let dimension = Some(TextureViewDimension::D2);
            picture.create_view(&TextureViewDescriptor {
                dimension,
                base_array_layer: i,
                array_layer_count: Some(1),
                ..Default::default()
            })
        };
        let layers = (0..effort.pages).map(layer).collect();
        let array = Some(TextureViewDimension::D2Array);
        let picture = picture.create_view(&TextureViewDescriptor { dimension: array, ..Default::default() });
        let fresh = gpu.texture("fresh light", [w, h, 1], COLOUR, usage).create_view(&Default::default());

        let both = ShaderStages::VERTEX_FRAGMENT;
        let fill_layout = gpu.layout("baking", both, &[Kind::Uniform, Kind::List]);
        let settle_layout = gpu.layout("settle", both, &[Kind::Pixels, Kind::List]);
        let known_layout = gpu.layout("known", both, &[Kind::Uniform, Kind::Layers]);
        let look = |label, parts: &[&str], layouts: &[&BindGroupLayout], target, mixes| {
            gpu.pipeline(&Look {
                label,
                module: &gpu.module(label, parts),
                vertex: "vs_tile",
                fragment: Some("fs"),
                layouts,
                buffers: &[],
                targets: &[target],
                depth: None,
                closed: false,
                mixes,
                samples: 1,
            })
        };
        let baking = include_str!("shaders/rays/baking.wgsl");
        let parts = [ENABLE_RAYS, FRAME, AROUND, COATS, include_str!("shaders/shapes.wgsl"), RAYS, baking];
        let [frame, around, scene] = layouts;
        let uniform = |label, size| gpu.buffer(label, BufferUsages::UNIFORM, size as u64);
        let known = uniform("known", size_of::<Known>());
        Self {
            fill: look("baking", &parts, &[frame, around, scene, &fill_layout], COLOUR, false),
            settle: look(
                "settle",
                &[include_str!("shaders/settle.wgsl")],
                &[&settle_layout],
                TextureFormat::Rgba8Unorm,
                true,
            ),
            known_group: gpu.bind(
                "known",
                &known_layout,
                &[known.as_entire_binding(), BindingResource::TextureView(&picture)],
            ),
            known_layout,
            fill_layout,
            settle_layout,
            job: uniform("job", size_of::<Job>()),
            frame: uniform("frame for baking", size_of::<Frame>()),
            camera: uniform("no camera", 64),
            known,
            effort,
            layers,
            picture,
            fresh,
            groups: None,
            pages: vec![],
            work: None,
            share: 0.0,
        }
    }

    /// Begins with a city, of which nothing is known yet. `frame`: layout of the frame. `trees`: those that stand there.
    pub fn settle_in(&mut self, gpu: &Gpu, frame: &BindGroupLayout, trees: &Buffer, tiles: &Tiles) {
        let [own, camera, trees, job] = [&self.frame, &self.camera, trees, &self.job].map(Buffer::as_entire_binding);
        let list = || tiles.list.as_entire_binding();
        let fresh = BindingResource::TextureView(&self.fresh);
        self.groups = Some([
            gpu.bind("frame for baking", frame, &[own, camera, trees]),
            gpu.bind("baking", &self.fill_layout, &[job, list()]),
            gpu.bind("settle", &self.settle_layout, &[fresh, list()]),
        ]);
        self.pages = vec![Page::default(); tiles.pages.len()];
        self.work = None;
        self.share = 0.0;
    }

    /// Whether rays have gone out from everywhere so many times under this light and with this look, and all of that shows.
    pub fn is_done(&self, tiles: &Tiles, (sun, style): (P3, Style), rounds: u32) -> bool {
        let now = Hour { sun, style };
        let fine = |p: &Page| p.rounds >= rounds && p.found.is_some_and(|found| found.does_for(&now));
        let mut pages = self.pages.iter().zip(&tiles.pages);
        pages.all(|(p, tiles)| tiles.is_empty() || fine(p)) && self.share >= 1.0
    }
    /// The page that needs a look most: one of which nothing is known, or else one that was looked at under other light, or else
    /// one at which another look pays.
    fn due(&self, tiles: &Tiles, now: &Hour) -> Option<usize> {
        let need = |p: &Page| match p.found {
            None => Some(0),
            Some(found) if !found.does_for(now) => Some(1),
            Some(_) if p.rounds < ROUNDS => Some(1 + p.rounds),
            Some(_) => None,
        };
        let pages = self.pages.iter().zip(&tiles.pages).enumerate().filter(|(_, (_, tiles))| !tiles.is_empty());
        pages.filter_map(|(i, (p, _))| Some((need(p)?, i))).min().map(|(_, i)| i)
    }

    /// Does a part of what is still to do. `frame`: what the shaders know of the city at the moment. `groups`: of the pictures
    /// around, and of what rays meet. `dt`: seconds since the last time.
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        tiles: &Tiles,
        frame: &Frame,
        groups: [&BindGroup; 2],
        (sun, style): (P3, Style),
        dt: f64,
    ) {
        let now = Hour { sun, style };
        if self.pages.iter().zip(&tiles.pages).all(|(p, tiles)| p.found.is_some() || tiles.is_empty()) {
            self.share = (self.share + dt / APPEARS).min(1.0);
        }
        let known = Known {
            country: tiles.country,
            page: PAGE.map(|v| v as f32),
            pages: self.effort.pages as f32,
            share: smooth(0.0, 1.0, self.share) as f32,
        };
        gpu.write(&self.known, &[known]);
        if self.work.is_none() {
            let Some(i) = self.due(tiles, &now) else { return };
            let page = &mut self.pages[i];
            // what has already been found stays, but if the sun has moved on, half of it goes in every round, so that no light
            // jumps
            if page.found.is_some_and(|found| !found.does_for(&now)) {
                (page.rounds, page.again) = (0, true);
            }
            let rough = page.found.is_none();
            let (rays, times) = if rough { (FEW, QUICKER) } else { (MANY, 1) };
            let share = match page.rounds {
                _ if page.again => 0.5,
                0 => 1.0,
                n => MANY / (FEW + MANY * f64::from(n)),
            };
            let job = Job { page: PAGE.map(|v| v as f32), round: page.rounds as f32, rays: rays as f32 };
            gpu.write(&self.job, &[job]);
            // lamps are looked at as if it were night, so that what they do is known before they are lit
            let look = f32::from(u8::from(style == Style::Real));
            let (look_in, look_out) = (look, look);
            let sun = sun.map(|v| v as f32);
            gpu.write(&self.frame, &[Frame { sun, night: 1.0, lit: 1.0, look_in, look_out, ..*frame }]);
            self.work = Some(Work {
                page: i,
                next: tiles.pages[i].start,
                share,
                texels: self.effort.texels * times,
                hour: now,
            });
        }
        let (Some(work), Some([own, fill, smooth])) = (&mut self.work, &self.groups) else { return };
        let all = &tiles.pages[work.page];
        let done = if work.next == 0 { 0 } else { tiles.ends[work.next - 1] };
        let enough = tiles.ends.partition_point(|end| *end <= done + work.texels);
        let to = enough.clamp(work.next + 1, all.end);
        let mut pass = gpu.draw(encoder, "baking", &[Some(paint_more(&self.fresh))], None);
        pass.set_pipeline(&self.fill);
        for (i, group) in (0..).zip([own, groups[0], groups[1], fill]) {
            pass.set_bind_group(i, group, &[]);
        }
        pass.draw(0..6, work.next as u32..to as u32);
        drop(pass);
        work.next = to;
        if to == all.end {
            let mut pass = gpu.draw(encoder, "settle", &[Some(paint_more(&self.layers[work.page]))], None);
            let share = work.share;
            pass.set_blend_constant(Color { r: share, g: share, b: share, a: share });
            pass.set_pipeline(&self.settle);
            pass.set_bind_group(0, smooth, &[]);
            pass.draw(0..6, all.start as u32..to as u32);
            let page = &mut self.pages[work.page];
            page.found = Some(work.hour);
            page.rounds += 1;
            self.work = None;
        }
    }
}

/// The flat pieces of a city, and the corners of all of them: numbers in the list of all corners, and where in the rectangle
/// round its piece each of them lies, in metres.
#[derive(Default)]
struct Pieces {
    list: Vec<Piece>,
    corners: Vec<(u32, [f32; 2])>,
}

/// A flat piece: triangles that hang together.
struct Piece {
    /// its part of `Pieces::corners`
    corners: Range<usize>,
    /// a corner of the rectangle round it, the directions along its edges, and how long they are
    place: [f32; 3],
    ways: [[f32; 3]; 2],
    long: [f32; 2],
    /// how much further apart than in the middle of the city texels may lie
    coarse: f32,
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|k| a[k] - b[k])
}
fn times(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn across(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: [f32; 3]) -> Option<[f32; 3]> {
    let long = times(a, a).sqrt();
    (long > 1e-6).then(|| a.map(|v| v / long))
}

/// Adds the flat pieces of a block to the list.
fn pieces_of(shapes: &Shapes, block: &Block, middle: [f32; 3], pieces: &mut Pieces) {
    let shape = block.shape();
    let (places, indices) = (shapes.places(&shape), shapes.indices(&shape));
    // corners that share a triangle belong together
    let mut head: Vec<u32> = (0..places.len() as u32).collect();
    fn find(head: &mut [u32], mut i: u32) -> u32 {
        while head[i as usize] != i {
            head[i as usize] = head[head[i as usize] as usize];
            i = head[i as usize];
        }
        i
    }
    for t in indices.chunks_exact(3) {
        let first = find(&mut head, t[0]);
        for i in &t[1..] {
            let other = find(&mut head, *i);
            head[other as usize] = first;
        }
    }
    let mut triangles: Vec<(u32, u32)> =
        (0..).zip(indices.chunks_exact(3)).map(|(i, t)| (find(&mut head, t[0]), i)).collect();
    triangles.sort_unstable();
    for group in triangles.chunk_by(|a, b| a.0 == b.0) {
        let list = group.iter().flat_map(|(_, t)| &indices[*t as usize * 3..][..3]).copied();
        pieces.add(places, list.collect(), middle, shape.base as u32);
    }
}
impl Pieces {
    /// Adds a piece, unless it is bent, tiny or too far away. `base`: the number of the first of these corners among all.
    fn add(&mut self, places: &[[f32; 3]], mut corners: Vec<u32>, middle: [f32; 3], base: u32) -> Option<()> {
        let at = |i: u32| places[i as usize];
        let away = minus(at(corners[0]), middle);
        let away = away[0].hypot(away[2]);
        if away > REACH {
            return None;
        }
        let facing = |t: &[u32]| across(minus(at(t[1]), at(t[0])), minus(at(t[2]), at(t[0])));
        let mut facings = corners.chunks_exact(3).filter_map(|t| unit(facing(t)));
        let normal = facings.next()?;
        if !facings.all(|n| times(n, normal) > 0.999) {
            return None;
        }
        // walls get rows that lie level. For all else the rectangle is the smallest of those along some of the edges
        let level = unit([-normal[2], 0.0, normal[0]]);
        let edges = corners.chunks_exact(3).take(4).flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]);
        let edges: Vec<[f32; 3]> = match level {
            Some(level) if normal[1].abs() < 0.7 => vec![level],
            _ => edges.filter_map(|(a, b)| unit(minus(at(b), at(a)))).collect(),
        };
        corners.sort_unstable();
        corners.dedup();
        let round = |u: [f32; 3]| {
            let ways = [u, across(normal, u)];
            let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
            for i in &corners {
                for k in 0..2 {
                    let v = times(at(*i), ways[k]);
                    (low[k], high[k]) = (low[k].min(v), high[k].max(v));
                }
            }
            (ways, low, [high[0] - low[0], high[1] - low[1]])
        };
        let (ways, low, long) =
            edges.into_iter().map(round).min_by(|a, b| (a.2[0] * a.2[1]).total_cmp(&(b.2[0] * b.2[1])))?;
        let coarse = (away / MIDDLE).max(1.0);
        if long[0] * long[1] < LEAST * coarse * coarse {
            return None;
        }
        let out = times(at(corners[0]), normal);
        let start = self.corners.len();
        let along = |i: u32| [0, 1].map(|k| times(at(i), ways[k]) - low[k]);
        self.corners.extend(corners.iter().map(|i| (i + base, along(*i))));
        self.list.push(Piece {
            corners: start..self.corners.len(),
            place: std::array::from_fn(|k| ways[0][k] * low[0] + ways[1][k] * low[1] + normal[k] * out),
            ways,
            long,
            coarse,
        });
        Some(())
    }
}

/// How many texels a piece gets along both edges if they should lie so far apart, in metres. Nothing if that is hopeless.
fn texels(piece: &Piece, apart: f32) -> Option<[u16; 2]> {
    let apart = apart * piece.coarse;
    let n = piece.long.map(|long| if long < 0.6 * apart { 1 } else { (long / apart).ceil() as u32 + 1 });
    (n.iter().max() <= Some(&(MOST * COARSEST as u32))).then(|| n.map(|n| n.min(MOST) as u16))
}

/// The map of open country: as a tile, it lies flat at a height of 0.
fn country(middle: [f32; 3]) -> Tile {
    let step = COUNTRY_SIDE / (COUNTRY - 1) as f32;
    Tile {
        at: [0; 2],
        size: [COUNTRY as u16 | COUNTRY_BIT, COUNTRY as u16],
        place: [middle[0] - COUNTRY_SIDE / 2.0, 0.0, middle[2] - COUNTRY_SIDE / 2.0],
        across: [step, 0.0, 0.0],
        up: [0.0, 0.0, step],
    }
}

/// Finds room for all pieces, in rows of tiles that are about equally high: the tiles and the pages they are on. And for each
/// corner, where in the picture its light lies, from 0 to 65535, the pages one below the other; the greatest number if nowhere.
/// The map of open country always comes first.
fn arrange(pieces: &Pieces, corners: usize, country: Tile, pages: u32) -> (Vec<(u32, Tile)>, Vec<[u16; 2]>) {
    let room = PAGE[0] * PAGE[1] * pages - COUNTRY * COUNTRY;
    let mut apart = FINEST;
    let mut places = vec![[u16::MAX; 2]; corners];
    loop {
        let sizes = pieces.list.iter().enumerate().filter_map(|(i, p)| Some((texels(p, apart)?, i as u32)));
        let mut sizes: Vec<_> = sizes.collect();
        let all: u64 = sizes.iter().map(|([w, h], _)| u64::from(*w) * u64::from(*h)).sum();
        if all > u64::from(room) {
            apart *= (all as f32 / room as f32).sqrt().clamp(1.04, 1.5);
            continue;
        }
        sizes.sort_unstable_by_key(|([w, h], i)| (Reverse((*h, *w)), *i));
        let mut tiles = vec![(0, country)];
        let (mut page, mut x, mut y, mut high) = (0, COUNTRY, 0, 0);
        for ([w, h], i) in &sizes {
            let [wide, tall] = [w, h].map(|v| u32::from(*v));
            // the map of open country takes up the left of the first page
            let left = if page == 0 { COUNTRY } else { 0 };
            if x + wide > PAGE[0] {
                (x, y, high) = (left, y + high, 0);
            }
            if y + tall > PAGE[1] {
                page += 1;
                (x, y) = (0, 0);
            }
            let piece = &pieces.list[*i as usize];
            let step = |k: usize| {
                let n = [*w, *h][k];
                // a single texel lies in the middle and only has to know which way is which
                if n > 1 {
                    piece.long[k] / f32::from(n - 1)
                } else {
                    piece.long[k].max(0.01)
                }
            };
            let (steps, single) = ([step(0), step(1)], [*w == 1, *h == 1]);
            let half = [0, 1].map(|k| if single[k] { piece.long[k] / 2.0 } else { 0.0 });
            let place = |k: usize| piece.place[k] + piece.ways[0][k] * half[0] + piece.ways[1][k] * half[1];
            tiles.push((
                page,
                Tile {
                    at: [x as u16, y as u16],
                    size: [*w, *h],
                    place: std::array::from_fn(place),
                    across: piece.ways[0].map(|v| v * steps[0]),
                    up: piece.ways[1].map(|v| v * steps[1]),
                },
            ));
            let first = [x, y + page * PAGE[1]];
            let size = [PAGE[0], PAGE[1] * pages];
            for (corner, at) in &pieces.corners[piece.corners.clone()] {
                // in the middle of a texel, so that nothing of the tiles beside it gets in
                places[*corner as usize] = std::array::from_fn(|k| {
                    let along = if single[k] { 0.0 } else { at[k] / steps[k] };
                    ((first[k] as f32 + 0.5 + along) / size[k] as f32 * 65535.0).round() as u16
                });
            }
            (x, high) = (x + wide, high.max(tall));
        }
        if page < pages {
            return (tiles, places);
        }
        apart *= 1.04;
        places.fill([u16::MAX; 2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upright rectangles of some size in a row, of two triangles each, and a roof.
    fn walls(n: u32) -> (Pieces, usize) {
        let (mut pieces, mut all) = (Pieces::default(), 0);
        for i in 0..n {
            let (x, long, high) = (i as f32 * 0.5, 3.0 + (i % 37) as f32, 3.0 + (i % 90) as f32);
            let places = if i == 0 {
                [[0.0, 9.0, 0.0], [20.0, 9.0, 20.0], [10.0, 9.0, 30.0], [-10.0, 9.0, 10.0]]
            } else {
                [[x, 0.0, 0.0], [x, high, 0.0], [x, high, long], [x, 0.0, long]]
            };
            pieces.add(&places, vec![0, 1, 2, 0, 2, 3], [0.0; 3], all).expect("large enough and flat");
            all += 4;
        }
        (pieces, all as usize)
    }

    #[test]
    fn tiles_keep_out_of_each_others_way() {
        let (pieces, corners) = walls(900);
        let (tiles, places) = arrange(&pieces, corners, country([0.0; 3]), 2);
        assert_eq!(tiles.len(), 901);
        let mut taken = vec![false; (PAGE[0] * PAGE[1] * 2) as usize];
        for (page, tile) in &tiles {
            let [w, h] = [tile.size[0] & !COUNTRY_BIT, tile.size[1]].map(u32::from);
            let [x, y] = tile.at.map(u32::from);
            assert!(x + w <= PAGE[0] && y + h <= PAGE[1] && *page < 2, "{tile:?}");
            for (x, y) in (y..y + h).flat_map(|y| (x..x + w).map(move |x| (x, y))) {
                let one = &mut taken[((page * PAGE[1] + y) * PAGE[0] + x) as usize];
                assert!(!std::mem::replace(one, true), "two tiles at {x}, {y}");
            }
        }
        assert!(tiles.is_sorted_by_key(|t| t.0));
        // each corner finds the texel that lies where it does
        for (i, at) in places.iter().enumerate() {
            let size = [PAGE[0], PAGE[1] * 2];
            let [x, y] = [0, 1].map(|k| f32::from(at[k]) / 65535.0 * size[k] as f32 - 0.5);
            let inside = |(page, t): &&(u32, Tile)| {
                let y = y - (page * PAGE[1]) as f32;
                let along = [x, y].into_iter().zip(t.at).zip(t.size);
                along.into_iter().all(|((v, from), n)| (-0.1..f32::from(n) - 0.9).contains(&(v - f32::from(from))))
            };
            let (page, t) = tiles[1..].iter().find(inside).expect("a tile");
            let (u, v) = (x - f32::from(t.at[0]), y - (page * PAGE[1]) as f32 - f32::from(t.at[1]));
            let place: [f32; 3] = std::array::from_fn(|k| t.place[k] + t.across[k] * u + t.up[k] * v);
            let (piece, k) = (i / 4, i % 4);
            if piece > 0 {
                let (long, high) = (3.0 + (piece % 37) as f32, 3.0 + (piece % 90) as f32);
                let want = [piece as f32 * 0.5, [0.0, high, high, 0.0][k], [0.0, 0.0, long, long][k]];
                let off = minus(place, want);
                assert!(times(off, off) < 0.02, "{place:?} instead of {want:?}");
            }
        }
    }

    #[test]
    fn what_is_bent_or_tiny_has_no_tile() {
        let mut pieces = Pieces::default();
        let bent = [[0.0, 0.0, 0.0], [9.0, 0.0, 0.0], [9.0, 3.0, 9.0], [0.0, 0.0, 9.0]];
        assert!(pieces.add(&bent, vec![0, 1, 2, 0, 2, 3], [0.0; 3], 0).is_none());
        let small = bent.map(|p| [p[0] / 9.0, 0.0, p[2] / 9.0]);
        assert!(pieces.add(&small, vec![0, 1, 2, 0, 2, 3], [0.0; 3], 0).is_none());
        let far = bent.map(|p| [p[0], 0.0, p[2] + 5000.0]);
        assert!(pieces.add(&far, vec![0, 1, 2, 0, 2, 3], [0.0; 3], 0).is_none());
        assert!(pieces.list.is_empty() && pieces.corners.is_empty());
    }

    #[test]
    fn another_look_is_due_once_the_sun_has_moved() {
        let at =
            |degrees: f64, style| Hour { sun: [degrees.to_radians().cos(), degrees.to_radians().sin(), 0.0], style };
        let found = at(30.0, Style::Paper);
        assert!(found.does_for(&at(31.5, Style::Paper)));
        assert!(!found.does_for(&at(32.5, Style::Paper)));
        assert!(!found.does_for(&at(30.0, Style::Real)));
    }
}
