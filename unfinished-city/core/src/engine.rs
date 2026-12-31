//! Draws one sheet per frame: surfaces, then how closed in everything is, then haze, then ink, and the page that they make together.
//! The city is a tile that repeats, so one can fly for ever.
use crate::{
    flocks::Flocks, gather::*, gpu::*, grove::*, lens::*, materials, math::*, plan::P, sheets::Camera, sunlight::Sunlight, traffic::*,
    underway::Underway, veil::*,
};
use bytemuck::{Pod, Zeroable};
use std::sync::{
    atomic::{AtomicU8, Ordering},
    Arc,
};
use wgpu::*;

macro_rules! wgsl {
    ($($part:literal)+) => { concat!($(include_str!(concat!("shaders/", $part, ".wgsl"))),+) };
}
const FACES: &str = wgsl!("common" "table" "faces");
const SURFACE: &str = wgsl!("common" "normals" "skins" "facade" "table" "places" "rays" "whole" "surface");
const GREEN: &str = wgsl!("common" "normals" "skins" "table" "card" "green");
const TILES: &str = wgsl!("common" "whole" "tiles");
const AROUND: &str = wgsl!("whole" "around");
const CORNERS: &str = wgsl!("common" "normals" "rays" "whole" "corners");
const HAZE: &str = wgsl!("common" "rays" "whole" "haze");
const FLOCK: &str = wgsl!("common" "flock");
const PIECES: &str = wgsl!("common" "table" "stroke" "pieces");
const LINES: &str = wgsl!("common" "table" "card" "places" "stroke" "lines");
const PEOPLE: &str = wgsl!("common" "table" "card" "people");
const PAGE: &str = wgsl!("common" "normals" "skins" "rays" "whole" "page");

/// How the sheet is to look at one moment, besides what the camera sees.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// Seconds, for everything that moves.
    pub time: f64,
    /// How much of the drawing is done: nothing at 0, and from 1.6 on it is finished.
    pub drawn: f64,
    /// How far the border has been ruled, 0 to 1.
    pub ruled: f64,
    /// Its margins in reference pixels: left, bottom, right, top. There is no border while the first is 0.
    pub margin: [f64; 4],
    /// White pencil on black paper.
    pub night: bool,
    /// Every line is drawn again a few times a second, as in a flip-book.
    pub boil: bool,
    /// The bearing of the canyon ahead.
    pub heading: f64,
}

/// As in common.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    view: M4,
    light: [M4; 2],
    eye: [f32; 3],
    time: f32,
    sun: [f32; 3],
    drawn: f32,
    ahead: [f32; 3],
    px: f32,
    across: [f32; 3],
    fine: f32,
    up: [f32; 3],
    night: f32,
    margin: [f32; 4],
    room: [f32; 4],
    size: [f32; 2],
    haze_size: [f32; 2],
    vanish: [f32; 2],
    ruled: f32,
    spare: f32,
    leaf: f32,
    grain: f32,
    _pad: [f32; 2],
    puffs: [[f32; 4]; PUFFS],
    puff_strength: [f32; PUFFS],
}

/// Ink, and paper that is kept free of it.
const INK: TextureFormat = TextureFormat::Rg8Unorm;
/// More stretches of strokes than any page shows.
const MOST_PIECES: usize = 1 << 17;
/// More groups of one kind than any view shows, and as many as one pass may look through.
const MOST: usize = 65535;

/// One kind of thing that the city is made of, and what is drawn of it now.
struct Layer {
    kind: Kind,
    /// Its groups, one number each.
    groups: Buffer,
    count: usize,
    /// How many of its groups are close by.
    close: usize,
    /// When it was last looked through, and whether without knowing what hides what.
    at: u64,
    blind: bool,
}
impl Layer {
    fn new(gpu: &Gpu, grove: Grove) -> Self {
        let usage = BufferUsages::VERTEX | BufferUsages::STORAGE | BufferUsages::COPY_DST;
        Layer { kind: Kind::new(grove), groups: gpu.buffer(usage, MOST as u64 * 4), count: 0, close: 0, at: 0, blind: true }
    }
    fn draw(&self, pass: &mut RenderPass, count: usize) {
        pass.set_vertex_buffer(0, self.groups.slice(..));
        pass.draw_indexed(0..MANY as u32 * 6, 0, 0..count as u32);
    }
}

/// All vehicles: their meshes one after another, their strokes in a table of their own, which starts with the birds.
struct Fleet {
    corners: Buffer,
    index: Buffer,
    rows: Buffer,
    group: BindGroup,
    models: Vec<Model>,
    /// Where they are. The first place is the eye itself; the birds are given from there.
    places: Stream,
}
struct Model {
    index: std::ops::Range<u32>,
    base: i32,
    /// Its first stroke, and how many it has.
    strokes: [u32; 2],
    /// How far it reaches.
    r: f64,
    /// Those of its places that can be seen.
    shown: std::ops::Range<u32>,
}
const HERE: Place = Place { p: [0.0; 3], scale: 1.0, turn: [1.0, 0.0, 0.0, 1.0] };

