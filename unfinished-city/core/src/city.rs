//! The city itself: walls that are megastructures, a river for a floor, bridges, rail lines, terraces and cables that lace the
//! two sides together, and more city standing behind.
use crate::{builder::*, math::*, plan::*};
use Skin::*;

/// One block of the canyon's wall.
#[derive(Clone, Copy)]
pub struct Block {
    pub z0: f64,
    pub z1: f64,
    pub zc: f64,
    pub w: f64,
    pub h: f64,
    pub f: Frame,
    pub kind: Kind,
    pub side: f64,
    pub back: f64,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Monolith,
    Kitbash,
    Drum,
    Waffle,
    Buttress,
    Terraces,
    Twins,
    Cantilever,
    Stair,
}

/// A railway: points along its middle, and how far from there each of its two tracks is (0 for one track).
pub struct Rail {
    pub path: Vec<V3>,
    pub gauge: f64,
    pub x: fn(f64) -> f64,
    pub y: fn(f64) -> f64,
}
/// Where steam comes from: a vent sends up puffs, a still cloud just hangs there.
pub struct Vent {
    pub p: V3,
    pub r: f64,
    pub a: f64,
    pub ph: f64,
    pub still: bool,
}

/// A road from a to b that may swerve and arch on the way.
pub struct Deck {
    a: V3,
    b: V3,
    side: V3,
    pub len: f64,
    bow: Option<Bend>,
    arc: Option<Bend>,
}
/// Metres, from how far along the deck (0 to 1).
pub type Bend = Box<dyn Fn(f64) -> f64 + Send + Sync>;

impl Deck {
    pub fn new(a: V3, b: V3) -> Self {
        let d = sub(b, a);
        let len = hypot([d[0], d[2]]);
        Deck { a, b, side: [d[2] / len, 0.0, -(d[0] / len)], len, bow: None, arc: None }
    }
    pub fn bow(mut self, f: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Self {
        self.bow = Some(Box::new(f));
        self
    }
    pub fn arc(mut self, f: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Self {
        self.arc = Some(Box::new(f));
        self
    }
    /// The middle of the road at s.
    pub fn mid(&self, s: f64) -> V3 {
        let p = mix(self.a, self.b, s);
        let (bow, arc) = (self.bow.as_ref().map_or(0.0, |f| f(s)), self.arc.as_ref().map_or(0.0, |f| f(s)));
        [p[0] + self.side[0] * bow, p[1] + arc, p[2] + self.side[2] * bow]
    }
    /// The way across it there.
    pub fn across(&self, s: f64) -> V3 {
        if self.bow.is_none() {
            return self.side;
        }
        let (a, b) = (self.mid((s - 0.01).max(0.0)), self.mid((s + 0.01).min(1.0)));
        let q = norm([b[0] - a[0], 0.0, b[2] - a[2]]);
        [q[2], 0.0, -q[0]]
    }
    /// A point on it: along, across and above.
    pub fn at(&self, s: f64, a: f64, y: f64) -> V3 {
        let (c, q) = (self.mid(s), self.across(s));
        [c[0] + q[0] * a, c[1] + y, c[2] + q[2] * a]
    }
    /// A line along it, in m pieces.
    pub fn edge(&self, a: f64, y: f64, m: usize) -> Vec<V3> {
        (0..=m).map(|i| self.at(i as f64 / m as f64, a, y)).collect()
    }
    /// Which way it runs there, how steeply, and how far it goes on.
    pub fn stroll(&self, s: f64) -> (f64, Room) {
        let (q, e) = (self.across(s), 4.0 / self.len);
        let (a, b) = (self.mid((s - e).max(0.0)), self.mid((s + e).min(1.0)));
        let climb = (b[1] - a[1]) / hypot([b[0] - a[0], b[2] - a[2]]);
        ((-q[2]).atan2(q[0]), Room { reach: s.min(1.0 - s) * self.len - 1.0, climb })
    }
    /// A frame there, facing across.
    pub fn frame(&self, s: f64, a: f64, y: f64) -> Frame {
        let q = self.across(s);
        Frame::new(self.at(s, a, y), q[0].atan2(q[2]))
    }
}

/// The classic section of a road: white parapets and a shadowed belly of depth d(s).
pub fn road<'a>(hw: f64, d: &'a dyn Fn(f64) -> f64, belly: f64) -> impl Fn(f64) -> Vec<P2> + 'a {
    move |s| {
        let d = d(s);
        let (x, y) = (hw * 0.74, -1.7 - (d - 1.7) * 0.72);
        let half = [[-hw + 0.9, 0.0], [-hw + 0.9, 1.1], [-hw, 1.1], [-hw, -1.7], [-x, y], [-hw * belly, -d]];
        let other = half.iter().rev().map(|p| [-p[0], p[1]]);
        half.into_iter().chain(other).chain([half[0]]).collect()
    }
}
const ROAD_SKINS: [Skin; 12] = [White, White, White, Hull, Hull, Under, Hull, Hull, White, White, White, Paving];
fn road_lines(k: usize) -> Ink {
    match k {
        2 | 9 => ink(0.9, 140.0),
        3 | 8 => ink(0.75, 70.0),
        1 | 10 => ink(0.4, 4.0),
        0 | 11 => ink(0.35, 4.0),
        5 | 6 => ink(0.65, 40.0),
        4 | 7 => ink(0.45, 24.0),
        _ => None,
    }
}
/// A road of this feature size.
pub fn paved(size: f64) -> Look<'static> {
    Look { types: &ROAD_SKINS, line_k: Some(&road_lines), size, ..USUAL }
}

/// What goes on along a deck.
#[derive(Clone, Copy)]
pub struct Life<'a> {
    pub crowd: f64,
    pub green: f64,
    pub lamps: bool,
    pub junk: f64,
    /// How deep the deck is, for what hangs below it.
    pub depth: &'a dyn Fn(f64) -> f64,
}
pub const LIVELY: Life<'static> = Life { crowd: 0.5, green: 0.0, lamps: true, junk: 0.6, depth: &|_| 4.0 };

/// The city while it is being built.
pub struct Site {
    pub b: Builder,
    pub r: Rng,
    seed: u32,
    pub blocks: [Vec<Block>; 2],
    pub rails: Vec<Rail>,
    pub vents: Vec<Vent>,
    /// The road down to the Gate and the unfinished span, which cameras follow.
    pub approach: Deck,
    pub span: Deck,
    /// The clocks of the station.
    pub clocks: Vec<Frame>,
    /// Where roads end in mid-air, half their width there and how deep they are.
    seals: Vec<(Frame, f64, f64)>,
}

impl Site {
    pub fn new(seed: u32) -> Self {
        let none = || Deck::new([0.0; 3], [0.0, 0.0, 1.0]);
        let (b, r) = (Builder::new(P, 8, seed), Rng::new(seed));
        let (approach, span) = (none(), none());
        let (blocks, rails, vents, clocks, seals) = Default::default();
        let mut site = Site { b, r, seed, blocks, rails, vents, approach, span, clocks, seals };
        site.part(1);
        site.walls();
        site.part(2);
        site.districts();
        site.part(3);
        site.crossings();
        site.part(4);
        site.hulls();
        for i in 0..3 {
            site.part(5 + i as u32);
            site.island(i);
        }
        site.valley();
        site.part(9);
        site.crags();
        site.railways();
        site.landmarks();
        site.part(11);
        site.cables();
        site.part(12);
        site.steam();
        site.part(13);
        site.close_roads();
        site.part(12); // for what the table leaves to chance
        site
    }
    /// Begins a part of the work with chances of its own, so that changing one part leaves the others alone.
    pub fn part(&mut self, n: u32) {
        self.r.seed(self.seed * 7919 + n * 104729);
        self.b.r.seed(self.seed * 6007 + n * 15013);
    }

    /* ---------------- small things ---------------- */

