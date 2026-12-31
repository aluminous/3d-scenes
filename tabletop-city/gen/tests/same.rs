//! Every place with number 7 is the same city as ever. All houses share one stream of random numbers, so one more or less changes
//! whatever comes after it, and the views were tuned on these cities. Whoever means to change them looks at the pictures and then puts
//! in the numbers that the test tells.

use std::fmt::Debug;

use tabletop_gen::prelude::*;
use tabletop_gen::world::{Amount, World};

/// FNV-1a.
fn sum(bytes: impl IntoIterator<Item = u8>) -> u32 {
    let all =
        bytes.into_iter().fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    (all ^ (all >> 32)) as u32
}
fn corners<'a>(all: impl Iterator<Item = &'a Buf>) -> u32 {
    let bytes = |b: &'a Buf| [bytemuck::cast_slice(&b.v), bytemuck::cast_slice(&b.idx)].into_iter().flatten().copied();
    sum(all.flat_map(bytes))
}
fn bufs(b: &Builder) -> impl Iterator<Item = &Buf> {
    b.chunks.iter().map(|(_, b)| b)
}
/// Whatever stands in such a list, to the last digit. A new field of its things makes another number too.
fn list(all: &impl Debug) -> u32 {
    sum(format!("{all:?}").into_bytes())
}

/// Houses, ground, the land around, trees, streets, tops and what stands on the streets.
fn sums(place: PlaceId) -> [u32; 7] {
    let World { city, kit, land, horizon, .. } = World::build(place, 7.0, Amount::default());
    let soft = land.iter().map(|l| &l.soft).chain(&horizon);
    let around = soft.chain(land.iter().flat_map(|l| bufs(&l.cards)));
    [
        corners(bufs(&city.b)),
        corners(bufs(&city.g)),
        corners(around),
        list(&city.trees),
        list(&city.streets),
        list(&city.tops),
        list(&kit.list.values().collect::<Vec<_>>()),
    ]
}

#[track_caller]
fn check(place: PlaceId, known: [u32; 7]) {
    let found = sums(place);
    assert!(found == known, "another city: {found:#010x?}");
}

#[test]
fn river() {
    check(PlaceId::River, [0x1bba_a08c, 0x4c45_85ca, 0x7102_5939, 0xf547_7185, 0xe101_b7ed, 0x3c6b_2ae8, 0xd1c7_0351]);
}
#[test]
fn harbour() {
    check(
        PlaceId::Harbour,
        [0x4060_a4c1, 0x408c_7958, 0xe134_49de, 0x6874_b1b5, 0xae48_3b34, 0x6bea_1b7a, 0x1ab5_b26c],
    );
}
#[test]
fn hills() {
    check(PlaceId::Hills, [0x045d_653c, 0x0afe_dc37, 0xd433_2adb, 0x4bbd_404c, 0x4d8a_c61f, 0xb07b_f063, 0xd303_2703]);
}
#[test]
fn islands() {
    check(
        PlaceId::Islands,
        [0x39a5_29f8, 0xf365_76fc, 0x285c_a78d, 0x7fe7_750e, 0xdc82_7fe8, 0xa6db_78d6, 0xcff9_3b53],
    );
}
#[test]
fn canals() {
    check(PlaceId::Canals, [0xc45b_815a, 0x54c3_9307, 0xa09f_c2d3, 0x538a_2adb, 0x830c_b538, 0x7b51_c991, 0xae36_a131]);
}
#[test]
fn mountains() {
    check(
        PlaceId::Mountains,
        [0xd76b_b74b, 0xdde4_7e20, 0xf93a_af2b, 0x2985_d95f, 0x48c1_7d9b, 0xb6a6_2df3, 0x313e_440b],
    );
}
