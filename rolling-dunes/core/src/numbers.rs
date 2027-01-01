//! What is measured in Rust and needed in shaders, too: each number is written down once, here in Rust, and comes to every shader
//! as a constant.

use crate::{cast, crests, ground, land, marks, piles, plume, shadows, sky, slides, speeds, streamers, tile};

/// These constants, for the end of a shader.
pub fn numbers() -> String {
    let count = |n: usize| n.to_string();
    let real = |v: f32| format!("{v:?}");
    let pair = |[a, b]: [f32; 2]| format!("vec2f({a:?}, {b:?})");
    let points = |size: [u32; 2]| pair(size.map(|n| n as f32));
    let all = [
        // how long lists are
        ("LEVELS", count(land::LEVELS)),
        ("MARKS", count(marks::MOST)),
        ("SHOTS", count(cast::SHOTS)),
        ("PILES", count(piles::PILES)),
        ("HEAPS", count(slides::HEAPS)),
        // cells along the side of a square of the ground
        ("SIDE", format!("{}u", ground::SIDE)),
        // how many points pictures have
        ("DARK", real(cast::POINTS as f32)),
        ("SHARED", real(cast::POINTS as f32 / cast::TILES as f32)),
        ("SKY_SIZE", points(sky::PICTURE)),
        ("TILE", real(tile::N as f32)),
        ("SLICES", real(plume::SLICES as f32)),
        ("SLICE_SIZE", points(plume::SIZE)),
        // shadows
        ("DISC", real(shadows::DISC)),
        ("SOFT", real(cast::SOFT)),
        ("SHARP", real(cast::SHARP)),
        // the heap of sand that the ground repeats
        ("GRAIN_MM", real(tile::STEP)),
        ("HEAP_WIDE", real(tile::STEPS as f32)),
        ("HEAP_DEEP", real(tile::DEEP)),
        // the wind, and what it carries
        ("LIFT", real(speeds::LIFT)),
        ("LEAN", pair(speeds::LEAN)),
        ("STILL", real(crests::STILL)),
        ("PIECE", pair(streamers::PIECE)),
        ("SMOKE_REACH", real(crests::REACH)),
    ];
    all.iter().map(|(name, is)| format!("\nconst {name} = {is};")).collect()
}

/// Name and offset of each field of a struct in a shader, in order, and how large all of it is. For tests that Rust has the same:
/// two fields that change places in only one of the two would give a wrong picture and no error.
#[cfg(test)]
pub(crate) fn layout(text: &str, name: &str) -> (Vec<(String, usize)>, usize) {
    let module =
        naga::front::wgsl::parse_str(&(metalfx::brighter(crate::gpu::LIGHT) + text + &numbers())).expect("a shader");
    let (_, found) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some(name)).expect("the struct");
    let naga::TypeInner::Struct { members, span } = &found.inner else { panic!("{name} is not a struct") };
    (members.iter().map(|m| (m.name.clone().unwrap(), m.offset as usize)).collect(), *span as usize)
}

/// The same of a struct in Rust. `field`, or `name = field + n` where the shader has another name for the 4-vector number n in it.
#[cfg(test)]
macro_rules! ours {
    ($from:ty: $($field:ident $(= $own:ident + $n:literal)?),* $(,)?) => {
        (vec![$((
            stringify!($field).to_string(),
            $crate::numbers::ours!(@ $from, $field $(, $own, $n)?),
        )),*], size_of::<$from>())
    };
    (@ $from:ty, $field:ident) => { std::mem::offset_of!($from, $field) };
    (@ $from:ty, $field:ident, $own:ident, $n:literal) => { std::mem::offset_of!($from, $own) + 16 * $n };
}
#[cfg(test)]
pub(crate) use ours;
