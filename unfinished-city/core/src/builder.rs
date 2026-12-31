//! Turns architectural forms into surfaces AND drawn edges. Every part and every line carries a feature size in metres,
//! so the engine can leave out whatever is too small to see, the way a draughtsman leaves out what the pencil can't resolve.
use crate::math::*;
use bytemuck::{Pod, Zeroable};
use Skin::*;

macro_rules! skins {
    ($($name:ident)+) => {
        /// Surface patterns, see facade.wgsl. Shaders know them as SKIN_PANELS and so on.
        #[repr(u8)]
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Skin { $($name,)+ }

        const SKINS: &[Skin] = &[$($name,)+];
    };
}
skins! {
    Plain Panels Windows Ribs Waffle Floors Under Rock Paving Train Shards Water Louvre Green Roof Dark White Sign Pipe Hull Track
    Glass Fall Steps Cloth
}

/// What kind of line it is; these can be added together.
pub mod line {
    pub const PLAIN: u8 = 0;
    /// A true edge between two corners: it overshoots a little at both ends.
    pub const CORNER: u8 = 1;
    /// A line the draughtsman set out with and never rubbed out.
    pub const GUIDE: u8 = 4;
    pub const CABLE: u8 = 8;
    /// One stretch of a longer line.
    pub const POLY: u8 = 16;
}
/// Added to a skin that is round or ragged and gets its outline from the picture itself.
const EDGE: u8 = 64;

/// What is numbered or measured here and needed in shaders, too, as text for them. It can stand anywhere in a shader.
pub fn numbers() -> String {
    let mut text: String =
        SKINS.iter().map(|&skin| format!("const SKIN_{} = {};\n", format!("{skin:?}").to_uppercase(), skin as u8)).collect();
    let lines = [("CORNER", line::CORNER), ("GUIDE", line::GUIDE), ("CABLE", line::CABLE), ("POLY", line::POLY)];
    text.extend(lines.map(|(name, bit)| format!("const {name} = {bit}u;\n")));
    let metres = [("NEAR", crate::lens::NEAR), ("FAR", crate::lens::FAR), ("PERIOD", crate::plan::P)];
    text.extend(metres.map(|(name, m)| format!("const {name} = {m:?};\n")));
    text + &format!("const OUTLINED = {EDGE};\nconst PUFFS = {};\n", crate::traffic::PUFFS)
}

/// How a line of a lattice is drawn, if at all: weight, feature size, kind.
pub type Ink = Option<(f64, f64, u8)>;
pub fn ink(weight: f64, size: f64) -> Ink {
    Some((weight, size, line::POLY))
}

/// How a form looks. Start from `USUAL` and say what differs.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub skin: Skin,
    /// 128 is neutral, more is darker.
    pub tone: f64,
    /// Which variation of the skin; chosen by chance if not given.
    pub seed: Option<u8>,
    pub edge: bool,
    pub cast: bool,
    /// Feature size of the surface; worked out from the form if 0.
    pub size: f64,
    /// Weight of its lines, 0 for none, and the most their feature size may be.
    pub lw: f64,
    pub ls: f64,
    /// Skins of particular faces, where the form has them.
    pub cap: Option<Skin>,
    pub base: Option<Skin>,
    pub ends: Option<Skin>,
    pub side: Option<Skin>,
    pub slope: Skin,
    pub types: &'a [Skin],
    /// The upper outline of a prism, if it differs from the lower one.
    pub top: Option<&'a [P2]>,
    /// The line of a turned form that stays when the others fade.
    pub lead: usize,
    /// For lattices: does it close on itself, is it shaded smoothly, how do its patterns run, which of its lines are drawn.
    pub closed_i: bool,
    pub closed_k: bool,
    pub smooth_i: bool,
    pub smooth_k: Option<&'a dyn Fn(usize) -> bool>,
    pub swap: bool,
    pub u0: f64,
    pub v0: f64,
    pub line_i: Option<&'a dyn Fn(usize) -> Ink>,
    pub line_k: Option<&'a dyn Fn(usize) -> Ink>,
}
pub const USUAL: Look<'static> = Look {
    skin: Plain,
    tone: 128.0,
    seed: None,
    edge: false,
    cast: true,
    size: 0.0,
    lw: 0.6,
    ls: 1e9,
    cap: Some(Roof),
    base: Some(Plain),
    ends: Some(Plain),
    side: None,
    slope: Plain,
    types: &[],
    top: None,
    lead: 0,
    closed_i: false,
    closed_k: false,
    smooth_i: true,
    smooth_k: None,
    swap: false,
    u0: 0.0,
    v0: 0.0,
    line_i: None,
    line_k: None,
};
/// For `smooth_k`.
pub const ALL: &dyn Fn(usize) -> bool = &|_| true;

