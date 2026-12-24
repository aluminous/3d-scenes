//! Little shapes that are drawn thousands of times: grass, litter, birds, and the ground itself.
use crate::maths::{cos, hypot, pow, sin};
use crate::mesh::{Canvas, Corner, Ring, Skin, TURN, even, tube};
use crate::noise::{Noise, Rng, clamp01};
use crate::vec3::{V3, v3};

/// A plain mesh. The shaders give each copy its place, size and colour.
#[derive(Clone, Debug, Default)]
pub struct Small {
    pub pos: Vec<[f32; 3]>,
    /// Not always of length one. Empty where the shader works it out.
    pub normal: Vec<[f32; 3]>,
    /// Blend between the two colours of a shape. Empty where there is only one.
    pub c: Vec<f32>,
    pub i: Vec<u16>,
}

/// Things that lie or grow on the forest floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Debris {
    Twig,
    Stone,
    Mushroom,
    Cone,
    Clover,
}

impl Small {
    fn add(&mut self, pos: V3) {
        self.pos.push(pos.to_f32());
    }

    fn add_lit(&mut self, pos: V3, normal: V3, c: f64) {
        self.add(pos);
        self.normal.push(normal.to_f32());
        self.c.push(c as f32);
    }

    /// Number of the next corner.
    fn next(&self) -> u16 {
        self.pos.len() as u16
    }

    /// Joins `columns` by `rows` cells of a grid whose corners were added row by row, beginning with `first`.
    fn join(&mut self, first: u16, columns: u16, rows: u16) {
        let width = columns + 1;
        for row in 0..rows {
            for a in (first + row * width..).take(columns.into()) {
                self.i.extend([a, a + width, a + 1, a + 1, a + width, a + width + 1]);
            }
        }
    }

    /// Joins corners `first..first + count` to a flat outline.
    fn fan(&mut self, first: u16, count: u16) {
        for k in 1..count - 1 {
            self.i.extend([first, first + k, first + k + 1]);
        }
    }
}

impl Canvas for Small {
    fn count(&self) -> u32 {
        self.pos.len() as u32
    }

    fn corner(&mut self, corner: Corner) {
        self.add_lit(corner.at, corner.normal, 0.0);
    }

    fn triangle(&mut self, corners: [u32; 3]) {
        self.i.extend(corners.map(|corner| corner as u16));
    }
}

/// `n` times four random numbers, one for each copy of a shape.
pub fn seeds(n: usize) -> Vec<[f32; 4]> {
    seeds_from(&mut Rng::new(11), n)
}

pub fn seeds_from(rng: &mut Rng, n: usize) -> Vec<[f32; 4]> {
    (0..n).map(|_| [(); 4].map(|()| rng.next() as f32)).collect()
}

/// A blade of grass: a strip from x = -1 to 1 and y = 0 to 1.
pub fn blade(seg: usize) -> Small {
    let mut blade = Small::default();
    for k in 0..=seg {
        let y = k as f64 / seg as f64;
        blade.add(v3(-1.0, y, 0.0));
        blade.add(v3(1.0, y, 0.0));
    }
    for a in (0..seg as u16).map(|k| k * 2) {
        blade.i.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
    }
    blade
}

/// A fallen leaf: a flat sheet from -1 to 1 in x and z.
pub fn sheet(nx: usize, ny: usize) -> Small {
    let mut sheet = Small::default();
    for j in 0..=ny {
        for i in 0..=nx {
            sheet.add(v3(i as f64 / nx as f64 * 2.0 - 1.0, 0.0, j as f64 / ny as f64 * 2.0 - 1.0));
        }
    }
    sheet.join(0, nx as u16, ny as u16);
    sheet
}

/// Fronds of a fern: strips from x = -1 to 1 and y = 0 to 1, with a fold along the middle. z is the number of the frond.
pub fn tuft(fronds: usize, segments: usize) -> Small {
    let mut tuft = Small::default();
    for frond in 0..fronds {
        let first = tuft.next();
        for k in 0..=segments {
            for x in [-1.0, 0.0, 1.0] {
                tuft.add(v3(x, k as f64 / segments as f64, frond as f64));
            }
        }
        tuft.join(first, 2, segments as u16);
    }
    tuft
}

