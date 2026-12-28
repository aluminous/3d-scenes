//! How long each pass of a frame takes on the graphics card.
//!
//! A scene's renderer asks [`Timer::next`] where a pass writes its times, and calls [`Timer::collect`] before it hands the
//! frame over. A tool then reads them with [`Timer::times`].

use std::sync::Mutex;

use wgpu::*;

/// The device needs `Features::TIMESTAMP_QUERY`.
pub struct Timer {
    set: QuerySet,
    ticks: Buffer,
    /// For the processor to read: a beginning and an end for each pass.
    read: Buffer,
    passes: Mutex<Vec<&'static str>>,
}

impl Timer {
    /// Passes that can be timed in one frame. Those after them are not.
    const MOST: u32 = 64;

    pub fn new(device: &Device) -> Self {
        let size = u64::from(Self::MOST) * 16;
        let buffer = |usage| {
            device.create_buffer(&BufferDescriptor { label: Some("ticks"), size, usage, mapped_at_creation: false })
        };
        let set = QuerySetDescriptor { label: Some("ticks"), ty: QueryType::Timestamp, count: Self::MOST * 2 };
        Self {
            set: device.create_query_set(&set),
            ticks: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            read: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            passes: Mutex::default(),
        }
    }

    /// Where the next pass writes its times: the set, and the number of its beginning. Its end is the number after that.
    pub fn next(&self, pass: &'static str) -> Option<(&QuerySet, u32)> {
        let mut passes = self.passes.lock().ok()?;
        passes.push(pass);
        (passes.len() <= Self::MOST as usize).then(|| (&self.set, passes.len() as u32 * 2 - 2))
    }

    /// Puts all times where the processor can read them. Call it once all passes of the frame have begun.
    pub fn collect(&self, encoder: &mut CommandEncoder) {
        encoder.resolve_query_set(&self.set, 0..Self::MOST * 2, &self.ticks, 0);
        encoder.copy_buffer_to_buffer(&self.ticks, 0, &self.read, 0, self.ticks.size());
    }

    /// Forgets the passes so far, so that only those from now on are timed. For frames whose times nobody has read.
    pub fn clear(&self) {
        self.passes.lock().expect("one thread draws").clear();
    }

    /// Waits for the frame, and tells how many milliseconds each of its passes took, in the order they began. Passes with the
    /// same name are added up. After this, a new frame can be timed.
    pub fn times(&self, device: &Device, queue: &Queue) -> Vec<(&'static str, f64)> {
        let passes = std::mem::take(&mut *self.passes.lock().expect("one thread draws"));
        self.read.map_async(MapMode::Read, .., |r| r.expect("the times cannot be read"));
        device.poll(PollType::wait_indefinitely()).expect("the graphics device is gone");
        let bytes = self.read.get_mapped_range(..).expect("the times cannot be read");
        let ticks = bytes.chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().expect("eight bytes")));
        let ticks: Vec<u64> = ticks.collect();
        let tick = f64::from(queue.get_timestamp_period()) / 1e6;
        let mut times: Vec<(&str, f64)> = Vec::new();
        for (pass, t) in passes.into_iter().zip(ticks.chunks_exact(2)) {
            let took = t[1].saturating_sub(t[0]) as f64 * tick;
            match times.iter_mut().find(|(p, _)| *p == pass) {
                Some((_, all)) => *all += took,
                None => times.push((pass, took)),
            }
        }
        drop(bytes);
        self.read.unmap();
        times
    }
}