/// A place to build at: x along, y up, z towards the front.
#[derive(Clone, Copy)]
pub struct Frame {
    pub o: V3,
    pub c: f64,
    pub s: f64,
    pub yaw: f64,
}
impl Frame {
    pub fn new(o: V3, yaw: f64) -> Self {
        Frame { o, c: yaw.cos(), s: yaw.sin(), yaw }
    }
    /// From the frame's own measures to the city's.
    pub fn at(&self, x: f64, y: f64, z: f64) -> V3 {
        [self.o[0] + x * self.c + z * self.s, self.o[1] + y, self.o[2] - x * self.s + z * self.c]
    }
    pub fn sub(&self, x: f64, y: f64, z: f64, yaw: f64) -> Self {
        Frame::new(self.at(x, y, z), self.yaw + yaw)
    }
}

/// The corner of a face as it is stored.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Corner {
    pub p: [f32; 3],
    pub uv: [f32; 2],
    /// Normal, and which way the wall it belongs to faces (0: any way).
    pub n: [i8; 4],
    /// Skin, tone, a number of its own, variation.
    pub m: [u8; 4],
}
/// A pencil stroke from a to b.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Stroke {
    pub a: [f32; 3],
    pub b: [f32; 3],
    /// Weight, chance, feature size, kind.
    pub m: [u8; 4],
}
impl Stroke {
    /// As it stands in a table.
    pub fn rows(&self) -> [[u32; 4]; 2] {
        let w: [u32; 7] = bytemuck::cast(*self);
        [[w[0], w[1], w[2], w[3]], [w[4], w[5], w[6], 0]]
    }
}
#[derive(Clone, Copy)]
pub struct Person {
    pub p: V3,
    pub kind: u8,
    pub dir: f64,
    pub speed: f64,
    pub room: Room,
}
/// How far somebody may walk either way, in metres, and how much they climb for each metre.
#[derive(Clone, Copy)]
pub struct Room {
    pub reach: f64,
    pub climb: f64,
}
pub const ROOMY: Room = Room { reach: 15.0, climb: 0.0 };
#[derive(Clone, Copy)]
pub struct Bush {
    pub p: V3,
    pub size: f64,
    pub kind: u8,
}
/// A run of triangles with one feature size.
#[derive(Clone, Copy)]
pub struct Part {
    pub from: usize,
    pub to: usize,
    pub size: f64,
    pub cast: bool,
}

/// Everything built on one square of the plan.
#[derive(Default)]
pub struct Plot {
    pub corners: Vec<Corner>,
    pub index: Vec<u32>,
    pub parts: Vec<Part>,
    pub strokes: Vec<Stroke>,
    pub people: Vec<Person>,
    pub green: Vec<Bush>,
}

/// Feature sizes are kept as sixteenths of an octave.
pub fn size_code(s: f64) -> u8 {
    clamp(round(s.max(0.26).log2() * 16.0 + 32.0), 0.0, 255.0) as u8
}

