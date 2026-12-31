//! Finds the faces of what is solid and joins those that belong together into large flat sheets of tiles.

use crate::finish::*;
use crate::sheet::{Form, Marks, Sheet, GLOW};
use crate::solid::{stack, Cutout, Solid};
use crate::tiles::{CHUNK, HIGH, LOW};

const SIDE: usize = CHUNK as usize;

/// All flat sheets of a chunk.
pub fn faces(solid: &Solid, paints: &[Paint]) -> Vec<Sheet> {
    let mut all = Vec::new();
    for [axis, way] in [[0, 1], [0, -1], [2, 1], [2, -1]] {
        upright(solid, paints, axis as usize, way, &mut all);
    }
    for way in [1, -1] {
        lying(solid, paints, way, &mut all);
    }
    all.extend(solid.cutouts.iter().filter(|c| solid.is_cut(c)).map(|c| cut(solid, paints, c)));
    all
}

/// A single tile that is cut.
fn cut(solid: &Solid, paints: &[Paint], &Cutout { at, axis, way, line }: &Cutout) -> Sheet {
    let across = 2 - axis;
    let (mut to, mut corner) = (at, at.map(f64::from));
    to[axis] += way;
    corner[axis] += f64::from(way.max(0));
    let (mut u, mut up) = ([0.; 3], [0.; 3]);
    (u[across], up[axis]) = (1., f64::from(way));
    Sheet {
        form: Form::Cut { at: corner, u, v: [0., 1., 0.], up, line },
        size: [1.; 2],
        first: [at[across] - solid.at[across / 2], at[1]].map(f64::from),
        marks: marks(solid, paints, at, to),
        under: at[1] < 0,
    }
}

/// What a face is covered with. `at`: the solid tile, `to`: the one it faces.
fn marks(solid: &Solid, paints: &[Paint], at: [i32; 3], to: [i32; 3]) -> Marks {
    let paint = &paints[solid.paint_at(to) as usize];
    let bands = if at[1] == to[1] { paint.bands } else { 0 };
    let skin = match cover(solid.cover_at(at)) {
        Cover::Light(glow) => return [glow, 0, 0, GLOW],
        Cover::Own(skin) => skin,
        Cover::Room => paint.skins[role(solid, at, to) as usize],
    };
    [skin.colour, skin.layout, paint.accent, bands]
}

fn role(solid: &Solid, at: [i32; 3], to: [i32; 3]) -> Role {
    let [x, y, z] = at;
    match to[1] - y {
        1 => {
            let bit = stack(y, y + 1);
            // the corners of a pool have a tile, too
            let drop = (0..9).any(|i| solid.column(x + i % 3 - 1, z + i / 3 - 1) & bit == 0);
            match (y + 1 < 0, drop) {
                (false, false) => Role::Floor,
                (false, true) => Role::Edge,
                (true, false) => Role::PoolFloor,
                (true, true) => Role::PoolEdge,
            }
        }
        _ if y < 0 => Role::PoolWall,
        0 => Role::Wall,
        _ => Role::Ceiling,
    }
}

/// Faces that stand upright and look along `axis`.
fn upright(solid: &Solid, paints: &[Paint], axis: usize, way: i32, all: &mut Vec<Sheet>) {
    let across = 2 - axis;
    let place = |deep: i32, side: i32| {
        let mut at = [0; 3];
        at[axis] = solid.at[axis / 2] + deep;
        at[across] = solid.at[across / 2] + side;
        at
    };
    let marks = |deep, side, y| {
        let mut at = place(deep, side);
        at[1] = y;
        let mut to = at;
        to[axis] += way;
        marks(solid, paints, at, to)
    };
    for deep in 0..CHUNK {
        let mut open: [u128; SIDE] = std::array::from_fn(|side| {
            let ([x, _, z], [a, _, b]) = (place(deep, side as i32), place(deep + way, side as i32));
            solid.beside(axis, [x, z], [a, b])
        });
        for side in 0..SIDE {
            while open[side] != 0 {
                let y0 = LOW + open[side].trailing_zeros() as i32;
                let its = marks(deep, side as i32, y0);
                let goes_on = |y: i32| y != 0 && y < HIGH && open[side] & stack(y, y + 1) != 0;
                let mut y1 = y0 + 1;
                while goes_on(y1) && marks(deep, side as i32, y1) == its {
                    y1 += 1;
                }
                let bits = stack(y0, y1);
                let mut end = side;
                while end < SIDE && open[end] & bits == bits && (y0..y1).all(|y| marks(deep, end as i32, y) == its) {
                    open[end] &= !bits;
                    end += 1;
                }
                let mut at = place(deep + way.max(0), side as i32).map(f64::from);
                at[1] = f64::from(y0);
                let mut u = [0.; 3];
                u[across] = 1.;
                let mut up = [0.; 3];
                up[axis] = f64::from(way);
                all.push(Sheet {
                    form: Form::Flat { at, u, v: [0., 1., 0.], up },
                    size: [(end - side) as f64, f64::from(y1 - y0)],
                    first: [side as f64, f64::from(y0)],
                    marks: its,
                    under: y0 < 0,
                });
            }
        }
    }
}

