//! The tableland (`bedrock.rs`), and what the ages have left of it: walls, mesas and towers of sandstone, whose feet lie under
//! the sand. All over a land the same layers lie one on the other: thick ones that stand as walls, thin ones that crumble
//! into a slope, thick ones again, and pale ones at the top, which wear into domes. Joints cut each piece into columns that
//! bulge out between them. Unlike smaller rocks (`rocks.rs`) such a piece is not a heap of blocks but one surface without a
//! hole: that of all points that are as far behind the face of the wall as the weather has got there.

use crate::bedrock::{noise, soft};
use crate::crags::{Spot, Wall};
use crate::land::Land;
use crate::lens::{cross, dot, unit, V3};
use crate::rocks::{
    again, bytes, cut, hash, pieces, rolls, stir, Corner, Dice, Ground, Has, Heap, Lying, Outcrop, Part, Place, Poly,
    Raster, NONE, STONES,
};
use crate::work::Work;

/// A piece of the tableland between four joints.
#[derive(Clone, Copy, Debug)]
pub struct Mesa {
    /// Where the joints cross, against its middle, round to the left. The second and the fourth side run along the tableland.
    pub corners: [[f32; 2]; 4],
    /// How far its wall stands back from each joint, from one corner to the next, in meters.
    pub back: [f32; 4],
    /// Where the weather gets at it from the side. Beyond the others the next piece is close.
    pub free: [bool; 4],
    /// How high the lowest layer lies at its middle, and how that rises toward x and y.
    pub foot: f32,
    pub dip: [f32; 2],
    /// How much of the layers is still there, in meters from the lowest one, and how much there was.
    pub kept: f32,
    pub tall: f32,
    /// See `Bedrock::units`.
    pub units: [f32; 3],
    /// How much longer than others the weather has been at it, 0 to 1.
    pub old: f32,
    /// The number of its layers, and after how many meters the land begins anew.
    pub strata: u32,
    pub side: f32,
}

/// Layers without a parting between them, that stand and fall together.
struct Pack {
    from: f32,
    to: f32,
    /// 0: thick and dark. 1: pale, worn round. 2: thin ones.
    kind: u32,
    /// Packs with the same number have the same joints, about so far apart.
    joints: u32,
    apart: f32,
    /// How far it stands back from what lies below, more or less, how round its lower and its upper edge are, and how deep
    /// the groove is where it begins. All in meters.
    ledge: f32,
    round: [f32; 2],
    groove: f32,
}

/// All packs, from the lowest up.
pub struct Layers(Vec<Pack>);

/// How far a round edge has gone back `at` so many meters from where it ends. `r`: how round it is.
fn bent(at: f32, r: f32) -> f32 {
    if at >= r {
        return 0.;
    }
    let v = 1. - at.max(0.) / r;
    r * (1. - (1. - v * v).sqrt())
}

/// The smaller one, without an edge where they are the same.
fn least(a: f32, b: f32, round: f32) -> f32 {
    let near = (round - (a - b).abs()).max(0.);
    a.min(b) - near * near / (4. * round)
}

impl Mesa {
    /// Against one of 100 m.
    fn size(&self) -> f32 {
        self.tall / 100.
    }

    /// The same piece where the land has gone round (`rocks::again`): some have lost more there. It has the number `number`.
    pub fn again(self, number: usize, seed: u32) -> Self {
        let own = hash(number as i32, seed as i32, 517);
        if seed == 0 || own > 0.45 {
            return self;
        }
        let less = self.units[if own < 0.2 { 0 } else { 2 }] * self.tall;
        Self { kept: self.kept.min(less), ..self }
    }

    /// Where the pale layers begin.
    fn domes(&self) -> f32 {
        self.units[2] * self.tall
    }

    pub fn layers(&self) -> Layers {
        let mut dice = Dice::new(stir(self.strata as i32, 17, 5));
        let size = self.size();
        let less = size.sqrt();
        let ends = [self.units[0], self.units[1], self.units[2], 1.].map(|u| u * self.tall);
        let mut packs = Vec::<Pack>::new();
        // where it stands on lower ground, more of the lowest looks out
        let mut w = -0.5 * self.tall;
        let (mut joints, mut apart, mut last) = (0, 0., 9);
        while w < ends[3] - 0.01 {
            let unit = ends.iter().position(|e| w < e - 0.01).unwrap_or(3);
            let [thick, wide] = match unit {
                1 => [less * dice.between(1.4, 3.6), size * dice.between(4., 6.5)],
                3 => [less * dice.between(8., 15.), size * dice.between(12., 19.)],
                _ => [less * dice.between(8., 21.), size * dice.between(8., 14.)],
            };
            // the last pack of its kind ends where they end
            let left = ends[unit] - w;
            let thick = if thick > 0.6 * left { left } else { thick };
            // most joints go on into the next pack
            if unit != last || dice.roll() < 0.25 {
                (joints, apart) = (joints + 1, wide);
            }
            let ledge = match unit {
                1 => 1.05 * thick,
                3 if last == 3 => 0.,
                _ => size * (0.4 + 4.2 * dice.roll().powi(2)),
            };
            last = unit;
            let mut round = |share: f32| (share * thick * dice.between(0.6, 1.3)).clamp(0.3, 3.4 * size);
            let round = [round(0.10), round(0.26)];
            packs.push(Pack {
                from: w,
                to: w + thick,
                kind: [0, 2, 0, 1][unit],
                joints,
                apart,
                ledge,
                round,
                groove: size * (0.4 + 2.4 * dice.roll().powi(2)) * if unit == 1 { 0.4 } else { 1. },
            });
            w += thick;
        }
        Layers(packs)
    }

    /// A number from 0 to 1 that changes from place to place, in the same way on all pieces. `at`: where the middle of this one
    /// is on the land; `long`: in meters, if it were 100 m high.
    fn on(&self, at: [f32; 2], p: [f32; 2], long: f32, k: u32) -> f32 {
        let round = (self.side / (long * self.size())).round().max(1.);
        let [x, y] = [0, 1].map(|i| (at[i] + p[i]) / self.side * round);
        0.5 + 0.5 * noise(x, y, round as i32, self.strata.wrapping_mul(73).wrapping_add(k))
    }

    /// How much the weather has got at it at a point, 0 to 1: here a wall still stands upright, and there all of it has worn
    /// back into steps up to a narrow peak.
    fn worn(&self, at: [f32; 2], p: [f32; 2]) -> f32 {
        soft(0.28, 0.74, self.on(at, p, 145., 7) + 0.25 * self.old)
    }

    /// How far a point lies behind the face of the free walls, behind the clefts, and behind the joints that never opened: less
    /// than 0 beyond them.
    fn behind(&self, at: [f32; 2], p: [f32; 2]) -> [f32; 3] {
        self.behind_as(at, p, p)
    }

    /// The same if walls went on straight from how they lie at the point `r`.
    fn behind_as(&self, at: [f32; 2], p: [f32; 2], r: [f32; 2]) -> [f32; 3] {
        let size = self.size();
        // joints are straight for some tens of meters only
        let bent = |k: u32| size * (17. * (self.on(at, r, 105., k) - 0.5) + 6. * (self.on(at, r, 37., k + 1) - 0.5));
        let q = [p[0] + bent(50), p[1] + bent(52)];
        // bays and spurs, which go on from one piece to the next
        let bays = size * (38. * (self.on(at, r, 62., 1) - 0.5) + 15. * (self.on(at, r, 23., 2) - 0.5));
        let mut out = [1e3f32; 3];
        let far: [f32; 4] = std::array::from_fn(|k| {
            let (a, b) = (self.corners[k], self.corners[(k + 1) % 4]);
            let (x, y) = (b[0] - a[0], b[1] - a[1]);
            let far = (x * (q[1] - a[1]) - y * (q[0] - a[0])) / x.hypot(y).max(1e-6);
            // a cleft is broad here and narrow there
            let wide = |b: f32| if b < 1. { b } else { b * (0.35 + 1.3 * self.on(at, r, 80., 54)) };
            let far = far - if self.free[k] { (self.back[k] + bays).max(0.5) } else { wide(self.back[k]) };
            let kind = if self.free[k] { 0 } else { 1 + usize::from(self.back[k] < 1.) };
            out[kind] = out[kind].min(far);
            far
        });
        for k in 0..4 {
            let (a, b) = (far[k], far[(k + 1) % 4]);
            let r = 27. * size;
            // corners that stand free are worn round
            if self.free[k] && self.free[(k + 1) % 4] && a < r && b < r {
                out[0] = out[0].min(r - (r - a).hypot(r - b));
            }
        }
        out
    }

    /// How broad the ledge below a pack is at a point: some are broad here and gone there. `worn`: see there.
    fn ledge(&self, layers: &Layers, k: usize, at: [f32; 2], p: [f32; 2], worn: f32) -> f32 {
        let here = (2.4 * self.on(at, p, 31., 10 + k as u32) - 0.3).max(0.05);
        layers.0[k].ledge * here * (0.8 + 2.8 * worn) + 4. * self.size() * worn * here
    }

    /// How high it is where nothing but its top was worn: domes, so far behind the edge of their foot, or what is flat.
    fn cap(&self, at: [f32; 2], p: [f32; 2], behind: f32) -> f32 {
        if self.kept > self.domes() + 0.01 {
            let high = (self.tall - self.domes()) * (0.40 + 0.60 * self.on(at, p, 44., 90));
            let t = 1. - (behind / (24. * self.size())).clamp(0., 1.);
            self.domes() + high * (1. - t * t).sqrt()
        } else {
            // it was not worn down everywhere by as much
            self.kept - 11. * self.size() * (self.on(at, p, 26., 91) - 0.5).max(0.)
        }
    }

