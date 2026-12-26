//! The ground as triangles: squares of the same number of cells, smaller toward the viewer. The land stands still and the
//! viewer hardly moves, so they are made once for a place.

use crate::land::Land;

/// Cells along the side of a patch.
const SIDE: usize = 32;
/// Farther than this the haze hides the land, or the next dune does.
const REACH: f32 = 9000.;

pub struct Mesh {
    /// Where it is, against the anchor, and the size of its cell.
    pub points: Vec<[f32; 4]>,
    /// The same for all patches.
    pub corners: Vec<u32>,
    pub patches: Vec<Patch>,
}

/// A ball round a patch. Patch `i` begins at point `i * PER_PATCH`.
pub struct Patch {
    pub middle: [f32; 3],
    pub radius: f32,
}

/// Points of a patch: the grid, and an apron along its edges that hides the seams.
pub const PER_PATCH: usize = (SIDE + 1) * (SIDE + 1) + 4 * (SIDE + 1);

/// `fine`: how large a patch may be, against how far away it is. `seen`: whether anything may ever be seen of a patch in this
/// direction (as an angle from x toward y) that is as wide as this.
pub fn build(
    land: &Land,
    anchor: [f32; 2],
    eye: [f32; 3],
    fine: f32,
    smallest: f32,
    seen: impl Fn(f32, f32) -> bool,
) -> Mesh {
    let mut open = vec![([-8192.0f32, -8192.0f32], 16384.0f32)];
    let mut squares = vec![];
    while let Some((at, size)) = open.pop() {
        let mid = [at[0] + size / 2. - eye[0], at[1] + size / 2. - eye[1]];
        let far = mid[0].hypot(mid[1]);
        let radius = size * 0.71;
        if far - radius > REACH {
            continue;
        }
        if far > radius * 1.2 && !seen(mid[1].atan2(mid[0]), (radius / far).asin()) {
            continue;
        }
        let near = [(mid[0].abs() - size / 2.).max(0.), (mid[1].abs() - size / 2.).max(0.)];
        // on a slope we stand closer to the ground beside us than to that below
        let near = near[0].hypot(near[1]).max(eye[2] * 0.5);
        if size > fine * near && size / SIDE as f32 > smallest {
            for k in 0..4 {
                let half = size / 2.;
                open.push(([at[0] + half * (k % 2) as f32, at[1] + half * (k / 2) as f32], half));
            }
        } else {
            squares.push((far, at, size));
        }
    }
    // near ones first: they hide the others
    squares.sort_by(|a, b| a.0.total_cmp(&b.0));

    let (mut points, mut patches) = (Vec::with_capacity(squares.len() * PER_PATCH), vec![]);
    for (_, at, size) in squares {
        let cell = size / SIDE as f32;
        let first = points.len();
        for j in 0..=SIDE {
            for i in 0..=SIDE {
                let (x, y) = (at[0] + i as f32 * cell, at[1] + j as f32 * cell);
                points.push([x, y, land.height(anchor[0] + x, anchor[1] + y), cell]);
            }
        }
        for side in 0..4 {
            for i in 0..=SIDE {
                let k = match side {
                    0 => i,
                    1 => SIDE * (SIDE + 1) + i,
                    2 => i * (SIDE + 1),
                    _ => i * (SIDE + 1) + SIDE,
                };
                let mut p: [f32; 4] = points[first + k];
                p[2] -= cell * 0.7 + 0.02;
                points.push(p);
            }
        }
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for p in &points[first..] {
            (lo, hi) = (lo.min(p[2]), hi.max(p[2]));
        }
        patches.push(Patch {
            middle: [at[0] + size / 2., at[1] + size / 2., (lo + hi) / 2.],
            radius: (size * 0.71).hypot((hi - lo) / 2.),
        });
    }

    let mut corners = vec![];
    let grid = |i: usize, j: usize| (j * (SIDE + 1) + i) as u32;
    let mut quad = |a: u32, b: u32, c: u32, d: u32| corners.extend([a, b, c, c, b, d]);
    for j in 0..SIDE {
        for i in 0..SIDE {
            quad(grid(i, j), grid(i + 1, j), grid(i, j + 1), grid(i + 1, j + 1));
        }
    }
    let apron = |side: usize, i: usize| ((SIDE + 1) * (SIDE + 1) + side * (SIDE + 1) + i) as u32;
    for i in 0..SIDE {
        quad(grid(i, 0), grid(i + 1, 0), apron(0, i), apron(0, i + 1));
        quad(grid(i, SIDE), grid(i + 1, SIDE), apron(1, i), apron(1, i + 1));
        quad(grid(0, i), grid(0, i + 1), apron(2, i), apron(2, i + 1));
        quad(grid(SIDE, i), grid(SIDE, i + 1), apron(3, i), apron(3, i + 1));
    }
    Mesh { points, corners, patches }
}
