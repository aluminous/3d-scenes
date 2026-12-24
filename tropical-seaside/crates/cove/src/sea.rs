//! Draws the water surface and the spray above it.

use crate::gfx::*;
use crate::post::{Light, Targets};
use crate::shared::Shared;
use crate::water::Water;
use crate::wgsl::wgsl;
use wgpu::*;

pub struct Sea {
    p_water: RenderPipeline,
    layout: BindGroupLayout,
    verts: Buffer,
    idx: Buffer,
    count: u32,
    drops: Buffer,
    n_drops: u32,
    p_move: ComputePipeline,
    b_move: [BindGroup; 2],
    p_spray: RenderPipeline,
    l_spray: BindGroupLayout,
    /// Rebuilt with the screen targets.
    b_water: Option<[BindGroup; 2]>,
    b_spray: Option<BindGroup>,
}

pub struct SeaQuality {
    pub sectors: u32,
    /// Finest spacing across the surf zone in metres.
    pub spacing: f32,
    pub drops: u32,
}

impl Sea {
    pub fn new(g: &Gfx, s: &Shared, light: &Light, w: &Water, q: &SeaQuality) -> Self {
        // rings: fine around the visitor, even through the surf, then growing to the horizon
        let mut rings = vec![];
        let mut r = 0.15f32;
        while r < 42000.0 {
            let step = if r < 78.0 { (0.035 + r * 0.022).min(q.spacing) } else { (r * 0.055).max(q.spacing) };
            rings.push((r, step));
            r += step;
        }
        let n = q.sectors;
        let mut verts: Vec<[f32; 3]> = vec![];
        for &(r, step) in &rings {
            for i in 0..=n {
                verts.push([i as f32 / n as f32 - 0.5, r, step.max(r * 1.4 / n as f32)]);
            }
        }
        let mut idx: Vec<u32> = vec![];
        for j in 0..rings.len() as u32 - 1 {
            for i in 0..n {
                let a = j * (n + 1) + i;
                idx.extend([a, a + 1, a + n + 2, a, a + n + 2, a + n + 1]);
            }
        }
        let layout = g.layout(VF, &[B::Tex, B::Tex, B::Tex, B::Tex, B::TexArr, B::TexArr, B::Tex, B::Depth, B::Buf]);
        let parts = [wgsl!("common"), wgsl!("sky_lib"), wgsl!("light")];
        let m = g.shader("water", &[parts[0], wgsl!("body"), parts[1], parts[2], wgsl!("water")]);
        let attrs = vertex_attr_array![0 => Float32x3];
        let vb = [Some(VertexBufferLayout { array_stride: 12, step_mode: VertexStepMode::Vertex, attributes: &attrs })];
        let p_water = g.raster(Raster {
            label: "water",
            layouts: &[&s.layout, &light.layout, &layout],
            targets: &[target(HDR), target(TextureFormat::Rg16Float)],
            buffers: &vb,
            depth: Some((DEPTH, true, CompareFunction::Greater)),
            ..Raster::new(&m)
        });

        // spray
        let drops = g.buffer("spray", q.drops as u64 * 32, BufferUsages::STORAGE);
        let l_move = g.layout(CS, &[B::Rw, B::Tex, B::Tex, B::Tex]);
        let mv = g.shader("spray", &[parts[0], wgsl!("spray")]);
        let p_move = g.compute("spray", &[&s.layout, &l_move], &mv, "cs");
        let b_move =
            [0, 1].map(|k| g.bind("spray", &l_move, &[R::B(&drops), R::V(&w.surf.v), R::V(&w.foam[k].v), R::V(&w.slope.v)]));
        let l_spray = g.layout(VF, &[B::Buf, B::Depth]);
        let sm = g.shader("spray draw", &[parts[0], parts[1], parts[2], wgsl!("spray_draw")]);
        let p_spray = g.raster(Raster {
            label: "spray",
            layouts: &[&s.layout, &light.layout, &l_spray],
            targets: &[blended(HDR, BlendState::PREMULTIPLIED_ALPHA_BLENDING)],
            depth: Some((DEPTH, false, CompareFunction::Greater)),
            topology: PrimitiveTopology::TriangleStrip,
            ..Raster::new(&sm)
        });
        Self {
            p_water,
            layout,
            verts: g.buffer_init("water rings", &verts, BufferUsages::VERTEX),
            idx: g.buffer_init("water indices", &idx, BufferUsages::INDEX),
            count: idx.len() as u32,
            drops,
            n_drops: q.drops,
            p_move,
            b_move,
            p_spray,
            l_spray,
            b_water: None,
            b_spray: None,
        }
    }

    pub fn attach(&mut self, g: &Gfx, w: &Water, bodies: &Buffer, t: &Targets) {
        self.b_water = Some([0, 1].map(|k| {
            g.bind(
                "water",
                &self.layout,
                &[
                    R::V(&w.surf.v),
                    R::V(&w.slope.v),
                    R::V(&w.foam[k].v),
                    R::V(&w.drift[k].v),
                    R::V(&w.disp.v),
                    R::V(&w.wave.v),
                    R::V(&t.under.v),
                    R::V(&t.under_depth.v),
                    R::B(bodies),
                ],
            )
        }));
        self.b_spray = Some(g.bind("spray", &self.l_spray, &[R::B(&self.drops), R::V(&t.under_depth.v)]));
    }

    pub fn simulate(&self, enc: &mut CommandEncoder, s: &Shared, w: &Water) {
        let mut p = compute_pass(enc, "spray");
        p.set_pipeline(&self.p_move);
        p.set_bind_group(0, &s.bind, &[]);
        p.set_bind_group(1, &self.b_move[w.now], &[]);
        p.dispatch_workgroups(self.n_drops.div_ceil(64), 1, 1);
    }

    pub fn draw(&self, enc: &mut CommandEncoder, s: &Shared, w: &Water, t: &Targets, light: &BindGroup) {
        {
            let mut p = color_pass(enc, "water", &[(&t.lit.v, None), (&t.gbuf[3].v, None)], Some((&t.depth.v, None)));
            p.set_pipeline(&self.p_water);
            p.set_bind_group(0, &s.bind, &[]);
            p.set_bind_group(1, light, &[]);
            p.set_bind_group(2, &self.b_water.as_ref().unwrap()[w.now], &[]);
            p.set_vertex_buffer(0, self.verts.slice(..));
            p.set_index_buffer(self.idx.slice(..), IndexFormat::Uint32);
            p.draw_indexed(0..self.count, 0, 0..1);
        }
        let mut p = color_pass(enc, "spray", &[(&t.lit.v, None)], Some((&t.depth.v, None)));
        p.set_pipeline(&self.p_spray);
        p.set_bind_group(0, &s.bind, &[]);
        p.set_bind_group(1, light, &[]);
        p.set_bind_group(2, self.b_spray.as_ref().unwrap(), &[]);
        p.draw(0..4, 0..self.n_drops);
    }
}
