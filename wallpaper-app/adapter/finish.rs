//! The way from the picture of a scene to the window, where that is not the scene's own last pass: MetalFX makes it larger if the scene can't, and what is brighter than a
//! white page is fitted to what the screen can do just now. Only a Mac has MetalFX.
use wgpu::*;

const SHADER: &str = "
@group(0) @binding(0) var smooth_: sampler;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var<uniform> room: vec4f; // how bright the picture gets and how bright the screen, in light, and the first of them as a value of the picture
struct Out { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
  let uv = vec2f(vec2u(i << 1u, i) & vec2u(2u));
  return Out(vec4f(uv*vec2f(2., -2.) + vec2f(-1., 1.), 0., 1.), uv);
}
fn seen(uv: vec2f) -> vec4f { return textureSampleLevel(picture, smooth_, uv, 0.); }
@fragment fn as_it_is(v: Out) -> @location(0) vec4f { return vec4f(seen(v.uv).rgb, 1.); }
// MetalFX takes values from 0 to 1
@fragment fn into_one(v: Out) -> @location(0) vec4f { return vec4f(clamp(seen(v.uv).rgb/room.z, vec3f(0.), vec3f(1.)), 1.); }
@fragment fn out_of_one(v: Out) -> @location(0) vec4f { return vec4f(fit(seen(v.uv).rgb*room.z), 1.); }
@fragment fn fitted(v: Out) -> @location(0) vec4f { return vec4f(fit(seen(v.uv).rgb), 1.); }
@fragment fn fitted_light(v: Out) -> @location(0) vec4f { return vec4f(light_of(fit(seen(v.uv).rgb)), 1.); }
fn light_of(c: vec3f) -> vec3f { return select(pow((c + 0.055)/1.055, vec3f(2.4)), c/12.92, c <= vec3f(0.04045)); }
// Everything up to three quarters of what the screen can do stays as it is. What is above goes up more and more slowly, and what is as bright as the picture gets is as bright as the screen.
fn fit(value: vec3f) -> vec3f {
  let c = max(value, vec3f(0.));
  let light = light_of(c);
  let most = min(max(light.r, max(light.g, light.b)), room.x);
  let knee = 0.75*room.y;
  if room.y >= room.x || most <= knee { return min(c, vec3f(room.z)); }
  let high = room.y - knee;
  let x = (most - knee)/high;
  let end = (room.x - knee)/high;
  let new_ = light*(knee + high*x*(1. + x/(end*end))/(1. + x))/max(light.r, max(light.g, light.b));
  return select(1.055*pow(max(new_, vec3f(1e-6)), vec3f(1./2.4)) - 0.055, new_*12.92, new_ <= vec3f(0.0031308));
}";

/// The first pass after the scene, if MetalFX needs one, MetalFX, if it is to do anything, and the last pass.
pub struct Finish { picture: TextureView, size: [u32; 2], first: Option<(RenderPipeline, BindGroup, TextureView)>, scaler: Option<metalfx::Spatial>, last: RenderPipeline, group: BindGroup, room: Buffer, hdr: bool, shown: f32 }

