//! The whole city as one table of numbers: faces first, then strokes, people and leaves, each kind cut into groups of 64 that lie
//! close together, with a tree over the groups so that whole districts can be passed over at once.
use crate::{builder::*, flocks, math::*};
use bytemuck::{cast, Pod, Zeroable};

/// Things in a group.
pub const MANY: usize = 64;

/// Four numbers of the table.
pub type Row = [u32; 4];

pub struct Table {
    /// The last `flocks::ROWS` of them are for birds.
    pub rows: Vec<Row>,
    pub faces: Grove,
    pub strokes: Grove,
    pub people: Grove,
    pub green: Grove,
}

/// A tree over the groups of one kind. Nodes are kept in the order you would walk them.
pub struct Grove {
    pub nodes: Vec<Node>,
    pub groups: usize,
    /// Where the kind starts in the table, and rows to a group.
    pub first: usize,
    pub each: usize,
    /// The nodes before this one cast shadows.
    pub casts: usize,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Node {
    pub lo: [f32; 3],
    /// The largest feature size below.
    pub big: f32,
    pub hi: [f32; 3],
    /// Where to go on when this one is passed over.
    pub skip: u32,
    /// The group, or -1 for a branch.
    pub leaf: i32,
}
/// The space something takes up, its feature size, and its place in the order: larger things come first.
#[derive(Clone, Copy)]
struct Thing {
    lo: [f32; 3],
    hi: [f32; 3],
    size: f32,
    rank: u8,
}

/// Which octave of sizes it belongs to, the largest first.
fn octave(size: f64) -> u8 {
    clamp(20.0 - size.log2().floor(), 0.0, 31.0) as u8
}
const FLAT: u8 = 32;

impl Table {
    pub fn new(plots: &[Plot], r: &Rng) -> Self {
        // a face has four corners; a triangle says its last one twice
        let (mut quads, mut things) = (vec![], vec![]);
        for k in plots {
            for p in &k.parts {
                // whatever casts a shadow comes before whatever does not
                let rank = octave(p.size) + if p.cast && p.size > 2.5 { 0 } else { FLAT };
                let mut left = &k.index[p.from..p.to];
                while let [a, b, c, rest @ ..] = left {
                    let (d, rest) = match rest {
                        [e, f, g, rest @ ..] if e == a && f == c => (g, rest),
                        _ => (c, rest),
                    };
                    left = rest;
                    let q = [a, b, c, d].map(|i| &k.corners[*i as usize]);
                    things.push(Thing::around(&q.map(|c| c.p), p.size as f32, rank));
                    quads.push(q);
                }
            }
        }
        // room for everything from the start: growing would take twice the memory, and a web page never gives any back
        let others: usize = plots.iter().map(|k| k.strokes.len() + k.people.len() + k.green.len()).sum();
        let mut rows = Vec::with_capacity((quads.len() * 8 + others * 2) / 32 * 33 + flocks::ROWS);
        let faces = Grove::plant::<8>(&things, &mut rows, |i| {
            let texels = |c: &Corner| {
                let w: [u32; 7] = cast(*c);
                [[w[0], w[1], w[2], w[5]], [w[3], w[4], w[6], 0]]
            };
            cast(quads[i].map(texels))
        });
        drop((quads, things));

        let strokes: Vec<&Stroke> = plots.iter().flat_map(|k| &k.strokes).collect();
        let thing = |s: &&Stroke| {
            let size = ((s.m[2] as f64 - 32.0) / 16.0).exp2() as f32;
            Thing::around(&[s.a, s.b], size, octave(size as f64))
        };
        let strokes = Grove::plant(&strokes.iter().map(thing).collect::<Vec<_>>(), &mut rows, |i| strokes[i].rows());

        // chances are drawn before sorting, so that everybody keeps their own
        let (mut folk, mut green) = (vec![], vec![]);
        let luck = || [0; 2].map(|_| (r.next() * 255.0) as u8);
        for k in plots {
            folk.extend(k.people.iter().map(|p| (p, luck())));
            green.extend(k.green.iter().map(|b| (b, luck())));
        }
        let about = |p: V3, w: f64, lo: f64, hi: f64, size: f64, rank: u8| Thing {
            lo: [p[0] - w, p[1] - lo, p[2] - w].map(|x| x as f32),
            hi: [p[0] + w, p[1] + hi, p[2] + w].map(|x| x as f32),
            size: size as f32,
            rank,
        };
        // whoever walks needs room to do so
        let walker = |(q, _): &(&Person, _)| {
            let w = if q.speed > 0.0 { q.room.reach } else { 0.0 };
            let u = w * q.room.climb.abs();
            about(q.p, w + 1.0, 0.2 + u, 2.6 + u, 2.2, 0)
        };
        let things: Vec<Thing> = folk.iter().map(walker).collect();
        // the last number of a row says that somebody is really there
        let people = Grove::plant(&things, &mut rows, |i| {
            let (Person { p, kind, dir, speed, room }, luck) = folk[i];
            let place = [p[0], p[1], p[2], *dir].map(|x| (x as f32).to_bits());
            let [reach, climb] = [room.reach, room.climb].map(|x| (x as f32).to_bits());
            [place, [u32::from_le_bytes([*kind, (speed * 100.0) as u8, luck[0], luck[1]]), reach, climb, 1]]
        });
        let things: Vec<Thing> =
            green.iter().map(|(b, _)| about(b.p, b.size * 0.56, b.size * 0.05, b.size, b.size, octave(b.size))).collect();
        let green = Grove::plant(&things, &mut rows, |i| {
            let (Bush { p, size, kind }, luck) = green[i];
            let place = [p[0], p[1], p[2], *size].map(|x| (x as f32).to_bits());
            [place, [u32::from_le_bytes([*kind, luck[0], luck[1], 0]), 0, 0, 1]]
        });
        rows.resize(rows.len() + flocks::ROWS, [0; 4]);
        Table { rows, faces, strokes, people, green }
    }

