//! Tools for modeling small things by hand: smooth sheets, stacked rings, bars, boxes, cushions, disks.
//! x runs to the left, y up, z ahead, in meters.

use crate::builder::{Builder, Chunk, M, Vertex, byte};
use crate::math::{PI, TAU, Vec3, round, unit, v3};

/// How finely a thing is modeled: for close by, for further off, for far away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Fine,
    Medium,
    Coarse,
}

impl Detail {
    pub const ALL: [Detail; 3] = [Detail::Fine, Detail::Medium, Detail::Coarse];

    /// Its own entry of a list with one for each.
    pub fn of<T: Copy>(self, each: [T; 3]) -> T {
        each[self as usize]
    }
}

/// How a part moves by itself while the thing goes on. The shaders know these by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Motion {
    /// A wheel that also steers.
    Steers = 1,
    Rolls = 2,
    Pedals = 4,
    /// One leaf of a door that folds open. The height of its hub tells which: 0.2 for the one at the back, 0.6 in front.
    Folds = 5,
}

/// What moves, and round which point.
#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub motion: Motion,
    pub hub: Vec3,
}

impl Joint {
    /// The hub as it goes to the graphics card, in steps of 1, 0.5 and 5 cm.
    fn packed(&self) -> [u8; 3] {
        let Vec3 { x, y, z } = self.hub;
        [(x + 1.28) * 100., y * 200., (z + 6.4) * 20.].map(|v| byte(round(v)))
    }
}

/// What a surface is made of, and what moves it.
#[derive(Clone, Copy, Debug)]
pub struct Finish {
    pub mat: M,
    /// Which of the things made of this material it is. The shader paints each in its own way: see props/finish.rs.
    pub part: u8,
    /// Width and height for the pattern, in meters. Some parts keep other measures here.
    pub size: [f64; 2],
    /// How open to the light each corner of a face is, 0 to 1.
    pub open: [f64; 4],
    /// How far the wind moves each corner of a face, 0 to 1.
    pub sway: [f64; 4],
    pub joint: Option<Joint>,
    /// Glass that one looks through. It comes last in a model, so that it can be drawn by itself once everything behind it
    /// is lit.
    pub clear: bool,
}

impl Finish {
    pub const fn new(mat: M, part: u8) -> Self {
        Self { mat, part, size: [1.; 2], open: [1.; 4], sway: [0.; 4], joint: None, clear: false }
    }

    pub const fn size(self, width: f64, height: f64) -> Self {
        Self { size: [width, height], ..self }
    }

    pub const fn joint(self, joint: Joint) -> Self {
        Self { joint: Some(joint), ..self }
    }
}

/// Points in rows and columns.
#[derive(Clone, Debug)]
pub struct Grid {
    columns: usize,
    points: Vec<Vec3>,
}

/// A grid with a point for each row and each column.
pub fn grid<R, C>(rows: R, columns: C, point: impl Fn(R::Item, C::Item) -> Vec3) -> Grid
where
    R: IntoIterator<Item: Copy>,
    C: IntoIterator + Clone,
{
    let mut points = Vec::new();
    for row in rows {
        points.extend(columns.clone().into_iter().map(|column| point(row, column)));
    }
    Grid { columns: columns.into_iter().count(), points }
}

