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
    /// How steep the ground is there, toward x and y, 1 being 32767/8.
    pub slopes: Vec<[i16; 2]>,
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

/// Which point of the grid point `i` of the apron along a side hangs from.
fn edge(side: usize, i: usize) -> usize {
    match side {
        0 => i,
        1 => SIDE * (SIDE + 1) + i,
        2 => i * (SIDE + 1),
        _ => i * (SIDE + 1) + SIDE,
    }
}

/// How steeply one has to look up to see over the land so far, for every direction.
#[derive(Clone)]
struct Skyline(Vec<f32>);

const TURNS: usize = 2048;

impl Skyline {
    fn new() -> Self {
        Self(vec![-9.; TURNS])
    }

    /// The direction in parts of `TURNS`, how far away it is, and how steep the way there is.
    fn to(p: &[f32; 4], eye: [f32; 3], up: f32) -> (f32, f32, f32) {
        let (x, y) = (p[0] - eye[0], p[1] - eye[1]);
        let far = x.hypot(y).max(1e-3);
        (
            y.atan2(x).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * TURNS as f32,
            far,
            (p[2] + up - eye[2]) / far,
        )
    }

    /// Whether all of a patch lies below the line.
    fn hides(&self, grid: &[[f32; 4]], eye: [f32; 3], cell: f32) -> bool {
        // ripples, and what lies between two points, may stand out
        let up = 0.05 + cell * 0.15;
        grid.iter().all(|p| {
            let (turn, far, steep) = Self::to(p, eye, up);
            let wide = (cell / far * TURNS as f32 / 6.).min(TURNS as f32 / 2.) as isize + 1;
            (-wide..=wide).all(|k| self.0[(turn as isize + k).rem_euclid(TURNS as isize) as usize] > steep)
        })
    }

    fn add(&mut self, grid: &[[f32; 4]], eye: [f32; 3]) {
        const W: usize = SIDE + 1;
        let all: Vec<_> = grid.iter().map(|p| Self::to(p, eye, -0.05)).collect();
        for i in 0..W * W {
            for next in [(i % W < SIDE).then_some(i + 1), (i / W < SIDE).then_some(i + W)].into_iter().flatten() {
                let (a, b) = if all[i].0 < all[next].0 { (all[i], all[next]) } else { (all[next], all[i]) };
                // not what is right at our feet, or lies across the seam of the circle
                if a.1.min(b.1) < 0.5 || b.0 - a.0 > TURNS as f32 / 4. {
                    continue;
                }
                let steep = a.2.min(b.2);
                for k in a.0.ceil() as usize..b.0.floor() as usize {
                    self.0[k] = self.0[k].max(steep);
                }
            }
        }
    }
}

/// `fine`: how large a patch may be, against how far away it is. `seen`: whether anything may ever be seen of a patch in this
/// direction (as an angle from x toward y) that is as wide as this. `eyes`: where one may look from. What no eye sees over the
/// land before it is left out.
pub fn build(
    land: &Land,
    anchor: [f32; 2],
    eye: [f32; 3],
    fine: f32,
    smallest: f32,
    seen: impl Fn(f32, f32) -> bool,
    eyes: &[[f32; 3]],
) -> Mesh {
    let mut skylines = vec![Skyline::new(); eyes.len()];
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

    let (mut points, mut slopes, mut patches) = (Vec::with_capacity(squares.len() * PER_PATCH), vec![], vec![]);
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
                let mut p: [f32; 4] = points[first + edge(side, i)];
                p[2] -= cell * 0.7 + 0.02;
                points.push(p);
            }
        }
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for p in &points[first..] {
            (lo, hi) = (lo.min(p[2]), hi.max(p[2]));
        }
        let grid = &points[first..first + (SIDE + 1) * (SIDE + 1)];
        let hidden = skylines.iter().zip(eyes).filter(|(s, eye)| s.hides(grid, **eye, cell)).count();
        if hidden == eyes.len() {
            points.truncate(first);
            continue;
        }
        skylines.iter_mut().zip(eyes).for_each(|(s, eye)| s.add(grid, *eye));
        let slope = |i: usize, step: usize, at: usize| {
            let (a, b) = (if at > 0 { i - step } else { i }, if at < SIDE { i + step } else { i });
            let by = if at > 0 && at < SIDE { 2. * cell } else { cell };
            ((grid[b][2] - grid[a][2]) / by * 32767. / 8.) as i16
        };
        const W: usize = SIDE + 1;
        slopes.extend((0..W * W).map(|i| [slope(i, 1, i % W), slope(i, W, i / W)]));
        let hems: Vec<[i16; 2]> = (0..4 * W).map(|k| slopes[first + edge(k / W, k % W)]).collect();
        slopes.extend(hems);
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
    Mesh { points, slopes, corners, patches }
}
