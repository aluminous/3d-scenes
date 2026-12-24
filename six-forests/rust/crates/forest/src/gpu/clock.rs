//! Measures how long each part of a frame keeps the graphics device busy. For tools only: it needs features that a
//! browser does not have.
use std::cell::RefCell;

/// Moments that can be noted in one frame.
const ROOM: u32 = 64;

pub struct Clock {
    moments: wgpu::QuerySet,
    /// Where the moments are gathered, and from where the CPU reads them.
    gathered: wgpu::Buffer,
    readable: wgpu::Buffer,
    /// What ended at each moment.
    names: RefCell<Vec<&'static str>>,
    /// Milliseconds between two ticks.
    tick: f64,
}

impl Clock {
    /// What the device must be able to do.
    pub const FEATURES: wgpu::Features =
        wgpu::Features::TIMESTAMP_QUERY.union(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS);

    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let space = |usage| {
            let size = u64::from(ROOM * wgpu::QUERY_SIZE);
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("clock"),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        Clock {
            moments: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("clock"),
                ty: wgpu::QueryType::Timestamp,
                count: ROOM,
            }),
            gathered: space(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            readable: space(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
            names: RefCell::default(),
            tick: f64::from(queue.get_timestamp_period()) / 1e6,
        }
    }

    /// The time since the mark before belongs to `name`.
    pub fn mark(&self, enc: &mut wgpu::CommandEncoder, name: &'static str) {
        let mut names = self.names.borrow_mut();
        if (names.len() as u32) < ROOM {
            enc.write_timestamp(&self.moments, names.len() as u32);
            names.push(name);
        }
    }

    /// Call when all parts of the frame are marked, before its commands go to the device.
    pub fn gather(&self, enc: &mut wgpu::CommandEncoder) {
        let count = self.names.borrow().len() as u32;
        enc.resolve_query_set(&self.moments, 0..count, &self.gathered, 0);
        enc.copy_buffer_to_buffer(&self.gathered, 0, &self.readable, 0, self.gathered.size());
    }

    /// Wait for the frame, and tell how many milliseconds each part took. The first mark only starts the clock.
    pub fn read(&self, device: &wgpu::Device) -> Vec<(&'static str, f64)> {
        self.readable.map_async(wgpu::MapMode::Read, .., |result| result.expect("the clock could not be read"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("the device was lost");
        let bytes = self.readable.get_mapped_range(..).expect("mapped above");
        let moments: Vec<u64> = bytes.chunks_exact(8).map(bytemuck::pod_read_unaligned).collect();
        drop(bytes);
        self.readable.unmap();
        let names = std::mem::take(&mut *self.names.borrow_mut());
        let took = moments.windows(2).map(|pair| pair[1].saturating_sub(pair[0]) as f64 * self.tick);
        names.into_iter().skip(1).zip(took).collect()
    }
}
