//! How far everything that moves by itself has come since the picture before. GSR 2 has to know that, or cars would leave smears.
//! The generator lists all that is in view anew each time, so whoever was where has to be found out first.

use tabletop_gen::draw::{Figure, Placed, Thing};
use wgpu::*;

use crate::gpu::*;

/// Something in one of these lists.
pub trait Listed: bytemuck::NoUninit {
    /// In metres from one picture to the next.
    const FARTHEST: f32;
    fn place(&self) -> [f32; 3];
    /// Whether the other one may be the same, by its looks.
    fn is_like(&self, other: &Self) -> bool;
}
impl Listed for Placed {
    const FARTHEST: f32 = 9.0;
    fn place(&self) -> [f32; 3] {
        self.m.map(|row| row[3])
    }
    fn is_like(&self, _: &Self) -> bool {
        true
    }
}
impl Listed for Thing {
    const FARTHEST: f32 = 5.0;
    fn place(&self) -> [f32; 3] {
        [self.a[0], self.a[1], self.a[2]]
    }
    /// The last number is not a colour, but goes from one to the next.
    fn is_like(&self, other: &Self) -> bool {
        self.col == other.col
    }
}
impl Listed for Figure {
    const FARTHEST: f32 = 1.0;
    fn place(&self) -> [f32; 3] {
        [self.a[0], self.a[1], self.a[2]]
    }
    fn is_like(&self, other: &Self) -> bool {
        (self.c, self.d) == (other.c, other.d)
    }
}

/// Adds how far each one has come since it was in the other list, or 0 if it was not. Both lists have the same order, but some
/// have come into view or gone.
fn compare<T: Listed>(now: &[T], was: &[T], steps: &mut Vec<[f32; 3]>) {
    /// So many may have gone at once.
    const GONE: usize = 256;
    let mut rest = was;
    for one in now {
        let to = one.place();
        let step = |from: &T| std::array::from_fn(|k| to[k] - from.place()[k]);
        let is_near = |[x, y, z]: [f32; 3]| x * x + y * y + z * z < T::FARTHEST * T::FARTHEST;
        let found = rest.iter().take(GONE).position(|w| w.is_like(one) && is_near(step(w)));
        steps.push(found.map_or([0.0; 3], |i| step(&rest[i])));
        rest = &rest[found.map_or(0, |i| i + 1)..];
    }
}

/// The steps of one list, for the graphics card.
pub struct Steps {
    pub buffer: Buffer,
    list: Vec<[f32; 3]>,
}
impl Steps {
    pub fn new(gpu: &Gpu, most: usize) -> Self {
        let size = (most.max(1) * size_of::<[f32; 3]>()) as u64;
        Self { buffer: gpu.buffer("steps", BufferUsages::VERTEX, size), list: Vec::with_capacity(most) }
    }
    /// Every pair of lists holds things of one kind, now and before.
    pub fn tell<'a, T: Listed>(&mut self, gpu: &Gpu, pairs: impl Iterator<Item = [&'a [T]; 2]>) {
        self.list.clear();
        pairs.for_each(|[now, was]| compare(now, was, &mut self.list));
        gpu.write(&self.buffer, &self.list);
    }
}
impl Drop for Steps {
    fn drop(&mut self) {
        self.buffer.destroy();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(number: u8, x: f32) -> Thing {
        Thing { a: [x, 0.0, 7.0, 1.0], col: [200, 200, 200, number.wrapping_mul(37)], ..Thing::default() }
    }

    #[test]
    fn everybody_is_found_again() {
        // the second one has driven out of view, the fourth one into it, and the last one is suddenly elsewhere
        let was = [car(1, 10.0), car(2, 20.0), car(3, 30.0), car(5, 50.0), car(6, 60.0)];
        let now = [car(1, 10.5), car(3, 29.0), car(4, 40.0), car(5, 50.0), car(6, 90.0)];
        let mut steps = Vec::new();
        compare(&now, &was, &mut steps);
        assert_eq!(steps.iter().map(|s| s[0]).collect::<Vec<_>>(), [0.5, -1.0, 0.0, 0.0, 0.0]);
        assert!(steps.iter().all(|s| s[1] == 0.0 && s[2] == 0.0));
    }
}
