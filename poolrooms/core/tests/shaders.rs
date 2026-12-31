//! Every shader must be one that all graphics interfaces accept. This names the line if not.

use naga::valid::{Capabilities, ValidationFlags, Validator};
use poolrooms::scene::{ride_shader, shader, toy_shader, QUALITIES};
use wgpu::TextureFormat;

#[test]
fn shaders_are_valid() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders");
    let read = |name: &&str| std::fs::read_to_string(format!("{folder}/{name}.wgsl")).unwrap();
    let mut all: Vec<(&str, String)> = [
        ("bake", &["common", "world", "bake"][..]),
        ("smooth", &["smooth"]),
        ("waves", &["waves"]),
        ("shade", &["common", "shade"]),
    ]
    .iter()
    .map(|(name, parts)| (*name, parts.iter().map(read).collect()))
    .collect();
    all.extend(QUALITIES.map(|q| ("scene", shader(q).concat())));
    all.extend(QUALITIES.map(|q| ("things", toy_shader(q).concat())));
    all.push(("ride", ride_shader().concat()));
    // for a screen that ends at white, and for one that can be brighter
    for screen in [TextureFormat::Rgba8Unorm, TextureFormat::Rgba16Float] {
        all.push(("post", metalfx::brighter(screen) + &read(&"common") + &read(&"post")));
    }
    let mut wrong = vec![];
    for (name, text) in all {
        match naga::front::wgsl::parse_str(&text) {
            Err(e) => wrong.push(format!("{name}: {}", e.emit_to_string(&text))),
            Ok(module) => {
                if let Err(e) = Validator::new(ValidationFlags::all(), Capabilities::empty()).validate(&module) {
                    wrong.push(format!("{name}: {}", e.emit_to_string(&text)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