    /// The first rows of all strokes that begin exactly there. Their groups are given room for them to turn about that point.
    pub fn strokes_from(&mut self, hub: V3, reach: f64) -> Vec<usize> {
        let (hub, Grove { first, each, groups, nodes, .. }) = (hub.map(|x| x as f32), &mut self.strokes);
        let begins = |row: &usize| self.rows[*row][..3] == hub.map(f32::to_bits);
        let found: Vec<usize> = (*first..*first + *groups * *each).step_by(2).filter(begins).collect();
        for row in &found {
            let leaf = nodes.iter().position(|n| n.leaf == ((row - *first) / *each) as i32).unwrap();
            for n in nodes[..=leaf].iter_mut().enumerate().filter_map(|(i, n)| (i == leaf || n.skip as usize > leaf).then_some(n)) {
                n.lo = std::array::from_fn(|x| n.lo[x].min(hub[x] - reach as f32));
                n.hi = std::array::from_fn(|x| n.hi[x].max(hub[x] + reach as f32));
            }
        }
        found
    }
}

impl Thing {
    fn around(p: &[[f32; 3]], size: f32, rank: u8) -> Self {
        let lo = std::array::from_fn(|x| p.iter().fold(f32::INFINITY, |m, p| m.min(p[x])));
        let hi = std::array::from_fn(|x| p.iter().fold(f32::NEG_INFINITY, |m, p| m.max(p[x])));
        Thing { lo, hi, size, rank }
    }
}

impl Grove {
    /// Sorts things into groups, grows the tree and writes what `rows` gives for each of them into the table.
    fn plant<const EACH: usize>(things: &[Thing], table: &mut Vec<Row>, rows: impl Fn(usize) -> [Row; EACH]) -> Self {
        let mid = |t: &Thing| std::array::from_fn(|x| ((t.lo[x] as f64 + t.hi[x] as f64) / 2.0) as f32);
        let mut order: Vec<u32> = (0..things.len() as u32).collect();
        order.sort_by_key(|i| things[*i as usize].rank);
        let (first, mut casts) = (table.len(), None);
        let mut tree = Planter { things, mid: things.iter().map(mid).collect(), nodes: vec![], groups: vec![] };
        for ranked in order.chunk_by_mut(|a, b| things[*a as usize].rank == things[*b as usize].rank) {
            if things[ranked[0] as usize].rank >= FLAT {
                casts.get_or_insert(tree.nodes.len());
            }
            tree.grow(ranked);
        }
        for group in &tree.groups {
            for k in 0..MANY {
                table.extend(group.get(k).map_or([[0; 4]; EACH], |i| rows(*i as usize)));
            }
        }
        let casts = casts.unwrap_or(tree.nodes.len());
        Grove { groups: tree.groups.len(), nodes: tree.nodes, first, each: EACH * MANY, casts }
    }
}

struct Planter<'a> {
    things: &'a [Thing],
    mid: Vec<[f32; 3]>,
    nodes: Vec<Node>,
    groups: Vec<Vec<u32>>,
}
impl Planter<'_> {
    fn grow(&mut self, a: &mut [u32]) -> usize {
        let me = self.nodes.len();
        self.nodes.push(Node::zeroed());
        let (mut lo, mut hi, mut big, mut leaf) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3], 0.0_f32, -1);
        let mut take = |l: [f32; 3], h: [f32; 3], size: f32| {
            for x in 0..3 {
                lo[x] = lo[x].min(l[x]);
                hi[x] = hi[x].max(h[x]);
            }
            big = big.max(size);
        };
        if a.len() <= MANY {
            for i in a.iter() {
                let t = &self.things[*i as usize];
                take(t.lo, t.hi, t.size);
            }
            leaf = self.groups.len() as i32;
            self.groups.push(a.to_vec());
        } else {
            // halve it where it is longest, in whole groups
            let mut span = [[f32::INFINITY, f32::NEG_INFINITY]; 3];
            for i in a.iter() {
                for (s, x) in span.iter_mut().zip(self.mid[*i as usize]) {
                    *s = [s[0].min(x), s[1].max(x)];
                }
            }
            let [dx, dy, dz] = span.map(|[from, to]| to as f64 - from as f64);
            let axis = if dx >= dy && dx >= dz { 0 } else { 2 - (dy >= dz) as usize };
            let half = round(a.len() as f64 / MANY as f64 / 2.0) as usize * MANY;
            divide(a, half, |i| self.mid[i as usize][axis]);
            let (left, right) = a.split_at_mut(half);
            for part in [left, right] {
                let n = self.grow(part);
                take(self.nodes[n].lo, self.nodes[n].hi, self.nodes[n].big);
            }
        }
        self.nodes[me] = Node { lo, big, hi, skip: self.nodes.len() as u32, leaf };
        me
    }
}

/// Puts the n smallest of them first.
fn divide(a: &mut [u32], n: usize, key: impl Fn(u32) -> f32) {
    let (n, mut l, mut r) = (n as isize, 0, a.len() as isize - 1);
    while l < r {
        let (p, mut i, mut j) = (key(a[((l + r) / 2) as usize]), l, r);
        while i <= j {
            while key(a[i as usize]) < p {
                i += 1;
            }
            while key(a[j as usize]) > p {
                j -= 1;
            }
            if i <= j {
                a.swap(i as usize, j as usize);
                (i, j) = (i + 1, j - 1);
            }
        }
        if n <= j {
            r = j;
        } else if n >= i {
            l = i;
        } else {
            return;
        }
    }
}
