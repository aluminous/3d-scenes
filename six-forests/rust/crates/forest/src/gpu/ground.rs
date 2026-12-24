//! The land itself, and the birds above the lake.
use super::{
    kit::{Gpu, Raster, solid_in_scene},
    shapes::Shapes,
    textures::Materials,
};
use crate::engine::Step;
use glam::{DVec3, DVec4, dvec3};
use grow::{
    noise::Rng,
    small,
    world::{HALF, N, World},
};
use std::ops::Range;
use wgpu::{BufferUsages, Face, VertexBufferLayout, VertexStepMode, vertex_attr_array};

/// The land is drawn in square chunks: how many along a side of the map, and the size of one in metres and in points of
/// the height map.
const CHUNKS: usize = 16;
const CHUNK: f64 = 2.0 * HALF / CHUNKS as f64;
const POINTS: usize = N / CHUNKS;
/// Chunks nearer than this are drawn in full detail, in the next lower one, and so on.
const LEVELS: [f64; 3] = [70.0, 190.0, 380.0];
/// Chunks whose [`Bounds`] are higher than this, in metres, have crags.
const CRAGS: f64 = 140.0;
const BIRDS: u32 = 46;

pub struct Ground {
    terrain: wgpu::RenderPipeline,
    bird: wgpu::RenderPipeline,
    /// A chunk at each level of detail, and a bird.
    chunk_shapes: Shapes,
    bird_shape: Shapes,
    /// Four random numbers for each bird.
    flocks: wgpu::Buffer,
    bounds: Vec<Bounds>,
    /// The chunks in view, sorted by level, and which of them belong to each level.
    places: wgpu::Buffer,
    levels: [Range<u32>; LEVELS.len() + 1],
}

/// The corner of a chunk on the map, and how far its skirt hangs down (see terrain.wgsl).
type Place = [f32; 3];

impl Ground {
    pub fn new(gpu: &Gpu, materials: &Materials) -> Self {
        let shader = gpu.shader("terrain", &[]);
        let place = per_instance(size_of::<Place>(), &vertex_attr_array![1 => Float32x3]);
        let terrain = gpu.raster(&Raster {
            groups: &[&materials.ground_layout],
            buffers: &[Shapes::PLACE, place],
            cull: Some(Face::Back),
            ..solid_in_scene("terrain", &shader, ["vs_ground", "fs_ground"])
        });
        let seed = per_instance(size_of::<[f32; 4]>(), &vertex_attr_array![1 => Float32x4]);
        let bird = gpu.raster(&Raster {
            buffers: &[Shapes::PLACE, seed],
            ..solid_in_scene("birds", &gpu.shader("birds", &[]), ["vs_bird", "fs_bird"])
        });
        let seeds = small::seeds_from(&mut Rng::new(6), BIRDS as usize);
        let room = (CHUNKS * CHUNKS * size_of::<Place>()) as u64;
        Ground {
            terrain,
            bird,
            chunk_shapes: Shapes::new(gpu, "chunks", &[0, 1, 2, 3].map(small::ground_chunk), 3),
            bird_shape: Shapes::new(gpu, "bird", &[small::bird()], 3),
            flocks: gpu.buffer("flocks", bytemuck::cast_slice(&seeds), BufferUsages::VERTEX),
            bounds: Vec::new(),
            places: gpu.space("chunks in view", room, BufferUsages::VERTEX | BufferUsages::COPY_DST),
            levels: Default::default(),
        }
    }

    pub fn set_world(&mut self, world: &World) {
        let chunks = (0..CHUNKS).flat_map(|row| (0..CHUNKS).map(move |column| (column, row)));
        self.bounds = chunks.map(|(column, row)| Bounds::of_chunk(world, column, row)).collect();
    }

    /// Choose the chunks in view, and how much detail each deserves.
    pub fn gather(&mut self, gpu: &Gpu, step: &Step) {
        let mut places: [Vec<Place>; LEVELS.len() + 1] = Default::default();
        for chunk in self.bounds.iter().filter(|chunk| chunk.in_view(&step.planes)) {
            // Crags show against the sky, so they keep their detail much farther out
            let (nearer, skirt) = if chunk.high.y - chunk.low.y > CRAGS { (0.45, 3.0) } else { (1.0, 1.0) };
            let distance = chunk.distance(step.cam) * nearer;
            let level = LEVELS.iter().filter(|&&end| distance >= end).count();
            places[level].push([chunk.low.x as f32, chunk.low.z as f32, skirt * (1.0 + 2.0 * level as f32)]);
        }
        let mut first = 0;
        for (range, places) in self.levels.iter_mut().zip(&places) {
            *range = first..first + places.len() as u32;
            first = range.end;
        }
        gpu.queue.write_buffer(&self.places, 0, bytemuck::cast_slice(&places.concat()));
    }

