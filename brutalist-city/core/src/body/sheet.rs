//! Nets given point by point, for bags and other made things. Which way they face follows from their shape.

use super::hold::Hold;
use super::net::{Draft, Point};
use super::paint::Paint;
use crate::math::{PI, TAU, Vec2, Vec3, sat, unit, v2, v3};

/// How a net is made of rows of points. Start from `Sheet::new`.
#[derive(Clone, Copy)]
pub struct Sheet<'a> {
    pub paint: Paint,
    pub hold: &'a dyn Fn(Vec3) -> Hold,
    /// Whether the last point of a row is joined to the first.
    pub ring: bool,
    pub outside: Outside<'a>,
    /// How open to the light a point is.
    pub open: Option<&'a dyn Fn(Vec3) -> f64>,
    /// Where a point is on the pattern. Otherwise the pattern is stretched over the whole sheet.
    pub uv: Option<&'a dyn Fn(Vec3) -> [f64; 2]>,
    /// See [`Point::bend`], for each row.
    pub bend: &'a [f64],
}

/// Which side of a sheet is seen.
#[derive(Clone, Copy)]
pub enum Outside<'a> {
    /// The one away from its middle.
    Round,
    /// The one that looks this way.
    Toward(Vec3),
    /// The one away from a place inside, which is different for every point.
    AwayFrom(&'a dyn Fn(Vec3) -> Vec3),
}

impl<'a> Sheet<'a> {
    pub fn new(paint: Paint, hold: &'a dyn Fn(Vec3) -> Hold) -> Self {
        Self { paint, hold, ring: false, outside: Outside::Round, open: None, uv: None, bend: &[] }
    }

    pub fn draw(&self, draft: &mut Draft, rows: &[Vec<Vec3>]) {
        let across = rows[0].len();
        let middle = rows.iter().flatten().sum::<Vec3>() / (rows.len() * across) as f64;
        let first = draft.next();
        for (i, row) in rows.iter().enumerate() {
            for (j, &at) in row.iter().enumerate() {
                let stretched = || [j as f64 / (across - 1) as f64, i as f64 / (rows.len() - 1) as f64];
                let point = Point {
                    at,
                    normal: self.normal(rows, i, j, middle),
                    open: self.open.map_or(1., |open| open(at)),
                    uv: self.uv.map_or_else(stretched, |uv| uv(at)),
                    hold: (self.hold)(at),
                    bend: self.bend.get(i).copied().unwrap_or(0.),
                };
                draft.point(&point, self.paint);
            }
        }
        draft.weave(first, rows.len(), across, self.ring);
    }

    /// Which way the sheet faces at a point, judging by the points around it.
    fn normal(&self, rows: &[Vec<Vec3>], i: usize, j: usize, middle: Vec3) -> Vec3 {
        let (row, last) = (&rows[i], rows[i].len() - 1);
        let (left, right) = if self.ring {
            (row[if j == 0 { last } else { j - 1 }], row[if j == last { 0 } else { j + 1 }])
        } else {
            (row[j.saturating_sub(1)], row[(j + 1).min(last)])
        };
        let (above, below) = (rows[i.saturating_sub(1)][j], rows[(i + 1).min(rows.len() - 1)][j]);
        let at = row[j];
        let across = (right - left).cross(below - above);
        let normal = unit(if across.length() < 1e-9 { at - middle } else { across });
        let outside = match self.outside {
            Outside::Round => at - middle,
            Outside::Toward(way) => way,
            Outside::AwayFrom(inside) => at - inside(at),
        };
        if normal.dot(outside) < 0. { -normal } else { normal }
    }
}

/// A point on the middle line of a rod, and how thick the rod is there.
pub type Bead = (Vec3, f64);

