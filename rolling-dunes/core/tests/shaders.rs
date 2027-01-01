//! Every shader must be one that all graphics interfaces accept. This names the line if not.
use naga::valid::{Capabilities, ValidationFlags, Validator};
use wgpu::TextureFormat;

#[test]
fn shaders_are_valid() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders");
    let read = |name: &str| std::fs::read_to_string(format!("{folder}/{name}")).unwrap();
    let mut wrong = vec![];
    for file in std::fs::read_dir(folder).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        if !name.ends_with(".wgsl") {
            // the license of some of them
            continue;
        }
        let before: &[&str] = match &*name {
            "air.wgsl" | "grain.wgsl" | "slice.wgsl" | "slides.wgsl" | "streamers.wgsl" | "wind.wgsl" | "map.wgsl" => {
                &[]
            }
            "plume.wgsl" => &["slice.wgsl"],
            // are in the next ones
            "running.wgsl" | "beside.wgsl" | "hop.wgsl" => continue,
            "ground.wgsl" => &["grain.wgsl", "common.wgsl", "running.wgsl", "beside.wgsl"],
            "rock.wgsl" => &["grain.wgsl", "common.wgsl", "beside.wgsl"],
            "smoke.wgsl" => &["grain.wgsl", "common.wgsl", "slice.wgsl", "running.wgsl"],
            "common.wgsl" | "tile.wgsl" => &["grain.wgsl"],
            "hops.wgsl" => &["grain.wgsl", "common.wgsl", "beside.wgsl", "hop.wgsl"],
            "hopping.wgsl" => &["grain.wgsl", "common.wgsl", "final.wgsl", "hop.wgsl"],
            _ => &["grain.wgsl", "common.wgsl"],
        };
        let text: String = before.iter().copied().chain([&*name]).map(read).collect();
        // for a screen that ends at white, and for one that can be brighter
        for screen in [TextureFormat::Rgba8Unorm, TextureFormat::Rgba16Float] {
            let text = metalfx::brighter(screen) + &text + &rolling_dunes::numbers::numbers();
            match naga::front::wgsl::parse_str(&text) {
                Err(e) => wrong.push(format!("{name}: {}", e.emit_to_string(&text))),
                Ok(module) => {
                    if let Err(e) = Validator::new(ValidationFlags::all(), Capabilities::empty()).validate(&module) {
                        wrong.push(format!("{name}: {}", e.emit_to_string(&text)));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
