//! What small things are made of. The shader paints each part of a material in its own way, with fixed colors or with one
//! that goes by the seed of the thing.

use crate::builder::M;
use crate::kit::Finish;

const fn finish(mat: M, part: u8) -> Finish {
    Finish::new(mat, part)
}

// trunks and branches
pub const PLANE_BARK: Finish = finish(M::Bark, 0);
pub const BIRCH_BARK: Finish = finish(M::Bark, 1);
pub const PINE_BARK: Finish = finish(M::Bark, 2);
pub const PLAIN_BARK: Finish = finish(M::Bark, 3);

// wood, metal, plastic
pub const WOOD: Finish = finish(M::Wood, 0);
pub const PLY: Finish = finish(M::Wood, 1);
/// Molded plastic in bright colors.
pub const SHELL: Finish = finish(M::Shell, 0);
pub const CHROME: Finish = finish(M::Chrome, 0);
pub const CHROME_TRIM: Finish = finish(M::Chrome, 1);
pub const MIRROR: Finish = finish(M::Chrome, 2);
/// The rim of a wheel, and the cap in the middle of it. The pattern runs from -1 to 1 across the wheel.
pub const RIM: Finish = finish(M::Chrome, 3);
pub const HUBCAP: Finish = finish(M::Chrome, 4);
/// So dark that one sees no more than that there is something: gaps, wheel arches, the underside of cars, soil in a pot.
pub const DARK: Finish = finish(M::Tyre, 0);
/// Rubber and black plastic.
pub const RUBBER: Finish = finish(M::Tyre, 1);
pub const TIRE: Finish = finish(M::Tyre, 2);

// furniture and street things
pub const BLACK_METAL: Finish = finish(M::Cloth, 10);
pub const PALE_TOP: Finish = finish(M::Cloth, 11);
/// Awnings and other bright things. The pattern is in stripes, one to a unit.
pub const BRIGHT: Finish = finish(M::Cloth, 12);
pub const UPHOLSTERY: Finish = finish(M::Cloth, 13);
pub const CONCRETE: Finish = finish(M::Cloth, 14);
/// Black and white, by height.
pub const STRIPES: Finish = finish(M::Cloth, 15);
pub const BUS_STOP_SIGN: Finish = finish(M::Cloth, 16);
pub const TIMETABLE: Finish = finish(M::Cloth, 17);

// Painted bodywork. The shader also draws the gaps round doors and lids, going by the size.
/// The side of a car. Its size: how far ahead the two gaps nearest to it are.
pub const CAR_SIDE: Finish = finish(M::Paint, 0);
/// Hood and trunk lid. Its size: how far ahead the gap at its foot is, and 1 on the hood, -1 on the trunk. Behind the gap
/// there are slots for air.
pub const CAR_LID: Finish = finish(M::Paint, 1);
/// Nose and tail of a car. Its size: 1 for the nose, -1 for the tail, and the height of the waist.
pub const CAR_END: Finish = finish(M::Paint, 2);
pub const ARCH_LIP: Finish = finish(M::Paint, 3);
/// Its size: the width, and one of `Bars` in cars/ends.rs.
pub const GRILLE: Finish = finish(M::Paint, 4);
pub const NUMBER_PLATE: Finish = finish(M::Paint, 5);
/// The frames round the windows of a cabin. Its size: how far ahead the gap of a door is, and 1, or 7 for a van, which is so
/// tall that less dirt gets there.
pub const CABIN_FRAME: Finish = finish(M::Paint, 6);
/// For a frame without the gap of a door.
pub const NO_GAP: f64 = 99.;
/// The two doors at the back of a van or a lorry. They meet at x = 0.
pub const BACK_DOORS: Finish = CABIN_FRAME.size(0., 5.);
pub const CAR_ROOF: Finish = finish(M::Paint, 7);
pub const BUS_SIDE: Finish = finish(M::Paint, 8);
pub const BUS_ROOF: Finish = finish(M::Paint, 9);
pub const DESTINATION: Finish = finish(M::Paint, 10);
/// The side of a van or a lorry, with the name of a shop on it. Its size: any width, and 7 for a van, 3 for a lorry.
pub const SHOP_SIDE: Finish = finish(M::Paint, 11);
pub const BICYCLE_FRAME: Finish = finish(M::Paint, 12);
/// Dark below the water line, painted above.
pub const HULL: Finish = finish(M::Paint, 13);
pub const BOAT_CABIN: Finish = finish(M::Paint, 14);
pub const PLAIN_PAINT: Finish = finish(M::Paint, 15);

// glass
pub const DARK_GLASS: Finish = finish(M::CarGlass, 0);
/// The windscreen of a car far away, with a hint of two seats behind it.
pub const DARK_SCREEN: Finish = finish(M::CarGlass, 1);
pub const CLEAR_GLASS: Finish = Finish { clear: true, ..finish(M::CarGlass, 2) };
pub const CLEAR_SCREEN: Finish = Finish { clear: true, ..finish(M::CarGlass, 3) };

/// A window with light and people behind it, on a bus far away or on a boat. `which` tells one from the other.
pub const fn lit_window(which: u8) -> Finish {
    finish(M::BusWin, which)
}

/// `which` picks the picture.
pub const fn poster(which: u8) -> Finish {
    finish(M::Poster, which)
}

// lamps
/// A round one. The pattern runs from -1 to 1 across it.
pub const HEADLAMP: Finish = finish(M::Head, 0);
pub const SQUARE_HEADLAMP: Finish = finish(M::Head, 1);
pub const TAXI_SIGN: Finish = finish(M::Head, 3);
pub const TAXI_LETTERS: Finish = finish(M::Head, 4);
pub const RED_LAMP: Finish = finish(M::Tail, 0);
pub const AMBER_LAMP: Finish = finish(M::Tail, 1);
pub const WHITE_LAMP: Finish = finish(M::Tail, 2);
/// The flashing globe of a beacon.
pub const GLOBE: Finish = finish(M::Tail, 3);

// the inside of cars and buses
pub const CAR_SEAT: Finish = finish(M::Cabin, 0);
pub const BLACK_PLASTIC: Finish = finish(M::Cabin, 1);
pub const HEADLINER: Finish = finish(M::Cabin, 2);
pub const DOOR_LINING: Finish = finish(M::Cabin, 3);
pub const BUS_SEAT: Finish = finish(M::Cabin, 4);
pub const BUS_FLOOR: Finish = finish(M::Cabin, 5);
/// With two rows of lights in it.
pub const BUS_CEILING: Finish = finish(M::Cabin, 6);
pub const BUS_LINING: Finish = finish(M::Cabin, 7);
pub const POLE: Finish = finish(M::Cabin, 8);

/// The dark between leaves.
pub const LEAF_SHADE: Finish = finish(M::Leaf, 0).size(-1., 1.);
