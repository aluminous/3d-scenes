//! What is solid and what is air in one chunk of the maze, tile by tile. All is solid at first, and rooms are carved out of it.
//! What is round is covered by bent sheets of tiles (`sheet.rs`); the tiles behind them know that they need no faces of their own.

use crate::math::*;
use crate::tiles::{CHUNK, HIGH, LOW};
use crate::track::Step;
use std::collections::HashMap;

/// The chunk knows one tile more on each side, so that it can tell what its own ones touch.
const RIM: i32 = 1;
const SIDE: usize = (CHUNK + 2 * RIM) as usize;
const TALL: usize = (HIGH - LOW) as usize;

/// A box of tiles, from `lo` up to but without `hi`: x, y, z.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cuboid {
    pub lo: [i32; 3],
    pub hi: [i32; 3],
}
/// The box between two corners, in whatever order they come.
pub fn cuboid(a: [i32; 3], b: [i32; 3]) -> Cuboid {
    Cuboid { lo: std::array::from_fn(|i| a[i].min(b[i])), hi: std::array::from_fn(|i| a[i].max(b[i])) }
}
impl Cuboid {
    pub fn empty(&self) -> bool {
        (0..3).any(|i| self.lo[i] >= self.hi[i])
    }
}

/// What becomes of a tile where something round is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cut {
    /// It stays what it is.
    Same,
    Air,
    /// Air that something bent closes in.
    Hollow,
    /// Something bent stands there: what was air is solid now, but has no faces of its own.
    Stands,
    /// It is solid, and something bent covers it. `lined`: along which axes it shows no faces to what the bend closes in, only to
    /// other air; `none`: along which it shows none at all; `peek`: some of it lies on the near side of the bend, so what it touches
    /// must not end here.
    Behind {
        lined: [bool; 3],
        none: [bool; 3],
        peek: bool,
    },
}

/// A tile that a ring of others cuts, as one sees it along `axis` from the side `way` (1 or -1). `line`: as in `sheet::Form::Cut`.
#[derive(Clone, Copy, Debug)]
pub struct Cutout {
    pub at: [i32; 3],
    pub axis: usize,
    pub way: i32,
    pub line: V3,
}

pub struct Solid {
    /// The tile in its corner.
    pub at: [i32; 2],
    pub cutouts: Vec<Cutout>,
    /// One bit for each tile of a column, the lowest first.
    solid: Vec<u128>,
    hollow: Vec<u128>,
    peek: Vec<u128>,
    lined: [Vec<u128>; 3],
    none: [Vec<u128>; 3],
    /// The paint of the room there, for all that faces it.
    paint: Vec<u8>,
    /// What something solid is covered with, if not with the paint of the room it faces (`finish::cover`).
    cover: Vec<u8>,
}

/// The bits of a column's tiles from `a` up to `b`.
pub fn stack(a: i32, b: i32) -> u128 {
    let (a, b) = (a.clamp(LOW, HIGH) - LOW, b.clamp(LOW, HIGH) - LOW);
    if a >= b {
        0
    } else {
        (u128::MAX >> (128 - (b - a))) << a
    }
}

impl Solid {
    pub fn new(at: [i32; 2]) -> Self {
        let all = |bits| vec![bits; SIDE * SIDE];
        Self {
            at,
            cutouts: vec![],
            solid: all(u128::MAX),
            hollow: all(0),
            peek: all(0),
            lined: [all(0), all(0), all(0)],
            none: [all(0), all(0), all(0)],
            paint: vec![0; SIDE * SIDE * TALL],
            cover: vec![0; SIDE * SIDE * TALL],
        }
    }

    /// The place of a column in the lists.
    fn index(&self, x: i32, z: i32) -> usize {
        ((z - self.at[1] + RIM) * SIDE as i32 + x - self.at[0] + RIM) as usize
    }
    /// The part of a box that this chunk knows.
    fn within(&self, b: Cuboid) -> Cuboid {
        let [x, z] = self.at;
        let (lo, hi) = ([x - RIM, LOW, z - RIM], [x + CHUNK + RIM, HIGH, z + CHUNK + RIM]);
        Cuboid { lo: std::array::from_fn(|i| b.lo[i].max(lo[i])), hi: std::array::from_fn(|i| b.hi[i].min(hi[i])) }
    }
    /// Whether anything in this box can matter here.
    pub fn knows(&self, b: Cuboid) -> bool {
        !self.within(b).empty()
    }

