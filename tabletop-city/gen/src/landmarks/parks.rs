//! Parks, squares, and the green round other landmarks.

use super::Plot;
use crate::prelude::*;

/// Paths in a park: half their width, and what they are made of.
const HALF: f64 = 2.1;
const PATH: Mat = mat(layer::PAVERS, [206.0, 190.0, 158.0]).kind(kind::PATH).tone(246.0);

/// A small park.
pub fn pocket(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.pocket");
    park_ground(city, cx, plot.p, 1.0, &[]);
}

/// A park with a lake and a pavilion.
pub fn park(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.park");
    let (c, o) = (plot.c, obb(plot.p));
    let rx = o.w.min(o.d) * 0.24;
    let rz = rx * 0.72;
    let mid = [c[0] + o.u[0] * o.w * 0.12, c[1] + o.u[1] * o.w * 0.12];
    park_ground(city, cx, plot.p, 1.15, &[[mid[0], mid[1], rx * 1.12, rz * 1.12]]);

    // the shore bends in and out; k makes it wider
    let shore = |k: f64| -> Vec<P2> {
        let point = |i: usize| {
            let a = i as f64 / 40.0 * TAU;
            let r = k * (1.0 + 0.13 * sin(2.0 * a + 1.0) + 0.07 * sin(3.0 * a));
            [mid[0] + cos(a) * rx * r, mid[1] + sin(a) * rz * r]
        };
        (0..40).map(point).collect()
    };
    let yo = city.g.yo;
    city.g.cap(&shore(1.07), 0.5, &city.mats.walk.tint([206.0, 192.0, 160.0]));
    city.ponds.push(Pool { p: shore(1.0), y: None });
    let round = shore(1.034).into_iter().map(|q| up(q, 0.56 + yo)).collect();
    city.walk(round, clamp(rx * 0.021 - 0.35, 0.05, 0.7), WalkKind::Park, true);
    city.lakes.push(Pool { p: shore(1.085), y: Some(0.5 + yo) });

    pavilion(&mut city.b, [c[0] - o.u[0] * o.w * 0.26, c[1] - o.u[1] * o.w * 0.26]);
    if !city.views.contains_key("park") {
        city.view("park", "Park and lake", up(c, 5.0), 0.5, 0.62, 430.0);
    }
}
/// A roof on eight posts.
fn pavilion(b: &mut Builder, c: P2) {
    b.at(c[0], c[1]);
    b.prism(&ngon(c, 7.0, 7.0, 8), 0.4, 1.2, &mat(layer::STONE, pal::STONE[0]));
    for i in 0..8 {
        let a = i as f64 / 8.0 * TAU;
        let foot = [c[0] + cos(a) * 5.6, c[1] + sin(a) * 5.6];
        b.beam(up(foot, 1.2), up(foot, 5.6), 0.5, &metal([236.0, 236.0, 230.0], 246.0));
    }
    let roof = mat(layer::SEAM, pal::COPPER[0]).tone(250.0);
    b.lathe(c, &[[6.8, 5.5], [6.8, 6.0], [0.1, 10.0]], 8, &roof);
}

/// A paved square with a fountain and a ring of trees.
pub fn square(city: &mut City, _cx: &Ctx, plot: &Plot) {
    step!("L_.square");
    let c = plot.c;
    let paving = city.mats.walk.tint([204.0, 190.0, 166.0]).tone(248.0);
    city.g.cap_any(&scale_poly(plot.p, 0.92), 0.45, &paving, 0.12);
    plaza(city, plot.p, c, 16.5, 0.45);

    let stone = mat(layer::STONE, pal::STONE[2]);
    city.b.prism(&ngon(c, 13.0, 13.0, 28), 0.4, 1.4, &stone);
    city.ponds.push(Pool { p: ngon(c, 11.8, 11.8, 28), y: Some(1.5) });
    let fountain = [[4.0, 1.4], [3.4, 2.4], [1.0, 3.0], [0.8, 5.0], [3.0, 5.6], [0.6, 6.0], [0.5, 8.0], [0.05, 9.4]];
    city.b.lathe(c, &fountain, 16, &stone);

    let r = fit_rect(plot.p);
    let f = Axes::new(c, r.u);
    let squarish = |v: f64| sign(v) * (v.abs() * 1.35).min(1.0);
    for i in 0..26 {
        let a = i as f64 / 26.0 * TAU;
        let q = f.at(squarish(cos(a)) * r.w * 0.42, squarish(sin(a)) * r.d * 0.42);
        let size = city.rng.range(0.7, 0.9);
        city.tree(q[0], q[1], size, BROADLEAF);
    }
}

