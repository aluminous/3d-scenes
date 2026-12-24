//! The leaves of the trees, put in order so that the nearest are drawn first: what they hide need not be painted then.

use crate::gpu::Gpu;
use crate::ground::widen;
use crate::math::*;
use crate::props::Herd;
use wgpu::Buffer;

pub struct Crown {
    /// A box round it: its lower, then its upper corner.
    pub bounds: [V3; 2],
    /// The middle of each cluster of leaves.
    clusters: Vec<V3>,
    orders: [Order; 2],
}

/// The same leaves for the page and for the shadow maps.
struct Order {
    herd: Herd,
    /// Where its triangles begin in the buffer.
    first: u32,
    /// From where they were seen when they were put in order.
    from: V3,
}

impl Crown {
    /// `herds`: for the page and for the shadow maps, and where their triangles begin.
    pub fn new(clusters: Vec<V3>, herds: [(Herd, u32); 2]) -> Self {
        let mut bounds = [[1e9; 3], [-1e9; 3]];
        for &p in &clusters {
            widen(&mut bounds, p);
        }
        let orders = herds.map(|(herd, first)| Order { herd, first, from: [f64::NAN; 3] });
        Self { bounds, clusters, orders }
    }

    pub fn middle(&self) -> V3 {
        mul(add(self.bounds[0], self.bounds[1]), 0.5)
    }

    /// `shadow`: what goes into the shadow maps.
    pub fn herd(&self, shadow: bool) -> &Herd {
        &self.orders[usize::from(shadow)].herd
    }

    /// Puts the leaves in order again where they are seen from another side by now. `index`: the buffer with their triangles.
    pub fn sort(&mut self, gpu: &Gpu, index: &Buffer, eye: V3, light: V3) {
        let middle = self.middle();
        for (order, from) in self.orders.iter_mut().zip([eye, add(middle, mul(light, 1000.))]) {
            if len(sub(from, order.from)) < 0.15 * len(sub(from, middle)) {
                continue;
            }
            order.from = from;
            let away = |&p: &V3| {
                let v = sub(p, from);
                dot(v, v)
            };
            let mut nearest: Vec<(f64, u32)> = self.clusters.iter().map(away).zip(0..).collect();
            nearest.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            // four corners to a cluster (`sprays`)
            let triangles: Vec<[u32; 6]> =
                nearest.iter().map(|&(_, i)| [0, 1, 2, 0, 2, 3].map(|corner| i * 4 + corner)).collect();
            gpu.queue.write_buffer(index, u64::from(order.first) * 4, bytemuck::cast_slice(&triangles));
        }
    }
}