    /// Some tiles of a column, one above the other. `coat`: the paint of the room and the covering of what is solid.
    fn set(&mut self, i: usize, [y0, y1]: [i32; 2], cut: Cut, coat: [Option<u8>; 2]) {
        let mut bits = stack(y0, y1);
        let (solid, lined, none, peek) = match cut {
            Cut::Same => return,
            Cut::Air | Cut::Hollow => (false, [false; 3], [false; 3], false),
            Cut::Behind { lined, none, peek } => (true, lined, none, peek),
            Cut::Stands => {
                bits &= !self.solid[i];
                (true, [false; 3], [true; 3], true)
            }
        };
        let put = |to: &mut u128, on: bool| *to = if on { *to | bits } else { *to & !bits };
        put(&mut self.solid[i], solid);
        put(&mut self.hollow[i], cut == Cut::Hollow);
        put(&mut self.peek[i], peek);
        for axis in 0..3 {
            put(&mut self.lined[axis][i], lined[axis]);
            put(&mut self.none[axis][i], none[axis]);
        }
        if cut == Cut::Stands {
            return;
        }
        let place = i * TALL + (y0 - LOW) as usize..i * TALL + (y1 - LOW) as usize;
        for (to, with) in [&mut self.paint, &mut self.cover].into_iter().zip(coat) {
            if let Some(with) = with {
                to[place.clone()].fill(with);
            }
        }
    }
    fn all(&mut self, b: Cuboid, cut: Cut, coat: [Option<u8>; 2]) {
        let b = self.within(b);
        if b.empty() {
            return;
        }
        for z in b.lo[2]..b.hi[2] {
            for x in b.lo[0]..b.hi[0] {
                self.set(self.index(x, z), [b.lo[1], b.hi[1]], cut, coat);
            }
        }
    }

    /// Makes room. `paint`: what the walls around it are covered with.
    pub fn carve(&mut self, b: Cuboid, paint: u8) {
        self.all(b, Cut::Air, [Some(paint), Some(0)]);
    }
    /// Puts something solid there. `cover`: what it is covered with, 0 for the paint of the room it stands in.
    pub fn fill(&mut self, b: Cuboid, cover: u8) {
        self.all(b, Cut::Behind { lined: [false; 3], none: [false; 3], peek: false }, [None, Some(cover)]);
    }
    /// Gives all that is solid there another covering.
    pub fn cover(&mut self, b: Cuboid, cover: u8) {
        self.coat(b, |s| &mut s.cover, cover);
    }
    /// Gives the room there another paint.
    pub fn repaint(&mut self, b: Cuboid, paint: u8) {
        self.coat(b, |s| &mut s.paint, paint);
    }
    fn coat(&mut self, b: Cuboid, which: impl Fn(&mut Self) -> &mut Vec<u8>, with: u8) {
        let b = self.within(b);
        if b.empty() {
            return;
        }
        for z in b.lo[2]..b.hi[2] {
            for x in b.lo[0]..b.hi[0] {
                let i = self.index(x, z) * TALL;
                which(self)[i + (b.lo[1] - LOW) as usize..i + (b.hi[1] - LOW) as usize].fill(with);
            }
        }
    }
    /// Something that looks the same all along `axis` (0 x, 1 y, 2 z). `cut` is asked for the middle of each tile across it: x and z
    /// for what stands upright, otherwise the other flat one and y.
    pub fn round(&mut self, axis: usize, b: Cuboid, paint: u8, cut: impl Fn(f64, f64) -> Cut) {
        let b = self.within(b);
        if b.empty() {
            return;
        }
        let mid = |n: i32| f64::from(n) + 0.5;
        let coat = [Some(paint), Some(0)];
        if axis == 1 {
            for z in b.lo[2]..b.hi[2] {
                for x in b.lo[0]..b.hi[0] {
                    self.set(self.index(x, z), [b.lo[1], b.hi[1]], cut(mid(x), mid(z)), coat);
                }
            }
            return;
        }
        let across = 2 - axis;
        for a in b.lo[across]..b.hi[across] {
            for y in b.lo[1]..b.hi[1] {
                let cut = cut(mid(a), mid(y));
                if cut == Cut::Same {
                    continue;
                }
                for along in b.lo[axis]..b.hi[axis] {
                    let (x, z) = if axis == 0 { (along, a) } else { (a, along) };
                    self.set(self.index(x, z), [y, y + 1], cut, coat);
                }
            }
        }
    }