/// The pictures between passes, for one size of page.
struct Targets {
    /// Which face shows at every pixel.
    faces: TextureView,
    strokes: TextureView,
    forms: TextureView,
    depth: TextureView,
    corners: TextureView,
    haze: TextureView,
    lines: TextureView,
    /// The crowd sorts itself out in a depth buffer of its own.
    crowd: TextureView,
    squares: TextureView,
    around: TextureView,
    squares_size: [u32; 2],
    haze_size: [u32; 2],
    see_surface: BindGroup,
    see_tiles: BindGroup,
    see_around: BindGroup,
    see_haze: BindGroup,
    see_pieces: BindGroup,
    see_lines: BindGroup,
    see_people: BindGroup,
    /// One for each of the two far shadow maps.
    see_page: [BindGroup; 2],
}
/// What the passes find in their last group of bindings.
struct Layouts {
    surface: BindGroupLayout,
    tiles: BindGroupLayout,
    around: BindGroupLayout,
    haze: BindGroupLayout,
    pieces: BindGroupLayout,
    lines: BindGroupLayout,
    people: BindGroupLayout,
    page: BindGroupLayout,
}
struct Materials {
    pencil: TextureView,
    signs: TextureView,
    paper: TextureView,
    noise: TextureView,
    crowd: TextureView,
    tiled: Sampler,
    soft: Sampler,
    nearer: Sampler,
}
struct Pipelines {
    faces: RenderPipeline,
    city: RenderPipeline,
    vehicle: RenderPipeline,
    green: RenderPipeline,
    tiles: RenderPipeline,
    around: RenderPipeline,
    corners: RenderPipeline,
    haze: RenderPipeline,
    pieces: ComputePipeline,
    city_lines: RenderPipeline,
    vehicle_lines: RenderPipeline,
    shade: RenderPipeline,
    people: RenderPipeline,
    page: RenderPipeline,
}

/// What there is before the city: the pencil box, and how every pass draws, which a graphics card takes its time to get ready.
pub struct Tools {
    gpu: Gpu,
    /// What every pass knows, the table of the city, and a picture with a way to look at it.
    see_all: BindGroupLayout,
    rows: BindGroupLayout,
    green: BindGroupLayout,
    layouts: Layouts,
    pipelines: Pipelines,
    sunlight: Sunlight,
    /// Strokes, signs, paper, the crowd and the leaves; and haze.
    pictures: [Underway<materials::Picture>; 5],
    haze: Underway<Vec<u8>>,
}

/// A question to the graphics card: how far away is everything in this view? Nothing waits for the answer; it comes a frame or two
/// later.
struct Asked {
    buffer: Buffer,
    row: usize,
    columns: usize,
    view: View,
    state: Arc<AtomicU8>,
}
const WAITING: u8 = 0;
const READY: u8 = 1;
const LOST: u8 = 2;

pub struct Engine {
    gpu: Gpu,
    pub sunlight: Sunlight,
    faces: Layer,
    strokes: Layer,
    people: Layer,
    green: Layer,
    /// The stretches of strokes that may show, found afresh by the graphics card for every frame. The tally says how many there are, and
    /// has them drawn in lots of 64.
    pieces: Buffer,
    tally: Buffer,
    fleet: Fleet,
    pub flocks: Flocks,
    /// Four corners after four, as two triangles each.
    quads: Buffer,
    table: Buffer,
    city: BindGroup,
    frame: Buffer,
    see_frame: BindGroup,
    see_green: BindGroup,
    materials: Materials,
    layouts: Layouts,
    pipelines: Pipelines,
    targets: Targets,
    size: [u32; 2],
    /// Pixels to a reference pixel.
    px: f64,
    /// Above 1 leaves out more small things.
    pub spare: f64,
    /// Pixels to a reference pixel that the grain and the hatching are made for.
    pub grain: f64,
    /// Draws what is behind other things as well, for tests.
    pub sees_all: bool,
    beat: u64,
    last: Option<(View, f64)>,
    asked: Option<Asked>,
    veil: Option<Veil>,
}

