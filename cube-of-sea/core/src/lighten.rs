//! Models with fewer triangles that look the same.
//!
//! A mesh that wraps a field has as many triangles on a smooth flank as at the edge of a fin. Here corner after corner
//! moves onto a neighbour, those that matter least first, for as long as that makes no more difference than it may. For
//! that every corner remembers all the triangles that ever met there: their planes ("quadric error metrics", Garland and
//! Heckbert), and how normal, paint and rig ran across them, as Hoppe added.

use std::array::from_fn;

use crate::math::V3;
use crate::shape::Model;
use crate::work::pause;

/// The numbers of a corner besides its place: normal, paint and rig.
const OWN: usize = 11;
/// What counts for each of them as much as a place that is off by as much as it may be.
const SLIGHT: [f64; OWN] = [0.25, 0.25, 0.25, 0.08, 0.08, 0.08, 0.12, 0.03, 0.03, 0.03, 0.03];

/// Where a corner is and its other numbers, all in units of what may be off.
struct Corner {
    place: V3,
    own: [f64; OWN],
}

/// What triangles were like: the sum, over them all and by area, of the squares of what a corner is off from each.
#[derive(Clone)]
struct Past {
    /// Its parts with the square of the place, with the place, and with neither.
    square: [V3; 3],
    line: V3,
    rest: f64,
    /// Those with one of the other numbers.
    own: [(V3, f64); OWN],
    area: f64,
}

impl Past {
    const NONE: Past = Past { square: [V3::ZERO; 3], line: V3::ZERO, rest: 0.0, own: [(V3::ZERO, 0.0); OWN], area: 0.0 };

    /// Adds something that should be 0 everywhere on a triangle: slope * place + from.
    fn expect(&mut self, slope: V3, from: f64, area: f64) {
        for (row, v) in self.square.iter_mut().zip(slope.to_array()) {
            *row += slope * (v * area);
        }
        self.line += slope * (from * area);
        self.rest += from * from * area;
    }
    fn triangle(&mut self, [a, b, c]: [&Corner; 3]) {
        let (ab, ac) = (b.place - a.place, c.place - a.place);
        let area = ab.cross(ac).length();
        if area < 1e-9 {
            return;
        }
        let normal = ab.cross(ac) / area;
        self.expect(normal, -normal.dot(a.place), area);
        let (along_b, along_c) = (ac.cross(normal) / area, normal.cross(ab) / area);
        for k in 0..OWN {
            let slope = along_b * (b.own[k] - a.own[k]) + along_c * (c.own[k] - a.own[k]);
            let from = a.own[k] - slope.dot(a.place);
            self.expect(slope, from, area);
            self.own[k].0 += slope * area;
            self.own[k].1 += from * area;
        }
        self.area += area;
    }
    fn add(&mut self, o: &Past) {
        for (row, other) in self.square.iter_mut().zip(o.square) {
            *row += other;
        }
        for (own, other) in self.own.iter_mut().zip(o.own) {
            *own = (own.0 + other.0, own.1 + other.1);
        }
        self.line += o.line;
        self.rest += o.rest;
        self.area += o.area;
    }
    /// The square of how much it matters if this corner stands for all those triangles. It may be 1.
    fn off(&self, c: &Corner) -> f64 {
        let p = c.place;
        let mut sum = p.dot(V3::from(self.square.map(|row| row.dot(p)))) + 2.0 * self.line.dot(p) + self.rest;
        for (own, (slope, from)) in c.own.iter().zip(&self.own) {
            sum += own * (own * self.area - 2.0 * (slope.dot(p) + from));
        }
        sum / self.area
    }
}

/// Which triangles meet at each corner.
struct Fans {
    first: Vec<usize>,
    list: Vec<u32>,
}
impl Fans {
    fn new(corners: usize, faces: &[[u32; 3]]) -> Self {
        let mut first = vec![0; corners + 2];
        faces.iter().flatten().for_each(|i| first[*i as usize + 2] += 1);
        for i in 0..corners {
            first[i + 2] += first[i + 1];
        }
        let mut list = vec![0; 3 * faces.len()];
        for (f, i) in (0..).zip(faces).flat_map(|(f, face)| face.map(|i| (f, i as usize + 1))) {
            list[first[i]] = f;
            first[i] += 1;
        }
        Fans { first, list }
    }
    /// For each of them: the two other corners, in turn.
    fn around<'a>(&'a self, i: u32, faces: &'a [[u32; 3]]) -> impl Iterator<Item = [u32; 2]> + Clone + 'a {
        self.list[self.first[i as usize]..self.first[i as usize + 1]].iter().map(move |f| {
            let [a, b, c] = faces[*f as usize];
            if a == i { [b, c] } else if b == i { [c, a] } else { [a, b] }
        })
    }
}