    /// The same for something round that winds its `way` through a box. `cut` is told how far the middle of a tile is from the way, if
    /// it is no farther than `reach`, and how far beyond the nearer end of the way, which is less than 0 for all that lies beside it.
    pub fn along(&mut self, b: Cuboid, way: &[Step], reach: f64, paint: u8, cut: impl Fn(f64, f64) -> Cut) {
        let around = |p: V3| {
            let near = cuboid(p.map(|v| (v - reach).floor() as i32), p.map(|v| (v + reach).ceil() as i32));
            Cuboid {
                lo: std::array::from_fn(|i| near.lo[i].max(b.lo[i])),
                hi: std::array::from_fn(|i| near.hi[i].min(b.hi[i])),
            }
        };
        let mid = |n: i32| f64::from(n) + 0.5;
        // how far away the nearest step is, and which one that is
        let mut near: HashMap<[i32; 3], (f64, usize)> = HashMap::new();
        for (i, p) in way.iter().map(|s| s.at).enumerate() {
            let b = self.within(around(p));
            if b.empty() {
                continue;
            }
            for z in b.lo[2]..b.hi[2] {
                for y in b.lo[1]..b.hi[1] {
                    for x in b.lo[0]..b.hi[0] {
                        let far = len(sub([x, y, z].map(mid), p));
                        let least = near.entry([x, y, z]).or_insert((f64::MAX, 0));
                        if far < least.0 {
                            *least = (far, i);
                        }
                    }
                }
            }
        }
        for ([x, y, z], (far, i)) in near {
            // only near an end anything is beyond it: a way that goes round and round crosses the plane of its end again and again
            let along = dot(sub([x, y, z].map(mid), way[i].at), way[i].way);
            let beyond = if i == 0 { -along } else { f64::MIN };
            let cut = cut(far, if i + 1 == way.len() { along.max(beyond) } else { beyond });
            self.set(self.index(x, z), [y, y + 1], cut, [Some(paint), Some(0)]);
        }
    }

    /// Cuts the flat tiles around something round, so that none of them reaches into it. `mid`: its middle, on the faces that look along
    /// `up`. The cuts lie under the ring around it, which is `trim` wide.
    pub fn trim(&mut self, mid: V3, up: V3, r: f64, trim: f64) {
        let axis = if up[0].abs() > 0.5 { 0 } else { 2 };
        let (across, way) = (2 - axis, up[axis].signum() as i32);
        let around = |c: f64| (c - r - 2.).floor() as i32..(c + r + 2.).ceil() as i32;
        for (y, side) in around(mid[1]).flat_map(|y| around(mid[across]).map(move |side| (y, side))) {
            let mut at = [0, y, 0];
            (at[axis], at[across]) = (mid[axis].round() as i32 - way.max(0), side);
            let off = [f64::from(side) + 0.5 - mid[across], f64::from(y) + 0.5 - mid[1]];
            let (near, far) = reaches(off);
            let ours = [0, 2].iter().all(|&i| (0..CHUNK).contains(&(at[i] - self.at[i / 2])));
            if !ours || near >= r || far <= r + trim {
                continue;
            }
            // straight across the way out, which hardly differs from the ring over the width of a tile
            let [a, b] = off.map(|v| v / off[0].hypot(off[1]));
            let line = [a, b, r + trim / 2. - a * (off[0] - 0.5) - b * (off[1] - 0.5)];
            self.cutouts.push(Cutout { at, axis, way, line });
        }
    }
    /// Whether a tile still has that cut, and one sees it.
    pub fn is_cut(&self, cut: &Cutout) -> bool {
        let [x, y, z] = cut.at;
        let (i, bit) = (self.index(x, z), stack(y, y + 1));
        let to = if cut.axis == 0 { [x + cut.way, z] } else { [x, z + cut.way] };
        self.solid[i] & self.none[cut.axis][i] & !self.column(to[0], to[1]) & bit != 0
    }

