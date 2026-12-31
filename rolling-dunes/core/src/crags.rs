//! Near by, a wall is not smooth. Where its joints lie close together it breaks up into blocks, each of them a little farther
//! out or in than the next one, and here and there one is gone. This lays such blocks along the surface that `walls.rs` has
//! made. They are only there close to the eye, and grow out of the wall as that comes nearer. From farther away nobody can
//! tell, and `rock.wgsl` paints them.

use crate::bedrock::soft;
use crate::lens::{dot, unit, V3};
use crate::rocks::{hash, of_wall, stir, way, Dice, Heap, Hull, WAYS};
use crate::work::Work;
use std::collections::BTreeMap;

/// A point of a surface: where it is, against the middle of a mesa and above its lowest layer, and which way it looks.
#[derive(Clone, Copy)]
pub(crate) struct Spot {
    pub at: V3,
    pub n: V3,
}

/// What a wall is made of, for its blocks.
pub(crate) struct Wall<'a> {
    /// From where to where each pack of layers goes, and whether those are thin.
    pub packs: Vec<(f32, f32, bool)>,
    /// Which way its two sets of joints look, and between which numbers all of it lies along these.
    pub joints: [[f32; 2]; 2],
    pub ends: [[f32; 2]; 2],
    /// How much it is broken at a point, 0 to 1: up from 0.5 there are blocks.
    pub broken: &'a (dyn Fn(V3) -> f32 + Sync),
    pub to_place: &'a (dyn Fn(V3) -> V3 + Sync),
    /// Which way its layers lie.
    pub up: V3,
    /// How much larger its blocks are than those of a wall some 50 m high.
    pub large: f32,
    pub seed: u32,
}

/// A layer, and where joints cut it that end at the next one.
struct Bed {
    to: f32,
    from: f32,
    joints: Vec<f32>,
    /// How far it stands out all along the wall, in meters: some are harder than others.
    out: f32,
}

/// Some layers through which other joints go: for both ways. Those of the second way are among the joints of each layer.
struct Beds {
    from: f32,
    to: f32,
    joints: Vec<f32>,
    through: Vec<f32>,
    all: Vec<Bed>,
    /// Whether all of the rock there is made of thin layers.
    thin: bool,
    /// How far they stand out, in meters.
    out: f32,
}

/// The part of a surface that goes through a block.
#[derive(Clone, Copy)]
struct Skin {
    points: usize,
    n: V3,
    /// How many of its points look so far toward each side that the rock ends there: for each way the lower and the upper one.
    faces: [[usize; 2]; 3],
    /// Between which numbers it lies along both sets of joints, and across the layers.
    ends: [V3; 2],
    /// Whether it goes on a little beyond the joint on that side, and the block does as well.
    beyond: [[bool; 2]; 2],
}

impl Skin {
    fn middle(&self) -> V3 {
        [0, 1, 2].map(|c| (self.ends[0][c] + self.ends[1][c]) / 2.)
    }

    const NONE: Self = Self {
        points: 0,
        n: [0.; 3],
        faces: [[0; 2]; 3],
        ends: [[f32::MAX; 3], [f32::MIN; 3]],
        beyond: [[false; 2]; 2],
    };

    /// Adds a point, given along the joints and across the layers, and which way it looks there.
    fn add(&mut self, at: V3, toward: V3, n: V3) {
        self.points += 1;
        for c in 0..3 {
            self.faces[c][0] += usize::from(toward[c] < -0.5);
            self.faces[c][1] += usize::from(toward[c] > 0.5);
            self.n[c] += n[c];
            self.ends[0][c] = self.ends[0][c].min(at[c]);
            self.ends[1][c] = self.ends[1][c].max(at[c]);
        }
    }
}

/// The number of a block: of its beds, of the layer among them, and of the joints on both ways.
type Number = [usize; 4];

