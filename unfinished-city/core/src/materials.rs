//! The draughtsman's materials, all made in code: the tooth of the paper, single pencil strokes, haze, and what is scribbled by hand,
//! namely the crowd, the leaves and the stencilled numbers.
use crate::math::*;
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, Point, Rect,
    Shader, SpreadMode, Stroke, Transform,
};

/// A picture with four numbers from 0 to 255 to a point.
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}
impl Picture {
    /// The same at half the size.
    pub fn halved(&self) -> Picture {
        let (w, h) = ((self.w / 2).max(1), (self.h / 2).max(1));
        let at = |x: usize, y: usize, k: usize| self.data[(y.min(self.h - 1) * self.w + x.min(self.w - 1)) * 4 + k] as u32;
        let four = |i: usize| {
            let (x, y, k) = (i / 4 % w * 2, i / 4 / w * 2, i % 4);
            ((at(x, y, k) + at(x + 1, y, k) + at(x, y + 1, k) + at(x + 1, y + 1, k) + 2) / 4) as u8
        };
        Picture { w, h, data: (0..w * h * 4).map(four).collect() }
    }
}

/* ---------------- fields of numbers ---------------- */

/// Spreads values evenly over 0 to 1, so that a threshold at t inks exactly t of them.
fn equalise(a: &mut [f32]) {
    const BINS: usize = 4096;
    let lo = a.iter().copied().fold(f32::INFINITY, f32::min) as f64;
    let hi = a.iter().copied().fold(f32::NEG_INFINITY, f32::max) as f64;
    let k = (BINS - 1) as f64 / if hi > lo { hi - lo } else { 1.0 };
    let mut below = vec![0.0; BINS + 1];
    for x in a.iter() {
        below[((*x as f64 - lo) * k) as usize + 1] += 1.0;
    }
    for i in 1..=BINS {
        below[i] += below[i - 1];
    }
    let n = a.len() as f64;
    for x in a {
        let at = (*x as f64 - lo) * k;
        let j = at as usize;
        *x = (lerp(below[j], below[(j + 1).min(BINS)], at.fract()) / n) as f32;
    }
}

/// A box blur that wraps at the edges; run a few times it is close to gaussian.
fn blur(mut a: Vec<f32>, n: usize, r: usize, passes: usize) -> Vec<f32> {
    let w = 1.0 / (2 * r + 1) as f64;
    // along one row or column, from one field to the other
    let run = |from: &[f32], to: &mut [f32], start: usize, step: usize| {
        let at = |i: usize| from[start + i % n * step] as f64;
        let mut s: f64 = (0..=2 * r).map(|k| at(k + n - r)).sum();
        for i in 0..n {
            to[start + i * step] = (s * w) as f32;
            s += at(i + r + 1) - at(i + n - r);
        }
    };
    let mut b = vec![0.0; n * n];
    for _ in 0..passes {
        for y in 0..n {
            run(&a, &mut b, y * n, 1);
        }
        for x in 0..n {
            run(&b, &mut a, x, n);
        }
    }
    a
}

const SIDE: usize = 512;
fn white(r: &Rng) -> Vec<f32> {
    (0..SIDE * SIDE).map(|_| r.next() as f32).collect()
}
/// Four fields as the four numbers of a picture.
fn weave(fields: [&[f32]; 4]) -> Picture {
    let data = (0..SIDE * SIDE).flat_map(|i| fields.map(|f| (f[i] as f64 * 255.0) as u8)).collect();
    Picture { w: SIDE, h: SIDE, data }
}

/// The tooth that graphite catches on, blotches, and two slow fields to wobble by.
pub fn paper() -> Picture {
    let r = &Rng::new(11);
    let fine = white(r);
    let layers = [(0.62, blur(white(r), SIDE, 1, 1)), (0.2, blur(white(r), SIDE, 1, 2)), (0.16, blur(white(r), SIDE, 5, 2))];
    let mut tooth: Vec<f64> = fine.iter().map(|x| 2.9 * (*x as f64 - 0.5)).collect();
    for (weight, a) in layers {
        let mean = a.iter().map(|x| *x as f64).sum::<f64>() / a.len() as f64;
        let spread = (a.iter().map(|x| (*x as f64 - mean).powi(2)).sum::<f64>() / a.len() as f64).sqrt();
        for (t, x) in tooth.iter_mut().zip(&a) {
            *t += weight * (*x as f64 - mean) / spread;
        }
    }
    let mut tooth: Vec<f32> = tooth.into_iter().map(|x| x as f32).collect();
    equalise(&mut tooth);
    let slow = |radius| {
        let mut a = blur(white(r), SIDE, radius, 3);
        equalise(&mut a);
        a
    };
    let (blotches, x, y) = (slow(26), slow(15), slow(15));
    weave([&tooth, &blotches, &x, &y])
}