    /// How high its layers lie at a point, against its foot at the middle.
    fn lies(&self, p: [f32; 2]) -> f32 {
        self.foot + self.dip[0] * p[0] + self.dip[1] * p[1]
    }

    /// The height of the rock at a point, roughly. `NONE`: there is none. `p`: against its middle.
    pub fn top(&self, layers: &Layers, at: [f32; 2], p: [f32; 2]) -> f32 {
        self.top_after(layers, at, p, self.behind(at, p), 0.)
    }

    /// The same if its walls stood so much farther back, and those of its clefts a third of that. `behind`: see there.
    fn top_after(&self, layers: &Layers, at: [f32; 2], p: [f32; 2], behind: [f32; 3], back: f32) -> f32 {
        let [free, cleft, shut] = behind;
        if free < back || cleft < back / 3. || shut < 0. {
            return NONE;
        }
        let (mut left, worn) = (free - back, self.worn(at, p));
        for (k, pack) in layers.0.iter().enumerate().take_while(|(_, l)| l.from < self.kept.min(self.domes()) - 0.01) {
            left -= self.ledge(layers, k, at, p, worn);
            if left < 0. {
                return self.lies(p) + pack.from;
            }
        }
        self.lies(p) + self.cap(at, p, left)
    }

    /// The height of the rock as the wind meets it: without ledges, and all one where joints never opened. On a grid with so
    /// large cells a wall would be a row of steps, so it rises within a few of them. `NONE`: there is none.
    pub fn bulk(&self, at: [f32; 2], p: [f32; 2], cell: f32) -> f32 {
        let [free, cleft, shut] = self.behind(at, p);
        let far = free.min(cleft);
        if far < 0. || shut < -0.75 * cell {
            return NONE;
        }
        let cap = if self.kept > self.domes() + 0.01 {
            let t = 1. - (far / (30. * self.size())).min(1.);
            self.domes() + 0.8 * (self.tall - self.domes()) * (1. - t * t)
        } else {
            0.97 * self.kept
        };
        self.lies(p) + cap.min((4. - 2.6 * self.worn(at, p)) * (far + 0.5 * cell))
    }

    /// No point of it is higher than this.
    pub fn highest(&self, p: [f32; 2]) -> f32 {
        self.lies(p) + self.kept
    }

    /// How far away it is from a point, or a little less; 0 inside. `p`: against its middle.
    pub fn nearest(&self, p: [f32; 2]) -> f32 {
        (-self.quad().inside(p).0).max(0.)
    }

    /// How far from its middle it reaches to the right and up, seen from above.
    pub fn aside(&self) -> [f32; 2] {
        let corners = self.quad().0;
        [0, 1].map(|k| corners.iter().map(|c| c[k].abs()).fold(0., f32::max))
    }

    /// How far from its middle it reaches.
    pub fn reach(&self) -> f32 {
        self.quad().0.iter().map(|c| c[0].hypot(c[1])).fold(0., f32::max)
    }

    /// Four corners round all of it: joints are bent (`behind`), so it reaches beyond its own here and there.
    fn quad(&self) -> Poly {
        let least = self.corners.iter().map(|c| c[0].hypot(c[1])).fold(f32::MAX, f32::min);
        let more = 1. + 9. * self.size() / least.max(1.);
        Poly(self.corners.iter().map(|c| c.map(|v| v * more)).collect())
    }
}

/// How high the tableland stands beside a piece of it, and up to which height there is rock whatever the weather has done to
/// it. `like`: on which grid, with that piece in its middle; `round`: how often the land has gone round there.
pub(crate) async fn beside(o: &Outcrop, round: [i32; 2], land: &Land, like: &Raster, work: &mut Work) -> [Raster; 2] {
    let side = land.levels[0].side();
    // nobody needs to know it as exactly as the piece itself
    let long = [0, 1].map(|k| like.n[k] as f32 * like.cell);
    let cell = o.mesa.map_or(1., |m| 0.022 * m.tall).max(like.cell);
    let mut rough = Raster::new(like.from, [0, 1].map(|k| like.from[k] + long[k]), cell, NONE);
    let mut sure = rough.clone();
    let middle = [0, 1].map(|k| like.from[k] + long[k] / 2.);
    // all of them have the same layers
    let mut layers = None;
    for (number, n) in land.outcrops.iter().enumerate() {
        let Some(m) = &n.mesa else { continue };
        // against the middle of the grid, where `o` is
        let turns = [0, 1].map(|k| ((n.at[k] - o.at[k]) / side).round());
        let by = [0, 1].map(|k| n.at[k] - o.at[k] - turns[k] * side);
        let m = m.again(number, again([0, 1].map(|k| round[k] - turns[k] as i32)));
        let layers = layers.get_or_insert_with(|| m.layers());
        let own = by[0].hypot(by[1]) < 1.;
        let quad = m.quad();
        let reach = m.aside();
        if own || (0..2).any(|k| by[k].abs() > reach[k] + long[k] / 2.) {
            continue;
        }
        let at = [0, 1].map(|k| middle[k] + by[k]);
        let [a, b, c, d] = rough.cells([0, 1].map(|k| at[k] - reach[k]), [0, 1].map(|k| at[k] + reach[k]));
        for j in c..=d {
            work.step(1 + (b - a) as u32 / 2).await;
            for i in a..=b {
                let i = j * rough.n[0] + i;
                let p = rough.point(i);
                let p = [p[0] - at[0], p[1] - at[1]];
                // however its walls are bent, nothing of it stands so far out
                if quad.inside(p).0 < -17. * m.size() {
                    continue;
                }
                let behind = m.behind(n.at, p);
                let top = |back: f32| m.top_after(layers, n.at, p, behind, back * m.tall);
                rough.v[i] = rough.v[i].max(top(0.));
                sure.v[i] = sure.v[i].max(top(0.12) - 0.10 * m.tall);
            }
        }
    }
    let mut all = Raster { from: like.from, cell: like.cell, n: like.n, v: vec![NONE; like.v.len()] };
    for (i, some) in all.v.chunks_mut(256).enumerate() {
        work.step(14).await;
        for (k, v) in some.iter_mut().enumerate() {
            *v = rough.at(like.point(i * 256 + k));
        }
    }
    [all, sure]
}

// ───── the surface ─────

/// What does not change with height, for each point of a grid.
struct Plan {
    n: [usize; 2],
    from: [f32; 2],
    cell: f32,
    points: Vec<Column>,
}

/// One point seen from above.
#[derive(Clone, Copy, Default)]
struct Column {
    /// How far it lies behind the free walls, behind the clefts to the next pieces, and behind the joints that never opened.
    free: f32,
    cleft: f32,
    shut: f32,
    /// How high the next piece is beyond such a joint. What stands higher is worn, and stands back by so much.
    beyond: f32,
    back: f32,
    /// How thick the slab was that came off this tower, and the middle of the block that we are at.
    off: f32,
    middle: [f32; 2],
    /// `free` and `cleft` where the face of the wall is bent as smoothly as the joints are.
    smooth: [f32; 2],
    /// Beside the oldest joints water has cut gaps here and there: how far beside one it lies, how wide that is, and above
    /// which height. Less than 0: it is in no tower.
    beside: f32,
    gap: f32,
    gully: f32,
    /// How much lower this tower is than others.
    lower: f32,
    /// How long the weather has been at it (`Mesa::worn`).
    worn: f32,
    /// How high the sand is, and the rock, if only its top was worn.
    sand: f32,
    cap: f32,
    /// Unevenness of the wall in two parts, and how deep it is hollowed out where sand flies against its foot.
    rough: [f32; 2],
    foot: f32,
    /// How far the wall has stepped back up to the pack that we are at. And there: how far the weather has got in along the
    /// joints, which block that is in, how much deeper that lies than its neighbors, and how long ago it broke.
    stepped: f32,
    groove: f32,
    block: u32,
    relief: f32,
    age: f32,
    /// How much lower the top is toward the joints of its block, and how high the rock is here.
    round: f32,
    top: f32,
}

/// One point of the grid.
#[derive(Clone, Copy, Default)]
struct Point {
    /// How far inside the rock it lies, in meters, less than 0 outside; and the same as `Stands::keep` wants to know it.
    inside: f32,
    thick: f32,
    /// How much of the sky a hollow there lets in, and how long ago it broke.
    open: f32,
    age: f32,
}

impl Plan {
    fn point(&self, i: usize) -> [f32; 2] {
        [self.from[0] + (i % self.n[0]) as f32 * self.cell, self.from[1] + (i / self.n[0]) as f32 * self.cell]
    }

    /// Goes to all points in a shape, with how far inside each lies and which side is closest.
    async fn each(&mut self, p: &Poly, work: &mut Work, mut what: impl FnMut(&mut Column, [f32; 2], f32, usize)) {
        let [from, to] = p.ends();
        let on = |v: f32, k: usize| ((v - self.from[k]) / self.cell).clamp(0., self.n[k] as f32 - 1.);
        let [a, b, c, d] =
            [on(from[0], 0).ceil(), on(to[0], 0), on(from[1], 1).ceil(), on(to[1], 1)].map(|v| v as usize);
        for y in c..=d {
            for x in a..=b {
                let i = y * self.n[0] + x;
                let at = self.point(i);
                let (far, side) = p.inside(at);
                if far >= 0. {
                    what(&mut self.points[i], at, far, side);
                }
            }
            work.step(1 + (b.max(a) - a) as u32 / 8).await;
        }
    }
}