/// A stem and a head of five petals. The corners of the head lie in the plane z = 2, by which the shader knows them.
pub fn flower() -> Small {
    const HEAD: f64 = 2.0;
    let mut flower = blade(1);
    flower.pos = vec![[-0.28, 0.0, 0.0], [0.28, 0.0, 0.0], [-0.2, 1.0, 0.0], [0.2, 1.0, 0.0]];
    for k in 0..5 {
        let a = f64::from(k) * 1.2566;
        let first = flower.next();
        for (r, turn) in [(0.05, 0.0), (0.75, -0.42), (1.0, 0.0), (0.75, 0.42)] {
            flower.add(v3(cos(a + turn) * r, sin(a + turn) * r, HEAD));
        }
        flower.fan(first, 4);
    }
    let first = flower.next();
    for a in (0..6).map(|k| f64::from(k) * 1.047) {
        flower.add(v3(cos(a) * 0.09, sin(a) * 0.09, HEAD));
    }
    flower.fan(first, 6);
    flower
}

pub fn debris(kind: Debris) -> Small {
    match kind {
        Debris::Twig => twig(),
        Debris::Stone => stone(),
        Debris::Mushroom => lathe(&[
            [0.13, 0.0, 0.0],
            [0.1, 0.25, 0.0],
            [0.09, 0.62, 0.0],
            [0.1, 0.66, 0.4],
            [0.42, 0.60, 0.45],
            [0.5, 0.64, 1.0],
            [0.46, 0.8, 1.0],
            [0.32, 0.94, 1.0],
            [0.14, 1.02, 1.0],
            [0.0, 1.04, 1.0],
        ]),
        Debris::Cone => {
            // the scales stick out in rings
            lathe(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11].map(|i| {
                let t = f64::from(i) / 11.0;
                let r = sin(pow(t, 0.8) * 3.05 + 0.05) * 0.36;
                let (swell, tip) = if i % 2 == 1 { (1.12, 1.0) } else { (0.8, 0.0) };
                [f64::max(0.01, r * swell), t, tip]
            }))
        }
        Debris::Clover => clover(),
    }
}

fn twig() -> Small {
    let mut twig = Small::default();
    let mut add = |points: &[V3], radii: &[f64], sides| {
        let rings: Vec<Ring> = points.iter().zip(radii).map(|(&at, &r)| Ring { at, r, wind: 0.0, tint: 0.0 }).collect();
        tube(&mut twig, &rings, sides, Skin { code: 0.0, grain: 0.1, phase: 0.0 }, even);
    };
    let fork = v3(-0.2, 0.035, 0.035);
    add(&[v3(-0.5, 0.02, 0.0), fork, v3(0.12, 0.03, -0.02), v3(0.5, 0.045, 0.05)], &[0.016, 0.014, 0.011, 0.004], 5);
    add(&[fork, v3(-0.02, 0.07, 0.14), v3(0.1, 0.08, 0.24)], &[0.009, 0.007, 0.003], 4);
    twig
}

/// Turns a profile about the vertical axis. Each point of it is a radius, a height and a colour.
fn lathe(profile: &[[f64; 3]]) -> Small {
    const SIDES: u16 = 7;
    let mut shape = Small::default();
    for (i, &[r, y, c]) in profile.iter().enumerate() {
        let (below, above) = (profile[i.saturating_sub(1)], profile[(i + 1).min(profile.len() - 1)]);
        let (dx, dy) = (above[0] - below[0], above[1] - below[1]);
        let length = hypot([dx, dy]);
        for j in 0..=SIDES {
            let a = f64::from(j) / f64::from(SIDES) * TURN;
            let normal = v3(cos(a) * dy / length, -dx / length, sin(a) * dy / length);
            shape.add_lit(v3(cos(a) * r, y, sin(a) * r), normal, c);
        }
    }
    shape.join(0, SIDES, profile.len() as u16 - 1);
    shape
}

/// Clover or wood sorrel: three folded hearts on a stem.
fn clover() -> Small {
    let mut clover = Small::default();
    for (x, y, c) in [(-0.02, 0.0, 0.0), (0.02, 0.0, 0.0), (-0.015, 1.0, 0.3), (0.015, 1.0, 0.3)] {
        clover.add_lit(v3(x, y, 0.0), v3(0.0, 0.3, 1.0), c);
    }
    clover.i.extend([0, 1, 2, 1, 3, 2]);
    for k in 0..3 {
        let a = f64::from(k) * 2.0944 + 0.3;
        let (out, side) = (v3(cos(a), 0.0, sin(a)), v3(-sin(a), 0.0, cos(a)));
        let first = clover.next();
        // foot and notch on the fold, then the left lobe and the right one
        let corners = [
            [0.02, 0.0, 0.0, 0.0, 0.35],
            [0.4, 0.0, -0.05, 0.0, 0.55],
            [0.32, 0.27, 0.07, -0.5, 1.0],
            [0.52, 0.2, 0.03, -0.4, 1.0],
            [0.32, -0.27, 0.07, 0.5, 1.0],
            [0.52, -0.2, 0.03, 0.4, 1.0],
        ];
        for [along, across, up, lean, c] in corners {
            let at = out * along + side * across + v3(0.0, 1.0 + up, 0.0);
            clover.add_lit(at, side * lean + v3(0.0, 1.0, 0.0), c);
        }
        clover.i.extend([0, 1, 2, 2, 1, 3, 0, 4, 1, 4, 5, 1].map(|corner| first + corner));
    }
    clover
}

