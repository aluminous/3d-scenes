//! One frame, pass by pass.
use super::{
    common::{Common, View},
    effects::Effects,
    ground::Ground,
    kit::Gpu,
    mountains::Mountains,
    plants::Plants,
    post::Post,
    scatter::Scatter,
    sky::Sky,
    targets::Targets,
    textures::{Materials, Packer},
};
use crate::{engine::Step, state::Quality};
use grow::world::World;
use std::sync::Arc;

pub struct Renderer {
    gpu: Gpu,
    packer: Packer,
    materials: Materials,
    common: Common,
    plants: Plants,
    ground: Ground,
    mountains: Mountains,
    scatter: Scatter,
    sky: Sky,
    effects: Effects,
    post: Post,
    targets: Targets,
    world: Arc<World>,
}

/// Everything grown on the CPU that the renderer needs once.
pub struct Growth {
    pub trees: Vec<[grow::mesh::Mesh; 3]>,
    pub props: Vec<grow::mesh::Mesh>,
    pub far_boulder: grow::mesh::Mesh,
}

impl Renderer {
    pub fn new(
        gpu: Gpu,
        packer: Packer,
        materials: Materials,
        growth: &Growth,
        world: Arc<World>,
        quality: &Quality,
        format: wgpu::TextureFormat,
    ) -> Self {
        let common = Common::new(&gpu, quality.shadow_size, quality.cloud_size);
        let mut renderer = Renderer {
            plants: Plants::new(&gpu, &common, &packer, &materials, growth),
            ground: Ground::new(&gpu, &materials),
            mountains: Mountains::new(&gpu, &materials),
            scatter: Scatter::new(&gpu, &materials),
            sky: Sky::new(&gpu, &common),
            effects: Effects::new(&gpu, &materials, quality.effects),
            post: Post::new(&gpu, format),
            targets: Targets::new(&gpu),
            gpu,
            packer,
            materials,
            common,
            world: world.clone(),
        };
        renderer.set_world(world);
        renderer
    }

    pub fn set_world(&mut self, world: Arc<World>) {
        self.common.set_world(&self.gpu, &self.packer, &world);
        self.plants.set_world(&self.gpu, &world);
        self.ground.set_world(&world);
        self.mountains.set_world(&self.gpu, &self.common, &self.packer, world.seed);
        self.world = world;
    }

    pub fn set_format(&mut self, format: wgpu::TextureFormat) {
        self.post.set_format(&self.gpu, format);
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    /// Draw one frame into `out`, which has the format given to `new` or `set_format`.
    pub fn draw(&mut self, step: &Step, out: &wgpu::TextureView) {
        let gpu = &self.gpu;
        self.targets.fit(gpu, step, self.post.newest());
        self.common.upload(gpu, step);
        self.scatter.set_share(gpu, step.quality.grass);
        self.plants.gather(gpu, step, &self.world);
        self.ground.gather(gpu, step);
        self.mountains.gather(step);
        let mut enc = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        gpu.mark(&mut enc, "start");
        self.plants.cull(&mut enc, &self.common, &self.materials);
        self.scatter.cull(&mut enc, &self.common);
        gpu.mark(&mut enc, "cull");
        self.shadows(&mut enc, step);
        if step.shadows.finishes_far() {
            self.common.swap_far_shadows();
        }
        gpu.mark(&mut enc, "shadows");
        self.sky.update(&mut enc, &self.common, step);
        gpu.mark(&mut enc, "sky");
        self.scene(&mut enc, step);
        gpu.mark(&mut enc, "scene");
        self.post.run(gpu, &mut enc, &self.common, &self.targets, &mut self.effects, step, out);
        if let Some(clock) = &gpu.clock {
            clock.gather(&mut enc);
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// The sun's view of the forest, close by and farther out.
    fn shadows(&self, enc: &mut wgpu::CommandEncoder, step: &Step) {
        let work = &step.shadows;
        let near = if work.near { 0.0..1.0 } else { 0.0..0.0 };
        let due = [(View::NearShadow, near), (View::FarShadow, work.far.clone())];
        for (map, (view, share)) in due.into_iter().enumerate().filter(|(_, (_, share))| !share.is_empty()) {
            let mut attachment = depth(self.common.shadows()[map], wgpu::StoreOp::Store);
            if share.start > 0.0 {
                attachment.depth_ops = Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store });
            }
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(attachment),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.common.blank, &[Common::offset(view)]);
            pass.set_bind_group(1, &self.materials.plants, &[]);
            self.plants.draw_shadow(&mut pass, map, share);
        }
    }

    /// Everything solid, then the sky in what is left open.
    fn scene(&self, enc: &mut wgpu::CommandEncoder, step: &Step) {
        let to = &self.targets.scene;
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &to.color_ms,
                depth_slice: None,
                resolve_target: Some(&to.scene),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(depth(&to.depth_ms, wgpu::StoreOp::Store)),
            ..Default::default()
        });
        pass.set_bind_group(0, self.common.full(), &[Common::offset(View::Camera)]);
        pass.set_bind_group(1, &self.materials.plants, &[]);
        self.plants.draw_shapes(&mut pass);
        self.scatter.draw_shapes(&mut pass);
        self.scatter.draw(&mut pass);
        self.plants.draw_impostors(&mut pass);
        pass.set_bind_group(1, &self.materials.ground, &[]);
        self.ground.draw_terrain(&mut pass);
        if step.birds {
            self.ground.draw_birds(&mut pass);
        }
        self.mountains.draw(&mut pass);
        pass.set_bind_group(1, &self.materials.plants, &[]);
        self.plants.draw(&mut pass);
        self.sky.draw(&mut pass);
    }
}

/// A depth attachment that starts out empty.
fn depth(view: &wgpu::TextureView, store: wgpu::StoreOp) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store }),
        stencil_ops: None,
    }
}
