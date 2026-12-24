//! Exact heights of roofs and tree crowns, and lines of sight between them.

use super::cells::{Bounds, Cells};
use crate::prelude::*;

/// Sides of the squares by which roofs and pools are found, and by which trees are.
const BLOCK: f64 = 24.0;
const CROWN: f64 = 10.0;

/// Looks up roofs, pools and tree crowns at a spot.
#[derive(Clone, Debug, Default)]
pub struct Roofs {
    /// The trees as they stand now. Each is looked for near the place where it stood when this was made, even if it
    /// was moved or taken out since.
    pub trees: Vec<Tree>,
    pub tops: Vec<Top>,
    pub pools: Vec<Pool>,
    tree_cells: Cells,
    top_cells: Cells,
    pool_cells: Cells,
    spires: Spires,
}

/// How to look for a clear view of a spot; `usual()` gives the values that hold where nothing else is said.
#[derive(Clone, Copy, Debug)]
pub struct Facing {
    /// an elevation from here on costs nothing
    pub top: f64,
    /// the present azimuth, kept if it is hardly worse than the best
    pub now: Option<f64>,
    /// number of directions to try
    pub n: usize,
    /// how much foliage in the way counts
    pub leafy: f64,
    pub calm: f64,
}
impl Facing {
    pub const fn usual() -> Self {
        Self { top: 0.62, now: None, n: 25, leafy: 0.0, calm: 0.12 }
    }
}

/// Turrets, spires and bridge towers that rise above the listed roofs: a raster of heights, 0 where there are none.
#[derive(Clone, Debug, Default)]
struct Spires(Vec<f32>);

impl Spires {
    /// side of a square, how far the raster reaches from its centre, and squares either way
    const STEP: f64 = 6.0;
    const REACH: f64 = 1900.0;
    const N: i32 = 634;

    fn index(x: f64, z: f64) -> Option<usize> {
        let i = to_i32((x + Self::REACH) / Self::STEP);
        let j = to_i32((z + Self::REACH + 250.0) / Self::STEP);
        let raster = 0..Self::N;
        (raster.contains(&i) && raster.contains(&j)).then_some((i * Self::N + j) as usize)
    }
    fn at(&self, x: f64, z: f64) -> f64 {
        Self::index(x, z).and_then(|k| self.0.get(k)).map_or(0.0, |&y| y as f64)
    }
    /// Takes the heights from the walls as they are drawn.
    fn new(walls: &Builder, roof_at: impl Fn(f64, f64) -> f64) -> Self {
        let n = (Self::N * Self::N) as usize;
        let (mut top, mut foot) = (vec![-1e3f32; n], vec![1e3f32; n]);
        for v in walls.chunks.iter().flat_map(|(_, b)| &b.v) {
            let [x, y, z] = v.pos;
            if let Some(k) = Self::index(x as f64, z as f64) {
                top[k] = top[k].max(y);
                foot[k] = foot[k].min(y);
            }
        }
        let above = |k: usize| {
            let (i, j) = (k as i32 / Self::N, k as i32 % Self::N);
            let x = (i as f64 + 0.5) * Self::STEP - Self::REACH;
            let z = (j as f64 + 0.5) * Self::STEP - Self::REACH - 250.0;
            let (hi, lo) = (top[k] as f64, foot[k] as f64);
            if hi < 12.0 {
                return 0.0;
            }
            let mut roof = roof_at(x, z);
            if hi < roof + 7.0 {
                return 0.0;
            }
            for [u, v] in [[-2.6, -2.6], [2.6, -2.6], [-2.6, 2.6], [2.6, 2.6]] {
                roof = roof.max(roof_at(x + u, z + v));
            }
            if hi > roof + 7.0 && lo < roof + 8.0 {
                top[k]
            } else {
                0.0
            }
        };
        Self((0..n).map(above).collect())
    }
}

/// Goes through all that was built.
pub fn roof_index(city: &City, cx: &Ctx) -> Roofs {
    step!("roofIndex", Roofs::default());
    let outlines = |p: &Vec<P2>| Bounds::of(p.iter().copied());
    let mut roofs = Roofs {
        trees: city.trees.clone(),
        tops: city.tops.clone(),
        pools: city.ponds.clone(),
        tree_cells: Cells::new(CROWN, &city.trees.iter().map(|t| Bounds::of([[t.x, t.z]])).collect::<Vec<_>>()),
        top_cells: Cells::new(BLOCK, &city.tops.iter().map(|t| outlines(&t.p)).collect::<Vec<_>>()),
        pool_cells: Cells::new(BLOCK, &city.ponds.iter().map(|t| outlines(&t.p)).collect::<Vec<_>>()),
        spires: Spires::default(),
    };
    roofs.spires = Spires::new(&city.b, |x, z| roofs.roof_at(cx, x, z));
    roofs
}

/// An angle between -π and π.
fn wrap(a: f64) -> f64 {
    atan2(sin(a), cos(a))
}

