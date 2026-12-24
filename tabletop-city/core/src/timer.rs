//! How long each pass takes on the graphics card.

use std::sync::Mutex;

use wgpu::*;

/// The device needs `Features::TIMESTAMP_QUERY`.
pub struct Timer {
    set: QuerySet,
    ticks: Buffer,
    /// For the processor to read.
    pub read: Buffer,
    pub passes: Mutex<Vec<&'static str>>,
}
impl Timer {
    const MOST: u32 = 64;

    pub fn new(device: &Device) -> Self {
        let size = u64::from(Self::MOST) * 16;
        let buffer = |usage| {
            device.create_buffer(&BufferDescriptor { label: Some("ticks"), size, usage, mapped_at_creation: false })
        };
        Self {
            set: device.create_query_set(&QuerySetDescriptor {
                label: None,
                ty: QueryType::Timestamp,
                count: Self::MOST * 2,
            }),
            ticks: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            read: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            passes: Mutex::default(),
        }
    }
    /// Where the next pass writes its times: a beginning and an end.
    pub fn next(&self, pass: &'static str) -> Option<(&QuerySet, u32)> {
        let mut passes = self.passes.lock().ok()?;
        passes.push(pass);
        (passes.len() <= Self::MOST as usize).then(|| (&self.set, passes.len() as u32 * 2 - 2))
    }
    /// Puts all times where the processor can read them.
    pub fn collect(&self, encoder: &mut CommandEncoder) {
        encoder.resolve_query_set(&self.set, 0..Self::MOST * 2, &self.ticks, 0);
        encoder.copy_buffer_to_buffer(&self.ticks, 0, &self.read, 0, self.ticks.size());
    }
}
