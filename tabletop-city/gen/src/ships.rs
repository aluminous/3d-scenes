//! Ships and boats.

use crate::prelude::*;

/// How many kinds of vessel there are.
pub const VESSELS: usize = 10;

/// Shape of a vessel, round the origin, with its bow towards +x.
pub fn vessel(kind: usize) -> Buf {
    let _ = kind;
    unported!("boatGeometry", Buf::default())
}
