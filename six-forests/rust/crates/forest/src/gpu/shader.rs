//! Shader sources, put together from parts by `#include name`, `#ifdef NAME`, `#ifndef NAME`, `#else` and `#endif`.

use crate::sky;
use grow::species::{Bark, Leaf};
use grow::world;
use std::fmt::Debug;

macro_rules! sources {
    ($($name:literal)*) => { &[$(($name, include_str!(concat!("../shaders/", $name, ".wgsl")))),*] };
}

const SOURCES: &[(&str, &str)] = sources! {
    "hash" "frame" "common" "bump" "screen" "night" "atlas" "plants" "pack" "squeeze"
    "view" "haze" "behind" "hills" "atmosphere" "sky_lut" "clouds" "sky" "depth" "ao" "water" "air" "fog" "taa" "dof"
    "bloom" "meter" "develop" "falling" "rain" "snow" "leaves" "fireflies" "veil" "flurry" "bolt" "copy"
    "tree" "plant" "cull" "relief" "scatter" "lying" "soil" "flora" "twig" "impostor" "grass" "litter" "debris" "fern"
    "terrain" "gullies" "rim" "ring" "peaks" "mountains" "birds"
};

/// Every shader with every set of defines the scene uses; the tests check them all.
pub const VARIANTS: &[(&str, &[&str])] = &[
    ("common", &[]),
    ("bump", &[]),
    ("screen", &[]),
    ("night", &[]),
    ("plants", &[]),
    ("pack", &[]),
    ("pack", &["HALVE"]),
    ("squeeze", &[]),
    ("squeeze", &["ASTC"]),
    ("hills", &[]),
    ("sky_lut", &[]),
    ("clouds", &[]),
    ("sky", &[]),
    ("depth", &[]),
    ("ao", &[]),
    ("water", &[]),
    ("air", &[]),
    ("fog", &[]),
    ("taa", &[]),
    ("dof", &[]),
    ("bloom", &[]),
    ("meter", &[]),
    ("develop", &[]),
    ("rain", &[]),
    ("snow", &[]),
    ("leaves", &[]),
    ("fireflies", &[]),
    ("veil", &[]),
    ("flurry", &[]),
    ("bolt", &[]),
    ("copy", &[]),
    ("rain", &["DRIP"]),
    ("develop", &["SRGB"]),
    ("develop", &["HDR"]),
    ("flora", &[]),
    ("twig", &["PLACE"]),
    ("twig", &[]),
    ("impostor", &["CULL"]),
    ("impostor", &[]),
    ("grass", &["PLACE"]),
    ("grass", &[]),
    ("litter", &["PLACE"]),
    ("litter", &[]),
    ("debris", &["PLACE"]),
    ("debris", &[]),
    ("fern", &["PLACE"]),
    ("fern", &[]),
    ("terrain", &[]),
    ("rim", &[]),
    ("peaks", &[]),
    ("mountains", &[]),
    ("birds", &[]),
];

/// The full text of a shader: every part included once, only the branches chosen by `defines`, and the [`numbers`].
pub fn source(name: &str, defines: &[&str]) -> String {
    let mut out = String::new();
    include(name, defines, &mut Vec::new(), &mut out);
    out + &numbers()
}

/// What is numbered or measured in Rust and needed in shaders, too. It can stand anywhere in a shader.
fn numbers() -> String {
    let mut text = String::new();
    let mut put = |name: String, number: &dyn Debug| text += &format!("const {name} = {number:?};\n");
    let upper = |name: &dyn Debug| format!("{name:?}").to_uppercase();
    Leaf::ALL.iter().for_each(|leaf| put(format!("LEAF_{}", upper(leaf)), &(*leaf as u32)));
    Bark::ALL.iter().for_each(|bark| put(format!("BARK_{}", upper(bark)), &(*bark as u32)));
    let measures =
        [("HALF", world::HALF), ("CELL", world::CELL), ("EARTH_RADIUS", sky::GROUND), ("AIR_RADIUS", sky::TOP)];
    measures.iter().for_each(|(name, measure)| put((*name).into(), measure));
    text
}

fn include<'a>(name: &'a str, defines: &[&str], seen: &mut Vec<&'a str>, out: &mut String) {
    if seen.contains(&name) {
        return;
    }
    seen.push(name);
    let (_, text) = SOURCES.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no shader called {name}"));
    // One entry per open #ifdef: whether its current branch is taken
    let mut open: Vec<bool> = Vec::new();
    for line in text.lines() {
        let (word, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        match word {
            "#ifdef" => open.push(defines.contains(&rest.trim())),
            "#ifndef" => open.push(!defines.contains(&rest.trim())),
            "#else" => {
                let last = open.last_mut().expect("#else without #ifdef");
                *last = !*last;
            }
            "#endif" => {
                open.pop().expect("#endif without #ifdef");
            }
            _ if open.contains(&false) => {}
            "#include" => include(rest.trim(), defines, seen, out),
            _ => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    assert!(open.is_empty(), "#ifdef left open in {name}");
}

#[cfg(test)]
mod tests {
    use super::{VARIANTS, source};

    #[test]
    fn parts_are_included_once() {
        let s = source("common", &[]);
        assert_eq!(s.matches("struct Frame").count(), 1);
        assert!(!s.contains('#'));
    }

    #[test]
    fn every_shader_is_valid() {
        let mut bad = 0;
        for (name, defines) in VARIANTS {
            let text = source(name, defines);
            let result = naga::front::wgsl::parse_str(&text).map_err(|e| e.emit_to_string(&text)).and_then(|module| {
                naga::valid::Validator::new(
                    naga::valid::ValidationFlags::all(),
                    naga::valid::Capabilities::MULTISAMPLED_SHADING,
                )
                .validate(&module)
                .map_err(|e| e.emit_to_string(&text))
            });
            if let Err(e) = result {
                bad += 1;
                eprintln!("---- {name} {defines:?}\n{e}");
            }
        }
        assert_eq!(bad, 0, "{bad} shaders failed");
    }
}
