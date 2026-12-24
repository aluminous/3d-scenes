//! The dark hollows and bright shoulders of a crown.
use super::{Shown, Spray};
use crate::maths::{exp, round};
use crate::noise::lerp;
use crate::vec3::V3;

/// Side of a cell in which sprays are looked up. Those more than about a cell and a half away give no shade.
const CELL: f64 = 1.7;
const REACH2: f64 = 5.8;

/// A few sprays that stand for all, with the light they take.
struct Shades {
    /// The lowest cell, and the number of cells in each direction.
    first: [i32; 3],
    size: [i32; 3],
    cells: Vec<Vec<(V3, f64)>>,
}

/// Works out how much open sky each spray sees past its neighbours. It is the same at any distance.
pub(super) fn shade(leaves: &mut [Spray]) {
    let shades = Shades::new(leaves);
    for Spray { card, .. } in leaves {
        let middle = card.at + card.along * (card.h * 0.5);
        card.sky *= lerp(0.2, 1.0, exp(-shades.above(middle, card.normal) * 0.42));
    }
}

fn cell(p: V3) -> [i32; 3] {
    [p.x, p.y, p.z].map(|x| (x / CELL).floor() as i32)
}

impl Shades {
    fn new(leaves: &[Spray]) -> Self {
        let near = |spray: &&Spray| match spray.shown {
            Shown::Thinned => true,
            Shown::Moss => false,
            Shown::On(levels) => levels & 1 != 0,
        };
        let count = leaves.iter().filter(near).count();
        // about eleven hundred are enough, each of which then stands for several
        let step = round(count as f64 / 1100.0).max(1.0);
        let shade = |spray: &Spray| {
            let card = &spray.card;
            (card.at + card.along * (card.h * 0.5), card.w * card.h * 0.42 * step)
        };
        let sample: Vec<_> = leaves.iter().filter(near).step_by(step as usize).map(shade).collect();
        let (mut first, mut last) = ([0; 3], [0; 3]);
        for (at, _) in &sample {
            for (axis, i) in cell(*at).into_iter().enumerate() {
                first[axis] = first[axis].min(i);
                last[axis] = last[axis].max(i);
            }
        }
        let size = [0, 1, 2].map(|axis| last[axis] - first[axis] + 1);
        let mut shades = Shades { first, size, cells: Vec::new() };
        shades.cells.resize_with(size.iter().product::<i32>() as usize, Vec::new);
        for (at, amount) in sample {
            if let Some(i) = shades.index(cell(at)) {
                shades.cells[i].push((at, amount));
            }
        }
        shades
    }

    /// Place of a cell in the list, if it is not outside.
    fn index(&self, cell: [i32; 3]) -> Option<usize> {
        let mut index = 0;
        for ((cell, first), size) in cell.into_iter().zip(self.first).zip(self.size) {
            let i = cell - first;
            if !(0..size).contains(&i) {
                return None;
            }
            index = index * size as usize + i as usize;
        }
        Some(index)
    }

    /// Everything in the way of light that falls on `p` from the side of its normal.
    fn above(&self, p: V3, normal: V3) -> f64 {
        let [x, y, z] = cell(p);
        let mut sum = 0.0;
        for i in x - 1..=x + 1 {
            for j in y - 1..=y + 1 {
                for k in z - 1..=z + 1 {
                    let Some(index) = self.index([i, j, k]) else { continue };
                    for &(at, amount) in &self.cells[index] {
                        let to = at - p;
                        let (height, r2) = (to.dot(normal), to.dot(to));
                        if height > 0.0 && r2 < REACH2 {
                            sum += amount * height / ((r2 + 0.25) * (r2 + 0.01).sqrt());
                        }
                    }
                }
            }
        }
        sum
    }
}