impl Tools {
    /// `format`: of the pictures that will be drawn to.
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let pictures = [materials::strokes, materials::signs, materials::paper, materials::crowd, materials::leaves].map(Underway::new);
        let haze = Underway::new(materials::haze);
        let gpu = Gpu { device, queue };
        let rgba = TextureFormat::Rgba8Unorm;
        let see_all = gpu.layout(&[Slot::Uniform]);
        let rows = gpu.layout(&[Slot::Rows]);
        let green = gpu.layout(&[Slot::Picture, Slot::Sampler]);
        let layouts = Layouts {
            surface: gpu.layout(&[Slot::Picture, Slot::Picture, Slot::Sampler, Slot::Sampler, Slot::Numbers, Slot::Rows]),
            tiles: gpu.layout(&[Slot::Depth, Slot::Picture]),
            around: gpu.layout(&[Slot::Numbers]),
            haze: gpu.layout(&[Slot::Depth, Slot::Picture, Slot::Volume, Slot::Sampler]),
            pieces: gpu.layout(&[Slot::Numbers, Slot::Numbers, Slot::Rows, Slot::Fills, Slot::Fills]),
            lines: gpu.layout(&[Slot::Depth, Slot::Picture, Slot::Rows, Slot::Rows]),
            people: gpu.layout(&[Slot::Picture, Slot::Sampler, Slot::Depth, Slot::Picture]),
            page: gpu.layout(&[
                Slot::Picture,
                Slot::Picture,
                Slot::Depth,
                Slot::Picture,
                Slot::Picture,
                Slot::Picture,
                Slot::Picture,
                Slot::Picture,
                Slot::Volume,
                Slot::Depth,
                Slot::Depth,
                Slot::Sampler,
                Slot::Sampler,
                Slot::Compare,
            ]),
        };

        let plain = |format| ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL };
        // strokes that cross get darker, never lighter
        let over = ColorTargetState { blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), ..plain(INK) };
        let anywhere =
            DepthStencilState { depth_write_enabled: Some(false), depth_compare: Some(CompareFunction::Always), ..ahead_of_others() };
        let corner = VertexBufferLayout {
            array_stride: 28,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Snorm8x4, 3 => Uint8x4],
        };
        let place = VertexBufferLayout {
            array_stride: size_of::<Place>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &vertex_attr_array![4 => Float32x3, 5 => Float32, 6 => Float32x4],
        };
        let surfaces = |name, code: &ShaderModule, vertex, fragment, buffers: &[VertexBufferLayout], last, depth: DepthStencilState| {
            gpu.pipeline(Recipe {
                name,
                code,
                vertex,
                fragment: Some(fragment),
                groups: [Some(&see_all), Some(&rows), Some(last)],
                buffers,
                targets: &[plain(rgba), plain(rgba)],
                depth: Some(depth),
            })
        };
        let ink = |name, code: &ShaderModule, vertex, fragment, buffers: &[VertexBufferLayout], last, depth: &DepthStencilState| {
            gpu.pipeline(Recipe {
                name,
                code,
                vertex,
                fragment: Some(fragment),
                groups: [Some(&see_all), Some(&rows), Some(last)],
                buffers,
                targets: std::slice::from_ref(&over),
                depth: Some(depth.clone()),
            })
        };
        let whole = |name, code, fragment, last, format| {
            gpu.pipeline(Recipe {
                name,
                code: &gpu.shader(name, code),
                vertex: "whole",
                fragment: Some(fragment),
                groups: [Some(&see_all), None, Some(last)],
                buffers: &[],
                targets: &[plain(format)],
                depth: None,
            })
        };
        let (surface_code, lines_code) = (gpu.shader("surface", SURFACE), gpu.shader("lines", LINES));
        let people_code = gpu.shader("people", PEOPLE);
        let vehicle = [corner, place.clone()];
        let pipelines = Pipelines {
            faces: gpu.pipeline(Recipe {
                name: "faces",
                code: &gpu.shader("faces", FACES),
                vertex: "city",
                fragment: Some("mark"),
                groups: [Some(&see_all), Some(&rows), None],
                buffers: &[GROUPS],
                targets: &[plain(TextureFormat::R32Uint)],
                depth: Some(ahead_of_others()),
            }),
            city: surfaces("city", &surface_code, "whole", "standing", &[], &layouts.surface, anywhere.clone()),
            vehicle: surfaces("vehicles", &surface_code, "vehicle", "moving", &vehicle, &layouts.surface, ahead_of_others()),
            green: surfaces("green", &gpu.shader("green", GREEN), "grow", "leaf", &[GROUPS], &green, ahead_of_others()),
            tiles: whole("tiles", TILES, "squares", &layouts.tiles, TextureFormat::Rg16Uint),
            around: whole("around", AROUND, "around", &layouts.around, TextureFormat::R16Uint),
            corners: whole("corners", CORNERS, "corners", &layouts.tiles, rgba),
            haze: whole("haze", HAZE, "march", &layouts.haze, rgba),
            pieces: gpu.compute("pieces", PIECES, "sort_out", [&see_all, &rows, &layouts.pieces]),
            city_lines: ink("lines", &lines_code, "city", "pencil", &[], &layouts.lines, &anywhere),
            vehicle_lines: ink("moving lines", &lines_code, "vehicle", "pencil", &[place], &layouts.lines, &anywhere),
            shade: ink("shade", &people_code, "crowd_shade", "shade", &[GROUPS], &layouts.people, &anywhere),
            people: ink("people", &people_code, "crowd_itself", "figure", &[GROUPS], &layouts.people, &ahead_of_others()),
            page: whole("page", PAGE, "draw", &layouts.page, format),
        };
        let sunlight = Sunlight::new(&gpu, &rows);
        Tools { gpu, see_all, rows, green, layouts, pipelines, sunlight, pictures, haze }
    }
}

