//! A small kit for modelling buildings. Everything in the city is quads.

use crate::kinds::Kind;
use crate::math::{TAU, Vec2, Vec3, round, v2, v3};
use bytemuck::{Pod, Zeroable};

macro_rules! materials {
    ($($(#[$about:meta])* $name:ident,)+) => {
        /// What a face is made of. Shaders know these as M_CAST, M_BOARD_H and so on: see render/numbers.rs.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum M { $($(#[$about])* $name,)+ }

        impl M {
            pub const ALL: &[M] = &[$(M::$name,)+];
        }
    };
}

materials! {
    /// Concrete from smooth molds, from upright boards, from level ones, and with ridges.
    Cast,
    Board,
    BoardH,
    Rib,
    /// Concrete seen from below.
    Soffit,
    Glass,
    Metal,
    Asphalt,
    Water,
    Lamp,
    Soil,
    Pebble,
    Leaf,
    Glow,
    Far,
    Sign,
    Pave,
    Beacon,
    // things that stand about in numbers, see props.rs
    Bark,
    Paint,
    Chrome,
    Tyre,
    CarGlass,
    Head,
    Tail,
    /// Furniture and street things.
    Cloth,
    Wood,
    Shell,
    BusWin,
    /// Glass overhead. It keeps the rain out and is never drawn.
    Roof,
    Color,
    Carpet,
    Floor,
    Poster,
    Words,
    Lawn,
    Downlight,
    /// People, see body.rs.
    Body,
    /// The inside of cars and buses, see cars.rs.
    Cabin,
}

/// What the concrete shader has to know about a wall.
pub mod flag {
    /// No joints at the sides.
    pub const SOLID_SIDES: u8 = 1;
    /// On soil: an iron grille lies over it.
    pub const GRILLE: u8 = 2;
    /// Below a sill.
    pub const SILL: u8 = 4;
    /// Below an overhang.
    pub const SHELTER: u8 = 8;
    /// Panels laid like bricks.
    pub const STAGGER: u8 = 16;
    /// Runs around a curve.
    pub const ROUND: u8 = 32;
    /// Indoors.
    pub const INSIDE: u8 = 64;
    /// A reveal that catches the light of its own window.
    pub const SPILL: u8 = 128;
}

/// Kinds of glass, by who is behind it.
pub mod pane {
    pub const FLAT: i32 = 0;
    /// Flats with burnt red ceilings.
    pub const RED: i32 = 1;
    pub const OFFICE: i32 = 2;
    /// Nobody is ever in.
    pub const DARK: i32 = 3;
    pub const SHOP: i32 = 4;
    pub const CAFE: i32 = 5;
    /// Not glass at all but a glowing panel.
    pub const GLOW: i32 = -1;
}

/// The sign over a shop suits its shelves, which the shader fills by the seed of the glass: books and paper, bottles, pots,
/// cloth; the last row is for cafes. The numbers count the shop names that tools/lettering.mjs draws. `kind` is the kind of
/// glass.
pub fn trade(kind: i32, seed: f64, r: i32) -> u8 {
    const TRADES: [&[u8]; 5] =
        [&[1, 3, 14, 22, 29, 30], &[8, 11, 17, 26], &[4, 7, 13, 16, 19, 24], &[9, 20, 25], &[0, 2, 15, 18, 27]];
    let t = TRADES[if kind == pane::CAFE { 4 } else { usize::from(byte(seed * 256.) % 4) }];
    t[r as usize % t.len()]
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [i8; 3],
    /// How open to the sky's light, 0 to 127.
    pub open: u8,
    /// Where on the face, in meters.
    pub uv: [f32; 2],
    /// The size of the face; below zero, the size of the panels of a pattern that runs on over several faces.
    pub size: [f32; 2],
    pub mat: u8,
    pub seed: u8,
    /// Meters below the edge that rain runs down from, x5. The kind of window on glass. Indoors, where no rain runs, meters
    /// to the side of the row of ceiling lights, x50.
    pub run: u8,
    /// The tone of the building.
    pub tone: u8,
    /// Meters above a hanging edge, x8; 255 for none. Indoors, meters below the ceiling lights, x50.
    pub hang: u8,
    pub flags: u8,
    /// Light found indoors, from the sky and from lamps.
    pub light: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Light {
    pub at: [f32; 3],
    pub color: [f32; 3],
    pub radius: f32,
    /// 0 warm lamps, 1 windows and shops, 2 red roof lights, 3 signs.
    pub kind: f32,
}

/// A thing that stands somewhere: see props.rs for the kinds.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Prop {
    pub kind: f32,
    pub at: [f32; 3],
    pub yaw: f32,
    pub size: f32,
    pub seed: f32,
    pub tall: f32,
    /// Light found indoors, from the sky and from lamps; the first is -1 outdoors.
    pub light: [f32; 2],
}

/// Somebody who stays here: which figure, what they have with them and what they do. See people.rs.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Person {
    pub who: f32,
    pub items: f32,
    pub clip: f32,
    pub at: [f32; 3],
    pub yaw: f32,
    pub size: f32,
    pub seed: f32,
    pub look: f32,
    pub light: [f32; 2],
}

/// A set route between two points: see life.rs.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Way {
    /// 1 for people, 0 for cars.
    pub feet: f64,
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub speed: f64,
    /// Meters between one and the next.
    pub gap: f64,
    pub seed: f64,
    pub light: [f64; 2],
}