/// Two layers of single pencil strokes running up the page. Each gives how strongly the pencil touched, and a number that every
/// point of one stroke shares, so that whole strokes can be added or lifted instead of fading a pattern.
pub fn strokes() -> Picture {
    let r = &Rng::new(29);
    let [a, x] = layer(r, 1500, [90.0, 260.0], 1.05, 0.035);
    let [b, y] = layer(r, 760, [70.0, 200.0], 1.35, 0.09);
    weave([&a, &x, &b, &y])
}
fn layer(r: &Rng, count: usize, length: P2, width: f64, tilt: f64) -> [Vec<f32>; 2] {
    let n = SIDE as f64;
    let (mut s, mut id, mut top) = (vec![0.0_f32; SIDE * SIDE], vec![0.0_f32; SIDE * SIDE], vec![0.0_f32; SIDE * SIDE]);
    for _ in 0..count {
        let (x0, y0, len) = (r.next() * n, r.next() * n, r.range(length[0], length[1]));
        let (press, num) = (0.35 + 0.65 * r.next(), r.next() as f32);
        let (lean, bow) = ((r.next() - 0.5) * tilt, (r.next() - 0.5) * 5.0);
        let (w, wob) = (width * r.range(0.7, 1.35), r.next() * 9.0);
        let reach = (w * 2.0).ceil() as i32;
        for k in 0..len.ceil() as usize {
            let k = k as f64;
            let t = k / len;
            let swell = (t * 9.0).min(1.0) * (1.0 - t).powf(0.55) * (0.78 + 0.22 * (k * 0.11 + wob * 3.0).sin());
            let cx = x0 + lean * k + bow * t * (1.0 - t) * 4.0 + 0.35 * (k * 0.05 + wob).sin();
            let y = wrap(y0 + k, n) as usize;
            for d in -reach..=reach {
                let px = round(cx) + d as f64;
                let a = press * swell * (-(px - cx).powi(2) / (w * w)).exp();
                if a < 0.02 {
                    continue;
                }
                let i = y * SIDE + wrap(px, n) as usize;
                s[i] = (1.0 - (1.0 - s[i] as f64) * (1.0 - a * 0.85)) as f32;
                if a > top[i] as f64 {
                    (top[i], id[i]) = (a as f32, num);
                }
            }
        }
    }
    for x in &mut s {
        *x = (*x as f64 + r.next() * 0.02) as f32;
    }
    equalise(&mut s);
    [s, id]
}

/// The side of the block of haze.
pub const HAZE: usize = 48;
/// A small repeating block of cloudy noise, one number to a point.
pub fn haze() -> Vec<u8> {
    let r = Rng::new(5);
    let mut sum = vec![0.0_f32; HAZE * HAZE * HAZE];
    for (cells, amp) in [(3, 1.0), (6, 0.55), (12, 0.3), (24, 0.14)] {
        let lattice: Vec<f64> = (0..cells * cells * cells).map(|_| r.next() as f32 as f64).collect();
        let at = |x: usize, y: usize, z: usize| lattice[(z % cells * cells + y % cells) * cells + x % cells];
        let along = |i: usize| {
            let p = i as f64 / HAZE as f64 * cells as f64;
            (p as usize, p.fract() * p.fract() * (3.0 - 2.0 * p.fract()))
        };
        for (q, sum) in sum.iter_mut().enumerate() {
            let ((i, u), (j, v), (k, w)) = (along(q % HAZE), along(q / HAZE % HAZE), along(q / HAZE / HAZE));
            let c = |a| lerp(lerp(at(i, j, a), at(i + 1, j, a), u), lerp(at(i, j + 1, a), at(i + 1, j + 1, a), u), v);
            *sum = (*sum as f64 + amp * lerp(c(k), c(k + 1), w)) as f32;
        }
    }
    equalise(&mut sum);
    sum.into_iter().map(|x| (x as f64 * 255.0) as u8).collect()
}

/* ---------------- drawings ---------------- */

/// A sheet of glass to draw on in shades of grey.
struct Pad(Pixmap);

impl Pad {
    fn new(w: u32, h: u32) -> Self {
        Pad(Pixmap::new(w, h).expect("a size above 0"))
    }
    fn paint(grey: f64, alpha: f64) -> Paint<'static> {
        let c = |x: f64| x.clamp(0.0, 1.0) as f32;
        let mut p = Paint { anti_alias: true, ..Paint::default() };
        p.shader = Shader::SolidColor(Color::from_rgba(c(grey), c(grey), c(grey), c(alpha)).expect("numbers from 0 to 1"));
        p
    }
    fn fill(&mut self, p: &Path, paint: &Paint) {
        self.0.fill_path(p, paint, FillRule::Winding, Transform::identity(), None);
    }
    fn stroke(&mut self, p: &Path, width: f64, paint: &Paint, inside: Option<&Mask>) {
        let pen = Stroke { width: width as f32, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
        self.0.stroke_path(p, paint, &pen, Transform::identity(), inside);
    }
    /// Fills a rectangle, as far as it lies inside.
    fn wash(&mut self, [x, y, w, h]: [f64; 4], paint: &Paint, inside: Option<&Mask>) {
        if let Some(r) = Rect::from_xywh(x as f32, y as f32, w as f32, h as f32) {
            self.0.fill_rect(r, paint, Transform::identity(), inside);
        }
    }
    fn inside(&self, p: &Path) -> Mask {
        let mut m = Mask::new(self.0.width(), self.0.height()).expect("a size above 0");
        m.fill_path(p, FillRule::Winding, true, Transform::identity());
        m
    }
    /// How bright each point is on black.
    fn greys(&self) -> impl Iterator<Item = u8> + '_ {
        self.0.pixels().iter().map(|p| p.red())
    }
}
/// Ink, silhouette and halo, as red, green and blue.
fn stack(ink: &Pad, mask: &Pad, halo: &Pad) -> Picture {
    let data = ink.greys().zip(mask.greys()).zip(halo.greys()).flat_map(|((r, g), b)| [r, g, b, 255]).collect();
    Picture { w: ink.0.width() as usize, h: ink.0.height() as usize, data }
}

