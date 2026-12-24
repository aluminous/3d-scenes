//! Small meshes that are drawn many times over.
use super::kit::Gpu;
use grow::small::Small;
use std::ops::Range;
use wgpu::{
    BufferUsages, VertexAttribute, VertexBufferLayout, VertexStepMode, util::DrawIndexedIndirectArgs, vertex_attr_array,
};

/// Small meshes that share one vertex and one index buffer.
pub struct Shapes {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    pub parts: Vec<Part>,
}

/// Where in the buffers one of them lies.
pub struct Part {
    indices: Range<u32>,
    base_vertex: i32,
}

impl Part {
    pub fn draw(&self, pass: &mut wgpu::RenderPass, instances: Range<u32>) {
        pass.draw_indexed(self.indices.clone(), self.base_vertex, instances);
    }

    /// Arguments of an indirect draw. It draws nothing until a shader has counted some instances.
    pub fn no_draw(&self) -> DrawIndexedIndirectArgs {
        let Range { start, end } = self.indices;
        let base_vertex = self.base_vertex;
        DrawIndexedIndirectArgs {
            index_count: end - start,
            first_index: start,
            base_vertex,
            instance_count: 0,
            first_instance: 0,
        }
    }
}

impl Shapes {
    pub const PLACE: VertexBufferLayout<'static> = per_corner(&vertex_attr_array![0 => Float32x3]);
    pub const FULL: VertexBufferLayout<'static> =
        per_corner(&vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32]);

    /// Keeps the first `width` of the seven numbers of each corner: its place, its normal, and `c`.
    pub fn new(gpu: &Gpu, label: &str, shapes: &[Small], width: usize) -> Self {
        let (mut vertices, mut indices) = (Vec::<f32>::new(), Vec::<u16>::new());
        let mut parts = Vec::new();
        for shape in shapes {
            let first = indices.len() as u32;
            let base_vertex = (vertices.len() / width) as i32;
            parts.push(Part { indices: first..first + shape.i.len() as u32, base_vertex });
            indices.extend(&shape.i);
            for (i, [x, y, z]) in shape.pos.iter().enumerate() {
                let [nx, ny, nz] = shape.normal.get(i).copied().unwrap_or_default();
                let c = shape.c.get(i).copied().unwrap_or_default();
                vertices.extend(&[*x, *y, *z, nx, ny, nz, c][..width]);
            }
        }
        Shapes {
            vertices: gpu.buffer(label, bytemuck::cast_slice(&vertices), BufferUsages::VERTEX),
            indices: gpu.buffer(label, bytemuck::cast_slice(&indices), BufferUsages::INDEX),
            parts,
        }
    }

    pub fn bind(&self, pass: &mut wgpu::RenderPass) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
    }
}

/// One vertex after the other, without gaps between them.
const fn per_corner(attributes: &'static [VertexAttribute]) -> VertexBufferLayout<'static> {
    let last = attributes[attributes.len() - 1];
    VertexBufferLayout { array_stride: last.offset + last.format.size(), step_mode: VertexStepMode::Vertex, attributes }
}
