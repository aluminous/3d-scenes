//! Nets in the making.

use super::hold::Hold;
use super::paint::Paint;
use super::{Net, Vertex};
use crate::builder::{M, byte};
use crate::math::{Vec3, round, sat};

/// How detailed a net is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Fine,
    Medium,
    Coarse,
    /// The coarse net with about half of its points left out, for somebody the height of a thumbnail.
    Sparse,
}

impl Detail {
    pub const ALL: [Detail; 4] = [Detail::Fine, Detail::Medium, Detail::Coarse, Detail::Sparse];

    /// One of three, for fine, medium and coarse nets.
    pub fn pick<T>(self, [fine, medium, coarse]: [T; 3]) -> T {
        match self {
            Detail::Fine => fine,
            Detail::Medium => medium,
            Detail::Coarse | Detail::Sparse => coarse,
        }
    }

    pub fn is_fine(self) -> bool {
        self == Detail::Fine
    }

    pub fn is_coarse(self) -> bool {
        matches!(self, Detail::Coarse | Detail::Sparse)
    }

    /// All of them, every second or every fourth, but always the first and the last.
    pub fn some<T: Copy>(self, all: &[T]) -> Vec<T> {
        let (step, last) = (self.pick([1, 2, 4]), all.len() - 1);
        all.iter().enumerate().filter(|&(i, _)| i % step == 0 || i == last).map(|(_, &v)| v).collect()
    }
}

/// A point of a net.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub at: Vec3,
    /// Which way the surface faces.
    pub normal: Vec3,
    /// How open to the light it is, from 0 to 1.
    pub open: f64,
    pub uv: [f64; 2],
    pub hold: Hold,
    /// See [`Vertex::bend`]. From 0 to 1.
    pub bend: f64,
}

/// A net in the making.
pub struct Draft {
    pub detail: Detail,
    net: Net,
}

impl Draft {
    pub fn new(detail: Detail) -> Self {
        Self { detail, net: Net::default() }
    }

    pub fn finish(self) -> Net {
        self.net
    }

    /// The number that the next point will have.
    pub fn next(&self) -> u32 {
        self.net.verts.len() as u32
    }

    /// Where a point is.
    pub fn at(&self, point: u32) -> Vec3 {
        Vec3::from_array(self.net.verts[point as usize].pos.map(f64::from))
    }

    /// Adds a point.
    pub fn point(&mut self, p: &Point, paint: Paint) {
        let (part, style) = paint.look.numbers();
        self.net.verts.push(Vertex {
            pos: p.at.as_vec3().into(),
            normal: p.normal.to_array().map(|c| round(c * 127.) as i8),
            open: byte(127. * sat(p.open)),
            uv: p.uv.map(|v| v as f32),
            tag: f32::from(paint.tag),
            one: 1.,
            mat: M::Body as u8,
            part,
            bend: byte(255. * p.bend),
            style,
            bones: p.hold.bones.map(|b| b as u8),
            share: byte(255. * p.hold.share),
            unused: 0,
        });
    }

    pub fn triangle(&mut self, corners: [u32; 3]) {
        self.net.index.extend(corners);
    }

    /// Joins `rows` of points, the first of which has the number `first`, by two triangles for every four of them.
    /// `across`: how many points there are in a row. If the rows `close`, the last point of each is joined to the
    /// first.
    pub fn weave(&mut self, first: u32, rows: usize, across: usize, close: bool) {
        let (rows, across) = (rows as u32, across as u32);
        for row in 1..rows {
            let start = first + (row - 1) * across;
            for j in 0..if close { across } else { across - 1 } {
                let (a, b) = (start + j, start + (j + 1) % across);
                self.triangle([a, b, b + across]);
                self.triangle([a, b + across, a + across]);
            }
        }
    }
}