/// Puts a path together from points in f64.
#[derive(Default)]
struct Pen(PathBuilder);
impl Pen {
    fn to(mut self, p: P2) -> Self {
        self.0.move_to(p[0] as f32, p[1] as f32);
        self
    }
    fn line(mut self, p: P2) -> Self {
        self.0.line_to(p[0] as f32, p[1] as f32);
        self
    }
    fn quad(mut self, c: P2, p: P2) -> Self {
        self.0.quad_to(c[0] as f32, c[1] as f32, p[0] as f32, p[1] as f32);
        self
    }
    fn cubic(mut self, c: P2, d: P2, p: P2) -> Self {
        self.0.cubic_to(c[0] as f32, c[1] as f32, d[0] as f32, d[1] as f32, p[0] as f32, p[1] as f32);
        self
    }
    fn close(mut self) -> Self {
        self.0.close();
        self
    }
    fn done(self) -> Path {
        self.0.finish().expect("finite points")
    }
}

/* People, seen from behind, feet at 0 and crown near 1. Each is a handful of closed outlines through a few points. */
#[rustfmt::skip]
mod body {
    use super::P2;
    pub const COAT: &[P2] = &[[-0.03, 0.868], [-0.085, 0.846], [-0.12, 0.8], [-0.134, 0.7], [-0.14, 0.585], [-0.127, 0.48], [-0.11, 0.445], [-0.119, 0.34], [-0.126, 0.215], [-0.06, 0.2], [-0.004, 0.212], [0.002, 0.3], [0.008, 0.21], [0.07, 0.198], [0.121, 0.212], [0.116, 0.34], [0.107, 0.45], [0.126, 0.485], [0.138, 0.585], [0.13, 0.7], [0.115, 0.8], [0.082, 0.846], [0.03, 0.868]];
    pub const CLOAK: &[P2] = &[[0.004, 0.988], [-0.04, 0.968], [-0.06, 0.918], [-0.056, 0.872], [-0.1, 0.836], [-0.13, 0.76], [-0.142, 0.62], [-0.147, 0.45], [-0.16, 0.25], [-0.172, 0.06], [-0.1, 0.026], [-0.03, 0.038], [0.05, 0.022], [0.12, 0.034], [0.166, 0.062], [0.153, 0.26], [0.144, 0.46], [0.14, 0.62], [0.13, 0.76], [0.1, 0.836], [0.056, 0.872], [0.06, 0.918], [0.044, 0.968]];
    pub const JACKET: &[P2] = &[[-0.03, 0.868], [-0.085, 0.85], [-0.122, 0.808], [-0.138, 0.71], [-0.152, 0.605], [-0.122, 0.515], [-0.102, 0.468], [-0.05, 0.452], [0.0, 0.458], [0.05, 0.45], [0.1, 0.468], [0.12, 0.515], [0.15, 0.605], [0.138, 0.71], [0.12, 0.808], [0.085, 0.85], [0.03, 0.868]];
    pub const FLARE: &[P2] = &[[-0.026, 0.856], [-0.072, 0.836], [-0.098, 0.79], [-0.1, 0.7], [-0.078, 0.6], [-0.096, 0.5], [-0.126, 0.37], [-0.144, 0.27], [-0.07, 0.25], [0.0, 0.262], [0.08, 0.248], [0.141, 0.272], [0.124, 0.38], [0.096, 0.5], [0.078, 0.6], [0.1, 0.7], [0.098, 0.79], [0.072, 0.836], [0.026, 0.856]];
    pub const ARM: &[P2] = &[[-0.096, 0.8], [-0.126, 0.71], [-0.133, 0.59], [-0.124, 0.47], [-0.112, 0.452], [-0.106, 0.48], [-0.11, 0.59], [-0.098, 0.7]];
    pub const BAG: &[P2] = &[[0.098, 0.47], [0.168, 0.468], [0.172, 0.352], [0.1, 0.35]];
    pub const PARKA: &[P2] = &[[-0.06, 0.83], [-0.118, 0.78], [-0.132, 0.62], [-0.118, 0.48], [0.0, 0.44], [0.118, 0.48], [0.132, 0.62], [0.118, 0.78], [0.06, 0.83]];
    pub const PACK: &[P2] = &[[-0.08, 0.862], [-0.09, 0.7], [-0.085, 0.5], [0.0, 0.486], [0.085, 0.5], [0.09, 0.7], [0.08, 0.862], [0.0, 0.878]];
    pub const HEAVY: &[P2] = &[[-0.046, 0.888], [-0.1, 0.856], [-0.144, 0.8], [-0.158, 0.7], [-0.172, 0.625], [-0.146, 0.572], [-0.116, 0.556], [-0.12, 0.44], [-0.126, 0.316], [0.0, 0.302], [0.126, 0.316], [0.12, 0.44], [0.116, 0.556], [0.146, 0.572], [0.172, 0.625], [0.158, 0.7], [0.144, 0.8], [0.1, 0.856], [0.046, 0.888]];
    pub const CAP: &[P2] = &[[-0.044, 0.95], [-0.04, 0.985], [0.04, 0.985], [0.045, 0.95]];
    pub const ROBE: &[P2] = &[[-0.09, 0.6], [-0.106, 0.4], [-0.122, 0.2], [-0.132, 0.03], [-0.05, 0.012], [0.05, 0.018], [0.13, 0.03], [0.121, 0.2], [0.106, 0.4], [0.09, 0.6]];
    pub const HEM: &[P2] = &[[-0.05, 0.04], [-0.05, 0.002], [0.04, 0.002], [0.045, 0.04]];
    pub const CAPE: &[P2] = &[[-0.028, 0.864], [-0.096, 0.832], [-0.138, 0.74], [-0.15, 0.6], [-0.08, 0.562], [0.0, 0.58], [0.08, 0.558], [0.15, 0.6], [0.138, 0.74], [0.096, 0.832], [0.028, 0.864]];
    pub const SMALL: &[P2] = &[[-0.034, 0.79], [-0.1, 0.765], [-0.13, 0.68], [-0.138, 0.52], [-0.11, 0.42], [0.0, 0.402], [0.11, 0.42], [0.138, 0.52], [0.13, 0.68], [0.1, 0.765], [0.034, 0.79]];
    pub const NECK: &[P2] = &[[-0.026, 0.9], [-0.03, 0.845], [0.03, 0.845], [0.026, 0.9]];
    pub const SHOE: &[P2] = &[[-0.07, 0.06], [-0.075, 0.004], [-0.015, 0.002], [-0.01, 0.06]];
}
/// Both legs, up to `top`; `lift` raises one heel for walking.
fn legs(top: f64, w: f64, lift: bool) -> [[P2; 11]; 2] {
    let k = if lift { 0.055 } else { 0.0 };
    [
        [
            [-w, top],
            [-w * 0.98, top * 0.7],
            [-w * 0.84, top * 0.38],
            [-w * 0.78, 0.05],
            [-w - 0.004, 0.014],
            [-w * 0.62, 0.004],
            [-w * 0.36, 0.012],
            [-w * 0.3, 0.06],
            [-w * 0.24, top * 0.4],
            [-0.004, top * 0.85],
            [0.0, top],
        ],
        [
            [0.0, top],
            [0.008, top * 0.85],
            [w * 0.26, top * 0.42],
            [w * 0.36, 0.06 + k],
            [w * 0.38, 0.014 + k],
            [w * 0.7, 0.004 + k],
            [w * 1.02, 0.014 + k],
            [w * 0.86, 0.06 + k],
            [w * 0.88, top * 0.4],
            [w * 0.98, top * 0.7],
            [w, top],
        ],
    ]
}