/// Cuts a shape along two sets of joints until no piece is much wider than that.
fn split(all: Poly, joints: &[[f32; 2]; 2], wide: f32, dice: &mut Dice) -> Vec<Poly> {
    let (mut left, mut done) = (vec![all], vec![]);
    while let Some(p) = left.pop() {
        let long = joints.map(|w| p.long(w)).map(|l| l[1] - l[0]);
        if long[0].max(long[1]) < wide * dice.between(0.7, 1.7) {
            done.push(p);
        } else {
            left.extend(cut(&p, joints, dice).into_iter().filter(|p| p.0.len() > 2));
        }
    }
    done
}

/// Where rock and sand meet round a piece, for so many ways from its middle outward. That is found out for each way as soon as
/// somebody asks: from far away hardly any stone is there to lie on it.
struct Foot<'a> {
    m: &'a Mesa,
    layers: Layers,
    at: [f32; 2],
    ground: Ground<'a>,
    /// None where it goes on in the next piece.
    ways: [Option<Option<[f32; 2]>>; Foot::WAYS],
    /// How many have been found out since that was counted as work.
    new: u32,
}

impl<'a> Foot<'a> {
    const WAYS: usize = 72;

    /// That is known from its outline alone, so it is the same in each of its forms.
    fn new(m: &'a Mesa, at: [f32; 2], ground: Ground<'a>) -> Self {
        Self { m, layers: m.layers(), at, ground, ways: [None; Self::WAYS], new: 0 }
    }

    fn way(&mut self, k: usize) -> Option<[f32; 2]> {
        if let Some(known) = self.ways[k] {
            return known;
        }
        let Self { m, at, ground, .. } = *self;
        let reach = m.reach();
        let (s, c) = (k as f32 / Self::WAYS as f32 * std::f32::consts::TAU).sin_cos();
        let p = |far: f32| [c * far, s * far];
        let rock = |far: f32| {
            let [x, y] = p(far);
            m.top(&self.layers, at, [x, y]) > ground(at[0] + x, at[1] + y) + 0.4
        };
        // from far away toward its middle, and then more closely
        let step = reach / 20.;
        let first = (1..20).map(|k| reach - k as f32 * step).find(|far| rock(*far));
        let point = first.and_then(|first| {
            let (mut inside, mut outside) = (first, first + step);
            for _ in 0..5 {
                let half = (inside + outside) / 2.;
                *if rock(half) { &mut inside } else { &mut outside } = half;
            }
            let [free, cleft, shut] = m.behind(at, p(outside));
            (shut > free.min(cleft).min(0.)).then_some(p(outside))
        });
        self.new += 1;
        self.ways[k] = Some(point);
        point
    }

    /// The point of it on the way from the middle to another one.
    fn toward(&mut self, p: [f32; 2]) -> Option<[f32; 2]> {
        let way = (p[1].atan2(p[0]) / std::f32::consts::TAU).rem_euclid(1.) * Self::WAYS as f32;
        let (a, b) = (self.way(way as usize % Self::WAYS)?, self.way((way as usize + 1) % Self::WAYS)?);
        Some([0, 1].map(|k| a[k] + (b[k] - a[k]) * way.fract()))
    }
}

/// The stones that have come down from a piece. Most of them lie where it came down last, and elsewhere there are few. `there`:
/// whether it has some of that size. Where each of them lies depends on its own dice and the four corners of the piece, so
/// that it stays there if the sand comes to lie a little higher.
pub(crate) async fn scree(place: &Place, m: &Mesa, ground: Ground<'_>, there: Has<'_>, work: &mut Work) -> Vec<Lying> {
    let Place { o, number, seed, home, .. } = *place;
    let mut foot = Foot::new(m, o.at, ground);
    let side = |k: usize| (m.corners[k], m.corners[(k + 1) % 4]);
    let long = [0, 1, 2, 3].map(side).map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1]));
    let round = long.iter().sum::<f32>();
    // from some point of its sides to the foot there
    let some = |dice: &mut Dice, foot: &mut Foot| {
        let (mut on, mut k) = (dice.roll() * round, 0);
        while k < 3 && on > long[k] {
            on -= long[k];
            k += 1;
        }
        let (a, b) = side(k);
        foot.toward([0, 1].map(|i| a[i] + (b[i] - a[i]) * on / long[k].max(1e-3)))
    };
    let mut dice = Dice::new(stir(number as i32, seed as i32, 7));
    let fallen = fallen(m, &mut dice);
    let (own, thick) = (dice.stir(), 2.6 * m.size());
    // where that was, and how far it has spread
    let falls = 1 + (round / 60.) as usize;
    let fall = |k: usize, foot: &mut Foot| {
        let mut dice = Dice::new(stir(own as i32, k as i32, 5));
        let wide = thick * dice.between(2., 7.);
        ((0..6).find_map(|_| some(&mut dice, foot)), wide)
    };
    let mut all = vec![];
    for (size, mut dice) in pieces(&fallen, 0.7 * round, 0.25, thick, own, there) {
        let (from, far) = if dice.roll() < 0.8 {
            let (from, wide) = fall(((dice.roll() * falls as f32) as usize).min(falls - 1), &mut foot);
            // the largest go on farthest
            (from, wide * dice.roll().powf(0.8) * (0.4 + 1.1 * dice.roll().powi(2) + 0.12 * size.min(4.)))
        } else {
            (some(&mut dice, &mut foot), rolls(size, &mut dice))
        };
        work.step(1 + 8 * std::mem::take(&mut foot.new)).await;
        let Some(from) = from else { continue };
        let (s, c) = (dice.roll() * std::f32::consts::TAU).sin_cos();
        let at = [o.at[0] + home[0] + from[0] + c * far, o.at[1] + home[1] + from[1] + s * far];
        all.push(Lying { at, size, dice });
    }
    all
}

/// How large the blocks are that lie at its foot, in meters: under most walls a few, under some a whole slope of them.
fn fallen(m: &Mesa, dice: &mut Dice) -> Vec<f32> {
    let size = m.size();
    let many = if dice.roll() < 0.28 { dice.between(40., 110.) } else { dice.between(3., 14.) };
    (0..many as usize).map(|_| size.sqrt() * (1.6 / dice.roll().max(0.03).powf(0.6)).min(11.)).collect()
}