/// A finished stretch of city. Distances along the avenue are counted from its own start.
#[derive(Clone, Debug, Default)]
pub struct Chunk {
    /// Solid faces come first, then leaves and roof glass, which most passes leave out or treat apart.
    pub verts: Vec<Vertex>,
    /// How many of them are solid.
    pub solid: u32,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub lights: Vec<Light>,
    pub props: Vec<Prop>,
    pub folk: Vec<Person>,
    pub ways: Vec<Way>,
    /// Where bowls of water stand that run over, on the ground. See `pool` in city/ground/garden.rs.
    pub fountains: Vec<[f32; 3]>,
}

/// Light at a point indoors, from the sky and from lamps. Given are the point, the way the surface faces there, and whether
/// it is a thing that stands there, not a wall.
pub type Bake = Box<dyn Fn(Vec3, Vec3, bool) -> [f64; 2]>;

/// The front of a wall: seen from outside, `a` is on the left.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub a: Vec2,
    /// To the right along the wall, and out of it.
    pub along: Vec2,
    pub out: Vec2,
    pub len: f64,
    pub y0: f64,
    pub h: f64,
    /// The height that rain runs down from.
    pub top: f64,
    pub flags: u8,
    /// Whether the lower edge hangs free.
    pub hangs: bool,
}

impl Wall {
    pub fn new(a: Vec2, b: Vec2, y0: f64, y1: f64, top: f64) -> Self {
        let len = match (b - a).length() {
            0. => 1e-6,
            l => l,
        };
        let along = (b - a) / len;
        Self { a, along, out: v2(-along.y, along.x), len, y0, h: y1 - y0, top, flags: 0, hangs: false }
    }

    /// The point `u` to the right, `v` up and `d` in front of the wall.
    pub fn at(&self, u: f64, v: f64, d: f64) -> Vec3 {
        let p = self.a + self.along * u + self.out * d;
        v3(p.x, self.y0 + v, p.y)
    }

    /// How much weather reaches the height `v`.
    pub fn exposure(&self, v: f64) -> f64 {
        (-(self.top - self.y0 - v).max(0.) / 7.).exp()
    }
}

/// What a face looks like.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    /// Place on the pattern at the first corner and at the third, in meters.
    pub uv: [f64; 4],
    /// See [`Vertex::size`].
    pub size: [f64; 2],
    pub mat: M,
    pub seed: f64,
    /// How much weather reaches each corner, 0 to 1. On glass, the kind of window.
    pub e: [f64; 4],
    /// How open each corner is to the sky's light, 0 to 1.
    pub a: [f64; 4],
}

impl Face {
    pub fn new(uv: [f64; 4], size: [f64; 2], mat: M, seed: f64) -> Self {
        Self { uv, size, mat, seed, e: [0.; 4], a: [1.; 4] }
    }

    /// A face with its pattern starting at the first corner.
    pub fn sized(w: f64, h: f64, mat: M, seed: f64) -> Self {
        Self::new([0., 0., w, h], [w, h], mat, seed)
    }