pub struct Builder {
    period: f64,
    cells: usize,
    cell: f64,
    pub r: Rng,
    pub plots: Vec<Plot>,
    /// The plot being built on, and what brings a point into the tile.
    pub k: usize,
    pub sx: f64,
    pub sz: f64,
    /// Set while building relief on a wall: it only casts a shadow if that wall faces the sun.
    pub face_yaw: Option<f64>,
    skin: Skin,
    edge: u8,
    tone: u8,
    id: u8,
    seed: u8,
    facing: i8,
    part: Part,
}

impl Builder {
    pub fn new(period: f64, cells: usize, seed: u32) -> Self {
        Builder {
            period,
            cells,
            cell: period / cells as f64,
            r: Rng::new(seed),
            plots: (0..cells * cells).map(|_| Plot::default()).collect(),
            k: 0,
            sx: 0.0,
            sz: 0.0,
            face_yaw: None,
            skin: Plain,
            edge: 0,
            tone: 0,
            id: 0,
            seed: 0,
            facing: 0,
            part: Part { from: 0, to: 0, size: 0.0, cast: false },
        }
    }
    /// Chooses the plot that owns whatever is built next.
    pub fn at(&mut self, x: f64, z: f64) {
        let p = self.period;
        self.sx = -(x / p).floor() * p;
        self.sz = -(z / p).floor() * p;
        self.k = ((z + self.sz) / self.cell).floor() as usize * self.cells + ((x + self.sx) / self.cell).floor() as usize;
    }

    /* --- raw emitters --- */

