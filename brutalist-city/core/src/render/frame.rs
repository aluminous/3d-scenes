//! What the shaders know about a frame.

use bytemuck::{Pod, Zeroable};
use glam::DMat4;

type Mat = [[f32; 4]; 4];
type V3 = [f32; 3];

pub fn mat(m: DMat4) -> Mat {
    m.to_cols_array_2d().map(|c| c.map(|v| v as f32))
}

/// Defines the struct together with a list of its members, for the test below.
macro_rules! twin {
    ($(#[$meta:meta])* pub struct $name:ident { $(pub $member:ident: $ty:ty,)* }) => {
        $(#[$meta])*
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Pod, Zeroable)]
        pub struct $name { $(pub $member: $ty,)* }

        #[cfg(test)]
        const MEMBERS: &[(&str, usize)] = &[$((stringify!($member), std::mem::offset_of!($name, $member)),)*];
    };
}

twin! {
    /// The twin of `Frame` in shaders/frame.wgsl, which says what each member means.
    pub struct Frame {
        pub view: Mat,
        pub steady_view: Mat,
        pub last_view: Mat,
        pub unview: Mat,
        pub shadow_views: [Mat; 4],
        pub shadow_texel: [f32; 4],
        pub camera: V3,
        pub time: f32,
        pub camera_step: V3,
        pub dt: f32,
        pub size: [f32; 2],
        pub near: f32,
        pub far: f32,
        pub jitter: [f32; 2],
        pub number: f32,
        pub restart: f32,
        pub map: [f32; 4],
        pub cloud_drift: [f32; 2],
        pub wind: f32,
        pub cloud_steps: f32,
        pub fog: [f32; 4],
        pub fog_tint: V3,
        pub flash: f32,
        pub flash_dir: V3,
        pub night: f32,
        pub sun: V3,
        pub disc: f32,
        pub sun_color: V3,
        pub stars: f32,
        pub moon: V3,
        pub cool: f32,
        pub light: V3,
        pub cloud_shadow: f32,
        pub light_color: V3,
        pub cover: f32,
        pub cloud_light: V3,
        pub cloud_dark: f32,
        pub cloud_sun: V3,
        pub wet: f32,
        pub cloud_shade: V3,
        pub rain: f32,
        pub ground: V3,
        pub snow: f32,
        pub ambient: V3,
        pub lamp: f32,
        pub lamp_indoors: V3,
        pub lit: f32,
        pub window_glow: f32,
        pub glow: f32,
        pub shop: f32,
        pub adapt: f32,
        pub night_color: V3,
        pub mie: f32,
        pub sun_tint: V3,
        pub sun_power: f32,
        pub overcast: V3,
        pub over: f32,
        pub wash: f32,
        pub evening: f32,
        pub pale: f32,
        pub snowing: f32,
        pub velocity: V3,
        pub bias: f32,
        pub rain_color: V3,
        pub bloom: f32,
        pub rain_wind: [f32; 2],
        pub saturation: f32,
        pub contrast: f32,
        pub shadow_tint: V3,
        pub zoom: f32,
        pub light_tint: V3,
        pub fine: f32,
        pub birds: V3,
        pub lamps: f32,
        pub rain_shift: [f32; 2],
        pub bounced: [f32; 2],
        pub waves: [f32; 2],
        pub calm: f32,
        pub spare: f32,
        pub lawns: [f32; 4],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::gpu::wgsl;
    use crate::render::numbers::numbers;

    /// Both sides have to agree on where every number is.
    #[test]
    fn twins_agree() {
        let source = [wgsl!("common" "frame"), &numbers()].concat();
        let module = naga::front::wgsl::parse_str(&source).unwrap();
        let (_, frame) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Frame")).unwrap();
        let naga::TypeInner::Struct { members, span } = &frame.inner else { panic!("not a struct") };
        let theirs: Vec<_> = members.iter().map(|m| (m.name.as_deref().unwrap(), m.offset as usize)).collect();
        assert_eq!(theirs, MEMBERS);
        assert_eq!(*span as usize, size_of::<Frame>());
    }
}
