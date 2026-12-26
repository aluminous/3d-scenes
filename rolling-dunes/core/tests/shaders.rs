//! Every shader must be one that all graphics interfaces accept. This names the line if not.
use naga::valid::{Capabilities, ValidationFlags, Validator};

#[test]
fn shaders_are_valid() {
    let common = include_str!("../src/shaders/common.wgsl");
    let mut wrong = vec![];
    for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders")).unwrap() {
        let path = file.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let own = std::fs::read_to_string(&path).unwrap();
        let alone = ["common.wgsl", "air.wgsl"].contains(&&*name);
        let text = if alone { own } else { format!("{common}{own}") };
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
