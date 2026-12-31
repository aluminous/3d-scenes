//! Where rooms are built. A room is designed once, in directions of its own, and a [`Frame`] turns and mirrors it into the maze.
//! Here are the things that rooms are made of: boxes of air, columns, arches, vaults, round pools, stairs and lights.
//! In a room's own directions a place is `[u, y, v]`: `u` to the right, `y` up, `v` into the depth.

use crate::finish::*;
use crate::math::*;
use crate::mesh::owns;
use crate::sheet::{around, Form, Marks, Sheet};
use crate::solid::{cuboid, hole, post, Cuboid, Cut, Solid};
use crate::tiles::CELL;

/// Where a room's own directions point in the maze.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// The tile corner that is its origin.
    pub at: [i32; 2],
    pub u: [i32; 2],
    pub v: [i32; 2],
}
impl Frame {
    /// The frame of a rectangle that `turn`, 0 to 3, turns by right angles and `flip` mirrors, and the size it has from inside.
    pub fn of([x0, z0, x1, z1]: [i32; 4], turn: i32, flip: bool) -> (Self, [i32; 2]) {
        let (w, d) = (x1 - x0, z1 - z0);
        let (at, u, v, size) = match turn.rem_euclid(4) {
            0 => ([x0, z0], [1, 0], [0, 1], [w, d]),
            1 => ([x1, z0], [0, 1], [-1, 0], [d, w]),
            2 => ([x1, z1], [-1, 0], [0, -1], [w, d]),
            _ => ([x0, z1], [0, -1], [1, 0], [d, w]),
        };
        if !flip {
            return (Self { at, u, v }, size);
        }
        let at = [at[0] + u[0] * size[0], at[1] + u[1] * size[0]];
        (Self { at, u: u.map(|n| -n), v }, size)
    }
    pub fn corner(&self, [u, y, v]: [i32; 3]) -> [i32; 3] {
        [self.at[0] + self.u[0] * u + self.v[0] * v, y, self.at[1] + self.u[1] * u + self.v[1] * v]
    }
    pub fn point(&self, p: V3) -> V3 {
        let d = self.way(p);
        [d[0] + f64::from(self.at[0]), d[1], d[2] + f64::from(self.at[1])]
    }
    /// A direction, or a way from one place to another.
    pub fn way(&self, [u, y, v]: V3) -> V3 {
        let [a, b, c, d] = [self.u[0], self.v[0], self.u[1], self.v[1]].map(f64::from);
        [a * u + b * v, y, c * u + d * v]
    }
    fn cuboid(&self, a: [i32; 3], b: [i32; 3]) -> Cuboid {
        cuboid(self.corner(a), self.corner(b))
    }
    /// The axis of the maze that runs along one of the room's own (0 u, 1 y, 2 v).
    fn axis(&self, own: usize) -> usize {
        match own {
            1 => 1,
            _ => [self.u, self.v][own / 2][0].abs().rem_euclid(2) as usize * 2 ^ 2,
        }
    }
    /// The way back from the maze: where a place, x and z, is in the room, u and v.
    pub fn back(&self, [x, z]: [f64; 2]) -> [f64; 2] {
        let (x, z) = (x - f64::from(self.at[0]), z - f64::from(self.at[1]));
        let dot = |a: [i32; 2]| f64::from(a[0]) * x + f64::from(a[1]) * z;
        [dot(self.u), dot(self.v)]
    }
}

/// A round lamp, under water or on a wall.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: V3,
    /// Where it shines.
    pub up: V3,
    pub radius: f64,
    pub glow: u8,
}

/// Something to be found in the maze. See `things.rs`.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub at: V3,
    /// How far it is turned.
    pub turn: f64,
    pub kind: u8,
    /// Which of several looks it has.
    pub look: u8,
}

/// A place from which a room looks good.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub eye: V3,
    pub to: V3,
    /// Height of view, in radians.
    pub fov: f64,
    /// How much there is to see, 1 for a good place.
    pub worth: f64,
}

