//! In place of driver.rs on a Mac: wgpu on Metal as it comes. Metal keeps compiled shaders itself, and so far has refused none.
pub use super::notes::*;

pub fn instance() -> Option<wgpu::Instance> {
    let mut how = wgpu::InstanceDescriptor::new_without_display_handle();
    how.backends = wgpu::Backends::METAL;
    how.flags = wgpu::InstanceFlags::empty();
    Some(wgpu::Instance::new(how))
}

/// Nothing to keep.
pub enum Kept {}
impl Kept {
    pub fn open(_: &wgpu::Device, _: &std::path::Path) -> Option<Self> { None }
    pub fn save(&mut self) {}
    pub fn forget(&self) {}
}