/// Floors and ceilings.
fn lying(solid: &Solid, paints: &[Paint], way: i32, all: &mut Vec<Sheet>) {
    // the faces of each height, in the order of the columns
    let mut heights: Vec<Vec<Option<Marks>>> = vec![Vec::new(); (HIGH - LOW) as usize];
    for side in 0..SIDE * SIDE {
        let (x, z) = (solid.at[0] + (side % SIDE) as i32, solid.at[1] + (side / SIDE) as i32);
        let mut open = solid.stacked(x, z, way);
        while open != 0 {
            let i = open.trailing_zeros();
            open &= open - 1;
            let height = &mut heights[i as usize];
            if height.is_empty() {
                height.resize(SIDE * SIDE, None);
            }
            let y = LOW + i as i32;
            height[side] = Some(marks(solid, paints, [x, y, z], [x, y + way, z]));
        }
    }
    for (y, mut height) in (LOW..).zip(heights) {
        for [x, z, w, d, first] in join(&mut height) {
            let top = y + way.max(0);
            let at = [solid.at[0] + x as i32, top, solid.at[1] + z as i32].map(f64::from);
            all.push(Sheet {
                form: Form::Flat { at, u: [1., 0., 0.], v: [0., 0., 1.], up: [0., f64::from(way), 0.] },
                size: [w as f64, d as f64],
                first: [x as f64, z as f64],
                marks: (first as u32).to_le_bytes(),
                under: top < 0,
            });
        }
    }
}

/// Joins equal squares of a chunk into rectangles: x, z, width, depth, and the marks as a number. Leaves none behind.
fn join(squares: &mut [Option<Marks>]) -> Vec<[usize; 5]> {
    let mut all = Vec::new();
    for i in 0..squares.len() {
        let Some(its) = squares[i] else { continue };
        let (x, z) = (i % SIDE, i / SIDE);
        let same = |s: &[Option<Marks>], x: usize, z: usize| s[z * SIDE + x] == Some(its);
        let w = (x..SIDE).take_while(|&x| same(squares, x, z)).count();
        let d = (z..SIDE).take_while(|&z| (x..x + w).all(|x| same(squares, x, z))).count();
        for z in z..z + d {
            squares[z * SIDE + x..z * SIDE + x + w].fill(None);
        }
        all.push([x, z, w, d, u32::from_le_bytes(its) as usize]);
    }
    all
}

/// The surface of the water: rectangles from one corner to the other, x and z in tiles of the chunk.
pub fn water(solid: &Solid) -> Vec<[i32; 4]> {
    let bits = stack(-1, 1);
    let mut squares: Vec<_> = (0..SIDE * SIDE)
        .map(|i| {
            let (x, z) = (solid.at[0] + (i % SIDE) as i32, solid.at[1] + (i / SIDE) as i32);
            (solid.bare(x, z) & bits == bits).then_some([0; 4])
        })
        .collect();
    join(&mut squares).into_iter().map(|[x, z, w, d, _]| [x, z, x + w, z + d].map(|n| n as i32)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::*;
    use crate::solid::cuboid;

    /// A room with a pool and a step in it.
    fn room() -> Solid {
        let mut s = Solid::new([0, 0]);
        s.carve(cuboid([4, 1, 4], [40, 20, 30]), 0);
        s.carve(cuboid([12, -8, 10], [32, 1, 24]), 0);
        s.fill(cuboid([12, -8, 10], [14, -2, 24]), 0);
        s
    }

    #[test]
    fn every_face_is_covered_once() {
        let s = room();
        let sheets = faces(&s, &paints());
        let area: f64 = sheets.iter().map(|s| s.size[0] * s.size[1]).sum();
        // floor and ceiling, walls, the sides of the pool, and what the step hides of them
        let should = 2 * 36 * 26 + 2 * (36 + 26) * 19 + 2 * (20 + 14) * 9 - 2 * 2 * 6;
        assert_eq!(area, f64::from(should));
        assert!(sheets.iter().all(|s| s.size[0].fract() == 0. && s.size[1].fract() == 0.));
        assert!(sheets.len() < 60, "{}", sheets.len());
    }

    #[test]
    fn faces_look_into_the_room_and_end_at_the_water() {
        let s = room();
        for sheet in faces(&s, &paints()) {
            let p = sheet.point(sheet.size[0] / 2. + 0.25, sheet.size[1] / 2. + 0.25);
            let tile = |off: f64| add(p.at, mul(p.up, off)).map(|v| v.floor() as i32);
            let solid = |[x, y, z]: [i32; 3]| s.column(x, z) & stack(y, y + 1) != 0;
            assert!(solid(tile(-0.5)) && !solid(tile(0.5)), "{sheet:?}");
            let [low, high] = [0., 1.].map(|t| sheet.point(sheet.size[0] * t, sheet.size[1] * t).at[1]);
            assert!(low * high >= 0., "{sheet:?}");
            assert_eq!(sheet.under, low.min(high) < 0.);
        }
        assert_eq!(water(&s), [[12, 10, 32, 24]]);
    }

    #[test]
    fn the_edge_of_a_pool_has_its_own_tiles() {
        let s = room();
        let paints = paints();
        let sheets = faces(&s, &paints);
        let edge = paints[0].skins[Role::Edge as usize];
        let long: f64 = sheets
            .iter()
            .filter(|s| {
                s.marks[..2] == [edge.colour, edge.layout] && matches!(s.form, Form::Flat { up: [0., 1., 0.], .. })
            })
            .map(|s| s.size[0] * s.size[1])
            .sum();
        assert_eq!(long, f64::from(2 * (20 + 14) + 4));
    }
}