/// Raises one piece. `cell`: nothing is smaller, in meters. `sure`: up to which height there is rock beside it (`beside`).
/// Gives back how high it is without the blocks that stand out of it close by.
pub(crate) async fn raise(
    place: &Place,
    m: &Mesa,
    cell: f32,
    ground: Ground<'_>,
    sure: &Raster,
    heap: &mut Heap,
    work: &mut Work,
) -> Raster {
    let Place { o, number, seed, home, .. } = *place;
    let size = m.size();
    let layers = m.layers();
    let quad = m.quad();
    let [from, to] = quad.ends();
    let from = from.map(|v| v - 1.5 * cell);
    let n = [0, 1].map(|k| ((to[k] - from[k]) / cell + 2.5) as usize);
    let all = n[0] * n[1];
    let mut plan = Plan { n, from, cell, points: vec![Column { free: -1e3, beside: -1., ..Column::default() }; all] };
    let mut dice = Dice::new(stir(number as i32, seed as i32, 23));

    // ───── towers: between joints that go through all layers ─────
    let normal = |k: usize| {
        let (p, q) = (m.corners[k], m.corners[(k + 1) % 4]);
        let (x, y) = (q[0] - p[0], q[1] - p[1]);
        [y / x.hypot(y), -x / x.hypot(y)]
    };
    let joints = [normal(1), normal(2)];
    let towers = split(quad.clone(), &joints, 23. * size, &mut dice);
    let all_of_it = quad;
    for t in &towers {
        // whole slabs have come off, and so the face of the wall goes from joint to joint
        let back = 4.5 * size * dice.roll().powi(2);
        let gaps: Vec<f32> = (0..t.0.len())
            .map(|k| {
                let gap = if dice.roll() < 0.24 { size * dice.between(0.8, 3.6) } else { 0. };
                let (a, b) = (t.0[k], t.0[(k + 1) % t.0.len()]);
                let outer = all_of_it.inside([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.]).0 < 0.05;
                // not beside the next piece, which would not know, and what is narrower than the grid is only a row of pits
                if outer || gap < 0.6 * cell {
                    0.
                } else {
                    gap
                }
            })
            .collect();
        let deep = size * dice.between(6., 22.);
        let gully = m.kept * dice.between(-0.2, 0.8);
        let lower = if dice.roll() < 0.25 { size * dice.between(1., 9.) } else { 0. };
        plan.each(t, work, |c, at, far, side| {
            let [free, cleft, shut] = m.behind(o.at, at);
            let gully = if gaps[side] > 0. && free - back < deep { gully } else { 1e3 };
            let smooth = [free - back, cleft];
            let (off, beside, gap) = (back, far, gaps[side]);
            *c = Column { free: free - back, off, smooth, cleft, shut, beside, gap, gully, lower, ..*c };
        })
        .await;
    }

    // From here on a square of the grid is larger than a block. Close by blocks are cut out, the same ones in each form
    let far = cell >= 10. * size.sqrt();

    // ───── what of it looks out of the sand, and how high it is ─────
    let closed: Vec<([f32; 2], f32)> = (0..4)
        .filter(|k| m.back[*k] < 1. && !m.free[*k])
        .map(|k| (normal(k), m.corners[k][0] * normal(k)[0] + m.corners[k][1] * normal(k)[1]))
        .collect();
    // where the next piece is, `by` meters beyond a joint. `shut`: how far it is to that
    let next = |p: [f32; 2], shut: f32, by: f32| {
        let far = |(n, d): &([f32; 2], f32)| d - p[0] * n[0] - p[1] * n[1];
        let (n, _) = closed.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
        Some([0, 1].map(|k| o.at[k] + p[k] + n[k] * (shut + by) + home[k]))
    };
    let last = layers.0.iter().take_while(|p| p.from < m.domes() - 0.01).count();
    let (mut deepest, mut highest) = (f32::MAX, f32::MIN);
    for i in 0..all {
        let p = plan.point(i);
        let c = &mut plan.points[i];
        if c.free < -900. {
            // beyond its sides nothing of it stands, but the grid has to know how far that is
            [c.free, c.cleft, c.shut] = m.behind(o.at, p);
            c.gully = 1e3;
        }
        c.sand = ground(o.at[0] + p[0], o.at[1] + p[1]) - m.lies(p);
        deepest = deepest.min(c.sand);
        work.step(1).await;
        if far {
            c.middle = p;
        }
        c.beyond = 1e3;
        c.back = size * (2. + 20. * (m.on(o.at, p, 21., 6) - 0.35).max(0.));
        if c.shut < 24. * size {
            if let Some(out) = next(p, c.shut, 0.03 * m.tall) {
                c.beyond = (sure.at(out) - m.lies(p)).max(-1e3) + 0.05 * m.tall;
            }
        }
        if c.free.min(c.shut) < -9. * size {
            continue;
        }
        c.worn = m.worn(o.at, p);
        let behind = c.free - (0..last).map(|k| m.ledge(&layers, k, o.at, p, c.worn)).sum::<f32>();
        c.cap = m.cap(o.at, p, behind) - if m.kept > m.domes() + 0.01 { 0.5 } else { 1. } * c.lower;
        highest = highest.max(c.cap);
        c.rough = [3, 4].map(|k| 0.7 * size * (m.on(o.at, p, 6.5, k) - 0.5));
        c.foot = 13. * size * (m.on(o.at, p, 24., 5) - 0.52).clamp(0., 0.4);
        if i % 4 == 0 {
            work.step(1).await;
        }
    }
    let first = ((deepest - 4. * cell.min(2.)) / cell).floor();
    let many = (highest / cell + 2. - first).ceil().max(0.) as usize;

    // ───── layer by layer ─────
    let shape = Shape { o: &o, m, layers: &layers, own: stir(number as i32, seed as i32, 77) };
    let mut surface = Surface::new(n);
    let mut stands = Stands::new(n, cell, size);
    let (mut now, mut set) = (0, u32::MAX);
    // the one below, the one that is next to go on the surface, and the one above that
    let [mut below, mut this, mut above] = [(); 3].map(|()| vec![Point::default(); all]);
    let mut values = vec![0f32; all];
    let mut thick = vec![0f32; all];
    for k in 0..=many {
        let w = (first + k as f32) * cell;
        let at = layers.0.iter().position(|p| w < p.to).unwrap_or(layers.0.len() - 1);
        while now <= at {
            // what lies deep in the sand has no blocks that anybody could see
            let Pack { to, joints: these, .. } = layers.0[now];
            if (!far || to > first * cell) && std::mem::replace(&mut set, these) != set {
                if far {
                    shape.somewhere(&mut plan, now, work).await;
                } else {
                    shape.joints(&mut plan, now, &towers, &joints, &mut dice, work).await;
                }
            }
            shape.pack(&mut plan, now, now < last, work).await;
            now += 1;
        }
        let pack = &layers.0[at];
        let (up, down) = (w - pack.from, pack.to - w);
        // where one pack lies on the other the softest layers are, and there the wall goes in
        let worn =
            bent(up, pack.round[0]) + bent(down, pack.round[1]) + pack.groove * (1. - up / (0.5 + 0.7 * size)).max(0.);
        let (s, c) = (w / (3.1 * size)).sin_cos();
        let blunt = size * if pack.kind == 1 { 3.4 } else { 1.7 };
        for (to, p) in above.iter_mut().zip(&plan.points) {
            let h = ((w - p.sand) / (6.5 * size)).clamp(0., 1.);
            let uneven = p.rough[0] * c + p.rough[1] * s;
            let less = worn + uneven + p.foot * 4. * h * (1. - h);
            let mut own = least(p.free - p.stepped - p.groove - p.relief - less, p.top - w, blunt);
            own = least(own, p.cleft - 0.5 * (worn + p.groove + uneven), 2.4 * blunt);
            if w > p.gully {
                // the higher, the longer water has been at it
                let wide = (p.gap * (0.45 + 0.9 * (w - p.gully) / (p.cap - p.gully).max(1.)).min(1.6)).max(0.8 * cell);
                own = least(own, p.beside - wide - 0.4 * uneven, blunt);
            }
            if w > p.beyond {
                own = least(own, p.shut - p.back - 0.7 * (worn + p.groove + p.relief + uneven), 5. * blunt);
            }
            // hollows see less of the sky
            let hole = (p.groove + p.relief + worn) / (2.4 * size);
            *to = Point {
                inside: own.min(p.shut),
                // beyond a joint it goes on in the next piece, and that holds it, too
                thick: if p.shut < 1.5 * cell && w < p.beyond { 1e3 } else { own },
                open: 1. / (1. + 0.55 * hole * hole),
                age: p.age,
            };
        }
        work.step(all as u32 / 60).await;
        if k > 0 {
            // What sticks out at one height alone is a thorn, and what goes in there a slit: neither lasts. And what leans
            // out too far over nothing breaks off
            for (i, p) in this.iter().enumerate() {
                let (a, b) = (if k > 1 { below[i].inside } else { p.inside }, above[i].inside);
                let (low, high) = (a.min(b) - 0.3 * cell, a.max(b) + 0.3 * cell);
                let mut hangs = f32::MAX;
                if k > 1 && a <= 0. && p.inside > 0. {
                    let beside = [1, n[0]].into_iter().flat_map(|d| [i.checked_sub(d), Some(i + d)]).flatten();
                    let held = beside.filter_map(|i| below.get(i)).any(|p| p.inside > 0.);
                    hangs = if held { a + 0.7 * cell } else { -0.3 * cell };
                }
                values[i] = p.inside.clamp(low, high).min(hangs);
                thick[i] = if p.thick >= 1e3 { p.thick } else { p.thick.clamp(low, high).min(hangs) };
            }
            let height = (first + (k - 1) as f32) * cell;
            stands.keep(&mut values, &thick, height, |i| m.on(o.at, plan.point(i), 20., 8));
            work.step(all as u32 / 120).await;
            for (p, v) in this.iter_mut().zip(&values) {
                p.inside = *v;
            }
            surface.next(k - 1, height, &values, &plan, |i| (this[i].open, this[i].age));
            work.step(all as u32 / 50 + 1).await;
        }
        std::mem::swap(&mut below, &mut this);
        std::mem::swap(&mut this, &mut above);
    }
    surface.smooth();
    work.step(surface.quads.len() as u32 / 24).await;

    // ───── to where it belongs ─────
    let to_place = |p: V3| [o.at[0] + p[0] + home[0], o.at[1] + p[1] + home[1], m.lies([p[0], p[1]]) + p[2]];
    let layers_up = unit([-m.dip[0], -m.dip[1], 1.]);
    let Surface { knots, mut quads, tops, .. } = surface;
    for i in 0..heap.tops.v.len() {
        let p = heap.tops.point(i);
        let p = [0, 1].map(|k| p[k] - o.at[k] - home[k]);
        let [x, y] = [0, 1].map(|k| ((p[k] - from[k]) / cell).round());
        if x >= 0. && y >= 0. && x < n[0] as f32 && y < n[1] as f32 {
            let top = tops[y as usize * n[0] + x as usize];
            if top > NONE {
                heap.tops.v[i] = m.lies(p) + top;
            }
        }
        if i % 256 == 0 {
            work.step(16).await;
        }
    }

    let without = heap.tops.clone();

    // ───── where it is broken into blocks. Near by those are there, and they hide what lies behind ─────
    let broken = |p: V3| {
        let at = [p[0], p[1]];
        let here = [p[0] + 0.6 * p[2], p[1] - 0.5 * p[2]];
        // the pale layers wear round instead
        let pale = soft(-6. * size, 2. * size, p[2] - m.domes());
        0.70 * m.worn(o.at, at) + 1.3 * m.on(o.at, here, 62., 61) - 0.40 - 0.7 * pale
    };
    let mut known = Vec::with_capacity(knots.len());
    for some in knots.chunks(64) {
        work.step(8).await;
        known.extend(some.iter().map(|k| (soft(0.35, 0.65, broken(k.at)) * 15.).round() as u8));
    }
    // so many corners will come: a stone has about 50 of them
    let room = 6 * quads.len() + if cell < 2. { 50 * STONES } else { 0 };
    if cell < 2.1 * size.sqrt() {
        let large = (size / 0.48).sqrt().max(0.8);
        let many = (cell / (0.45 * large)).ceil() as usize;
        // all of the room at once: it would take long to move so many
        let mut spots = Vec::with_capacity(quads.len() * many * many);
        let mut whose = Vec::with_capacity(quads.len());
        for (i, q) in quads.iter().enumerate() {
            if i % 16 == 0 {
                work.step(1 + (many * many) as u32 / 2).await;
            }
            let four = q.knots.map(|k| &knots[k as usize]);
            let flat = four.iter().map(|k| k.n[2]).fold(f32::MAX, f32::min) > 0.8;
            let p = four[0].at;
            if flat || p[2] + m.lies([p[0], p[1]]) + 2. < ground(o.at[0] + p[0], o.at[1] + p[1]) {
                continue;
            }
            whose.push(i);
            for k in 0..many * many {
                let [x, y] = [k % many, k / many].map(|v| (v as f32 + 0.5) / many as f32);
                let much = [(1. - x) * (1. - y), x * (1. - y), x * y, (1. - x) * y];
                let mix = |v: [V3; 4]| [0, 1, 2].map(|c| (0..4).map(|k| v[k][c] * much[k]).sum::<f32>());
                spots.push(Spot { at: mix(four.map(|k| k.at)), n: mix(four.map(|k| k.n)) });
            }
        }
        let wall = Wall {
            packs: layers.0.iter().filter(|p| p.kind != 1).map(|p| (p.from, p.to, p.kind == 2)).collect(),
            joints,
            ends: joints.map(|j| all_of_it.long(j)),
            broken: &broken,
            to_place: &to_place,
            up: layers_up,
            large,
            seed: stir(number as i32, seed as i32, 59),
        };
        let covered = wall.crust(&spots, cell / many as f32, room, heap, work).await;
        work.stop().await;
        // a knot is hidden if all round it is
        let mut open = vec![true; quads.len()];
        for (i, (quad, covered)) in whose.iter().zip(covered.chunks(many * many)).enumerate() {
            open[*quad] = !covered.iter().all(|c| *c);
            if i % 256 == 0 {
                work.step(4).await;
            }
        }
        let mut seen = vec![false; knots.len()];
        for (i, (q, open)) in quads.iter().zip(&open).enumerate() {
            if *open {
                q.knots.iter().for_each(|k| seen[*k as usize] = true);
            }
            if i % 256 == 0 {
                work.step(4).await;
            }
        }
        known.iter_mut().zip(&seen).filter(|(_, seen)| !**seen).for_each(|(k, _)| *k |= 16);
        work.stop().await;
    } else {
        heap.corners.reserve(room);
    }

    let up = bytes(layers_up, 0.5);
    let own = stir(number as i32, seed as i32, 41) & 0x1fff;
    let ends = m.units.map(|u| u * m.tall);
    quads.sort_by_key(|q| q.tile);
    for tile in quads.chunk_by(|a, b| a.tile == b.tile) {
        work.step(1 + tile.len() as u32 / 2).await;
        let first = heap.corners.len() as u32 / 3;
        let mut box_ = [[f32::MAX; 3], [f32::MIN; 3]];
        for q in tile {
            let four = q.knots.map(|k| &knots[k as usize]);
            let long = |a: usize, b: usize| (0..3).map(|k| (four[a].at[k] - four[b].at[k]).powi(2)).sum::<f32>();
            let two = if long(0, 2) <= long(1, 3) { [[0, 1, 2], [0, 2, 3]] } else { [[1, 2, 3], [1, 3, 0]] };
            for t in two {
                let at = t.map(|k| to_place(four[k].at));
                let n = cross([0, 1, 2].map(|k| at[1][k] - at[0][k]), [0, 1, 2].map(|k| at[2][k] - at[0][k]));
                if dot(n, n) < 1e-9 {
                    continue;
                }
                let face = bytes(unit(n), q.age);
                // where the layers end that this lies in or next to
                let w = t.map(|k| four[k].at[2]);
                let middle = (w[0] + w[1] + w[2]) / 3.;
                let k = (0..3).min_by(|a, b| (ends[*a] - middle).abs().total_cmp(&(ends[*b] - middle).abs()));
                let k = k.unwrap_or(0);
                let own = own | seam(ends[k] - w[0]) << 13 | (k as u32 + 1) << 30;
                for (k, at) in t.into_iter().zip(at) {
                    (0..3).for_each(|i| (box_[0][i], box_[1][i]) = (box_[0][i].min(at[i]), box_[1][i].max(at[i])));
                    let soft = bytes(four[k].n.map(|v| v / 1.75), four[k].open);
                    let broken = known[q.knots[k] as usize];
                    heap.corners.push(Corner { at, soft, face, up, own, broken });
                }
            }
        }
        let count = heap.corners.len() as u32 / 3 - first;
        if count > 0 {
            let half = [0, 1, 2].map(|k| (box_[1][k] - box_[0][k]) / 2.);
            let middle = [0, 1, 2].map(|k| (box_[0][k] + box_[1][k]) / 2.);
            let largest = half[0].hypot(half[1]).hypot(half[2]);
            heap.parts.push(Part { first, count, middle, half, largest, ball: 0., gone: f32::MAX });
        }
    }
    without
}

