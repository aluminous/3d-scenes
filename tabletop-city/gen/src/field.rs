//! Rasters of numbers over the plan: heights, distances to the shore, and the like.

use crate::math::*;

/// A raster of numbers, read with bilinear filtering.
#[derive(Clone, Debug, Default)]
pub struct Field {
    pub x0: f64,
    pub z0: f64,
    pub cell: f64,
    pub nx: usize,
    pub nz: usize,
    pub a: Vec<f32>,
}

/// Where a raster lies: its first corner, the side of a cell, and how many numbers there are along x and z.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub x0: f64,
    pub z0: f64,
    pub cell: f64,
    pub nx: usize,
    pub nz: usize,
}

impl Field {
    pub fn new(Frame { x0, z0, cell, nx, nz }: Frame, fill: f64) -> Self {
        Self { x0, z0, cell, nx, nz, a: vec![fill as f32; nx * nz] }
    }
    /// The number at a spot. Beyond the edge it is that of the edge.
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let n = self.nx;
        let mut u = clamp((x - self.x0) / self.cell, 0.0, n as f64 - 1.001);
        let mut v = clamp((z - self.z0) / self.cell, 0.0, self.nz as f64 - 1.001);
        let (i, j) = (u as usize, v as usize);
        let k = j * n + i;
        u -= i as f64;
        v -= j as f64;
        let a = |k: usize| self.a[k] as f64;
        (a(k) * (1.0 - u) + a(k + 1) * u) * (1.0 - v) + (a(k + n) * (1.0 - u) + a(k + n + 1) * u) * v
    }
    /// The nearest number, without filtering.
    pub fn near(&self, x: f64, z: f64) -> f64 {
        let i = clamp(round((x - self.x0) / self.cell), 0.0, self.nx as f64 - 1.0) as usize;
        let j = clamp(round((z - self.z0) / self.cell), 0.0, self.nz as f64 - 1.0) as usize;
        self.a[j * self.nx + i] as f64
    }
    /// Whether a spot lies on the raster, more than m metres from its edge.
    pub fn holds(&self, x: f64, z: f64, m: f64) -> bool {
        let inside = |v: f64, v0: f64, n: usize| v > v0 + m && v < v0 + (n as f64 - 1.0) * self.cell - m;
        inside(x, self.x0, self.nx) && inside(z, self.z0, self.nz)
    }
    /// Where number k of the raster lies.
    pub fn spot(&self, k: usize) -> P2 {
        [self.x0 + (k % self.nx) as f64 * self.cell, self.z0 + (k / self.nx) as f64 * self.cell]
    }
    /// Direction in which the numbers rise.
    pub fn grad(&self, x: f64, z: f64) -> P2 {
        let e = self.cell * 0.8;
        let gx = self.at(x + e, z) - self.at(x - e, z);
        let gz = self.at(x, z + e) - self.at(x, z - e);
        let l = or1(hypot(gx, gz));
        [gx / l, gz / l]
    }
    /// Lowers every number near the line a→b to its distance from that line; `hit` hears of every number it lowered.
    pub fn stamp(&mut self, a: P2, b: P2, reach: f64, mut hit: impl FnMut(usize)) {
        let (cell, nx) = (self.cell, self.nx);
        let lo = |p: f64, q: f64, o: f64| ((p.min(q) - reach - o) / cell).ceil().max(0.0) as i32;
        let hi = |p: f64, q: f64, o: f64, n: usize| ((p.max(q) + reach - o) / cell).floor().min(n as f64 - 1.0) as i32;
        let (i0, i1) = (lo(a[0], b[0], self.x0), hi(a[0], b[0], self.x0, nx));
        let (j0, j1) = (lo(a[1], b[1], self.z0), hi(a[1], b[1], self.z0, self.nz));
        for j in j0..=j1 {
            let z = self.z0 + j as f64 * cell;
            for i in i0..=i1 {
                let (_, [dx, dz]) = closest(a, b, [self.x0 + i as f64 * cell, z]);
                let k = j as usize * nx + i as usize;
                let old = self.a[k] as f64;
                // most numbers are lower already, which shows without a root
                if dx * dx + dz * dz > old * old * 1.000001 {
                    continue;
                }
                let d = hypot(dx, dz);
                if d < old {
                    self.a[k] = d as f32;
                    hit(k);
                }
            }
        }
    }
}
