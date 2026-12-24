//! Visibility: frustum tests, solid occluders and detail levels, on the CPU.
use crate::mesh::bounds;
use crate::world::{Ground, Kind, Obb, WATER_Y, World, YARD};
use glam::{Vec3, vec3};
use std::ops::Range;

#[derive(Clone, Copy, Debug)]
pub struct Batch {
    pub kind: Kind,
    pub mesh: u32,
    pub lod: u8,
    pub first: u32,
    pub count: u32,
}

/// Camera frustum in basis form.
pub struct Eye {
    pub pos: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
    pub tx: f32,
    pub ty: f32,
}

impl Eye {
    pub fn sees(&self, c: Vec3, r: f32) -> bool {
        let v = c - self.pos;
        let z = v.dot(self.fwd);
        z > -r
            && v.dot(self.right).abs() < z * self.tx + r * (1.0 + self.tx * self.tx).sqrt()
            && v.dot(self.up).abs() < z * self.ty + r * (1.0 + self.ty * self.ty).sqrt()
    }
    /// Could a ball moving from `c` along `path` come into view? May say yes too
    /// often, never no wrongly: it must stay outside one and the same plane.
    fn meets(&self, c: Vec3, r: f32, path: Vec3) -> bool {
        let at = |p: Vec3| {
            let v = p - self.pos;
            let (x, y, z) = (v.dot(self.right), v.dot(self.up), v.dot(self.fwd));
            [-z, x - z * self.tx, -x - z * self.tx, y - z * self.ty, -y - z * self.ty]
        };
        let (kx, ky) = ((1.0 + self.tx * self.tx).sqrt(), (1.0 + self.ty * self.ty).sqrt());
        let (a, b) = (at(c), at(c + path));
        [1.0, kx, kx, ky, ky].iter().enumerate().all(|(i, k)| a[i].min(b[i]) < r * k)
    }
}

/// Sun-aligned box of one shadow cascade.
#[derive(Clone, Copy, Default)]
pub struct Slab {
    pub c: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub away: Vec3,
    pub half: f32,
    pub front: f32,
}

impl Slab {
    fn sees(&self, c: Vec3, r: f32) -> bool {
        let v = c - self.c;
        v.dot(self.right).abs() < self.half + r
            && v.dot(self.up).abs() < self.half + r
            && v.dot(self.away) - r < self.front
    }
}

/// What one shadow map needs to know to choose its casters.
pub struct Sun<'a> {
    pub slab: &'a Slab,
    /// Detail multiplier; 0 = always the coarsest level.
    pub detail: f32,
    /// The smallest radius and height worth a shadow.
    pub least: (f32, f32),
    /// Leave out what cannot throw its shadow into view.
    pub in_view: bool,
}