/// All that is built in one chunk.
pub struct Works {
    pub solid: Solid,
    pub sheets: Vec<Sheet>,
    pub lamps: Vec<Lamp>,
    pub things: Vec<Thing>,
    pub spots: Vec<Spot>,
    pub paints: Vec<Paint>,
    /// Whether this is only to find out where the spots and things are, wherever they may be.
    survey: bool,
}
impl Works {
    pub fn new(at: [i32; 2]) -> Self {
        let (sheets, lamps, things, spots) = (vec![], vec![], vec![], vec![]);
        Self { solid: Solid::new(at), sheets, lamps, things, spots, paints: paints(), survey: false }
    }
    /// Finds all spots and things, but builds nothing.
    pub fn survey() -> Self {
        Self { survey: true, ..Self::new([i32::MIN / 4; 2]) }
    }
    fn owns(&self, p: V3) -> bool {
        self.survey || owns(self.solid.at, p)
    }
    pub fn site(&mut self, frame: Frame, paint: u8) -> Site<'_> {
        Site { works: self, frame, paint }
    }
}

/// Bent sheets are made in parts no longer than this, so that each lies near the chunk it belongs to.
const PART: i32 = 16;
/// How far a rim stands out from the tiles around it.
pub const PROUD: f64 = 0.012;
/// How wide the tiles around an arch are. Wide enough to cover the corners of all tiles that reach into it.
const TRIM: f64 = 1.5;

/// A room under construction.
pub struct Site<'a> {
    pub works: &'a mut Works,
    pub frame: Frame,
    /// What it is covered with (`finish::paint`).
    pub paint: u8,
}

