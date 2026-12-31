//! Numbers that shaders share with the rest of the city. Every shader gets all of them, see `Gpu::module`, so that nobody has to
//! write them down a second time.

use super::rays::{self, LampsAlong, sort};
use super::shadows::{HeightMap, REACH};
use super::{bounce, grass, hidden, petals, screen};
use crate::builder::{M, flag, pane};
use crate::life::lights;
use std::fmt::Write;

/// Whole numbers.
fn counts() -> Vec<(&'static str, u32)> {
    let [along, up, across] = bounce::POINTS;
    let [job_up, job_across] = bounce::JOB;
    let sizes = [
        ("SHADOW_MAPS", REACH.len()),
        // the lists of what can be seen
        ("PIECE", hidden::PIECE),
        ("MOST_PIECES", hidden::MOST_PIECES),
        ("MOST_PARTS", hidden::MOST_PARTS),
        // which lamps matter to a tile of the picture, or to a part of the avenue
        ("LAMP_WORDS", screen::TILE_WORDS),
        ("IN_A_LAMP_PART", LampsAlong::ROOM),
        ("MOST_SQUARES", grass::MOST_SQUARES),
    ];
    let mut all = sizes.map(|(name, n)| (name, n as u32)).to_vec();
    all.extend([
        ("SMALL_TILE", hidden::SMALL),
        ("LARGE_TILE", hidden::LARGE),
        ("MOST_TUFTS", grass::MOST as u32),
        ("TUFTS_ACROSS", grass::TUFTS as u32),
        ("POINTS_ALONG", along),
        ("POINTS_UP", up),
        ("POINTS_ACROSS", across),
        ("POINTS_TO_A_JOB_UP", job_up),
        ("POINTS_TO_A_JOB_ACROSS", job_across),
        ("POSED_AT_ONCE", rays::JOB),
    ]);
    let bits = [
        ("FLAG_SOLID_SIDES", flag::SOLID_SIDES),
        ("FLAG_GRILLE", flag::GRILLE),
        ("FLAG_SILL", flag::SILL),
        ("FLAG_SHELTER", flag::SHELTER),
        ("FLAG_STAGGER", flag::STAGGER),
        ("FLAG_ROUND", flag::ROUND),
        ("FLAG_INSIDE", flag::INSIDE),
        ("FLAG_SPILL", flag::SPILL),
        // lights of a vehicle
        ("BRAKES", lights::BRAKES),
        ("TURNS_LEFT", lights::LEFT),
        ("TURNS_RIGHT", lights::RIGHT),
        ("LIT_INSIDE", lights::SALOON),
        ("PARKED", lights::PARKED),
        // what a ray looks for
        ("STREETS", sort::CITY),
        ("THINGS", sort::THING),
        ("PEOPLE", sort::FOLK),
        ("TOWERS", sort::FAR),
    ];
    all.extend(bits.map(|(name, n)| (name, u32::from(n))));
    let panes = [
        ("PANE_FLAT", pane::FLAT),
        ("PANE_RED", pane::RED),
        ("PANE_OFFICE", pane::OFFICE),
        ("PANE_DARK", pane::DARK),
        ("PANE_SHOP", pane::SHOP),
        ("PANE_CAFE", pane::CAFE),
    ];
    all.extend(panes.map(|(name, n)| (name, n as u32)));
    all
}

/// Lengths, in meters.
const LENGTHS: [(&str, f64); 9] = [
    ("HEIGHTS_TOP", HeightMap::TOP),
    ("HEIGHTS_DEEP", HeightMap::DEEP),
    ("POINTS_APART", bounce::APART),
    ("LAMP_PARTS_FROM", LampsAlong::FROM as f64),
    ("LAMP_PART_LONG", LampsAlong::LONG as f64),
    ("TUFTS_APART", grass::SQUARE / grass::TUFTS as f64),
    ("GRASS_SEEN", grass::SEEN),
    ("PETALS_SEEN", petals::SEEN),
    ("FOUNTAIN_SEEN", petals::FOUNTAIN_SEEN),
];

/// All of them, as text for a shader. It can stand anywhere in there.
pub fn numbers() -> String {
    let mut text = String::new();
    let mut put = |line: std::fmt::Arguments| text.write_fmt(line).expect("a String takes everything");
    for &material in M::ALL {
        put(format_args!("const M_{} = {}u;\n", shouted(&format!("{material:?}")), material as u8));
    }
    counts().iter().for_each(|(name, n)| put(format_args!("const {name} = {n}u;\n")));
    LENGTHS.iter().for_each(|(name, meters)| put(format_args!("const {name} = {meters:?};\n")));
    // these are for places in the picture, which can be below zero
    put(format_args!("const LAMP_TILE = {};\nconst LAMP_PARTS = {};\n", screen::TILE, LampsAlong::PARTS));
    text
}

/// CarGlass as CAR_GLASS.
fn shouted(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.push(c.to_ascii_uppercase());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaders_can_read_them() {
        let text = numbers();
        assert!(text.contains("const M_CAR_GLASS = 22u;"), "{text}");
        naga::front::wgsl::parse_str(&text).unwrap();
    }
}
