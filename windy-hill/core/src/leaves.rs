//! The leaf texture: four clusters of leaves, each leaf inked, each cluster with a heavier line along its underside.

use crate::math::*;

pub const SIZE: usize = 1024;
/// Leaves to a cluster, and how far they reach from its middle.
const LEAVES: usize = 54;
const REACH: f64 = 172.;

/// Draws filled shapes with soft edges. Colours are grey, and already multiplied by how much they cover.
struct Canvas {
    /// Grey and cover.
    pixels: Vec<[f32; 2]>,
    /// How much of each pixel a shape covers, as differences from the pixel to its left.
    cover: Vec<f32>,
}

type P2 = [f64; 2];

impl Canvas {
    /// One edge of a shape.
    fn edge(&mut self, a: P2, b: P2) {
        if a[1] == b[1] {
            return;
        }
        let (sign, a, b) = if a[1] < b[1] { (1., a, b) } else { (-1., b, a) };
        let slope = (b[0] - a[0]) / (b[1] - a[1]);
        for y in a[1].floor() as usize..b[1].ceil() as usize {
            let row = y * SIZE;
            let (y0, y1) = (a[1].max(y as f64), b[1].min(y as f64 + 1.));
            let dy = y1 - y0;
            if dy <= 0. {
                continue;
            }
            let (xa, xb) = (a[0] + (y0 - a[1]) * slope, a[0] + (y1 - a[1]) * slope);
            let (x0, x1) = (xa.min(xb), xa.max(xb));
            let (first, last) = (x0.floor() as usize, x1.ceil() as usize);
            // the share of the edge that lies left of each pixel's right side, and how far left on average
            let mut done = 0.;
            for x in first..last.max(first + 1) {
                let right = x as f64 + 1.;
                let (area, left);
                if x1 - x0 < 1e-9 {
                    (area, left) = (dy * (right - x0), dy);
                } else {
                    let (p, q) = (x0.max(x as f64), x1.min(right));
                    let part = (q - p) / (x1 - x0) * dy;
                    left = done + part;
                    area = done + part * (right - (p + q) * 0.5);
                    done = left;
                }
                // `area` is what this pixel gets; the next one gets all that lies to its left
                self.cover[row + x] += (sign * area) as f32;
                self.cover[row + x + 1] += (sign * (left - area)) as f32;
                if x + 1 < last {
                    // the next round adds its own share again
                    self.cover[row + x + 1] -= (sign * left) as f32;
                }
            }
        }
    }

    fn fill(&mut self, shape: &[P2], grey: f64, alpha: f64) {
        let (mut top, mut bottom, mut left, mut right) = (f64::MAX, 0f64, f64::MAX, 0f64);
        for (i, &a) in shape.iter().enumerate() {
            self.edge(a, shape[(i + 1) % shape.len()]);
            (left, right) = (left.min(a[0]), right.max(a[0]));
            (top, bottom) = (top.min(a[1]), bottom.max(a[1]));
        }
        for y in top.floor() as usize..=bottom.ceil() as usize {
            let mut sum = 0.;
            for x in left.floor() as usize..=right.ceil() as usize + 1 {
                let k = y * SIZE + x;
                sum += std::mem::take(&mut self.cover[k]);
                let a = sum.abs().min(1.) * alpha as f32;
                let [g, c] = self.pixels[k];
                self.pixels[k] = [grey as f32 * a + g * (1. - a), a + c * (1. - a)];
            }
        }
    }

    /// A line of even width along a bent path: butt ends, pointed corners.
    fn stroke(&mut self, path: &[P2], width: f64, grey: f64, alpha: f64) {
        let n = path.len();
        let normal = |i: usize| {
            let (a, b) = (path[i], path[i + 1]);
            let l = hypot(b[0] - a[0], b[1] - a[1]);
            [(a[1] - b[1]) / l, (b[0] - a[0]) / l]
        };
        let mut shape = vec![[0.; 2]; 2 * n];
        for i in 0..n {
            let (a, b) = (normal(i.max(1) - 1), normal(i.min(n - 2)));
            let m = [a[0] + b[0], a[1] + b[1]];
            let k = width / (m[0] * m[0] + m[1] * m[1]);
            shape[i] = [path[i][0] + m[0] * k, path[i][1] + m[1] * k];
            shape[2 * n - 1 - i] = [path[i][0] - m[0] * k, path[i][1] - m[1] * k];
        }
        self.fill(&shape, grey, alpha);
    }
}