/// A closed outline, how dark it is, and the space it takes up.
struct Shape {
    path: Path,
    dark: f64,
    x: P2,
    y: P2,
}
/// Somebody being drawn, standing at `x`, `y` and so many points high.
struct Figure<'a> {
    r: &'a Rng,
    x: f64,
    y: f64,
    h: f64,
    lean: f64,
    tilt: f64,
    shapes: Vec<Shape>,
}
impl Figure<'_> {
    fn off(&self, a: f64) -> f64 {
        (self.r.next() - 0.5) * a
    }
    fn at(&self, u: f64, v: f64) -> P2 {
        [self.x + u * self.h, self.y - v * self.h]
    }
    /// A smooth curve through the points, none of them quite where it should be.
    fn shape(&mut self, pts: &[P2], dark: f64) {
        let place = |p: &P2| {
            let u = p[0] * (1.0 + if p[1] > 0.5 { self.tilt } else { 0.0 }) + self.lean * p[1] * 0.5 + self.off(0.004);
            self.at(u, p[1] + self.off(0.004))
        };
        let q: Vec<P2> = pts.iter().map(place).collect();
        let (n, mut path) = (q.len(), Pen::default().to(q[0]));
        for i in 0..n {
            let [a, b, c, d] = [i + n - 1, i, i + 1, i + 2].map(|i| q[i % n]);
            let t = 0.15;
            let from = [b[0] + (c[0] - a[0]) * t, b[1] + (c[1] - a[1]) * t];
            path = path.cubic(from, [c[0] - (d[0] - b[0]) * t, c[1] - (d[1] - b[1]) * t], c);
        }
        let span = |k: usize| pts.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[lo, hi], p| [lo.min(p[k]), hi.max(p[k])]);
        self.shapes.push(Shape { path: path.close().done(), dark, x: span(0), y: span(1) });
    }
    fn oval(&mut self, [cx, cy]: P2, [rx, ry]: P2, dark: f64) {
        let round: [P2; 10] = std::array::from_fn(|i| {
            let (s, c) = (i as f64 / 10.0 * PI * 2.0).sin_cos();
            [cx + c * rx, cy + s * ry]
        });
        self.shape(&round, dark);
    }
    fn legs(&mut self, top: f64, w: f64, lift: bool, dark: f64) {
        for l in legs(top, w, lift) {
            self.shape(&l, dark);
        }
    }

    fn dress(&mut self, kind: u8, lift: bool) {
        let hx = self.off(0.014);
        match kind {
            0 => {
                self.legs(0.26, 0.078, lift, 0.98);
                self.shape(body::NECK, 0.62);
                self.oval([hx, 0.932], [0.039, 0.05], 0.88);
                self.shape(body::COAT, 0.88);
            }
            1 => {
                let k = if lift { 0.03 } else { 0.0 };
                self.shape(body::SHOE, 1.0);
                self.shape(&[[0.02, 0.06], [0.022, 0.006 + k], [0.08, 0.004 + k], [0.08, 0.06]], 1.0);
                self.shape(body::CLOAK, 0.9);
            }
            2 => {
                self.legs(0.5, 0.098, lift, 0.93);
                self.shape(body::NECK, 0.62);
                self.oval([hx, 0.932], [0.039, 0.05], 0.95);
                self.shape(body::JACKET, 0.82);
            }
            3 => {
                self.legs(0.29, 0.062, lift, 0.97);
                self.shape(body::NECK, 0.62);
                self.oval([hx, 0.922], [0.037, 0.047], 0.95);
                self.oval([hx + 0.004, 0.972], [0.02, 0.018], 0.95);
                self.shape(body::ARM, 0.84);
                self.shape(&body::ARM.iter().rev().map(|p| [-p[0], p[1]]).collect::<Vec<_>>(), 0.84);
                self.shape(body::FLARE, 0.76);
                self.shape(body::BAG, 1.0);
            }
            4 => {
                self.legs(0.48, 0.088, lift, 0.92);
                self.shape(body::PARKA, 0.82);
                self.oval([hx, 0.94], [0.038, 0.044], 0.9);
                self.shape(body::PACK, 0.95);
                self.oval([0.0, 0.884], [0.098, 0.027], 0.86);
            }
            5 => {
                self.legs(0.36, 0.1, lift, 0.98);
                self.oval([hx, 0.94], [0.041, 0.047], 0.92);
                self.shape(body::HEAVY, 0.9);
                self.shape(body::CAP, 1.0);
            }
            6 => {
                self.shape(body::ROBE, 0.84);
                self.shape(body::HEM, 1.0);
                self.shape(body::NECK, 0.62);
                self.oval([hx, 0.92], [0.036, 0.04], 0.85);
                self.shape(body::CAPE, 0.92);
                self.oval([hx, 0.942], [0.092, 0.017], 1.0);
                self.shape(&[[-0.04 + hx, 0.945], [-0.034 + hx, 0.99], [0.034 + hx, 0.99], [0.04 + hx, 0.945]], 0.95);
            }
            _ => {
                self.legs(0.42, 0.082, lift, 0.9);
                self.oval([hx, 0.88], [0.062, 0.078], 0.92);
                self.shape(body::SMALL, 0.8);
            }
        }
    }

    fn draw(&self, ink: &mut Pad, mask: &mut Pad, halo: &mut Pad) {
        let (h, r, solid) = (self.h, self.r, Pad::paint(1.0, 1.0));
        // how far a point is from the figure, for the paper left round it
        for i in 0..9 {
            let mut paint = Pad::paint(round((i + 1) as f64 / 10.0 * 255.0) / 255.0, 1.0);
            paint.blend_mode = BlendMode::Lighten;
            for s in &self.shapes {
                halo.stroke(&s.path, h * 0.09 * (1.0 - i as f64 / 9.0) + 1.0, &paint, None);
            }
        }
        for s in &self.shapes {
            halo.fill(&s.path, &solid);
        }
        let lw = (h / 230.0).max(1.0);
        for Shape { path, dark, x, y } in &self.shapes {
            mask.fill(path, &solid);
            mask.stroke(path, lw, &solid, None);
            let inside = ink.inside(path);
            let [left, top] = self.at(-0.3, 1.05);
            ink.wash([left, top, h * 0.6, h * 1.1], &Pad::paint(round(dark * 200.0) / 255.0, 1.0), Some(&inside));
            // cloth hangs, so the strokes do too: light catches the left of every form, the right is worked over again and again
            let w = x[1] - x[0];
            for _ in 0..round((24.0 + h * 0.2) * (w * (y[1] - y[0]) / 0.16).sqrt()) as usize {
                let t = r.next();
                let (u, v) = (x[0] + w * t, lerp(y[0], y[1], 0.25 + 0.8 * r.next()));
                let long = (v - y[0] + 0.02).min(r.range(0.05, 0.3));
                let lit = t < 0.4 && r.next() < 0.62 - t;
                let paint = if lit {
                    Pad::paint(70.0 / 255.0, 0.16 + 0.3 * r.next())
                } else {
                    Pad::paint(1.0, (0.1 + 0.4 * r.next()) * (0.35 + 0.8 * t))
                };
                let (width, c) = (lw * r.range(0.6, if lit { 1.7 } else { 2.3 }), u / 0.16 * 0.03);
                let bend = self.at(u + self.off(0.012), v - long * 0.5);
                let end = self.at(u + c + self.off(0.012), v - long);
                ink.stroke(&Pen::default().to(self.at(u - c * 0.4, v)).quad(bend, end).done(), width, &paint, Some(&inside));
            }
            ink.stroke(path, lw * 1.15, &Pad::paint(1.0, 0.96), None);
            let (dx, dy) = (self.off(lw * 2.4), self.off(lw * 2.4));
            if let Some(again) = path.clone().transform(Transform::from_translate(dx as f32, dy as f32)) {
                ink.stroke(&again, lw * 0.8, &Pad::paint(1.0, 0.4), None);
            }
        }
    }
}

