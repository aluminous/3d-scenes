//! The smallest core that keeps to INTERFACE.md. It shows every input: sky by hour, a level that follows gravity, a grid that shifts with tilt and page, a ring under the finger, and dots that go along with fingers that move the view.
use wgpu::*;

#[derive(Clone, Copy, Default)]
pub struct Input<'a> {
    pub dt: f32,
    pub hour: f32,
    pub page: f32,
    pub tilt: [f32; 2],
    pub down: [f32; 3],
    pub touch: Option<[f32; 2]>,
    pub hand: Hand,
    pub settings: &'a [f32],
}

/// Fingers that move the view, on the scene's page in the app. It makes no difference here whether one or two go somewhere.
#[derive(Clone, Copy)]
pub struct Hand { pub drag: [f32; 2], pub spread: f32, pub back: bool }
impl Default for Hand { fn default() -> Self { Hand { drag: [0.0; 2], spread: 1.0, back: false } } }

pub struct Scene { device: Device, queue: Queue, pipeline: RenderPipeline, uniforms: Buffer, bind: BindGroup, size: [f32; 2], time: f64, finger: [f32; 3], moved: [f32; 3], half: bool }

impl Scene {
    pub async fn new(device: Device, queue: Queue, format: TextureFormat, _quality: u32, first: &Input<'_>) -> Self {
        let module = device.create_shader_module(include_wgsl!("scene.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None, layout: None,
            vertex: VertexState { module: &module, entry_point: None, compilation_options: Default::default(), buffers: &[] },
            fragment: Some(FragmentState { module: &module, entry_point: None, compilation_options: Default::default(), targets: &[Some(format.into())] }),
            primitive: Default::default(), depth_stencil: None, multisample: Default::default(), multiview_mask: None, cache: None,
        });
        let uniforms = device.create_buffer(&BufferDescriptor { label: None, size: 80, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let bind = device.create_bind_group(&BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(0), entries: &[BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }] });
        Scene { device, queue, pipeline, uniforms, bind, size: [1.0; 2], time: 0.0, finger: [0.5, 0.5, 0.0], moved: [0.0, 0.0, 1.0], half: Self::half(first) }
    }
    fn half(i: &Input) -> bool { i.settings.get(2).is_some_and(|v| *v > 0.5) }

    /// A setting changes the size to draw at, and `resize` has to come before the next frame.
    pub fn resizes(&mut self, i: &Input) -> bool { std::mem::replace(&mut self.half, Self::half(i)) != self.half }

    /// Returns the size to draw at: less than the window on low quality, and with the setting for it.
    pub fn resize(&mut self, width: u32, height: u32, _density: f32, quality: u32) -> (u32, u32) {
        let scale = [0.5, 0.75, 1.0][quality.min(2) as usize] * if self.half { 0.5 } else { 1.0 };
        let at = |v: u32| ((v as f32 * scale) as u32).max(1);
        self.size = [at(width) as f32, at(height) as f32];
        (at(width), at(height))
    }

    pub fn frame(&mut self, target: &TextureView, i: &Input) {
        let speed = i.settings.first().copied().unwrap_or(1.0);
        self.time = (self.time + (i.dt * speed) as f64) % 3600.0;
        if let Some([x, y]) = i.touch { self.finger = [x, y, 1.0]; } else { self.finger[2] *= (-i.dt * 3.0).exp(); }
        let (m, longer) = (&mut self.moved, self.size[0].max(self.size[1]) / self.size[0]);
        if i.hand.back { *m = [0.0, 0.0, 1.0]; }
        *m = [m[0] + i.hand.drag[0] * longer / m[2], m[1] - i.hand.drag[1] * longer / m[2], (m[2] * i.hand.spread).clamp(0.2, 20.0)];
        let (f, m) = (self.finger, self.moved);
        let u = [self.size[0], self.size[1], self.time as f32, i.hour, i.tilt[0], i.tilt[1], i.page, i.settings.get(1).copied().unwrap_or(0.0), i.down[0], i.down[1], i.down[2], 0.0, f[0], f[1], f[2], 0.0, m[0], m[1], m[2], 0.0];
        let bytes: Vec<u8> = u.iter().flat_map(|v| v.to_ne_bytes()).collect();
        self.queue.write_buffer(&self.uniforms, 0, &bytes);
        let mut e = self.device.create_command_encoder(&Default::default());
        {
            let mut p = e.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment { view: target, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store } })],
                ..Default::default()
            });
            p.set_pipeline(&self.pipeline);
            p.set_bind_group(0, &self.bind, &[]);
            p.draw(0..3, 0..1);
        }
        self.queue.submit([e.finish()]);
    }
}