struct Leaf {
    at: P2,
    turn: f64,
    length: f64,
    width: f64,
    tone: f64,
    /// Higher ones are drawn later.
    order: f64,
}

/// Points along one side of a leaf are joined by straight lines, this many.
const STEPS: usize = 20;

impl Leaf {
    /// Its outline, `more` pixels larger: from the stalk along one side to the tip and back along the other. Moved down by `dy`.
    fn outline(&self, more: f64, dy: f64) -> Vec<P2> {
        let (l, w) = (self.length, self.width);
        let side = |s: f64| {
            [
                [-l * 0.62 - more, 0.],
                [-l * 0.3, s * (w * 1.05 + more)],
                [l * 0.42, s * (w * 0.95 + more)],
                [l + more, 0.],
            ]
        };
        let along = |p: [P2; 4], t: f64| -> P2 {
            let u = 1. - t;
            let k = [u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t];
            std::array::from_fn(|i| (0..4).map(|j| k[j] * p[j][i]).sum())
        };
        let t = |i: usize| i as f64 / STEPS as f64;
        let there = (0..=STEPS).map(|i| along(side(-1.), t(i)));
        let back = (0..STEPS).rev().map(|i| along(side(1.), t(i)));
        there.chain(back).map(|p| self.place(p, dy)).collect()
    }

    fn place(&self, p: P2, dy: f64) -> P2 {
        let (s, c) = self.turn.sin_cos();
        [self.at[0] + p[0] * c - p[1] * s, self.at[1] + dy + p[0] * s + p[1] * c]
    }
}

/// Four bytes to a pixel, colours multiplied by their cover, the bottom row first.
pub fn leaves() -> Vec<u8> {
    let mut rng = Rng::new(5);
    let mut canvas = Canvas { pixels: vec![[0.; 2]; SIZE * SIZE], cover: vec![0.; SIZE * SIZE + 2] };
    let ink = |v: u8| f64::from(v) / 255.;
    for cluster in 0..4 {
        let middle = [f64::from(cluster % 2) * 512. + 256., f64::from(cluster / 2) * 512. + 256.];
        let mut all: Vec<(f64, Leaf)> = (0..LEAVES)
            .map(|_| {
                let a = rng.angle();
                let r = REACH * rng.next().powf(0.62);
                let length = 40. + rng.next() * 26.;
                let width = (0.40 + rng.next() * 0.16) * length;
                let (s, c) = a.sin_cos();
                let x = c * r * (1. + 0.12 * (a * 3. + f64::from(cluster)).sin());
                let y = s * r * 0.90;
                let turn = (s * 0.7 + 0.25).atan2(c) + rng.around(1.3);
                let tone = (clamp(0.50 - y / REACH * 0.22 + rng.next() * 0.24, 0.2, 1.) * 255.).floor() / 255.;
                (y, Leaf { at: [middle[0] + x, middle[1] + y], turn, length, width, tone, order: 0. })
            })
            .collect();
        // the lower ones first, more or less
        for (y, l) in &mut all {
            l.order = -*y - rng.around(64.);
        }
        all.sort_by(|a, b| a.1.order.total_cmp(&b.1.order));
        for (_, l) in &all {
            canvas.fill(&l.outline(5., 7.), ink(22), 1.);
        }
        for (_, l) in &all {
            let outline = l.outline(0., 0.);
            canvas.fill(&outline, l.tone, 1.);
            canvas.fill(&outline[STEPS..], 0., 0.17);
            canvas.stroke(&outline, 3.4, ink(26), 1.);
            let rib = [l.place([-l.length * 0.5, 0.], 0.), l.place([l.length * 0.7, 0.], 0.)];
            canvas.stroke(&rib, 2., ink(20), 0.55);
        }
    }
    let mut out = Vec::with_capacity(SIZE * SIZE * 4);
    for row in canvas.pixels.chunks_exact(SIZE).rev() {
        for &[grey, cover] in row {
            let (g, a) = ((grey * 255. + 0.5) as u8, (cover * 255. + 0.5) as u8);
            out.extend([g, g, g, a]);
        }
    }
    out
}