impl Grid {
    pub fn rows(&self) -> usize {
        self.points.len() / self.columns
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    pub fn at(&self, row: usize, column: usize) -> Vec3 {
        self.points[row * self.columns + column]
    }

    /// Which way the surface faces at a point, on one side or the other, going by the points around it. Nothing if they lie
    /// in one line.
    fn slope(&self, row: usize, column: usize, closed: bool) -> Option<Vec3> {
        let last = self.columns - 1;
        let (left, right) = if closed {
            ((column + last) % self.columns, (column + 1) % self.columns)
        } else {
            (column.saturating_sub(1), (column + 1).min(last))
        };
        let across = self.at(row, right) - self.at(row, left);
        let along = self.at((row + 1).min(self.rows() - 1), column) - self.at(row.saturating_sub(1), column);
        let slope = across.cross(along);
        (slope.length() >= 1e-7).then(|| unit(slope))
    }
}

/// Which side of a sheet is seen.
#[derive(Clone, Copy, Debug)]
pub enum Front {
    /// The side away from a point.
    AwayFrom(Vec3),
    /// The side towards a direction.
    Towards(Vec3),
    /// The same, but each point goes by itself: for sheets with folds, where most of the points can be wrong about the rest.
    EachTowards(Vec3),
    /// The side from which columns run to the right and rows upwards.
    AsLaid,
}

impl Front {
    /// Roughly the way out of the surface at a point.
    fn out(self, p: Vec3) -> Vec3 {
        match self {
            Front::AwayFrom(from) => p - from,
            Front::Towards(way) | Front::EachTowards(way) => way,
            Front::AsLaid => Vec3::Y,
        }
    }
}

/// Where the points of a sheet lie on its pattern.
#[derive(Clone, Copy)]
pub enum Uv<'a> {
    /// Meters along two of the axes, as on something seen from the side, from the front, or from above.
    Zy,
    Xy,
    Zx,
    Xz,
    /// 0 to 1 across the whole sheet, by columns and rows.
    Whole,
    /// 0 to 1 between two places along x and two along y.
    Within {
        x: [f64; 2],
        y: [f64; 2],
    },
    /// All in one point, for a surface without a pattern.
    Plain,
    /// By point, row and column.
    By(&'a dyn Fn(Vec3, usize, usize) -> [f64; 2]),
}

impl Uv<'_> {
    fn at(&self, p: Vec3, row: usize, column: usize, grid: &Grid) -> [f64; 2] {
        let share = |i: usize, n: usize| i as f64 / (n - 1) as f64;
        let between = |v: f64, [a, b]: [f64; 2]| (v - a) / (b - a);
        match *self {
            Uv::Zy => [p.z, p.y],
            Uv::Xy => [p.x, p.y],
            Uv::Zx => [p.z, p.x],
            Uv::Xz => [p.x, p.z],
            Uv::Whole => [share(column, grid.columns()), share(row, grid.rows())],
            Uv::Within { x, y } => [between(p.x, x), between(p.y, y)],
            Uv::Plain => [0.; 2],
            Uv::By(place) => place(p, row, column),
        }
    }
}

/// How points become a surface. Start from [`away_from`], [`towards`] or [`AS_LAID`].
#[derive(Clone, Copy)]
pub struct Sheet<'a> {
    pub front: Front,
    /// Whether the last column joins the first.
    pub closed: bool,
    pub uv: Uv<'a>,
    /// What the cell at a row and a column is made of, if they are not all the same. None leaves a hole.
    pub cells: Option<&'a dyn Fn(usize, usize) -> Option<M>>,
    /// Which way the surface faces at a row and a column, if it goes by more than the points of this sheet.
    pub normals: Option<&'a dyn Fn(usize, usize) -> Vec3>,
}

pub const AS_LAID: Sheet<'static> =
    Sheet { front: Front::AsLaid, closed: false, uv: Uv::Zy, cells: None, normals: None };

pub const fn away_from(point: Vec3) -> Sheet<'static> {
    Sheet { front: Front::AwayFrom(point), ..AS_LAID }
}

pub const fn towards(way: Vec3) -> Sheet<'static> {
    Sheet { front: Front::Towards(way), ..AS_LAID }
}

/// A cushion: a box with its edges rounded over. Its width runs along x, but it may lean.
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub middle: Vec3,
    /// Half its width, height and depth.
    pub half: [f64; 3],
    /// Radius of the edges.
    pub edge: f64,
    /// Which way its height runs.
    pub up: Vec3,
    /// How many faces go round each of the upright edges.
    pub steps: usize,
}

impl Pad {
    pub fn new(middle: Vec3, half: [f64; 3], edge: f64) -> Self {
        Self { middle, half, edge, up: Vec3::Y, steps: 2 }
    }
}

/// A point of a pipe, with its radius there.
pub fn thick(at: Vec3, radius: f64) -> [f64; 4] {
    [at.x, at.y, at.z, radius]
}

/// The cosine and the sine at a share of the way round a circle.
fn round_by(share: f64) -> [f64; 2] {
    let (sin, cos) = (share * TAU).sin_cos();
    [cos, sin]
}

/// A small thing at work.
#[derive(Default)]
pub struct Kit {
    builder: Builder,
    panes: Vec<Vertex>,
}

impl Kit {
    pub fn new() -> Self {
        Self::default()
    }

    /// The finished mesh, and how many corners come before the panes of clear glass.
    pub fn done(self) -> (Chunk, u32) {
        let Self { mut builder, mut panes } = self;
        let clear = builder.verts.len() as u32;
        builder.verts.append(&mut panes);
        (builder.done(), clear)
    }