/// How far above the first corner of a triangle the layers end, as `rock.wgsl` reads it: in millimeters, up to 32 m.
fn seam(above: f32) -> u32 {
    ((above * 1000.).round().clamp(-32768., 32767.) + 32768.) as u32
}

/// What a piece is, for what changes from pack to pack.
struct Shape<'a> {
    o: &'a Outcrop,
    m: &'a Mesa,
    layers: &'a Layers,
    own: u32,
}

/// What is the same for all of a block.
struct Between {
    number: u32,
    middle: [f32; 2],
    worn: f32,
    /// How far its sides stand out from how the wall bends, at most, and how they are turned.
    most: f32,
    turned: [f32; 2],
}

impl Shape<'_> {
    /// Finds the blocks between the joints of a pack, and how far the weather has got in along those.
    async fn joints(
        &self,
        plan: &mut Plan,
        k: usize,
        towers: &[Poly],
        joints: &[[f32; 2]; 2],
        dice: &mut Dice,
        work: &mut Work,
    ) {
        let pack = &self.layers.0[k];
        for (t, tower) in towers.iter().enumerate() {
            for (c, p) in split(tower.clone(), joints, pack.apart, dice).iter().enumerate() {
                let number = stir(t as i32 * 64 + c as i32, pack.joints as i32, self.own);
                let wide = joints.map(|w| p.long(w)).map(|l| l[1] - l[0]);
                let block = self.block(pack, number, p.middle(), wide[0].min(wide[1]));
                plan.each(p, work, |c, q, far, side| {
                    let (a, b) = (p.0[side], p.0[(side + 1) % p.0.len()]);
                    let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
                    // where on the joint: it is as open there for the block on its other side
                    let on = [q[0] + (b[1] - a[1]) / long * far, q[1] - (b[0] - a[0]) / long * far];
                    let old = tower.inside(q).0 < far + 1e-3;
                    self.set(c, pack, &block, q, far, on, old);
                })
                .await;
            }
        }
    }

    /// The same from far away: each point of the grid lies somewhere in a block of its own, and nobody has to cut that out.
    async fn somewhere(&self, plan: &mut Plan, k: usize, work: &mut Work) {
        let pack = &self.layers.0[k];
        // as wide as most of them are
        let wide = 0.85 * pack.apart;
        for i in 0..plan.points.len() {
            if i % 16 == 0 {
                work.step(3).await;
            }
            let q = plan.point(i);
            let c = &mut plan.points[i];
            if c.beside < 0. {
                continue;
            }
            let number = stir(i as i32, pack.joints as i32, self.own);
            let by = [96, 97].map(|j| (hash(number as i32, 9, j) - 0.5) * wide);
            let block = self.block(pack, number, [q[0] - by[0], q[1] - by[1]], wide);
            let far = wide / 2. - by[0].abs().max(by[1].abs());
            self.set(c, pack, &block, q, far.min(c.beside), q, c.beside < far);
        }
    }

    /// `narrow`: how wide it is along its shorter sides.
    fn block(&self, pack: &Pack, number: u32, middle: [f32; 2], narrow: f32) -> Between {
        let most = self.m.size() * soft(0.35, 0.75, narrow / pack.apart) * if pack.kind == 1 { 1.2 } else { 3.4 };
        let turned = [94, 95].map(|j| 0.3 * (hash(number as i32, 9, j) - 0.5));
        Between { number, middle, worn: self.m.worn(self.o.at, middle), most, turned }
    }

    /// Notes what a point `q` of a block is like. The next joint is `far` away, and that is at the point `on`. `old`: it is one
    /// of those that go through all layers.
    #[allow(clippy::too_many_arguments)]
    fn set(&self, c: &mut Column, pack: &Pack, block: &Between, q: [f32; 2], far: f32, on: [f32; 2], old: bool) {
        let (m, at, size) = (self.m, self.o.at, self.m.size());
        let Between { number, middle, worn, most, turned } = *block;
        // a block has flat sides, however the wall bends; but splinters do not stand out by themselves
        let [free, cleft, _] = m.behind_as(at, q, middle);
        let turn = turned[0] * (q[0] - middle[0]) + turned[1] * (q[1] - middle[1]);
        c.free = (free - c.off + turn).clamp(c.smooth[0] - most, c.smooth[0] + most);
        c.cleft = (cleft + turn).clamp(c.smooth[1] - 0.6 * most, c.smooth[1] + 0.6 * most);
        (c.middle, c.worn) = (middle, worn);
        let open = m.on(at, on, 14., 30 + pack.joints);
        let deep = size * (0.35 + 8. * (open - 0.42).max(0.).powf(1.4) + if old { 1. } else { 0. });
        let wide = (0.9 * deep + 0.9 * size).min(0.32 * pack.apart) * if pack.kind == 1 { 1.5 } else { 1. };
        let round = if pack.kind == 1 { 6.5 * bent(far / (0.55 * pack.apart), 1.) } else { 0. };
        (c.groove, c.block, c.round) = (deep * bent(far / wide, 1.), number, size * round);
    }

    /// Goes on to the next pack. `wall`: its wall steps back from what lies below.
    async fn pack(&self, plan: &mut Plan, k: usize, wall: bool, work: &mut Work) {
        let (m, at, size) = (self.m, self.o.at, self.m.size());
        let domes = m.kept > m.domes() + 0.01;
        for i in 0..plan.points.len() {
            if i % 32 == 0 {
                work.step(3).await;
            }
            let c = &mut plan.points[i];
            if c.free < -9. * size {
                continue;
            }
            if wall {
                c.stepped += m.ledge(self.layers, k, at, c.middle, c.worn);
            }
            let own = |j: i32| hash(c.block as i32, k as i32 * 8 + j, 91);
            // some blocks stand back, and out of a few a part has fallen
            let gone = own(0) < 0.07;
            let more = 1.5 * hash(c.block as i32, 5, 92).powi(2) + 0.35 * own(1);
            c.relief = size * (more + if gone { 1. + 3. * own(2) } else { 0. });
            c.age = if gone { 0.62 + 0.2 * own(3) } else { 0.82 + 0.18 * own(3) };
            let loss = hash(c.block as i32, 6, 93);
            let less = if domes {
                0.6 * c.groove + c.round + 2.5 * size * loss
            } else {
                0.5 * c.groove + 4. * size * (loss - 0.6).max(0.)
            };
            c.top = c.cap - less;
        }
    }
}