    /// Somebody, who may be walking.
    pub fn someone(&mut self, p: V3, dir: f64, walk: f64) {
        self.someone_in(p, dir, walk, ROOMY);
    }
    pub fn someone_in(&mut self, p: V3, dir: f64, walk: f64, room: Room) {
        let kind = if self.r.chance(0.06) { 7 } else { self.r.int(0, 6) as u8 };
        let speed = if self.r.chance(walk) { self.r.range(0.5, 1.5) } else { 0.0 };
        self.b.person(p, kind, dir, speed, room);
    }
    /// People gather along an edge, lean on it, leave gaps.
    pub fn line_up(&mut self, pts: &[V3], density: f64, inset: f64) {
        for q in pts.windows(2) {
            let (a, b, d) = (q[0], q[1], dist(q[0], q[1]));
            let t = norm(sub(b, a));
            let mut s = self.r.range(0.0, 3.0);
            while s < d {
                if pnoise((a[0] + a[2] + s) * 0.045, a[1] * 0.1, 4096, 3) > 0.62 - density * 0.5 {
                    self.someone(mad(mix(a, b, s / d), [-t[2], 0.0, t[0]], inset * self.r.range(0.7, 2.6)), 0.0, 0.0);
                }
                s += self.r.range(0.55, 2.1) / (0.5 + density);
            }
        }
    }
    /// People here and there, some of them three together.
    pub fn scatter(&mut self, f: &Frame, [x0, x1]: P2, [z0, z1]: P2, y: f64, n: usize) {
        for _ in 0..n {
            let group = if self.r.chance(0.5) { 1 } else { 3 };
            let (x, z) = (self.r.range(x0, x1), self.r.range(z0, z1));
            let reach = (x - x0).min(x1 - x).min(z - z0).min(z1 - z) + 1.0;
            for k in 0..group {
                let off = |r: &Rng| if k > 0 { r.range(-1.4, 1.4) } else { 0.0 };
                let p = f.at(x + off(&self.r), y, z + off(&self.r));
                self.someone_in(p, self.r.next() * TAU, 0.6, Room { reach, ..ROOMY });
            }
        }
    }
    pub fn hedge(&mut self, pts: &[V3], size: f64, gap: f64) {
        for q in pts.windows(2) {
            let (d, mut s) = (dist(q[0], q[1]), 0.0);
            while s < d {
                self.b.bush(mix(q[0], q[1], s / d), size * self.r.range(0.65, 1.3), self.r.int(0, 3) as u8);
                s += size * gap * self.r.range(0.7, 1.5);
            }
        }
    }
    pub fn tree(&mut self, p: V3, size: f64) {
        self.b.bush(p, size, 4 + self.r.int(0, 3) as u8);
    }
    pub fn lamp(&mut self, p: V3, h: f64) {
        let top = [p[0], p[1] + h, p[2]];
        self.b.line(p, top, 0.75, 9.0, line::POLY);
        self.b.line(top, [p[0] + 1.6, p[1] + h + 0.3, p[2]], 0.75, 5.0, line::POLY);
    }
    /// A cable that hangs down, perhaps with something at its end.
    pub fn dangle(&mut self, p: V3, len: f64) {
        let end = [p[0], p[1] - len, p[2]];
        self.b.line(p, end, self.r.range(0.35, 0.75), 7.0 + len * 0.3, line::CABLE);
        if self.r.chance(0.4) {
            self.b.beam([p[0], p[1] - len - 2.4, p[2]], end, 0.8, 0.8, Look { tone: 190.0, cast: false, lw: 0.4, ..USUAL });
        }
    }
    pub fn rail(&mut self, pts: &[V3]) {
        self.b.rail(pts, 1.25, 2.4, 0.55);
    }
    /// Machinery hung under a deck: boxes of descending size.
    pub fn plant(&mut self, f: &Frame, x: f64, y: f64, z: f64, s: f64) {
        let mut y1 = y;
        for _ in 0..self.r.int(3, 7) {
            let r = &self.r;
            let (w, h, d) = (s * r.range(0.5, 1.25), s * r.range(0.25, 0.7), s * r.range(0.5, 1.1));
            let (cx, cz) = (x + r.range(-0.4, 0.4) * s, z + r.range(-0.3, 0.3) * s);
            let (y0, e, c) = (y1 - h, d / 2.0, h.min(d) * 0.3);
            if r.chance(0.55) {
                let prof = [[-e, y1], [-e, y0 + c], [-e + c, y0], [e - c, y0], [e, y0 + c], [e, y1]];
                let look = Look { skin: r.pick(&[Louvre, Panels, Ribs, Plain]), tone: 140.0 + r.next() * 30.0, ..USUAL };
                self.b.extrude(&f.sub(cx, 0.0, cz, 0.0), &prof, -w / 2.0, w / 2.0, look);
            } else {
                let look = Look { skin: r.pick(&[Louvre, Panels, Windows]), tone: 140.0 + r.next() * 34.0, ..USUAL };
                self.b.block(f, [cx - w / 2.0, cx + w / 2.0], [y0, y1], [cz - e, cz + e], look);
            }
            if self.r.chance(0.6) {
                y1 = y0;
            }
        }
    }
    /// Pipes up a wall, some with a kink.
    fn pipes(&mut self, f: &Frame, x: f64, z: f64, y0: f64, y1: f64, n: i32) {
        for i in 0..n {
            let (q, x) = (self.r.range(0.7, 1.9), x + i as f64 * 4.2);
            let j = if self.r.chance(0.4) { self.r.range(5.0, 16.0) * self.r.sign() } else { 0.0 };
            let ym = lerp(y0, y1, self.r.range(0.3, 0.7));
            let look = Look { skin: Pipe, tone: 118.0, ..USUAL };
            if j != 0.0 {
                let pts = [f.at(x, y0, z), f.at(x, ym, z), f.at(x + j, ym + j.abs(), z), f.at(x + j, y1, z)];
                self.b.pipe(&pts, q, 7, false, look);
            } else {
                self.b.pipe(&[f.at(x, y0, z), f.at(x, (y0 + y1) / 2.0, z), f.at(x, y1, z)], q, 7, false, look);
            }
        }
    }
    /// A balcony with a door behind it and people at its rail.
    fn ledge(&mut self, f: &Frame, [x0, x1]: P2, y: f64, z: f64, out: f64, crowd: f64) {
        let prof = [[z, y - 1.2 - out * 0.35], [z + out * 0.55, y - 1.6], [z + out, y - 1.1], [z + out, y], [z, y]];
        self.b.extrude(f, &prof, x0, x1, Look { skin: White, tone: 124.0, ..USUAL });
        let pts = [f.at(x0, y, z), f.at(x0, y, z + out - 0.3), f.at(x1, y, z + out - 0.3), f.at(x1, y, z)];
        self.b.rail(&pts, 1.2, 2.2, 0.55);
        self.line_up(&pts[1..3], crowd, -1.1);
        let x = lerp(x0, x1, 0.42);
        self.b.block(f, [x, x + 3.4], [y, y + 4.2], [z - 0.2, z + 0.25], Look { skin: Dark, cast: false, lw: 0.5, ..USUAL });
    }
    fn sign(&mut self, f: &Frame, x: f64, y: f64, z: f64, s: f64) {
        self.b.open(&Look { skin: Sign, seed: Some(self.r.int(0, 15) as u8), cast: false, ..USUAL }, s * 1.4);
        let (h, n) = (s / 2.0, [f.s, 0.0, f.c]);
        let i = self.b.vx(f.at(x - h, y, z), 0.0, 0.0, n);
        self.b.vx(f.at(x + h, y, z), 1.0, 0.0, n);
        self.b.vx(f.at(x + h, y + s, z), 1.0, 1.0, n);
        self.b.vx(f.at(x - h, y + s, z), 0.0, 1.0, n);
        self.b.quad(i);
        self.b.shut();
    }
    pub fn mast(&mut self, f: &Frame, [x, y, z]: V3, h: f64) {
        self.b.line(f.at(x, y, z), f.at(x, y + h, z), 0.75, h.min(60.0), line::POLY);
        for i in 1..5 {
            let (q, s) = (y + h * i as f64 / 5.0, (1.0 - i as f64 / 6.0) * h * 0.06);
            self.b.line(f.at(x - s, q, z), f.at(x + s, q, z), 0.5, 9.0, line::POLY);
        }
    }

    /* ---------------- walls and towers ---------------- */

