//! The whole scene behind one door: grow it piece by piece with `Loader`, then draw `Scene` frame by frame.
use crate::{
    engine::{Engine, Thunder},
    gpu::{
        kit::Gpu,
        renderer::{Growth, Renderer},
        textures::{self, Arrays, Atlas, Materials, Packer, Sources},
    },
    state::{Quality, Tier},
};
use grow::{
    mesh::Mesh,
    scans::Scans,
    species,
    trees::{far_boulder, grow_props, grow_tree},
    world::{Grower, Progress, World},
};
use std::sync::Arc;

/// The forest, ready to be looked at.
pub struct Scene {
    pub engine: Engine,
    renderer: Renderer,
}

impl Scene {
    /// Let `dt` seconds pass and draw what the camera sees into `out`. Returns the thunder if lightning has struck.
    pub fn frame(&mut self, dt: f64, out: &wgpu::TextureView) -> Option<Thunder> {
        let step = self.engine.update(dt, out.texture().width(), out.texture().height());
        self.renderer.draw(&step, out);
        step.thunder
    }

    /// Move to another world.
    pub fn set_world(&mut self, world: Arc<World>) {
        self.engine.set_world(world.clone());
        self.renderer.set_world(world);
    }

    /// Draw into pictures of another format from now on, see `Options::format`.
    pub fn set_format(&mut self, format: wgpu::TextureFormat) {
        self.renderer.set_format(format);
    }

    pub fn gpu(&self) -> &Gpu {
        self.renderer.gpu()
    }
}

/// What the shell chooses before anything is built.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Which forest grows.
    pub seed: u32,
    /// What happens in it, see `Engine::new`. A new number each time makes every visit another one.
    pub chance: u32,
    pub tier: Tier,
    /// Sizes that stay fixed for the life of the scene, such as those of textures and shadow maps, come from here.
    pub quality: Quality,
    /// Format of the pictures that `Scene::frame` draws into. Values are written ready for display, as sRGB. In half
    /// floats (`Rgba16Float`) they go on above one, up to four times as bright as white: that is for a surface with
    /// `wgpu::SurfaceColorSpace::ExtendedSrgb`, on a screen that can do it.
    pub format: wgpu::TextureFormat,
    /// Whether textures may be compressed, if the device was asked for `Squeezer::FEATURES`.
    pub squeeze: bool,
}

/// How the loading goes.
#[derive(Clone, Debug, PartialEq)]
pub enum Stage {
    /// What comes next, and the share that is done.
    Working(String, f32),
    /// Nothing to do until the shell hands over another asset.
    Waiting,
    /// `Loader::finish` can be called.
    Ready,
}

/// Builds the scene in small pieces, so that a page stays alive meanwhile. The shell hands over the assets when they
/// arrive, in any order, and calls `step` until it says `Ready`.
pub struct Loader {
    gpu: Gpu,
    options: Options,
    packer: Packer,
    grower: Grower,
    world: Option<Arc<World>>,
    scans: Option<Scans>,
    leaf: Option<Arrays>,
    bark: Option<Arrays>,
    ground: Option<Arrays>,
    trees: Vec<[Mesh; 3]>,
}

impl Loader {
    pub fn new(gpu: Gpu, options: Options) -> Self {
        Loader {
            packer: Packer::new(&gpu, options.squeeze),
            gpu,
            grower: Grower::new(options.seed),
            options,
            world: None,
            scans: None,
            leaf: None,
            bark: None,
            ground: None,
            trees: Vec::new(),
        }
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    /// The world, once it has been grown.
    pub fn world(&self) -> Option<&Arc<World>> {
        self.world.as_ref()
    }

    /// Hand over the pictures of one atlas. They can be freed afterwards.
    pub fn atlas(&mut self, atlas: Atlas, sources: &Sources) {
        let arrays = self.packer.pack(&self.gpu, atlas, sources, self.options.quality.texture_size);
        let place = match atlas.name {
            name if name == textures::LEAF.name => &mut self.leaf,
            name if name == textures::BARK.name => &mut self.bark,
            _ => &mut self.ground,
        };
        *place = Some(arrays);
    }

    /// Hand over the text of `models.json`.
    pub fn models(&mut self, json: &str) -> Result<(), String> {
        self.scans = Some(Scans::parse(json)?);
        Ok(())
    }

    /// Do the next piece of work.
    pub fn step(&mut self) -> Stage {
        if self.world.is_none() {
            return match self.grower.step() {
                Progress::Working(label) => Stage::Working(label, 0.1),
                Progress::Done(world) => {
                    self.world = Some(Arc::new(*world));
                    self.next_tree()
                }
            };
        }
        if self.trees.len() < species::NT {
            // A few at a time: small trees take next to no time, and showing each costs a frame
            for i in self.trees.len()..species::NT.min(self.trees.len() + 4) {
                self.trees.push(grow_tree(i));
            }
            return self.next_tree();
        }
        let ready = self.scans.is_some() && self.leaf.is_some() && self.bark.is_some() && self.ground.is_some();
        if ready { Stage::Ready } else { Stage::Waiting }
    }

    fn next_tree(&self) -> Stage {
        match species::trees().get(self.trees.len()) {
            Some(tree) => {
                Stage::Working(format!("Growing {}", tree.id), 0.3 + 0.5 * self.trees.len() as f32 / species::NT as f32)
            }
            None => Stage::Working("Photographing distant trees".into(), 0.84),
        }
    }

    /// Put everything together. Panics unless `step` has returned `Ready`.
    pub fn finish(self) -> Scene {
        const EARLY: &str = "the loader is not ready";
        let scans = self.scans.expect(EARLY);
        let world = self.world.expect(EARLY);
        let growth = Growth { trees: self.trees, props: grow_props(&scans), far_boulder: far_boulder(&scans) };
        let [leaf, bark, ground] = [self.leaf, self.bark, self.ground].map(|arrays| arrays.expect(EARLY));
        let materials = Materials::new(&self.gpu, &leaf, &bark, &ground);
        let Options { chance, tier, quality, format, .. } = self.options;
        let mut engine = Engine::new(world.clone(), tier, chance);
        engine.quality = quality;
        let renderer = Renderer::new(self.gpu, self.packer, materials, &growth, world, &quality, format);
        Scene { engine, renderer }
    }
}