/// An open square: people circle its middle at distance r and cross it from side to side.
pub fn plaza(city: &mut City, p: &[P2], c: P2, r: f64, y: f64) {
    step!("plaza");
    let y = y + city.g.yo;
    let round = ngon(c, r, r, 14).into_iter().map(|q| up(q, y)).collect();
    city.walk(round, 1.6, WalkKind::Plaza, true);
    for i in 0..6 {
        let a = (i as f64 + 0.4) / 6.0 * TAU;
        let u = [cos(a), sin(a)];
        let at = |d: f64| [c[0] + u[0] * d, c[1] + u[1] * d];
        let inside = |q: P2| inside_any(p, q[0], q[1]);
        let mut d = r;
        while d < 90.0 && inside(at(d + 2.0)) {
            d += 2.0;
        }
        if d > r + 4.0 {
            city.walk(vec![up(at(r - 1.0), y), up(at(d), y)], 1.5, WalkKind::Plaza, false);
        }
    }
}

/// Lawn, winding paths and trees; `holes` are ellipses without trees: x, z, rx, rz.
pub fn park_ground(city: &mut City, _cx: &Ctx, p: &[P2], dense: f64, holes: &[[f64; 4]]) {
    step!("parkGround");
    let q = scale_poly(p, 0.985);
    city.g.cap_any(&grow(&tidy(p, 1.5), -3.5), 0.46, &city.mats.grass, 0.12);
    let frame = Rect { c: centroid(&q), ..obb(&q) };
    let paths = park_paths(city, p, &q, &frame);
    if !paths.is_empty() {
        pave_slivers(&mut city.g, &paths, HALF, 0.532, &PATH);
        city.g.at(frame.c[0], frame.c[1]);
    }
    park_trees(city, &q, &frame, dense, holes, &paths);
}
/// Paths that wind from the middle of one side to the opposite one; `block` is the whole block round the park.
fn park_paths(city: &mut City, block: &[P2], p: &[P2], frame: &Rect) -> Vec<Path> {
    let Rect { c, w, d, .. } = *frame;
    let (n, mut paths) = (p.len(), Vec::new());
    let gate = |i: usize| {
        let (a, b) = (p[i % n], p[(i + 1) % n]);
        up([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], 0.0)
    };
    let count = n.min(5);
    for i in 0..count {
        let side = i * n / count;
        let mut bend = || {
            let x = c[0] + city.rng.range(-0.16, 0.16) * w;
            [x, 0.0, c[1] + city.rng.range(-0.16, 0.16) * d]
        };
        let path = Path::smooth(&[gate(side), bend(), bend(), gate(side + n / 2)], false, 6.0);
        let y = 0.54 + city.g.yo;
        city.walk(path.p.iter().map(|v| [v[0], y, v[2]]).collect(), 1.4, WalkKind::Park, false);
        // in a bent block a path may swing out over the street, where it is not paved
        let inside: Vec<bool> = path.p.iter().map(|q| inside_any(block, q[0], q[2])).collect();
        let mut from = 0;
        for run in inside.chunk_by(|a, b| a == b) {
            let to = from + run.len();
            if run[0] && run.len() > 1 {
                city.g.ribbon_part(&path, HALF * 2.0, 0.54, &PATH, 0.0, from, to - 1);
            }
            from = to;
        }
        paths.push(path);
    }
    paths
}
/// Trees in groups, away from the paths; `dense` is their number compared with a usual park.
fn park_trees(city: &mut City, p: &[P2], frame: &Rect, dense: f64, holes: &[[f64; 4]], paths: &[Path]) {
    let Rect { c, w, d, .. } = *frame;
    for _ in 0..round(poly_area(p) / 62.0 * dense) as usize {
        let x = c[0] + city.rng.range(-0.55, 0.55) * w;
        let z = c[1] + city.rng.range(-0.55, 0.55) * d;
        if !inside_any(p, x, z) {
            continue;
        }
        let glade = noise2(x / 34.0 + 9.0, z / 34.0) < 0.42;
        if glade && city.rng.chance(0.82) {
            continue;
        }
        let in_hole = |h: &[f64; 4]| hypot((x - h[0]) / (h[2] + 5.0), (z - h[1]) / (h[3] + 5.0)) < 1.0;
        if holes.iter().any(in_hole) || paths.iter().any(|p| p.dist(x, z) < 3.6) {
            continue;
        }
        let size = city.rng.range(0.75, 1.55);
        let kind = if city.rng.chance(0.14) { CONIFER } else { BROADLEAF };
        city.tree(x, z, size, kind);
    }
}

