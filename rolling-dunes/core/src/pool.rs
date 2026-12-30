//! Room for the triangles of many rocks in a few large buffers, so that one step draws as many of them as possible.

use crate::gpu::*;
use crate::rocks::Triangle;
use std::ops::Range;
use wgpu::*;

/// A buffer has room for so many triangles: 8 MB. The shader can count up to `MOST` of them (`rock.wgsl`).
const PAGE: u32 = 1 << 17;
const MOST: u32 = 1 << 20;

struct Page {
    buffer: Buffer,
    group: BindGroup,
    /// What is not in use, in order.
    free: Vec<Range<u32>>,
}

/// Where the triangles of a rock are: in which buffer, from which on, and how many.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Room {
    pub page: usize,
    pub first: u32,
    pub count: u32,
}

#[derive(Default)]
pub struct Pool(Vec<Page>);

/// Takes so many from the first stretch that is long enough.
fn take(free: &mut Vec<Range<u32>>, count: u32) -> Option<u32> {
    let k = free.iter().position(|r| r.end - r.start >= count)?;
    let first = free[k].start;
    free[k].start += count;
    if free[k].is_empty() {
        free.remove(k);
    }
    Some(first)
}

/// Gives a stretch back.
fn give(free: &mut Vec<Range<u32>>, back: Range<u32>) {
    let k = free.partition_point(|r| r.start < back.start);
    free.insert(k, back);
    // it grows together with what is free on both sides
    for k in [k + 1, k] {
        if k > 0 && k < free.len() && free[k - 1].end == free[k].start {
            free[k - 1].end = free[k].end;
            free.remove(k);
        }
    }
}

impl Pool {
    /// Finds room for so many triangles, and makes some if there is none. `more`: how many others will soon be needed.
    pub fn room(&mut self, gpu: &Gpu, own: &BindGroupLayout, count: u32, more: u32) -> Room {
        if count == 0 {
            return Room::default();
        }
        let found = self.0.iter_mut().enumerate().find_map(|(page, p)| Some((page, take(&mut p.free, count)?)));
        let (page, first) = found.unwrap_or_else(|| {
            let size = (count + more).clamp(PAGE, MOST).max(count);
            let buffer = gpu.buffer("rock", BufferUsages::STORAGE, size as usize * std::mem::size_of::<Triangle>());
            let group = gpu.bind("rock", own, &[buffer.as_entire_binding()]);
            self.0.push(Page { buffer, group, free: std::iter::once(count..size).filter(|r| !r.is_empty()).collect() });
            (self.0.len() - 1, 0)
        });
        Room { page, first, count }
    }

    /// Writes some of them, from number `from` on.
    pub fn write(&self, gpu: &Gpu, room: Room, from: usize, some: &[Triangle]) {
        if let Some(p) = self.0.get(room.page).filter(|_| !some.is_empty()) {
            let at = (room.first as usize + from) * std::mem::size_of::<Triangle>();
            gpu.queue.write_buffer(&p.buffer, at as u64, bytemuck::cast_slice(some));
        }
    }

    /// Nobody needs them any more.
    pub fn leave(&mut self, room: Room) {
        if let Some(p) = self.0.get_mut(room.page).filter(|_| room.count > 0) {
            give(&mut p.free, room.first..room.first + room.count);
        }
    }

    pub fn group(&self, page: usize) -> Option<&BindGroup> {
        self.0.get(page).map(|p| &p.group)
    }

    pub fn pages(&self) -> usize {
        self.0.len()
    }

    /// How many triangles it has room for, and how many of these are in use.
    pub fn size(&self) -> [usize; 2] {
        let all: u64 = self.0.iter().map(|p| p.buffer.size() / std::mem::size_of::<Triangle>() as u64).sum();
        let free: u32 = self.0.iter().flat_map(|p| &p.free).map(|r| r.end - r.start).sum();
        [all as usize, all as usize - free as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever comes and goes, no two have the same room, and in the end all of it is free again.
    #[test]
    fn nobody_shares_a_room() {
        let mut free = std::iter::once(0..10_000).collect();
        let mut dice = crate::rocks::Dice::new(5);
        let mut all: Vec<Range<u32>> = vec![];
        for _ in 0..4000 {
            if dice.roll() < 0.52 {
                let count = 1 + (dice.roll() * 400.) as u32;
                if let Some(first) = take(&mut free, count) {
                    let new = first..first + count;
                    assert!(new.end <= 10_000 && all.iter().all(|r| r.end <= new.start || new.end <= r.start));
                    all.push(new);
                }
            } else if !all.is_empty() {
                let k = (dice.roll() * all.len() as f32) as usize % all.len();
                give(&mut free, all.swap_remove(k));
            }
            let used: u32 = all.iter().map(|r| r.end - r.start).sum();
            assert_eq!(used + free.iter().map(|r| r.end - r.start).sum::<u32>(), 10_000);
            assert!(free.windows(2).all(|w| w[0].end < w[1].start), "{free:?}");
        }
        for r in all {
            give(&mut free, r);
        }
        assert!(free.len() == 1 && free[0] == (0..10_000));
    }
}