    /// The one shape that everything is made of: where its corners are, which way the surface faces there, and where they
    /// lie on the pattern.
    pub fn quad(&mut self, at: [Vec3; 4], facing: [Vec3; 4], uv: [[f64; 2]; 4], finish: Finish) {
        let [flags, light @ ..] = finish.joint.map_or([0; 3], |joint| joint.packed());
        let corner = |k: usize| Vertex {
            pos: at[k].as_vec3().into(),
            normal: facing[k].to_array().map(|n| round(n * 127.) as i8),
            open: byte(127. * finish.open[k]),
            uv: uv[k].map(|v| v as f32),
            size: finish.size.map(|v| v as f32),
            mat: finish.mat as u8,
            seed: finish.part,
            run: byte(255. * finish.sway[k]),
            tone: 128,
            hang: finish.joint.map_or(0, |joint| joint.motion as u8),
            flags,
            light,
        };
        let list = if finish.clear { &mut self.panes } else { &mut self.builder.verts };
        list.extend([0, 1, 2, 3].map(corner));
    }

    /// Joins points to a surface that is shaded smooth.
    pub fn sheet(&mut self, grid: &Grid, finish: Finish, o: Sheet) {
        let (rows, columns) = (grid.rows(), grid.columns());
        let slopes: Vec<_> = (0..rows * columns).map(|i| grid.slope(i / columns, i % columns, o.closed)).collect();
        let votes = slopes.iter().zip(&grid.points).filter_map(|(slope, &p)| Some((*slope)?.dot(o.front.out(p))));
        let turned = !matches!(o.front, Front::AsLaid) && votes.sum::<f64>() < 0.;
        let facing = |row: usize, column: usize| {
            if let Some(normals) = o.normals {
                return normals(row, column);
            }
            let i = row * columns + column % columns;
            let out = o.front.out(grid.points[i]);
            let Some(slope) = slopes[i] else { return unit(out) };
            let away = if let Front::EachTowards(_) = o.front { slope.dot(out) < 0. } else { turned };
            if away { -slope } else { slope }
        };
        for row in 0..rows - 1 {
            for column in 0..if o.closed { columns } else { columns - 1 } {
                let Some(mat) = o.cells.map_or(Some(finish.mat), |cells| cells(row, column)) else { continue };
                let (left, right) = if turned { (column + 1, column) } else { (column, column + 1) };
                let corners = [(row, left), (row, right), (row + 1, right), (row + 1, left)];
                let at = corners.map(|(i, j)| grid.at(i, j % columns));
                let uv = corners.map(|(i, j)| o.uv.at(grid.at(i, j % columns), i, j, grid));
                self.quad(at, corners.map(|(i, j)| facing(i, j)), uv, Finish { mat, ..finish });
            }
        }
    }

    /// Level rings round the y axis, each with its height and radius, stacked into a body. It faces away from the point on
    /// the axis at the height `middle`.
    pub fn rings(&mut self, rings: &[[f64; 2]], sides: usize, middle: f64, finish: Finish) {
        let body = grid(rings, 0..sides, |&[y, radius], i| {
            let [cos, sin] = round_by(i as f64 / sides as f64);
            v3(cos * radius, y, -sin * radius)
        });
        let girth = TAU * rings[0][1];
        let uv = |p: Vec3, _, column| [column as f64 / sides as f64 * girth, p.y];
        self.sheet(&body, finish, Sheet { closed: true, uv: Uv::By(&uv), ..away_from(v3(0., middle, 0.)) });
    }

    /// A round bar through points, each given as x, y, z and radius.
    pub fn pipe(&mut self, points: &[[f64; 4]], sides: usize, finish: Finish) {
        let at = |i: usize| Vec3::from_slice(&points[i][..3]);
        let last = points.len() - 1;
        let steep = |way: Vec3| way.y.abs() > 0.8;
        let way = |i: usize| unit(at((i + 1).min(last)) - at(i.saturating_sub(1)));
        // two directions across the bar, carried along it so that it does not twist, and its length so far
        let mut across = if steep(way(0)) { Vec3::X } else { Vec3::Y };
        let mut run = 0.;
        let mut frames = Vec::new();
        for i in 0..=last {
            let way = way(i);
            across = unit(across - way * across.dot(way));
            run += if i > 0 { (at(i) - at(i - 1)).length() } else { 0. };
            frames.push((across, way.cross(across), run));
        }
        let bar = grid(0..=last, 0..sides, |i, j| {
            let (u, v, _) = frames[i];
            let [cos, sin] = round_by(j as f64 / sides as f64);
            at(i) + (u * cos + v * sin) * points[i][3]
        });
        let uv = |_, i: usize, j: usize| [j as f64 / sides as f64 * TAU * points[i][3], frames[i].2];
        self.sheet(&bar, finish, Sheet { closed: true, uv: Uv::By(&uv), ..AS_LAID });
    }