    pub fn e(mut self, e: [f64; 4]) -> Self {
        self.e = e;
        self
    }

    pub fn a(mut self, a: [f64; 4]) -> Self {
        self.a = a;
        self
    }
}

/// How a rectangle on a wall differs from the usual. Start from `SKIN`.
#[derive(Clone, Copy, Debug)]
pub struct Skin {
    /// How much weather reaches it, if that does not follow from the height.
    pub e: Option<f64>,
    /// Openness to the sky's light at the bottom and at the top.
    pub a: [f64; 2],
    pub flags: Option<u8>,
    /// Width and height of the panels of the formwork.
    pub panel: Option<[f64; 2]>,
}

pub const SKIN: Skin = Skin { e: None, a: [1.; 2], flags: None, panel: None };

/// An opening in a wall. Start from `HOLE`.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub mat: M,
    pub seed: f64,
    /// How far in front of the wall it starts.
    pub d: f64,
    /// How much narrower it is at the back: at both sides, at the bottom, at the top.
    pub side: f64,
    pub sill: f64,
    pub brow: f64,
    /// The kind of window at the back, whose light then falls on the reveals.
    pub lit: Option<i32>,
    /// How open to the light the back is.
    pub dark: f64,
    /// What the upper reveal is made of.
    pub head: Option<M>,
}

pub const HOLE: Hole =
    Hole { mat: M::Cast, seed: 0.3, d: 0., side: 0., sill: 0., brow: 0., lit: None, dark: 0.55, head: None };

/// A box. Start from `BLOCK`.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    /// Which faces to make: 1 front (+z), 2 right (+x), 4 back, 8 left, 16 top, 32 bottom.
    pub mask: u8,
    /// How much weather reaches the top and the bottom of the sides.
    pub t: f64,
    pub b: Option<f64>,
    /// Openness to the sky's light at the bottom.
    pub ab: f64,
    pub panel: Option<[f64; 2]>,
    pub top: Option<M>,
    pub bottom: Option<M>,
}

pub const BLOCK: Block = Block { mask: 63, t: 0.9, b: None, ab: 1., panel: None, top: None, bottom: None };

/// Walls round an outline. Start from `LOFT`.
#[derive(Clone, Copy)]
pub struct Loft<'a> {
    /// Whether the outline does not close.
    pub open: bool,
    /// Whether the walls are shaded as one round surface.
    pub round: bool,
    /// Width and height of the panels of the formwork, if they run on round the corners. The height is that of the wall
    /// unless it is given.
    pub panel: Option<f64>,
    pub panel_h: Option<f64>,
    /// The height that rain runs down from. Without it, `e` says how much weather reaches the bottom and the top.
    pub top: Option<f64>,
    pub e: [f64; 2],
    pub a: [f64; 2],
    pub flags: u8,
    /// The height of a hanging lower edge.
    pub hang: Option<f64>,
    /// Sides to leave out.
    pub skip: Option<&'a dyn Fn(usize) -> bool>,
}

pub const LOFT: Loft<'static> = Loft {
    open: false,
    round: false,
    panel: None,
    panel_h: None,
    top: None,
    e: [0.3, 0.8],
    a: [1.; 2],
    flags: 0,
    hang: None,
    skip: None,
};

/// A corner of an outline seen from above. On round outlines it knows which way the wall faces there.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: Vec2,
    pub out: Option<Vec2>,
}

pub fn corner(x: f64, z: f64) -> Corner {
    Corner { at: v2(x, z), out: None }
}

/// `n` corners round a circle, in the order that `Builder::loft` wants.
pub fn circle(x: f64, z: f64, r: f64, n: usize) -> Vec<Corner> {
    let one = |i| {
        let out = Vec2::from_angle(-(i as f64 / n as f64) * TAU);
        Corner { at: v2(x, z) + out * r, out: Some(out) }
    };
    (0..n).map(one).collect()
}

/// Cuts off what is behind the point, and wraps round like a byte does.
pub fn byte(v: f64) -> u8 {
    v as i64 as u8
}

/// Where the modelling stands: a place, and the cosine and sine of a turn. That is all a building needs.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Vec3,
    c: f64,
    s: f64,
}