impl Site<'_> {
    /// The same place with another paint.
    pub fn painted(&mut self, paint: u8) -> Site<'_> {
        Site { works: self.works, frame: self.frame, paint }
    }
    /// The same place, but counted from another corner.
    pub fn from(&mut self, u: i32, v: i32) -> Site<'_> {
        let [x, _, z] = self.frame.corner([u, 0, v]);
        Site { works: self.works, frame: Frame { at: [x, z], ..self.frame }, paint: self.paint }
    }
    /// The same place, but what was ahead is now to the right (1), behind (2) or to the left (3).
    pub fn turned(&mut self, quarters: i32) -> Site<'_> {
        let Frame { at, u, v } = self.frame;
        let minus = |a: [i32; 2]| a.map(|n| -n);
        let (u, v) = match quarters.rem_euclid(4) {
            0 => (u, v),
            1 => (minus(v), u),
            2 => (minus(u), minus(v)),
            _ => (v, minus(u)),
        };
        Site { works: self.works, frame: Frame { at, u, v }, paint: self.paint }
    }

    pub fn carve(&mut self, a: [i32; 3], b: [i32; 3]) {
        self.works.solid.carve(self.frame.cuboid(a, b), self.paint);
    }
    /// Something solid that is covered as the room is.
    pub fn fill(&mut self, a: [i32; 3], b: [i32; 3]) {
        self.works.solid.fill(self.frame.cuboid(a, b), 0);
    }
    pub fn fill_with(&mut self, a: [i32; 3], b: [i32; 3], skin: Skin) {
        self.works.solid.fill(self.frame.cuboid(a, b), own(skin));
    }
    /// Another covering for what is solid already.
    pub fn cover(&mut self, a: [i32; 3], b: [i32; 3], skin: Skin) {
        self.works.solid.cover(self.frame.cuboid(a, b), own(skin));
    }
    /// Lines along the floor of a pool.
    pub fn line(&mut self, a: [i32; 3], b: [i32; 3]) {
        let paint = self.paint | LINE;
        self.works.solid.repaint(self.frame.cuboid(a, b), paint);
    }
    /// Makes what is solid there glow, wherever it faces a room.
    pub fn light(&mut self, a: [i32; 3], b: [i32; 3], glow: u8) {
        self.works.solid.cover(self.frame.cuboid(a, b), light(glow));
    }
    /// A light over an opening in the ceiling. `ceiling`: how high that is, `deep`: how far above it the light is.
    pub fn skylight(&mut self, [u0, v0]: [i32; 2], [u1, v1]: [i32; 2], ceiling: i32, deep: i32, glow: u8) {
        self.carve([u0, ceiling, v0], [u1, ceiling + deep, v1]);
        self.light([u0, ceiling + deep, v0], [u1, ceiling + deep + 1, v1], glow);
    }

    fn sheet(&mut self, form: Form, size: [f64; 2], first: [f64; 2], marks: Marks, under: bool) {
        let sheet = Sheet { form, size, first, marks, under };
        if !self.works.survey && self.works.owns(sheet.middle()) {
            self.works.sheets.push(sheet);
        }
    }
    /// What this room covers something with.
    pub fn marks(&self, role: Role) -> Marks {
        let paint = &self.works.paints[self.paint as usize];
        let skin = paint.skins[role as usize];
        let bands = if matches!(role, Role::Wall | Role::PoolWall) { paint.bands } else { 0 };
        [skin.colour, skin.layout, paint.accent, bands]
    }

    /// Carves or fills what is round. `own`: the axis it runs along. `cut` is asked for the middle of each tile, in the room's own
    /// directions: `[u, v]` for what stands upright, otherwise `[u, y]` or `[v, y]`.
    fn round(&mut self, own: usize, a: [i32; 3], b: [i32; 3], cut: impl Fn([f64; 2]) -> Cut) {
        let (frame, axis) = (self.frame, self.frame.axis(own));
        let ask = |p: f64, q: f64| {
            let mut cut = match own {
                1 => cut(frame.back([p, q])),
                // of the two flat places only the one across is known, and only that one is asked for
                _ => cut([frame.back(if axis == 0 { [0., p] } else { [p, 0.] })[if own == 0 { 1 } else { 0 }], q]),
            };
            // it speaks of the axes of the room
            if let Cut::Behind { none, .. } = &mut cut {
                if axis != own {
                    none.swap(0, 2);
                }
            }
            cut
        };
        self.works.solid.round(axis, frame.cuboid(a, b), self.paint, ask);
    }

    /// A round column with a tile for every step around it. `r`: about how thick, half of it.
    pub fn column(&mut self, [u, v]: [f64; 2], r: f64, [y0, y1]: [i32; 2], role: Role) {
        let n = around(r, TAU, 4);
        let [a, b] = [-1., 1.].map(|s| [u, v].map(|c| (c + s * (r + 1.)).floor() as i32));
        self.round(1, [a[0], y0, a[1]], [b[0] + 1, y1, b[1] + 1], |[p, q]| post(r, [p - u, q - v]));
        self.drum([u, v], r, [y0, y1], [0, n], n, true, self.marks(role));
    }
    /// The bent wall of something round and upright: `n` tiles go around it, and it has those from `span[0]` up to `span[1]`.
    #[allow(clippy::too_many_arguments)]
    pub fn drum(
        &mut self,
        [u, v]: [f64; 2],
        radius: f64,
        [y0, y1]: [i32; 2],
        span: [u32; 2],
        n: u32,
        out: bool,
        marks: Marks,
    ) {
        let step = TAU / f64::from(n);
        let under = if y0 < 0 { vec![[y0, y1.min(0)], [0, y1]] } else { vec![[y0, y1]] };
        for [low, high] in under.into_iter().filter(|[a, b]| a < b) {
            for first in (span[0]..span[1]).step_by(PART as usize) {
                let count = (span[1] - first).min(PART as u32);
                let form = Form::Bent {
                    at: self.frame.point([u, f64::from(low), v]),
                    x: self.frame.way([1., 0., 0.]),
                    y: self.frame.way([0., 0., 1.]),
                    v: [0., 1., 0.],
                    radius,
                    from: step * f64::from(first),
                    step,
                    out,
                };
                let size = [f64::from(count), f64::from(high - low)];
                self.sheet(form, size, [f64::from(first), f64::from(low)], marks, low < 0);
            }
        }
    }
    /// Tiles around something round, one row after the other: on a floor (`up` 1) or a ceiling (-1).
    #[allow(clippy::too_many_arguments)]
    pub fn rim(&mut self, [u, v]: [f64; 2], radius: f64, y: f64, up: f64, rows: u32, n: u32, marks: Marks) {
        let step = TAU / f64::from(n);
        for first in (0..n).step_by(PART as usize) {
            let form = Form::Ring {
                at: self.frame.point([u, y + PROUD * up, v]),
                x: self.frame.way([1., 0., 0.]),
                y: self.frame.way([0., 0., 1.]),
                up: [0., up, 0.],
                radius,
                from: step * f64::from(first),
                step,
                row: 1.,
            };
            let count = (n - first).min(PART as u32);
            self.sheet(form, [f64::from(count), f64::from(rows)], [f64::from(first), 0.], marks, y < 0.);
        }
    }
    /// A round hole in the floor, from `y0` up to the floor at `y1`, with two rows of tiles around it.
    pub fn pit(&mut self, at: [f64; 2], r: f64, [y0, y1]: [i32; 2]) {
        self.shaft(at, r, [y0, y1], 2.);
        let n = around(r, TAU, 4);
        let roles = if y1 < 0 { [Role::PoolEdge, Role::PoolFloor] } else { [Role::Edge, Role::Floor] };
        let [edge, floor] = roles.map(|r| self.marks(r));
        self.rim(at, r + 1., f64::from(y1), 1., 1, n, floor);
        self.rim(at, r, f64::from(y1), 1., 1, n, edge);
    }
    /// A round hole in the ceiling at `y0`, up to `y1`. `rows`: how many rows of tiles around it, 2 at least.
    pub fn hood(&mut self, at: [f64; 2], r: f64, [y0, y1]: [i32; 2], rows: u32) {
        self.shaft(at, r, [y0, y1], 2.);
        let ceiling = self.marks(Role::Ceiling);
        self.rim(at, r, f64::from(y0), -1., rows, around(r, TAU, 4), ceiling);
    }
    /// The same without the tiles around it. `trim`: how much of what lies around
    /// it something else covers.
    pub fn shaft(&mut self, [u, v]: [f64; 2], r: f64, [y0, y1]: [i32; 2], trim: f64) {
        let [a, b] = [-1., 1.].map(|s| [u, v].map(|c| (c + s * (r + 3.)).floor() as i32));
        self.round(1, [a[0], y0, a[1]], [b[0] + 1, y1, b[1] + 1], |[p, q]| hole(r, trim, [p - u, q - v], 1));
        let n = around(r, TAU, 4);
        let marks = self.marks(Role::Wall);
        let under = self.marks(Role::PoolWall);
        if y0 < 0 {
            self.drum([u, v], r, [y0, y1.min(0)], [0, n], n, false, under);
        }
        if y1 > 0 {
            self.drum([u, v], r, [y0.max(0), y1], [0, n], n, false, marks);
        }
    }
    /// A round light over an opening in the ceiling.
    pub fn oculus(&mut self, at: [f64; 2], r: f64, ceiling: i32, deep: i32, glow: u8) {
        self.hood(at, r, [ceiling, ceiling + deep], 2);
        let [a, b] = [-1., 1.].map(|s| at.map(|c| (c + s * (r + 1.)).floor() as i32));
        let top = ceiling + deep;
        self.light([a[0], top, a[1]], [b[0] + 1, top + 1, b[1] + 1], glow);
    }

    /// Tiles in the round of an arch, seen from inside. They run from `v0` to `v1`, and the arch from the angle `span[0]` on the
    /// right to `span[1]`. Where it dips into water at `y` 0, it is cut in two.
    fn soffit(&mut self, [u, y]: [f64; 2], radius: f64, [v0, v1]: [i32; 2], span: [f64; 2], marks: [Marks; 2]) {
        let n = f64::from(around(radius, span[1] - span[0], 1));
        let step = (span[1] - span[0]) / n;
        // the tiles where the water stands
        let dips = y + radius * span[0].sin() < -1e-6;
        let wet = if dips { ((-y / radius).asin() - span[0]) / step } else { 0. };
        for v in (v0..v1).step_by(PART as usize) {
            let long = f64::from((v1 - v).min(PART));
            for [a, b] in [[0., wet], [wet, n - wet], [n - wet, n]] {
                if b - a < 1e-6 {
                    continue;
                }
                let under = dips && (b <= wet || a >= n - wet);
                let form = Form::Bent {
                    at: self.frame.point([u, y, f64::from(v)]),
                    x: self.frame.way([1., 0., 0.]),
                    y: [0., 1., 0.],
                    v: self.frame.way([0., 0., 1.]),
                    radius,
                    from: span[0] + step * a,
                    step,
                    out: false,
                };
                self.sheet(form, [b - a, long], [a, f64::from(v)], marks[usize::from(under)], under);
            }
        }
    }
    /// The tiles that stand around an arch, on the wall it is in. `front`: on the side of `v0`.
    fn frame_of(&mut self, [u, y]: [f64; 2], radius: f64, v: i32, front: bool, span: [f64; 2], marks: Marks) {
        let n = around(radius, span[1] - span[0], 1);
        let side = if front { -1. } else { 1. };
        let form = Form::Ring {
            at: self.frame.point([u, y, f64::from(v) + side * PROUD]),
            x: self.frame.way([1., 0., 0.]),
            y: [0., 1., 0.],
            up: self.frame.way([0., 0., side]),
            radius,
            from: span[0],
            step: (span[1] - span[0]) / f64::from(n),
            row: TRIM,
        };
        self.sheet(form, [f64::from(n), 1.], [0., 0.], marks, false);
    }
    /// An opening with a round top through a wall that reaches from `v0` to `v1`. `y`: where it begins, and where it bends. `trims`:
    /// the paint of the rooms on either side, or none if nothing is to be seen of that side.
    pub fn arch(&mut self, [u0, u1]: [i32; 2], [y0, spring]: [i32; 2], [v0, v1]: [i32; 2], trims: [Option<u8>; 2]) {
        self.carve([u0, y0, v0], [u1, spring, v1]);
        let (r, u) = (f64::from(u1 - u0) / 2., f64::from(u0 + u1) / 2.);
        let (y, top) = (f64::from(spring), spring + r.ceil() as i32 + 3);
        self.round(2, [u0 - 3, spring, v0], [u1 + 3, top, v1], |[p, q]| hole(r, TRIM, [p - u, q - y], 2));
        let wall = self.marks(Role::Wall);
        self.soffit([u, y], r, [v0, v1], [0., PI], [wall; 2]);
        for (i, paint) in trims.into_iter().enumerate() {
            let Some(paint) = paint else { continue };
            let marks = self.painted(paint).trim();
            self.frame_of([u, y], r, [v0, v1][i], i == 0, [0., PI], marks);
        }
    }
    /// What the tiles around an arch look like.
    fn trim(&self) -> Marks {
        let paint = &self.works.paints[self.paint as usize];
        [paint.skins[Role::Edge as usize].colour, SQUARE, paint.accent, 0]
    }
    /// A round window in a wall.
    pub fn porthole(&mut self, [u, y]: [f64; 2], r: f64, [v0, v1]: [i32; 2], trims: [Option<u8>; 2]) {
        let [a, b] = [-1., 1.].map(|s| [u, y].map(|c| (c + s * (r + 3.)).floor() as i32));
        self.round(2, [a[0], a[1], v0], [b[0] + 1, b[1] + 1, v1], |[p, q]| hole(r, TRIM, [p - u, q - y], 2));
        let wall = self.marks(Role::Wall);
        self.soffit([u, y], r, [v0, v1], [0., TAU], [wall; 2]);
        for (i, paint) in trims.into_iter().enumerate() {
            let Some(paint) = paint else { continue };
            let mut marks = self.painted(paint).trim();
            marks[1] = MOSAIC;
            self.frame_of([u, y], r, [v0, v1][i], i == 0, [0., TAU], marks);
        }
    }
    /// A round ceiling along `v`, from wall to wall. Below `spring` nothing changes.
    pub fn vault(&mut self, [u0, u1]: [i32; 2], spring: i32, [v0, v1]: [i32; 2], role: Role) {
        let (r, u) = (f64::from(u1 - u0) / 2., f64::from(u0 + u1) / 2.);
        let (y, top) = (f64::from(spring), spring + r.ceil() as i32 + 3);
        self.round(2, [u0 - 3, spring, v0], [u1 + 3, top, v1], |[p, q]| hole(r, 0., [p - u, q - y], 2));
        let marks = self.marks(role);
        self.soffit([u, y], r, [v0, v1], [0., PI], [marks; 2]);
    }
    /// A round tunnel along `v` with a flat floor. `middle`: the height of its middle.
    pub fn tunnel(&mut self, u: f64, middle: f64, r: f64, floor: i32, [v0, v1]: [i32; 2]) {
        let [a, b] = [-1., 1.].map(|s| (u + s * (r + 3.)).floor() as i32);
        let top = (middle + r + 3.).ceil() as i32;
        self.round(2, [a, floor, v0], [b + 1, top, v1], |[p, q]| hole(r, 0., [p - u, q - middle], 2));
        let low = ((f64::from(floor) - middle) / r).asin();
        let marks = [self.marks(Role::Wall), self.marks(Role::PoolWall)];
        self.soffit([u, middle], r, [v0, v1], [low, PI - low], marks);
    }

    /// Steps that lead up along `v`: from `y0`, the floor before the first one, up to `y1`. Each is `rise` high and `tread` deep.
    /// Returns where the last one ends.
    pub fn stairs(&mut self, [u0, u1]: [i32; 2], v0: i32, [y0, y1]: [i32; 2], [rise, tread]: [i32; 2]) -> i32 {
        let count = (y1 - y0) / rise;
        for i in 0..count {
            let v = v0 + i * tread;
            self.fill([u0, y0 - 1, v], [u1, y0 + (i + 1) * rise, v + tread]);
        }
        v0 + count * tread
    }

    /// Where a slide comes out of the wall at `v`: a round hole, and a piece of tube that leans down a little. `tall`: how high the
    /// wall is.
    pub fn tube_end(&mut self, [u, y, v]: V3, tall: i32) {
        let r = 4.4;
        let v = v as i32;
        let [a, b] = [-1., 1.].map(|s| [u, y].map(|c| (c + s * (r + 3.)).floor() as i32));
        self.round(2, [a[0], a[1], v], [b[0] + 1, (b[1] + 1).min(tall), v + 1], |[p, q]| {
            hole(r, TRIM, [p - u, q - y], 2)
        });
        self.works
            .solid
            .cover(self.frame.cuboid([a[0], a[1], v + 1], [b[0] + 1, b[1] + 1, v + 2]), own(skin(NIGHT, SMOOTH)));
        let colour = [YELLOW, CORAL, SKY_BLUE, AQUA][(self.frame.at[0].div_euclid(CELL) as usize) % 4];
        let marks = [colour, SMOOTH, 0, 0];
        let n = around(r, TAU, 4);
        let lean = norm([0., -0.16, -1.]);
        let out = 8.;
        for (radius, outer) in [(r, false), (r + 0.25, true)] {
            for first in (0..n).step_by(PART as usize) {
                let form = Form::Bent {
                    at: self.frame.point([u, y, f64::from(v)]),
                    x: self.frame.way([1., 0., 0.]),
                    y: self.frame.way(norm([0., 1., -0.16])),
                    v: self.frame.way(lean),
                    radius,
                    from: TAU * f64::from(first) / f64::from(n),
                    step: TAU / f64::from(n),
                    out: outer,
                };
                let count = f64::from((n - first).min(PART as u32));
                self.sheet(form, [count, out], [0., 0.], marks, false);
            }
        }
        // its lip
        for first in (0..n).step_by(PART as usize) {
            let form = Form::Ring {
                at: self.frame.point(add([u, y, f64::from(v)], mul(lean, out))),
                x: self.frame.way([1., 0., 0.]),
                y: self.frame.way(norm([0., 1., -0.16])),
                up: self.frame.way(lean),
                radius: r - 0.2,
                from: TAU * f64::from(first) / f64::from(n),
                step: TAU / f64::from(n),
                row: 0.8,
            };
            let count = f64::from((n - first).min(PART as u32));
            self.sheet(form, [count, 1.], [0., 0.], marks, false);
        }
        self.frame_of([u, y], r, v, true, [0., TAU], self.trim());
    }

    /// A lamp in a wall. `way`: where it shines, in the room's own directions.
    pub fn lamp(&mut self, at: V3, way: V3, radius: f64, glow: u8) {
        let lamp = Lamp { at: self.frame.point(at), up: self.frame.way(way), radius, glow };
        if self.works.owns(lamp.at) {
            self.works.lamps.push(lamp);
        }
    }
    pub fn thing(&mut self, at: V3, turn: f64, kind: u8, look: u8) {
        let ahead = self.frame.way(ahead(turn, 0.));
        let thing = Thing { at: self.frame.point(at), turn: turns(ahead)[0], kind, look };
        if self.works.owns(thing.at) {
            self.works.things.push(thing);
        }
    }
    /// A good place for a picture. `fov` is in degrees.
    pub fn spot(&mut self, eye: V3, to: V3, fov: f64, worth: f64) {
        let spot = Spot { eye: self.frame.point(eye), to: self.frame.point(to), fov: fov.to_radians(), worth };
        if self.works.owns(spot.eye) {
            self.works.spots.push(spot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faces::faces;
    use crate::solid::stack;

    #[test]
    fn rooms_can_be_turned_and_mirrored() {
        let rect = [8, 16, 40, 60];
        for turn in 0..4 {
            for flip in [false, true] {
                let (f, [w, d]) = Frame::of(rect, turn, flip);
                let whole = f.cuboid([0, 0, 0], [w, 1, d]);
                assert_eq!((whole.lo, whole.hi), ([8, 0, 16], [40, 1, 60]), "{turn} {flip}");
                for (own, end) in [(0, [1, 0, 0]), (2, [0, 0, 1])] {
                    let (a, b) = (f.corner([0, 0, 0]), f.corner(end));
                    assert_ne!(a[f.axis(own)], b[f.axis(own)], "{turn} {flip} {own}");
                }
                let p = f.point([3., 0., 5.]);
                assert_eq!(f.back([p[0], p[2]]), [3., 5.]);
            }
        }
    }

    /// Builds the same thing turned in every way, and checks that rays cannot get out of the room: all air touches only faces.
    fn closed(build: impl Fn(&mut Site)) {
        for turn in 0..4 {
            for flip in [false, true] {
                let mut works = Works::new([0, 0]);
                let (frame, _) = Frame::of([12, 12, 52, 52], turn, flip);
                build(&mut works.site(frame, 0));
                let flat: f64 = faces(&works.solid, &works.paints).iter().map(|s| s.size[0] * s.size[1]).sum();
                let bent: f64 = works.sheets.iter().map(|s| s.size[0] * s.size[1]).sum();
                assert!(flat > 0. && bent > 0.);
                // turned or not, it is the same room
                let mut plain = Works::new([0, 0]);
                build(&mut plain.site(Frame::of([12, 12, 52, 52], 0, false).0, 0));
                let same: f64 = faces(&plain.solid, &plain.paints).iter().map(|s| s.size[0] * s.size[1]).sum();
                assert_eq!(flat, same, "{turn} {flip}");
            }
        }
    }

    #[test]
    fn what_is_round_is_the_same_whichever_way_it_is_turned() {
        closed(|s| {
            s.carve([0, 1, 0], [40, 12, 20]);
            s.arch([6, 14], [1, 8], [20, 24], [Some(0), None]);
            s.vault([0, 40], 12, [0, 20], Role::Ceiling);
            s.pit([20., 10.], 6., [-8, 1]);
            s.column([33., 10.], 2.5, [1, 30], Role::Wall);
            s.porthole([28., 9.], 4., [20, 24], [Some(0), None]);
        });
        closed(|s| s.tunnel(20., 6., 10., WADE, [0, 40]));
    }

    const WADE: i32 = crate::tiles::WADE;

    #[test]
    fn a_tunnel_is_cut_at_the_water() {
        let mut works = Works::new([0, 0]);
        works.site(Frame::of([0, 0, 64, 64], 0, false).0, 0).tunnel(32., 6., 10., WADE, [10, 20]);
        let ends: Vec<_> =
            works.sheets.iter().map(|s| (s.under, [0., s.size[0]].map(|u| s.point(u, 0.).at[1]))).collect();
        assert_eq!(ends.len(), 3);
        for (under, [a, b]) in ends {
            assert!(if under { a.max(b) < 1e-6 } else { a.abs() + b.abs() < 1e-6 }, "{under} {a} {b}");
        }
        assert!(works.solid.column(32, 15) & stack(-2, 15) == 0);
    }
}