/// A ball of 80 flat triangles, dented by noise.
fn stone() -> Small {
    let noise = Noise::new(9);
    let mut stone = Small::default();
    for [x, y, z] in ball() {
        let s = 1.0 + noise.fbm(x * 1.2 + 3.0, y * 1.2 + z, 3) * 0.45;
        stone.i.push(stone.next());
        stone.add_lit(v3(x * s, y * s * 0.62, z * s * 0.8), v3(x, y * 1.5, z), 0.0);
    }
    stone
}

/// An icosahedron with every face cut in four and all corners pushed out to a distance of 1: three corners for each
/// face.
fn ball() -> Vec<[f64; 3]> {
    const FACES: [[usize; 3]; 20] = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    let t = f64::midpoint(1.0, 5f64.sqrt());
    let corners = [
        v3(-1.0, t, 0.0),
        v3(1.0, t, 0.0),
        v3(-1.0, -t, 0.0),
        v3(1.0, -t, 0.0),
        v3(0.0, -1.0, t),
        v3(0.0, 1.0, t),
        v3(0.0, -1.0, -t),
        v3(0.0, 1.0, -t),
        v3(t, 0.0, -1.0),
        v3(t, 0.0, 1.0),
        v3(-t, 0.0, -1.0),
        v3(-t, 0.0, 1.0),
    ];
    let cut = |face: [usize; 3]| {
        let [a, b, c] = face.map(|corner| corners[corner]);
        let (ab, bc, ca) = (a.towards(b, 0.5), b.towards(c, 0.5), a.towards(c, 0.5));
        [[ab, ca, a], [ab, bc, ca], [b, bc, ab], [bc, c, ca]]
    };
    FACES.into_iter().flat_map(cut).flatten().map(|corner| corner.unit().to_f32().map(f64::from)).collect()
}

/// A flat grid from 0 to 1 in x and z, with so many cells along each.
pub fn grid(columns: u16, rows: u16) -> Small {
    let mut grid = Small::default();
    for row in 0..=rows {
        for column in 0..=columns {
            grid.add(v3(f64::from(column) / f64::from(columns), 0.0, f64::from(row) / f64::from(rows)));
        }
    }
    grid.join(0, columns, rows);
    grid
}

/// A square of ground from 0 to 1 in x and z, with a skirt of corners around it that are marked by y = 1. The shader
/// lets them hang down, to hide the cracks between levels of detail. Each `level` has half as many corners as the one
/// before.
pub fn ground_chunk(level: usize) -> Small {
    let cells = 64 >> level;
    let mut chunk = Small::default();
    for j in -1..=cells + 1 {
        for i in -1..=cells + 1 {
            let skirt = [i, j].iter().any(|k| !(0..=cells).contains(k));
            let share = |k| clamp01(f64::from(k) / f64::from(cells));
            chunk.add(v3(share(i), skirt.into(), share(j)));
        }
    }
    let cells = cells as u16 + 2;
    chunk.join(0, cells, cells);
    chunk
}

/// Body, two wings and a tail.
pub fn bird() -> Small {
    Small {
        pos: vec![
            [0.0, 0.0, 0.32],
            [0.06, 0.0, 0.0],
            [0.0, 0.0, -0.3],
            [-0.06, 0.0, 0.0],
            [0.0, 0.0, 0.12],
            [0.0, 0.0, -0.12],
            [0.42, 0.0, -0.02],
            [0.85, 0.0, -0.2],
            [0.0, 0.0, 0.12],
            [0.0, 0.0, -0.12],
            [-0.42, 0.0, -0.02],
            [-0.85, 0.0, -0.2],
            [0.1, 0.0, -0.48],
            [-0.1, 0.0, -0.48],
        ],
        i: vec![0, 1, 2, 0, 2, 3, 4, 6, 5, 6, 7, 5, 8, 9, 10, 10, 9, 11, 2, 12, 13],
        ..Small::default()
    }
}