/// What stands, from one height to the next.
struct Stands {
    n: [usize; 2],
    cell: f32,
    size: f32,
    /// Where there was rock at the last height, and up to which height that may stand; none yet at the first.
    last: Vec<bool>,
    reach: Vec<f32>,
    seen: Vec<bool>,
    /// For work that is done again and again: what belongs together.
    piece: Vec<usize>,
}

impl Stands {
    /// `size`: see `Mesa::size`.
    fn new(n: [usize; 2], cell: f32, size: f32) -> Self {
        let all = n[0] * n[1];
        Self { n, cell, size, last: vec![], reach: vec![f32::MAX; all], seen: vec![false; all], piece: vec![] }
    }

    /// Takes away what hangs in the air, and what is so thin that it would have fallen long ago. `now`: how far inside the
    /// points of the next height lie; `thick`: the same without the joints that never opened, and very far right beside one if
    /// the next piece goes on there; `height`: which height that is; `firm`: how good the rock is at a point, 0 to 1.
    fn keep(&mut self, now: &mut [f32], thick: &[f32], height: f32, firm: impl Fn(usize) -> f32) {
        let [a, b] = self.n;
        let (cell, size) = (self.cell, self.size);
        // Nothing thinner stands, nor what is only two points wide. Fewer points beside a joint that never opened are a splinter
        let (least, fine, few) = (3. * size, cell < 2.4 * size, ((7. * size / cell).powi(2) as usize).max(7));
        self.seen.fill(false);
        let first = self.last.is_empty();
        for start in 0..a * b {
            if now[start] <= 0. || self.seen[start] {
                continue;
            }
            self.piece.clear();
            self.piece.push(start);
            self.seen[start] = true;
            let (mut next, mut held, mut most, mut beyond, mut wide) = (0, first, 0f32, false, !fine);
            // on how many squares of the grid it stands: where its edge runs through one, on part of that
            let mut on = 0.;
            let share = |v: f32| (0.5 + v / cell).clamp(0., 1.);
            let (mut core, mut reach) = (start, if first { f32::MAX } else { f32::MIN });
            while let Some(&i) = self.piece.get(next) {
                next += 1;
                if !first && self.last[i] {
                    (held, reach) = (true, reach.max(self.reach[i]));
                }
                // the skin of what stands beyond a joint; a splinter of it holds nothing
                if thick[i] >= 1e3 {
                    beyond = true;
                } else if thick[i] > most {
                    (most, core) = (thick[i], i);
                }
                let (x, y) = (i % a, i / a);
                let beside =
                    [(x > 0, i.wrapping_sub(1)), (x + 1 < a, i + 1), (y > 0, i.wrapping_sub(a)), (y + 1 < b, i + a)];
                wide |= beside.iter().all(|(there, k)| *there && now[*k] > 0.);
                on += share(now[i]);
                for (_, k) in beside.into_iter().filter(|(there, _)| *there) {
                    if now[k] <= 0. {
                        on += share(now[k]);
                    } else if !std::mem::replace(&mut self.seen[k], true) {
                        self.piece.push(k);
                    }
                }
            }
            let mut less = 0.;
            if beyond && self.piece.len() >= few {
                reach = f32::MAX;
            } else if !held || !wide || 2. * most < least {
                less = f32::MAX;
            } else {
                // The narrower what is left, the sooner it falls, and the lower it stands. `broad`: a round one as large would be
                // so wide. The surface cuts all corners to the inside, so half a cell of that is not to be seen
                let broad = 1.13 * cell * on.sqrt();
                let broad = (broad - 0.55 * cell).max(0.35 * broad);
                let slim = (broad / (4.5 * size)).clamp(1.3, 4.5);
                let tall = slim * broad * (0.6 + 0.9 * soft(0.2, 0.8, firm(core)));
                reach = reach.min(height + tall);
                // Slim ones become narrower toward the top, and that is round, if there are points enough to show it
                let (left, end) = (reach - height, 0.5 * broad);
                less = 0.45 * (1. - soft(2., 4.5, slim)) * (1. - left / tall);
                less = most * less.max(if end > 2.5 * cell { (1. - left / end).max(0.).powi(2) } else { 0. });
                if left < 0. {
                    less = f32::MAX;
                }
            }
            for i in &self.piece {
                now[*i] = (now[*i] - less).max(-0.3 * cell);
                self.reach[*i] = reach;
            }
        }
        self.last.clear();
        self.last.extend(now.iter().map(|v| *v > 0.));
    }
}

/// A corner of the surface.
struct Knot {
    at: V3,
    /// Which way the surface looks here.
    n: V3,
    /// How much of the sky the hollow lets in where it lies, 0 to 1.
    open: f32,
}

/// Four corners of it, round to the left as seen from outside.
struct Quad {
    knots: [u32; 4],
    tile: [u16; 3],
    age: f32,
}

const NOTHING: u32 = u32::MAX;

/// The surface on its way, from one height to the next. It goes through each cell of the grid whose corners are not all
/// inside or all outside, with one knot in it.
struct Surface {
    n: [usize; 2],
    knots: Vec<Knot>,
    quads: Vec<Quad>,
    /// How high the rock is at each point.
    tops: Vec<f32>,
    /// How far inside the points of the last height lie, and that height.
    last: (Vec<f32>, f32),
    /// Which knots the cells below the last height have, and those above it.
    cells: [Vec<u32>; 2],
}

impl Surface {
    fn new(n: [usize; 2]) -> Self {
        let none = vec![NOTHING; n[0] * n[1]];
        Self {
            n,
            knots: vec![],
            quads: vec![],
            tops: vec![NONE; n[0] * n[1]],
            last: (vec![], 0.),
            cells: [none.clone(), none],
        }
    }

