//! Shapes on their way to the graphics card: a few big buffers hold the corners of all of them.

use std::cmp::Reverse;
use std::f64::consts::TAU;
use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use tabletop_gen::builder::{Buf, Vertex};
use tabletop_gen::draw::*;
use wgpu::BufferUsages;

use crate::gpu::*;
use crate::math::*;

/// A ball round something.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ball {
    pub p: P3,
    pub r: f64,
}
impl Ball {
    /// Round all these places.
    pub fn round(points: impl Iterator<Item = [f32; 3]> + Clone) -> Self {
        let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in points.clone() {
            for k in 0..3 {
                low[k] = low[k].min(p[k].into());
                high[k] = high[k].max(p[k].into());
            }
        }
        let p: P3 = std::array::from_fn(|k| (low[k] + high[k]) / 2.0);
        Self { p, r: points.map(|q| length(sub(q.map(f64::from), p))).fold(0.0, f64::max) }
    }
    /// The same ball round something that has been moved, turned and stretched.
    pub fn placed(&self, at: &Placed) -> Self {
        let m = at.m.map(|r| r.map(f64::from));
        let p = m.map(|r| r[0] * self.p[0] + r[1] * self.p[1] + r[2] * self.p[2] + r[3]);
        let stretch = (0..3).map(|k| m[0][k] * m[0][k] + m[1][k] * m[1][k] + m[2][k] * m[2][k]);
        Self { p, r: self.r * stretch.fold(0.0, f64::max).sqrt() }
    }
}

/// Which part of the buffers a shape takes up.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub indices: Range<u32>,
    pub base: i32,
    /// how many corners it has
    pub corners: u32,
}

/// Walls are sorted by the way they face, into this many directions.
const WAYS: usize = 16;
/// What leans more than this is no wall.
const LEAN: f64 = 0.1;

/// In which order the triangles of a block are drawn.
#[derive(Clone, Copy, PartialEq)]
pub enum Order {
    /// As they come: of two in the same place the last one is to be seen.
    Given,
    /// For piles, the other way round: the first one is to be seen, and what lies below it need not be painted.
    TopDown,
    /// For houses. Walls are sorted by the way they face, so that those facing away can be left out. Whoever sees a wall
    /// sees those that stand further out in front of it, and looks down on roofs, so that further out means nearer from
    /// all sides. Of two in the same place the last one comes first, too.
    OutsideIn,
}

/// A shape that stays where it is.
pub struct Block {
    pub ball: Ball,
    base: i32,
    corners: u32,
    /// where in the indices each direction of walls begins; all the rest comes first
    starts: [u32; WAYS + 2],
}
impl Block {
    /// All of it.
    pub fn shape(&self) -> Shape {
        Shape { indices: self.starts[0]..self.starts[WAYS + 1], base: self.base, corners: self.corners }
    }
    /// Draws what may be seen from here, or all of it.
    pub fn draw(&self, pass: &mut wgpu::RenderPass, eye: Option<P3>) {
        self.parts(eye, |part| pass.draw_indexed(part, self.base, 0..1));
    }
    fn parts(&self, eye: Option<P3>, mut draw: impl FnMut(Range<u32>)) {
        let (mut from, end) = (self.starts[0], self.starts[WAYS + 1]);
        if let Some(eye) = eye {
            for i in 1..=WAYS {
                if self.faces_away(i, eye) {
                    if self.starts[i] > from {
                        draw(from..self.starts[i]);
                    }
                    from = self.starts[i + 1];
                }
            }
        }
        if end > from {
            draw(from..end);
        }
    }
    /// Whether no wall that faces this way can be seen from the eye.
    fn faces_away(&self, way: usize, eye: P3) -> bool {
        let v = sub(eye, self.ball.p);
        let ways = WAYS as f64;
        // the angle between the eye and the nearest direction that counts as this way
        let off = (v[2].atan2(v[0]) / TAU * ways - (way as f64 - 0.5)).rem_euclid(ways);
        let c = ((off.min(ways - off) - 0.5).max(0.0) / ways * TAU).cos();
        let upright = (1.0 - LEAN * LEAN).sqrt();
        v[0].hypot(v[2]) * c * if c < 0.0 { upright } else { 1.0 } + v[1].abs() * LEAN + self.ball.r < 0.0
    }
}