struct Block {
    number: Number,
    /// How many points of the surface are behind it.
    points: usize,
    /// Between which numbers it lies, as in `Skin`, and where the middle of the surface behind it is.
    ends: [V3; 2],
    middle: V3,
    /// Between which numbers that surface lies, and which way it looks on the whole.
    skin: [V3; 2],
    n: V3,
    /// Which of the two joints it looks toward.
    main: usize,
    /// How far each of its sides looks the way that the wall does there, -1 to 1: for each way the lower and the upper one.
    out: [[f32; 2]; 3],
    old: f32,
}

impl Block {
    /// From one corner to the farthest.
    fn long(&self) -> f32 {
        let side = |c: usize| self.ends[1][c] - self.ends[0][c];
        (0..3).map(|c| side(c).powi(2)).sum::<f32>().sqrt()
    }
}

/// A block as it is laid: its faces, how long ago each of them broke, less than 0 for one that nobody sees, and how loosely it
/// lies there.
struct Shape {
    hull: Hull,
    faces: Vec<(usize, Vec<V3>)>,
    age: Vec<f32>,
    loose: Vec<f32>,
    /// How far it would have to go in on each of the `WAYS` until no point of the wall lies behind it any more, and for how many
    /// of them that way leads nowhere.
    out: [(f32, usize); WAYS],
    /// Which of them is the best, and how far that is.
    way: (usize, f32),
}

impl Shape {
    /// `s`: a point of the wall behind it.
    fn hides(&mut self, s: &Spot, ways: &[V3; WAYS], deeper: f32) {
        let over = self.hull.over(s.at, s.n) + deeper;
        for ((out, left), way) in self.out.iter_mut().zip(ways) {
            let toward = dot(*way, s.n);
            if toward > 0.35 {
                *out = out.max(over / toward);
            } else {
                *left += 1;
            }
        }
    }
}

/// How uneven the distances between joints are: two of three times by no more than half, or twice as much.
const UNEVEN: f32 = 1.6;

/// How far joints of the same set are from parallel, in radians: in which way they run, and how steeply they stand. In 14 sets
/// at outcrops it is 3.3 to 8.3 degrees and 2.3 to 4.7 (Whitaker and Engelder 2005, worked out from their table).
const ASKEW: [f32; 2] = [0.12, 0.06];

/// Lines at no two equal distances, about so far apart, from one end to the other. Some of them lie close together, and then
/// there is none for a while.
fn lines(ends: [f32; 2], apart: f32, dice: &mut Dice) -> Vec<f32> {
    let mut all = vec![ends[0] - apart * dice.roll()];
    while let Some(last) = all.last().filter(|v| **v < ends[1]) {
        all.push(last + apart * (UNEVEN * dice.odd()).exp());
    }
    all
}

/// The same lines, and more between those that are far from each other: these are younger, and end there.
fn more(lines: &[f32], apart: f32, dice: &mut Dice) -> Vec<f32> {
    let mut all = vec![];
    for (from, to) in lines.iter().zip(lines.iter().skip(1)) {
        let mut at = *from;
        while at == *from || at < to - 0.4 * apart {
            all.push(at);
            at += apart * (UNEVEN * dice.odd()).exp();
        }
    }
    all.extend(lines.last());
    all
}

/// Between which two of them a number lies: that of the first.
fn between(lines: &[f32], v: f32) -> Option<usize> {
    let k = lines.partition_point(|l| *l <= v);
    (k > 0 && k < lines.len()).then(|| k - 1)
}