impl Engine {
    pub fn new(tools: Tools, table: Table) -> Self {
        let Tools { gpu, see_all, rows, green, layouts, pipelines, sunlight, pictures, haze } = tools;
        let rows_of_city = gpu.filled(BufferUsages::STORAGE, bytemuck::cast_slice(&table.rows));
        drop(table.rows); // room for the pictures
        let rgba = TextureFormat::Rgba8Unorm;
        let [strokes, signs, paper, crowd, leaves] = pictures.map(Underway::done);
        let materials = Materials {
            pencil: gpu.picture(strokes, rgba, false),
            signs: gpu.picture(signs, TextureFormat::R8Unorm, true),
            paper: gpu.picture(paper, rgba, false),
            noise: gpu.volume(materials::HAZE, &haze.done()),
            crowd: gpu.picture(crowd, rgba, true),
            tiled: gpu.sampler(AddressMode::Repeat, false, None),
            soft: gpu.sampler(AddressMode::ClampToEdge, true, None),
            nearer: gpu.sampler(AddressMode::ClampToEdge, false, Some(CompareFunction::LessEqual)),
        };
        let leaves = gpu.picture(leaves, rgba, true);
        let see_green = gpu.bind(&green, vec![BindingResource::TextureView(&leaves), BindingResource::Sampler(&materials.soft)]);

        let fleet = Fleet::new(&gpu, &rows);
        let most = fleet.models.iter().map(|m| m.strokes[1] as usize).fold(WINGS.max(MANY), usize::max) as u16;
        // each half of a face begins with a corner of its own, which tells the two apart
        let quads: Vec<u16> = (0..most).flat_map(|i| [0, 1, 2, 2, 3, 0].map(|k| i * 4 + k)).collect();
        let city = gpu.bind(&rows, vec![rows_of_city.as_entire_binding()]);
        let flocks = Flocks::new(&gpu, &see_all, FLOCK, &rows_of_city);
        let frame = gpu.buffer(BufferUsages::UNIFORM | BufferUsages::COPY_DST, size_of::<Frame>() as u64);
        let see_frame = gpu.bind(&see_all, vec![frame.as_entire_binding()]);
        let size = [64, 64];
        let (faces, strokes) = (Layer::new(&gpu, table.faces), Layer::new(&gpu, table.strokes));
        let pieces = gpu.buffer(BufferUsages::STORAGE, MOST_PIECES as u64 * 16);
        let tally = gpu.buffer(BufferUsages::STORAGE | BufferUsages::INDIRECT | BufferUsages::COPY_DST, 24);
        let lists = [&faces.groups, &strokes.groups, &pieces, &tally];
        Engine {
            people: Layer::new(&gpu, table.people),
            green: Layer::new(&gpu, table.green),
            quads: gpu.filled(BufferUsages::INDEX, bytemuck::cast_slice(&quads)),
            targets: Targets::new(&gpu, &layouts, &materials, &sunlight, lists, size, 1.0),
            faces,
            strokes,
            pieces,
            tally,
            gpu,
            sunlight,
            fleet,
            flocks,
            table: rows_of_city,
            city,
            frame,
            see_frame,
            see_green,
            materials,
            layouts,
            pipelines,
            size,
            px: 1.0,
            spare: 1.0,
            grain: 1.0,
            sees_all: false,
            beat: 1,
            last: None,
            asked: None,
            veil: None,
        }
    }

    /// The size of the page in pixels, and how many of them make a reference pixel, the measure of the pencil.
    pub fn resize(&mut self, size: [u32; 2], px: f64) {
        let size = size.map(|x| x.max(2));
        if (size, px) != (self.size, self.px) {
            (self.size, self.px) = (size, px);
            let lists = [&self.faces.groups, &self.strokes.groups, &self.pieces, &self.tally];
            self.targets = Targets::new(&self.gpu, &self.layouts, &self.materials, &self.sunlight, lists, size, px);
        }
    }
    /// Has a stroke of the city, given by its first row, end somewhere else.
    pub fn redirect(&self, row: usize, end: V3) {
        // three numbers for where it begins come first
        self.gpu.queue.write_buffer(&self.table, row as u64 * 16 + 12, bytemuck::cast_slice(&end.map(|x| x as f32)));
    }
    /// The longest side that a page can have.
    pub fn largest(&self) -> u32 {
        self.gpu.device.limits().max_texture_dimension_2d
    }
    /// Metres to the nearest things in the middle of the page, as they were a moment ago.
    pub fn ahead(&self) -> f64 {
        self.veil.as_ref().map_or(1e4, Veil::ahead)
    }
    /// How many groups of faces, strokes, people and leaves were drawn last.
    pub fn groups(&self) -> [usize; 4] {
        [&self.faces, &self.strokes, &self.people, &self.green].map(|l| l.count)
    }

