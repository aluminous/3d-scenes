//! Near by, a wall is not smooth. Where its joints lie close together it breaks up into blocks, each of them a little farther
//! out or in than the next one, and here and there one is gone. This lays such blocks along the surface that `walls.rs` has
//! made. They are only there close to the eye, and grow out of the wall as that comes nearer. From farther away nobody can
//! tell, and `rock.wgsl` paints them.

use crate::lens::{dot, unit, V3};
use crate::rocks::{of_wall, stir, Dice, Heap, Hull};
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
    pub seed: u32,
}

/// A layer, and where joints cut it that end at the next one.
struct Bed {
    to: f32,
    from: f32,
    joints: Vec<f32>,
}

/// Some layers through which other joints go.
struct Beds {
    from: f32,
    to: f32,
    joints: Vec<f32>,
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
    /// Between which numbers it lies along both sets of joints, and across the layers.
    ends: [V3; 2],
}

/// The number of a block: of its beds, of the layer among them, and of the joints on both ways.
type Number = [usize; 4];

struct Block {
    number: Number,
    /// Between which numbers it lies, as in `Skin`.
    ends: [V3; 2],
    /// Which way the wall looks there, and how far each of its sides does so, -1 to 1: for each way the lower and the upper one.
    n: V3,
    out: [[f32; 2]; 3],
    old: f32,
}