/// All that is known of a corner besides its place.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Finish {
    pub nor: [i8; 4],
    pub uv: [f32; 2],
    pub mat: [u8; 4],
    pub col: [u8; 4],
}
/// The same for trees.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Bark {
    pub nor: [f32; 3],
    pub uv: [f32; 2],
}

/// Corners of one kind: their places lie apart from the rest, because shadows need nothing else.
struct Corners<T> {
    places: Vec<[f32; 3]>,
    rest: Vec<T>,
}
impl<T: bytemuck::NoUninit> Corners<T> {
    fn filled(&self, gpu: &Gpu, label: &str) -> [wgpu::Buffer; 2] {
        let [places, rest] = [for_rays(gpu, BufferUsages::BLAS_INPUT), for_rays(gpu, BufferUsages::STORAGE)];
        [
            gpu.filled(label, BufferUsages::VERTEX | places, &self.places),
            gpu.filled(label, BufferUsages::VERTEX | rest, &self.rest),
        ]
    }
}
/// What a buffer is needed for only where rays are traced.
fn for_rays(gpu: &Gpu, usage: BufferUsages) -> BufferUsages {
    if gpu.traces() {
        usage
    } else {
        BufferUsages::empty()
    }
}

/// Collects shapes for the big buffers.
pub struct Shapes {
    solid: Corners<Finish>,
    trees: Corners<Bark>,
    leaves: Vec<LeafVertex>,
    indices: Vec<u32>,
}
/// The big buffers. Like all of the city, they are given back at once: a browser would keep them until it cleans up.
pub struct Buffers {
    pub solid: [wgpu::Buffer; 2],
    pub trees: [wgpu::Buffer; 2],
    pub leaves: wgpu::Buffer,
    pub indices: wgpu::Buffer,
}
impl Drop for Buffers {
    fn drop(&mut self) {
        let all = [&self.solid[0], &self.solid[1], &self.trees[0], &self.trees[1], &self.leaves, &self.indices];
        all.into_iter().for_each(wgpu::Buffer::destroy);
    }
}
impl Shapes {
    /// With room for these, so that the long lists need not be copied while they grow.
    pub fn with_room<'a>(expected: impl Iterator<Item = &'a Buf> + Clone) -> Self {
        let corners = expected.clone().map(|b| b.v.len()).sum();
        Self {
            solid: Corners { places: Vec::with_capacity(corners), rest: Vec::with_capacity(corners) },
            trees: Corners { places: vec![], rest: vec![] },
            leaves: vec![],
            indices: Vec::with_capacity(expected.map(|b| b.idx.len()).sum()),
        }
    }
    pub fn filled(&self, gpu: &Gpu) -> Buffers {
        let indices = BufferUsages::INDEX | for_rays(gpu, BufferUsages::BLAS_INPUT | BufferUsages::STORAGE);
        Buffers {
            solid: self.solid.filled(gpu, "corners"),
            trees: self.trees.filled(gpu, "corners of trees"),
            leaves: gpu.filled("leaves", BufferUsages::VERTEX, &self.leaves),
            indices: gpu.filled("indices", indices, &self.indices),
        }
    }
    /// Where the corners of a shape lie, one by one.
    pub fn places(&self, shape: &Shape) -> &[[f32; 3]] {
        &self.solid.places[shape.base as usize..][..shape.corners as usize]
    }
    /// Those of all shapes, like those of `Buffers::solid`.
    pub fn all_places(&self) -> &[[f32; 3]] {
        &self.solid.places
    }
    /// The corners of its triangles, as numbers in the list of its own corners.
    pub fn indices(&self, shape: &Shape) -> &[u32] {
        &self.indices[shape.indices.start as usize..shape.indices.end as usize]
    }
    pub fn finishes(&self, shape: &Shape) -> &[Finish] {
        &self.solid.rest[shape.base as usize..][..shape.corners as usize]
    }
    /// The same for leaves: where they are when they have come out.
    pub fn leaf_places(&self, shape: &Shape) -> Vec<[f32; 3]> {
        let leaves = &self.leaves[shape.base as usize..][..shape.corners as usize];
        leaves.iter().map(|l| std::array::from_fn(|k| l.pos[k] + l.off[k])).collect()
    }
    /// `base` and `corners`: where its corners begin in their list, and how many there are.
    fn list(&mut self, order: impl IntoIterator<Item = u32>, [base, corners]: [usize; 2]) -> Shape {
        let start = self.indices.len() as u32;
        self.indices.extend(order);
        Shape { indices: start..self.indices.len() as u32, base: base as i32, corners: corners as u32 }
    }
    fn corners<'a>(&mut self, all: impl Iterator<Item = &'a Vertex> + Clone) -> usize {
        let base = self.solid.places.len();
        self.solid.places.extend(all.clone().map(|v| v.pos));
        self.solid.rest.extend(all.map(|v| Finish { nor: v.nor, uv: v.uv, mat: v.mat, col: v.col }));
        base
    }
    pub fn solid(&mut self, b: &Buf) -> Shape {
        let base = self.corners(b.v.iter());
        self.list(b.idx.iter().copied(), [base, b.v.len()])
    }
    pub fn tree(&mut self, m: &Mesh<TreeVertex>) -> Shape {
        let base = self.trees.places.len();
        self.trees.places.extend(m.v.iter().map(|v| v.pos));
        self.trees.rest.extend(m.v.iter().map(|v| Bark { nor: v.nor, uv: v.uv }));
        self.list(m.idx.iter().copied(), [base, m.v.len()])
    }
    pub fn leaves(&mut self, m: &Mesh<LeafVertex>) -> Shape {
        let base = self.leaves.len();
        self.leaves.extend_from_slice(&m.v);
        self.list(m.idx.iter().copied(), [base, m.v.len()])
    }
    /// Something that stays where it is. Nothing if there is nothing in it.
    pub fn block(&mut self, b: &Buf, order: Order) -> Option<Block> {
        if b.is_empty() {
            return None;
        }
        let ball = Ball::round(b.v.iter().map(|v| v.pos));
        let mut facets: Vec<Facet> = b.idx.chunks_exact(3).map(|t| Facet::new(b, ball.p, t)).collect();
        match order {
            Order::Given => facets.iter_mut().for_each(|f| f.way = 0),
            Order::TopDown => {
                facets.iter_mut().for_each(|f| f.way = 0);
                facets.reverse();
            }
            Order::OutsideIn => facets = outside_in(&facets),
        }
        // corners in the order in which they are needed lie close together when they are read
        let mut numbers = vec![u32::MAX; b.v.len()];
        let mut used = vec![];
        for i in facets.iter_mut().flat_map(|f| &mut f.corners) {
            let number = &mut numbers[*i as usize];
            if *number == u32::MAX {
                *number = used.len() as u32;
                used.push(*i);
            }
            *i = *number;
        }
        let base = self.corners(used.iter().map(|i| &b.v[*i as usize]));
        let shape = self.list(facets.iter().flat_map(|f| f.corners), [base, used.len()]);
        let start = |way| shape.indices.start + 3 * facets.partition_point(|f| f.way < way as u32) as u32;
        Some(Block { ball, base: shape.base, corners: shape.corners, starts: std::array::from_fn(start) })
    }
}

