//! The way through a gate: to the kerb, over the road, and on to the next line.

use std::ops::Range;

use super::{narrow, wide};
use crate::prelude::*;
use crate::roads::*;
use crate::traffic::Traffic;

#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    /// number of the gate on its line
    pub gate: usize,
    /// here, the kerb, the far kerb, a spot on the next line; and the lengths of the three legs between them
    pub p: [[f32; 3]; 4],
    pub legs: [f32; 3],
    /// how far somebody has come
    pub done: f32,
    /// pace on the road, for those who were allowed to go
    pub pace: Option<f32>,
    /// the cell of the zebra crossing that they hold
    cell: Option<usize>,
    /// direction on the next line
    pub dir: i8,
}

/// The n-th cell of a zebra crossing, counted from the side where the gate is.
fn cell(q: &Zebra, side: f64, n: usize) -> usize {
    q.cell + if side < 0.0 { n } else { q.m - 1 - n }
}
/// Whether no vehicle holds one of these cells; there are none beyond the far kerb.
pub fn free(q: &Zebra, side: f64, cells: Range<usize>, traffic: &Traffic) -> bool {
    (cells.start..cells.end.min(q.m)).all(|n| traffic.cell_car[cell(q, side, n)] == 0)
}

impl Crossing {
    pub fn new(gate: usize, p: [P3; 4], dir: i8) -> Self {
        let p = p.map(narrow);
        let legs = [0, 1, 2].map(|i| {
            let (a, b) = (wide(p[i]), wide(p[i + 1]));
            hypot(b[0] - a[0], b[2] - a[2]) as f32
        });
        Self { gate, p, legs, done: 0.0, pace: None, cell: None, dir }
    }
    /// How far it is to the kerb, to the far kerb and to the next line.
    pub fn marks(&self) -> [f64; 3] {
        let [a, b, c] = wide(self.legs);
        [a, a + b, a + b + c]
    }
    /// The spot `now` metres on the way.
    pub fn spot(&self, now: f64, zebra: Option<&Zebra>) -> P3 {
        let [kerb, far, _] = self.marks();
        let (leg, from) = if now < kerb {
            (0, 0.0)
        } else if now < far {
            (1, kerb)
        } else {
            (2, far)
        };
        let f = (now - from) / or1(self.legs[leg] as f64);
        let (a, b) = (wide(self.p[leg]), wide(self.p[leg + 1]));
        let y = match zebra {
            Some(q) if leg == 1 && self.cell.is_some() => q.y + 0.05,
            Some(_) if leg == 1 && f < 0.5 => a[1],
            Some(_) if leg == 1 => b[1],
            _ => lerp(a[1], b[1], f),
        };
        [lerp(a[0], b[0], f), y, lerp(a[2], b[2], f)]
    }
    /// Takes the cell `now` metres on the way and leaves the one before. Returns false if a vehicle is there or in the
    /// next one.
    pub fn advance(&mut self, now: f64, q: &Zebra, side: f64, traffic: &mut Traffic) -> bool {
        let [kerb, far, _] = self.marks();
        let c = now - kerb - (self.legs[1] as f64 - 2.0 * q.half) / 2.0;
        let on_road = c > 0.0 && c < 2.0 * q.half && now < far;
        let n = on_road.then(|| ((c / q.size).floor() as usize).min(q.m - 1));
        let next = n.map(|n| cell(q, side, n));
        if next != self.cell {
            if n.is_some_and(|n| !free(q, side, n..n + 2, traffic)) {
                return false;
            }
            self.hold(next, traffic);
        }
        true
    }
    /// Lets go of the cell that somebody holds, and takes another one.
    pub fn hold(&mut self, cell: Option<usize>, traffic: &mut Traffic) {
        let people = &mut traffic.cell_ped;
        if let Some(old) = self.cell {
            people[old] = people[old].wrapping_sub(1);
        }
        if let Some(new) = cell {
            people[new] = people[new].wrapping_add(1);
        }
        self.cell = cell;
    }
}
