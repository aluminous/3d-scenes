//! Shader sources. Native builds can read them from `COVE_SHADERS` to skip recompiling.

use std::borrow::Cow;

pub fn pick(name: &str, built_in: &'static str) -> Cow<'static, str> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(dir) = std::env::var("COVE_SHADERS") {
        if let Ok(s) = std::fs::read_to_string(format!("{dir}/{name}.wgsl")) {
            return s.into();
        }
    }
    let _ = name;
    built_in.into()
}

/// `wgsl!("name")` is the text of `shaders/name.wgsl`.
macro_rules! wgsl {
    ($name:literal) => {
        &*crate::wgsl::pick($name, include_str!(concat!("shaders/", $name, ".wgsl")))
    };
}
pub(crate) use wgsl;