/// Paves over the slivers of lawn that are left where paths meet; `half` is half the width of the paths.
fn pave_slivers(g: &mut Builder, paths: &[Path], half: f64, y: f64, m: &Mat) {
    step!("paveSlivers");
    let mut lawn = Raster::over(paths);
    for cell in lawn.pave(paths, half) {
        for next in lawn.beside(cell) {
            let Some(patch) = lawn.sliver(next) else { continue };
            let (c, outline) = lawn.outline(&patch);
            if outline.len() > 2 {
                g.at(c[0], c[1]).cap(&orient(outline), y, m);
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    Free,
    Paved,
    /// belongs to a larger lawn
    Lawn,
    Sliver,
}
/// The ground round some paths, square by square. Cells are numbered column by column.
struct Raster {
    x0: f64,
    z0: f64,
    /// number of columns, and of cells in each
    w: usize,
    h: usize,
    cells: Vec<Mark>,
}
impl Raster {
    /// side of a cell
    const K: f64 = 0.25;
    /// A patch of this many cells, 13 square metres, is no sliver.
    const MOST: usize = 208;

    /// Reaches 5 m beyond the paths.
    fn over(paths: &[Path]) -> Self {
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in paths.iter().flat_map(|p| &p.p) {
            lo = [lo[0].min(p[0]), lo[1].min(p[2])];
            hi = [hi[0].max(p[0]), hi[1].max(p[2])];
        }
        let [x0, z0] = lo.map(|v| v - 5.0);
        let count = |hi: f64, lo: f64| ((hi + 5.0 - lo) / Self::K).ceil() as usize;
        let (w, h) = (count(hi[0], x0), count(hi[1], z0));
        Self { x0, z0, w, h, cells: vec![Mark::Free; w * h] }
    }
    /// Marks the paths as they are drawn, triangle by triangle. Returns their cells.
    fn pave(&mut self, paths: &[Path], half: f64) -> Vec<usize> {
        let mut paved = Vec::new();
        for path in paths {
            let edges = |i: usize| {
                let (p, s) = (path.p[i], path.side(i));
                [-half, half].map(|d| [p[0] + s[0] * d, p[2] + s[1] * d])
            };
            for i in 1..path.p.len() {
                let ([a, b], [c, d]) = (edges(i - 1), edges(i));
                self.paint([a, b, c], &mut paved);
                self.paint([b, d, c], &mut paved);
            }
        }
        paved
    }
    fn paint(&mut self, t: [P2; 3], paved: &mut Vec<usize>) {
        let (x0, z0) = (self.x0, self.z0);
        let left = t.iter().fold(f64::INFINITY, |m, p| m.min(p[0]));
        let right = t.iter().fold(f64::NEG_INFINITY, |m, p| m.max(p[0]));
        let first = ((left - x0) / Self::K - 0.5).ceil().max(0.0) as usize;
        let end = (((right - x0) / Self::K - 0.5).floor() + 1.0).max(0.0) as usize;
        for u in first..end.min(self.w) {
            let x = (u as f64 + 0.5) * Self::K + x0;
            let (mut lo, mut hi) = (1e9f64, -1e9f64);
            for (c, d) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                if c[0] == d[0] || (x - c[0]) * (x - d[0]) > 0.0 {
                    continue;
                }
                let z = c[1] + (d[1] - c[1]) * (x - c[0]) / (d[0] - c[0]);
                lo = lo.min(z);
                hi = hi.max(z);
            }
            let first = ((lo - z0) / Self::K - 0.52).ceil().max(0.0) as usize;
            let end = (((hi - z0) / Self::K - 0.48).floor() + 1.0).max(0.0) as usize;
            for v in first..end.min(self.h) {
                let i = u * self.h + v;
                if self.cells[i] == Mark::Free {
                    self.cells[i] = Mark::Paved;
                    paved.push(i);
                }
            }
        }
    }
    /// The four cells beside one; numbers of cells that do not exist are possible.
    fn beside(&self, i: usize) -> [usize; 4] {
        [i.wrapping_sub(1), i + 1, i.wrapping_sub(self.h), i + self.h]
    }
    /// All free cells that hang together with this one, if they are so few that they make a sliver.
    fn sliver(&mut self, start: usize) -> Option<Vec<usize>> {
        if self.cells.get(start) != Some(&Mark::Free) {
            return None;
        }
        self.cells[start] = Mark::Sliver;
        let (mut patch, mut k, mut open) = (vec![start], 0, false);
        while k < patch.len() && patch.len() < Self::MOST {
            for n in self.beside(patch[k]) {
                match self.cells.get(n) {
                    None | Some(Mark::Lawn) => open = true,
                    Some(Mark::Free) => {
                        self.cells[n] = Mark::Sliver;
                        patch.push(n);
                    }
                    Some(Mark::Paved | Mark::Sliver) => {}
                }
            }
            k += 1;
        }
        if open || patch.len() >= Self::MOST {
            for i in patch {
                self.cells[i] = Mark::Lawn;
            }
            return None;
        }
        Some(patch)
    }
    /// The middle of a patch and an outline with 16 sides that is a little larger.
    fn outline(&self, patch: &[usize]) -> (P2, Vec<P2>) {
        let middle = |i: usize| [(i / self.h) as f64 + 0.5, (i % self.h) as f64 + 0.5];
        let sum = patch.iter().map(|&i| middle(i)).fold([0.0; 2], |s, q| [s[0] + q[0], s[1] + q[1]]);
        let n = patch.len() as f64;
        let c = [sum[0] / n * Self::K + self.x0, sum[1] / n * Self::K + self.z0];
        let mut p = vec![[-30.0, -30.0], [30.0, -30.0], [30.0, 30.0], [-30.0, 30.0]];
        for s in 0..16 {
            let a = s as f64 / 16.0 * TAU;
            let u = [cos(a), sin(a)];
            let mut reach = 0f32;
            for q in patch.iter().map(|&i| middle(i)) {
                let (x, z) = (q[0] * Self::K + self.x0 - c[0], q[1] * Self::K + self.z0 - c[1]);
                reach = f64::from(reach).max(x * u[0] + z * u[1] + 0.4) as f32;
            }
            let reach = f64::from(reach);
            p = clip_half(&p, [u[0] * reach, u[1] * reach], u);
        }
        (c, p.into_iter().map(|q| [q[0] + c[0], q[1] + c[1]]).collect())
    }
}
