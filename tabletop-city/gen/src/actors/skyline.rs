//! A map of heights: ground and roofs as seen from above.

use crate::prelude::*;

/// Points along one side, and the side in metres.
const N: usize = 768;
const SIDE: f64 = 5376.0;
/// Points for one metre.
const DENSE: f64 = N as f64 / SIDE;
/// Heights are stored as shares of this.
const TALLEST: f64 = 360.0;

/// The skyline seen from above, for shade between buildings and reflections in glass.
#[derive(Clone, Debug, Default)]
pub struct HeightMap {
    /// points along one side
    pub n: usize,
    pub x0: f64,
    pub z0: f64,
    pub side: f64,
    /// height of roofs or ground in metres
    pub roof: Vec<f32>,
    /// For the shaders, four half floats to the point: that height, the same softened, height of the ground, 1.
    /// All heights are divided by 360.
    pub half: Vec<u16>,
}

pub fn height_map(city: &City, cx: &Ctx) -> HeightMap {
    step!("heightTexture", HeightMap::default());
    let country = cx.river.is_none();
    let z0 = if country { -3088.0 } else { -3900.0 };
    let mut map = HeightMap { n: N, x0: -SIDE / 2.0, z0, side: SIDE, roof: vec![0.0; N * N], half: Vec::new() };
    let mut ground = vec![0f32; N * N];
    if country {
        for (q, ground) in ground.iter_mut().enumerate() {
            let [x, z] = map.spot(q % N, q / N);
            let y = if cx.d.at(x, z) <= 0.0 { city.sea } else { cx.ground(x, z) };
            *ground = y as f32;
            map.roof[q] = y.max(0.0) as f32;
        }
    }
    for top in &city.tops {
        map.raise(top);
    }
    // how far houses stand above the ground
    let above = |(roof, g): (&f32, &f32)| (f64::from(*roof) - f64::from(*g).max(0.0)).min(90.0) as f32;
    let soft = soften(map.roof.iter().zip(&ground).map(above).collect());
    let share = |v: f64| to_half(v / TALLEST);
    let inner = 2..=N - 3;
    map.half = (0..N * N)
        .flat_map(|q| {
            let [mut roof, mut soft, ground] = [map.roof[q], soft[q], ground[q]].map(f64::from);
            if !inner.contains(&(q % N)) || !inner.contains(&(q / N)) {
                (roof, soft) = (0.0, if country { 0.0 } else { 8.0 }); // goes on beyond the map
            }
            [share(roof), share(soft), share(ground), to_half(1.0)]
        })
        .collect();
    map
}

impl HeightMap {
    /// The middle of a point's square.
    fn spot(&self, i: usize, j: usize) -> P2 {
        [(i as f64 + 0.5) / DENSE + self.x0, (j as f64 + 0.5) / DENSE + self.z0]
    }
    /// Height of the roof or the ground at a spot.
    pub fn at(&self, cx: &Ctx, x: f64, z: f64) -> f64 {
        let (i, j) = (((x - self.x0) * DENSE).floor(), ((z - self.z0) * DENSE).floor());
        let inside = 0.0..self.n as f64;
        if inside.contains(&i) && inside.contains(&j) {
            return f64::from(self.roof[j as usize * self.n + i as usize]);
        }
        if cx.river.is_some() {
            0.0
        } else {
            cx.relief(x, z).max(0.0)
        }
    }
    /// Raises the map to the top of something solid.
    fn raise(&mut self, top: &Top) {
        let (mut lo, mut hi) = ([1e9f64; 2], [-1e9f64; 2]);
        for q in &top.p {
            for k in 0..2 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        let first = |v: f64| (v * DENSE).floor().max(0.0) as usize;
        let last = |v: f64| (v * DENSE).ceil().min(N as f64 - 1.0);
        let (i1, j1) = (last(hi[0] - self.x0), last(hi[1] - self.z0));
        if i1 < 0.0 || j1 < 0.0 {
            return;
        }
        for j in first(lo[1] - self.z0)..=j1 as usize {
            for i in first(lo[0] - self.x0)..=i1 as usize {
                let [x, z] = self.spot(i, j);
                let roof = &mut self.roof[j * N + i];
                if f64::from(*roof) < top.y && inside_poly(&top.p, x, z) {
                    *roof = top.y as f32;
                }
            }
        }
    }
}

/// Blurs a map of N by N points three times over seven points, along both sides.
fn soften(mut a: Vec<f32>) -> Vec<f32> {
    let mut t = vec![0f32; N * N];
    for _ in 0..3 {
        for j in 0..N {
            blur(&a, &mut t, j * N, 1);
        }
        for i in 0..N {
            blur(&t, &mut a, i, N);
        }
    }
    a
}
/// Averages one line of a map, whose points begin at `from` and lie `step` apart.
fn blur(a: &[f32], to: &mut [f32], from: usize, step: usize) {
    const R: usize = 3;
    let at = |i: usize| f64::from(a[from + i.min(N - 1) * step]);
    // three points before the first one count as the first
    let mut sum = 0.0;
    for i in 0..=2 * R {
        sum += at(i.saturating_sub(R));
    }
    for i in 0..N {
        to[from + i * step] = (sum / (2 * R + 1) as f64) as f32;
        sum += at(i + R + 1) - at(i.saturating_sub(R));
    }
}
