//! Small shapes that many parts of the city share.

use crate::builder::{BLOCK, Block, Builder, Corner, Face, LOFT, M, corner};
use crate::math::{TAU, Vec3, v3};

/// The faces of a block, for `Block::mask`.
pub const FRONT: u8 = 1;
pub const RIGHT: u8 = 2;
pub const BACK: u8 = 4;
pub const LEFT: u8 = 8;
pub const TOP: u8 = 16;
pub const BOTTOM: u8 = 32;
pub const SIDES: u8 = FRONT | RIGHT | BACK | LEFT;
/// All that one sees of a block that stands on something, and of one that hangs from something.
pub const STANDING: u8 = SIDES | TOP;
pub const HANGING: u8 = SIDES | BOTTOM;
pub const ALL: u8 = SIDES | TOP | BOTTOM;

/// A block of which only these faces are made.
pub const fn only(mask: u8) -> Block {
    Block { mask, ..BLOCK }
}

/// The same with a pattern of panels of this size.
pub const fn paneled(mask: u8, w: f64, h: f64) -> Block {
    Block { mask, panel: Some([w, h]), ..BLOCK }
}

/// A reach in x to the left of the middle (`side` is 1), or the same to the right of it (-1).
pub fn on_side(side: f64, [x0, x1]: [f64; 2]) -> [f64; 2] {
    if side > 0. { [x0, x1] } else { [-x1, -x0] }
}

/// The four strips along the edges of a rectangle seen from above, `t` wide: front, back, left and right. Each is given
/// as its reach in x and in z.
pub fn rim([x0, x1]: [f64; 2], [z0, z1]: [f64; 2], t: f64) -> [[[f64; 2]; 2]; 4] {
    let middle = [z0 + t, z1 - t];
    [[[x0, x1], [z1 - t, z1]], [[x0, x1], [z0, z0 + t]], [[x0, x0 + t], middle], [[x1 - t, x1], middle]]
}

/// A level face seen from above.
pub fn level(b: &mut Builder, [x0, x1]: [f64; 2], y: f64, [z0, z1]: [f64; 2], mat: M, seed: f64) {
    b.block([x0, y, z0], [x1, y, z1], mat, seed, only(TOP));
}

/// The outline of a block, for `Builder::loft`.
pub fn outline([x0, x1]: [f64; 2], [z0, z1]: [f64; 2]) -> [Corner; 4] {
    [corner(x0, z1), corner(x1, z1), corner(x1, z0), corner(x0, z0)]
}

/// The inner sides of a trough.
pub fn trough(b: &mut Builder, [x0, x1]: [f64; 2], [y0, y1]: [f64; 2], [z0, z1]: [f64; 2], mat: M, seed: f64) {
    let inside = [corner(x0, z0), corner(x1, z0), corner(x1, z1), corner(x0, z1)];
    b.loft((&inside, y0), (&inside, y1), mat, seed, LOFT);
}

/// The same corners the other way round: what was the outside of a wall becomes its inside.
pub fn inside_out(outline: &[Corner]) -> Vec<Corner> {
    outline.iter().rev().copied().collect()
}

/// A ring standing on edge. `reach` is from its inner to its outer radius, `depth` how thick it is.
pub fn ring(b: &mut Builder, middle: Vec3, [inner, outer]: [f64; 2], depth: f64, seed: f64) {
    const SIDES: i32 = 40;
    let (back, front) = (-depth / 2., depth / 2.);
    let at = |turn: f64, r: f64, z: f64| middle + v3(turn.cos() * r, turn.sin() * r, z);
    for i in 0..SIDES {
        let [p, q] = [i, i + 1].map(|i| f64::from(i) / f64::from(SIDES) * TAU);
        let mut face = |corners: [Vec3; 4], w: f64| {
            let face = Face::new([p * outer, 0., q * outer, w], [-3., -w], M::Board, seed).e([0.5; 4]);
            b.quad(corners, face);
        };
        face([at(p, outer, front), at(p, outer, back), at(q, outer, back), at(q, outer, front)], depth);
        face([at(p, inner, back), at(p, inner, front), at(q, inner, front), at(q, inner, back)], depth);
        face([at(p, inner, front), at(p, outer, front), at(q, outer, front), at(q, inner, front)], outer - inner);
        face([at(p, outer, back), at(p, inner, back), at(q, inner, back), at(q, outer, back)], outer - inner);
    }
}

/// Sets where the corners of the last face lie on its pattern.
pub fn map_pattern(b: &mut Builder, uv: [[f64; 2]; 4]) {
    let first = b.verts.len() - 4;
    for (vertex, uv) in b.verts[first..].iter_mut().zip(uv) {
        vertex.uv = uv.map(|v| v as f32);
    }
}