/// Moves as many corners as can move at the same time. Returns how many those were.
fn pass(corners: &[Corner], pasts: &mut [Past], faces: &mut Vec<[u32; 3]>, most: f64) -> usize {
    let fans = Fans::new(corners.len(), faces);
    let mut moves = vec![];
    for i in 0..corners.len() as u32 {
        let around = fans.around(i, faces);
        // Only in the middle of a surface: an edge or a seam would come apart
        let closed = around.clone().all(|[a, _]| around.clone().filter(|[b, _]| *b == a).count() == 1 && around.clone().filter(|[_, c]| *c == a).count() == 1);
        let off = |to: u32| pasts[i as usize].off(&corners[to as usize]);
        if let (true, Some((off, to))) = (closed, around.map(|[a, _]| (off(a), a)).min_by(|a, b| a.0.total_cmp(&b.0))) {
            if off < most {
                moves.push((off, i, to));
            }
        }
    }
    moves.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut busy = vec![false; corners.len()];
    let mut now: Vec<u32> = (0..corners.len() as u32).collect();
    let mut n = 0;
    for (_, i, to) in moves {
        let around = fans.around(i, faces);
        if busy[i as usize] || busy[to as usize] || around.clone().any(|[a, _]| busy[a as usize]) {
            continue;
        }
        let shared = around.clone().filter(|[a, _]| fans.around(to, faces).any(|[b, c]| b == *a || c == *a)).count();
        let turns = |[a, b]: [u32; 2]| {
            let [from, to, a, b] = [i, to, a, b].map(|k| corners[k as usize].place);
            let [before, after] = [from, to].map(|p| (a - p).cross(b - p));
            before.dot(after) < 0.3 * before.length() * after.length()
        };
        if shared != 2 || around.clone().any(|[a, b]| a != to && b != to && turns([a, b])) {
            continue;
        }
        around.for_each(|[a, _]| busy[a as usize] = true);
        busy[i as usize] = true;
        now[i as usize] = to;
        let past = pasts[i as usize].clone();
        pasts[to as usize].add(&past);
        n += 1;
    }
    faces.retain_mut(|f| {
        *f = f.map(|i| now[i as usize]);
        f[0] != f[1] && f[1] != f[2] && f[2] != f[0]
    });
    n
}

impl Model {
    /// The same with fewer triangles. error: how far off a surface may be.
    pub async fn lighten(self, error: f64) -> Model {
        let mut m = self;
        if error == 0.0 {
            return m;
        }
        let corner = |i: usize| {
            let own = |k: usize| match k {
                0..3 => f64::from(m.normal[i][k]),
                3..7 => f64::from(m.paint[i][k - 3]) / 255.0,
                _ => f64::from(m.rig[i][k - 7]),
            };
            Corner { place: V3::from(m.position[i].map(f64::from)) / error, own: from_fn(|k| own(k) / SLIGHT[k]) }
        };
        let corners: Vec<_> = (0..m.position.len()).map(corner).collect();
        for list in [&mut m.index, &mut m.thin].into_iter().filter(|list| !list.is_empty()) {
            let mut faces: Vec<[u32; 3]> = list.chunks_exact(3).map(|f| [f[0], f[1], f[2]]).collect();
            let mut pasts = vec![Past::NONE; corners.len()];
            for f in &faces {
                let mut past = Past::NONE;
                past.triangle(f.map(|i| &corners[i as usize]));
                f.iter().for_each(|i| pasts[*i as usize].add(&past));
            }
            pause().await;
            for most in [0.05, 0.25, 1.0] {
                while pass(&corners, &mut pasts, &mut faces, most) > faces.len() / 200 {
                    pause().await;
                }
            }
            *list = faces.concat();
        }

        // Leave out the corners that nothing needs any more
        const NONE: u32 = u32::MAX;
        let (mut now, mut kept) = (vec![NONE; corners.len()], vec![]);
        for i in m.index.iter_mut().chain(&mut m.thin) {
            let place = &mut now[*i as usize];
            if *place == NONE {
                *place = kept.len() as u32;
                kept.push(*i as usize);
            }
            *i = *place;
        }
        Model {
            position: kept.iter().map(|i| m.position[*i]).collect(),
            normal: kept.iter().map(|i| m.normal[*i]).collect(),
            paint: kept.iter().map(|i| m.paint[*i]).collect(),
            rig: kept.iter().map(|i| m.rig[*i]).collect(),
            ..m
        }
    }
}