/// The crowd: two rows of eight, standing and in mid-step, then four large ones for the foreground.
pub fn crowd() -> Picture {
    let (mut ink, mut mask, mut halo, r) = (Pad::new(1024, 1024), Pad::new(1024, 1024), Pad::new(1024, 1024), Rng::new(77));
    let mut figure = |x: f64, y: f64, h: f64, kind: u8, lift: bool| {
        let mut f = Figure { r: &r, x, y, h, lean: 0.0, tilt: 0.0, shapes: vec![] };
        (f.lean, f.tilt) = (f.off(0.03), f.off(0.05));
        f.dress(kind, lift);
        f.draw(&mut ink, &mut mask, &mut halo);
    };
    for row in 0..2 {
        for i in 0..8 {
            let h = if i == 7 { 176.0 } else { 236.0 };
            figure(i as f64 * 128.0 + 64.0, row as f64 * 256.0 + 246.0, h, i, row > 0);
        }
    }
    for (i, kind) in [1, 5, 6, 0].into_iter().enumerate() {
        figure(i as f64 * 256.0 + 128.0, 1012.0, 474.0 - i as f64 * 7.0, kind, false);
    }
    stack(&ink, &mask, &halo)
}

/// Four bushes, then four trees.
pub fn leaves() -> Picture {
    let (mut ink, mut mask, r) = (Pad::new(1024, 512), Pad::new(1024, 512), Rng::new(91));
    // an irregular round of leaves: bare paper on top, scribble below
    let lump = |ink: &mut Pad, mask: &mut Pad, x: f64, y: f64, size: f64| {
        let (n, a0, out) = (11, r.next() * 6.0, size * 1.16);
        let mut path = Pen::default();
        for i in 0..=n {
            let a = a0 + i as f64 / n as f64 * PI * 2.0;
            let q = size * (0.86 + 0.2 * if i == n { 0.0 } else { r.next() });
            let p = [x + a.cos() * q, y + a.sin() * q];
            let b = a - PI / n as f64;
            path = if i == 0 { path.to(p) } else { path.quad([x + b.cos() * out, y + b.sin() * out], p) };
        }
        let path = path.close().done();
        mask.fill(&path, &Pad::paint(1.0, 1.0));
        let (inside, all) = (ink.inside(&path), [x - size * 2.0, y - size * 2.0, size * 4.0, size * 4.0]);
        ink.wash(all, &Pad::paint(0.0, 1.0), Some(&inside));
        let stop = |at, alpha| GradientStop::new(at, Color::from_rgba(1.0, 1.0, 1.0, alpha).expect("numbers from 0 to 1"));
        let point = |x: f64, y: f64| Point::from_xy(x as f32, y as f32);
        let (from, to) = (point(x - size * 0.7, y - size), point(x + size * 0.6, y + size));
        let stops = vec![stop(0.0, 0.06), stop(0.45, 0.3), stop(1.0, 0.86)];
        let mut shade = Pad::paint(1.0, 1.0);
        shade.shader = LinearGradient::new(from, to, stops, SpreadMode::Pad, Transform::identity()).expect("two points apart");
        ink.wash(all, &shade, Some(&inside));
        for _ in 0..26 {
            let (u, v) = (x + (r.next() - 0.35) * size * 1.9, y + (r.next() - 0.25) * size * 1.9);
            let (q, paint, width) = (size * r.range(0.1, 0.26), Pad::paint(1.0, 0.25 + 0.6 * r.next()), r.range(0.8, 2.0));
            ink.stroke(&arc([u, v], q, r.next() * 6.0, r.next() * 6.0 + 3.4), width, &paint, Some(&inside));
        }
        ink.stroke(&path, 1.7, &Pad::paint(1.0, 0.92), None);
    };
    for c in 0..4 {
        for i in 0..30 {
            let (t, u) = (i as f64 / 29.0, r.next() - 0.5);
            let size = r.range(20.0, 34.0) * (1.0 - 0.35 * u.abs() * 2.0);
            let top = 200.0 * (1.0 - (u.abs() * 2.0).powf(2.4)) * r.range(0.55, 1.0);
            let y = clamp(248.0 - top * (1.0 - t * 0.85), size + 6.0, 254.0 - size * 1.16); // and stays clear of the trees below
            lump(&mut ink, &mut mask, c as f64 * 256.0 + 128.0 + u * 196.0, y, size);
        }
    }
    for c in 0..4 {
        let (x, base, crown) = (c as f64 * 256.0 + 128.0, 508.0, r.range(120.0, 150.0));
        for i in 0..6 {
            let i = i as f64;
            let (a, len) = ((i / 5.0 - 0.5) * 1.5 + (r.next() - 0.5) * 0.3, r.range(80.0, 120.0));
            let tip = [x + a.sin() * len, base - 84.0 - a.cos() * len * 0.7];
            let stem = Pen::default().to([x + (i - 2.5) * 1.5, base]).quad([x, base - 70.0], tip).done();
            for pad in [&mut ink, &mut mask] {
                pad.stroke(&stem, 7.0 - i * 0.4, &Pad::paint(1.0, 0.95), None);
            }
        }
        for i in 0..34 {
            let (t, a, q) = (i as f64 / 33.0, r.next() * PI * 2.0, r.next().sqrt());
            let size = r.range(18.0, 32.0);
            let y = base - 84.0 - crown * 0.5 + a.sin() * q * crown * 0.48 + t * 14.0;
            lump(&mut ink, &mut mask, x + a.cos() * q * 88.0, y, size);
        }
    }
    stack(&ink, &mask, &mask)
}
/// Part of a circle, clockwise from a to b.
fn arc([x, y]: P2, r: f64, a: f64, b: f64) -> Path {
    let sweep = if b - a >= TAU { TAU } else { wrap(b - a, TAU) };
    let n = (sweep / (PI / 2.0)).ceil().max(1.0);
    let step = sweep / n;
    let pull = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |a: f64, k: f64| [x + r * (a.cos() - k * a.sin()), y + r * (a.sin() + k * a.cos())];
    let mut path = Pen::default().to(at(a, 0.0));
    for i in 0..n as usize {
        let (p, q) = (a + i as f64 * step, a + (i + 1) as f64 * step);
        path = path.cubic(at(p, pull), at(q, -pull), at(q, 0.0));
    }
    path.done()
}