    /// Goes on with the next height `w`, the number `k`. `what`: how open to the sky a point is, and how long ago it broke.
    fn next(&mut self, k: usize, w: f32, now: &[f32], plan: &Plan, what: impl Fn(usize) -> (f32, f32)) {
        let [a, b] = self.n;
        let mut now = now.to_vec();
        // at the sides of the grid there is nothing
        for (i, v) in now.iter_mut().enumerate() {
            let (x, y) = (i % a, i / a);
            if x == 0 || y == 0 || x == a - 1 || y == b - 1 {
                *v = v.min(-0.01);
            }
        }
        let (last, w0) = std::mem::replace(&mut self.last, (now, w));
        if last.is_empty() {
            return;
        }
        let now = &self.last.0;
        let step = w - w0;
        let [below, above] = &mut self.cells;
        std::mem::swap(below, above);
        above.fill(NOTHING);
        for y in 0..b - 1 {
            for x in 0..a - 1 {
                let i = y * a + x;
                let four = [i, i + 1, i + a, i + a + 1];
                let v = [four.map(|i| last[i]), four.map(|i| now[i])];
                let inside = v.iter().flatten().filter(|v| **v > 0.).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                // in the middle of where the surface crosses the sides of the cell
                let (mut sum, mut many) = ([0f32; 3], 0.);
                let mut add = |p: V3, q: V3, s: f32, t: f32| {
                    if (s > 0.) != (t > 0.) {
                        let u = (s / (s - t)).clamp(0.05, 0.95);
                        (0..3).for_each(|k| sum[k] += p[k] + (q[k] - p[k]) * u);
                        many += 1.;
                    }
                };
                let corner = |k: usize, z: usize| [(k % 2) as f32, (k / 2) as f32, z as f32];
                for (z, v) in v.iter().enumerate() {
                    for (p, q) in [(0, 1), (2, 3), (0, 2), (1, 3)] {
                        add(corner(p, z), corner(q, z), v[p], v[q]);
                    }
                }
                for p in 0..4 {
                    add(corner(p, 0), corner(p, 1), v[0][p], v[1][p]);
                }
                let from = plan.point(i);
                let at = [
                    from[0] + sum[0] / many * plan.cell,
                    from[1] + sum[1] / many * plan.cell,
                    w0 + sum[2] / many * step,
                ];
                let open = four.iter().map(|i| what(*i).0).sum::<f32>() / 4.;
                above[i] = self.knots.len() as u32;
                self.knots.push(Knot { at, n: [0.; 3], open });
            }
        }
        // a face for each side of a cell that goes from inside to outside
        let quads = &mut self.quads;
        let mut face = |i: usize, knots: [u32; 4], turn: bool| {
            if knots.contains(&NOTHING) {
                return;
            }
            let [p, q, r, s] = knots;
            let (_, age) = what(i);
            let tile = [i % a / 10, i / a / 10, k / 10].map(|v| v as u16);
            quads.push(Quad { knots: if turn { [s, r, q, p] } else { [p, q, r, s] }, tile, age });
        };
        for y in 1..b - 1 {
            for x in 1..a - 1 {
                let i = y * a + x;
                let s = last[i];
                // along x and y, at the last height
                let t = last[i + 1];
                if (s > 0.) != (t > 0.) {
                    let own = if s > t { i } else { i + 1 };
                    face(own, [below[i - a], below[i], above[i], above[i - a]], s <= 0.);
                }
                let t = last[i + a];
                if (s > 0.) != (t > 0.) {
                    let own = if s > t { i } else { i + a };
                    face(own, [below[i], below[i - 1], above[i - 1], above[i]], s <= 0.);
                }
                // and up
                let t = now[i];
                if (s > 0.) != (t > 0.) {
                    face(i, [above[i - a - 1], above[i - a], above[i], above[i - 1]], s <= 0.);
                    if s > 0. {
                        self.tops[i] = w0 + step * s / (s - t);
                    }
                }
            }
        }
    }