    pub fn draw_terrain(&self, pass: &mut wgpu::RenderPass) {
        pass.set_pipeline(&self.terrain);
        self.chunk_shapes.bind(pass);
        pass.set_vertex_buffer(1, self.places.slice(..));
        for (shape, places) in self.chunk_shapes.parts.iter().zip(&self.levels) {
            shape.draw(pass, places.clone());
        }
    }

    pub fn draw_birds(&self, pass: &mut wgpu::RenderPass) {
        pass.set_pipeline(&self.bird);
        self.bird_shape.bind(pass);
        pass.set_vertex_buffer(1, self.flocks.slice(..));
        self.bird_shape.parts[0].draw(pass, 0..BIRDS);
    }
}

fn per_instance(size: usize, attributes: &[wgpu::VertexAttribute]) -> VertexBufferLayout<'_> {
    VertexBufferLayout { array_stride: size as u64, step_mode: VertexStepMode::Instance, attributes }
}

/// Two opposite corners of a box around some land.
pub struct Bounds {
    pub low: DVec3,
    pub high: DVec3,
}

impl Bounds {
    fn of_chunk(world: &World, column: usize, row: usize) -> Self {
        // Every fourth point is enough to tell how high the land reaches, give or take four metres
        let points = |i: usize| (i * POINTS..=((i + 1) * POINTS).min(N - 1)).step_by(4);
        let heights = points(row).flat_map(|z| points(column).map(move |x| f64::from(world.h[z * N + x])));
        let (low, high) = heights.fold((f64::MAX, f64::MIN), |(low, high), h| (low.min(h), high.max(h)));
        let corner = |i: usize, y, j: usize| dvec3(i as f64 * CHUNK - HALF, y, j as f64 * CHUNK - HALF);
        let mut bounds = Bounds { low: corner(column, low - 4.0, row), high: corner(column + 1, high + 4.0, row + 1) };
        // The gullies in the rim are not in these heights. They change them by up to 40 metres
        let farthest = bounds.low.abs().max(bounds.high.abs());
        if farthest.x.hypot(farthest.z) > 550.0 {
            bounds.low.y -= 36.0;
            bounds.high.y += 36.0;
        }
        bounds
    }

    /// `planes`: normal and offset of the edges of the view, positive inside.
    pub fn in_view(&self, planes: &[DVec4; 6]) -> bool {
        planes.iter().all(|plane| {
            let normal = plane.truncate();
            let innermost = DVec3::select(normal.cmpgt(DVec3::ZERO), self.high, self.low);
            normal.dot(innermost) + plane.w >= 0.0
        })
    }

    fn distance(&self, place: DVec3) -> f64 {
        place.clamp(self.low, self.high).distance(place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUBE: Bounds = Bounds { low: DVec3::ZERO, high: DVec3::ONE };

    #[test]
    fn distance_is_to_the_nearest_point_of_a_chunk() {
        assert_eq!(CUBE.distance(DVec3::splat(0.5)), 0.0);
        assert_eq!(CUBE.distance(dvec3(0.5, 3.0, 0.5)), 2.0);
        assert_eq!(CUBE.distance(dvec3(-3.0, 0.5, 5.0)), 5.0);
    }

    #[test]
    fn a_chunk_is_in_view_until_its_last_corner_is_out() {
        let beyond = |x: f64| [DVec4::new(1.0, 0.0, 0.0, -x); 6];
        assert!(CUBE.in_view(&beyond(-5.0)));
        assert!(CUBE.in_view(&beyond(0.9)));
        assert!(!CUBE.in_view(&beyond(1.1)));
        let diagonal = DVec3::splat(-1.0).normalize();
        assert!(CUBE.in_view(&[diagonal.extend(0.1); 6]));
        assert!(!CUBE.in_view(&[diagonal.extend(-0.1); 6]));
    }
}