/// What is stencilled on piers and platforms, eight to a row.
const SIGNS: [&str; 16] = ["07", "IX", "N4", "12", "A", "39", "S", "88", "K2", "VI", "5", "61", "E", "20", "T", "03"];

/// The numbers for piers and platforms, one number to a point.
pub fn signs() -> Picture {
    let (mut ink, r) = (Pad::new(1024, 256), Rng::new(3));
    for (i, text) in SIGNS.iter().enumerate() {
        let (x, y) = ((i % 8) as f64 * 128.0 + 64.0, (i / 8) as f64 * 128.0 + 66.0);
        let (tall, foot) = if text.len() > 1 { (72.0, y + 31.0) } else { (82.0, y + 33.0) };
        let letters: Vec<_> = text.chars().map(letter).collect();
        let gap = 12.0;
        let wide = letters.iter().map(|l| l.0 + gap).sum::<f64>() - gap;
        let squeeze = (104.0 / (wide * tall / 100.0)).min(1.0) * tall / 100.0;
        let mut left = x - wide * squeeze / 2.0;
        let pen = Stroke { width: 19.0, miter_limit: 1.5, ..Stroke::default() };
        // slanting strokes are cut off level at the head and the foot
        let (head, end) = (foot - tall, x + 64.0);
        let line =
            ink.inside(&Pen::default().to([x - 64.0, head]).line([end, head]).line([end, foot]).line([x - 64.0, foot]).close().done());
        for (w, path) in letters {
            let place = Transform::from_row(squeeze as f32, 0.0, 0.0, (tall / 100.0) as f32, left as f32, head as f32);
            ink.0.stroke_path(&path, &Pad::paint(1.0, 1.0), &pen, place, Some(&line));
            left += (w + gap) * squeeze;
        }
        // stencil bridges and wear
        let mut gone = Pad::paint(1.0, 1.0);
        gone.blend_mode = BlendMode::DestinationOut;
        ink.stroke(&Pen::default().to([x - 60.0, y + 4.0]).line([x + 60.0, y - 2.0]).done(), 5.0, &gone, None);
        for _ in 0..14 {
            let (u, v) = (x + (r.next() - 0.5) * 110.0, y + (r.next() - 0.5) * 100.0);
            ink.stroke(&Pen::default().to([u, v]).line([u + r.next() * 16.0, v - r.next() * 22.0]).done(), 2.0, &gone, None);
        }
    }
    stack(&ink, &ink, &ink)
}
/// A letter as the course of a broad pen, 100 high with its foot at 100, and how wide it is.
#[rustfmt::skip]
fn letter(c: char) -> (f64, Path) {
    let p = Pen::default();
    let (w, p) = match c {
        '0' => (62.0, p.to([31.0, 9.5]).cubic([47.0, 9.5], [52.5, 26.0], [52.5, 50.0]).cubic([52.5, 74.0], [47.0, 90.5], [31.0, 90.5]).cubic([15.0, 90.5], [9.5, 74.0], [9.5, 50.0]).cubic([9.5, 26.0], [15.0, 9.5], [31.0, 9.5]).close()),
        '1' => (40.0, p.to([29.0, 100.0]).line([29.0, 0.0]).to([0.0, 29.0]).cubic([14.0, 26.0], [26.0, 18.0], [29.0, 4.0])),
        '2' => (60.0, p.to([9.0, 33.0]).cubic([9.0, 1.0], [50.0, 1.0], [50.0, 30.0]).cubic([50.0, 50.0], [22.0, 62.0], [11.0, 90.5]).line([58.0, 90.5])),
        '3' => (62.0, p.to([9.0, 29.0]).cubic([10.0, 2.0], [50.0, 2.0], [50.0, 28.0]).cubic([50.0, 42.0], [40.0, 47.0], [24.0, 47.0]).cubic([42.0, 47.0], [52.5, 55.0], [52.5, 70.0]).cubic([52.5, 98.0], [9.0, 98.0], [8.0, 69.0])),
        '4' => (64.0, p.to([44.0, 100.0]).line([44.0, 4.0]).line([10.0, 69.0]).line([64.0, 69.0])),
        '5' => (61.0, p.to([55.0, 9.5]).line([18.0, 9.5]).line([13.0, 52.0]).cubic([24.0, 32.0], [51.5, 36.0], [51.5, 63.0]).cubic([51.5, 98.0], [10.0, 98.0], [8.0, 71.0])),
        '6' => (62.0, p.to([51.0, 28.0]).cubic([48.0, 2.0], [9.5, 0.0], [9.5, 58.0]).cubic([9.5, 101.0], [52.5, 101.0], [52.5, 66.0]).cubic([52.5, 33.0], [12.0, 34.0], [9.5, 60.0])),
        '7' => (58.0, p.to([2.0, 9.5]).line([48.0, 9.5]).cubic([32.0, 34.0], [23.0, 62.0], [21.0, 104.0])),
        '8' => (62.0, p.to([31.0, 47.0]).cubic([4.0, 47.0], [4.0, 9.5], [31.0, 9.5]).cubic([58.0, 9.5], [58.0, 47.0], [31.0, 47.0]).cubic([1.0, 47.0], [1.0, 90.5], [31.0, 90.5]).cubic([61.0, 90.5], [61.0, 47.0], [31.0, 47.0]).close()),
        '9' => (62.0, p.to([11.0, 72.0]).cubic([14.0, 98.0], [52.5, 100.0], [52.5, 42.0]).cubic([52.5, -1.0], [9.5, -1.0], [9.5, 34.0]).cubic([9.5, 67.0], [50.0, 66.0], [52.5, 40.0])),
        'A' => (80.0, p.to([6.0, 112.0]).line([40.0, 2.0]).line([74.0, 112.0]).to([18.0, 73.0]).line([62.0, 73.0])),
        'E' => (58.0, p.to([58.0, 9.5]).line([10.5, 9.5]).line([10.5, 90.5]).line([58.0, 90.5]).to([10.5, 49.0]).line([54.0, 49.0])),
        'I' => (21.0, p.to([10.5, 0.0]).line([10.5, 100.0])),
        'K' => (70.0, p.to([10.5, 0.0]).line([10.5, 100.0]).to([65.0, -8.0]).line([14.0, 60.0]).to([28.0, 42.0]).line([65.0, 108.0])),
        'N' => (72.0, p.to([10.5, 100.0]).line([10.5, 0.0]).to([10.0, -6.0]).line([62.0, 106.0]).to([61.5, 100.0]).line([61.5, 0.0])),
        'S' => (66.0, p.to([55.0, 31.0]).cubic([51.0, 2.0], [11.0, 3.0], [11.0, 28.0]).cubic([11.0, 57.0], [56.5, 42.0], [56.5, 71.0]).cubic([56.5, 97.0], [11.0, 99.0], [8.0, 67.0])),
        'T' => (66.0, p.to([0.0, 9.5]).line([66.0, 9.5]).to([33.0, 9.5]).line([33.0, 100.0])),
        'V' => (76.0, p.to([6.0, -12.0]).line([38.0, 98.0]).line([70.0, -12.0])),
        _ => (74.0, p.to([5.0, -10.0]).line([69.0, 110.0]).to([69.0, -10.0]).line([5.0, 110.0])),
    };
    (w, p.done())
}