    pub fn open(&mut self, o: &Look, size: f64) {
        self.skin = o.skin;
        self.edge = if o.edge { EDGE } else { 0 };
        self.tone = o.tone as i32 as u8;
        self.seed = o.seed.unwrap_or_else(|| (self.r.next() * 255.0) as u8);
        self.id = 1 + (self.r.next() * 254.0) as u8;
        self.facing = self.face_yaw.map_or(0, |yaw| 1 + (round(wrap(yaw, TAU) / TAU * 126.0) as i32 % 126) as i8);
        self.part = Part { from: self.plots[self.k].index.len(), to: 0, size: if o.size > 0.0 { o.size } else { size }, cast: o.cast };
    }
    pub fn shut(&mut self) {
        let k = &mut self.plots[self.k];
        self.part.to = k.index.len();
        if self.part.to > self.part.from {
            k.parts.push(self.part);
        }
    }
    pub fn vx(&mut self, p: V3, u: f64, v: f64, n: V3) -> u32 {
        let k = &mut self.plots[self.k];
        k.corners.push(Corner {
            p: [(p[0] + self.sx) as f32, p[1] as f32, (p[2] + self.sz) as f32],
            uv: [u as f32, v as f32],
            n: [(n[0] * 127.0) as i8, (n[1] * 127.0) as i8, (n[2] * 127.0) as i8, self.facing],
            m: [self.skin as u8 | self.edge, self.tone, self.id, self.seed],
        });
        k.corners.len() as u32 - 1
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.plots[self.k].index.extend([a, b, c]);
    }
    /// Two triangles between the four corners that begin at `i`.
    pub fn quad(&mut self, i: u32) {
        self.plots[self.k].index.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn line(&mut self, a: V3, b: V3, weight: f64, size: f64, kind: u8) {
        let at = |p: V3| [(p[0] + self.sx) as f32, p[1] as f32, (p[2] + self.sz) as f32];
        let m = [(clamp(weight, 0.0, 1.0) * 255.0) as u8, (self.r.next() * 255.0) as u8, size_code(size), kind];
        let s = Stroke { a: at(a), b: at(b), m };
        self.plots[self.k].strokes.push(s);
    }
    pub fn poly(&mut self, pts: &[V3], weight: f64, size: f64, kind: u8) {
        for w in pts.windows(2) {
            self.line(w[0], w[1], weight, size, kind | line::POLY);
        }
    }
    pub fn cable(&mut self, a: V3, b: V3, sag: f64, weight: f64, size: f64, n: usize) {
        let hang = |i: usize| {
            let t = i as f64 / n as f64;
            let mut q = mix(a, b, t);
            q[1] -= sag * 4.0 * t * (1.0 - t);
            q
        };
        self.poly(&(0..=n).map(hang).collect::<Vec<_>>(), weight, size, line::CABLE);
    }
    pub fn person(&mut self, p: V3, kind: u8, dir: f64, speed: f64, room: Room) {
        let p = [p[0] + self.sx, p[1], p[2] + self.sz];
        let room = Room { reach: room.reach.min(ROOMY.reach), ..room };
        let speed = if room.reach < 2.0 { 0.0 } else { speed };
        self.plots[self.k].people.push(Person { p, kind, dir, speed, room });
    }
    pub fn bush(&mut self, p: V3, size: f64, kind: u8) {
        let p = [p[0] + self.sx, p[1], p[2] + self.sz];
        self.plots[self.k].green.push(Bush { p, size, kind });
    }

    /* --- forms --- */

    /// A box in a frame.
    pub fn block(&mut self, f: &Frame, [x0, x1]: P2, [y0, y1]: P2, [z0, z1]: P2, o: Look) {
        let (dx, dy, dz) = (x1 - x0, y1 - y0, z1 - z0);
        if dx <= 0.0 || dy <= 0.0 || dz <= 0.0 {
            return;
        }
        let mut s = [dx, dy, dz];
        s.sort_by(|a, b| b.total_cmp(a));
        self.open(&o, (s[0] * s[1]).sqrt());
        let p: [V3; 8] = std::array::from_fn(|i| {
            f.at(if i & 1 > 0 { x1 } else { x0 }, if i & 2 > 0 { y1 } else { y0 }, if i & 4 > 0 { z1 } else { z0 })
        });
        let (nx, nz, up) = ([f.c, 0.0, -f.s], [f.s, 0.0, f.c], [0.0, 1.0, 0.0]);
        let (v0, v1) = (f.o[1] + y0, f.o[1] + y1);
        let mut face = |skin: Skin, c: [usize; 4], n: V3, [u0, u1]: P2, [v0, v1]: P2| {
            self.skin = skin;
            let i = self.vx(p[c[0]], u0, v0, n);
            self.vx(p[c[1]], u1, v0, n);
            self.vx(p[c[2]], u1, v1, n);
            self.vx(p[c[3]], u0, v1, n);
            self.quad(i);
        };
        let side = o.side.unwrap_or(o.skin);
        face(o.skin, [4, 5, 7, 6], nz, [x0, x1], [v0, v1]);
        face(o.skin, [1, 0, 2, 3], mul(nz, -1.0), [x1 + dz, x0 + dz], [v0, v1]);
        face(side, [5, 1, 3, 7], nx, [x1, x1 + dz], [v0, v1]);
        face(side, [0, 4, 6, 2], mul(nx, -1.0), [x0 - dz, x0], [v0, v1]);
        if let Some(skin) = o.cap {
            face(skin, [6, 7, 3, 2], up, [x0, x1], [z1, z0]);
        }
        if let Some(skin) = o.base {
            face(skin, [0, 1, 5, 4], mul(up, -1.0), [x0, x1], [z0, z1]);
        }
        self.shut();
        if o.lw == 0.0 {
            return;
        }
        // of two edges that crowd each other, let one fade first
        let size = |len: f64, d1: f64, d2: f64, hi1: usize, hi2: usize| {
            let keep = if d1 < d2 { hi1 } else { hi2 };
            len.min(2.4 * if keep > 0 { d1.max(d2) } else { d1.min(d2) }).min(o.ls)
        };
        for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            self.line(p[a * 2 + b * 4], p[1 + a * 2 + b * 4], o.lw, size(dx, dy, dz, a, b), line::CORNER);
            self.line(p[a + b * 4], p[a + 2 + b * 4], o.lw, size(dy, dx, dz, a, b), line::CORNER);
            self.line(p[a + b * 2], p[a + b * 2 + 4], o.lw, size(dz, dx, dy, a, b), line::CORNER);
        }
    }