    /// A box between two corners, without a bottom.
    pub fn open_slab(&mut self, [x0, y0, z0]: [f64; 3], [x1, y1, z1]: [f64; 3], finish: Finish) {
        let mut face = |corners: [[f64; 3]; 4], facing: Vec3, [u, v]: [usize; 2]| {
            self.quad(corners.map(Vec3::from), [facing; 4], corners.map(|p| [p[u], p[v]]), finish);
        };
        const X: usize = 0;
        const Y: usize = 1;
        const Z: usize = 2;
        face([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], Vec3::Z, [X, Y]);
        face([[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]], -Vec3::Z, [X, Y]);
        face([[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]], Vec3::X, [Z, Y]);
        face([[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], -Vec3::X, [Z, Y]);
        face([[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]], Vec3::Y, [X, Z]);
    }

    /// A box between two corners.
    pub fn slab(&mut self, from: [f64; 3], to: [f64; 3], finish: Finish) {
        self.open_slab(from, to, finish);
        let ([x0, y, z0], [x1, _, z1]) = (from, to);
        let corners = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
        self.quad(corners.map(|[x, z]| v3(x, y, z)), [-Vec3::Y; 4], corners, finish);
    }

    pub fn pad(&mut self, pad: Pad, finish: Finish) {
        let Pad { middle, half: [w, h, d], edge, up, steps } = pad;
        let ahead = Vec3::X.cross(up);
        let place = |x: f64, y: f64, z: f64| middle + Vec3::X * x + up * y + ahead * z;
        // once round the upright edges, as seen from above: a point, and which way the edge faces there
        let around: Vec<_> = (0..4)
            .flat_map(|quarter| (0..=steps).map(move |i| (quarter, i as f64 / steps as f64)))
            .map(|(quarter, share)| {
                let (sin, cos) = ((f64::from(quarter) + share) * PI / 2.).sin_cos();
                let x = if quarter == 0 || quarter == 3 { w - edge } else { edge - w };
                let z = if quarter < 2 { d - edge } else { edge - d };
                let out = v3(cos, 0., sin);
                (v3(x, 0., z) + out * edge, out)
            })
            .collect();
        // height, and how much of the radius of the edges is rolled in there
        let levels =
            [(-h, 1.), (-h + edge * 0.3, 0.3), (-h + edge, 0.), (h - edge, 0.), (h - edge * 0.3, 0.3), (h, 1.)];
        let side = grid(levels, &around, |(y, rolled), &(rim, out)| {
            let p = rim - out * edge * rolled;
            place(p.x, y, p.z)
        });
        let uv = |p: Vec3, _, _| {
            let p = p - middle;
            let (x, z) = (p.x, p.dot(ahead));
            [if x.abs() / w > z.abs() / d { z } else { x }, p.dot(up)]
        };
        self.sheet(&side, finish, Sheet { closed: true, uv: Uv::By(&uv), ..away_from(middle) });
        for end in [1., -1.] {
            let cap =
                grid([1., 0.33, -0.33, -1.], [1., 0., -1.], |z, x| place(x * (w - edge), end * h, z * (d - edge)));
            let uv = |p: Vec3, _, _| [p.x - middle.x, (p - middle).dot(ahead)];
            self.sheet(&cap, finish, Sheet { uv: Uv::By(&uv), ..towards(up * end) });
        }
    }

    /// A flat round face.
    pub fn disk(&mut self, middle: Vec3, radius: f64, sides: usize, facing: Vec3, finish: Finish) {
        let across = if facing.y.abs() > 0.9 { Vec3::X } else { unit(Vec3::Y.cross(facing)) };
        let up = facing.cross(across);
        for i in (1..sides - 1).step_by(2) {
            let corners = [0, i, i + 1, (i + 2).min(sides - 1)].map(|k| round_by(k as f64 / sides as f64));
            let at = corners.map(|[cos, sin]| middle + (across * cos + up * sin) * radius);
            self.quad(at, [facing; 4], corners, finish);
        }
    }
}
