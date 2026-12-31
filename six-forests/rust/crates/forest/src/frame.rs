//! What the shaders know about one frame. The layout matches `struct Frame` in `shaders/frame.wgsl`, field for field.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Frame {
    /// World to clip space, jittered, with y turned over: pictures are stored bottom row first (see `frame.wgsl`).
    pub view_proj: Mat4,
    /// Clip space (y up, depth 0 to 1) to a place relative to the camera.
    pub inv: Mat4,
    /// A place relative to the camera to clip space (y up), jittered.
    pub vp: Mat4,
    /// The same without jitter, for this frame and the one before.
    pub cur: Mat4,
    pub prev: Mat4,
    /// World to the near and the far shadow map: x and y are texture coordinates, z is depth.
    pub m0: Mat4,
    pub m1: Mat4,
    /// World directions to the fixed stars, as three padded columns.
    pub star: [Vec4; 3],

    /// The eye, and the size of a pixel one metre away.
    pub cam: Vec3,
    pub pix: f32,
    /// Towards the key light (sun or moon), and seconds since the start.
    pub l: Vec3,
    pub time: f32,
    /// Its colour; how wet everything is.
    pub sun: Vec3,
    pub wet: f32,
    /// Towards the last lightning, and how bright it still is.
    pub flash_dir: Vec3,
    pub flash: f32,
    /// Wind direction (x and z of the world) and strength; how full the puddles are.
    pub wind: Vec3,
    pub pool: f32,
    /// How far the gusts have travelled; lying snow.
    pub gust: Vec3,
    pub snow: f32,
    /// Towards the sun; rain.
    pub s: Vec3,
    pub rain: f32,
    /// Towards the moon; how brightly the lamps burn.
    pub m: Vec3,
    pub lamp_on: f32,
    pub sun_e: Vec3,
    pub cover: f32,
    pub moon_e: Vec3,
    pub haze: f32,
    /// Colour of the sun's disc; then nothing, as vectors begin at every fourth number.
    pub sun_disc: Vec3,
    pub spare: f32,
    /// Light on the clouds: direction and colour; which of 64 dither patterns.
    pub cloud_l: Vec3,
    pub jit: f32,
    pub cloud_sun: Vec3,
    pub shadow_on: f32,
    pub cirrus: Vec3,
    pub night: f32,
    pub fog_amb: Vec3,
    pub dark: f32,
    /// How far the camera has moved since the last frame; the aurora.
    pub shift: Vec3,
    pub aurora: f32,
    /// Where the camera faces; snow streaming off the ground.
    pub fwd: Vec3,
    pub blow: f32,
    /// Fog density, height, mist, unused.
    pub fog: Vec4,
    /// Light from the six sides: +x, -x, +y, -y, +z, -z.
    pub amb: [Vec4; 6],
    /// The four nearest lamps: place and brightness.
    pub lamp: [Vec4; 4],

    pub res: Vec2,
    /// One over `res`.
    pub px: Vec2,
    pub vol_max: f32,
    pub vol_steps: f32,
    pub parallax: f32,
    pub ao_on: f32,
    /// Lens: focus distance, blur per unit of defocus (as a share of `max_coc`), widest blur in pixels; the rainbow.
    pub focus: f32,
    pub aperture: f32,
    pub max_coc: f32,
    pub bow: f32,
    /// Temporal anti-aliasing: start afresh, frames since then, exposure; and half of 1/tan(half the field of view).
    pub reset: f32,
    pub age: f32,
    pub tone: f32,
    pub half_cot: f32,
    pub meter_k: f32,
    pub meter_hint: f32,
    pub key: f32,
    pub ev: f32,
    /// How far the eye has gone over to night vision; water on the lens; fade to black; film grain.
    pub night_eye: f32,
    pub drops: f32,
    pub black: f32,
    pub grain: f32,
    pub sun_k: f32,
    pub aspect: f32,
    /// Falling things: exposure time in seconds, and the lens blur for them.
    pub shut: f32,
    pub coc_k: f32,
    /// The sun on the picture (texture coordinates, y up) and how clearly it is in view; speed of the snow.
    pub sun_px: Vec3,
    pub fly: f32,
    /// Colour of the sunstar; how far the snow has blown.
    pub sun_c: Vec3,
    pub flown: f32,
    /// The sun's disc at full strength.
    pub sun_full: Vec3,
    pub amt_leaf: f32,
    /// How fast the camera moves, metres a second.
    pub cam_v: Vec3,
    pub amt_rain: f32,
    /// How far blown leaves have drifted.
    pub drift: Vec2,
    pub amt_drip: f32,
    pub amt_snow: f32,
    pub amt_drift: f32,
    pub amt_fire: f32,
    /// Lightning: brightness of the bolt itself.
    pub bolt: f32,
    /// Side of the squares in which the blur of the lens is judged, in pixels: twice as far as it reaches, or more.
    pub tile: f32,
    /// How far this frame looks past the middle of each pixel of the scene, in such pixels.
    pub jitter: Vec2,
    /// Side of a pixel of the picture in pixels of the scene, and its binary logarithm: 1 and 0, or less if the picture
    /// has more of them.
    pub sharp: f32,
    pub bias: f32,
}

#[cfg(test)]
mod tests {
    use super::Frame;
    use std::mem::offset_of;

    /// Name and offset of each field, in order.
    macro_rules! layout {
        ($($field:ident)*) => { [$((stringify!($field), offset_of!(Frame, $field))),*] };
    }

    #[test]
    fn layout_matches_the_shaders() {
        let module = naga::front::wgsl::parse_str(&crate::gpu::shader::source("frame", &[])).expect("frame.wgsl");
        let (_, frame) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Frame")).expect("struct Frame");
        let naga::TypeInner::Struct { members, span } = &frame.inner else { panic!("Frame is not a struct") };
        let theirs: Vec<_> = members.iter().map(|m| (m.name.as_deref().unwrap(), m.offset as usize)).collect();
        #[rustfmt::skip]
        let ours = layout! {
            view_proj inv vp cur prev m0 m1 star cam pix l time sun wet flash_dir flash wind pool gust snow s rain m
            lamp_on sun_e cover moon_e haze sun_disc spare cloud_l jit cloud_sun shadow_on cirrus night fog_amb dark
            shift aurora fwd blow fog amb lamp res px vol_max vol_steps parallax ao_on focus aperture max_coc bow
            reset age tone half_cot meter_k meter_hint key ev night_eye drops black grain sun_k aspect shut coc_k
            sun_px fly sun_c flown sun_full amt_leaf cam_v amt_rain drift amt_drip amt_snow amt_drift amt_fire bolt
            tile jitter sharp bias
        };
        assert_eq!(theirs, ours);
        assert_eq!(*span as usize, size_of::<Frame>());
    }
}