/// Lines at no two equal distances, about so far apart, from one end to the other.
fn lines(ends: [f32; 2], apart: f32, dice: &mut Dice) -> Vec<f32> {
    let mut all = vec![ends[0] - apart * dice.roll()];
    while let Some(last) = all.last().filter(|v| **v < ends[1]) {
        all.push(last + apart * (0.6 * dice.odd()).exp());
    }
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
                let end = w + if thin { dice.between(2., 5.) } else { dice.between(3., 7.) };
                let end = if to - end < 1.5 { *to } else { end };
                let thick = if thin { dice.between(0.45, 1.0) } else { dice.between(1.3, 2.7) };
                let wide = if thin { dice.between(1.0, 2.0) } else { dice.between(1.5, 3.0) };
                let mut all = vec![];
                let mut from = w;
                while from < end - 0.01 {
                    let to = from + thick * (0.7 * dice.odd()).exp();
                    let to = if end - to < 0.5 * thick { end } else { to };
                    all.push(Bed { from, to, joints: lines(self.ends[1], 1.25 * wide, dice) });
                    from = to;
                }
                let joints = lines(self.ends[0], wide, dice);
                found.push(Beds { from: w, to: end, joints, all, thin: *all_thin, out: dice.between(0., 0.3) });
                w = end;
            }
        }
        found
    }

    /// What a block is like, or none if nothing stands there by itself.
    fn block(&self, beds: &[Beds], number: Number, skin: &Skin, area: f32) -> Option<Block> {
        let [p, k, u, v] = number;
        let (some, bed) = (&beds[p], &beds[p].all[k]);
        let mut dice = Dice::new(stir((p * 64 + k) as i32, (u * 512 + v) as i32, self.seed));
        let n = unit(skin.n);
        let middle = [0, 1, 2].map(|c| (skin.ends[0][c] + skin.ends[1][c]) / 2.);
        let chance = dice.roll();
        let at = self.cross(middle[0], middle[1]);
        let broken = (self.broken)([at[0], at[1], middle[2]]) + 0.12 * dice.odd();
        // on what lies flat nothing breaks off, and here and there one is gone already
        if area < 0.2 || n[2] > 0.72 || chance < 0.12 || broken < 0.5 {
            return None;
        }
        let stands = some.out + 0.08 + 0.55 * dice.roll().powi(2);
        let lines = [[some.joints[u], some.joints[u + 1]], [bed.joints[v], bed.joints[v + 1]], [bed.from, bed.to]];
        let [a, b] = self.joints;
        let ways = [[a[0], a[1], 0.], [b[0], b[1], 0.], [0., 0., 1.]];
        let out = ways.map(|w| [-dot(n, w), dot(n, w)]);
        let mut ends = [[0.; 3]; 2];
        for c in 0..3 {
            for (side, sign) in [(0, -1.), (1, 1.)] {
                // how far the surface comes this way, and how much farther the block
                let reach = skin.ends[side][c] * sign + if c == 2 { 0.5 * stands } else { stands };
                let line = lines[c][side] * sign;
                ends[side][c] = sign * if out[c][side] > 0.2 { line.min(reach) } else { line };
            }
            if ends[1][c] - ends[0][c] < 0.15 {
                return None;
            }
        }
        // what stands out as a thin slab goes farther in: nothing holds a blade
        let high = ends[1][2] - ends[0][2];
        for c in 0..2 {
            let least = 0.55 * high.min(ends[1][1 - c] - ends[0][1 - c]);
            let less = (least - (ends[1][c] - ends[0][c])).max(0.);
            if out[c][1] > 0.2 {
                ends[0][c] -= less;
            } else if out[c][0] > 0.2 {
                ends[1][c] += less;
            }
        }
        let old = if dice.roll() < 0.08 { dice.between(0.15, 0.5) } else { dice.between(0.75, 1.) };
        Some(Block { number, ends, n, out, old })
    }

    /// Where a joint of the first set and one of the second cross.
    fn cross(&self, u: f32, v: f32) -> [f32; 2] {
        let [a, b] = self.joints;
        let turned = a[0] * b[1] - a[1] * b[0];
        [(u * b[1] - v * a[1]) / turned, (v * a[0] - u * b[0]) / turned]
    }

    fn lay(&self, b: &Block, thin: bool, beside: impl Fn(usize, usize) -> bool, heap: &mut Heap) {
        let [p, k, u, v] = b.number;
        let mut dice = Dice::new(stir((p * 64 + k) as i32, (u * 512 + v) as i32, self.seed ^ 0x77));
        let ends = &b.ends;
        let middle = [0, 1, 2].map(|c| (ends[0][c] + ends[1][c]) / 2.);
        let at = self.cross(middle[0], middle[1]);
        let middle = [at[0], at[1], middle[2]];
        let [j, l] = self.joints;
        let ways = [[j[0], j[1], 0.], [l[0], l[1], 0.], [0., 0., 1.]];
        let (mut planes, mut age, mut loose, mut free) = (vec![], vec![], vec![], vec![]);
        for c in 0..3 {
            for (side, sign) in [(0, -1.), (1, 1.)] {
                let shows = b.out[c][side] > 0.2;
                // it turns about the middle of its face. Its other sides touch the next ones
                let turn = if shows { 0.06 } else { 0. };
                let n = unit([0, 1, 2].map(|i| ways[c][i] * sign + turn * dice.odd()));
                let on = [0, 1, 2].map(|i| middle[i] + ways[c][i] * (ends[side][c] - dot(middle, ways[c])));
                planes.push((n, dot(n, on)));
                // nobody ever sees its back, nor what the next one covers
                let hidden = b.out[c][side] < -0.75 || !shows && beside(c, side);
                age.push(if hidden { -1. } else { b.old });
                loose.push(if shows { 1. } else { 0. });
                if shows {
                    free.push(n);
                }
            }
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
        for (i, face) in &faces {
            if hull.planes[*i].0[2] > 0.3 {
                let face: Vec<V3> = face.iter().map(|p| (self.to_place)(*p)).collect();
                heap.cover(&face, hull.planes[*i].0);
            }
        }
        let own = stir((p * 64 + k) as i32, (u * 512 + v) as i32, self.seed ^ 0x55);
        heap.add(&hull, &faces, &age, &loose, self.to_place, self.up, of_wall(own, b.n, thin));
    }

    /// Lays blocks where they belong. `spots`: points all over its surface, `apart` meters from each other. Returns which of
    /// these lie behind a block.
    pub async fn crust(&self, spots: &[Spot], apart: f32, heap: &mut Heap, work: &mut Work) -> Vec<bool> {
        let [a, b] = self.joints;
        let mut dice = Dice::new(stir(self.seed as i32, 3, 811));
        let beds = self.beds(&mut dice);
        // ───── through which blocks the surface goes ─────
        let mut skins = BTreeMap::<Number, Skin>::new();
        let mut on = vec![None; spots.len()];
        for (i, (s, on)) in spots.iter().zip(&mut on).enumerate() {
            if i % 64 == 0 {
                work.step(4).await;
            }
            let q = [a[0] * s.at[0] + a[1] * s.at[1], b[0] * s.at[0] + b[1] * s.at[1], s.at[2]];
            let Some(p) = beds.iter().position(|p| q[2] >= p.from && q[2] < p.to) else { continue };
            let Some(k) = beds[p].all.iter().position(|b| q[2] < b.to) else { continue };
            let Some(u) = between(&beds[p].joints, q[0]) else { continue };
            let Some(v) = between(&beds[p].all[k].joints, q[1]) else { continue };
            *on = Some([p, k, u, v]);
            let skin = skins.entry([p, k, u, v]).or_insert(Skin { points: 0, n: [0.; 3], ends: [q, q] });
            skin.points += 1;
            for c in 0..3 {
                skin.n[c] += s.n[c];
                skin.ends[0][c] = skin.ends[0][c].min(q[c]);
                skin.ends[1][c] = skin.ends[1][c].max(q[c]);
            }
        }
        let mut blocks = BTreeMap::new();
        for (number, skin) in &skins {
            work.step(1).await;
            if let Some(b) = self.block(&beds, *number, skin, skin.points as f32 * apart * apart) {
                blocks.insert(*number, b);
            }
        }
        // where only one of them would stand the wall is whole
        let alone = |[p, k, u, v]: &Number| {
            let near = |a: usize| a.saturating_sub(1)..=a + 1;
            let all = near(*k).flat_map(|k| near(*u).flat_map(move |u| near(*v).map(move |v| [k, u, v])));
            all.filter(|[k, u, v]| blocks.contains_key(&[*p, *k, *u, *v])).count() < 5
        };
        let some: Vec<Number> = blocks.keys().filter(|n| alone(n)).copied().collect();
        work.step(some.len() as u32 + 4).await;
        for n in &some {
            blocks.remove(n);
        }
        // ───── the blocks ─────
        for b in blocks.values() {
            work.step(12).await;
            // whether the one beside it in the same layer stands out as far
            let beside = |c: usize, side: usize| {
                if c == 2 {
                    return false;
                }
                let mut number = b.number;
                number[2 + c] = if side == 0 { number[2 + c].wrapping_sub(1) } else { number[2 + c] + 1 };
                blocks.get(&number).is_some_and(|n| {
                    let other = 1 - c;
                    let covers = |c: usize| {
                        (b.out[c][0] <= 0.2 || n.ends[0][c] < b.ends[0][c] + 0.05)
                            && (b.out[c][1] <= 0.2 || n.ends[1][c] > b.ends[1][c] - 0.05)
                    };
                    covers(other) && covers(2)
                })
            };
            self.lay(b, beds[b.number[0]].thin, beside, heap);
        }
        on.iter().map(|n| n.is_some_and(|n| blocks.contains_key(&n))).collect()
    }
}
