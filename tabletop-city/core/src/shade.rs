//! Shadows: cameras look along the sunlight. What they see is lit, everything behind it lies in shadow.

use wgpu::*;

use crate::forest::Detail;
use crate::gpu::*;
use crate::math::*;
use crate::stage::{Looks, Part, Stage, View};

/// Between these distances from the camera things throw shadows; the city lies in the middle.
const NEAR: f64 = 10.0;
const FAR: f64 = 9000.0;

/// One shadow map as it is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Shade {
    sun: P3,
    half: f64,
    /// its middle as the sun sees it
    at: [f64; 2],
    /// from the world to the picture that is drawn
    pub clip: Mat,
    /// from the world to places in the finished map
    pub lookup: Mat,
    /// size of a pixel in metres
    pub grain: f64,
}
impl Shade {
    /// Covers `half` metres each way round a spot; `pixels` is the size of the map.
    pub fn new(sun: P3, x: f64, z: f64, half: f64, pixels: u32) -> Self {
        let grain = 2.0 * half / f64::from(pixels);
        let middle = Stand::looking(add([0.0; 3], sun, FAR / 2.0), [0.0; 3]);
        // move in whole pixels, so that edges of shadows do not crawl
        let p = middle.inside([x, 0.0, z]);
        let on_grid = |v: f64| (v / grain + 0.5).floor() * grain;
        let at = [on_grid(p[0]), on_grid(p[1])];
        let p = middle.outside([at[0], at[1], -FAR / 2.0]);
        let clip = orthographic(half, NEAR, FAR).mul(&Stand { p: add(p, sun, FAR / 2.0), ..middle }.inward());
        // maps lie upside down like all pictures: undo it
        let to_map = Mat([[0.5, 0.0, 0.0, 0.0], [0.0, -0.5, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.5, 0.5, 0.0, 1.0]]);
        Self { sun, half, at, clip, lookup: to_map.mul(&clip), grain }
    }
    /// Whether this map still does although another one is wanted: where they differ, at the edge, nobody sees it.
    fn does_for(&self, wanted: &Shade) -> bool {
        let off = |k: usize| (self.at[k] - wanted.at[k]).abs();
        self.sun == wanted.sun
            && (self.half / wanted.half - 1.0).abs() < 0.015
            && off(0).max(off(1)) <= wanted.half / 32.0
    }
}

/// The maps of shadows: one of what lies round the spot in view, one of the whole city.
pub struct Shades {
    pub views: [TextureView; 2],
    /// what they show
    pub shown: [Shade; 2],
    near: Texture,
    /// The near map without all that moves. It takes long to draw, but stays good while the camera hardly moves.
    kept: Texture,
    kept_view: TextureView,
    sizes: [u32; 2],
    /// maps that must be drawn anew in any case, and those that are for this picture
    due: [bool; 2],
    now: [bool; 2],
    turn: usize,
    /// when that which moves was drawn
    moved: f64,
}
impl Shades {
    pub fn new(gpu: &Gpu, sizes: [u32; 2]) -> Self {
        let map =
            |label, side, usage| gpu.texture(label, [side, side, 1], DEPTH, usage | TextureUsages::RENDER_ATTACHMENT);
        let near = map("near shade", sizes[0], TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
        let far = map("far shade", sizes[1], TextureUsages::TEXTURE_BINDING);
        let kept = map("still shade", sizes[0], TextureUsages::COPY_SRC);
        Self {
            views: [&near, &far].map(|t| t.create_view(&Default::default())),
            shown: [Shade::new([0.0, 1.0, 0.0], 0.0, 0.0, 1.0, 1); 2],
            near,
            kept_view: kept.create_view(&Default::default()),
            kept,
            sizes,
            due: [true; 2],
            now: [false; 2],
            turn: 0,
            moved: 0.0,
        }
    }
    /// The city or its ground is another one.
    pub fn outdate(&mut self) {
        self.due = [true; 2];
    }
    /// Decides which maps this picture needs anew. The near one covers `half` metres each way round a spot. While the
    /// light changes from picture to picture they take turns.
    pub fn aim(&mut self, sun: P3, [x, z]: [f64; 2], half: f64, light_changes: bool) {
        let [near, far] = self.sizes;
        let wanted = [Shade::new(sun, x, z, half, near), Shade::new(sun, 0.0, -900.0, 3300.0, far)];
        self.turn += 1;
        for (i, wanted) in wanted.into_iter().enumerate() {
            let turn = !light_changes || (self.turn + i).is_multiple_of(2);
            self.now[i] = turn && (self.due[i] || !self.shown[i].does_for(&wanted));
            if self.now[i] {
                (self.shown[i], self.due[i]) = (wanted, false);
            }
        }
    }
    /// Draws them. `eyes` binds the camera of each map; `time` is the time in the city, which stands still if `paused`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        stage: &Stage,
        looks: &Looks,
        eyes: &[BindGroup],
        view: &View,
        detail: &Detail,
        [time, dt]: [f64; 2],
    ) {
        let shown = self.shown;
        let map = |encoder: &mut CommandEncoder, label, i: usize, to, part| {
            let seen = Sides::of(&shown[i].clip);
            // where a tree covers a few pixels only, a simple shape will do
            let detail = if shown[i].grain > 0.35 { &Detail::COARSE } else { detail };
            stage.forest.pick(gpu, encoder, part, &seen, detail);
            let mut pass = gpu.draw(encoder, label, &[], Some(to));
            pass.set_bind_group(0, &eyes[i], &[]);
            stage.draw(&mut pass, looks, &View { part, seen, ..*view });
        };
        let [near, far] = self.now;
        if far {
            map(encoder, "far shade", 1, depths(&self.views[1]), Part::Lasting);
        }
        if near {
            map(encoder, "still shade", 0, depths(&self.kept_view), Part::Still);
        }
        // nothing in the streets gets further than a pixel in this time
        if near || dt == 0.0 || (time - self.moved).abs() >= shown[0].grain / 14.0 {
            encoder.copy_texture_to_texture(self.kept.as_image_copy(), self.near.as_image_copy(), self.kept.size());
            map(encoder, "near shade", 0, more_depths(&self.views[0]), Part::Movers);
            self.moved = time;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_are_kept_while_the_view_hardly_moves() {
        let sun = normal([0.4, 0.6, 0.3]);
        let map = Shade::new(sun, 40.0, -200.0, 890.0, 4096);
        assert!(map.does_for(&Shade::new(sun, 52.0, -190.0, 885.0, 4096)));
        assert!(!map.does_for(&Shade::new(sun, 100.0, -200.0, 890.0, 4096)));
        assert!(!map.does_for(&Shade::new(sun, 40.0, -200.0, 860.0, 4096)));
        assert!(!map.does_for(&Shade::new(normal([0.4, 0.6, 0.31]), 40.0, -200.0, 890.0, 4096)));
    }
}