    /// A face built up from n upright strips of slabs at different depths, each slab k times the usual height.
    #[allow(clippy::too_many_arguments)]
    fn strips(&mut self, f: &Frame, w: f64, [y0, y1]: P2, z: f64, n: usize, k: f64, cast: bool) {
        const DEPTHS: [f64; 4] = [2.5, 5.0, 8.0, 12.0];
        let mut cut = vec![0.0];
        cut.extend((1..n).map(|i| (i as f64 + self.r.range(-0.3, 0.3)) / n as f64));
        cut.push(1.0);
        for i in 0..n {
            let (a, b) = (-w / 2.0 + cut[i] * w + 0.8, -w / 2.0 + cut[i + 1] * w - 0.8);
            let (mut y, mut deep) = (y0 + self.r.range(-30.0, 20.0), self.r.pick(&DEPTHS));
            let usual = self.r.pick(&[Panels, Panels, Ribs, Shards, Windows, Floors]);
            while y < y1 - 20.0 {
                let r = &self.r;
                let h = (r.range(50.0, 230.0) * k).min(y1 - y + r.range(-14.0, 14.0));
                if h < 16.0 {
                    break;
                }
                let d = deep * r.range(0.6, 1.3);
                let (c0, c1) = ((d * r.range(0.8, 2.6)).min(h * 0.3), (d * r.range(0.3, 1.6)).min(h * 0.3));
                let skin = if r.chance(0.75) { usual } else { r.pick(&[Panels, Plain, Louvre]) };
                let look = Look { skin, tone: 122.0 + r.range(-10.0, 16.0), lw: 0.62, cast, ..USUAL };
                self.b.extrude(f, &[[z, y], [z + d, y + c0], [z + d, y + h - c1], [z, y + h]], a, b, look);
                if self.r.chance(0.22) {
                    let y = y + h * self.r.range(0.4, 0.75);
                    self.sign(f, (a + b) / 2.0, y, z + d + 0.15, ((b - a) * 0.6).min(self.r.range(7.0, 16.0)));
                }
                if self.r.chance(0.3) && b - a > 8.0 {
                    let r = &self.r;
                    let x = [a + (b - a) * 0.2, a + (b - a) * r.range(0.4, 0.8)];
                    let y = [y + h * 0.2, y + h * r.range(0.45, 0.8)];
                    let z = [z + d, z + d + r.range(0.8, 2.2)];
                    self.b.block(f, x, y, z, Look { skin: r.pick(&[Louvre, Ribs, Panels]), tone: 140.0, lw: 0.5, ..USUAL });
                }
                y += h + if self.r.chance(0.6) { self.r.range(3.0, 9.0) } else { self.r.range(12.0, 34.0) };
                if self.r.chance(0.3) {
                    deep = self.r.pick(&DEPTHS);
                }
            }
        }
    }
    /// A gallery round a building.
    fn collar(&mut self, f: &Frame, w: f64, dep: f64, y: f64, out: f64, h: f64) {
        let prof = [[-dep * 0.3, y - out * 0.9], [0.0, y - out * 0.9], [out, y], [out, y + h], [-dep * 0.3, y + h]];
        let look = Look { skin: self.r.pick(&[Panels, Windows, White, Ribs]), slope: Under, lw: 0.75, ls: 120.0, ..USUAL };
        self.b.extrude(f, &prof, -w / 2.0 - out * 0.6, w / 2.0 + out * 0.6, look);
        let e = [f.at(-w / 2.0 - out * 0.5, y + h, out - 0.5), f.at(w / 2.0 + out * 0.5, y + h, out - 0.5)];
        self.rail(&e);
        self.line_up(&e, 0.35, -1.4);
    }
    fn raise(&mut self, kind: Kind, f: &Frame, w: f64, dep: f64, h: f64) {
        match kind {
            Kind::Monolith => self.monolith(f, w, dep, h),
            Kind::Kitbash => self.kitbash(f, w, dep, h),
            Kind::Drum => self.drum(f, w, dep, h),
            Kind::Waffle => self.waffle(f, w, dep, h),
            Kind::Buttress => self.buttress(f, w, dep, h),
            Kind::Terraces => self.terraces(f, w, dep, h),
            Kind::Twins => self.twins(f, w, dep, h),
            Kind::Cantilever => self.cantilever(f, w, dep, h),
            Kind::Stair => self.stair(f, w, h),
        }
    }
    /// A sheer slab with cut corners and a slanted top.
    fn monolith(&mut self, f: &Frame, w: f64, dep: f64, h: f64) {
        let (r, a) = (&self.r, w / 2.0);
        let (c1, c2) = (r.range(0.06, 0.32) * w, r.range(0.06, 0.32) * w);
        let (d1, d2) = (r.range(0.1, 0.45) * dep, r.range(0.1, 0.45) * dep);
        let (k, m, q) = (r.range(-0.5, 0.5), r.range(-0.35, 0.5), r.range(0.86, 1.0));
        let poly = [[-a, -dep], [-a, -d1], [-a + c1, 0.0], [a - c2, 0.0], [a, -d2], [a, -dep]];
        let top = poly.map(|p| [p[0] * q, lerp(p[1], -dep * 0.55, 1.0 - q)]);
        let look = Look { top: Some(&top), skin: Shards, tone: 116.0, lw: 0.85, ls: 400.0, ..USUAL };
        self.b.prism_cut(f, &poly, -40.0, &|x, z| h + k * x + m * z, look);
        let mid = (c1 - c2) / 2.0;
        for _ in 0..self.r.int(1, 3) {
            let r = &self.r;
            let (x, s) = (mid + r.range(-0.22, 0.22) * w, r.range(3.0, 8.0));
            let (y, t) = (r.range(0.15, 0.45) * h, r.range(0.2, 0.4) * h);
            let lean = |y: f64| y / h * (1.0 - q) * dep * 0.45;
            let look = Look { skin: Louvre, tone: 170.0, ..USUAL };
            self.b.block(f, [x, x + s], [y, y + t], [-8.0 - lean(y + t), 0.7 - lean(y)], look);
        }
        for _ in 0..2 {
            if self.r.chance(0.7) {
                let r = &self.r;
                let x = [mid + r.range(-0.3, 0.0) * w, mid + r.range(0.02, 0.28) * w];
                let (y, z, out) = (r.range(120.0, (h - 60.0).min(560.0)), -r.range(2.0, 6.0), r.range(9.0, 15.0));
                self.ledge(f, x, y, z, out, 0.4);
            }
        }
        if self.r.chance(0.5) {
            let (x, y) = (mid + self.r.range(-0.2, 0.2) * w, self.r.range(200.0, 420.0));
            self.sign(f, x, y, 0.3, self.r.range(16.0, 34.0));
        }
        if self.r.chance(0.6) {
            let y = [h * 0.9, h + self.r.range(30.0, 110.0)];
            self.b.block(f, [-a * 0.5, a * 0.35], y, [-dep * 0.85, -dep * 0.35], Look { skin: Floors, tone: 120.0, lw: 0.7, ..USUAL });
        }
    }
    /// Relief all over, galleries round it and an overhang on top.
    fn kitbash(&mut self, f: &Frame, w: f64, dep: f64, h: f64) {
        let look = Look { skin: Panels, tone: 138.0, lw: 0.7, ls: 300.0, ..USUAL };
        self.b.block(f, [-w / 2.0 + 5.0, w / 2.0 - 5.0], [-40.0, h], [-dep, -9.0], look);
        self.strips(f, w, [-10.0, h], -9.0, clamp(round(w / 24.0), 3.0, 8.0) as usize, 1.0, true);
        for s in [1.0, -1.0] {
            let side = f.sub(s * (w / 2.0 - 5.0), 0.0, -dep / 2.0, s * PI / 2.0);
            self.strips(&side, dep * 0.85, [60.0, h], 0.0, 3, 1.0, false);
        }
        let mut y = self.r.range(130.0, 240.0);
        while y < h - 60.0 {
            let (out, t) = (self.r.range(8.0, 18.0), self.r.range(7.0, 16.0));
            self.collar(f, w, dep, y, out, t);
            y += self.r.range(140.0, 330.0);
        }
        if self.r.chance(0.75) {
            let (t, o) = (self.r.range(40.0, 110.0), self.r.range(14.0, 30.0));
            let prof = [[-dep, h - 6.0], [0.0, h - 6.0], [o, h + o], [o, h + t - 10.0], [o - 10.0, h + t], [-dep, h + t]];
            let look = Look { skin: Panels, slope: Under, tone: 130.0, lw: 0.8, ls: 200.0, ..USUAL };
            self.b.extrude(f, &prof, -w * 0.4, w * 0.4, look);
        }
        let x = self.r.range(-0.2, 0.2) * w;
        self.mast(f, [x, h + 30.0, -dep * 0.4], self.r.range(40.0, 120.0));
        let (x, y) = (self.r.range(-0.4, 0.3) * w, self.r.range(200.0, 420.0));
        self.pipes(f, x, 5.0, 60.0, y, self.r.int(2, 4));
    }
    /// A fluted drum with ring terraces.
    fn drum(&mut self, f: &Frame, w: f64, dep: f64, h: f64) {
        let q = w * 0.46;
        let g = f.sub(0.0, 0.0, -q * 0.55, 0.0);
        let look = Look { skin: Panels, tone: 126.0, lw: 0.7, ..USUAL };
        self.b.block(f, [-w / 2.0, w / 2.0], [-40.0, h * self.r.range(0.55, 0.8)], [-dep, -q * 0.6], look);
        let (mut prof, mut y) = (vec![[q * 1.06, -40.0]], 60.0);
        while y < h - 50.0 {
            let t = self.r.range(70.0, 190.0);
            let top = h.min(y + t);
            prof.extend([[q, y], [q, top], [q * 1.05, top + 3.0], [q * 1.05, top + 13.0]]);
            y += t + 16.0;
        }
        prof.extend([[q * 0.97, h], [q * 0.8, h + 16.0], [0.0, h + 20.0]]);
        self.b.lathe(&g, &prof, [0.0, TAU], 40, Look { skin: Ribs, tone: 122.0, ls: 60.0, ..USUAL });
        y = self.r.range(120.0, 220.0);
        while y < h - 80.0 {
            let o = q * self.r.range(1.16, 1.5);
            let under = [[o, y - 2.0], [o * 0.93, y - 5.0], [q * 0.98, y - (o - q) * 0.9 - 6.0]];
            let prof = [[q * 0.9, y], [o - 0.9, y], [o - 0.9, y + 1.1], [o, y + 1.1], under[0], under[1], under[2]];
            let look = Look { types: &[Paving, White, White, White, Plain, Hull], lw: 0.75, ls: 60.0, lead: 3, ..USUAL };
            self.b.lathe(&g, &prof, [-2.4, 2.4], 44, look);
            let e: Vec<V3> = (0..=26)
                .map(|i| {
                    let a = -2.3 + 4.6 * i as f64 / 26.0;
                    g.at(a.sin() * (o - 1.0), y, a.cos() * (o - 1.0))
                })
                .collect();
            self.b.rail(&e, 1.2, 2.4, 0.55);
            self.line_up(&e, 0.55, -1.0);
            if self.r.chance(0.4) {
                self.hedge(&e, 3.4, 0.9);
            }
            y += self.r.range(80.0, 230.0);
        }
    }
    /// A long bowed face of deep concrete cells.
    fn waffle(&mut self, f: &Frame, w: f64, dep: f64, h: f64) {
        const N: usize = 16;
        let bow = self.r.range(10.0, 34.0) * self.r.sign();
        let bend = |t: f64| -bow.abs() * if bow > 0.0 { (2.0 * t - 1.0).powi(2) } else { 1.0 - (2.0 * t - 1.0).powi(2) };
        let h0 = self.r.range(46.0, 90.0);
        let mut face = |y0: f64, y1: f64, out: f64, skin: Skin, tone: f64| {
            let (mut front, mut top, mut under) = (vec![], vec![], vec![]);
            for i in 0..=N {
                let t = i as f64 / N as f64;
                let (x, z) = (-w / 2.0 + w * t, bend(t) + out);
                front.extend([f.at(x, y0, z), f.at(x, y1, z)]);
                top.extend([f.at(x, y1, z), f.at(x, y1, -dep)]);
                under.extend([f.at(x, y0, z), f.at(x, y0, -dep)]);
            }
            let ends = |i: usize| if i == 0 || i == N { Some((0.8, 200.0, line::CORNER)) } else { None };
            let look = Look { skin, tone, v0: y0, line_k: Some(&|_| ink(0.8, 200.0)), line_i: Some(&ends), ..USUAL };
            self.b.grid(&front, N + 1, 2, look);
            self.b.grid(&top, N + 1, 2, Look { skin: Roof, ..USUAL });
            self.b.grid(&under, N + 1, 2, Look { skin: Under, tone: 140.0, ..USUAL });
        };
        face(h0, h, 0.0, Waffle, 120.0);
        face(h, h + 12.0, 3.0, White, 124.0);
        face(-40.0, h0, -18.0, Panels, 146.0);
        for x in [[-w / 2.0 - 5.0, -w / 2.0 + 6.0], [w / 2.0 - 6.0, w / 2.0 + 5.0]] {
            let look = Look { skin: Shards, tone: 120.0, lw: 0.75, ls: 200.0, ..USUAL };
            self.b.block(f, x, [-40.0, h + 18.0], [-dep, bend(0.0) + 5.0], look);
        }
        let e: Vec<V3> = (0..=N).map(|i| f.at(-w / 2.0 + w * i as f64 / N as f64, h + 12.0, bend(i as f64 / N as f64) + 1.4)).collect();
        self.hedge(&e, 5.0, 0.62);
        self.rail(&e);
        let mut x = -w / 2.0 + 14.0;
        while x < w / 2.0 {
            self.b.beam(f.at(x, -30.0, -8.0), f.at(x, h0, -5.0), 4.0, 4.0, Look { tone: 130.0, lw: 0.55, ..USUAL });
            x += 17.0;
        }
        for _ in 0..3 {
            let r = &self.r;
            let x = [r.range(-0.4, 0.2) * w, r.range(0.25, 0.4) * w];
            let y = [h, h + r.range(24.0, 70.0)];
            self.b.block(f, x, y, [-dep * 0.9, -dep * r.range(0.4, 0.6)], Look { skin: Floors, ..USUAL });
        }
    }
    /// Leaning fins with dark bays between, like the flank of a cathedral.
    fn buttress(&mut self, f: &Frame, w: f64, dep: f64, h: f64) {
        let r = &self.r;
        let n = round(w / r.range(24.0, 36.0)).max(3.0);
        let (s, t, o) = (w / n, r.range(6.0, 10.0), r.range(14.0, 30.0));
        let look = Look { skin: r.pick(&[Windows, Louvre, Floors, Panels]), tone: 146.0, ..USUAL };
        self.b.block(f, [-w / 2.0, w / 2.0], [-40.0, h - 8.0], [-dep, -o * 0.7], look);
        for i in 0..=n as i32 {
            let x = -w / 2.0 + i as f64 * s;
            let front = [[o * 0.6, -40.0], [o * 0.45, h * 0.42], [o * 0.1, h * 0.8]];
            let prof = [[-o * 0.8, -40.0], front[0], front[1], front[2], [-o * 0.35, h + 6.0], [-o * 0.8, h + 6.0]];
            let look = Look { skin: Shards, ends: Some(Panels), tone: 116.0, lw: 0.75, ls: 160.0, ..USUAL };
            self.b.extrude(f, &prof, x - t / 2.0, x + t / 2.0, look);
        }
        let mut y = self.r.range(80.0, 130.0);
        while y < h - 30.0 {
            let t = self.r.range(5.0, 10.0);
            let z = [-o * 0.75, -o * self.r.range(0.1, 0.35).min(0.2 + 1.0 / o)]; // people stand on it
            self.b.block(f, [-w / 2.0, w / 2.0], [y, y + t], z, Look { skin: White, tone: 126.0, lw: 0.55, ..USUAL });
            if self.r.chance(0.6) {
                self.line_up(&[f.at(-w / 2.0, y + t, -o * 0.2), f.at(w / 2.0, y + t, -o * 0.2)], 0.35, -1.6);
            }
            y += self.r.range(48.0, 104.0);
        }
        let look = Look { skin: Panels, base: Some(Under), tone: 124.0, lw: 0.8, ls: 200.0, ..USUAL };
        self.b.block(f, [-w / 2.0 - 6.0, w / 2.0 + 6.0], [h, h + self.r.range(14.0, 26.0)], [-dep, o * 0.35], look);
        for i in 0..n as i32 {
            if self.r.chance(0.35) {
                let y = self.r.range(140.0, h * 0.8);
                self.pipes(f, -w / 2.0 + (i as f64 + 0.4) * s, -o * 0.45, 20.0, y, self.r.int(1, 3));
            }
        }
    }
    /// Stepped gardens.
    fn terraces(&mut self, f: &Frame, w: f64, dep: f64, h: f64) {
        let n = self.r.int(5, 8);
        let (st, mut y0) = (dep * 0.62 / n as f64, -40.0);
        for i in 0..n {
            let y1 = h * ((i + 1) as f64 / n as f64).powf(0.9);
            let (a, z) = (w / 2.0 - i as f64 * w * 0.024, -i as f64 * st);
            let skin = self.r.pick(&[Floors, Windows, Panels, Shards]);
            let look = Look { skin, cap: Some(Paving), tone: 120.0, lw: 0.75, ls: 200.0, ..USUAL };
            self.b.block(f, [-a, a], [y0, y1], [-dep, z], look);
            let look = Look { skin: White, cap: Some(White), lw: 0.65, ls: 100.0, ..USUAL };
            self.b.block(f, [-a - 1.0, a + 1.0], [y1, y1 + 1.6], [z - 1.8, z + 1.0], look);
            let size = self.r.range(4.0, 7.0);
            self.hedge(&[f.at(-a, y1 + 1.0, z - 1.2), f.at(a, y1 + 1.0, z - 1.2)], size, 0.62);
            self.scatter(f, [-a, a], [z - st * 0.8, z - 4.0], y1, 8);
            for _ in 0..4 {
                if self.r.chance(0.7) {
                    let p = f.at(self.r.range(-a, a), y1, z - st * self.r.range(0.35, 0.8));
                    self.tree(p, self.r.range(8.0, 15.0));
                }
            }
            y0 = y1;
        }
        let y = [y0, y0 + self.r.range(60.0, 200.0)];
        self.b.block(f, [-w * 0.2, w * 0.24], y, [-dep, -dep * 0.66], Look { skin: Ribs, lw: 0.7, ..USUAL });
    }
    /// Two columns carrying a head.
    fn twins(&mut self, f: &Frame, w: f64, dep: f64, h: f64) {
        let y = [-40.0, h * self.r.range(0.8, 1.05)];
        let look = Look { skin: self.r.pick(&[Shards, Panels]), tone: 126.0, lw: 0.8, ls: 260.0, ..USUAL };
        self.b.block(f, [-w / 2.0, w / 2.0], y, [-dep, -46.0], look);
        let (q, x) = (self.r.range(9.0, 13.0), w * 0.2 + 4.0);
        let (hy, z) = (clamp(h * self.r.range(0.42, 0.62), 240.0, 620.0), -16.0);
        for s in [-1.0, 1.0] {
            let (mut prof, mut y) = (vec![[q * 1.5, -40.0], [q * 1.5, 30.0], [q, 40.0]], 90.0);
            while y < hy - 60.0 {
                prof.extend([[q, y], [q * 1.12, y + 1.5], [q * 1.12, y + 5.0], [q, y + 6.5]]);
                y += self.r.range(40.0, 110.0);
            }
            prof.extend([[q, hy - 34.0], [q * 1.7, hy - 8.0]]);
            let look = Look { skin: Ribs, tone: 118.0, ls: 26.0, ..USUAL };
            self.b.lathe(&f.sub(s * x, 0.0, z, 0.0), &prof, [0.0, TAU], 24, look);
        }
        const M: usize = 28;
        let (rx, rz) = (w * 0.42, 30.0);
        let soft = |v: f64| v.signum() * v.abs().powf(0.62);
        let outline: Vec<P2> = (0..=M)
            .map(|i| {
                let a = i as f64 / M as f64 * TAU;
                [soft(a.cos()) * rx, z - 4.0 + soft(a.sin()) * rz]
            })
            .collect();
        let out = |p: &P2, k: f64, y: f64| f.at(p[0] * k, hy + y, (p[1] - z + 4.0) * k + z - 4.0);
        let ring = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.3], [1.03, 1.3], [1.03, -4.0], [0.9, -9.0], [0.6, -20.0]];
        let g: Vec<V3> = outline.iter().flat_map(|p| ring.map(|k| out(p, k[0], k[1]))).collect();
        let lines = |k: usize| match k {
            0 => None,
            3 => ink(0.9, 120.0),
            4 => ink(0.7, 40.0),
            1 | 2 => ink(0.4, 5.0),
            _ => ink(0.5, 24.0),
        };
        let types = &[Paving, White, White, White, Plain, Hull];
        self.b.grid(&g, M + 1, ring.len(), Look { closed_i: true, types, edge: true, line_k: Some(&lines), ..USUAL });
        let e: Vec<V3> = outline.iter().map(|p| out(p, 0.98, 0.0)).collect();
        self.rail(&e);
        self.line_up(&e, 0.8, 1.0);
        self.scatter(f, [-rx * 0.8, rx * 0.8], [z - 20.0, z + 14.0], hy, 26);
        let mut y = self.r.range(110.0, 160.0);
        while y < hy - 60.0 {
            let out = self.r.range(10.0, 16.0);
            self.ledge(f, [-x, x], y, z - 4.0, out, 0.5);
            y += self.r.range(70.0, 120.0);
        }
    }
    /// A slim shaft with a heavy head.
    fn cantilever(&mut self, f: &Frame, w: f64, dep: f64, h: f64) {
        let (s, h0, o) = (w * self.r.range(0.3, 0.38), h * self.r.range(0.42, 0.6), self.r.range(22.0, 52.0));
        let look = Look { skin: Panels, tone: 130.0, lw: 0.8, ls: 260.0, ..USUAL };
        self.b.block(f, [-s, s], [-40.0, h0 + 10.0], [-dep, -6.0], look);
        self.strips(f, s * 2.0, [0.0, h0], -6.0, 4, 1.0, true);
        let front = [[-10.0, h0 - 24.0], [o, h0 + o * 0.8], [o, h - 16.0]];
        let prof = [[-dep, h0 - 24.0], front[0], front[1], front[2], [o - 16.0, h], [-dep, h]];
        let look = Look { skin: Panels, slope: Under, ends: Some(Panels), tone: 124.0, lw: 0.9, ls: 400.0, ..USUAL };
        self.b.extrude(f, &prof, -w / 2.0, w / 2.0, look);
        let n = clamp(round(w * 0.96 / 24.0), 3.0, 8.0) as usize;
        self.strips(f, w * 0.96, [h0 + o * 0.8 + 8.0, h - 22.0], o, n, 0.8, true);
        for _ in 0..9 {
            let (x, t) = (self.r.range(-0.45, 0.45) * w, self.r.range(0.1, 0.9));
            let p = f.at(x, h0 - 24.0 + (o * 0.8 + 24.0) * t, -10.0 + (o + 10.0) * t);
            self.dangle(p, self.r.range(8.0, 60.0));
        }
        for _ in 0..2 {
            let (x, z) = (self.r.range(-0.3, 0.3) * w, self.r.range(-18.0, 4.0));
            self.plant(f, x, h0 - 20.0, z, self.r.range(10.0, 18.0));
        }
        for k in [-1.0, 1.0] {
            let prof = [[-8.0, h0 - 120.0], [-2.0, h0 - 120.0], [o * 0.7, h0 + o * 0.5], [-8.0, h0 + o * 0.5]];
            let look = Look { tone: 122.0, lw: 0.65, ..USUAL };
            self.b.extrude(&f.sub(k * s * 0.7, 0.0, 0.0, 0.0), &prof, -2.4, 2.4, look);
        }
        self.mast(f, [0.0, h, -dep * 0.3], self.r.range(50.0, 140.0));
        self.collar(f, w, dep, h - 40.0, o + 6.0, 5.0);
    }

    /// A few shafts, bays and roof boxes give a distant tower its scale.
    fn dress(&mut self, f: &Frame, a: f64, b: f64, [y0, h]: P2, o: Look, n: i32) {
        for _ in 0..n {
            let (r, s) = (&self.r, self.r.int(0, 3));
            let (hw, hd) = if s % 2 > 0 { (b, a) } else { (a, b) };
            let (x, w) = (r.range(-0.8, 0.4) * hw, r.range(0.14, 0.6) * hw);
            let y = lerp(y0, h, r.range(0.0, 0.55));
            let t = lerp(y, h, r.range(0.25, 1.0));
            let z = [hd - 2.0, hd + r.range(2.0, 10.0)];
            let skin = r.pick(&[Louvre, Panels, Windows, Ribs, Floors, Waffle]);
            let look = Look { skin, tone: 118.0 + r.next() * 30.0, lw: 0.55, ls: 160.0, ..o };
            self.b.block(&f.sub(0.0, 0.0, 0.0, s as f64 * PI / 2.0), [x, (x + w).min(hw * 0.96)], [y, t], z, look);
        }
        for _ in 0..self.r.int(1, 3) {
            let r = &self.r;
            let (x, z) = (r.range(-0.7, 0.3) * a, r.range(-0.7, 0.3) * b);
            let xs = [x, x + r.range(0.2, 0.6) * a];
            let ys = [h - 4.0, h + r.range(6.0, 34.0)];
            let zs = [z, z + r.range(0.2, 0.6) * b];
            let look = Look { skin: r.pick(&[Louvre, Panels, Windows]), tone: 134.0, lw: 0.55, ..o };
            self.b.block(f, xs, ys, zs, look);
        }
    }
    /// A tower standing further back: big shapes, few marks.
    fn back_tower(&mut self, x: f64, z: f64, yaw: f64, w: f64, d: f64, [y0, h]: P2) {
        self.b.at(x, z);
        let (f, k, a, b) = (&Frame::new([x, 0.0, z], yaw), self.r.next(), w / 2.0, d / 2.0);
        let skin = |r: &Rng| r.pick(&[Shards, Shards, Panels, Ribs, Floors, Windows]);
        let o = Look { cast: false, tone: 114.0 + self.r.next() * 22.0, lw: 0.7, ..USUAL };
        if k < 0.3 {
            // with two corners cut off
            let c = 1.0 - self.r.range(0.1, 0.34);
            let poly = [[-a, -b], [a * c, -b], [a, -b * c], [a, b], [-a * c, b], [-a, b * c]];
            self.b.prism_cut(f, &poly, y0, &|x, z| h + x * 0.35 - z * 0.2, Look { skin: skin(&self.r), ls: 500.0, ..o });
            if self.r.chance(0.5) {
                let look = Look { skin: skin(&self.r), ..o };
                self.b.block(f, [-a * 0.4, a * 0.4], [h * 0.95, h * 1.14], [-b * 0.5, b * 0.4], look);
            }
            let n = self.r.int(2, 5);
            self.dress(f, a, b, [y0, h * 0.96], o, n);
        } else if k < 0.62 {
            // in steps
            let (mut y, mut s, n) = (y0, 1.0, self.r.int(2, 4));
            for i in 0..n {
                let t = if i == n - 1 { h } else { lerp(y, h, self.r.range(0.35, 0.65)) };
                self.b.block(f, [-a * s, a * s], [y, t], [-b * s, b * s], Look { skin: skin(&self.r), ls: 400.0, ..o });
                if self.r.chance(0.5) {
                    let look = Look { skin: White, base: Some(Under), ls: 90.0, ..o };
                    self.b.block(f, [-a * s - 5.0, a * s + 5.0], [t - 9.0, t], [-b * s - 5.0, b * s + 5.0], look);
                }
                let m = self.r.int(1, 3);
                self.dress(f, a * s, b * s, [y, t], o, m);
                y = t;
                s *= self.r.range(0.62, 0.9);
            }
            self.mast(f, [0.0, h, 0.0], self.r.range(30.0, 160.0));
        } else if k < 0.8 {
            // round, with a belt
            let m = h * 0.5;
            let belt = [[a * 0.96, m], [a * 1.05, m + 4.0], [a * 1.05, m + 16.0], [a * 0.9, m + 20.0]];
            let prof = [[a, y0], belt[0], belt[1], belt[2], belt[3], [a * 0.84, h], [a * 0.6, h + 14.0], [0.0, h + 16.0]];
            self.b.lathe(f, &prof, [0.0, TAU], 20, Look { skin: self.r.pick(&[Ribs, Panels]), ls: 200.0, ..o });
        } else {
            // a wide head on a narrow foot
            let (h0, p, q) = (h * self.r.range(0.5, 0.7), a * 0.6, b * 0.6);
            self.b.block(f, [-p, p], [y0, h0], [-q, q], Look { skin: skin(&self.r), ls: 400.0, ..o });
            let look = Look { top: Some(&[[-a, -b], [a, -b], [a, b], [-a, b]]), skin: Under, ls: 200.0, ..o };
            self.b.prism(f, &[[-p, -q], [p, -q], [p, q], [-p, q]], h0, h0 + 34.0, look);
            self.b.block(f, [-a, a], [h0 + 34.0, h], [-b, b], Look { skin: skin(&self.r), ls: 400.0, ..o });
            let n = self.r.int(2, 5);
            self.dress(f, a, b, [h0 + 34.0, h], o, n);
        }
        if h > 500.0 && self.r.chance(0.5) {
            let y = self.r.range(0.3, 0.7) * h;
            let ys = [y, y + self.r.range(8.0, 22.0)];
            let look = Look { skin: self.r.pick(&[White, Windows]), base: Some(Under), ls: 80.0, ..o };
            self.b.block(f, [-a - 7.0, a + 7.0], ys, [-b - 7.0, b + 7.0], look);
        }
    }

    /// Both walls of the canyon, block after block.
    fn walls(&mut self) {
        use Kind::*;
        /// Where they must stand tall enough to carry something: how far along, half how long.
        const TALL: [P2; 3] = [[FALLS_Z, 60.0], [HANGING_Z, 70.0], [150.0, 40.0]];
        for (si, side) in [-1.0, 1.0].into_iter().enumerate() {
            let (mut z, mut last, mut tall) = (0.0, None, false);
            while z < P - 1.0 {
                let mut w = self.r.range(92.0, 215.0);
                if P - z - w < 90.0 {
                    w = P - z;
                }
                let special = side == STAIR_SIDE && z == STAIR_Z;
                if special {
                    w = STAIR_W;
                } else if side == STAIR_SIDE && z < STAIR_Z && z + w > STAIR_Z - 70.0 {
                    w = STAIR_Z - z;
                }
                let zc = z + w / 2.0;
                tall = !tall || self.r.chance(0.28) || TALL.iter().any(|q| apart(zc, q[0]).abs() < q[1] + w / 2.0);
                if special {
                    let f = wall(zc, side, 4.0);
                    self.b.at(f.o[0], f.o[2]);
                    self.raise(Stair, &f, w, 200.0, 470.0);
                    self.blocks[si].push(Block { z0: z, z1: z + w, zc, w, h: 300.0, f, kind: Stair, side, back: 4.0 });
                    z += w;
                    tall = false;
                    continue;
                }
                let h = if tall { self.r.range(560.0, 1180.0) } else { self.r.range(270.0, 470.0) };
                let kind = loop {
                    let kind = self.r.pick(if tall {
                        &[Monolith, Kitbash, Drum, Waffle, Buttress, Twins, Cantilever]
                    } else {
                        &[Waffle, Terraces, Buttress, Waffle, Monolith, Kitbash, Drum]
                    });
                    if Some(kind) != last {
                        break kind;
                    }
                };
                last = Some(kind);
                let back = if tall { self.r.range(-6.0, 16.0) } else { self.r.range(6.0, 40.0) };
                let (dep, f) = (self.r.range(110.0, 170.0), wall(zc, side, back));
                self.b.at(f.o[0], f.o[2]);
                self.b.face_yaw = Some(f.yaw);
                self.raise(kind, &f, w * 0.985, dep, h);
                self.b.face_yaw = None;
                self.blocks[si].push(Block { z0: z, z1: z + w, zc, w, h, f, kind, side, back });
                z += w;
                // a second rank rises behind
                let r = &self.r;
                let g = f.sub(r.range(-0.2, 0.2) * w, 0.0, -dep - r.range(70.0, 110.0), 0.0);
                let (w, d) = (r.range(80.0, 130.0), r.range(80.0, 130.0));
                let h = if h < 480.0 { r.range(620.0, 1300.0) } else { r.range(300.0, 900.0) };
                let yaw = f.yaw + r.range(-0.1, 0.1);
                self.back_tower(g.o[0], g.o[2], yaw, w, d, [40.0, h]);
            }
        }
    }
    /// The block of a wall (0 left, 1 right) that stands at z.
    pub fn block_at(&self, z: f64, si: usize) -> &Block {
        let z = wrap(z, P);
        self.blocks[si].iter().find(|b| z >= b.z0 && z < b.z1).unwrap_or(&self.blocks[si][0])
    }

    /// The rest of the city, in districts that swell and thin out.
    fn districts(&mut self) {
        const N: i32 = 22;
        let cell = P / N as f64;
        for i in 0..N {
            for j in 0..N {
                let r = &self.r;
                let x = (i as f64 + 0.5 + r.range(-0.2, 0.2)) * cell;
                let z = (j as f64 + 0.5 + r.range(-0.2, 0.2)) * cell;
                if apart(x, gx(z)).abs() - gw(z) * hypot([1.0, dgx(z)]) < 330.0 {
                    continue;
                }
                let dense = pnoise(x / 512.0, z / 512.0, 8, 5);
                let h = 220.0 + 1150.0 * dense.powf(1.6) * r.range(0.5, 1.25) + if r.chance(0.05) { 700.0 } else { 0.0 };
                let yaw = round(r.next() * 3.0) * PI / 2.0 + (pnoise(x / 1024.0, z / 1024.0, 4, 9) - 0.5) * 0.8;
                let (w, d) = (r.range(62.0, 128.0), r.range(62.0, 128.0));
                self.back_tower(x, z, yaw, w, d, [60.0, h]);
                if self.r.chance(0.8) {
                    for _ in 0..3 {
                        let r = &self.r;
                        let (a, b) = (r.range(-90.0, 60.0), r.range(-90.0, 60.0));
                        let xs = [a, a + r.range(24.0, 58.0)];
                        let ys = [60.0, r.range(130.0, 250.0)];
                        let zs = [b, b + r.range(24.0, 58.0)];
                        let look = Look { skin: r.pick(&[Windows, Panels, Floors]), cast: false, lw: 0.5, ..USUAL };
                        self.b.block(&Frame::new([x, 0.0, z], yaw), xs, ys, zs, look);
                    }
                }
                if self.r.chance(0.5) {
                    let y = self.r.range(200.0, 520.0);
                    let f = Frame::new([x, y, z], if self.r.chance(0.5) { 0.0 } else { PI / 2.0 });
                    let look = Look { skin: White, base: Some(Under), cast: false, ls: 60.0, ..USUAL };
                    self.b.block(&f, [0.0, cell], [0.0, self.r.range(6.0, 12.0)], [-7.0, 7.0], look);
                    let look = Look { skin: Windows, lw: 0.5, ls: 1e9, ..look };
                    self.b.block(&f, [0.0, cell], [-9.0, 0.0], [-5.0, 5.0], look);
                }
            }
        }
    }

    /* ---------------- decks ---------------- */

    /// Sweeps a section along a deck in n pieces; sec(s) gives its outline as [across, up].
    pub fn sweep(&mut self, deck: Deck, n: usize, sec: &dyn Fn(f64) -> Vec<P2>, o: Look) -> Deck {
        let (mut pts, mut nk) = (vec![], 0);
        for i in 0..=n {
            let s = i as f64 / n as f64;
            let (c, q, sec) = (deck.mid(s), deck.across(s), sec(s));
            nk = sec.len();
            pts.extend(sec.iter().map(|p| [c[0] + q[0] * p[0], c[1] + p[1], c[2] + q[2] * p[0]]));
        }
        self.b.grid(&pts, n + 1, nk, o);
        deck
    }
    /// A road that ends in mid-air at s, so wide and deep, needs a wall there.
    pub fn seal(&mut self, d: &Deck, s: f64, hw: f64, deep: f64) {
        self.seals.push((d.frame(s, 0.0, 0.0), hw, deep));
    }
    fn close_roads(&mut self) {
        for (f, hw, deep) in std::mem::take(&mut self.seals) {
            self.b.at(f.o[0], f.o[2]);
            let half = [[-hw, 0.0], [-hw, -1.7], [-hw * 0.74, -1.7 - (deep - 1.7) * 0.72], [-hw / 2.0, -deep]];
            let prof: Vec<P2> = half.into_iter().chain(half.into_iter().rev().map(|p| [-p[0], p[1]])).collect();
            let look = Look { skin: White, slope: Plain, ends: Some(White), lw: 0.75, ..USUAL };
            self.b.extrude(&f, &prof, -0.3, 0.3, look);
        }
    }
    /// Rails, people, lamps, plants and things that hang below.
    pub fn furnish(&mut self, d: &Deck, hw: f64, o: Life) {
        for s in [-1.0, 1.0] {
            let e = d.edge(s * (hw - 0.45), 0.0, 40);
            let top: Vec<V3> = e.iter().map(|p| [p[0], p[1] + 0.9, p[2]]).collect();
            self.b.rail(&top, 0.7, 2.6, 0.5);
            self.line_up(&e, o.crowd, s * 1.1);
            if o.green > 0.0 && self.r.chance(o.green) {
                let size = self.r.range(3.0, 5.4);
                self.hedge(&d.edge(s * (hw - 1.6), 0.4, 24), size, 0.62);
            }
        }
        for _ in 0..(d.len * hw * 0.011 * o.crowd * 2.0).ceil() as usize {
            let s = self.r.range(0.03, 0.97);
            let p = d.at(s, self.r.range(-0.8, 0.8) * hw, 0.0);
            let (dir, room) = d.stroll(s);
            for _ in 0..self.r.int(1, 3) {
                let p = [p[0] + self.r.range(-1.0, 1.0), p[1], p[2] + self.r.range(-1.0, 1.0)];
                let (turn, climb) = if self.r.chance(0.5) { (PI, -room.climb) } else { (0.0, room.climb) };
                self.someone_in(p, dir + turn, 0.7, Room { climb, ..room });
            }
        }
        if o.lamps {
            let mut s = 0.06;
            while s < 0.96 {
                let side = if round(s * 100.0) % 2.0 > 0.0 { 1.0 } else { -1.0 };
                self.lamp(d.at(s, (hw - 1.4) * side, 0.0), 7.0);
                s += 26.0 / d.len;
            }
        }
        for _ in 0..round(d.len / 46.0 * o.junk * 3.0) as i32 {
            let p = d.at(self.r.range(0.05, 0.95), self.r.sign() * hw * self.r.range(0.4, 0.96), -2.5);
            self.dangle(p, self.r.range(3.0, 26.0));
        }
        for _ in 0..2 {
            if self.r.chance(o.junk) {
                let s = self.r.range(0.12, 0.88);
                let f = d.frame(s, self.r.range(-0.3, 0.3) * hw, 0.0);
                self.plant(&f, 0.0, -(o.depth)(s) + 1.0, 0.0, self.r.range(6.0, 12.0));
            }
        }
    }
    /// Where a deck at z and that height meets the two walls, the far end so much further along.
    pub fn ends(&self, z: f64, y: f64, skew: f64) -> [V3; 2] {
        [(-1.0, -skew, 0), (1.0, skew, 1)].map(|(side, skew, si)| {
            let z = z + skew / 2.0;
            let f = wall(z, side, self.block_at(z, si).back + 14.0);
            [f.o[0], y, f.o[2]]
        })
    }

    /// Chooses crossings so that they stack, but never block the way through.
    fn crossings(&mut self) {
        use Crossing::*;
        /// Parts of the canyon that ordinary bridges must leave alone: where, half how long, from height, to height.
        const CLEAR: [[f64; 4]; 7] = [
            [GATE_Z, 74.0, 0.0, 3000.0],
            [1300.0, 130.0, 176.0, 470.0],
            [FALLS_Z, 78.0, 0.0, 3000.0],
            [HANGING_Z, 96.0, 350.0, 3000.0],
            [540.0, 430.0, 560.0, 3000.0],
            [TERMINUS_MIDDLE, 120.0, 180.0, 268.0],
            [3790.0, 60.0, 0.0, 200.0],
        ];
        const ORDER: [Crossing; 18] =
            [Haunch, Thin, Twin, Curve, Truss, Haunch, Pier, Lived, Thin, Arch, Curve, Tube, Haunch, Pier, Thin, Twin, Lived, Curve];
        let (mut z, mut order, mut recent) = (30.0, ORDER.iter().cycle(), Vec::<P2>::new());
        while z < P - 40.0 {
            let kind = *order.next().unwrap();
            let (cap, wy) = (self.block_at(z, 0).h.min(self.block_at(z, 1).h) - 24.0, way_y(z));
            // the room it needs from its neighbours, and how far it hangs down
            let (need, hang) = match kind {
                Lived => (58.0, 44.0),
                Twin => (40.0, 22.0),
                Arch => (40.0, 6.0),
                _ => (26.0, 6.0),
            };
            let fits = |y: f64| {
                y < cap
                    && y > 118.0
                    && CLEAR.iter().all(|k| apart(z, k[0]).abs() > k[1] || y < k[2] || y > k[3])
                    && (if y > wy { y - hang > wy + 34.0 } else { y < wy - 34.0 })
                    && recent.iter().all(|q| z - q[0] > 190.0 || (y - q[1]).abs() > need)
            };
            let r = &self.r;
            let height = || if r.chance(0.5) { r.range(wy + 46.0, cap.min(wy + 330.0)) } else { r.range(128.0, wy - 40.0) };
            if let Some(y) = (0..40).map(|_| height()).find(|y| fits(*y)) {
                recent.push([z, y]);
                let deck = self.cross(kind, z, y);
                for _ in 0..2 {
                    if self.r.chance(0.5) {
                        let p = deck.mid(self.r.range(0.15, 0.85));
                        let h = self.r.range(180.0, 620.0);
                        let top = [p[0] + self.r.range(-4.0, 4.0), p[1] + h, p[2]];
                        self.b.line([p[0], p[1] + 1.0, p[2]], top, self.r.range(0.35, 0.6), 60.0, line::CABLE);
                    }
                }
            }
            z += self.r.range(44.0, 104.0);
        }
    }
    fn cross(&mut self, kind: Crossing, z: f64, y: f64) -> Deck {
        self.b.at(gx(z), z);
        match kind {
            Crossing::Haunch => self.haunch(z, y),
            Crossing::Thin => self.thin(z, y),
            Crossing::Twin => self.twin(z, y),
            Crossing::Curve => self.curve(z, y),
            Crossing::Truss => self.truss(z, y),
            Crossing::Pier => self.pier(z, y),
            Crossing::Lived => self.lived(z, y),
            Crossing::Arch => self.arch(z, y),
            Crossing::Tube => self.tube(z, y),
        }
    }
    /// Thick where it meets the walls.
    fn haunch(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, self.r.range(-40.0, 40.0));
        let (hw, e) = (self.r.range(11.0, 17.0), self.r.range(24.0, 46.0));
        let d = |s: f64| 4.2 + e * (2.0 * s - 1.0).abs().powf(2.6);
        let belly = self.r.range(0.35, 0.7);
        let deck = self.sweep(Deck::new(a, b), 34, &road(hw, &d, belly), paved(90.0));
        let crowd = self.r.range(0.3, 0.8);
        self.furnish(&deck, hw, Life { crowd, green: 0.6, depth: &d, ..LIVELY });
        deck
    }
    /// A footbridge, perhaps hung from cables.
    fn thin(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, self.r.range(-90.0, 90.0));
        let hw = self.r.range(3.4, 6.0);
        let d = |s: f64| 2.6 + 9.0 * (2.0 * s - 1.0).abs().powi(5);
        let c = self.r.range(2.0, 9.0);
        let deck = Deck::new(a, b).arc(move |s| c * 4.0 * s * (1.0 - s));
        let deck = self.sweep(deck, 26, &road(hw, &d, 0.6), paved(46.0));
        let crowd = self.r.range(0.2, 0.5);
        self.furnish(&deck, hw, Life { crowd, lamps: false, junk: 0.35, depth: &d, ..LIVELY });
        if self.r.chance(0.6) {
            for s in [0.18, 0.34, 0.66, 0.82] {
                for q in [-1.0, 1.0] {
                    let e = if s < 0.5 { a } else { b };
                    self.b.line(deck.at(s, q * hw, 1.0), [e[0], e[1] + 120.0, e[2]], 0.5, 22.0, line::CABLE);
                }
            }
        }
        deck
    }
    /// Two roads, one above the other.
    fn twin(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, self.r.range(-60.0, 60.0));
        let (hw, g) = (self.r.range(8.0, 11.0), self.r.range(14.0, 18.0));
        let d = |s: f64| 3.4 + 12.0 * (2.0 * s - 1.0).abs().powi(6);
        let upper = self.sweep(Deck::new(a, b), 22, &road(hw, &|_| 3.6, 0.8), paved(80.0));
        let below = Deck::new([a[0], a[1] - g, a[2]], [b[0], b[1] - g, b[2]]);
        let lower = self.sweep(below, 22, &road(hw, &d, 0.8), paved(80.0));
        let n = round(upper.len / 27.0);
        let q = upper.across(0.5);
        for i in 1..n as i32 {
            for s in [-1.0, 1.0] {
                let (c, mut pts) = (upper.at(i as f64 / n, s * hw * 0.62, 0.0), vec![]);
                for k in 0..=6 {
                    let v = k as f64 / 6.0;
                    let (w, y) = (1.5 + 2.6 * (2.0 * v - 1.0).abs().powf(2.4), y - g + v * (g - 3.6));
                    pts.extend(
                        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]]
                            .map(|m| [c[0] - q[2] * m[0] * w + q[0] * m[1] * 1.4, y, c[2] + q[0] * m[0] * w + q[2] * m[1] * 1.4]),
                    );
                }
                let look = Look { closed_k: true, tone: 126.0, swap: true, line_k: Some(&|_| ink(0.6, 14.0)), ..USUAL };
                self.b.grid(&pts, 7, 5, look);
            }
        }
        self.furnish(&upper, hw, Life { crowd: 0.3, junk: 0.0, ..LIVELY });
        self.furnish(&lower, hw, Life { crowd: 0.55, lamps: false, depth: &d, ..LIVELY });
        upper
    }
    fn truss(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, self.r.range(-50.0, 50.0));
        let (hw, h) = (self.r.range(5.0, 8.0), self.r.range(9.0, 14.0));
        let deck = self.sweep(Deck::new(a, b), 12, &road(hw, &|_| 2.2, 0.8), paved(60.0));
        let n = round(deck.len / 15.0);
        let bar = |lw: f64| Look { lw, ..USUAL };
        for s in [-1.0, 1.0] {
            for i in 0..n as i32 {
                let top = |i: i32| deck.at(i as f64 / n, s * hw, -2.0);
                let low = |i: i32| deck.at(i as f64 / n, s * hw * 0.8, -h);
                let (p, q, p2, q2) = (top(i), top(i + 1), low(i), low(i + 1));
                self.b.beam(p2, q2, 1.1, 1.1, bar(0.55));
                let (from, to) = if i % 2 > 0 { (p, q2) } else { (p2, q) };
                self.b.beam(from, to, 0.8, 0.8, bar(0.5));
                self.b.beam(p, p2, 0.7, 0.7, bar(0.45));
            }
        }
        self.furnish(&deck, hw, Life { crowd: 0.45, junk: 0.4, depth: &|_| 3.0, ..LIVELY });
        deck
    }
    fn arch(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, 0.0);
        let (hw, rise) = (self.r.range(7.0, 11.0), self.r.range(60.0, 100.0));
        let deck = self.sweep(Deck::new(a, b), 16, &road(hw, &|_| 3.0, 0.8), paved(80.0));
        let f = |s: f64| -4.0 - rise * (2.0 * s - 1.0).powi(2);
        for s in [-1.0, 1.0] {
            let (q, mut pts) = (hw * 0.62 * s, vec![]);
            for i in 0..=28 {
                let u = 0.03 + 0.94 * i as f64 / 28.0;
                let bar = [[-2.0, 0.0], [2.0, 0.0], [2.0, -5.0], [-2.0, -5.0], [-2.0, 0.0]];
                pts.extend(bar.map(|m| deck.at(u, q + m[0], f(u) + m[1])));
            }
            let lines = |k: usize| if k < 4 { ink(0.7, 50.0) } else { None };
            self.b.grid(&pts, 29, 5, Look { closed_k: true, tone: 122.0, line_k: Some(&lines), ..USUAL });
            let n = round(deck.len / 13.0);
            for i in 1..n as i32 {
                let u = i as f64 / n;
                if f(u) < -9.0 {
                    self.b.beam(deck.at(u, q, f(u)), deck.at(u, q, -2.0), 1.5, 1.5, Look { lw: 0.5, ..USUAL });
                }
            }
        }
        self.furnish(&deck, hw, Life { crowd: 0.5, green: 0.3, junk: 0.3, depth: &|_| 3.0, ..LIVELY });
        deck
    }
    fn curve(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, self.r.range(-120.0, 120.0));
        let (hw, swerve) = (self.r.range(9.0, 14.0), self.r.range(26.0, 60.0) * self.r.sign());
        let d = |s: f64| 5.0 + 9.0 * (2.0 * s - 1.0).abs().powi(3);
        let turn = if self.r.chance(0.5) { PI } else { TAU };
        let deck = Deck::new(a, b).bow(move |s| swerve * (turn * s).sin());
        let deck = self.sweep(deck, 46, &road(hw, &d, 0.3), paved(90.0));
        self.furnish(&deck, hw, Life { crowd: 0.65, green: 0.7, depth: &d, ..LIVELY });
        deck
    }
    fn tube(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, self.r.range(-70.0, 70.0));
        let q = self.r.range(4.5, 7.0);
        let pts: Vec<V3> = (0..=26).map(|i| mix(a, b, i as f64 / 26.0)).collect();
        self.b.pipe(&pts, q, 14, false, Look { skin: Glass, tone: 120.0, size: 60.0, ..USUAL });
        let t = norm(sub(b, a));
        for i in 1..14 {
            let p = mix(a, b, i as f64 / 14.0);
            self.b.pipe(&[mad(p, t, -0.8), mad(p, t, 0.8)], q * 1.1, 14, false, Look { skin: White, size: 9.0, ..USUAL });
        }
        for _ in 0..5 {
            let p = add(mix(a, b, self.r.range(0.1, 0.9)), [0.0, -q, 0.0]);
            self.dangle(p, self.r.range(5.0, 30.0));
        }
        Deck::new(a, b)
    }
    /// Stops in mid-air, with a canopy at its tip.
    fn pier(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, self.r.range(-30.0, 30.0));
        let (a, b) = if self.r.chance(0.5) { (a, b) } else { (b, a) };
        let tip = mix(a, b, self.r.range(0.42, 0.68));
        let hw = self.r.range(9.0, 13.0);
        let d = |s: f64| 2.4 + 26.0 * (1.0 - s).powf(2.2);
        let deck = self.sweep(Deck::new(a, tip), 20, &road(hw, &d, 0.5), paved(80.0));
        self.furnish(&deck, hw, Life { crowd: 0.7, depth: &d, junk: 0.8, ..LIVELY });
        self.seal(&deck, 1.0, hw, d(1.0));
        let (f, l) = (deck.frame(0.84, 0.0, 0.0), deck.len * 0.14);
        let look = Look { skin: White, base: Some(Under), lw: 0.75, ls: 80.0, ..USUAL };
        self.b.block(&f, [-l, l], [7.0, 8.2], [-hw * 0.9, hw * 0.9], look);
        let mut x = -l + 3.0;
        while x < l {
            for s in [-1.0, 1.0] {
                self.b.line(f.at(x, 0.0, s * hw * 0.6), f.at(x, 7.0, s * hw * 0.6), 0.7, 12.0, line::POLY);
            }
            x += 7.0;
        }
        self.b.block(&f, [l - 1.0, l], [0.0, 7.0], [-hw * 0.9, hw * 0.9], Look { skin: Glass, lw: 0.4, ..USUAL });
        for s in [-1.0, 1.0] {
            for u in [0.5, 0.75, 1.0] {
                self.b.line(deck.at(u, s * hw, 1.0), [a[0], a[1] + 130.0, a[2]], 0.5, 26.0, line::CABLE);
            }
        }
        deck
    }
    /// A building that happens to be a bridge.
    fn lived(&mut self, z: f64, y: f64) -> Deck {
        let [a, b] = self.ends(z, y, 0.0);
        let (hw, h) = (self.r.range(15.0, 20.0), self.r.range(26.0, 44.0));
        let d = |s: f64| h + 22.0 * (2.0 * s - 1.0).abs().powi(3);
        let lines = |k: usize| match k {
            2 | 11 => ink(0.9, 160.0),
            3 | 10 => ink(0.7, 60.0),
            5 | 8 => ink(0.7, 70.0),
            6 | 7 => ink(0.6, 50.0),
            1 | 12 => ink(0.4, 4.0),
            _ => None,
        };
        let sec = |s: f64| inhabited(hw, h - 6.0, d(s), [1.5, -3.0, -3.4], 0.7);
        let look = Look { types: &INHABITED, size: 120.0, line_k: Some(&lines), ..USUAL };
        let deck = self.sweep(Deck::new(a, b), 24, &sec, look);
        self.furnish(&deck, hw, Life { crowd: 0.7, green: 1.0, depth: &d, ..LIVELY });
        for _ in 0..6 {
            let r = &self.r;
            let s = r.range(0.12, 0.88);
            let f = deck.frame(s, r.range(-0.4, 0.4) * hw, 0.0);
            let w = r.range(8.0, 20.0);
            let y = [0.0, r.range(7.0, 22.0)];
            self.b.block(&f, [-w / 2.0, w / 2.0], y, [-5.0, 5.0], Look { skin: r.pick(&[Windows, Glass, Floors]), ..USUAL });
        }
        for _ in 0..7 {
            let p = deck.at(self.r.range(0.05, 0.95), self.r.range(-0.6, 0.6) * hw, 0.0);
            self.tree(p, self.r.range(6.0, 11.0));
        }
        deck
    }

    /* ---------------- terraces like ships' hulls ---------------- */

    fn hulls(&mut self) {
        for b in self.blocks.concat() {
            let plain = !matches!(b.kind, Kind::Drum | Kind::Cantilever | Kind::Stair);
            let taken = apart(b.zc, GATE_Z).abs() < 110.0 || (b.side > 0.0 && apart(b.zc, 1290.0).abs() < 260.0);
            if self.r.next() > 0.6 || !plain || taken {
                continue;
            }
            let q = (b.w * 0.42).min(self.r.range(28.0, 58.0));
            let mut y = self.r.range(150.0, (b.h - 40.0).min(520.0));
            let way = way_y(b.zc);
            if (y - way).abs() < 40.0 && gw(b.zc) - q < 70.0 {
                y += if y > way { 60.0 } else { -60.0 };
            }
            if y < 120.0 || y > b.h - 20.0 {
                continue;
            }
            self.b.at(b.f.o[0], b.f.o[2]);
            self.hull(&b.f, y, q);
        }
    }
    fn hull(&mut self, f: &Frame, y: f64, q: f64) {
        let g = &f.sub(0.0, y, 6.0, 0.0);
        let side = [[q, -2.4], [q * 0.93, -q * 0.13], [q * 0.72, -q * 0.32], [q * 0.44, -q * 0.52], [q * 0.2, -q * 0.78]];
        let mut prof = vec![[0.0, 0.0], [q - 0.9, 0.0], [q - 0.9, 1.2], [q, 1.2]];
        prof.extend(side);
        prof.push([q * 0.06, -q * 1.15]);
        let types = &[Paving, White, White, White, Hull, Hull, Hull, Hull, Hull];
        self.b.lathe(g, &prof, [-1.75, 1.75], 40, Look { types, ends: None, lw: 0.85, ls: 160.0, lead: 3, ..USUAL });
        for i in 1..12 {
            let a = -1.6 + 3.2 * i as f64 / 12.0;
            let rib = side.map(|p| g.at(a.sin() * p[0] * 1.004, p[1] - 0.2, a.cos() * p[0] * 1.004));
            self.b.poly(&rib, 0.6, 26.0, line::PLAIN);
        }
        let on = |a: f64, q: f64, y: f64| g.at(a.sin() * q, y, a.cos() * q);
        let e: Vec<V3> = (0..=36).map(|i| on(-1.6 + 3.2 * i as f64 / 36.0, q - 1.4, 0.0)).collect();
        self.b.rail(&e, 1.7, 2.1, 0.6);
        self.line_up(&e, 1.0, -1.2);
        self.line_up(&e, 0.6, -3.4);
        for _ in 0..(q * 1.2).ceil() as i32 {
            let (a, o) = (self.r.range(-1.4, 1.4), self.r.next().sqrt() * q * 0.85);
            for _ in 0..self.r.int(1, 4) {
                let r = &self.r;
                let p = g.at(a.sin() * o + r.range(-1.6, 1.6), 0.0, a.cos() * o + r.range(-1.6, 1.6));
                let reach = (q - 3.5 - o).min(4.0 + a.cos() * o);
                self.someone_in(p, self.r.next() * TAU, 0.6, Room { reach, ..ROOMY });
            }
        }
        for s in [-1.0, 1.0] {
            let x = s * q * 0.22;
            let look = Look { tone: 158.0, lw: 0.75, ..USUAL };
            self.b.block(g, [x - 3.4, x + 3.4], [0.0, 6.4], [q * 0.3, q * 0.3 + 5.0], look);
        }
        let look = Look { skin: White, cap: Some(Paving), lw: 0.5, ..USUAL };
        self.b.block(g, [-q * 0.5, q * 0.5], [0.0, 0.7], [q * 0.24, q * 0.52], look);
        for _ in 0..5 {
            if self.r.chance(0.75) {
                let p = g.at(self.r.range(-0.6, 0.6) * q, 0.0, self.r.range(0.08, 0.3) * q);
                self.tree(p, self.r.range(7.0, 13.0));
            }
        }
        for _ in 0..6 {
            let p = on(self.r.range(-1.4, 1.4), q * self.r.range(0.5, 0.9), -q * 0.24);
            self.dangle(p, self.r.range(6.0, 34.0));
        }
    }

    /* ---------------- islands ---------------- */

    fn island(&mut self, i: usize) {
        let ([z, k], n) = (ISLANDS[i], i as f64);
        let x = gx(z) + k * gw(z);
        let f = &Frame::new([x, 0.0, z], dgx(z).atan2(1.0) + 0.1);
        let (w, h) = ((58.0 + n * 7.0) / 2.0, [880.0, 1240.0, 990.0][i]);
        self.b.at(x, z);
        let look = Look { skin: Panels, tone: 134.0, lw: 0.9, ls: 500.0, ..USUAL };
        self.b.block(f, [-w, w], [-60.0, h], [-w, w], look);
        for q in 0..4 {
            let g = f.sub(0.0, 0.0, 0.0, q as f64 * PI / 2.0);
            self.b.face_yaw = Some(g.yaw);
            self.strips(&g, w * 2.0 * 1.02, [30.0, h], w, 4, 1.0, true);
        }
        self.b.face_yaw = None;
        let square = |q: f64| [[-q, -q], [q, -q], [q, q], [-q, q]];
        let mut y = 170.0;
        while y < h {
            let (o, t) = (self.r.range(7.0, 20.0), self.r.range(8.0, 22.0));
            let look = Look { top: Some(&square(w + o)), skin: Under, lw: 0.7, ls: 120.0, cap: None, ..USUAL };
            self.b.prism(f, &square(w), y - o, y, look);
            let skin = self.r.pick(&[Windows, Panels, White]);
            let look = Look { skin, cap: Some(Paving), lw: 0.75, ls: 140.0, ..USUAL };
            self.b.block(f, [-w - o, w + o], [y, y + t], [-w - o, w + o], look);
            let c = square(w + o - 0.6);
            let e = [c[0], c[1], c[2], c[3], c[0]].map(|p| f.at(p[0], y + t, p[1]));
            self.rail(&e);
            self.line_up(&e, 0.5, 1.3);
            y += self.r.range(120.0, 210.0);
        }
        for _ in 0..10 {
            let r = &self.r;
            let p = f.at(r.sign() * (w + 6.0), r.range(200.0, 700.0), r.range(-w, w));
            self.dangle(p, self.r.range(20.0, 90.0));
        }
        self.mast(f, [0.0, h, 0.0], 150.0);
        for (si, s) in [-1.0, 1.0].into_iter().enumerate() {
            let y = 190.0 + n * 46.0 + if s > 0.0 { 170.0 } else { 0.0 };
            if (y - way_y(z)).abs() < 40.0 {
                continue;
            }
            let e = wall(z, s, self.block_at(z, si).back + 12.0);
            let deck = Deck::new([x, y, z], [e.o[0], y, e.o[2]]);
            let deck = self.sweep(deck, 18, &road(8.0, &|_| 4.4, 0.6), paved(70.0));
            self.furnish(&deck, 8.0, Life { crowd: 0.7, ..LIVELY });
        }
    }

    /* ---------------- river and rock ---------------- */

    fn valley(&mut self) {
        const M: usize = 288;
        const WIDE: usize = 21;
        const ROWS: usize = 16;
        let st = 14.2222;
        for c in (0..M).step_by(ROWS) {
            let zc = (c + ROWS / 2) as f64 * st;
            self.b.at(gx(zc), zc);
            let point = |i: usize, j: usize| {
                let (z, way) = (i as f64 * st, if !j.is_multiple_of(2) { 1.0 } else { -1.0 });
                let sway = (pnoise(i as f64, j as f64, M as i32, 8) - 0.5) * 9.0 * way;
                let x = gx(z) + (j as f64 - WIDE as f64) * st + sway;
                [x, ground(x, z), z]
            };
            let pts: Vec<V3> = (c..=c + ROWS).flat_map(|i| (0..=WIDE * 2).map(move |j| point(i, j))).collect();
            let at = |i: usize, j: usize| pts[(i - c) * (WIDE * 2 + 1) + j];
            self.b.open(&Look { skin: Rock, tone: 122.0, edge: true, seed: Some(40), ..USUAL }, 120.0);
            // the two triangles of each cell, with their normals for the lines along the ridges
            let mut slopes = vec![[None; 2]; ROWS * WIDE * 2];
            for i in c..c + ROWS {
                for j in 0..WIDE * 2 {
                    let (a, b, d, e) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                    if a[1].max(b[1]).max(d[1]).max(e[1]) < -4.0 {
                        continue;
                    }
                    let two = if (i + j) % 2 > 0 { [[a, b, d], [a, d, e]] } else { [[a, b, e], [b, d, e]] };
                    for (t, slope) in two.iter().zip(&mut slopes[(i - c) * WIDE * 2 + j]) {
                        *slope = Some(self.rock(t));
                    }
                }
            }
            self.b.shut();
            for i in c..c + ROWS {
                for j in 1..WIDE * 2 {
                    let k = (i - c) * WIDE * 2 + j;
                    if let (Some(a), Some(b)) = (slopes[k - 1][1], slopes[k][0]) {
                        if dot(a, b) < 0.62 {
                            self.b.line(at(i, j), at(i + 1, j), 0.55, 24.0, line::POLY);
                        }
                    }
                }
            }
            self.b.open(&Look { skin: Water, seed: Some(9), tone: 116.0, cast: false, ..USUAL }, 200.0);
            for i in (c..c + ROWS).step_by(2) {
                let (z0, z1) = (i as f64 * st, P.min((i + 2) as f64 * st));
                let mut to = |x: f64, z: f64| self.b.vx([gx(z) + x, 0.0, z], z, x, [0.0, 1.0, 0.0]);
                let first = to(-130.0, z0);
                to(-130.0, z1);
                to(130.0, z1);
                to(130.0, z0);
                self.b.quad(first);
            }
            self.b.shut();
            for _ in 0..26 {
                let z = self.r.range(c as f64, (c + ROWS) as f64) * st;
                let x = gx(z) + self.r.sign() * self.r.range(0.5, 0.98) * gw(z);
                let y = ground(x, z);
                if y > 14.0 {
                    self.tree([x, y - 0.5, z], self.r.range(6.0, 13.0));
                }
            }
        }
    }
    fn rock(&mut self, t: &[V3; 3]) -> V3 {
        let mut n = norm(cross(sub(t[1], t[0]), sub(t[2], t[0])));
        if n[1] < 0.0 {
            n = mul(n, -1.0);
        }
        let u = if n[0].abs() > n[2].abs() { 2 } else { 0 };
        let [a, b, c] = t.map(|p| self.b.vx(p, p[u], if n[1] > 0.82 { p[2 - u] } else { p[1] * 1.15 }, n));
        self.b.tri(a, b, c);
        n
    }
    fn crags(&mut self) {
        let mut z = 0.0;
        while z < P {
            for s in [-1.0, 1.0] {
                let u = self.r.range(0.22, 0.98);
                let x = gx(z) + s * u * gw(z);
                let wet = ground(x, z) < -1.0;
                let stair = s == STAIR_SIDE && u > 0.5 && (z - STAIR_Z - STAIR_W / 2.0).abs() < 112.0;
                if (wet && self.r.chance(0.75)) || stair {
                    continue;
                }
                self.b.at(x, z);
                let size = if wet {
                    self.r.range(6.0, 12.0)
                } else {
                    self.r.range(14.0, 42.0) * (0.55 + 0.7 * pnoise(x / 128.0, z / 128.0, 32, 6))
                };
                self.crag(x, z, size);
            }
            z += self.r.range(12.0, 30.0);
        }
    }
    /// Split slabs that all lean the way the strata dip, in a row that steps down along the strike.
    fn crag(&mut self, x: f64, z: f64, s: f64) {
        let dip = pnoise(x / 512.0, z / 512.0, 8, 21) * TAU * 1.5 + 0.4;
        let (m, t) = (self.r.int(3, 6), self.r.range(0.35, 0.8));
        let (sin, cos) = (dip.sin(), dip.cos());
        for i in 0..m {
            let (r, i, last) = (&self.r, i as f64, (m - 1) as f64);
            let u = (i - last / 2.0) * s * 0.62;
            let v = r.range(-0.35, 0.35) * s;
            let (x, z) = (x + u * sin + v * cos, z + u * cos - v * sin);
            let e = 1.0 - (2.0 * i / last - 1.0).abs() * 0.5;
            let (q, h) = (s * r.range(0.55, 0.95) * (0.6 + 0.4 * e), s * r.range(0.45, 1.05) * e);
            let (n, k) = (r.int(4, 6), r.range(0.5, 0.9));
            let f = Frame::new([x, ground(x, z) - 14.0, z], dip + r.range(-0.16, 0.16));
            let (lean, a0) = (-h * r.range(0.05, 0.35), r.next());
            let poly: Vec<P2> = (0..n)
                .map(|j| {
                    let b = -(j as f64 + a0 + r.range(-0.28, 0.28)) / n as f64 * TAU;
                    [b.cos() * q * r.range(0.75, 1.2), b.sin() * q * 0.62 * r.range(0.75, 1.2)]
                })
                .collect();
            let top: Vec<P2> = poly.iter().map(|p| [p[0] * k + lean, p[1] * k]).collect();
            let tone = 118.0 + r.next() * 18.0;
            let look = Look { top: Some(&top), skin: Rock, cap: Some(Rock), tone, lw: 0.8, base: None, ..USUAL };
            self.b.prism_cut(&f, &poly, 0.0, &|x, _| 14.0 + h - (x - lean) * t, look);
        }
    }

    /* ---------------- rail ---------------- */

    fn railways(&mut self) {
        self.railway(-1.0, |z| gx(z) - 0.56 * gw(z), |_| 212.0, 7.4, 3.6);
        self.railway(1.0, |z| gx(z) + 0.5 * gw(z), |_| 150.0, 7.4, 3.6);
        self.railway(1.0, |z| gx(z) + 0.24 * gw(z), high_line, 5.4, 0.0);
    }
    /// A viaduct the whole length of the city: on which side of the middle it runs, where, how high, and half its width.
    fn railway(&mut self, side: f64, x: fn(f64) -> f64, y: fn(f64) -> f64, hw: f64, gauge: f64) {
        const N: usize = 256;
        let st = P / N as f64;
        let on = |i: f64| [x(i * st), y(i * st), i * st];
        let path: Vec<V3> = (0..=N).map(|i| on(i as f64)).collect();
        let half = [[-hw, 0.0], [-hw, 1.5], [-hw - 0.7, 1.5], [-hw - 0.7, -1.4], [-hw * 0.7, -4.4]];
        let sec: Vec<P2> = half.into_iter().chain(half.into_iter().rev().map(|p| [-p[0], p[1]])).chain([half[0]]).collect();
        let lines = |k: usize| match k {
            2 | 7 => ink(0.85, 110.0),
            3 | 6 => ink(0.65, 50.0),
            4 | 5 => ink(0.5, 30.0),
            1 | 8 => ink(0.4, 4.0),
            0 | 9 => ink(0.3, 3.0),
            _ => None,
        };
        let types = &[White, White, White, Plain, Under, Plain, White, White, White, Track];
        for c in 0..32 {
            let p = path[c * 8 + 4];
            self.b.at(p[0], p[2]);
            let mut pts = vec![];
            for (j, o) in path.iter().enumerate().skip(c * 8).take(9) {
                let q = norm(sub(on(j as f64 + 1.0), on(j as f64 - 1.0)));
                pts.extend(sec.iter().map(|s| [o[0] + q[2] * s[0], o[1] + s[1], o[2] - q[0] * s[0]]));
            }
            let u0 = (c * 8) as f64 * st;
            let v0 = if gauge > 0.0 { -1.333 } else { 0.755 }; // where the rails lie across it
            self.b.grid(&pts, 9, sec.len(), Look { u0, v0, types, size: 60.0, line_k: Some(&lines), ..USUAL });
            // a pier under every length, or a bracket where the ground is too far down
            let (top, floor) = (p[1] - 4.4, ground(p[0], p[2]) - 8.0);
            if top - floor < 330.0 {
                let f = Frame::new([p[0], 0.0, p[2]], dgx(p[2]).atan2(1.0));
                let look = Look { skin: Ribs, tone: 124.0, lw: 0.75, ls: 90.0, ..USUAL };
                self.b.block(&f, [-3.4, 3.4], [floor, top - 9.0], [-5.0, 5.0], look);
                let foot = |x: f64| [[-x, -5.0], [x, -5.0], [x, 5.0], [-x, 5.0]];
                self.b.prism(&f, &foot(3.4), top - 9.0, top, Look { top: Some(&foot(hw)), lw: 0.65, cap: None, ..USUAL });
            } else {
                let e = wall(p[2], side, 14.0);
                for u in [-6.0, 6.0] {
                    let (from, to) = ([p[0], top - 1.0, p[2] + u], [e.o[0], top - 34.0, e.o[2] + u]);
                    self.b.beam(from, to, 3.0, 4.0, Look { lw: 0.65, tone: 124.0, ..USUAL });
                }
            }
        }
        self.rails.push(Rail { path, gauge, x, y });
    }

    /* ---------------- cables, everywhere ---------------- */

    fn cables(&mut self) {
        for _ in 0..210 {
            let (z, s) = (self.r.next() * P, self.r.range(-0.82, 0.82));
            let x = gx(z) + s * gw(z);
            if (x - way_x(z)).abs() < 26.0 {
                continue;
            }
            self.b.at(x, z);
            let y = self.r.range(120.0, 520.0);
            for k in 0..self.r.int(1, 4) {
                let r = &self.r;
                let (a, b) = (x + k as f64 * r.range(3.0, 9.0), z + r.range(-6.0, 6.0));
                let (low, high) = ([a, y + r.range(-40.0, 40.0), b], [a, y + r.range(160.0, 460.0), b]);
                self.b.line(low, high, r.range(0.32, 0.62), 40.0, line::CABLE);
            }
        }
        for _ in 0..150 {
            let r = &self.r;
            let (z, y, far) = (r.next() * P, r.range(170.0, 760.0), r.range(0.4, 1.0));
            let k = if r.chance(0.5) { -1.0 } else { 1.0 };
            let (a, z2) = (wall(z, k, 10.0).o, z + r.range(-90.0, 90.0));
            let c = if far > 0.8 { wall(z2, -k, 10.0).o } else { [gx(z2) + k * (1.0 - 2.0 * far) * gw(z2), 0.0, z2] };
            let (y2, way) = (y + r.range(-60.0, 60.0), way_y(z));
            if y < way + 30.0 && y > way - 110.0 {
                continue;
            }
            self.b.at(gx(z), z);
            for q in 0..self.r.int(1, 3) {
                let up = q as f64 * 3.0;
                let (sag, weight) = (self.r.range(12.0, 58.0), self.r.range(0.35, 0.6));
                self.b.cable([a[0], y + up, a[2]], [c[0], y2 + up, c[2]], sag, weight, 30.0, 16);
            }
        }
        // long guide lines the draughtsman never rubbed out
        for _ in 0..90 {
            let r = &self.r;
            let (z, s) = (r.next() * P, r.sign());
            let f = wall(z, s, r.range(-4.0, 6.0));
            self.b.at(f.o[0], f.o[2]);
            let x = r.range(-60.0, 60.0);
            let (a, b) = if r.chance(0.6) {
                (f.at(x, r.range(-20.0, 60.0), 1.0), f.at(x, r.range(900.0, 1500.0), 1.0))
            } else {
                let y = r.range(150.0, 700.0);
                (f.at(-r.range(120.0, 330.0), y, 2.0), f.at(r.range(120.0, 330.0), y + r.range(-3.0, 3.0), 2.0))
            };
            self.b.line(a, b, 0.5, 200.0, line::GUIDE);
        }
    }
    fn steam(&mut self) {
        for _ in 0..34 {
            let r = &self.r;
            let (z, s) = (r.next() * P, r.range(-0.95, 0.95));
            let x = gx(z) + s * gw(z);
            let y = if r.chance(0.5) { ground(x, z) + 4.0 } else { r.range(150.0, 480.0) };
            self.vents.push(Vent { p: [x, y, z], r: r.range(7.0, 15.0), a: r.range(0.5, 0.95), ph: r.next(), still: false });
        }
    }
}

#[derive(Clone, Copy)]
enum Crossing {
    Haunch,
    Thin,
    Twin,
    Curve,
    Truss,
    Pier,
    Lived,
    Arch,
    Tube,
}

/// The section of a bridge that people live in: `lip` says how far its parapet reaches out and how thick that is, `wall` how far its
/// windows reach down, `d` how deep it is and `belly` how wide its underside.
pub fn inhabited(hw: f64, wall: f64, d: f64, lip: V3, belly: f64) -> Vec<P2> {
    let [out, y0, y1] = lip;
    let top = [[-hw + 0.9, 0.0], [-hw + 0.9, 1.1], [-hw - out, 1.1]];
    let half = [top[0], top[1], top[2], [-hw - out, y0], [-hw, y1], [-hw, -wall], [-hw * belly, -d]];
    half.into_iter().chain(half.into_iter().rev().map(|p| [-p[0], p[1]])).chain([half[0]]).collect()
}
pub const INHABITED: [Skin; 14] = [White, White, White, Plain, Windows, Hull, Under, Hull, Windows, Plain, White, White, White, Paving];