pub enum View<'a> {
    Eye(&'a Blind),
    Sun(Sun<'a>),
}

/// Volumes hidden behind the nearest big boxes.
#[derive(Default)]
pub struct Blind {
    hulls: Vec<Vec<(Vec3, f32)>>,
}

impl Blind {
    pub fn new(eye: &Eye, solids: &[Obb]) -> Self {
        let mut pick: Vec<(f32, usize)> = solids
            .iter()
            .enumerate()
            // a viewer inside or touching a box cannot use it
            .filter(|(_, b)| !b.holds(eye.pos, 0.12) && eye.sees(b.c, b.h.length()))
            .map(|(k, b)| {
                ((b.h.x * b.h.y).max(b.h.z * b.h.y).max(b.h.x * b.h.z) / (b.c - eye.pos).length_squared().max(1.0), k)
            })
            .collect();
        pick.sort_by(|a, b| b.0.total_cmp(&a.0));
        pick.truncate(14);
        let hulls = pick.iter().map(|&(_, k)| hull(eye.pos, &solids[k])).collect();
        Self { hulls }
    }
    pub fn hides(&self, c: Vec3, r: f32) -> bool {
        self.hulls.iter().any(|h| h.iter().all(|(n, d)| n.dot(c) - d >= r))
    }
}

/// Inward planes of the shadow a box casts from a point.
fn hull(eye: Vec3, b: &Obb) -> Vec<(Vec3, f32)> {
    let mut out = Vec::with_capacity(9);
    let l = b.local(eye);
    let mut front = [false; 6];
    for k in 0..3 {
        for (s, f) in [(1.0f32, k * 2), (-1.0, k * 2 + 1)] {
            if l[k] * s > b.h[k] {
                front[f] = true;
                let n = -b.ax[k] * s;
                out.push((n, n.dot(b.c + b.ax[k] * (s * b.h[k]))));
            }
        }
    }
    for k in 0..3 {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        for si in [1.0f32, -1.0] {
            for sj in [1.0f32, -1.0] {
                let fi = front[i * 2 + (si < 0.0) as usize];
                let fj = front[j * 2 + (sj < 0.0) as usize];
                if fi == fj {
                    continue;
                }
                let e = b.c + b.ax[i] * (si * b.h[i]) + b.ax[j] * (sj * b.h[j]);
                let mut n = b.ax[k].cross(e - eye).normalize_or_zero();
                if n.dot(b.c - eye) < 0.0 {
                    n = -n;
                }
                out.push((n, n.dot(eye)));
            }
        }
    }
    out
}

const LEVELS: usize = 4;

#[derive(Default)]
pub struct Sorter {
    buckets: Vec<Vec<(f32, u32)>>,
}

impl Sorter {
    /// Bucket visible objects by mesh and detail level and append their instance
    /// ids; the viewer's own come nearest first. `detail` scales with quality and zoom.
    pub fn gather(
        &mut self,
        world: &World,
        eye: &Eye,
        view: View,
        detail: f32,
        ids: &mut Vec<u32>,
        out: &mut Vec<Batch>,
    ) {
        let defs = &world.bank.defs;
        self.buckets.resize_with(defs.len() * LEVELS, Vec::new);
        for b in &mut self.buckets {
            b.clear();
        }
        for o in &world.objs {
            if !o.show {
                continue;
            }
            let d = &defs[o.mesh as usize];
            let r = o.r + o.sway;
            let k = match &view {
                View::Eye(blind) => {
                    if !eye.sees(o.c, r) || blind.hides(o.c, r) {
                        continue;
                    }
                    1.0
                }
                View::Sun(s) => {
                    if !o.cast || o.r < s.least.0 || d.tall * o.r < s.least.1 * d.r || !s.slab.sees(o.c, r) {
                        continue;
                    }
                    // follow the shadow down to the ground
                    let path = s.slab.away * ((o.c.y + r + 0.5) / (-s.slab.away.y).max(0.02));
                    if s.in_view && !eye.meets(o.c, r + 0.1, path) {
                        continue;
                    }
                    s.detail
                }
            };
            let dist = ((o.c - eye.pos).length() - o.r * 0.6).max(0.05);
            let jit = 0.88 + 0.24 * ((o.inst.wrapping_mul(2654435761) >> 16) as f32 / 65535.0);
            let app = o.r / dist * detail;
            // the far map stays while the visitor walks on, so nothing is too small for it
            if app < d.fade * jit && !matches!(&view, View::Sun(s) if !s.in_view) {
                continue;
            }
            let lod = d.steps.iter().filter(|s| app * k * jit <= **s).count();
            self.buckets[o.mesh as usize * LEVELS + lod.min(d.lods.len() - 1)].push((dist, o.inst));
        }
        for (k, b) in self.buckets.iter_mut().enumerate() {
            if b.is_empty() {
                continue;
            }
            if matches!(view, View::Eye(_)) {
                b.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            }
            out.push(Batch {
                kind: defs[k / LEVELS].kind,
                mesh: (k / LEVELS) as u32,
                lod: (k % LEVELS) as u8,
                first: ids.len() as u32,
                count: b.len() as u32,
            });
            ids.extend(b.iter().map(|x| x.1));
        }
    }
}

/// A piece of the ground: a ball around it and its run of indices.
pub struct Patch {
    pub c: Vec3,
    pub r: f32,
    pub i: Range<u32>,
}

/// Sort the triangles of the ground into patches that can be left out one by one.
pub fn patches(g: &Ground) -> (Vec<u32>, Vec<Patch>) {
    // the shader lifts drowned ground to the water, and rain lifts that a little
    let at = |k: &u32| {
        let [x, y, z] = g.v[*k as usize].pos;
        vec3(x, y.max(WATER_Y), z)
    };
    let mut bins = vec![vec![]; 65];
    for t in g.i.chunks_exact(3) {
        let c = (at(&t[0]) + at(&t[1]) + at(&t[2])) / 3.0;
        let (x, z) = ((c.x - YARD[0]) / YARD[2], (c.z - YARD[1]) / YARD[3]);
        let inside = x.min(z) > 0.0 && x.max(z) < 1.0;
        bins[if inside { 1 + (x * 8.0) as usize + (z * 8.0) as usize * 8 } else { 0 }].extend(t);
    }
    let mut end = 0;
    let list = bins
        .iter()
        .map(|b| {
            let (c, r) = bounds(b.iter().map(|k| at(k).into()));
            let start = end;
            end += b.len() as u32;
            Patch { c, r: r + 0.05, i: start..end }
        })
        .collect();
    (bins.concat(), list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Builder;

    #[test]
    fn a_patch_of_ground_holds_all_its_corners() {
        let yard = Builder::new(true).finish();
        let g = &yard.world.ground;
        let (soil, list) = patches(g);
        assert_eq!((soil.len(), list.last().unwrap().i.end), (g.i.len(), g.i.len() as u32));
        for p in &list {
            for k in &soil[p.i.start as usize..p.i.end as usize] {
                let [x, y, z] = g.v[*k as usize].pos;
                // dry, and as high as rain lifts the water
                for water in [WATER_Y, WATER_Y + 0.026] {
                    assert!(vec3(x, y.max(water), z).distance(p.c) <= p.r);
                }
            }
        }
    }
}