impl Finish {
    /// `from`: the size that the scene draws at, `to`: that of the window. `format` and `screen` are those of the two pictures. `light`: with HDR the window takes light and not values of sRGB.
    pub fn new(device: &Device, queue: &Queue, from: [u32; 2], to: [u32; 2], format: TextureFormat, screen: TextureFormat, light: bool) -> Self {
        let hdr = format == TextureFormat::Rgba16Float;
        let texture = |size: [u32; 2], usage| device.create_texture(&TextureDescriptor {
            label: Some("finish"), size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format, usage, view_formats: &[], texture_binding_view_dimension: None,
        });
        let drawn = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let view = |t: &Texture| t.create_view(&Default::default());
        let module = device.create_shader_module(ShaderModuleDescriptor { label: Some("finish"), source: ShaderSource::Wgsl(SHADER.into()) });
        let entry = |binding, ty| BindGroupLayoutEntry { binding, visibility: ShaderStages::FRAGMENT, ty, count: None };
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("finish"), entries: &[
            entry(0, BindingType::Sampler(SamplerBindingType::Filtering)),
            entry(1, BindingType::Texture { sample_type: TextureSampleType::Float { filterable: true }, view_dimension: TextureViewDimension::D2, multisampled: false }),
            entry(2, BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
        ] });
        let smooth = device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
        let room = device.create_buffer(&BufferDescriptor { label: Some("room"), size: 16, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let group = |t: &Texture| device.create_bind_group(&BindGroupDescriptor { label: Some("finish"), layout: &layout, entries: &[
            BindGroupEntry { binding: 0, resource: BindingResource::Sampler(&smooth) }, BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&view(t)) }, BindGroupEntry { binding: 2, resource: room.as_entire_binding() },
        ] });
        let pipes = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: Some("finish"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipeline = |entry, format| device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("finish"), layout: Some(&pipes), vertex: VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(), depth_stencil: None, multisample: Default::default(),
            fragment: Some(FragmentState { module: &module, entry_point: Some(entry), compilation_options: Default::default(), targets: &[Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })] }),
            multiview_mask: None, cache: None,
        });
        let picture = texture(from, drawn);
        let mut finish = Finish { picture: view(&picture), size: from, first: None, scaler: None, last: pipeline(if hdr && light { "fitted_light" } else if hdr { "fitted" } else { "as_it_is" }, screen), group: group(&picture), room: room.clone(), hdr, shown: 0.0 };
        if from[0] < to[0] && from[1] < to[1] {
            let (small, large) = (if hdr { texture(from, drawn) } else { picture.clone() }, texture(to, metalfx::OUTPUT));
            if let Some(scaler) = metalfx::Spatial::new(device, queue, &small, &large, metalfx::Light::Shown) {
                if hdr {
                    finish.first = Some((pipeline("into_one", format), group(&picture), view(&small)));
                    finish.last = pipeline("out_of_one", screen);
                }
                (finish.group, finish.scaler) = (group(&large), Some(scaler));
            }
        }
        finish
    }

    /// What the scene has to draw on, and how large that is.
    pub fn picture(&self) -> TextureView { self.picture.clone() }
    pub fn size(&self) -> [u32; 2] { self.size }

    /// `headroom`: how many times brighter than a white page the screen can be, `dt`: seconds since it was last asked.
    pub fn draw(&mut self, device: &Device, queue: &Queue, to: &TextureView, headroom: f32, dt: f32) {
        // the system changes it in steps, as screens get brighter or something else needs the room
        let headroom = if headroom.is_finite() { headroom.clamp(1.0, metalfx::PEAK) } else { 1.0 };
        self.shown = if self.shown == 0.0 || dt == 0.0 { headroom } else { self.shown + (headroom - self.shown) * (1.0 - (-dt * 5.0).exp()) };
        if self.hdr {
            let room = [metalfx::PEAK, self.shown, metalfx::PEAK_VALUE, 0.0];
            queue.write_buffer(&self.room, 0, &room.map(f32::to_ne_bytes).concat());
        }
        let mut encoder = device.create_command_encoder(&Default::default());
        let pass = |encoder: &mut CommandEncoder, to: &TextureView, pipeline: &RenderPipeline, group: &BindGroup| {
            let at = RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store } };
            let mut p = encoder.begin_render_pass(&RenderPassDescriptor { label: Some("finish"), color_attachments: &[Some(at)], ..Default::default() });
            p.set_pipeline(pipeline);
            p.set_bind_group(0, group, &[]);
            p.draw(0..3, 0..1);
        };
        if let Some((pipeline, group, small)) = &self.first { pass(&mut encoder, small, pipeline, group); }
        if let Some(s) = &self.scaler { s.run(device, queue, &mut encoder); }
        pass(&mut encoder, to, &self.last, &self.group);
        queue.submit([encoder.finish()]);
    }
}
