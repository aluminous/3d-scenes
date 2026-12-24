//! Pictures of the plan of the city: how high the ground is, where the shore runs, and the light of the street lamps.

use tabletop_gen::world::World;
use wgpu::*;

use crate::gpu::*;

pub struct Plan {
    pub heights: TextureView,
    pub shore: TextureView,
    pub lamps: TextureView,
}
impl Drop for Plan {
    fn drop(&mut self) {
        for v in [&self.heights, &self.shore, &self.lamps] {
            v.texture().destroy();
        }
    }
}
impl Plan {
    pub fn new(gpu: &Gpu, world: &World) -> Self {
        let (h, l) = (&world.heights, &world.lamps);
        let shore = tabletop_gen::land::shore_map(&world.cx);
        // a single point where there is nothing
        let picture = |label, size: [usize; 2], format, data: &[u8]| {
            let [w, h] = size.map(|s| s.max(1) as u32);
            let full = (w * h * format_size(format)) as usize;
            if data.len() == full {
                gpu.image(label, [w, h], format, data)
            } else {
                gpu.image(label, [1, 1], format, &[0; 8][..format_size(format) as usize])
            }
        };
        Self {
            heights: picture("heights", [h.n; 2], TextureFormat::Rgba16Float, bytemuck::cast_slice(&h.half)),
            shore: picture("shore", [shore.nx, shore.nz], TextureFormat::Rg16Float, bytemuck::cast_slice(&shore.data)),
            lamps: picture("lamps", [l.size; 2], TextureFormat::R8Unorm, &l.data),
        }
    }
}
fn format_size(format: TextureFormat) -> u32 {
    format.block_copy_size(None).unwrap_or(4)
}
