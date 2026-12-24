//! Finds things by the squares of the plan that they touch.

use crate::math::*;

/// The rectangle round some points of the plan.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub lo: P2,
    pub hi: P2,
}
impl Bounds {
    pub fn of(points: impl IntoIterator<Item = P2>) -> Self {
        let none = Self { lo: [f64::INFINITY; 2], hi: [f64::NEG_INFINITY; 2] };
        points
            .into_iter()
            .fold(none, |b, [x, z]| Self { lo: [b.lo[0].min(x), b.lo[1].min(z)], hi: [b.hi[0].max(x), b.hi[1].max(z)] })
    }
    pub fn grown(self, by: f64) -> Self {
        Self { lo: self.lo.map(|v| v - by), hi: self.hi.map(|v| v + by) }
    }
    fn is_empty(&self) -> bool {
        self.lo[0] > self.hi[0] || self.lo[1] > self.hi[1]
    }
}

/// A square of the plan: how many sides it lies from the origin along x and z.
pub type Square = [i32; 2];

/// For every square of the plan the numbers of all things that touch it, in rising order.
#[derive(Clone, Debug, Default)]
pub struct Cells {
    side: f64,
    /// the first square, and how many there are along x and z
    first: Square,
    count: [i32; 2],
    /// where the list of each square begins in `items`, and where the last one ends
    from: Vec<u32>,
    items: Vec<u32>,
}

impl Cells {
    /// Thing number i touches all squares that `bounds[i]` does.
    pub fn new(side: f64, bounds: &[Bounds]) -> Self {
        let mut cells = Self { side, ..Self::default() };
        let spans: Vec<(u32, Square, Square)> = (0..)
            .zip(bounds)
            .filter(|(_, b)| !b.is_empty())
            .map(|(i, b)| (i, cells.square(b.lo[0], b.lo[1]), cells.square(b.hi[0], b.hi[1])))
            .collect();
        let Some(&(_, a, b)) = spans.first() else { return cells };
        let (lo, hi) = spans.iter().fold((a, b), |(lo, hi), (_, a, b)| {
            ([lo[0].min(a[0]), lo[1].min(a[1])], [hi[0].max(b[0]), hi[1].max(b[1])])
        });
        (cells.first, cells.count) = (lo, [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1]);
        let touched = || {
            let cells = &cells;
            spans.iter().flat_map(move |&(i, a, b)| {
                (a[0]..=b[0]).flat_map(move |x| (a[1]..=b[1]).filter_map(move |z| Some((cells.index([x, z])?, i))))
            })
        };
        let mut from = vec![0; (cells.count[0] * cells.count[1]) as usize + 1];
        for (k, _) in touched() {
            from[k + 1] += 1;
        }
        for k in 1..from.len() {
            from[k] += from[k - 1];
        }
        let (mut next, mut items) = (from.clone(), vec![0; from[from.len() - 1] as usize]);
        for (k, i) in touched() {
            items[next[k] as usize] = i;
            next[k] += 1;
        }
        (cells.from, cells.items) = (from, items);
        cells
    }
    /// The lists of all squares, beginning with those that the first thing touches.
    pub fn lists(&self) -> Vec<&[u32]> {
        let list = |w: &[u32]| &self.items[w[0] as usize..w[1] as usize];
        let mut all: Vec<_> = self.from.windows(2).map(list).filter(|l| !l.is_empty()).collect();
        all.sort_by_key(|l| l[0]);
        all
    }
    /// The square that holds a spot.
    pub fn square(&self, x: f64, z: f64) -> Square {
        [x, z].map(|v| (v / self.side).floor() as i32)
    }
    fn index(&self, s: Square) -> Option<usize> {
        let (i, j) = (s[0].wrapping_sub(self.first[0]), s[1].wrapping_sub(self.first[1]));
        ((0..self.count[0]).contains(&i) && (0..self.count[1]).contains(&j)).then(|| (i * self.count[1] + j) as usize)
    }
    /// The things that touch a square.
    pub fn list(&self, s: Square) -> impl Iterator<Item = usize> + '_ {
        let k = self.index(s).map_or(0..0, |k| self.from[k] as usize..self.from[k + 1] as usize);
        self.items[k].iter().map(|&i| i as usize)
    }
    /// The things that touch the square that holds a spot.
    pub fn at(&self, x: f64, z: f64) -> impl Iterator<Item = usize> + '_ {
        self.list(self.square(x, z))
    }
}
