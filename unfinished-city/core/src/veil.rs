//! What stands behind something else need not be drawn.
use crate::{lens::View, math::*};

/// The page is looked at in squares of so many pixels.
pub const SQUARE: u32 = 16;
/// Distances are kept as log2 of metres times this, so that 16 bits reach farther than anyone can see.
const OCTAVE: f64 = 65535.0 / 16.0;

/// What an earlier frame knew about distance, square by square, and how that frame saw the city. A box that lies behind the farthest
/// thing in every square it touches cannot be seen. As the eye moves on, whatever hides things counts for less near its edges, and the
/// nearer it stands the sooner.
pub struct Veil {
    pub view: View,
    w: usize,
    h: usize,
    /// The farthest and the nearest thing in every square; how many squares are closed.
    far: Vec<u16>,
    near: Vec<u16>,
    closed: usize,
    /// The farthest thing within one square, two, and three.
    around: Option<[Vec<u16>; 3]>,
    /// What still hides things now that the eye has moved.
    now: Vec<u16>,
    /// How many pixels the page has turned since, and how many of something one metre away have come in since from the left, below, the
    /// right and above.
    turned: f64,
    come: [f64; 4],
}

/// The greatest of every square and its eight neighbours.
fn spread(a: &[u16], w: usize) -> Vec<u16> {
    let row = |i: usize| a[i - !i.is_multiple_of(w) as usize..=i + (i % w + 1 < w) as usize].iter().max();
    let rows: Vec<u16> = (0..a.len()).map(|i| *row(i).unwrap()).collect();
    let column = |i: usize| rows[if i < w { i } else { i - w }..].iter().step_by(w).take(if i < w { 2 } else { 3 }).max();
    (0..a.len()).map(|i| *column(i).unwrap()).collect()
}

impl Veil {
    /// `squares`: the farthest and the nearest thing in each, row by row from the bottom.
    pub fn new(view: View, w: usize, squares: impl Iterator<Item = [u16; 2]>) -> Self {
        let (far, near): (Vec<u16>, Vec<u16>) = squares.map(|[f, n]| (if f == 0 { u16::MAX } else { f }, n)).unzip();
        let closed = far.iter().filter(|f| **f < u16::MAX).count();
        Veil { view, w, h: far.len() / w, now: far.clone(), far, near, closed, around: None, turned: 0.0, come: [0.0; 4] }
    }

    /// Works out what can be relied on from where the eye is now, and will be after moving on by `go`. False if that is next to nothing.
    pub fn follow(&mut self, view: &View, go: V3) -> bool {
        self.turned = view.turned(&self.view);
        // how far something one metre away slides across the page: now, and by the next frame
        let (m, half) = (self.view.m.map(|x| x as f64), self.view.size.map(|x| x / 2.0));
        let slide = |d: V3| {
            let on = |r: usize| m[r] * d[0] + m[4 + r] * d[1] + m[8 + r] * d[2];
            [on(0) * half[0], on(1) * half[1], on(3)]
        };
        let moved = sub(view.eye, self.view.eye);
        let (a, b) = (slide(moved), slide(add(moved, go)));
        let comes = |s: V3| [-s[0] - half[0] * s[2], -s[1] - half[1] * s[2], s[0] - half[0] * s[2], s[1] - half[1] * s[2]];
        self.come = std::array::from_fn(|side| comes(a)[side].max(comes(b)[side]).max(0.0));
        if a.iter().chain(&b).all(|x| x.abs() < 1e-3) {
            self.now.copy_from_slice(&self.far);
            return true;
        }
        let around = self.around.get_or_insert_with(|| {
            let one = spread(&self.far, self.w);
            let two = spread(&one, self.w);
            let three = spread(&two, self.w);
            [one, two, three]
        });
        let mut closed = 0;
        for (i, now) in self.now.iter_mut().enumerate() {
            let at = [i % self.w, i / self.w];
            let [u, v] = [0, 1].map(|k| (at[k] as f64 + 0.5) * SQUARE as f64 - half[k]);
            let length = |s: V3| {
                let (x, y) = (s[0] - u * s[2], s[1] - v * s[2]);
                x * x + y * y
            };
            // log2 of how many pixels the nearest thing here slides
            let slid = length(a).max(length(b)).max(1e-6).log2() / 2.0 - self.near[i] as f64 / OCTAVE;
            *now = match slid {
                s if s <= 1.0 => self.far[i],
                s if s <= 4.0 => around[0][i],
                s if s <= 5.0 => around[1][i],
                s if s <= 5.58 => around[2][i],
                _ => u16::MAX,
            };
            closed += (*now < u16::MAX) as usize;
        }
        closed * 5 > self.closed
    }

    /// Is this box out of sight? Its corners are measured from the eye of back then.
    pub fn hides(&self, lo: V3, hi: V3) -> bool {
        let m = &self.view.m;
        let along = self.view.along();
        let edge: f64 = (0..3).map(|x| along[x] * if along[x] > 0.0 { lo[x] } else { hi[x] }).sum();
        let edge = edge * (0.994 - 1.5 * self.view.fine) - 0.7;
        if edge.is_nan() || edge <= 1.0 {
            return false;
        }
        // where its eight corners are on the page
        let row = |r: usize| [0, 1, 2].map(|c| [lo[c] * m[c * 4 + r] as f64, hi[c] * m[c * 4 + r] as f64]);
        let (x, y, w) = (row(0), row(1), row(3));
        let (mut from, mut to) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for k in 0..8 {
            let at = |r: &[[f64; 2]; 3]| r[0][k & 1] + r[1][k >> 1 & 1] + r[2][k >> 2];
            let q = 1.0 / at(&w);
            for (i, p) in [(at(&x) + m[12] as f64) * q, (at(&y) + m[13] as f64) * q].into_iter().enumerate() {
                from[i] = from[i].min(p);
                to[i] = to[i].max(p);
            }
        }
        // a part of it that was off the page may have come into view. What stood before it may have ended just beyond the edge as well; that would
        // cost more to follow up than the few pixels it is ever seen in are worth
        let beyond = [from[0] < -1.0, from[1] < -1.0, to[0] > 1.0, to[1] > 1.0];
        let little = (4.0 - self.turned) * edge;
        if beyond.into_iter().zip(self.come).any(|(beyond, come)| beyond && come > little) {
            return false;
        }
        let square = |i: usize, p: f64, more: f64| ((p + 1.0) * self.view.size[i] / 2.0 + more) / SQUARE as f64;
        let least = |i: usize| square(i, from[i], -3.0).max(0.0) as usize;
        let most = |i: usize, n: usize| (square(i, to[i], 3.0).floor() + 1.0).clamp(0.0, n as f64) as usize;
        let (columns, edge) = (least(0)..most(0, self.w), edge.log2() * OCTAVE);
        (least(1)..most(1, self.h)).all(|y| {
            let row = &self.now[y * self.w..][..self.w];
            row.get(columns.clone()).is_none_or(|r| r.iter().all(|far| (*far as f64) < edge))
        })
    }

    /// Metres to the nearest things in the middle of the page, leaving out a few odd ones.
    pub fn ahead(&self) -> f64 {
        let middle = |n: usize| (n as f64 * 0.37) as usize..(n as f64 * 0.63).ceil() as usize;
        let mut near: Vec<u16> = middle(self.h).flat_map(|y| middle(self.w).map(move |x| y * self.w + x)).map(|i| self.near[i]).collect();
        near.sort_unstable();
        near.get(near.len() / 12).map_or(1e4, |n| (*n as f64 / OCTAVE).exp2())
    }
}
