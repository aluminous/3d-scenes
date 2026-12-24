//! Cuts a polygon of any shape into triangles by snipping off its ears.
//! After https://github.com/mapbox/earcut (v2.2.4), for outlines without holes.

use crate::math::P2;

const NONE: usize = usize::MAX;

/// A corner of what is left of the outline.
struct Node {
    /// its number in the outline
    i: usize,
    x: f64,
    y: f64,
    prev: usize,
    next: usize,
    /// its place on a curve that keeps neighbours together, and the corners before and after it there
    z: i32,
    prev_z: usize,
    next_z: usize,
}

struct Ears {
    n: Vec<Node>,
    out: Vec<[usize; 3]>,
    min: P2,
    /// 0 for simple shapes, which need no index along a curve
    inv: f64,
}

/// Corner numbers of the triangles that fill the outline.
pub fn triangulate(p: &[P2]) -> Vec<[usize; 3]> {
    let mut len = p.len();
    if len > 2 && p[len - 1] == p[0] {
        len -= 1;
    }
    let p = &p[..len];
    let mut e = Ears { n: Vec::with_capacity(len * 3 / 2), out: Vec::with_capacity(len), min: [0.0; 2], inv: 0.0 };
    let Some(outer) = e.ring(p) else { return e.out };
    if e.n[outer].next == e.n[outer].prev {
        return e.out;
    }
    if len > 80 {
        let (mut min, mut max) = (p[0], p[0]);
        for q in p {
            for k in 0..2 {
                min[k] = min[k].min(q[k]);
                max[k] = max[k].max(q[k]);
            }
        }
        let size = (max[0] - min[0]).max(max[1] - min[1]);
        e.min = min;
        e.inv = if size != 0.0 { 32767.0 / size } else { 0.0 };
    }
    e.cut(Some(outer), 0);
    e.out
}

fn in_triangle(a: P2, b: P2, c: P2, p: P2) -> bool {
    (c[0] - p[0]) * (a[1] - p[1]) >= (a[0] - p[0]) * (c[1] - p[1])
        && (a[0] - p[0]) * (b[1] - p[1]) >= (b[0] - p[0]) * (a[1] - p[1])
        && (b[0] - p[0]) * (c[1] - p[1]) >= (c[0] - p[0]) * (b[1] - p[1])
}