/// A round stick along a line of points. `around`: how many corners it has. `bend`: as in [`Sheet`].
pub fn rod(draft: &mut Draft, line: &[Bead], around: usize, paint: Paint, hold: &dyn Fn(Vec3) -> Hold, bend: &[f64]) {
    let last = line.len() - 1;
    // one side of the rod, carried on from bead to bead so that it is not twisted
    let mut side = None;
    let ring = |(i, &(at, radius)): (usize, &Bead)| {
        let way = unit(line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0);
        let old = side.unwrap_or(if way.y.abs() > 0.8 { Vec3::X } else { Vec3::Y });
        let u = unit(old - way * old.dot(way));
        side = Some(u);
        let v = way.cross(u);
        let corner = |j| {
            let turn = Vec2::from_angle(j as f64 / around as f64 * TAU);
            at + (u * turn.x + v * turn.y) * radius
        };
        (0..around).map(corner).collect()
    };
    let rows: Vec<Vec<Vec3>> = line.iter().enumerate().map(ring).collect();
    let inside = |p| nearest(line, p);
    Sheet { ring: true, outside: Outside::AwayFrom(&inside), bend, ..Sheet::new(paint, hold) }.draw(draft, &rows);
}

/// The point on a line that is nearest to `p`.
fn nearest(line: &[Bead], p: Vec3) -> Vec3 {
    let on = |w: &[Bead]| {
        let (from, way) = (w[0].0, w[1].0 - w[0].0);
        from + way * sat((p - from).dot(way) / way.length_squared())
    };
    line.windows(2).map(on).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p))).unwrap_or(line[0].0)
}

/// A box with soft corners. `soft`: how much of them is rounded off.
pub fn block(draft: &mut Draft, from: Vec3, to: Vec3, soft: f64, paint: Paint, hold: &dyn Fn(Vec3) -> Hold) {
    let (middle, half) = ((from + to) / 2., (to - from) / 2.);
    let edge = soft * 0.6;
    // four corners of three points each. `smaller`: how much closer to the middle they are
    let ring = |y: f64, smaller: f64| -> Vec<Vec3> {
        let point = |j: usize| {
            let (corner, step) = (j / 3, j % 3);
            let turn = Vec2::from_angle((corner as f64 + step as f64 / 2.) * PI / 2.);
            let side = [v2(1., 1.), v2(-1., 1.), v2(-1., -1.), v2(1., -1.)][corner];
            let out = side * (v2(half.x, half.z) - soft) + turn * (soft - smaller);
            v3(middle.x + out.x, y, middle.z + out.y)
        };
        (0..12).map(point).collect()
    };
    let center = |y: f64| vec![v3(middle.x, y, middle.z); 12];
    let rows = [
        center(from.y),
        ring(from.y, edge),
        ring(from.y + edge, 0.),
        ring(to.y - edge, 0.),
        ring(to.y, edge),
        center(to.y),
    ];
    let size = to - from;
    let uv = |p: Vec3| [(p.x - from.x) / size.x + (p.z - from.z), (p.y - from.y) / size.y];
    Sheet { ring: true, uv: Some(&uv), ..Sheet::new(paint, hold) }.draw(draft, &rows);
}

/// A flat band along a line of points, each with the direction that faces away from the body.
pub fn belt(
    draft: &mut Draft,
    line: &[(Vec3, Vec3)],
    wide: f64,
    thick: f64,
    paint: Paint,
    hold: &dyn Fn(Vec3) -> Hold,
) {
    let last = line.len() - 1;
    let row = |(i, &(at, face)): (usize, &(Vec3, Vec3))| {
        let way = unit(line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0);
        let side = unit(way.cross(face));
        let out = unit(side.cross(way));
        let edge = |[a, b]: [f64; 2]| at + side * wide * a + out * thick * b;
        [[-1., 0.], [-0.86, 1.], [0.86, 1.], [1., 0.]].map(edge).to_vec()
    };
    let rows: Vec<Vec<Vec3>> = line.iter().enumerate().map(row).collect();
    // a place a little beneath the nearest point of the line
    let inside = |p: Vec3| {
        let nearest = line.iter().min_by(|a, b| a.0.distance(p).total_cmp(&b.0.distance(p)));
        nearest.map_or(p, |&(at, face)| at - unit(face) * 0.02)
    };
    Sheet { outside: Outside::AwayFrom(&inside), ..Sheet::new(paint, hold) }.draw(draft, &rows);
}
