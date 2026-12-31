//! Above the archipelago: the shared scene. Draws into any wgpu texture view, so the same code serves
//! a web canvas, an Android wallpaper surface and a macOS window.
mod flight;
mod gpu;
mod land;
#[rustfmt::skip]
mod programs;
mod scene;
mod sky;

pub use controls;
pub use gpu::Gpu;
pub use scene::{Scene, State};
pub use wgpu;

#[cfg(test)]
mod tests {
    /// Whoever changes a shader in `glsl`, or the script, has to run `tools/shaders.py` (see README.md), or nothing comes of it.
    #[test]
    fn shaders_are_made_from_these_sources() {
        let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut from: Vec<_> = core.join("glsl").read_dir().unwrap().map(|f| f.unwrap().path()).collect();
        from.sort();
        from.insert(0, core.join("../tools/shaders.py"));
        // FNV-1a. A checkout on Windows ends its lines another way
        let bytes = from.iter().flat_map(|f| std::fs::read(f).unwrap()).filter(|b| *b != b'\r');
        let sum = bytes.fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
        assert_eq!(sum, crate::programs::MADE_FROM, "tools/shaders.py has not been run since");
    }
}