    /// A square bar between any two points.
    pub fn beam(&mut self, a: V3, b: V3, w: f64, h: f64, o: Look) {
        let t = norm(sub(b, a));
        let s = norm(cross(t, if t[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let (q, long) = (cross(s, t), dist(a, b));
        self.open(&o, (long * w.max(h)).sqrt());
        let p: [V3; 8] = std::array::from_fn(|k| {
            let [i, j] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]][k % 4];
            mad(mad(if k < 4 { a } else { b }, s, i * w / 2.0), q, j * h / 2.0)
        });
        for i in 0..4 {
            let j = (i + 1) % 4;
            let n = [mul(q, -1.0), s, q, mul(s, -1.0)][i];
            let v = if i % 2 > 0 { h } else { w };
            let k = self.vx(p[i], 0.0, 0.0, n);
            self.vx(p[i + 4], long, 0.0, n);
            self.vx(p[j + 4], long, v, n);
            self.vx(p[j], 0.0, v, n);
            self.quad(k);
        }
        for e in [0, 4] {
            let k = self.vx(p[e], 0.0, 0.0, t);
            self.vx(p[e + 1], w, 0.0, t);
            self.vx(p[e + 2], w, h, t);
            self.vx(p[e + 3], 0.0, h, t);
            self.quad(k);
        }
        self.shut();
        if o.lw > 0.0 {
            for i in 0..4 {
                let size = long.min(o.ls).min(w.max(h) * if i > 1 { 5.0 } else { 2.4 });
                self.line(p[i], p[i + 4], o.lw, size, line::CORNER);
            }
        }
    }

    /// An upright prism over an outline of [x, z].
    pub fn prism(&mut self, f: &Frame, poly: &[P2], y0: f64, y1: f64, o: Look) {
        self.prism_cut(f, poly, y0, &|_, _| y1, o);
    }
    /// The same with a top that is not level.
    pub fn prism_cut(&mut self, f: &Frame, poly: &[P2], y0: f64, y1: &dyn Fn(f64, f64) -> f64, o: Look) {
        let (n, top) = (poly.len(), o.top.unwrap_or(poly));
        let span = |i: usize| poly.iter().fold([1e9, -1e9], |[lo, hi]: P2, p| [lo.min(p[i]), hi.max(p[i])]);
        let ([minx, maxx], [minz, maxz]) = (span(0), span(1));
        let high = top.iter().map(|p| y1(p[0], p[1])).fold(f64::NEG_INFINITY, f64::max) - y0;
        let (wide, thin) = ((maxx - minx).max(maxz - minz), (maxx - minx).min(maxz - minz));
        self.open(&o, (high * wide).sqrt());
        let a: Vec<V3> = poly.iter().map(|p| f.at(p[0], y0, p[1])).collect();
        let b: Vec<V3> = top.iter().map(|p| f.at(p[0], y1(p[0], p[1]), p[1])).collect();
        let mut run = 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            let (e, nn) = (dist(a[i], a[j]), norm(cross(sub(a[j], a[i]), sub(b[i], a[i]))));
            let k = self.vx(a[i], run, a[i][1], nn);
            self.vx(a[j], run + e, a[j][1], nn);
            self.vx(b[j], run + e, b[j][1], nn);
            self.vx(b[i], run, b[i][1], nn);
            self.quad(k);
            run += e;
        }
        for (skin, q, uv) in [(o.cap, &b, top), (o.base, &a, poly)] {
            if let Some(skin) = skin {
                self.skin = skin;
                let nn = norm(cross(sub(q[1], q[0]), sub(q[2], q[0])));
                self.fan(q, uv, 0.0, nn);
            }
        }
        self.shut();
        if o.lw == 0.0 {
            return;
        }
        let low = high.min(thin);
        for i in 0..n {
            let (h, j) = ((i + n - 1) % n, (i + 1) % n);
            let to = |p: P2, q: P2| (q[1] - p[1]).atan2(q[0] - p[0]);
            let bend = to(poly[i], poly[j]) - to(poly[h], poly[i]);
            let e = dist(a[i], a[j]);
            if bend.sin().atan2(bend.cos()).abs() > 0.26 {
                self.line(a[i], b[i], o.lw, high.min(2.4 * e.min(dist(a[h], a[i])) + thin * 0.4).min(o.ls), line::CORNER);
            }
            let kind = if e < wide * 0.2 && n > 8 { line::POLY } else { line::CORNER };
            self.line(b[i], b[j], o.lw, e.max(thin).min(2.4 * high.max(thin)).min(o.ls), kind);
            if o.base.is_some() {
                self.line(a[i], a[j], o.lw, e.max(thin).min(2.4 * low).min(o.ls), kind);
            }
        }
    }
    /// A flat polygon; `uv` says where its corners lie in the pattern.
    fn fan(&mut self, q: &[V3], uv: &[P2], v0: f64, n: V3) {
        let mut first = 0;
        for (i, (p, t)) in q.iter().zip(uv).enumerate() {
            let k = self.vx(*p, t[0], v0 + t[1], n);
            if i == 0 {
                first = k;
            }
        }
        for i in 1..q.len() as u32 - 1 {
            self.tri(first, first + i, first + i + 1);
        }
    }

