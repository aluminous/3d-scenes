//! From drawn streets to pieces of road that run from one meeting point to the next.

use indexmap::IndexMap;

use super::junctions::{strip, Strip};
use super::*;

/// A piece of road between two meeting points.
pub struct Piece {
    pub edge: Edge,
    /// the meeting points at its start and its end
    pub meets: [usize; 2],
    /// what is painted at its ends, where that was listed
    pub ends: [Option<End>; 2],
    /// its arms at the junctions there, the angles at which they leave, and the ground that they cover
    pub arms: [Arm; 2],
    pub angles: [f64; 2],
    pub strips: [Strip; 2],
    /// so short that it lies wholly inside a junction
    pub inner: bool,
}
impl Piece {
    fn new(street: &Street, p: Vec<P3>, along: f64, meets: [usize; 2], ends: [Option<End>; 2]) -> Self {
        let mut edge = Edge::of(street, p);
        edge.u0 += along;
        let arms = [0, 1].map(|end| {
            let (_, o) = edge.at_end(end, (edge.len / 3.0).min(9.0));
            Arm { end, w: edge.w, o, p: edge.at_end(end, 0.0).0, ..Arm::default() }
        });
        let strips = [0, 1].map(|end| strip(&edge, end));
        Self { edge, meets, ends, arms, angles: arms.map(|a| atan2(a.o[1], a.o[0])), strips, inner: false }
    }
}

/// Meeting points. Those that turn out to be one and the same are joined into groups.
#[derive(Default)]
pub struct Meets {
    up: Vec<usize>,
}
impl Meets {
    pub fn of(n: usize) -> Self {
        Self { up: (0..n).collect() }
    }
    fn add(&mut self) -> usize {
        self.up.push(self.up.len());
        self.up.len() - 1
    }
    pub fn len(&self) -> usize {
        self.up.len()
    }
    /// The one that stands for its whole group.
    pub fn find(&self, mut i: usize) -> usize {
        while self.up[i] != i {
            i = self.up[i];
        }
        i
    }
    pub fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        self.up[a] = b;
    }
}

/// A drawn street as one line.
struct Course<'a> {
    street: &'a Street,
    edge: Edge,
    /// the meeting points at both ends; a closed line has none
    ends: Option<[usize; 2]>,
    /// where other lines meet it: how far along, and at which meeting point
    cuts: Vec<(f64, usize)>,
}
impl Course<'_> {
    fn cut(&mut self, s: f64, meets: &mut Meets) -> usize {
        let i = meets.add();
        self.cuts.push((s, i));
        i
    }
    /// Whether a spot lies at one of its loose ends, within m metres.
    fn at_end(&self, s: f64, m: f64) -> bool {
        self.ends.is_some() && (s < m || s > self.edge.len - m)
    }
    /// Its points from s0 to s1.
    fn part(&self, s0: f64, s1: f64) -> Vec<P3> {
        let e = &self.edge;
        let inside = e.p.iter().zip(&e.c).filter(|(_, c)| **c > s0 + 0.05 && **c < s1 - 0.05).map(|(p, _)| *p);
        std::iter::once(e.spot(s0)).chain(inside).chain([e.spot(s1)]).collect()
    }
}

/// Side of the squares into which the plan is divided to find neighbours.
const SQUARE: f64 = 40.0;
/// For each square the segments near it: numbers of the line and of the point where the segment ends.
type Squares = IndexMap<[i32; 2], Vec<(usize, usize)>>;

fn square(v: f64) -> i32 {
    (v / SQUARE).floor() as i32
}

/// Joins all streets where they meet, and cuts them up there.
pub fn pieces(streets: &[Street]) -> (Vec<Piece>, Meets) {
    let mut lines: Vec<Course> = streets.iter().filter_map(course).collect();
    let mut meets = Meets::default();
    for l in lines.iter_mut().filter(|l| !l.street.closed) {
        let (a, b) = (l.cut(0.0, &mut meets), l.cut(l.edge.len, &mut meets));
        l.ends = Some([a, b]);
    }
    let near = squares(&lines);
    join_ends(&mut lines, &near, &mut meets);
    join_crossings(&mut lines, &near, &mut meets);
    for l in &mut lines {
        l.cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        for w in l.cuts.windows(2) {
            if w[1].0 - w[0].0 < 5.0 {
                meets.join(w[1].1, w[0].1);
            }
        }
    }
    let mut list = Vec::new();
    for l in &lines {
        cut_up(l, &mut list);
    }
    for p in &mut list {
        p.meets = p.meets.map(|m| meets.find(m));
    }
    (tidied(list), meets)
}

fn course(street: &Street) -> Option<Course<'_>> {
    let q = &street.p;
    let mut p: Vec<P3> =
        q.iter().enumerate().filter(|&(i, v)| i == 0 || hyp(*v, q[i - 1]) > 0.05).map(|(_, v)| *v).collect();
    let (first, last) = (*p.first()?, *p.last()?);
    if street.closed && hyp(first, last) > 0.05 {
        p.push(first);
    }
    if street.quay {
        p = unloop(p);
    }
    (p.len() > 1).then(|| Course { street, edge: Edge::of(street, p), ends: None, cuts: Vec::new() })
}

fn squares(lines: &[Course]) -> Squares {
    let mut near = Squares::new();
    for (l, line) in lines.iter().enumerate() {
        for (k, w) in line.edge.p.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            for u in square(a[0].min(b[0]) - 6.0)..=square(a[0].max(b[0]) + 6.0) {
                for v in square(a[2].min(b[2]) - 6.0)..=square(a[2].max(b[2]) + 6.0) {
                    near.entry([u, v]).or_default().push((l, k + 1));
                }
            }
        }
    }
    near
}