impl Roofs {
    /// Something solid higher than y + 1.6 stands here.
    pub fn built(&self, x: f64, y: f64, z: f64) -> bool {
        self.top_cells.at(x, z).map(|i| &self.tops[i]).any(|t| t.y > y + 1.6 && inside_any(&t.p, x, z))
    }
    /// Height of the roof or the ground.
    pub fn roof_at(&self, cx: &Ctx, x: f64, z: f64) -> f64 {
        let mut y = cx.ground(x, z).max(0.0);
        for t in self.top_cells.at(x, z).map(|i| &self.tops[i]) {
            if t.y > y && inside_any(&t.p, x, z) {
                y = t.y;
            }
        }
        y
    }
    /// The same with turrets, spires and bridge towers.
    pub fn tall_at(&self, cx: &Ctx, x: f64, z: f64) -> f64 {
        self.roof_at(cx, x, z).max(self.spires.at(x, z))
    }
    /// Whether there is a pond at about this height.
    pub fn wet_at(&self, x: f64, y: f64, z: f64) -> bool {
        self.pool_cells.at(x, z).map(|i| &self.pools[i]).any(|p| (p.y() - y).abs() < 2.5 && inside_any(&p.p, x, z))
    }
    /// Top of the tree crowns here, 0 if there are none.
    pub fn crown_at(&self, x: f64, z: f64) -> f64 {
        let [i, j] = self.tree_cells.square(x, z);
        let mut y: f64 = 0.0;
        for i in i - 1..=i + 1 {
            for j in j - 1..=j + 1 {
                for t in self.tree_cells.list([i, j]).map(|i| &self.trees[i]) {
                    if !t.gone && hypot(t.x - x, t.z - z) < 4.4 * t.s {
                        y = y.max(t.y() + 9.6 * t.s);
                    }
                }
            }
        }
        y
    }
    /// The lowest angle from which a spot can be seen from d metres away in direction az; `bare` ignores trees.
    pub fn sight(&self, cx: &Ctx, p: P3, az: f64, el: f64, d: f64, bare: bool) -> f64 {
        const STEP: f64 = 3.0;
        const STEEPEST: f64 = 1.48;
        let ([x, y, z], s, c) = (p, sin(az), cos(az));
        // the steepest slope from the spot to anything that stands within so many steps
        let mut slope = vec![-9f32; (d / STEP).ceil() as usize + 1];
        for i in 2..slope.len() {
            let h = i as f64 * STEP;
            let mut t = slope[i - 1] as f64;
            for w in [0.0, -0.07, 0.07] {
                let roof = self.tall_at(cx, x + s * h + c * w * h, z + c * h - s * w * h);
                t = t.max((roof + 2.5 - y) / h);
            }
            if h > 14.0 && !bare {
                let crown = self.crown_at(x + s * h, z + c * h);
                if crown != 0.0 {
                    t = t.max((crown + 0.8 - y) / h);
                }
            }
            slope[i] = t as f32;
        }
        let mut e = el;
        while e < STEEPEST {
            let i = (cos(e) * d / STEP).floor() as usize;
            if tan(e) >= slope[i.min(slope.len() - 1)] as f64 {
                return e;
            }
            e += 0.015;
        }
        STEEPEST
    }
    /// How much of the picture (28 degrees high, 16:10) roofs and treetops hide between the camera and the spot.
    pub fn hidden(&self, cx: &Ctx, p: P3, az: f64, el: f64, d: f64) -> P2 {
        const HALF: f64 = 0.249;
        let (s, c, ce, se) = (sin(az), cos(az), cos(el), sin(el));
        let eye = [p[0] + s * ce * d, p[1] + se * d, p[2] + c * ce * d];
        let (mut roof, mut leaf, mut all) = (0.0, 0.0, 0.0);
        for (i, j) in (-3..=3).flat_map(|i| (-4..=1).map(move |j| (i as f64, j as f64))) {
            let (u, v) = (i / 3.4 * HALF * 1.6, (j + 0.4) / 4.0 * HALF);
            let ray = [-s * ce + c * u - s * se * v, -se + ce * v, -c * ce - s * u - c * se * v];
            let weight = 1.0 - i.abs() * 0.12;
            all += weight;
            if ray[1] > -0.05 {
                continue;
            }
            let end = ((p[1] - eye[1]) / ray[1]).min(d * 0.94);
            let n = (end / 3.2).ceil();
            for k in 1..n as i32 {
                let t = end * k as f64 / n;
                let [x, y, z] = std::array::from_fn(|i| eye[i] + ray[i] * t);
                if t < end * 0.86 && self.tall_at(cx, x, z) + 2.8 > y {
                    roof += weight;
                    break;
                }
                let crown = self.crown_at(x, z);
                if crown > y && crown - 7.0 < y {
                    leaf += weight * (1.0 - 0.6 * t / d);
                    break;
                }
            }
        }
        [roof / all, leaf / all]
    }
    /// How much foliage hangs in the way.
    pub fn leaves(&self, p: P3, az: f64, el: f64, d: f64) -> f64 {
        let ([x, y, z], s, c, t) = (p, sin(az), cos(az), tan(el));
        let end = (d * cos(el)).min(48.0);
        let mut n = 0.0;
        for h in (1..16).map(|i| i as f64 * 3.0).take_while(|h| *h < end) {
            for (w, share) in [(-0.16, 0.6), (0.0, 1.0), (0.16, 0.6)] {
                let crown = self.crown_at(x + s * h + c * w * h, z + c * h - s * w * h);
                let ray = y + t * h;
                if crown > ray && crown - 8.5 < ray {
                    n += share;
                }
            }
        }
        n
    }
    /// Of the directions near the present one, the one with the clearest view of a spot.
    pub fn facing(&self, cx: &Ctx, p: P3, az: f64, el: f64, d: f64, how: Facing) -> f64 {
        let cost = |a: f64| {
            let climb = (self.sight(cx, p, a, el, d, false) - el.max(how.top)).max(0.0) * 2.2;
            let foliage = if how.leafy > 0.0 { self.leaves(p, a, el, d) * how.leafy } else { 0.0 };
            climb + wrap(a - az).abs() * how.calm + foliage
        };
        let (mut best, mut low) = (az, 1e9);
        for i in 0..how.n {
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let a = az + side * i.div_ceil(2) as f64 * 0.262;
            let c = cost(a);
            if c < low - 1e-3 {
                (low, best) = (c, a);
            }
        }
        how.now.filter(|&a| cost(a) < low + 0.12).unwrap_or(best)
    }
}