/// A triangle that is to be sorted.
#[derive(Clone, Copy)]
struct Facet {
    corners: [u32; 3],
    /// The way it faces: 0 if it is no wall, else a number from 1 to `WAYS`, going round.
    way: u32,
    /// how far out its plane lies that way, seen from the middle
    out: f64,
}
impl Facet {
    fn new(b: &Buf, middle: P3, t: &[u32]) -> Self {
        let corners = [t[0], t[1], t[2]];
        let [p, q, r] = corners.map(|i| b.v[i as usize].pos.map(f64::from));
        let n = normal(cross(sub(q, p), sub(r, p)));
        let wall = n[1].abs() <= LEAN && length(n) > 0.5;
        let way = || (n[2].atan2(n[0]) / TAU * WAYS as f64).floor() as i32;
        let way = if wall { way().rem_euclid(WAYS as i32) as u32 + 1 } else { 0 };
        Self { corners, way, out: dot(n, sub(p, middle)) }
    }
}
/// See `Order::OutsideIn`.
fn outside_in(facets: &[Facet]) -> Vec<Facet> {
    // The way, how far in, and the place in the list make one number: numbers are sorted much faster than triangles.
    let key = |(i, f): (usize, &Facet)| {
        // read as whole numbers, floats of one sign are in order of their size
        let bits = f.out.to_bits();
        let depth = if f.out.is_sign_negative() { bits } else { !bits ^ (1 << 63) };
        u128::from(f.way) << 96 | u128::from(depth) << 32 | i as u128
    };
    let of = |key: &u128| facets[*key as u32 as usize];
    let mut order: Vec<u128> = facets.iter().enumerate().map(key).collect();
    order.sort_unstable();
    // planes that are the same but for rounding count as one
    let same_plane = |a: &u128, b: &u128| of(a).way == of(b).way && of(a).out - of(b).out <= 0.002;
    for plane in order.chunk_by_mut(same_plane) {
        plane.sort_unstable_by_key(|key| Reverse(*key as u32));
    }
    order.iter().map(of).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Eight-cornered blocks of many sizes and angles: no triangle that faces the eye is ever left out.
    #[test]
    fn no_wall_in_sight_is_left_out() {
        let mut b = Buf::default();
        for i in 0..60 {
            let (a, r, x) = (f64::from(i) * 0.77, 4.0 + f64::from(i % 7), f64::from(i % 10) * 30.0);
            let p = |k: i32, y: f64| {
                let a = a + f64::from(k) * TAU / 8.0;
                [(x + a.cos() * r) as f32, y as f32, (f64::from(i / 10) * 30.0 + a.sin() * r) as f32]
            };
            for k in 0..8 {
                let n = b.v.len() as u32;
                for pos in [p(k, 0.0), p(k, 20.0), p(k + 1, 20.0), p(k + 1, 0.0)] {
                    b.v.push(Vertex { pos, nor: [0; 4], uv: [0.0; 2], mat: [0; 4], col: [0; 4] });
                }
                b.idx.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
            }
        }
        let mut shapes = Shapes::with_room([&b].into_iter());
        let block = shapes.block(&b, Order::OutsideIn).unwrap();
        let parts = |eye| {
            let mut all = vec![];
            block.parts(Some(eye), |part| all.push(part));
            all
        };
        for i in 0..200 {
            let (a, d) = (f64::from(i) * 0.37, 60.0 + f64::from(i) * 9.0);
            let eye = [a.cos() * d, f64::from(i % 9) * 40.0, a.sin() * d];
            let drawn = parts(eye);
            for (k, t) in shapes.indices.chunks_exact(3).enumerate() {
                let [p, q, r] = [t[0], t[1], t[2]].map(|i| shapes.solid.places[i as usize].map(f64::from));
                let faces = dot(cross(sub(q, p), sub(r, p)), sub(eye, p)) > 0.0;
                let shown = drawn.iter().any(|d| d.contains(&(k as u32 * 3)));
                assert!(shown || !faces, "triangle {k} is missing from {eye:?}");
            }
        }
        let far = parts([9000.0, 10.0, 0.0]);
        let count: u32 = far.iter().map(|r| r.end - r.start).sum();
        assert!(count < b.idx.len() as u32 * 2 / 3, "{count} of {} are drawn from far away", b.idx.len());
    }

    /// Further out comes first. In the same plane the last one does.
    #[test]
    fn walls_are_sorted_from_the_outside_in() {
        let wall = |(i, (way, out)): (u32, (u32, f64))| Facet { corners: [i; 3], way, out };
        let walls = [(2, 1.0), (1, -3.0), (1, 5.0), (0, 0.0), (1, 5.001), (0, -0.0), (1, -2.0), (1, 5.004), (2, 7.0)];
        let sorted = outside_in(&(0..).zip(walls).map(wall).collect::<Vec<_>>());
        assert_eq!(sorted.iter().map(|f| f.corners[0]).collect::<Vec<_>>(), [5, 3, 7, 4, 2, 6, 1, 8, 0]);
    }
}