    /// The solid tiles of a column, one bit each. It may lie one tile outside.
    pub fn column(&self, x: i32, z: i32) -> u128 {
        self.solid[self.index(x, z)]
    }
    /// Where faces show: in air, and in what is only partly solid.
    pub fn bare(&self, x: i32, z: i32) -> u128 {
        let i = self.index(x, z);
        !self.solid[i] | self.peek[i]
    }
    /// The solid tiles of a column that show a face to those of the column at `to`, along the x (0) or z (2) axis.
    pub fn beside(&self, axis: usize, [x, z]: [i32; 2], to: [i32; 2]) -> u128 {
        let (i, j) = (self.index(x, z), self.index(to[0], to[1]));
        self.show(axis, i, [self.solid[j], self.hollow[j], self.peek[j]])
    }
    /// The same for the one above (`way` 1) or below (-1).
    pub fn stacked(&self, x: i32, z: i32, way: i32) -> u128 {
        let i = self.index(x, z);
        // beyond the ends all is solid
        let next = |bits: u128, end: u128| if way > 0 { (bits >> 1) | (end << 127) } else { (bits << 1) | end };
        self.show(1, i, [next(self.solid[i], 1), next(self.hollow[i], 0), next(self.peek[i], 0)])
    }
    /// Which solid tiles of a column show a face to others that are solid, hollow and peek as given. Two that peek around the same
    /// bend lie behind the same sheet: there is nothing to be seen between them.
    fn show(&self, axis: usize, i: usize, [solid, hollow, peek]: [u128; 3]) -> u128 {
        let bare = !solid | (peek & !self.peek[i]);
        let covered = self.none[axis][i] | (self.lined[axis][i] & (solid | hollow));
        self.solid[i] & bare & !covered
    }
    fn tile(&self, [x, y, z]: [i32; 3]) -> usize {
        self.index(x, z) * TALL + (y.clamp(LOW, HIGH - 1) - LOW) as usize
    }
    pub fn paint_at(&self, at: [i32; 3]) -> u8 {
        self.paint[self.tile(at)]
    }
    pub fn cover_at(&self, at: [i32; 3]) -> u8 {
        self.cover[self.tile(at)]
    }
}

/// How far the nearest and the farthest part of a tile are from the origin. `a`, `b`: its middle.
fn reaches([a, b]: [f64; 2]) -> (f64, f64) {
    let near = (a.abs() - 0.5).max(0.).hypot((b.abs() - 0.5).max(0.));
    (near, (a.abs() + 0.5).hypot(b.abs() + 0.5))
}
/// How something round meets the tiles, for a hole of radius `r` around the origin. `a`, `b`: the middle of a tile. `trim`: how wide
/// the sheet is that lies around its rim, 0 for none. `across`: the axes across it, `along` the one it runs along.
pub fn hole(r: f64, trim: f64, [a, b]: [f64; 2], along: usize) -> Cut {
    let (near, far) = reaches([a, b]);
    if a.hypot(b) < r {
        return Cut::Hollow;
    }
    if near > r + 1.5 && far > r + trim {
        return Cut::Same;
    }
    let mut none = [false; 3];
    // what the sheet does not hide must not reach into the hole: it is cut (`Solid::trim`)
    none[along] = trim > 0. && (far <= r + trim || near < r);
    Cut::Behind { lined: [0, 1, 2].map(|axis| axis != along), none, peek: near < r }
}
/// The same for something solid.
pub fn post(r: f64, [a, b]: [f64; 2]) -> Cut {
    if a.hypot(b) < r {
        Cut::Stands
    } else {
        Cut::Same
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms_are_carved_only_where_they_are() {
        let mut s = Solid::new([64, -64]);
        s.carve(cuboid([60, -2, -70], [70, 10, -60]), 7);
        assert_eq!(s.column(64, -64), !stack(-2, 10));
        assert_eq!(s.column(63, -65), !stack(-2, 10));
        assert_eq!(s.column(70, -64), u128::MAX);
        assert_eq!((s.paint_at([64, 3, -64]), s.paint_at([64, 10, -64])), (7, 0));
        s.fill(cuboid([64, 0, -64], [65, 40, -63]), 3);
        assert_eq!((s.paint_at([64, 3, -64]), s.cover_at([64, 3, -64])), (7, 3));
        assert_eq!(s.column(64, -64), !stack(-2, 0));
        assert_eq!(stack(LOW, HIGH), u128::MAX);
        assert_eq!(stack(4, 4), 0);
        assert!(!s.knows(cuboid([0, 0, 0], [5, 5, 5])));
    }

    #[test]
    fn nothing_solid_is_left_in_a_hole() {
        let (mut s, r) = (Solid::new([0, 0]), 9.3);
        s.round(1, cuboid([10, -8, 10], [40, 2, 40]), 1, |x, z| hole(r, 2., [x - 25., z - 25.], 1));
        for z in 0..CHUNK {
            for x in 0..CHUNK {
                let d = (f64::from(x) + 0.5 - 25.).hypot(f64::from(z) + 0.5 - 25.);
                assert_eq!(s.column(x, z) & stack(-8, 2) == 0, d < r, "{x} {z}");
                // a tile that has a top must not reach into the hole
                let corner = (f64::from(x).max(25.).min(f64::from(x) + 1.) - 25.)
                    .hypot(f64::from(z).max(25.).min(f64::from(z) + 1.) - 25.);
                if s.stacked(x, z, 1) & stack(0, 1) != 0 {
                    assert!(corner >= r, "{x} {z} at {corner}");
                }
            }
        }
    }
}