impl Wall<'_> {
    /// Where its joints are.
    fn beds(&self, dice: &mut Dice) -> Vec<Beds> {
        let mut found = vec![];
        for (from, to, all_thin) in &self.packs {
            let mut w = *from;
            // a thick pack is several times as thick as a bed in it
            while w < to - 0.01 {
                let thin = *all_thin || dice.roll() < 0.35;
                let mut long = |thin_: [f32; 2], other: [f32; 2]| {
                    let [a, b] = if thin { thin_ } else { other };
                    self.large * dice.between(a, b)
                };
                let end = w + long([2., 5.], [3., 7.]);
                let end = if to - end < 1.5 * self.large { *to } else { end };
                let thick = long([0.45, 1.0], [1.3, 2.7]);
                let wide = long([1.0, 2.0], [1.5, 3.0]);
                let through = lines(self.ends[1], 2.6 * wide, dice);
                let mut all = vec![];
                let mut from = w;
                while from < end - 0.01 {
                    let to = from + thick * (1.2 * dice.odd()).exp();
                    let to = if end - to < 0.5 * thick { end } else { to };
                    let hard = hash(found.len() as i32, all.len() as i32, self.seed ^ 0x33);
                    let out = self.large * 0.3 * hard * hard;
                    all.push(Bed { from, to, joints: more(&through, 1.4 * wide, dice), out });
                    from = to;
                }
                let joints = lines(self.ends[0], wide, dice);
                found.push(Beds {
                    from: w,
                    to: end,
                    joints,
                    through,
                    all,
                    thin: *all_thin,
                    out: self.large * dice.between(0., 0.22),
                });
                w = end;
            }
        }
        found
    }

    /// A point, or a way, along both sets of joints and across the layers.
    fn along(&self, p: V3) -> V3 {
        let [a, b] = self.joints;
        [a[0] * p[0] + a[1] * p[1], b[0] * p[0] + b[1] * p[1], p[2]]
    }

    /// Which block a point given like that lies in.
    fn find(beds: &[Beds], q: V3) -> Option<Number> {
        let p = beds.partition_point(|b| b.to <= q[2]);
        let some = beds.get(p).filter(|b| q[2] >= b.from)?;
        let k = some.all.partition_point(|b| b.to <= q[2]).min(some.all.len() - 1);
        Some([p, k, between(&some.joints, q[0])?, between(&some.all[k].joints, q[1])?])
    }

    /// Between which numbers a block lies if no weather had got at it.
    fn lines(beds: &[Beds], [p, k, u, v]: Number) -> [[f32; 2]; 3] {
        let (some, bed) = (&beds[p], &beds[p].all[k]);
        [[some.joints[u], some.joints[u + 1]], [bed.joints[v], bed.joints[v + 1]], [bed.from, bed.to]]
    }

    /// Toward which joints a surface looks on the whole, and to which side of them.
    fn main(&self, n: V3) -> (usize, usize) {
        let q = self.along(n);
        let c = usize::from(q[1].abs() > q[0].abs());
        (c, usize::from(q[c] > 0.))
    }

    /// If the surface only just goes through a joint there: a point on the other side of that.
    fn little(&self, beds: &[Beds], number: Number, skin: &Skin, area: f32) -> Option<V3> {
        let (c, side) = self.main(skin.n);
        let lines = Self::lines(beds, number);
        let wide = lines[1 - c][1] - lines[1 - c][0];
        let high = if skin.faces[2][1] * 8 > skin.points {
            skin.ends[1][2] - skin.ends[0][2]
        } else {
            lines[2][1] - lines[2][0]
        };
        (area * self.along(skin.n)[c].abs() < 0.4 * wide * high).then(|| {
            let mut q = skin.middle();
            q[c] = lines[c][1 - side] + if side == 1 { -0.05 } else { 0.05 };
            q
        })
    }

    /// What a block is like, or none if nothing stands there by itself. `area`: of one point of the surface.
    fn block(&self, beds: &[Beds], number: Number, skin: &Skin, area: f32) -> Option<Block> {
        let [p, k, u, v] = number;
        let mut dice = Dice::new(stir((p * 64 + k) as i32, (u * 512 + v) as i32, self.seed));
        let n = unit(skin.n);
        // a slit, or a splinter: it looks to all sides at once
        if dot(skin.n, n) < 0.5 * skin.points as f32 {
            return None;
        }
        let middle = skin.middle();
        let at = self.cross(middle[0], middle[1]);
        let broken = (self.broken)([at[0], at[1], middle[2]]) + 0.12 * dice.odd();
        // small ones are only there where much is broken, and on what lies flat nothing breaks off
        let wide = (skin.points as f32 * area).sqrt() / self.large;
        if wide < 0.45 || n[2] > 0.72 || broken < 0.5 + 0.15 * (1.6 - wide).max(0.) {
            return None;
        }
        let lines = Self::lines(beds, number);
        let mut out = self.along(n).map(|v| [-v, v]);
        for (out, faces) in out.iter_mut().zip(skin.faces) {
            for (out, faces) in out.iter_mut().zip(faces) {
                // round an edge it looks there as well, even if not on the whole
                if faces * 8 > skin.points {
                    *out = out.max(0.25);
                }
            }
        }
        // The weather gets at a layer as a whole, and at all that lies between two joints that go through many of them. A single
        // block of these is only a little farther out or in. What stands out at a corner has fallen first, and so has what stands
        // out farther than it is thick
        let main = self.main(n).0;
        let stack = if main == 0 { between(&beds[p].through, middle[1]).unwrap_or(0) } else { u };
        let stack = hash(stack as i32, (2 * p + main) as i32, self.seed ^ 0x2b);
        let own = dice.roll().powi(2);
        let stands = beds[p].out + beds[p].all[k].out + self.large * (0.05 + 0.4 * stack.powi(3) + 0.15 * own);
        let corner = out[..2].iter().all(|out| out.iter().any(|v| *v > 0.2));
        let thick = [1 - main, 2].map(|c| lines[c][1] - lines[c][0]).into_iter().fold(f32::MAX, f32::min);
        let stands = if corner { 0.5 * stands } else { stands }.min(0.45 * thick);
        let mut ends = [[0.; 3]; 2];
        for c in 0..3 {
            for (side, sign) in [(0, -1.), (1, 1.)] {
                // how far the surface comes this way, and how much farther the block
                let line = if c < 2 && skin.beyond[c][side] { f32::MAX } else { lines[c][side] * sign };
                let skin = skin.ends[side][c] * sign;
                // layers part where the next one begins, all along the wall. And no block goes on where the wall has ended long
                // before the next joint
                let parts = line - skin < if c == 2 { 0.5 * self.large } else { 1.2 * area.sqrt() };
                let most = match out[c][side] > 0.2 {
                    true if c < 2 || !parts => stands,
                    false if !parts => 0.15 * self.large,
                    _ => f32::MAX,
                };
                ends[side][c] = sign * line.min(skin + most);
            }
            if ends[1][c] - ends[0][c] < 0.15 {
                return None;
            }
        }
        // It has to reach well into the rock that holds it, and what stands out as a thin slab goes in farther: nothing holds a
        // blade
        let high = ends[1][2] - ends[0][2];
        for c in 0..2 {
            let least = 0.55 * high.min(ends[1][1 - c] - ends[0][1 - c]);
            if out[c][1] > 0.2 && out[c][0] <= 0.2 {
                ends[0][c] = ends[0][c].min(skin.ends[0][c] - 0.5).min(ends[1][c] - least);
            } else if out[c][0] > 0.2 && out[c][1] <= 0.2 {
                ends[1][c] = ends[1][c].max(skin.ends[1][c] + 0.5).max(ends[0][c] + least);
            }
        }
        // what lies deep has lost something that was before it, and that may not be long ago
        let fresh = own < 0.03 && dice.roll() < 0.45;
        let old = if fresh { dice.between(0.15, 0.5) } else { dice.between(0.85, 1.) };
        Some(Block { number, points: skin.points, ends, middle, skin: skin.ends, n, main, out, old })
    }

    /// Where a joint of the first set and one of the second cross.
    fn cross(&self, u: f32, v: f32) -> [f32; 2] {
        let [a, b] = self.joints;
        let turned = a[0] * b[1] - a[1] * b[0];
        [(u * b[1] - v * a[1]) / turned, (v * a[0] - u * b[0]) / turned]
    }

    /// What has become of a side of a block that shows: which way it looks now, and how far out it is; and whether some of it is
    /// still as its joint has made it. `c`, `side`: which one that is; `n`: which way its joints look on the whole.
    fn worn(&self, b: &Block, c: usize, side: usize, n: V3, dice: &mut Dice) -> (V3, f32, bool) {
        let across = 1 - c;
        let long = [across, 2].map(|c| b.ends[1][c] - b.ends[0][c]);
        // Where a wall runs askew to its joints, weather takes the corners first: what shows comes closer to how the wall lies.
        // That is less so on a side that is only there because the wall ends
        let worn = 0.75 * dice.roll() * soft(0.1, 0.5, dot(n, b.n));
        let n = unit([0, 1, 2].map(|i| n[i] + worn * (b.n[i] - n[i])));
        // And no two joints are parallel. The longer one of them is, the straighter
        let [turn, tilt] = [0, 1].map(|i| {
            let most = 0.35 * self.large / long[i];
            (3. * ASKEW[i] * dice.odd()).clamp(-most, most)
        });
        let n = unit([n[0] - turn * n[1], n[1] + turn * n[0], n[2] + tilt]);
        let point = |out: f32, along: f32, w: f32| {
            let [x, y] = if c == 0 { self.cross(out, along) } else { self.cross(along, out) };
            [x, y, w]
        };
        let all = [(0, 0), (1, 0), (0, 1), (1, 1)];
        // It has only lost something: nowhere does it stand farther out than the joint was
        let joint = all.map(|(i, k)| dot(n, point(b.ends[side][c], b.ends[i][across], b.ends[k][2])));
        let joint = joint.into_iter().fold(f32::MAX, f32::min);
        // But the surface of the wall stays behind it, and that may go back toward one of its ends
        let [toward, along, up] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|[o, a, w]| dot(b.n, point(o, a, w)));
        let wall = all.map(|(i, k)| {
            let (v, w) = (b.skin[i][across], b.skin[k][2]);
            let back = (along * (v - b.middle[across]) + up * (w - b.middle[2])) / toward;
            let out = if back.is_finite() { b.middle[c] - back } else { b.skin[side][c] };
            dot(n, point(out.clamp(b.skin[0][c], b.skin[1][c]), v, w))
        });
        let wall = wall.into_iter().fold(f32::MIN, f32::max) + 0.05 * self.large;
        (n, joint.max(wall), wall > joint + 0.02)
    }

    /// What is left of a block.
    fn shape(&self, b: &Block) -> Shape {
        let [p, k, u, v] = b.number;
        let mut dice = Dice::new(stir((p * 64 + k) as i32, (u * 512 + v) as i32, self.seed ^ 0x77));
        let ends = &b.ends;
        let middle = [0, 1, 2].map(|c| (ends[0][c] + ends[1][c]) / 2.);
        let at = self.cross(middle[0], middle[1]);
        let middle = [at[0], at[1], middle[2]];
        let [j, l] = self.joints;
        let ways = [[j[0], j[1], 0.], [l[0], l[1], 0.], [0., 0., 1.]];
        let (mut planes, mut age, mut loose, mut free, mut joints) = (vec![], vec![], vec![], vec![], vec![]);
        for c in 0..3 {
            for (side, sign) in [(0, -1.), (1, 1.)] {
                let shows = b.out[c][side] > 0.2;
                // Its other sides touch the next ones, and layers part evenly
                let n = ways[c].map(|v| v * sign);
                let joint = (n, sign * ends[side][c]);
                planes.push(if shows && c < 2 {
                    let (n, out, both) = self.worn(b, c, side, n, &mut dice);
                    joints.extend(both.then_some(joint));
                    (n, out)
                } else {
                    joint
                });
                age.push(b.old);
                loose.push(if shows { 1. } else { 0. });
                if shows {
                    free.push(n);
                }
            }
        }
        for joint in joints {
            planes.push(joint);
            age.push(b.old);
            loose.push(1.);
        }
        let long = [0, 1, 2].map(|c| ends[1][c] - ends[0][c]);
        let (least, most) = (long[0].min(long[1]).min(long[2]), long[0].max(long[1]).max(long[2]));
        if !free.is_empty() {
            // edges and corners break off first: weather gets at them from two or three sides
            let corners: Vec<V3> = (0..8)
                .map(|i| {
                    let [x, y] = self.cross(ends[i & 1][0], ends[i >> 1 & 1][1]);
                    [x, y, ends[i >> 2][2]]
                })
                .collect();
            for i in 0..1 + (dice.roll() * if most > 1.6 { 5. } else { 2.5 }) as usize {
                let first = free[(dice.roll() * free.len() as f32) as usize % free.len()];
                let mut sum = first.map(|v| 0.7 * v);
                for _ in 0..2 + i % 2 {
                    // from the side of any other face, but not from behind
                    let n = planes[(dice.roll() * 6.) as usize % 6].0;
                    let much = if dot(n, first) < -0.5 { 0. } else { dice.between(0.3, 1.) };
                    sum = [0, 1, 2].map(|k| sum[k] + n[k] * much);
                }
                let n = unit([0, 1, 2].map(|k| sum[k] + 0.35 * dice.odd()));
                let much = 0.04 + 0.30 * dice.roll().powi(3);
                planes.push((n, Hull::reach(&corners, n) - much * most.min(1.8 * least)));
                age.push(if dice.roll() < 0.10 { dice.between(0., 0.4) } else { b.old });
                loose.push(0.8);
            }
        }
        let hull = Hull { planes };
        let faces = hull.faces(middle, most);
        Shape { hull, faces, age, loose, out: [(0., 0); WAYS], way: (0, 0.) }
    }

    fn lay(&self, b: &Block, thin: bool, s: &Shape, heap: &mut Heap) {
        let [p, k, u, v] = b.number;
        for (i, face) in &s.faces {
            let n = s.hull.planes[*i].0;
            if n[2] > 0.3 {
                let face: Vec<V3> = face.iter().map(|p| (self.to_place)(*p)).collect();
                heap.cover(&face, n);
            }
        }
        let own = stir((p * 64 + k) as i32, (u * 512 + v) as i32, self.seed ^ 0x55);
        heap.add(&s.hull, &s.faces, &s.age, &s.loose, self.to_place, self.up, of_wall(own, s.way, thin));
    }

    /// Lays blocks where they belong. `spots`: points all over its surface, `apart` meters from each other. `room`: so many
    /// corners will come after theirs. Returns which of the points lie behind a block.
    pub async fn crust(&self, spots: &[Spot], apart: f32, room: usize, heap: &mut Heap, work: &mut Work) -> Vec<bool> {
        let mut dice = Dice::new(stir(self.seed as i32, 3, 811));
        let beds = self.beds(&mut dice);
        // ───── through which blocks the surface goes ─────
        let mut skins = BTreeMap::<Number, Skin>::new();
        let mut on = vec![None; spots.len()];
        for (i, (s, on)) in spots.iter().zip(&mut on).enumerate() {
            if i % 64 == 0 {
                work.step(8).await;
            }
            let q = self.along(s.at);
            *on = Self::find(&beds, q);
            if let Some(n) = on {
                skins.entry(*n).or_insert(Skin::NONE).add(q, self.along(s.n), s.n);
            }
        }
        // what comes only a little way through a joint belongs to the block on its other side
        let area = apart * apart;
        let mut little = BTreeMap::new();
        for (n, skin) in &skins {
            work.step(1).await;
            if let Some(q) = self.little(&beds, *n, skin, area) {
                little.insert(*n, Self::find(&beds, q));
            }
        }
        for n in little.keys() {
            work.step(1).await;
            let own = skins.remove(n).expect("one of them");
            let Some(skin) = little[n].and_then(|to| skins.get_mut(&to).filter(|_| !little.contains_key(&to))) else {
                continue;
            };
            let (c, side) = self.main(own.n);
            skin.beyond[c][side] = true;
            skin.faces[c][side] = skin.points;
            skin.ends[0][c] = skin.ends[0][c].min(own.ends[0][c]);
            skin.ends[1][c] = skin.ends[1][c].max(own.ends[1][c]);
        }
        // blocks would be larger than all there is of a needle
        let thin = |skin: &Skin| {
            let (c, side) = self.main(skin.n);
            [1.2, 2.4, 3.6].iter().any(|far| {
                let mut q = skin.middle();
                q[c] += far * self.large * if side == 1 { -1. } else { 1. };
                Self::find(&beds, q).and_then(|n| skins.get(&n)).is_some_and(|other| dot(other.n, skin.n) < 0.)
            })
        };
        let mut blocks = BTreeMap::new();
        for (number, skin) in &skins {
            work.step(2).await;
            if let Some(b) = self.block(&beds, *number, skin, area).filter(|_| !thin(skin)) {
                blocks.insert(*number, b);
            }
        }
        // ───── where the wall shows ─────
        // what lies behind which of them
        let of = |n: Number| little.get(&n).copied().unwrap_or(Some(n));
        let whose = |n: Number| of(n).filter(|n| blocks.contains_key(n));
        let mut gone = vec![];
        for (number, b) in &blocks {
            work.step(2).await;
            let lines = Self::lines(&beds, *number);
            let next = |c: usize, side: usize| {
                let mut q = b.middle;
                q[c] = lines[c][side] + if side == 0 { -0.1 } else { 0.1 };
                Self::find(&beds, q).and_then(whose).map(|n| &blocks[&n])
            };
            // those on both sides of it along the wall, and whether such a one stands at a corner
            let c = 1 - b.main;
            let beside = [0, 1].map(|side| next(c, side));
            let many = [beside[0], beside[1], next(2, 0), next(2, 1)].iter().flatten().count();
            // none stands out alone, and none has fallen next to a corner, where one would see through
            let corner = beside.iter().flatten().any(|b| b.out[c].iter().any(|v| *v > 0.2));
            if many < 2 || many == 4 && !corner && dice.roll() < 0.14 {
                gone.push(*number);
            }
        }
        for n in &gone {
            blocks.remove(n);
        }
        // ───── the blocks ─────
        // room for all of it at once, as it would take long to move so much
        heap.corners.reserve(room + 96 * blocks.len());
        let mut shapes = BTreeMap::new();
        for (number, b) in &blocks {
            work.step(6).await;
            shapes.insert(*number, self.shape(b));
        }
        // Farther away from the eye each of them goes into the wall until nothing of it shows. That has to be by the shortest way,
        // or it would come out on the other side of a narrow one. Where that is long, or there is none, as for one that lies round
        // the end of a thin wall, no block can be
        let ways: [V3; WAYS] = std::array::from_fn(way);
        for (i, (s, on)) in spots.iter().zip(&on).enumerate() {
            if i % 32 == 0 {
                work.step(8).await;
            }
            if let Some((n, shape)) = on.and_then(of).and_then(|n| Some((n, shapes.get_mut(&n)?))) {
                shape.hides(s, &ways, 0.3 + 0.05 * blocks[&n].long());
            }
        }
        gone.clear();
        for (number, shape) in &mut shapes {
            work.step(2).await;
            let points = blocks[number].points as f32;
            let cost = |(out, left): (f32, usize)| out + 12. * left as f32 / points;
            let least = (0..WAYS).min_by(|a, b| cost(shape.out[*a]).total_cmp(&cost(shape.out[*b]))).expect("some way");
            let (out, left) = shape.out[least];
            shape.way = (least, out);
            if out > 3. * self.large || left as f32 > 0.25 * points {
                gone.push(*number);
            }
        }
        for n in &gone {
            work.step(1).await;
            blocks.remove(n);
            shapes.remove(n);
        }
        for (number, b) in &blocks {
            work.step(12).await;
            // nobody sees a side that the next one in the same layer covers
            let mut covered = vec![];
            for (i, face) in &shapes[number].faces {
                let (c, side) = (i / 2, i % 2);
                if c > 1 || b.out[c][side] > 0.2 {
                    continue;
                }
                let mut next = *number;
                next[2 + c] = if side == 0 { next[2 + c].wrapping_sub(1) } else { next[2 + c] + 1 };
                if shapes.get(&next).is_some_and(|s| face.iter().all(|p| s.hull.has(*p, 0.01))) {
                    covered.push(*i);
                }
            }
            let shape = shapes.get_mut(number).expect("each has one");
            covered.iter().for_each(|i| shape.age[*i] = -1.);
            self.lay(b, beds[number[0]].thin, shape, heap);
        }
        // even to forget so many takes a while
        while shapes.pop_first().is_some() {
            work.step(2).await;
        }
        let mut hidden = Vec::with_capacity(on.len());
        for some in on.chunks(64) {
            work.step(6).await;
            hidden.extend(some.iter().map(|n| n.and_then(of).is_some_and(|n| blocks.contains_key(&n))));
        }
        hidden
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::work::now;

    /// The blocks of a straight wall 60 m long and 12 m high that runs so many degrees askew to its joints: which way each of
    /// their faces looks along the wall and up, in degrees, how large it is, and how far out the farthest of all corners is.
    fn faces(askew: f32) -> (Vec<([f32; 2], f32)>, f32) {
        let (n, t) = (
            [askew.to_radians().cos(), askew.to_radians().sin()],
            [-askew.to_radians().sin(), askew.to_radians().cos()],
        );
        let apart = 0.4;
        let spot = |i: usize| {
            let (along, z) = ((i % 150) as f32 * apart - 30., (i / 150) as f32 * apart + 0.2);
            Spot { at: [t[0] * along, t[1] * along, z], n: [n[0], n[1], 0.] }
        };
        let spots: Vec<Spot> = (0..150 * 30).map(spot).collect();
        let (mut all, mut out) = (vec![], 0f32);
        for seed in 0..6 {
            let wall = Wall {
                packs: vec![(0., 12., false)],
                joints: [[1., 0.], [0., 1.]],
                ends: [[-40., 40.]; 2],
                broken: &|_| 1.,
                to_place: &|p| p,
                up: [0., 0., 1.],
                large: 1.,
                seed,
            };
            let tops = crate::rocks::Raster::new([-50.; 2], [50.; 2], 1., 0.);
            let mut heap = Heap { corners: vec![], parts: vec![], tops };
            now(wall.crust(&spots, apart, 0, &mut heap, &mut Work::default()));
            for t in heap.corners.chunks_exact(3) {
                let [a, b, c] = [t[0].at, t[1].at, t[2].at];
                let [u, v] = [b, c].map(|q| [q[0] - a[0], q[1] - a[1], q[2] - a[2]]);
                let across = crate::lens::cross(u, v);
                let size = dot(across, across).sqrt() / 2.;
                let w = across.map(|v| v / (2. * size));
                out = out.max(t.iter().map(|c| c.at[0] * n[0] + c.at[1] * n[1]).fold(f32::MIN, f32::max));
                // what shows from before the wall
                if size > 1e-6 && w[2].abs() < 0.5 && w[0] * n[0] + w[1] * n[1] > 0.3 {
                    all.push(([w[1].atan2(w[0]).to_degrees(), w[2].asin().to_degrees()], size));
                }
            }
        }
        (all, out)
    }

    /// No two joints are parallel. How far they are from it has been measured at outcrops: 3.3 to 8.3 degrees in which way they
    /// run and 2.3 to 4.7 in how steeply they stand. And where a wall runs askew to them, weather has made faces of every kind
    /// between both.
    #[test]
    fn joints_scatter_as_in_life() {
        let (mut all, out) = faces(0.);
        // Half of a bell lies within 0.67 of its width. Where edges broke off, a face looks elsewhere, and that is not the joint
        let sum: f32 = all.iter().map(|f| f.1).sum();
        let [run, stand] = [0, 1].map(|k| {
            all.sort_by(|a, b| a.0[k].abs().total_cmp(&b.0[k].abs()));
            let mut left = sum / 2.;
            let half = all.iter().find(|f| {
                left -= f.1;
                left < 0.
            });
            half.expect("there are some").0[k].abs() / 0.674
        });
        let (askew, far) = faces(40.);
        let of = |some: &dyn Fn(f32) -> bool| askew.iter().filter(|f| some(f.0[0])).map(|f| f.1).sum::<f32>();
        let between = of(&|v| (10. ..80.).contains(&v)) / of(&|_| true);
        println!(
            "{sum:.0} m2 of faces: joints scatter by {run:.1} and {stand:.1} degrees, up to {out:.2} m before the wall. Askew, \
             {between:.2} of them look elsewhere, up to {far:.2} m"
        );
        assert!((3.3..8.3).contains(&run) && (2.3..4.7).contains(&stand) && between > 0.4);
        assert!(out < 0.9 && far < 2.6);
    }
}