impl Spot {
    /// The same direction as seen from outside.
    fn turn(&self, v: Vec3) -> Vec3 {
        v3(v.x * self.c + v.z * self.s, v.y, -v.x * self.s + v.z * self.c)
    }

    fn place(&self, p: Vec3) -> Vec3 {
        self.at + self.turn(p)
    }
}

pub struct Builder {
    pub verts: Vec<Vertex>,
    pub lights: Vec<Light>,
    pub props: Vec<Prop>,
    pub folk: Vec<Person>,
    pub ways: Vec<Way>,
    pub fountains: Vec<[f32; 3]>,
    /// The tone of the building at work, 0 to 255.
    pub tone: i32,
    pub flags: u8,
    pub hang: Option<f64>,
    /// Set while working indoors.
    pub bake: Option<Bake>,
    /// Indoors, for each corner of a wall: meters to the side of the row of ceiling lights, and below it.
    pub row: Option<[[f64; 2]; 4]>,
    /// The kind of window whose light falls on this face, and how much of it at each corner.
    spill: Option<(u8, [f64; 4])>,
    /// Which way the surface faces on the left and on the right of the next face.
    smooth: Option<[Vec2; 2]>,
    spot: Spot,
    stack: Vec<Spot>,
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    pub fn new() -> Self {
        Self {
            verts: Vec::new(),
            lights: Vec::new(),
            props: Vec::new(),
            folk: Vec::new(),
            ways: Vec::new(),
            fountains: Vec::new(),
            tone: 128,
            flags: 0,
            hang: None,
            bake: None,
            row: None,
            spill: None,
            smooth: None,
            spot: Spot { at: Vec3::ZERO, c: 1., s: 0. },
            stack: Vec::new(),
        }
    }

    /// From here on, work at this place and turned by `yaw`, until `pop`.
    pub fn push(&mut self, x: f64, y: f64, z: f64, yaw: f64) {
        self.stack.push(self.spot);
        let (Spot { c, s, .. }, (sy, cy)) = (self.spot, yaw.sin_cos());
        self.spot = Spot { at: self.spot.place(v3(x, y, z)), c: c * cy - s * sy, s: s * cy + c * sy };
    }

    pub fn pop(&mut self) {
        self.spot = self.stack.pop().expect("a push for every pop");
    }

    pub fn light(&mut self, x: f64, y: f64, z: f64, color: [f64; 3], radius: f64, kind: i32) {
        let at = self.spot.place(v3(x, y, z)).as_vec3().into();
        self.lights.push(Light { at, color: color.map(|c| c as f32), radius: radius as f32, kind: kind as f32 });
    }

    /// Lets water run over the rim of a bowl that stands here.
    pub fn fountain(&mut self) {
        self.fountains.push(self.spot.place(Vec3::ZERO).as_vec3().into());
    }

    /// Where something ends up that stands here, which way it faces, and the light that falls on it.
    fn stand(&self, p: Vec3, yaw: f64, size: f64) -> ([f32; 3], f32, [f32; 2]) {
        let at = self.spot.place(p);
        let light = self.bake.as_ref().map_or([-1., 0.], |bake| bake(at + v3(0., 0.9 * size, 0.), Vec3::Y, true));
        (at.as_vec3().into(), (yaw + self.spot.s.atan2(self.spot.c)) as f32, light.map(|l| l as f32))
    }

    /// Stands a thing here. `size` scales all of it, `tall` its height once more.
    pub fn prop(&mut self, kind: Kind, at: [f64; 3], yaw: f64, size: f64, seed: f64, tall: f64) {
        let (at, yaw, light) = self.stand(at.into(), yaw, size);
        let [size, seed, tall] = [size, seed, tall].map(|v| v as f32);
        self.props.push(Prop { kind: f32::from(kind as u8), at, yaw, size, seed, tall, light });
    }

    /// Somebody who stays here.
    pub fn person(
        &mut self,
        who: usize,
        clip: crate::clips::Clip,
        items: u8,
        at: [f64; 3],
        yaw: f64,
        size: f64,
        seed: f64,
    ) {
        let (at, yaw, light) = self.stand(at.into(), yaw, size);
        let (who, items, clip) = (who as f32, f32::from(items), f32::from(clip as u8));
        self.folk.push(Person { who, items, clip, at, yaw, size: size as f32, seed: seed as f32, look: 0., light });
    }

