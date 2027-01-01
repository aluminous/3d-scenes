//! The shaders, each joined from the pieces it needs. Numbers that Rust needs as well are written down once, in Rust, and every shader
//! gets all of them.

use crate::finish::{Shine, COLOURS, GLOWS, LAYOUTS, LEAD, WATERLINE};
use crate::scene::{Quality, QUALITIES};
use crate::sheet::{BENT, GLOW};
use crate::site::{INSIDE, UNLIT};
use crate::{bake, lists, near, ride, rings, things, tiles, waves};
use wgpu::TextureFormat;

macro_rules! join {
    ($($piece:literal)*) => { concat!($("\n", include_str!(concat!("shaders/", $piece, ".wgsl"))),*) };
}

/// What follows rays through the maze.
pub fn rays() -> String {
    numbers() + join!("common" "world")
}
/// Works out the light in the rooms.
pub fn bake() -> String {
    rays() + join!("job" "bake")
}
/// Takes the last grain out of it.
pub fn smooth() -> String {
    numbers() + join!("job" "smooth")
}
/// Waves, and the nets of light they throw.
pub fn waves() -> String {
    numbers() + join!("waves")
}
/// How far down the sun gets.
pub fn shade() -> String {
    numbers() + join!("common" "shade")
}
/// The maze and its water.
pub fn scene(quality: Quality) -> String {
    numbers() + &format!("const TAPS = {};\n", quality.taps) + join!("common" "view" "world" "things" "scene")
}
/// What lies around in it.
pub fn toys(quality: Quality) -> String {
    scene(quality) + join!("toys")
}
/// The inside of a slide.
pub fn ride() -> String {
    numbers() + join!("common" "view" "ride")
}
/// From light to the colours of a screen.
pub fn post(screen: TextureFormat) -> String {
    metalfx::brighter(screen) + &numbers() + join!("common" "post")
}

/// All there are, in every version, for tests.
pub fn all() -> Vec<(&'static str, String)> {
    let mut all =
        vec![("bake", bake()), ("smooth", smooth()), ("waves", waves()), ("shade", shade()), ("ride", ride())];
    all.extend(QUALITIES.map(|q| ("scene", scene(q))));
    all.extend(QUALITIES.map(|q| ("toys", toys(q))));
    // for a screen that ends at white, and for one that can be brighter
    all.extend([TextureFormat::Rgba8Unorm, TextureFormat::Rgba16Float].map(|screen| ("post", post(screen))));
    all
}

fn numbers() -> String {
    let counts = [
        // how long lists are
        ("PLACES", (lists::ACROSS * lists::ACROSS) as usize),
        ("COLUMNS", lists::COLUMNS as usize),
        ("LIGHTS", bake::FLAT + bake::LAMPS),
        ("THINGS", things::MOST),
        ("RINGS", rings::RINGS),
        ("WAVES", waves::EACH),
        ("TUBE_RINGS", ride::RINGS),
        ("TUBE_SIDES", ride::SIDES as usize),
        ("COLOURS", COLOURS.len()),
        ("LAYOUTS", LAYOUTS.len()),
        ("GLOWS", GLOWS.len()),
        ("BOUNCES", lists::BOUNCES),
        // bits of the marks of a corner
        ("WATERLINE", WATERLINE as usize),
        ("LEAD", LEAD as usize),
        ("UNLIT", UNLIT as usize),
        ("INSIDE", INSIDE as usize),
        ("BENT", BENT as usize),
        ("GLOW", GLOW as usize),
    ];
    let lengths = [
        ("HALFWAY", f64::from(lists::HALFWAY)),
        ("FARTHEST", near::FARTHEST),
        ("NET", waves::WIDE),
        ("WEAKEST_LENS", waves::WEAKEST),
        ("NEXT_LENS", waves::STEP),
        // no lengths, but written like them
        ("DENSE", bake::DENSE),
        ("RINGS_FADE", rings::FADES),
        ("SKY", f64::from(Shine::Sky as u8)),
    ];
    let mut text: String = counts.iter().map(|(name, n)| format!("const {name} = {n}u;\n")).collect();
    // for places as well, which can be below zero
    text += &format!("const LOWEST = {};\n", -tiles::LOW);
    text.extend(lengths.iter().map(|(name, n)| format!("const {name} = {n:?};\n")));
    text
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use naga::valid::{Capabilities, ValidationFlags, Validator};

    /// Names and places of the fields of a struct in a shader, and how large it is.
    pub fn fields(shader: &str, name: &str) -> (Vec<(String, usize)>, usize) {
        let module = naga::front::wgsl::parse_str(shader).unwrap();
        let (_, found) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some(name)).expect(name);
        let naga::TypeInner::Struct { members, span } = &found.inner else { panic!("{name} is no struct") };
        (members.iter().map(|m| (m.name.clone().unwrap(), m.offset as usize)).collect(), *span as usize)
    }
    /// Checks that a struct, with these fields in this order, is the same in Rust and in a shader. Two fields that change places in
    /// only one of the two would give a wrong picture and no error.
    macro_rules! same {
        ($ours:ident, $theirs:literal in $shader:expr, $($field:ident)*) => {
            let ours = vec![$((stringify!($field).to_string(), std::mem::offset_of!($ours, $field))),*];
            assert_eq!($crate::shaders::tests::fields(&$shader, $theirs), (ours, size_of::<$ours>()));
        };
    }
    pub(crate) use same;

    /// All graphics interfaces must accept them. This names the line if not.
    #[test]
    fn they_are_valid() {
        let mut wrong = vec![];
        for (name, text) in all() {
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
}