    /// Which way it looks at each knot: as the faces round about do.
    fn smooth(&mut self) {
        for q in &self.quads {
            let p = q.knots.map(|k| self.knots[k as usize].at);
            let by = |a: usize, b: usize| [0, 1, 2].map(|k| p[b][k] - p[a][k]);
            let n = cross(by(0, 2), by(1, 3));
            for k in q.knots {
                let to = &mut self.knots[k as usize].n;
                (0..3).for_each(|k| to[k] += n[k]);
            }
        }
        for k in &mut self.knots {
            k.n = unit(k.n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bedrock::Bedrock;
    use crate::work::now;

    fn some() -> Vec<Outcrop> {
        Bedrock { side: 8192., size: 1., turns: [1, 1], at: 0.4, much: 0.5, seed: 3, tall: 105. }.mesas()
    }

    /// Walls are steep, and most tops flat or round.
    #[test]
    fn they_stand_as_walls() {
        let all = some();
        let (mut steep, mut flat, mut rock) = (0, 0, 0);
        for o in all.iter().take(60) {
            let m = o.mesa.as_ref().expect("a piece of it");
            let layers = m.layers();
            let on = |x: f32, y: f32| m.top(&layers, o.at, [x, y]);
            for i in 0..40 * 40 {
                let (x, y) = ((i % 40 - 20) as f32 * 4.7, (i / 40 - 20) as f32 * 4.7);
                let here = on(x, y);
                if here > NONE {
                    rock += 1;
                    let by = [on(x + 1.5, y), on(x - 1.5, y), on(x, y + 1.5), on(x, y - 1.5)];
                    let falls = by.iter().map(|z| (here - z) / 1.5).fold(0., f32::max);
                    steep += usize::from(falls > 2.);
                    flat += usize::from(falls < 0.5);
                }
            }
        }
        println!("{rock} points: {} % steep, {} % flat", steep * 100 / rock, flat * 100 / rock);
        assert!(rock > 5000 && steep * 100 > rock * 3 && flat * 100 > rock * 45);
    }

    /// All walls of a land for rays, in columns. The land goes round.
    struct Columns {
        side: f64,
        all: Vec<[[f64; 3]; 3]>,
        cells: Vec<Vec<u32>>,
    }

    impl Columns {
        const N: usize = 512;

        fn cell(&self, x: i32, y: i32) -> usize {
            y.rem_euclid(Self::N as i32) as usize * Self::N + x.rem_euclid(Self::N as i32) as usize
        }

        fn add(&mut self, p: [[f64; 3]; 3]) {
            let wide = self.side / Self::N as f64;
            let ends = [0, 1].map(|k| {
                let v = p.map(|p| p[k] / wide);
                [v[0].min(v[1]).min(v[2]).floor() as i32, v[0].max(v[1]).max(v[2]).floor() as i32]
            });
            for y in ends[1][0]..=ends[1][1] {
                for x in ends[0][0]..=ends[0][1] {
                    let k = self.cell(x, y);
                    self.cells[k].push(self.all.len() as u32);
                }
            }
            self.all.push(p);
        }

        /// What a ray meets first: how far away, and whether from in front.
        fn hit(&self, from: [f64; 3], way: [f64; 3], most: f64) -> Option<(f64, bool)> {
            let sub = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|k| a[k] - b[k]);
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let cross = |a: [f64; 3], b: [f64; 3]| {
                [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
            };
            let wide = self.side / Self::N as f64;
            let step = 0.5 * wide / way[0].hypot(way[1]).max(1e-3);
            let (mut best, mut t) = (None::<(f64, bool)>, 0.);
            while t < most && best.is_none_or(|b| b.0 > t - 2. * step) {
                let c = [0, 1].map(|k| ((from[k] + way[k] * t) / wide).floor() as i32);
                for k in (-1..=1).flat_map(|y| (-1..=1).map(move |x| [x, y])) {
                    for k in &self.cells[self.cell(c[0] + k[0], c[1] + k[1])] {
                        let p = self.all[*k as usize];
                        let mut q = sub(from, p[0]);
                        let on = [0, 1].map(|k| q[k] + way[k] * t);
                        (0..2).for_each(|k| q[k] -= (on[k] / self.side).round() * self.side);
                        let (e, f) = (sub(p[1], p[0]), sub(p[2], p[0]));
                        let h = cross(way, f);
                        let a = dot(e, h);
                        let g = cross(q, e);
                        let (u, v, far) = (dot(q, h) / a, dot(way, g) / a, dot(f, g) / a);
                        if u >= 0. && v >= 0. && u + v <= 1. && far > 1e-6 && best.is_none_or(|b| b.0 > far) {
                            best = Some((far, a > 0.));
                        }
                    }
                }
                t += step;
            }
            best.filter(|b| b.0 < most)
        }
    }

    /// What little the ages have left of a wall stands no higher than it can: the narrower, the lower, and narrower toward the
    /// top. A wide tower stands as before, and so does whatever goes on in the next piece. On a wider grid, from farther away,
    /// they are drawn narrower, and then they are not higher for it.
    #[test]
    fn narrow_ones_stand_lower() {
        const LOW: usize = 10;
        const HIGH: usize = 60;
        // where the middle of each is, and half its width: two posts and a tower, all of them on the same low wall
        let all = [(8., 1.6), (22., 2.6), (44., 9.)];
        let mut close = [0; 3];
        for (wider, beyond) in [(1, false), (1, true), (2, false)] {
            let (n, cell) = ([80 / wider, 20 / wider], wider as f32);
            let mut stands = Stands::new(n, cell, 0.5);
            let (mut tops, mut wide) = ([0; 3], [[0; 2]; 3]);
            for k in (0..HIGH).step_by(wider) {
                let mut now: Vec<f32> = (0..n[0] * n[1])
                    .map(|i| {
                        let (x, y) = ((i % n[0]) as f32 * cell, (i / n[0]) as f32 * cell - 9.5);
                        let low = if k < LOW { (x - 1.5).min(56.5 - x).min(8.5 - y.abs()) } else { -9. };
                        all.iter().map(|(at, half)| half - (x - at).hypot(y)).fold(low, f32::max)
                    })
                    .collect();
                let next = |v: &f32| if beyond && *v > 0. { 1e6 } else { *v };
                let thick: Vec<f32> = now.iter().map(next).collect();
                stands.keep(&mut now, &thick, k as f32, |_| 0.5);
                for (i, (at, half)) in all.iter().enumerate() {
                    let on = |p: &usize| now[*p] > 0. && ((p % n[0]) as f32 * cell - at).abs() <= *half;
                    let on = (0..now.len()).filter(on).count();
                    if on > 0 {
                        tops[i] = k + wider - LOW;
                    }
                    for (w, at) in wide[i].iter_mut().zip([LOW + 1, LOW + tops[0] - 1]) {
                        if k == at {
                            *w = on;
                        }
                    }
                }
            }
            println!("so high above the wall: {tops:?}, points near their foot and higher up: {wide:?}");
            let all = HIGH - LOW;
            assert_eq!(tops[2], all);
            if beyond {
                assert_eq!(tops[1], all);
            } else if wider > 1 {
                assert!(tops[0] <= close[0] && tops[1] <= close[1], "{tops:?}");
            } else {
                assert!((3..=9).contains(&tops[0]) && tops[1] > tops[0] + 2 && tops[1] < 30, "{tops:?}");
                assert!(wide[1][1] < wide[1][0] && wide[2][0] == wide[2][1], "{wide:?}");
                close = tops;
            }
        }
    }

    /// Whoever comes closer to a wall sees more stones before it, but those that were there lie where they lay. Nor do they go
    /// elsewhere when the land gets a finer square.
    #[test]
    fn stones_stay_where_they_are() {
        let [land, mut coarse] = [(); 2].map(|()| crate::load(crate::places::Which::Rocks));
        coarse.levels.truncate(1);
        let fine = land.levels[1].window();
        let within = |o: &Outcrop| (0..2).all(|k| o.at[k] > fine.from[k] + 60. && o.at[k] < fine.to[k] - 60.);
        let (mut all, mut stay, mut near, mut far) = (0, 0, 0, 0);
        for (i, o) in land.outcrops.iter().enumerate().filter(|(_, o)| o.mesa.is_some() && within(o)).step_by(3) {
            let stones = |kind: usize, land: &Land| {
                let b = crate::rocks::breaking(*o, i, 0, o.at, kind, [0.; 2], land).finish();
                let loose = b.triangles.into_iter().filter(|t| t.own >> 28 == 1);
                loose.map(|t| (t.own, t.points[0].at)).collect::<std::collections::HashMap<_, _>>()
            };
            let here = stones(0, &land);
            near += here.len();
            for others in [stones(1, &land), stones(2, &land), stones(1, &coarse)] {
                far += others.len();
                for (own, at) in others {
                    all += 1;
                    stay += usize::from(here.get(&own).is_some_and(|p| (p[0] - at[0]).hypot(p[1] - at[1]) < 1.5));
                }
            }
        }
        println!("{near} stones close by, {far} in other forms, {stay} of those at the same spot");
        assert!(near > 1000 && far > 500 && stay * 100 > all * 88);
    }

    /// Some that have fallen are higher than a man. The camera goes over these, too, and not through them.
    #[test]
    fn nobody_gets_into_a_large_block() {
        let land = crate::load(crate::places::Which::Rocks);
        let ground = |x: f32, y: f32| land.height(x, y);
        let work = &mut Work::default();
        let (mut all, mut least) = (0, f32::MAX);
        for (number, o) in land.outcrops.iter().enumerate() {
            let Some(m) = &o.mesa else { continue };
            let place = Place { o: *o, number, seed: 0, finest: 0., home: [0.; 2] };
            if now(scree(&place, m, &ground, &|size| size > 5., work)).is_empty() || all > 30 {
                continue;
            }
            let wall = now(crate::rocks::shape(*o, number, 0, o.at, 0, [0.; 2], &land, work));
            let lift = now(wall.lift(work));
            for p in &wall.heap.parts {
                let corners = &wall.heap.corners[p.first as usize * 3..(p.first + p.count) as usize * 3];
                let at = [p.middle[0], p.middle[1]];
                let high = corners.iter().map(|c| c.at[2]).fold(f32::MIN, f32::max) - land.height(at[0], at[1]);
                if corners[0].own >> 28 == 1 && high > 2. {
                    all += 1;
                    least = least.min(lift.smooth(at) / high);
                }
            }
        }
        println!("{all} blocks over 2 m high: the camera rises by {least:.2} of that, or more");
        assert!(all > 10 && least > 0.6);
    }

    /// The blocks before a wall go into it where the eye is farther away, until nothing of them shows on either side of it.
    #[test]
    fn blocks_vanish_in_their_wall() {
        let land = crate::load(crate::places::Which::Rocks);
        let (mut all, mut old, mut new) = (0, 0, 0);
        let (mut most, mut sum) = (0f32, 0.);
        for (i, o) in land.outcrops.iter().enumerate().filter(|(_, o)| o.mesa.is_some()).step_by(25) {
            let b = crate::rocks::breaking(*o, i, 0, o.at, 0, [0.; 2], &land).finish();
            let (wall, rest): (Vec<_>, Vec<_>) = b.triangles.iter().partition(|t| t.own >> 30 != 0);
            // whether a line from there straight up goes out of it once more than into it
            let inside = |p: V3| {
                let over = |t: &&&crate::rocks::Triangle| {
                    let [a, b, c] = t.points.map(|q| [q.at[0] - p[0], q.at[1] - p[1], q.at[2] - p[2]]);
                    let turn = |a: V3, b: V3| a[0] * b[1] - a[1] * b[0];
                    let [u, v, w] = [turn(b, c), turn(c, a), turn(a, b)];
                    (u > 0.) == (v > 0.) && (v > 0.) == (w > 0.) && (u * a[2] + v * b[2] + w * c[2]) / (u + v + w) > 0.
                };
                wall.iter().filter(over).count() % 2 == 1
            };
            for t in rest.iter().filter(|t| t.own >> 29 == 1).step_by(23) {
                let way = crate::rocks::way((t.own >> 20 & 63) as usize);
                let by = |deep: f32| [0, 1, 2].map(|k| t.points[0].at[k] - way[k] * deep);
                let deep = (t.own >> 14 & 63) as f32 * 0.08;
                all += 1;
                new += usize::from(!inside(by(deep)));
                old += usize::from(!inside(by(1.3 * f32::from(t.up[3]) / 12.7)));
                (most, sum) = (most.max(deep), sum + deep);
            }
        }
        println!(
            "{all} corners: {old} outside as before, {new} now; {:.2} m in the mean, {most} at most",
            sum / all as f32
        );
        assert!(all > 5000 && new * 100 < all);
    }

    /// There are no holes: whoever stands in the open never sees a wall from behind.
    #[test]
    fn nobody_sees_through() {
        let land = crate::load(crate::places::Which::Pan);
        let side = land.levels[0].side() as f64;
        let walls: Vec<_> = land.outcrops.iter().enumerate().filter(|(_, o)| o.mesa.is_some()).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let columns = Columns { side, all: vec![], cells: vec![vec![]; Columns::N * Columns::N] };
        // and the sand that is piled up against them, for each meter
        let n = side as usize;
        let on = |x: f64, y: f64| y.rem_euclid(side) as usize % n * n + x.rem_euclid(side) as usize % n;
        let made = std::sync::Mutex::new((columns, vec![0f32; n * n]));
        let work = || {
            while let Some((i, o)) = walls.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let b = crate::rocks::breaking(**o, *i, 0, o.at, 0, [0.; 2], &land).finish();
                let mut made = made.lock().expect("nobody stops");
                for t in b.triangles.iter().filter(|t| t.own >> 30 != 0) {
                    made.0.add(t.points.map(|p| p.at.map(f64::from)));
                }
                let (_, sand) = b.beside.as_ref().expect("it is near");
                let more = &sand.more;
                for (i, v) in more.v.iter().enumerate().filter(|(_, v)| **v > 0.) {
                    let [x, y] = more.point(i).map(f64::from);
                    for (a, b) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.), (0., 0.)] {
                        let k = on(x + 0.7 * a, y + 0.7 * b);
                        made.1[k] = made.1[k].max(*v);
                    }
                }
            }
        };
        std::thread::scope(|s| (0..4).for_each(|_| drop(s.spawn(work))));
        let (columns, more) = made.into_inner().expect("nobody stops");
        let sand = |x: f64, y: f64| (land.height(x as f32, y as f32) + more[on(x, y)]) as f64;

        let (mut met, mut wrong) = (0, 0);
        let mut dice = Dice::new(7);
        for (i, o) in &walls {
            for _ in 0..60 {
                let (turn, far) = (dice.between(0., std::f32::consts::TAU), dice.between(5., 90.));
                let from = [o.at[0] + far * turn.cos(), o.at[1] + far * turn.sin()];
                // on the sand or on top of the rock, or somewhat above that
                let mut z = sand(from[0] as f64, from[1] as f64);
                let on = |z: f64| [from[0] as f64, from[1] as f64, z];
                if let Some((t, _)) = columns.hit(on(300.), [0., 0., -1.], 300. - z) {
                    z = 300. - t;
                }
                let from = on(z + 0.5 + 20. * (dice.roll() * dice.roll()) as f64);
                let to = [0, 1].map(|k| (o.at[k] + 60. * (dice.roll() - 0.5)) as f64);
                let way = [to[0] - from[0], to[1] - from[1], (20. * (dice.roll() - 0.5)) as f64];
                let long = way.iter().map(|v| v * v).sum::<f64>().sqrt();
                let way = way.map(|v| v / long);
                let Some((t, front)) = columns.hit(from, way, 200.) else { continue };
                // it ends where it comes to the sand
                let sandy = (0..=(t / 2.) as i32).map(|k| 2. * k as f64).chain([t]).any(|t| {
                    let p = [0, 1, 2].map(|k| from[k] + way[k] * t);
                    sand(p[0], p[1]) > p[2]
                });
                if !sandy {
                    met += 1;
                    if !front {
                        wrong += 1;
                        println!("beside {i}: after {t:.1} m from {from:.1?} on the way {way:.2?}");
                    }
                }
            }
        }
        println!("{} triangles; {met} rays meet a wall, {wrong} of them from behind", columns.all.len());
        assert!(met > 3000 && wrong == 0);
    }
}
