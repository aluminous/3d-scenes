//! The pictures a frame passes through on its way to the screen.
use super::kit::{DEPTH, Gpu, HDR};
use crate::engine::Step;
use std::array;
use wgpu::{TextureFormat, TextureView};

/// Depths as an ordinary picture, which every shader can read.
pub const DEPTHS: TextureFormat = TextureFormat::R32Float;
/// Openness and distance.
pub const SHADE: TextureFormat = TextureFormat::Rg16Float;
/// How widely something is blurred.
pub const WIDTH: TextureFormat = TextureFormat::R16Float;

/// All of them. Where nothing else is said, rgb is light.
pub struct Targets {
    pub scene: SceneTargets,
    pub picture: PictureTargets,
}

/// Those with as many pixels as the scene.
pub struct SceneTargets {
    size: (u32, u32),
    /// What the scene pass draws into, four samples a pixel.
    pub color_ms: TextureView,
    pub depth_ms: TextureView,
    /// The scene, its samples merged. Alpha above 1 marks puddles, below 1 it tells how much of the light is the sun's.
    pub scene: TextureView,
    /// The first of the four depths.
    pub depth: TextureView,
    /// How open each place is and how far away, at half size: as first estimated, and smoothed.
    pub ao: TextureView,
    pub ao_soft: TextureView,
    /// The scene with water. Alpha is the distance, negative on water that rain beats.
    pub water: TextureView,
    /// Light from the air in front, at half size. Alpha is how much it lets through.
    pub air: TextureView,
    /// The scene behind that air. Alpha is the distance as before.
    pub fog: TextureView,
}

/// Those with as many pixels as the picture on the screen.
pub struct PictureTargets {
    size: (u32, u32),
    /// The scene merged with the frames before: now and one frame ago, taking turns. Alpha is the blur of the lens. Once
    /// the new one is there, the old one takes the picture as the lens blurs it.
    pub history: [TextureView; 2],
    /// The new one once more, for falling things to be drawn over.
    pub merged: TextureView,
    /// The widest blur in each square of `Frame::tile` pixels.
    pub blurs: TextureView,
    /// Glow: the picture at half size and ever smaller, and the sums on the way back up.
    pub down: [TextureView; 6],
    pub up: [TextureView; 5],
}

impl Targets {
    /// Tiny ones, until `fit` is called.
    pub fn new(gpu: &Gpu) -> Self {
        Targets { scene: SceneTargets::new(gpu, (1, 1)), picture: PictureTargets::new(gpu, (1, 1), 1) }
    }

    /// Replaces those that have the wrong size for this frame.
    pub fn fit(&mut self, gpu: &Gpu, step: &Step) {
        let [scene, picture] = [step.frame.res, step.picture.res].map(|size| (size.x as u32, size.y as u32));
        if self.scene.size != scene {
            self.scene.destroy();
            self.scene = SceneTargets::new(gpu, scene);
        }
        if self.picture.size != picture {
            self.picture.destroy();
            self.picture = PictureTargets::new(gpu, picture, step.picture.tile as u32);
        }
    }
}

// In a browser, dropping a texture leaves it to the garbage collector, which may take minutes, and does not know how big
// it is. `destroy` gives the memory back at once.

impl SceneTargets {
    fn new(gpu: &Gpu, (width, height): (u32, u32)) -> Self {
        let full = |label, format| gpu.target(label, width, height, format);
        let half = |label, format| gpu.target(label, (width / 2).max(1), (height / 2).max(1), format);
        SceneTargets {
            size: (width, height),
            color_ms: gpu.target_ms("scene samples", width, height, HDR, false),
            depth_ms: gpu.target_ms("depth samples", width, height, DEPTH, true),
            scene: full("scene", HDR),
            depth: full("depth", DEPTHS),
            ao: half("ao", SHADE),
            ao_soft: half("soft ao", SHADE),
            water: full("water", HDR),
            air: half("air", HDR),
            fog: full("fog", HDR),
        }
    }

    fn destroy(&self) {
        [&self.color_ms, &self.depth_ms, &self.scene, &self.depth, &self.ao, &self.ao_soft, &self.water]
            .into_iter()
            .chain([&self.air, &self.fog])
            .for_each(|view| view.texture().destroy());
    }
}

impl PictureTargets {
    fn new(gpu: &Gpu, (width, height): (u32, u32), tile: u32) -> Self {
        let full = |label| gpu.target(label, width, height, HDR);
        let glow = |label, level: usize| {
            let [w, h] = [width, height].map(|side| (side >> (level + 1)).max(2));
            gpu.target(label, w, h, HDR)
        };
        PictureTargets {
            size: (width, height),
            history: ["history a", "history b"].map(full),
            merged: full("merged"),
            blurs: gpu.target("blurs", width.div_ceil(tile), height.div_ceil(tile), WIDTH),
            down: array::from_fn(|level| glow("glow down", level)),
            up: array::from_fn(|level| glow("glow up", level)),
        }
    }

    fn destroy(&self) {
        let all = self.history.iter().chain([&self.merged, &self.blurs]).chain(&self.down).chain(&self.up);
        all.for_each(|view| view.texture().destroy());
    }
}