    pub fn draw(&mut self, to: &TextureView, camera: &Camera, page: &Page, now: &Moment) {
        let view = View::new(camera, self.size.map(|x| x as f64), self.px);
        self.beat += 1;
        self.hear();
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        self.sunlight.draw(&self.gpu, &mut encoder, &self.city, &self.quads, &mut self.faces.kind, &view);

        // What is there to see? The lists last two frames, made in turn, unless the page moves fast
        let last = self.last.replace((view.clone(), self.spare));
        let go = last.as_ref().map_or([0.0; 3], |(l, _)| sub(view.eye, l.eye));
        let tile = |v: &View| [0, 2].map(|x| (v.eye[x] / P).floor());
        let slow = last.is_some_and(|(l, spare)| {
            // within what the lists have to spare at the edges
            let near = view.turned(&l) < 10.0_f64.min(view.size[0].min(view.size[1]) * 0.02);
            l.size == view.size && spare == self.spare && tile(&l) == tile(&view) && hypot(go) < 0.5 && near
        });
        let veil = self.veil.as_mut().and_then(|v| (v.follow(&view, go) && !self.sees_all).then_some(&*v));
        let planes = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)].map(|(axis, sign)| plane(&view.m, axis, sign, 1.04));
        let planes = [planes[0], planes[1], planes[2], planes[3], plane(&view.m, 2, -1.0, 1.0)];
        let (beat, gpu) = (self.beat, &self.gpu);
        let look = |l: &mut Layer, turn: u64, least: f64, order: Order| {
            if slow && beat - l.at <= 1 && !(l.blind && veil.is_some()) && beat & 1 != turn {
                return;
            }
            let least = least * view.fine;
            let list = l.kind.gather(&Search { eye: view.eye, along: view.along(), planes: &planes, least, veil, order, casts: false });
            let groups = &list.groups[..list.groups.len().min(MOST)];
            gpu.queue.write_buffer(&l.groups, 0, bytemuck::cast_slice(groups));
            (l.count, l.close, l.at, l.blind) = (groups.len(), list.within(0.25 / view.fine), beat, veil.is_none());
        };
        look(&mut self.faces, 0, 1.3 * self.spare, Order::Far);
        look(&mut self.strokes, 1, 4.99 * self.spare, Order::Fixed);
        look(&mut self.people, 1, 2.19, Order::Near);
        look(&mut self.green, 0, 2.99, Order::Near);
        self.fleet.look(gpu, now, &view, &planes, veil);
        // birds go after all other strokes
        let mut birds = self.flocks.look(gpu, page.time, &view, &planes, veil);
        birds.truncate(MOST - self.strokes.count);
        gpu.queue.write_buffer(&self.strokes.groups, self.strokes.count as u64 * 4, bytemuck::cast_slice(&birds));
        self.tell(&view, page, now);
        self.flocks.fly(&mut encoder, &self.see_frame);

        self.surfaces(&mut encoder);
        let t = &self.targets;
        self.whole(&mut encoder, &self.pipelines.tiles, &t.see_tiles, &t.squares);
        let asks = self.asked.is_none() && (!slow || self.beat & 1 == 1 || self.veil.is_none());
        let asked = asks.then(|| self.ask(&mut encoder, view));
        self.whole(&mut encoder, &self.pipelines.around, &t.see_around, &t.around);
        self.sort_out(&mut encoder, self.strokes.count + birds.len());
        self.whole(&mut encoder, &self.pipelines.corners, &t.see_tiles, &t.corners);
        self.whole(&mut encoder, &self.pipelines.haze, &t.see_haze, &t.haze);
        self.ink(&mut encoder, now.wings.len().min(WINGS));
        self.whole(&mut encoder, &self.pipelines.page, &t.see_page[self.sunlight.far - 1], to);
        self.gpu.queue.submit([encoder.finish()]);

        if let Some(asked) = asked {
            let state = asked.state.clone();
            let done = move |r: Result<(), BufferAsyncError>| state.store(if r.is_ok() { READY } else { LOST }, Ordering::Release);
            asked.buffer.map_async(MapMode::Read, .., done);
            self.asked = Some(asked);
        }
    }

    /// Writes down what the shaders have to know.
    fn tell(&self, view: &View, page: &Page, now: &Moment) {
        let three = |v: V3| v.map(|x| x as f32);
        let size = view.size;
        // nothing runs further past the border than this many reference pixels
        const PAST: f64 = 16.0;
        let [left, bottom, right, top] = page.margin.map(|x| ((x - PAST) * self.px).max(0.0));
        let room = [left, bottom, size[0] - right, size[1] - top];
        let vanish = view.vanish(page.heading).map_or([-1e4, 0.0], |v| [v[0] * size[0] / self.px, v[1] * size[1] / self.px]);
        let (mut puffs, mut puff_strength) = ([[0.0; 4]; PUFFS], [0.0; PUFFS]);
        for (i, (puff, strength)) in now.puffs.iter().take(PUFFS).enumerate() {
            (puffs[i], puff_strength[i]) = (*puff, *strength);
        }
        let frame = Frame {
            view: view.m,
            light: self.sunlight.matrices(view.eye),
            eye: three([wrap(view.eye[0], P), view.eye[1], wrap(view.eye[2], P)]),
            time: page.time as f32,
            sun: three(self.sunlight.sun),
            drawn: page.drawn as f32,
            ahead: three(mad(view.ahead, view.up, view.shift)),
            px: self.px as f32,
            across: three(mul(view.across, view.half * size[0] / size[1])),
            fine: view.fine as f32,
            up: three(mul(view.up, view.half)),
            night: page.night as u8 as f32,
            margin: page.margin.map(|x| x as f32),
            room: room.map(|x| x as f32),
            size: size.map(|x| x as f32),
            haze_size: self.targets.haze_size.map(|x| x as f32),
            vanish: vanish.map(|x| x as f32),
            ruled: page.ruled as f32,
            spare: self.spare as f32,
            leaf: if page.boil { ((page.time * 7.0).floor() % 5.0) as f32 } else { 0.0 },
            grain: self.grain as f32,
            _pad: [0.0; 2],
            puffs,
            puff_strength,
        };
        self.gpu.queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
    }

    fn surfaces(&self, encoder: &mut CommandEncoder) {
        let t = &self.targets;
        let bare = Color { r: 0.5, g: 0.5, b: 0.0, a: 0.5 };
        let sky = Color { a: 0.0, ..bare }; // no skin, and nothing that glows
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("faces"),
            color_attachments: &[Some(color(&t.faces, Color::TRANSPARENT))],
            depth_stencil_attachment: Some(depth(&t.depth, true, StoreOp::Store)),
            ..Default::default()
        });
        pass.set_bind_group(0, &self.see_frame, &[]);
        pass.set_bind_group(1, &self.city, &[]);
        pass.set_index_buffer(self.quads.slice(..), IndexFormat::Uint16);
        pass.set_pipeline(&self.pipelines.faces);
        self.faces.draw(&mut pass, self.faces.count);
        drop(pass);

        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("surfaces"),
            color_attachments: &[Some(color(&t.strokes, bare)), Some(color(&t.forms, sky))],
            depth_stencil_attachment: Some(depth(&t.depth, false, StoreOp::Store)),
            ..Default::default()
        });
        pass.set_bind_group(0, &self.see_frame, &[]);
        pass.set_bind_group(1, &self.city, &[]);
        pass.set_bind_group(2, &t.see_surface, &[]);
        pass.set_pipeline(&self.pipelines.city);
        pass.draw(0..3, 0..1);

        pass.set_pipeline(&self.pipelines.vehicle);
        pass.set_index_buffer(self.fleet.index.slice(..), IndexFormat::Uint32);
        pass.set_vertex_buffer(0, self.fleet.corners.slice(..));
        pass.set_vertex_buffer(1, self.fleet.places.0.slice(..));
        for m in &self.fleet.models {
            pass.draw_indexed(m.index.clone(), m.base, m.shown.clone());
        }

        pass.set_pipeline(&self.pipelines.green);
        pass.set_bind_group(2, &self.see_green, &[]);
        pass.set_index_buffer(self.quads.slice(..), IndexFormat::Uint16);
        self.green.draw(&mut pass, self.green.count);
    }

    /// Finds the stretches of strokes that may show.
    fn sort_out(&self, encoder: &mut CommandEncoder, groups: usize) {
        let none: [u32; 6] = [MANY as u32 * 6, 0, 0, 0, 0, 0];
        self.gpu.queue.write_buffer(&self.tally, 0, bytemuck::bytes_of(&none));
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.pipelines.pieces);
        pass.set_bind_group(0, &self.see_frame, &[]);
        pass.set_bind_group(1, &self.city, &[]);
        pass.set_bind_group(2, &self.targets.see_pieces, &[]);
        pass.dispatch_workgroups(groups as u32, 1, 1);
    }

    /// Strokes, and the crowd over them.
    fn ink(&self, encoder: &mut CommandEncoder, wings: usize) {
        let t = &self.targets;
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("ink"),
            color_attachments: &[Some(color(&t.lines, Color::TRANSPARENT))],
            depth_stencil_attachment: Some(depth(&t.crowd, true, StoreOp::Discard)),
            ..Default::default()
        });
        pass.set_index_buffer(self.quads.slice(..), IndexFormat::Uint16);
        pass.set_bind_group(0, &self.see_frame, &[]);
        pass.set_bind_group(1, &self.city, &[]);
        pass.set_bind_group(2, &t.see_lines, &[]);
        pass.set_pipeline(&self.pipelines.city_lines);
        pass.draw_indexed_indirect(&self.tally, 0);

        pass.set_pipeline(&self.pipelines.vehicle_lines);
        pass.set_bind_group(1, &self.fleet.group, &[]);
        pass.set_vertex_buffer(0, self.fleet.places.0.slice(..));
        pass.draw_indexed(0..wings as u32 * 6, 0, 0..1);
        for m in &self.fleet.models {
            pass.draw_indexed(0..m.strokes[1] * 6, m.strokes[0] as i32 * 4, m.shown.clone());
        }

        pass.set_bind_group(1, &self.city, &[]);
        pass.set_bind_group(2, &t.see_people, &[]);
        pass.set_pipeline(&self.pipelines.shade);
        self.people.draw(&mut pass, self.people.close);
        pass.set_pipeline(&self.pipelines.people);
        self.people.draw(&mut pass, self.people.count);
    }

    /// Works out every pixel of a picture.
    fn whole(&self, encoder: &mut CommandEncoder, pipeline: &RenderPipeline, group: &BindGroup, to: &TextureView) {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(color(to, Color::TRANSPARENT))],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.see_frame, &[]);
        pass.set_bind_group(2, group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Takes a copy of how far away things are in every square of this view.
    fn ask(&self, encoder: &mut CommandEncoder, view: View) -> Asked {
        let [w, h] = self.targets.squares_size;
        let row = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.gpu.buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ, row as u64 * h as u64);
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
        let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let from = self.targets.squares.texture().as_image_copy();
        encoder.copy_texture_to_buffer(from, TexelCopyBufferInfo { buffer: &buffer, layout }, size);
        Asked { buffer, row: row as usize, columns: w as usize, view, state: Arc::new(AtomicU8::new(WAITING)) }
    }
    /// Takes in what an earlier frame found out about distances, if the answer has come.
    fn hear(&mut self) {
        let Some(asked) = self.asked.take_if(|a| a.state.load(Ordering::Acquire) != WAITING) else { return };
        if let (READY, Ok(data)) = (asked.state.load(Ordering::Acquire), asked.buffer.get_mapped_range(..)) {
            let rows = data.chunks_exact(asked.row).flat_map(|r| r[..asked.columns * 4].chunks_exact(4));
            let squares = rows.map(|c| [u16::from_le_bytes([c[0], c[1]]), u16::from_le_bytes([c[2], c[3]])]);
            self.veil = Some(Veil::new(asked.view, asked.columns, squares));
        }
        asked.buffer.destroy();
    }
}

