//! Shader code that several modules begin with, and the numbers that all of them get from Rust.

use std::fmt::Write;

use tabletop_gen::mat::{flag, kind, layer};

use crate::baked::{COUNTRY, COUNTRY_BIT};
use crate::rays::{moves, sort, stands};

/// How something changes smoothly.
pub const RISE: &str = include_str!("shaders/rise.wgsl");
/// What there is to know of a frame.
pub const FRAME: &str = concat!(include_str!("shaders/frame.wgsl"), include_str!("shaders/rise.wgsl"));
/// The sky, and what surfaces know of all that is around them.
pub const AROUND: &str = concat!(include_str!("shaders/sky.wgsl"), include_str!("shaders/around.wgsl"));
/// What is known of materials.
pub const COATS: &str = include_str!("shaders/coats.wgsl");
/// What rays meet, and what comes back from there. The first of these has to come before everything else.
pub const ENABLE_RAYS: &str = include_str!("shaders/rays/enable.wgsl");
pub const RAYS: &str = concat!(include_str!("shaders/rays/scene.wgsl"), include_str!("shaders/rays/met.wgsl"));
/// What is noted of every pixel before rays go out from there.
pub const PIXEL: &str = include_str!("shaders/rays/pixel.wgsl");
/// What rays have found out, for the shaders that paint the city.
pub const FOUND: &str = concat!(include_str!("shaders/rays/pixel.wgsl"), include_str!("shaders/found.wgsl"));
/// For passes that cover a whole picture.
pub const FLAT: &str = include_str!("shaders/flat.wgsl");

/// What is numbered in Rust, as text for a shader. It can stand anywhere in there.
pub fn numbers() -> String {
    let mut text = format!("const LAYERS = {};\n", layer::ALL.len());
    let mut put = |line: std::fmt::Arguments| text.write_fmt(line).expect("a String takes everything");
    for (list, all) in [("LAYER", layer::ALL), ("KIND", kind::ALL), ("FLAG", flag::ALL)] {
        all.iter().for_each(|(name, number)| put(format_args!("const {list}_{name} = {number};\n")));
    }
    put(format_args!("const COUNTRY = {COUNTRY}.;\nconst COUNTRY_BIT = {COUNTRY_BIT}u;\n"));
    let looked_for = [
        ("CITY", stands::CITY),
        ("SHEETS", stands::SHEETS),
        ("SLOPES", stands::SLOPES),
        ("WATER", stands::WATER),
        ("THINGS", moves::THINGS),
        ("FOLK", moves::FOLK),
        ("LEAVES", moves::LEAVES),
    ];
    looked_for.iter().for_each(|(name, bit)| put(format_args!("const {name} = {bit}u;\n")));
    let sorts = [
        ("SQUARE", sort::SQUARE),
        ("POND", sort::POND),
        ("THING", sort::THING),
        ("SOMEBODY", sort::SOMEBODY),
        ("LEAF", sort::LEAF),
        ("TREE", sort::TREE),
    ];
    sorts.iter().for_each(|(name, number)| put(format_args!("const {name} = {number}u;\n")));
    text
}
