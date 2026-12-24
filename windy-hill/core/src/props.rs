//! All that stands about in copies: rocks, trunks, foliage. Every pass leaves out what it cannot see, and draws the rest as finely
//! as it is large on the page.

use crate::math::*;
use std::ops::Range;

/// One copy of a model: where it is, and four numbers of its own. The last numbers of the columns of its pose say for a rock which
/// carving it is from, how far it has taken the shape of its next coarser level, nothing, and what one unit of its corners measures.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Copied {
    pub pose: Mat4,
    pub own: [f32; 4],
}

impl Copied {
    /// For a rock: its corners are kept from -1 to 1.
    pub fn rock(mut self, unit: f64, carving: usize) -> Self {
        (self.pose[3], self.pose[15]) = (carving as f32, unit as f32);
        self
    }

    pub fn place(&self) -> V3 {
        [self.pose[12], self.pose[13], self.pose[14]].map(f64::from)
    }
}

/// A piece of the shared buffers: triangles, and where their corners begin. Of a rock: patches of triangles (`patches.rs`).
#[derive(Clone)]
pub struct Part {
    pub index: Range<u32>,
    pub base: i32,
}

/// The last part of the range of each level, in which it takes the shape of the next one: from here to 1.
const MORPH: f64 = 0.75;

/// A model and all its copies.
pub struct Herd {
    copies: Vec<Copied>,
    /// The middle and the radius of a ball round each.
    balls: Vec<(V3, f64)>,
    /// From fine to coarse, each with half as many points along an edge as the one before.
    levels: Vec<Part>,
    /// Radius in pixels above which it takes the finest one. Down to half of that the next will do, and so on.
    fine: f64,
    /// Radius on the page below which it is not drawn at all.
    least: f64,
}

/// Something to be drawn: a part, and which copies.
pub struct Draw {
    pub part: Part,
    pub copies: Range<u32>,
}

/// Who is looking.
pub struct Sight<S> {
    /// Can this ball be seen?
    pub seen: S,
    pub from: V3,
    /// Angle of one pixel of the page.
    pub pixel: f64,
    /// Width in metres of one pixel of the shadow map that is drawn. 0 for the page.
    pub grain: f64,
    /// Radius in metres below which nothing is drawn.
    pub least: f64,
}

impl Herd {
    /// `reach`: radius of a ball round the origin of the model that holds it all.
    pub fn new(levels: Vec<Part>, reach: f64, copies: Vec<Copied>) -> Self {
        let ball = |c: &Copied| {
            let m = c.pose.map(f64::from);
            let axis = |i: usize| len([m[i], m[i + 1], m[i + 2]]);
            (c.place(), reach * axis(0).max(axis(4)).max(axis(8)))
        };
        Self { balls: copies.iter().map(ball).collect(), copies, levels, fine: 0., least: 1.1 }
    }

    pub fn fine(self, fine: f64) -> Self {
        Self { fine, ..self }
    }

    pub fn least(self, least: f64) -> Self {
        Self { least, ..self }
    }

    /// Puts the copies that can be seen behind those that are in `out` already.
    pub fn pick(&self, sight: &Sight<impl Fn(V3, f64) -> bool>, out: &mut Vec<Copied>, draws: &mut Vec<Draw>) {
        let last = self.levels.len() - 1;
        // which level, and how far that has taken the shape of the next one, so that nobody sees one take the place of the other
        let level = |&(at, r): &(V3, f64)| {
            if r < sight.least || !(sight.seen)(at, r) {
                return None;
            }
            let size = r / (len(sub(at, sight.from)) + 0.01) / sight.pixel;
            if size < self.least {
                return None;
            }
            // a shadow is only an outline
            let size = if sight.grain > 0. { size.min(r / sight.grain) / 4. } else { size };
            let coarse = (1. + (self.fine / size).log2()).max(0.);
            let level = (coarse as usize).min(last);
            Some((level, if level < last { sstep(MORPH, 1., coarse.fract()) as f32 } else { 0. }))
        };
        let mut put = |part: &Part, copies: &mut dyn Iterator<Item = (Copied, f32)>| {
            let first = out.len() as u32;
            out.extend(copies.map(|(mut copy, morph)| {
                copy.pose[7] = morph;
                copy
            }));
            let copies = first..out.len() as u32;
            if !copies.is_empty() {
                draws.push(Draw { part: part.clone(), copies });
            }
        };
        if let ([copy], [ball]) = (&self.copies[..], &self.balls[..]) {
            if let Some((l, morph)) = level(ball) {
                put(&self.levels[l], &mut std::iter::once((*copy, morph)));
            }
            return;
        }
        let levels: Vec<_> = self.balls.iter().map(level).collect();
        for (l, part) in self.levels.iter().enumerate() {
            let here = |(copy, at): (&Copied, &Option<(usize, f32)>)| match at {
                Some((k, morph)) if *k == l => Some((*copy, *morph)),
                _ => None,
            };
            put(part, &mut self.copies.iter().zip(&levels).filter_map(here));
        }
    }
}