    /// Takes away the things and people on the ground between these bounds, where something else stands now, and also the
    /// chairs of every table that goes, with whoever sits there.
    pub fn clear(&mut self, [x0, x1]: [f64; 2], [z0, z1]: [f64; 2]) {
        let Spot { at, c, s } = self.spot;
        let from_here = |p: [f32; 3]| {
            let p = Vec3::from(p.map(f64::from)) - at;
            v3(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
        };
        let is_between = |p: Vec3| p.y <= 3. && p.x >= x0 && p.x <= x1 && p.z >= z0 && p.z <= z1;
        let tables = self.props.iter().filter(|p| p.kind == Kind::Round as u32 as f32).map(|p| from_here(p.at));
        let tables: Vec<Vec3> = tables.filter(|&p| is_between(p)).collect();
        let stays = |p: [f32; 3]| {
            let p = from_here(p);
            let has_table = |t: &Vec3| p.y <= 3. && (p.x - t.x).hypot(p.z - t.z) < 0.8;
            !is_between(p) && !tables.iter().any(has_table)
        };
        self.props.retain(|p| stays(p.at));
        self.folk.retain(|p| stays(p.at));
    }

    /// A route for people or for cars between two points.
    pub fn way(&mut self, feet: bool, from: Vec3, to: Vec3, speed: f64, gap: f64, seed: f64) {
        let [from, to] = [from, to].map(|p| self.spot.place(p).into());
        self.ways.push(Way { feet: f64::from(u8::from(feet)), from, to, speed, gap, seed, light: [-1., 0.] });
    }

    /// The one shape that everything is made of. Its corners run counter-clockwise seen from outside.
    pub fn quad(&mut self, p: [Vec3; 4], face: Face) {
        let Face { uv, size, mat, seed, e, a } = face;
        let (mut along, mut up) = (p[1] - p[0], p[3] - p[0]);
        if up.length_squared() < 1e-9 {
            up = p[2] - p[0];
        } else if along.length_squared() < 1e-9 {
            along = p[2] - p[0];
        }
        let normal = crate::math::unit(along.cross(up));
        for k in 0..4 {
            let left = k == 0 || k == 3;
            let at = self.spot.place(p[k]);
            let facing = match self.smooth {
                Some([l, r]) => {
                    let n = if left { l } else { r };
                    v3(n.x, normal.y, n.y)
                }
                None => normal,
            };
            let facing = self.spot.turn(facing);
            let mut v = Vertex {
                pos: at.as_vec3().into(),
                normal: [facing.x, normal.y, facing.z].map(|n| round(n * 127.) as i8),
                open: byte(127. * a[k]),
                uv: [uv[if left { 0 } else { 2 }] as f32, uv[if k < 2 { 1 } else { 3 }] as f32],
                size: size.map(|s| s as f32),
                mat: mat as u8,
                seed: byte(seed * 256.),
                run: if mat == M::Glass {
                    byte(255. * e[k])
                } else {
                    byte(5. * (-7. * e[k].clamp(6.8e-4, 1.).ln()).min(51.))
                },
                tone: self.tone as u8,
                hang: self.hang.map_or(255, |h| byte(((p[k].y - h) * 8.).clamp(0., 254.))),
                flags: self.flags,
                light: [0; 2],
            };
            if let Some(bake) = &self.bake {
                v.flags |= flag::INSIDE;
                v.light = bake(at, facing, false).map(|l| byte(255. * l.min(1.).sqrt()));
                if mat != M::Glass {
                    let row = self.row.map_or([0.; 2], |row| row[k]);
                    v.run = byte((50. * row[0]).min(255.));
                    v.hang = byte((50. * row[1]).clamp(0., 254.));
                }
            } else if let Some((kind, much)) = self.spill {
                v.flags |= flag::SPILL;
                v.light = [kind, byte(255. * much[k])];
            }
            self.verts.push(v);
        }
    }

    /// Takes over what the weather needs to know about a wall, until `off`.
    pub fn on(&mut self, wall: &Wall, flags: u8) {
        self.flags = wall.flags | flags;
        self.hang = wall.hangs.then_some(wall.y0);
    }

    pub fn off(&mut self) {
        self.flags = 0;
        self.hang = None;
    }

    /// A rectangle on a wall, from `u0` to `u1` and `v0` to `v1`, `d` meters in front of it.
    pub fn rect(&mut self, wall: &Wall, [u0, u1, v0, v1]: [f64; 4], d: f64, mat: M, seed: f64, skin: Skin) {
        if u1 - u0 < 1e-3 || v1 - v0 < 1e-3 {
            return;
        }
        let [e0, e1] = [v0, v1].map(|v| skin.e.unwrap_or_else(|| wall.exposure(v)));
        let [a0, a1] = skin.a;
        let face = match skin.panel {
            Some([w, h]) => Face::new([u0, v0, u1, v1], [-w, -h], mat, seed),
            None => Face::sized(u1 - u0, v1 - v0, mat, seed),
        };
        self.on(wall, skin.flags.unwrap_or(0));
        let p = [wall.at(u0, v0, d), wall.at(u1, v0, d), wall.at(u1, v1, d), wall.at(u0, v1, d)];
        self.quad(p, face.e([e0, e0, e1, e1]).a([a0, a0, a1, a1]));
        self.off();
    }

    /// A blank wall with the pattern of its formwork. Each building has its own size of shuttering, and some lay the panels
    /// like bricks. Split where the byte for the weather runs out.
    pub fn blind(&mut self, wall: &Wall, [u0, u1, v0, v1]: [f64; 4], d: f64, mat: M, seed: f64, skin: Skin) {
        let k = self.tone;
        let skin = if skin.panel.is_some() {
            skin
        } else {
            let w = [3.6, 4.8, 6., 2.4][(k & 3) as usize];
            let h = [3.3, 2.7, 3.9, 3.3, 1.65][(k % 5) as usize];
            let flags = skin.flags.unwrap_or(if k % 7 < 3 { flag::STAGGER } else { 0 });
            Skin { panel: Some([w, h]), flags: Some(flags), ..skin }
        };
        let mut v = v0;
        if v1 - 50. > v + 0.5 {
            self.rect(wall, [u0, u1, v, v1 - 50.], d, mat, seed, skin);
            v = v1 - 50.;
        }
        self.rect(wall, [u0, u1, v, v1], d, mat, seed, skin);
    }

    /// The four reveals of an opening that ends `depth` meters back. Returns the rectangle at the back and how far in front of
    /// the wall that is.
    pub fn hole(&mut self, wall: &Wall, [u0, u1, v0, v1]: [f64; 4], depth: f64, o: Hole) -> ([f64; 4], f64) {
        let (w, h, d0, d1) = (u1 - u0, v1 - v0, o.d, o.d - depth);
        let (s0, s1, t0, t1) = (u0 + o.side, u1 - o.side, v0 + o.sill, v1 - o.brow);
        let i = o.dark;
        let far = (-depth / 1.1).exp();
        let lit = o.lit.filter(|&k| k >= 0).map(|k| (k * 42 + 8) as u8);
        let p = |u, v, d| wall.at(u, v, d);
        let mut reveal = |p: [Vec3; 4], light: [f64; 4], size: [f64; 2], mat: M, e: [f64; 4], a: [f64; 4]| {
            self.spill = lit.map(|k| (k, light));
            self.quad(p, Face::sized(size[0], size[1], mat, o.seed).e(e).a(a));
        };
        reveal(
            [p(u0, v0, d0), p(s0, t0, d1), p(s0, t1, d1), p(u0, v1, d0)],
            [far, 1., 1., far],
            [depth, h],
            o.mat,
            [0.; 4],
            [1., i, i, 0.9],
        );
        reveal(
            [p(s1, t0, d1), p(u1, v0, d0), p(u1, v1, d0), p(s1, t1, d1)],
            [1., far, far, 1.],
            [depth, h],
            o.mat,
            [0.; 4],
            [i, 1., 0.9, i],
        );
        reveal(
            [p(u0, v0, d0), p(u1, v0, d0), p(s1, t0, d1), p(s0, t0, d1)],
            [far, far, 1., 1.],
            [w, depth],
            o.mat,
            [0.9, 0.9, 0.5, 0.5],
            [1., 1., i, i],
        );
        reveal(
            [p(s0, t1, d1), p(s1, t1, d1), p(u1, v1, d0), p(u0, v1, d0)],
            [1., 1., far, far],
            [w, depth],
            o.head.unwrap_or(o.mat),
            [0., 0., 0.2, 0.2],
            [i * 0.8, i * 0.8, 0.85, 0.85],
        );
        self.spill = None;
        ([s0, s1, t0, t1], d1)
    }

    pub fn glass(&mut self, wall: &Wall, at: [f64; 4], d: f64, seed: f64, kind: i32) {
        let e = Some(f64::from(kind * 42 + 8) / 255.);
        self.rect(wall, at, d, M::Glass, seed, Skin { e, a: [0.8, 0.7], ..SKIN });
    }

    /// An opening with a window of some kind (see `pane`) at the back.
    pub fn window(&mut self, wall: &Wall, at: [f64; 4], depth: f64, seed: f64, kind: i32, o: Hole) {
        let (back, d) = self.hole(wall, at, depth, Hole { seed, lit: Some(kind), ..o });
        if kind < 0 {
            self.rect(wall, back, d, M::Glow, seed, Skin { e: Some(0.5), ..SKIN });
        } else {
            self.glass(wall, back, d, seed, kind);
        }
    }

    pub fn block(&mut self, [x0, y0, z0]: [f64; 3], [x1, y1, z1]: [f64; 3], mat: M, seed: f64, o: Block) {
        let (w, h, d) = (x1 - x0, y1 - y0, z1 - z0);
        let (t, b) = (o.t, o.b.unwrap_or_else(|| (-h / 7.).exp() * o.t));
        let size = |l: f64, h: f64| o.panel.map_or([l, h], |[w, h]| [-w, -h]);
        let mut side = |bit: u8, p: [[f64; 3]; 4], l: f64, shift: f64| {
            if o.mask & bit != 0 {
                let face = Face::new([0., 0., l, h], size(l, h), mat, seed + shift);
                self.quad(p.map(Vec3::from), face.e([b, b, t, t]).a([o.ab, o.ab, 1., 1.]));
            }
        };
        side(1, [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], w, 0.);
        side(2, [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]], d, 0.13);
        side(4, [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]], w, 0.29);
        side(8, [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], d, 0.41);
        if o.mask & 16 != 0 {
            let p = [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]];
            let face = Face::new([0., 0., w, d], size(w, d), o.top.unwrap_or(mat), seed + 0.57);
            self.quad(p.map(Vec3::from), face.e([1., 0., 0., 1.]));
        }
        if o.mask & 32 != 0 {
            let p = [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]];
            let face = Face::new([0., 0., w, d], size(w, d), o.bottom.unwrap_or(mat), seed + 0.71);
            self.quad(p.map(Vec3::from), face.a([0.8; 4]));
        }
    }

    /// Walls from the outline `a` at height `ya` to the outline `b` at height `yb`. The corners run so that each side reads
    /// from left to right from outside.
    pub fn loft(&mut self, (a, ya): (&[Corner], f64), (b, yb): (&[Corner], f64), mat: M, seed: f64, o: Loft) {
        let n = a.len();
        let [e0, e1] = match o.top {
            Some(top) => [ya, yb].map(|y| (-(top - y).max(0.) / 7.).exp()),
            None => o.e,
        };
        let runs_on = o.round || o.panel.is_some();
        self.flags = o.flags | if runs_on { flag::ROUND } else { 0 };
        self.hang = o.hang;
        let mut u = 0.;
        for i in 0..if o.open { n - 1 } else { n } {
            let j = (i + 1) % n;
            let (p, q, r, s) = (a[i].at, a[j].at, b[j].at, b[i].at);
            let w = match (q - p).length() {
                0. => (r - s).length(),
                w => w,
            };
            if w < 1e-4 {
                continue;
            }
            if o.skip.is_some_and(|skip| skip(i)) {
                u += w;
                continue;
            }
            let h = v3(yb - ya, s.x - p.x, s.y - p.y).length();
            if o.round {
                self.smooth = a[i].out.zip(a[j].out).map(|(l, r)| [l, r]);
            }
            let face = if runs_on {
                let size = [-o.panel.unwrap_or(4.8), -o.panel_h.unwrap_or(h)];
                Face::new([u, 0., u + w, h], size, mat, seed)
            } else {
                Face::sized(w, h, mat, seed + i as f64 * 0.17)
            };
            let [a0, a1] = o.a;
            let corners = [v3(p.x, ya, p.y), v3(q.x, ya, q.y), v3(r.x, yb, r.y), v3(s.x, yb, s.y)];
            self.quad(corners, face.e([e0, e0, e1, e1]).a([a0, a0, a1, a1]));
            self.smooth = None;
            u += w;
        }
        self.off();
    }

    /// Fills an outline at height `y`, facing up or down. `a` is how open it is to the light, `e` how much weather reaches it.
    pub fn cap(&mut self, outline: &[Corner], y: f64, up: bool, mat: M, seed: f64, a: f64, e: f64) {
        let n = outline.len();
        let p = |i: usize| {
            let at = outline[if up { i } else { n - 1 - i }].at;
            v3(at.x, y, at.y)
        };
        for i in (1..n - 1).step_by(2) {
            let corners = [p(0), p(i), p(i + 1), p((i + 2).min(n - 1))];
            self.quad(corners, Face::new([0.; 4], [-4.8; 2], mat, seed).e([e; 4]).a([a; 4]));
            for (v, c) in self.verts.iter_mut().rev().zip(corners.iter().rev()).take(4) {
                v.uv = [(c.x + 50.) as f32, (c.z + 50.) as f32];
            }
        }
    }

    /// A thin bar between two points, `r0` thick at one end and `r1` at the other: branches, cables, handrails.
    pub fn stick(&mut self, from: Vec3, to: Vec3, r0: f64, r1: f64, mat: M, sides: usize) {
        let l = match (to - from).length() {
            0. => 1.,
            l => l,
        };
        let d = (to - from) / l;
        let v = crate::math::unit((if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).cross(d));
        let w = d.cross(v);
        let round = |i: usize, r: f64| {
            let (s, c) = (i as f64 / sides as f64 * TAU).sin_cos();
            v * (c * r) + w * (s * r)
        };
        for i in 0..sides {
            let p = [from + round(i, r0), from + round(i + 1, r0), to + round(i + 1, r1), to + round(i, r1)];
            self.quad(p, Face::sized(r0 * 2., l, mat, 0.4).e([0.2; 4]));
        }
    }

    /// A railing of height `h` that stands on `y`.
    pub fn rail(&mut self, a: Vec2, b: Vec2, y: f64, h: f64) {
        let n = round((b - a).length() / 1.9).max(1.) as usize;
        let at = |p: Vec2, up: f64| v3(p.x, y + up, p.y);
        self.stick(at(a, h), at(b, h), 0.045, 0.045, M::Metal, 4);
        self.stick(at(a, h * 0.5), at(b, h * 0.5), 0.022, 0.022, M::Metal, 3);
        for i in 0..=n {
            let p = a + (b - a) * (i as f64 / n as f64);
            self.stick(at(p, 0.), at(p, h), 0.03, 0.03, M::Metal, 3);
        }
    }

    pub fn done(self) -> Chunk {
        let late = |quad: &[Vertex]| quad[0].mat == M::Leaf as u8 || quad[0].mat == M::Roof as u8;
        let (mut verts, mut last) = (Vec::with_capacity(self.verts.len()), Vec::new());
        for quad in self.verts.chunks_exact(4) {
            if late(quad) { &mut last } else { &mut verts }.extend_from_slice(quad);
        }
        let solid = verts.len() as u32;
        verts.append(&mut last);
        let (mut min, mut max) = ([1e9f32; 3], [-1e9f32; 3]);
        for v in &verts {
            for a in 0..3 {
                min[a] = min[a].min(v.pos[a]);
                max[a] = max[a].max(v.pos[a]);
            }
        }
        let Self { lights, props, folk, ways, fountains, .. } = self;
        Chunk { verts, solid, min, max, lights, props, folk, ways, fountains }
    }
}
