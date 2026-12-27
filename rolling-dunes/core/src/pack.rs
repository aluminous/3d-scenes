//! How the land is kept in the program: each height as its difference from what its neighbors let expect, in as few bits as
//! that takes. `grow` writes it, the scene reads it.

use crate::work::{now, Work};

/// Rows of `n` numbers with steps of `step` between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub n: usize,
    pub low: f32,
    pub step: f32,
    pub values: Vec<u32>,
}

/// No number is larger: of a land some hundred meters high that is a millimeter or so.
pub const MOST: u32 = (1 << 18) - 1;

impl Grid {
    pub fn new(n: usize, values: &[f32], step: f32) -> Self {
        let low = values.iter().copied().fold(f32::MAX, f32::min);
        let values = values.iter().map(|v| ((v - low) / step).round().clamp(0., MOST as f32) as u32).collect();
        Self { n, low, step, values }
    }
    pub fn numbers(&self) -> Vec<f32> {
        self.values.iter().map(|v| *v as f32 * self.step + self.low).collect()
    }
}

/// How many bits of a number are written as they are: so many as the last ones had need of.
struct Habit(u32);

impl Habit {
    fn bits(&self) -> u32 {
        (self.0 / 16).checked_ilog2().unwrap_or(0)
    }
    fn learn(&mut self, v: u32) {
        self.0 = self.0 - self.0 / 16 + v;
    }
}

/// So many ones in a row mean that all of it follows, in so many bits.
const LONG: u32 = 20;
const WHOLE: u32 = 24;

fn guess(v: &[u32], n: usize, i: usize) -> i32 {
    let at = |k: usize| v[k] as i32;
    match (i % n, i / n) {
        (0, 0) => 0,
        (_, 0) => at(i - 1),
        (0, _) => at(i - n),
        (1, _) | (_, 1) => at(i - 1) + at(i - n) - at(i - n - 1),
        // the slope of the row above goes on, and bends as it did
        _ => {
            let flat = at(i - 1) + at(i - n) - at(i - n - 1);
            let along = 2 * at(i - 1) - at(i - 2);
            let down = 2 * at(i - n) - at(i - 2 * n);
            (2 * flat + along + down + 2) >> 2
        }
    }
}

pub fn pack(g: &Grid, out: &mut Vec<u8>) {
    out.extend((g.n as u32).to_le_bytes());
    out.extend(g.low.to_le_bytes());
    out.extend(g.step.to_le_bytes());
    let size_at = out.len();
    out.extend([0; 4]);
    let (mut hold, mut held) = (0u64, 0u32);
    let mut put = |out: &mut Vec<u8>, v: u32, bits: u32| {
        hold = hold << bits | u64::from(v);
        held += bits;
        while held >= 8 {
            held -= 8;
            out.push((hold >> held) as u8);
        }
    };
    let mut habit = Habit(256);
    for i in 0..g.values.len() {
        let d = g.values[i] as i32 - guess(&g.values, g.n, i);
        let v = ((d << 1) ^ (d >> 31)) as u32;
        let k = habit.bits();
        let ones = v >> k;
        if ones < LONG {
            put(out, (1 << (ones + 1)) - 2, ones + 1);
            put(out, v & ((1 << k) - 1), k);
        } else {
            put(out, (1 << LONG) - 1, LONG);
            put(out, v, WHOLE);
        }
        habit.learn(v);
    }
    put(out, 0, 7);
    let size = (out.len() - size_at - 4) as u32;
    out[size_at..size_at + 4].copy_from_slice(&size.to_le_bytes());
}

/// Reads one square grid and moves `bytes` on to what comes after it.
pub fn unpack(bytes: &mut &[u8]) -> Grid {
    now(unpacked(bytes, None, &mut Work::default()))
}

/// The same for one with so many rows.
pub fn unpack_rows(bytes: &mut &[u8], rows: usize) -> Grid {
    now(unpacked(bytes, Some(rows), &mut Work::default()))
}

/// The same bit by bit. No number of rows: as many as columns.
pub(crate) async fn unpacked(bytes: &mut &[u8], rows: Option<usize>, work: &mut Work) -> Grid {
    let word = |b: &mut &[u8]| {
        let (a, rest) = b.split_at(4);
        *b = rest;
        [a[0], a[1], a[2], a[3]]
    };
    let n = u32::from_le_bytes(word(bytes)) as usize;
    let rows = rows.unwrap_or(n);
    let low = f32::from_le_bytes(word(bytes));
    let step = f32::from_le_bytes(word(bytes));
    let size = u32::from_le_bytes(word(bytes)) as usize;
    let (data, rest) = bytes.split_at(size);
    *bytes = rest;
    let (mut hold, mut held, mut next) = (0u64, 0u32, data.iter());
    // the coming bits, at the top of `hold`
    let mut fill = |hold: &mut u64, held: &mut u32| {
        while *held <= 56 {
            *hold |= u64::from(*next.next().unwrap_or(&0)) << (56 - *held);
            *held += 8;
        }
    };
    let mut habit = Habit(256);
    let mut values = vec![0u32; n * rows];
    for i in 0..n * rows {
        if i % n == 0 {
            work.step(20).await;
        }
        fill(&mut hold, &mut held);
        let ones = hold.leading_ones().min(LONG);
        let k = if ones == LONG { WHOLE } else { habit.bits() };
        let skip = if ones == LONG { LONG } else { ones + 1 };
        hold <<= skip;
        let low_bits = if k == 0 { 0 } else { (hold >> (64 - k)) as u32 };
        hold <<= k;
        held -= skip + k;
        let v = if ones == LONG { low_bits } else { ones << k | low_bits };
        let d = (v >> 1) as i32 ^ -((v & 1) as i32);
        values[i] = (guess(&values, n, i) + d) as u32;
        habit.learn(v);
    }
    Grid { n, low, step, values }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_back_the_same() {
        let n = 128;
        let hill = |i: usize| ((i % n) as f32 * 0.1).sin() * 20. + ((i / n) as f32 * 0.07).cos() * 9.;
        let mut a = Grid::new(n, &(0..n * n).map(hill).collect::<Vec<_>>(), 0.001);
        // and jumps from one end to the other
        for i in (0..n * n).step_by(97) {
            a.values[i] = if i % 2 == 0 { MOST } else { 0 };
        }
        let mut b = a.clone();
        b.values.reverse();
        b.values.truncate(n * 50);
        let mut bytes = vec![];
        pack(&a, &mut bytes);
        pack(&b, &mut bytes);
        let mut rest = &bytes[..];
        assert_eq!(unpack(&mut rest), a);
        assert_eq!(unpack_rows(&mut rest, 50), b);
        assert!(rest.is_empty());
    }
}