impl Targets {
    #[allow(clippy::too_many_arguments)]
    fn new(gpu: &Gpu, layouts: &Layouts, m: &Materials, sunlight: &Sunlight, lists: [&Buffer; 4], size: [u32; 2], px: f64) -> Self {
        let rgba = |size: [u32; 2]| gpu.target(size, TextureFormat::Rgba8Unorm, TextureUsages::empty());
        let squares_size = size.map(|x| x.div_ceil(SQUARE));
        let haze_size = size.map(|x| (x as f64 / (4.0 * (px * 0.75).max(1.0))).ceil() as u32);
        let [faces, depth, lines] = [TextureFormat::R32Uint, DEPTH, INK].map(|f| gpu.target(size, f, TextureUsages::empty()));
        let (strokes, forms, crowd) = (rgba(size), rgba(size), gpu.passing(size));
        let (corners, haze) = (rgba(size.map(|x| x.div_ceil(2))), rgba(haze_size));
        let squares = gpu.target(squares_size, TextureFormat::Rg16Uint, TextureUsages::COPY_SRC);
        let around = gpu.target(squares_size, TextureFormat::R16Uint, TextureUsages::empty());

        let picture = BindingResource::TextureView;
        let [face_groups, stroke_groups, pieces, tally] = lists.map(Buffer::as_entire_binding);
        let (tiled, soft) = (BindingResource::Sampler(&m.tiled), BindingResource::Sampler(&m.soft));
        let page = |far: &TextureView| {
            let pictures = [&strokes, &forms, &depth, &corners, &haze, &lines, &m.paper, &sunlight.bands, &m.noise, &sunlight.maps[0], far];
            let samplers = [tiled.clone(), soft.clone(), BindingResource::Sampler(&m.nearer)];
            gpu.bind(&layouts.page, pictures.map(BindingResource::TextureView).into_iter().chain(samplers).collect())
        };
        let surface = [&m.pencil, &m.signs].map(BindingResource::TextureView).into_iter().chain([tiled.clone(), soft.clone()]);
        Targets {
            see_surface: gpu.bind(&layouts.surface, surface.chain([picture(&faces), face_groups]).collect()),
            see_tiles: gpu.bind(&layouts.tiles, vec![picture(&depth), picture(&forms)]),
            see_around: gpu.bind(&layouts.around, vec![picture(&squares)]),
            see_haze: gpu.bind(&layouts.haze, vec![picture(&depth), picture(&sunlight.bands), picture(&m.noise), tiled.clone()]),
            see_pieces: gpu.bind(&layouts.pieces, vec![picture(&squares), picture(&around), stroke_groups, pieces.clone(), tally.clone()]),
            see_lines: gpu.bind(&layouts.lines, vec![picture(&depth), picture(&haze), pieces, tally]),
            see_people: gpu.bind(&layouts.people, vec![picture(&m.crowd), soft.clone(), picture(&depth), picture(&haze)]),
            see_page: [page(&sunlight.maps[1]), page(&sunlight.maps[2])],
            squares_size,
            haze_size,
            faces,
            strokes,
            forms,
            depth,
            corners,
            haze,
            lines,
            crowd,
            squares,
            around,
        }
    }
}
/// A browser only frees what was dropped when it next tidies up, and while a window is being resized that is far too late.
impl Drop for Targets {
    fn drop(&mut self) {
        let Targets { faces, strokes, forms, depth, corners, haze, lines, crowd, squares, around, .. } = self;
        for view in [faces, strokes, forms, depth, corners, haze, lines, crowd, squares, around] {
            view.texture().destroy();
        }
    }
}

