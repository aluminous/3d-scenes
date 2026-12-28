//! Every system without MetalFX.
use crate::{Light, Seen, Shot};
use wgpu::*;

pub enum Scaler {}
impl Scaler {
    pub fn run(&self, _: &Device, _: Option<Shot>) -> Option<CommandBuffer> {
        match *self {}
    }
}
pub fn can(_: &Device) -> bool {
    false
}
pub fn spatial(_: &Device, _: &Queue, _: &Texture, _: &Texture, _: Light) -> Option<Scaler> {
    None
}
pub fn temporal(_: &Device, _: &Queue, _: Seen, _: &Texture) -> Option<Scaler> {
    None
}