/// Joins the ends of streets to the lines that they lead up to.
fn join_ends(lines: &mut [Course], near: &Squares, meets: &mut Meets) {
    for l in 0..lines.len() {
        let Some([start, end]) = lines[l].ends else { continue };
        for (s, own) in [(0.0, start), (lines[l].edge.len, end)] {
            let p = lines[l].edge.spot(s);
            for (o, q) in reached(lines, near, l, p) {
                let len = lines[o].edge.len;
                let other = match lines[o].ends {
                    Some([a, _]) if q < 4.0 => a,
                    Some([_, b]) if q > len - 4.0 => b,
                    _ => lines[o].cut(q, meets),
                };
                meets.join(own, other);
            }
        }
    }
}
/// The other lines that run close by a spot, and how far along they do.
fn reached(lines: &[Course], near: &Squares, own: usize, p: P3) -> Vec<(usize, f64)> {
    let mut best: Vec<(usize, f64, f64)> = Vec::new();
    for &(o, k) in near.get(&[square(p[0]), square(p[2])]).into_iter().flatten() {
        if o == own {
            continue;
        }
        let e = &lines[o].edge;
        let (a, b) = (e.p[k - 1], e.p[k]);
        let (ex, ez) = (b[0] - a[0], b[2] - a[2]);
        let t = clamp(((p[0] - a[0]) * ex + (p[2] - a[2]) * ez) / or1(ex * ex + ez * ez), 0.0, 1.0);
        let d = hypot(p[0] - a[0] - ex * t, p[2] - a[2] - ez * t);
        if d > 5.5 || (lerp(a[1], b[1], t) - p[1]).abs() > 2.5 {
            continue;
        }
        let found = (o, d, lerp(e.c[k - 1], e.c[k], t));
        match best.iter_mut().find(|b| b.0 == o) {
            Some(b) if d < b.1 => *b = found,
            Some(_) => {}
            None => best.push(found),
        }
    }
    best.into_iter().map(|(o, _, q)| (o, q)).collect()
}

/// Joins streets that cross each other at the same height.
fn join_crossings(lines: &mut [Course], near: &Squares, meets: &mut Meets) {
    let mut seen = std::collections::HashSet::new();
    let tenths = |v: f64| (round(v.abs() * 10.0) * sign(v)) as i64;
    for list in near.values() {
        for (i, &(l, k)) in list.iter().enumerate() {
            for &(o, m) in &list[i + 1..] {
                if l == o {
                    continue;
                }
                let (e, f) = (&lines[l].edge, &lines[o].edge);
                let Some([t, u]) = crossing(e.p[k - 1], e.p[k], f.p[m - 1], f.p[m]) else { continue };
                let (s, q) = (lerp(e.c[k - 1], e.c[k], t), lerp(f.c[m - 1], f.c[m], u));
                let (a, b) = (e.spot(s), f.spot(q));
                if (a[1] - b[1]).abs() > 2.5 || lines[l].at_end(s, 5.5) || lines[o].at_end(q, 5.5) {
                    continue;
                }
                if seen.insert([tenths(a[0]), tenths(a[2])]) {
                    let (a, b) = (lines[l].cut(s, meets), lines[o].cut(q, meets));
                    meets.join(a, b);
                }
            }
        }
    }
}

/// Cuts a line at its meeting points.
fn cut_up(l: &Course, list: &mut Vec<Piece>) {
    let (Some(&first), Some(&last)) = (l.cuts.first(), l.cuts.last()) else {
        let mut ring = Piece::new(l.street, l.edge.p.clone(), 0.0, [0; 2], [None; 2]);
        ring.edge.ring = true;
        list.push(ring);
        return;
    };
    let mut add = |p, along, meets, ends| {
        let piece = Piece::new(l.street, p, along, meets, ends);
        if piece.edge.len > 1.0 {
            list.push(piece);
        }
    };
    for w in l.cuts.windows(2) {
        let [(s0, a), (s1, b)] = [w[0], w[1]];
        let open = l.ends.is_some();
        let ends = [l.street.a.filter(|_| open && s0 < 0.01), l.street.b.filter(|_| open && s1 > l.edge.len - 0.01)];
        add(l.part(s0, s1), s0, [a, b], ends);
    }
    if l.ends.is_none() {
        let mut p = l.part(last.0, l.edge.len);
        p.extend(l.part(0.0, first.0).drain(1..));
        add(p, last.0, [last.1, first.1], [None; 2]);
    }
}

/// Leaves out short loops, streets that were drawn twice, and stubs that lead nowhere.
fn tidied(mut list: Vec<Piece>) -> Vec<Piece> {
    list.retain(|p| p.edge.ring || p.meets[0] != p.meets[1] || p.edge.len > 70.0);
    let mut middles: IndexMap<[usize; 2], Vec<P3>> = IndexMap::new();
    list.retain(|p| {
        if p.edge.ring {
            return true;
        }
        let [a, b] = p.meets;
        let m = p.edge.spot(p.edge.len / 2.0);
        let others = middles.entry([a.min(b), a.max(b)]).or_default();
        let twice = others.iter().any(|q| hyp(*q, m) < 7.0);
        if !twice {
            others.push(m);
        }
        !twice
    });
    loop {
        let mut count = std::collections::HashMap::new();
        for p in list.iter().filter(|p| !p.edge.ring) {
            p.meets.iter().for_each(|m| *count.entry(*m).or_insert(0) += 1);
        }
        let n = list.len();
        list.retain(|p| p.edge.ring || p.edge.len > 62.0 || p.meets.iter().all(|m| count[m] > 1));
        if list.len() == n {
            return list;
        }
    }
}