impl Fleet {
    fn new(gpu: &Gpu, layout: &BindGroupLayout) -> Self {
        let (mut corners, mut index, mut models) = (vec![], Vec::<u32>::new(), vec![]);
        let mut rows: Vec<Row> = vec![[0; 4]; WINGS * 2];
        for m in crate::traffic::models() {
            let from = index.len() as u32;
            let base = corners.len() as i32;
            let first = rows.len() as u32 / 2;
            index.extend(&m.index);
            let reach = |x: usize| m.corners.iter().map(|c| c.p[x].abs() as f64).fold(0.0, f64::max);
            let r = hypot([reach(0), reach(1), reach(2)]);
            corners.extend_from_slice(&m.corners);
            rows.extend(m.strokes.iter().flat_map(|s| s.rows()));
            models.push(Model { index: from..index.len() as u32, base, strokes: [first, m.strokes.len() as u32], r, shown: 0..0 });
        }
        let rows = gpu.filled(BufferUsages::STORAGE, bytemuck::cast_slice(&rows));
        Fleet {
            corners: gpu.filled(BufferUsages::VERTEX, bytemuck::cast_slice(&corners)),
            index: gpu.filled(BufferUsages::INDEX, bytemuck::cast_slice(&index)),
            group: gpu.bind(layout, vec![rows.as_entire_binding()]),
            rows,
            models,
            places: Stream::new(gpu, BufferUsages::VERTEX),
        }
    }
    /// Leaves out every moving thing that is off the page or behind something, and flaps the wings.
    fn look(&mut self, gpu: &Gpu, now: &Moment, view: &View, planes: &[[f64; 4]], veil: Option<&Veil>) {
        let mut places = vec![HERE];
        for (m, all) in self.models.iter_mut().zip(&now.places) {
            let from = places.len() as u32;
            places.extend(all.iter().filter(|place| {
                let (p, r) = (place.p.map(|x| x as f64), m.r * place.scale as f64);
                let inside = |q: &[f64; 4]| dot([q[0], q[1], q[2]], p) + q[3] + r * hypot([q[0], q[1], q[2]]) >= 0.0;
                let hidden = |v: &Veil| {
                    let p = add(p, sub(view.eye, v.view.eye));
                    v.hides(p.map(|x| x - r), p.map(|x| x + r))
                };
                planes.iter().all(inside) && !veil.is_some_and(hidden)
            }));
            m.shown = from..places.len() as u32;
        }
        self.places.write(gpu, &places);

        let rows: Vec<Row> = now.wings.iter().take(WINGS).flat_map(|w| w.rows()).collect();
        gpu.queue.write_buffer(&self.rows, 0, bytemuck::cast_slice(&rows));
    }
}

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use wgpu::naga;

    use super::{Frame, PUFFS};

    /// Name and offset of each field, in order.
    macro_rules! layout {
        ($($field:ident)*) => { [$((stringify!($field), offset_of!(Frame, $field))),*] };
    }

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn layout_matches_the_shaders() {
        // the rest of that file, and the number of puffs, may ask for constants from elsewhere
        let common = include_str!("shaders/common.wgsl");
        let from = common.find("struct Frame {").expect("the struct");
        let to = from + common[from..].find("\n}").expect("its end") + 2;
        let source = format!("const PUFFS = {PUFFS};\n{}", &common[from..to]);
        let module = naga::front::wgsl::parse_str(&source).expect("common.wgsl");
        let (_, theirs) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Frame")).expect("the struct");
        let naga::TypeInner::Struct { members, span } = &theirs.inner else { panic!("Frame is not a struct") };
        let theirs: Vec<_> = members.iter().map(|m| (m.name.as_deref().unwrap(), m.offset as usize)).collect();
        #[rustfmt::skip]
        let ours = layout! {
            view light eye time sun drawn ahead px across fine up night margin room size haze_size vanish
            ruled spare leaf grain puffs puff_strength
        };
        assert_eq!(theirs, ours);
        assert_eq!(*span as usize, size_of::<Frame>());
    }
}
