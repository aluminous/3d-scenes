//! Every wall, floor and roof of the city, to measure how close the eye, or whatever flies, comes to them.
use unfinished_city_core::{grove::*, math::*, plan::P};

type Face = [V3; 4];

pub struct Walls {
    groups: Vec<([V3; 2], Vec<Face>)>,
    /// The box around all of them.
    all: [V3; 2],
}
/// The least or greatest of some corners, along each axis.
fn ends<'a>(corners: impl Iterator<Item = &'a V3> + Clone, end: fn(f64, f64) -> f64) -> V3 {
    [0, 1, 2].map(|x| corners.clone().map(|q| q[x]).reduce(end).unwrap())
}
impl Walls {
    pub fn new(table: &Table) -> Self {
        let Grove { nodes, first, each, .. } = &table.faces;
        let corner = |row: usize| -> V3 { std::array::from_fn(|x| f32::from_bits(table.rows[row][x]) as f64) };
        let group = |n: &Node| {
            let at = first + n.leaf as usize * each;
            let face = |i: usize| -> Face { std::array::from_fn(|k| corner(at + i * 8 + k * 2)) };
            // whatever a group lacks at its end is all zeros
            let faces = (0..MANY).map(face).filter(|f| f.iter().any(|p| *p != [0.0; 3])).collect();
            ([n.lo, n.hi].map(|v| v.map(|x| x as f64)), faces)
        };
        Self::of(nodes.iter().filter(|n| n.leaf >= 0).map(group).collect())
    }
    fn of(groups: Vec<([V3; 2], Vec<Face>)>) -> Self {
        let all = [ends(groups.iter().map(|g| &g.0[0]), f64::min), ends(groups.iter().map(|g| &g.0[1]), f64::max)];
        Walls { groups, all }
    }
    /// The same with a few more faces.
    #[allow(dead_code)] // only some tests need it
    pub fn and(mut self, faces: impl Iterator<Item = Face>) -> Self {
        self.groups.extend(faces.map(|f| ([ends(f.iter(), f64::min), ends(f.iter(), f64::max)], vec![f])));
        Self::of(self.groups)
    }
    /// All faces that may be closer than `reach` metres, as seen from there.
    pub fn around(&self, eye: V3, reach: f64) -> Vec<Face> {
        let mut found = vec![];
        for copy in 0..9 {
            let p = [wrap(eye[0], P) + (copy / 3 - 1) as f64 * P, eye[1], wrap(eye[2], P) + (copy % 3 - 1) as f64 * P];
            let near = |lo: V3, hi: V3| hypot([0, 1, 2].map(|x| (lo[x] - p[x]).max(p[x] - hi[x]).max(0.0))) < reach;
            if !near(self.all[0], self.all[1]) {
                continue;
            }
            for (_, faces) in self.groups.iter().filter(|([lo, hi], _)| near(*lo, *hi)) {
                let close = |f: &&Face| near(ends(f.iter(), f64::min), ends(f.iter(), f64::max));
                found.extend(faces.iter().filter(close).map(|f| f.map(|q| sub(q, p))));
            }
        }
        found
    }
}

/// Metres from a point to the nearest of these faces.
pub fn nearest(faces: &[Face], p: V3) -> f64 {
    faces.iter().map(|[a, b, c, d]| to_triangle(p, [*a, *b, *c]).min(to_triangle(p, [*a, *c, *d]))).fold(f64::INFINITY, f64::min)
}
fn to_triangle(p: V3, t: [V3; 3]) -> f64 {
    let sides = [0, 1, 2].map(|i| [t[i], t[(i + 1) % 3]]);
    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let twice = hypot(n);
    if twice > 1e-9 && sides.iter().all(|[a, b]| dot(cross(n, sub(*b, *a)), sub(p, *a)) >= 0.0) {
        return dot(sub(p, t[0]), n).abs() / twice;
    }
    sides.iter().map(|[a, b]| to_side(p, *a, *b)).fold(f64::INFINITY, f64::min)
}
fn to_side(p: V3, a: V3, b: V3) -> f64 {
    let d = sub(b, a);
    dist(p, mad(a, d, clamp(dot(sub(p, a), d) / dot(d, d).max(1e-12), 0.0, 1.0)))
}