    /// A profile in the z, y plane pushed along x.
    pub fn extrude(&mut self, f: &Frame, prof: &[P2], x0: f64, x1: f64, o: Look) {
        let (n, dx) = (prof.len(), x1 - x0);
        let span = |i: usize| {
            prof.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max) - prof.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min)
        };
        let (d, h) = (span(0), span(1));
        let mut s = [dx, h, d];
        s.sort_by(|a, b| b.total_cmp(a));
        self.open(&o, (s[0] * s[1]).sqrt());
        let a: Vec<V3> = prof.iter().map(|p| f.at(x0, p[1], p[0])).collect();
        let b: Vec<V3> = prof.iter().map(|p| f.at(x1, p[1], p[0])).collect();
        let mut run = 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            let e = dist(a[i], a[j]);
            if e < 1e-4 {
                continue;
            }
            let nn = norm(cross(sub(b[i], a[i]), sub(a[j], a[i])));
            let steep = nn[1].abs() < 0.5;
            self.skin = match o.types.get(i) {
                Some(&skin) => skin,
                None if steep || !o.types.is_empty() => o.skin,
                None => o.slope,
            };
            let (v0, v1) = if steep { (a[i][1], a[j][1]) } else { (run, run + e) };
            let k = self.vx(a[i], x0, v0, nn);
            self.vx(b[i], x1, v0, nn);
            self.vx(b[j], x1, v1, nn);
            self.vx(a[j], x0, v1, nn);
            self.quad(k);
            run += e;
        }
        if let Some(skin) = o.ends {
            self.skin = skin;
            let nx = norm(sub(b[0], a[0]));
            self.fan(&a, prof, f.o[1], nx);
            self.fan(&b, prof, f.o[1], nx);
        }
        self.shut();
        if o.lw == 0.0 {
            return;
        }
        let (big, thin) = (h.max(d), h.min(d));
        for i in 0..n {
            let (j, k) = ((i + 1) % n, (i + n - 1) % n);
            let e = dist(a[i], a[j]);
            if e < 1e-4 {
                continue;
            }
            let near = e.min(dist(a[k], a[i]));
            self.line(a[i], b[i], o.lw, dx.min(2.4 * near + if i == 0 { big } else { thin * 0.5 }).min(o.ls), line::CORNER);
            let size = (e * 1.2).min(2.4 * dx.max(thin)).min(o.ls);
            self.line(a[i], a[j], o.lw, size, line::CORNER);
            self.line(b[i], b[j], o.lw, size, line::CORNER);
        }
    }

    /// A surface through a lattice of points p[i * nk + k].
    pub fn grid(&mut self, p: &[V3], ni: usize, nk: usize, o: Look) {
        let at = |i: usize, k: usize| p[i * nk + k];
        let size = if o.size > 0.0 {
            o.size
        } else {
            let (a, b, c, m) = (at(0, 0), at(ni - 1, 0), at(0, nk - 1), at(ni >> 1, 0));
            ((dist(a, m) + dist(m, b)).max(1.0) * dist(a, c).max(1.0)).sqrt()
        };
        self.open(&o, size);
        let (fi, fk) = (ni as isize - 1, nk as isize - 1);
        let mut flat = Vec::with_capacity((fi * fk) as usize);
        for i in 0..ni - 1 {
            for k in 0..nk - 1 {
                flat.push(norm(cross(sub(at(i + 1, k + 1), at(i, k)), sub(at(i, k + 1), at(i + 1, k)))));
            }
        }
        let past = |i: isize, n: isize, closed: bool| match i {
            _ if (0..n).contains(&i) => Some(i),
            _ if closed => Some(i.rem_euclid(n)),
            _ => None,
        };
        let normal = |i: isize, k: isize| Some(flat[(past(i, fi, o.closed_i)? * fk + past(k, fk, o.closed_k)?) as usize]);
        // how far along the surface each row and column lies
        let (mut us, mut vs, mid) = (vec![0.0], vec![0.0], nk >> 1);
        for i in 1..ni {
            us.push(us[i - 1] + dist(at(i, mid), at(i - 1, mid)));
        }
        for k in 1..nk {
            vs.push(vs[k - 1] + [0, ni >> 1, ni - 1].iter().map(|&i| dist(at(i, k), at(i, k - 1))).fold(0.0, f64::max));
        }
        for k in 0..nk - 1 {
            self.skin = o.types.get(k).copied().unwrap_or(o.skin);
            for i in 0..ni - 1 {
                let mut first = 0;
                for (q, (ci, ck)) in [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)].into_iter().enumerate() {
                    let (ii, kk) = (i as isize, k as isize);
                    let (di, dk) = (if ci == i { -1 } else { 1 }, if ck == k { -1 } else { 1 });
                    let (a, b) = (o.smooth_i, o.smooth_k.is_some_and(|f| f(ck)));
                    let mut n = flat[i * (nk - 1) + k];
                    for (on, at) in [(a, (ii + di, kk)), (b, (ii, kk + dk)), (a && b, (ii + di, kk + dk))] {
                        if let (true, Some(m)) = (on, normal(at.0, at.1)) {
                            n = add(n, m);
                        }
                    }
                    let (u, v) = (o.u0 + us[ci], o.v0 + vs[ck]);
                    let (u, v) = if o.swap { (v, u) } else { (u, v) };
                    let j = self.vx(at(ci, ck), u, v, norm(n));
                    if q == 0 {
                        first = j;
                    }
                }
                self.quad(first);
            }
        }
        self.shut();
        if let Some(f) = o.line_k {
            for k in 0..nk {
                if let Some((w, size, _)) = f(k) {
                    for i in 0..ni - 1 {
                        self.line(at(i, k), at(i + 1, k), w, size, line::POLY);
                    }
                }
            }
        }
        if let Some(f) = o.line_i {
            for i in 0..ni {
                if let Some((w, size, kind)) = f(i) {
                    for k in 0..nk - 1 {
                        if dist(at(i, k), at(i, k + 1)) > 0.05 {
                            self.line(at(i, k), at(i, k + 1), w, size, kind);
                        }
                    }
                }
            }
        }
    }

    /// A turned form with a profile of [r, y]; angle 0 faces the front.
    pub fn lathe(&mut self, f: &Frame, prof: &[P2], [a0, a1]: P2, n: usize, o: Look) {
        let (nk, full) = (prof.len(), (a1 - a0 - TAU).abs() < 1e-3);
        let mut p = Vec::with_capacity((n + 1) * nk);
        for i in 0..=n {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            let (s, c) = (a.sin(), a.cos());
            p.extend(prof.iter().map(|q| f.at(q[0] * s, q[1], q[0] * c)));
        }
        let sharp = |k: usize| {
            if k == 0 || k == nk - 1 {
                return true;
            }
            let to = |p: P2, q: P2| (q[1] - p[1]).atan2(q[0] - p[0]);
            let bend = to(prof[k], prof[k + 1]) - to(prof[k - 1], prof[k]);
            bend.sin().atan2(bend.cos()).abs() > 0.42
        };
        let most = |i: usize| prof.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
        let (r, least) = (most(0), prof.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min));
        let gap = |k: usize| {
            let far = |j: &usize| hypot([prof[*j][0] - prof[k][0], prof[*j][1] - prof[k][1]]);
            (0..nk).filter(|j| *j != k && sharp(*j)).map(|j| far(&j)).fold(1e9, f64::min)
        };
        let size = match r * most(1) - r * least {
            0.0 => r * r,
            area => area,
        };
        let ends = !full && o.ends.is_some() && o.lw > 0.0;
        let line_k = |k: usize| {
            if o.lw == 0.0 || !sharp(k) || prof[k][0] <= 0.01 {
                return None;
            }
            ink(o.lw, (r * 2.0).min(o.ls).min(if k == o.lead { 1e9 } else { 2.4 * gap(k) }))
        };
        self.grid(
            &p,
            n + 1,
            nk,
            Look {
                edge: true,
                closed_i: full,
                smooth_i: true,
                smooth_k: Some(&|k| !sharp(k)),
                size: if o.size > 0.0 { o.size } else { size.sqrt() },
                line_k: Some(&line_k),
                line_i: Some(&|i| if ends && (i == 0 || i == n) { ink(o.lw, r) } else { None }),
                ..o
            },
        );
    }

    /// A round tube through points, with so many sides; `rings` draws a line round it at every point.
    pub fn pipe(&mut self, pts: &[V3], rad: f64, sides: usize, rings: bool, o: Look) {
        let n = pts.len();
        let (mut p, mut up) = (Vec::with_capacity(n * (sides + 1)), [0.0, 1.0, 0.0]);
        for i in 0..n {
            let t = norm(sub(pts[(i + 1).min(n - 1)], pts[i.saturating_sub(1)]));
            if dot(t, up).abs() > 0.95 {
                up = if t[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
            }
            let s = norm(cross(t, up));
            let q = cross(s, t);
            up = q;
            for k in 0..=sides {
                let a = k as f64 / sides as f64 * TAU;
                p.push(mad(mad(pts[i], s, a.cos() * rad), q, a.sin() * rad));
            }
        }
        let size = if o.size > 0.0 { o.size } else { (rad * 6.0).max(3.0) };
        let ring = |_| ink(0.5, rad * 2.6);
        let line_i: Option<&dyn Fn(usize) -> Ink> = if rings { Some(&ring) } else { None };
        self.grid(&p, n, sides + 1, Look { edge: true, closed_k: true, smooth_k: Some(ALL), size, line_i, ..o });
    }

    /// A handrail: a top line, a middle line and posts.
    pub fn rail(&mut self, pts: &[V3], h: f64, step: f64, w: f64) {
        let lift = |by: f64| pts.iter().map(|p| [p[0], p[1] + by, p[2]]).collect::<Vec<_>>();
        self.poly(&lift(h), w, 7.0, line::PLAIN);
        self.poly(&lift(h * 0.5), w * 0.6, 2.2, line::PLAIN);
        let mut carry = 0.0;
        for q in pts.windows(2) {
            let d = dist(q[0], q[1]);
            let mut s = carry;
            while s < d {
                let p = mix(q[0], q[1], s / d);
                self.line(p, [p[0], p[1] + h * 1.06, p[2]], w * 0.9, h * 1.5, line::POLY);
                s += step;
            }
            carry = (carry - d) % step;
            if carry < 0.0 {
                carry += step;
            }
        }
    }
}