impl Ears {
    fn ring(&mut self, p: &[P2]) -> Option<usize> {
        let len = p.len();
        let mut sum = 0.0;
        for i in 0..len {
            let (a, j) = (p[i], p[(i + len - 1) % len]);
            sum += (j[0] - a[0]) * (a[1] + j[1]);
        }
        let mut last = None;
        if sum > 0.0 {
            for (i, q) in p.iter().enumerate() {
                last = Some(self.insert(i, *q, last));
            }
        } else {
            for (i, q) in p.iter().enumerate().rev() {
                last = Some(self.insert(i, *q, last));
            }
        }
        let last = last?;
        let next = self.n[last].next;
        if self.same(last, next) {
            self.remove(last);
            return Some(next);
        }
        Some(last)
    }
    fn insert(&mut self, i: usize, q: P2, last: Option<usize>) -> usize {
        let id = self.n.len();
        let (prev, next) = match last {
            None => (id, id),
            Some(l) => (l, self.n[l].next),
        };
        self.n.push(Node { i, x: q[0], y: q[1], prev, next, z: 0, prev_z: NONE, next_z: NONE });
        self.n[next].prev = id;
        self.n[prev].next = id;
        id
    }
    fn remove(&mut self, p: usize) {
        let Node { prev, next, prev_z, next_z, .. } = self.n[p];
        self.n[next].prev = prev;
        self.n[prev].next = next;
        if prev_z != NONE {
            self.n[prev_z].next_z = next_z;
        }
        if next_z != NONE {
            self.n[next_z].prev_z = prev_z;
        }
    }
    fn xy(&self, p: usize) -> P2 {
        [self.n[p].x, self.n[p].y]
    }
    fn same(&self, a: usize, b: usize) -> bool {
        self.xy(a) == self.xy(b)
    }
    fn area(&self, p: usize, q: usize, r: usize) -> f64 {
        let (p, q, r) = (self.xy(p), self.xy(q), self.xy(r));
        (q[1] - p[1]) * (r[0] - q[0]) - (q[0] - p[0]) * (r[1] - q[1])
    }
    /// Drops points that lie on a straight line or on each other.
    fn filter(&mut self, start: usize, end: Option<usize>) -> usize {
        let (mut p, mut end) = (start, end.unwrap_or(start));
        loop {
            let (prev, next) = (self.n[p].prev, self.n[p].next);
            let mut again = false;
            if self.same(p, next) || self.area(prev, p, next) == 0.0 {
                self.remove(p);
                p = prev;
                end = prev;
                if p == self.n[p].next {
                    break;
                }
                again = true;
            } else {
                p = next;
            }
            if !again && p == end {
                break;
            }
        }
        end
    }
    fn cut(&mut self, ear: Option<usize>, pass: u32) {
        let Some(mut ear) = ear else { return };
        if pass == 0 && self.inv != 0.0 {
            self.index(ear);
        }
        let mut stop = ear;
        while self.n[ear].prev != self.n[ear].next {
            let (prev, next) = (self.n[ear].prev, self.n[ear].next);
            let clear = if self.inv != 0.0 { self.is_ear_indexed(ear) } else { self.is_ear(ear) };
            if clear {
                self.out.push([self.n[prev].i, self.n[ear].i, self.n[next].i]);
                self.remove(ear);
                ear = self.n[next].next; // leaves fewer slivers than the next one would
                stop = ear;
                continue;
            }
            ear = next;
            if ear == stop {
                match pass {
                    0 => {
                        let p = self.filter(ear, None);
                        self.cut(Some(p), 1);
                    }
                    1 => {
                        let p = self.filter(ear, None);
                        let p = self.cure(p);
                        self.cut(Some(p), 2);
                    }
                    _ => self.split(ear),
                }
                break;
            }
        }
    }
    fn bounds(a: P2, b: P2, c: P2) -> [f64; 4] {
        [a[0].min(b[0]).min(c[0]), a[1].min(b[1]).min(c[1]), a[0].max(b[0]).max(c[0]), a[1].max(b[1]).max(c[1])]
    }
    fn blocks(&self, p: usize, t: [P2; 3], b: [f64; 4]) -> bool {
        let q = self.xy(p);
        q[0] >= b[0]
            && q[0] <= b[2]
            && q[1] >= b[1]
            && q[1] <= b[3]
            && in_triangle(t[0], t[1], t[2], q)
            && self.area(self.n[p].prev, p, self.n[p].next) >= 0.0
    }
    fn is_ear(&self, ear: usize) -> bool {
        let (a, c) = (self.n[ear].prev, self.n[ear].next);
        if self.area(a, ear, c) >= 0.0 {
            return false;
        }
        let t = [self.xy(a), self.xy(ear), self.xy(c)];
        let b = Self::bounds(t[0], t[1], t[2]);
        let mut p = self.n[c].next;
        while p != a {
            if self.blocks(p, t, b) {
                return false;
            }
            p = self.n[p].next;
        }
        true
    }
    fn is_ear_indexed(&self, ear: usize) -> bool {
        let (a, c) = (self.n[ear].prev, self.n[ear].next);
        if self.area(a, ear, c) >= 0.0 {
            return false;
        }
        let t = [self.xy(a), self.xy(ear), self.xy(c)];
        let b = Self::bounds(t[0], t[1], t[2]);
        let (min_z, max_z) = (self.z_order(b[0], b[1]), self.z_order(b[2], b[3]));
        let hit = |p: usize| p != a && p != c && self.blocks(p, t, b);
        let (mut p, mut n) = (self.n[ear].prev_z, self.n[ear].next_z);
        while p != NONE && self.n[p].z >= min_z {
            if hit(p) {
                return false;
            }
            p = self.n[p].prev_z;
        }
        while n != NONE && self.n[n].z <= max_z {
            if hit(n) {
                return false;
            }
            n = self.n[n].next_z;
        }
        true
    }
    /// Snips off places where the outline crosses itself.
    fn cure(&mut self, start: usize) -> usize {
        let (mut p, mut start) = (start, start);
        loop {
            let (a, next) = (self.n[p].prev, self.n[p].next);
            let b = self.n[next].next;
            if !self.same(a, b) && self.intersects(a, p, next, b) && self.locally(a, b) && self.locally(b, a) {
                self.out.push([self.n[a].i, self.n[p].i, self.n[b].i]);
                self.remove(p);
                let next = self.n[p].next;
                self.remove(next);
                p = b;
                start = b;
            }
            p = self.n[p].next;
            if p == start {
                break;
            }
        }
        self.filter(p, None)
    }
    /// Splits what is left in two along a diagonal.
    fn split(&mut self, start: usize) {
        let mut a = start;
        loop {
            let mut b = self.n[self.n[a].next].next;
            while b != self.n[a].prev {
                if self.n[a].i != self.n[b].i && self.is_diagonal(a, b) {
                    let c = self.split_ring(a, b);
                    let next = self.n[a].next;
                    let a = self.filter(a, Some(next));
                    let next = self.n[c].next;
                    let c = self.filter(c, Some(next));
                    self.cut(Some(a), 0);
                    self.cut(Some(c), 0);
                    return;
                }
                b = self.n[b].next;
            }
            a = self.n[a].next;
            if a == start {
                break;
            }
        }
    }
    fn split_ring(&mut self, a: usize, b: usize) -> usize {
        let (an, bp) = (self.n[a].next, self.n[b].prev);
        let (a2, b2) = (self.n.len(), self.n.len() + 1);
        let copy = |n: &Node, prev, next| Node { i: n.i, x: n.x, y: n.y, prev, next, z: 0, prev_z: NONE, next_z: NONE };
        let (na, nb) = (copy(&self.n[a], b2, an), copy(&self.n[b], bp, a2));
        self.n.push(na);
        self.n.push(nb);
        self.n[a].next = b;
        self.n[b].prev = a;
        self.n[an].prev = a2;
        self.n[bp].next = b2;
        b2
    }
    fn is_diagonal(&self, a: usize, b: usize) -> bool {
        let (na, nb) = (&self.n[a], &self.n[b]);
        self.n[na.next].i != nb.i
            && self.n[na.prev].i != nb.i
            && !self.crosses(a, b)
            && (self.locally(a, b)
                && self.locally(b, a)
                && self.middle_inside(a, b)
                && (self.area(na.prev, a, nb.prev) != 0.0 || self.area(a, nb.prev, b) != 0.0)
                || self.same(a, b) && self.area(na.prev, a, na.next) > 0.0 && self.area(nb.prev, b, nb.next) > 0.0)
    }
    fn intersects(&self, p1: usize, q1: usize, p2: usize, q2: usize) -> bool {
        let sign = |v: f64| i32::from(v > 0.0) - i32::from(v < 0.0);
        let o = [
            sign(self.area(p1, q1, p2)),
            sign(self.area(p1, q1, q2)),
            sign(self.area(p2, q2, p1)),
            sign(self.area(p2, q2, q1)),
        ];
        let on = |p: usize, q: usize, r: usize| {
            let (p, q, r) = (self.xy(p), self.xy(q), self.xy(r));
            (0..2).all(|k| q[k] <= p[k].max(r[k]) && q[k] >= p[k].min(r[k]))
        };
        (o[0] != o[1] && o[2] != o[3])
            || (o[0] == 0 && on(p1, p2, q1))
            || (o[1] == 0 && on(p1, q2, q1))
            || (o[2] == 0 && on(p2, p1, q2))
            || (o[3] == 0 && on(p2, q1, q2))
    }
    fn crosses(&self, a: usize, b: usize) -> bool {
        let (ai, bi) = (self.n[a].i, self.n[b].i);
        let mut p = a;
        loop {
            let next = self.n[p].next;
            let (pi, ni) = (self.n[p].i, self.n[next].i);
            if pi != ai && ni != ai && pi != bi && ni != bi && self.intersects(p, next, a, b) {
                return true;
            }
            p = next;
            if p == a {
                return false;
            }
        }
    }
    fn locally(&self, a: usize, b: usize) -> bool {
        let (prev, next) = (self.n[a].prev, self.n[a].next);
        if self.area(prev, a, next) < 0.0 {
            self.area(a, b, next) >= 0.0 && self.area(a, prev, b) >= 0.0
        } else {
            self.area(a, b, prev) < 0.0 || self.area(a, next, b) < 0.0
        }
    }
    fn middle_inside(&self, a: usize, b: usize) -> bool {
        let (px, py) = ((self.n[a].x + self.n[b].x) / 2.0, (self.n[a].y + self.n[b].y) / 2.0);
        let (mut p, mut inside) = (a, false);
        loop {
            let next = self.n[p].next;
            let (u, v) = (self.xy(p), self.xy(next));
            if (u[1] > py) != (v[1] > py) && v[1] != u[1] && px < (v[0] - u[0]) * (py - u[1]) / (v[1] - u[1]) + u[0] {
                inside = !inside;
            }
            p = next;
            if p == a {
                return inside;
            }
        }
    }
    /// Links the corners in the order of a curve that keeps neighbours together.
    fn index(&mut self, start: usize) {
        let mut ids = Vec::new();
        let mut p = start;
        loop {
            if self.n[p].z == 0 {
                self.n[p].z = self.z_order(self.n[p].x, self.n[p].y);
            }
            ids.push(p);
            p = self.n[p].next;
            if p == start {
                break;
            }
        }
        ids.sort_by_key(|&p| self.n[p].z);
        for k in 0..ids.len() {
            self.n[ids[k]].prev_z = if k > 0 { ids[k - 1] } else { NONE };
            self.n[ids[k]].next_z = if k + 1 < ids.len() { ids[k + 1] } else { NONE };
        }
    }
    fn z_order(&self, x: f64, y: f64) -> i32 {
        let spread = |v: f64| {
            let mut v = v as i32;
            v = (v | (v << 8)) & 0x00FF00FF;
            v = (v | (v << 4)) & 0x0F0F0F0F;
            v = (v | (v << 2)) & 0x33333333;
            (v | (v << 1)) & 0x55555555
        };
        spread((x - self.min[0]) * self.inv) | (spread((y - self.min[1]) * self.inv) << 1)
    }
}
