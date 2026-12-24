//! Meshes, and the two shapes that every plant is made of: tubes of bark and cards of leaves.
use crate::maths::{cos, from_half, half, hypot, round, sin};
use crate::noise::{Rng, clamp01};
use crate::vec3::{UP, V3, v3};
use bytemuck::{Pod, Zeroable};

/// A full turn. The plants have always used this rounded value, and their random numbers are tuned to it.
#[expect(clippy::approx_constant)]
pub(crate) const TURN: f64 = 6.28318;

/// One corner of a plant, in 28 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// 127 stands for one. The fourth byte only fills up the word.
    pub normal: [i8; 4],
    /// Place in the picture, as half-precision bits.
    pub uv: [u16; 2],
    /// Four half-precision numbers: the code of the picture and its colours (see [`crate::species::Leaf::code`]), how
    /// far the wind moves this corner, the phase of its sway, and last the open sky a leaf sees, or the tint of bark
    /// from low (0) to high (1). A negative wind marks a root, which has to follow the slope of the ground.
    pub dat: [u16; 4],
}

impl Vertex {
    /// Whether it is bark, or stone or wood, and not a leaf.
    pub fn is_bark(&self) -> bool {
        from_half(self.dat[0]) < -0.5
    }

    /// How far the wind moves it; negative on roots.
    pub fn wind(&self) -> f32 {
        from_half(self.dat[1])
    }
}

/// A spray of broad leaves, for those who want to look closer than its picture allows. 64 bytes, as twig.wgsl reads them.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Twig {
    /// Where it begins, the way from there to its tip, and the way from its left to its right edge.
    pub foot: [f32; 3],
    /// Picture and colours, phase, and how far the wind moves its foot, as in [`Vertex::dat`].
    pub code: f32,
    pub along: [f32; 3],
    pub phase: f32,
    pub across: [f32; 3],
    pub wind: f32,
    /// The way it is lit, and the open sky it sees. 127 stands for one.
    pub normal: [i8; 4],
    /// For each of its pieces (see [`clump`]) how it is tilted across and along, and how far it lies out of the plane. 127
    /// stands for [`Twig::TILT`], and for a quarter of the width of the spray.
    pub tilt: [[i8; 4]; 2],
    pub lift: [i8; 4],
}

impl Twig {
    /// How steeply a piece may tilt either way.
    const TILT: f64 = 0.6;
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub v: Vec<Vertex>,
    pub i: Vec<u32>,
    /// The sprays of broad leaves, in a mesh for close by.
    pub twigs: Vec<Twig>,
    /// The farthest any corner lies from the vertical axis, and the highest one.
    pub r: f32,
    pub h: f32,
}

/// A corner before it is packed.
pub(crate) struct Corner {
    pub at: V3,
    pub normal: V3,
    pub uv: [f64; 2],
    pub dat: [f64; 4],
}

/// Something that takes corners and triangles.
pub(crate) trait Canvas {
    /// How many corners it has. The next one gets this number.
    fn count(&self) -> u32;
    fn corner(&mut self, corner: Corner);
    fn triangle(&mut self, corners: [u32; 3]);
}

impl Canvas for Mesh {
    fn count(&self) -> u32 {
        self.v.len() as u32
    }

    fn corner(&mut self, Corner { at, normal, uv, dat }: Corner) {
        let length = normal.length();
        let k = 127.0 / if length == 0.0 { 1.0 } else { length };
        self.r = self.r.max(hypot([at.x, at.z]) as f32);
        self.h = self.h.max(at.y as f32);
        self.v.push(Vertex {
            pos: at.to_f32(),
            normal: [(normal.x * k) as i8, (normal.y * k) as i8, (normal.z * k) as i8, 0],
            uv: uv.map(half),
            dat: dat.map(half),
        });
    }

    fn triangle(&mut self, corners: [u32; 3]) {
        self.i.extend(corners);
    }
}

/// One of the rings that a tube is stretched over.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ring {
    pub at: V3,
    pub r: f64,
    pub wind: f64,
    /// Blend of the two bark tints.
    pub tint: f64,
}

/// What covers a tube.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skin {
    /// See [`crate::species::Wood::code`].
    pub code: f64,
    pub grain: f64,
    /// Phase of its sway in the wind.
    pub phase: f64,
}

/// Stretches a tube over some rings. `swell` makes it wider in some directions (x and z) at some heights.
pub(crate) fn tube(
    out: &mut impl Canvas,
    rings: &[Ring],
    sides: usize,
    skin: Skin,
    swell: impl Fn(f64, f64, f64) -> f64,
) {
    let tile = skin.grain * 1.2;
    let repeats = round(rings[0].r * TURN / tile).max(1.0);
    let spokes: Vec<_> = (0..=sides)
        .map(|j| {
            let share = j as f64 / sides as f64;
            (cos(share * TURN), sin(share * TURN), share * repeats)
        })
        .collect();
    let start = (rings[1].at - rings[0].at).unit();
    let mut side = if start.z.abs() > 0.9 { v3(1.0, 0.0, 0.0) } else { v3(0.0, 0.0, 1.0) };
    let (mut length, mut previous) = (0.0, 0);
    for (i, ring) in rings.iter().enumerate() {
        let before = rings[i.saturating_sub(1)].at;
        let along = (rings[(i + 1).min(rings.len() - 1)].at - before).unit();
        let across = along.cross(side).unit();
        side = across.cross(along).unit();
        length += ring.at.distance(before);
        let first = out.count();
        for &(c, s, u) in &spokes {
            let normal = side * c + across * s;
            let r = ring.r * swell(normal.x, normal.z, ring.at.y);
            out.corner(Corner {
                at: ring.at + normal * r,
                normal,
                uv: [u, length / tile],
                dat: [skin.code, ring.wind, skin.phase, ring.tint],
            });
        }
        if i > 0 {
            for j in 0..sides as u32 {
                let (a, b) = (previous + j, first + j);
                out.triangle([a, b, a + 1]);
                out.triangle([a + 1, b, b + 1]);
            }
        }
        previous = first;
    }
}

/// A round tube.
pub(crate) fn even(_x: f64, _z: f64, _height: f64) -> f64 {
    1.0
}

/// A picture of a spray of leaves, growing from `at`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Card {
    pub at: V3,
    pub along: V3,
    pub across: V3,
    pub w: f64,
    pub h: f64,
    /// The way it is lit, whichever way it really faces.
    pub normal: V3,
    /// See [`crate::species::Leaf::code`].
    pub code: f64,
    pub wind: f64,
    pub phase: f64,
    /// Share of the open sky it sees.
    pub sky: f64,
    /// How far the tip bends down, as a share of the height.
    pub droop: f64,
}

impl Card {
    /// One that stands still in full daylight. It still lacks a place, a size and a picture.
    pub const PLAIN: Card = Card {
        at: v3(0.0, 0.0, 0.0),
        along: UP,
        across: v3(1.0, 0.0, 0.0),
        w: 0.0,
        h: 0.0,
        normal: UP,
        code: 0.0,
        wind: 0.0,
        phase: 0.0,
        sky: 1.0,
        droop: 0.0,
    };

    /// The way it faces, on the side that is lit.
    fn face(&self) -> V3 {
        let face = self.across.cross(self.along).unit();
        if face.dot(self.normal) < 0.0 { -face } else { face }
    }

    /// How far its middle bulges when it is cupped.
    fn cup(&self) -> f64 {
        (sin(self.phase * 7.3 + self.at.x * 3.0) * 0.10 + 0.10) * self.w
    }

    /// A place on it, from one edge (-1) to the other (1) and from its foot (0) to its tip (1).
    fn point(&self, e: f64, t: f64, face: V3, cup: f64) -> V3 {
        let lift = cup * 0.8 * sin(t * 3.1);
        let at = self.at + self.along * self.h * t + self.across * (e * self.w * 0.5) + face * (lift - cup * e * e);
        v3(at.x, at.y - self.droop * self.h * t * t, at.z)
    }

    /// The same without any bulge, for u from 0 to 1. A straight line stands in for the droop. It is right at a quarter and
    /// at three quarters of the way.
    fn level(&self, u: f64, t: f64) -> V3 {
        let [foot, along, across] = self.axes();
        foot + along * t + across * (u - 0.5)
    }

    /// Foot, the way to the tip, and from the left to the right edge.
    fn axes(&self) -> [V3; 3] {
        let droop = UP * (self.droop * self.h);
        [self.at + droop * 0.1875, self.along * self.h - droop, self.across * self.w]
    }

    /// Itself without its pieces.
    fn twig(&self) -> Twig {
        let [foot, along, across] = self.axes().map(V3::to_f32);
        let normal = self.normal.unit();
        Twig {
            foot,
            code: self.code as f32,
            along,
            phase: self.phase as f32,
            across,
            wind: self.wind as f32,
            normal: [normal.x, normal.y, normal.z, self.sky].map(byte),
            tilt: [[0; 4]; 2],
            lift: [0; 4],
        }
    }
}

/// Adds a card. In two or more segments it is also cupped, so that from close by it does not read as a flat sheet.
pub(crate) fn card(out: &mut impl Canvas, c: &Card, segments: usize) {
    let curved = segments > 1;
    let (face, cup) = (c.face(), if curved { c.cup() } else { 0.0 });
    let columns: &[f64] = if curved { &[-1.0, 0.0, 1.0] } else { &[-1.0, 1.0] };
    let first = out.count();
    for i in 0..=segments {
        let t = i as f64 / segments as f64;
        for &e in columns {
            out.corner(Corner {
                at: c.point(e, t, face, cup),
                normal: c.normal + c.across * e * 0.42 + c.along * (t - 0.4) * 0.42,
                uv: [e * 0.5 + 0.5, t],
                dat: [c.code, c.wind + 0.15 * t, c.phase, c.sky],
            });
        }
    }
    let width = columns.len() as u32;
    for row in 0..segments as u32 {
        for column in 0..width - 1 {
            let a = first + row * width + column;
            let b = a + width;
            out.triangle([a, a + 1, b]);
            out.triangle([a + 1, b + 1, b]);
        }
    }
}

/// Adds a card in quarters that overlap, each a little above or below the others and tilted its own way. In as many
/// triangles as a cupped one, it reads as a clump of leaves from close by.
pub(crate) fn clump(out: &mut Mesh, c: &Card) {
    /// How far a quarter reaches across the middle, and how far it may move out of the card, as shares of its width.
    const OVERLAP: f64 = 0.02;
    const DEPTH: f64 = 0.08;
    // Chance of its own, so that the rest of the tree does not depend on it
    let mut rand = Rng::new((c.at.x * 7919.0 + c.at.y * 104_729.0 + c.at.z * 1_299_709.0) as i64 as u32);
    let (face, cup) = (c.face(), c.cup());
    let half = 0.25 + OVERLAP;
    let mut twig = c.twig();
    // The shader looks for the lit side of the spray as a twig knows it: a straight one. For a few that is the other side
    let [_, along, across] = c.axes();
    let side = if (across.cross(along).dot(c.normal) < 0.0) == (c.across.cross(c.along).dot(c.normal) < 0.0) {
        1.0
    } else {
        -1.0
    };
    for (number, (u, t)) in [(0.25, 0.25), (0.25, 0.75), (0.75, 0.25), (0.75, 0.75)].into_iter().enumerate() {
        let tilt = [rand.signed(), rand.signed()];
        let depth = rand.signed();
        // Those behind get less light. Each sways by itself, and the shader also picks its colour by the phase
        let (phase, sky) = (c.phase + number as f64 * 0.37, clamp01(c.sky * (1.0 + depth * 0.3)));
        let middle = c.point(u * 2.0 - 1.0, t, face, cup) + face * (depth * DEPTH * c.w);
        twig.lift[number] = byte((middle - c.level(u, t)).dot(face) * side * 4.0 / c.w);
        [twig.tilt[0][number], twig.tilt[1][number]] = tilt.map(|tilt| byte(tilt * side));
        let [across, along] = tilt.map(|tilt| tilt * Twig::TILT);
        let first = out.count();
        for (i, j) in [(-half, -half), (half, -half), (-half, half), (half, half)] {
            let (x, y) = (i * c.w, j * c.h);
            let (u, t) = (u + i, t + j);
            out.corner(Corner {
                at: middle + c.across * x + c.along * y + face * (across * x + along * y),
                normal: c.normal + c.across * ((u * 2.0 - 1.0) * 0.42 - across) + c.along * ((t - 0.4) * 0.42 - along),
                uv: [u, t],
                dat: [c.code, c.wind + 0.15 * t, phase, sky],
            });
        }
        out.triangle([first, first + 1, first + 2]);
        out.triangle([first + 1, first + 3, first + 2]);
    }
    out.twigs.push(twig);
}

/// A number from -1 to 1, with 127 for one.
fn byte(x: f64) -> i8 {
    (x * 127.0) as i8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_twig_knows_where_the_pieces_of_its_spray_are() {
        let along = v3(0.4, 0.8, 0.3).unit();
        let across = along.cross(v3(0.3, 0.2, -0.9)).unit();
        let (at, normal) = (v3(3.0, 7.0, -2.0), v3(0.2, 1.0, 0.4));
        let spray = Card { at, along, across, w: 0.9, h: 0.7, normal, phase: 4.0, droop: 0.12, ..Card::PLAIN };
        let mut mesh = Mesh::default();
        clump(&mut mesh, &spray);

        let twig = mesh.twigs[0];
        let [foot, along, across] = [twig.foot, twig.along, twig.across].map(V3::from_f32);
        let face = across.cross(along).unit();
        let face = if face.dot(normal) < 0.0 { -face } else { face };
        for (i, corner) in mesh.v.iter().enumerate() {
            let piece = i / 4;
            let [u, t] = corner.uv.map(|x| f64::from(from_half(x)));
            // As in twig.wgsl
            let share = |bytes: [i8; 4]| f64::from(bytes[piece]) / 127.0;
            let lift = share(twig.lift) * 0.25 * across.length()
                + share(twig.tilt[0]) * 0.6 * (u - [0.25, 0.25, 0.75, 0.75][piece]) * across.length()
                + share(twig.tilt[1]) * 0.6 * (t - [0.25, 0.75, 0.25, 0.75][piece]) * along.length();
            let there = foot + along * t + across * (u - 0.5) + face * lift;
            let off = there.distance(V3::from_f32(corner.pos));
            // The pieces themselves are flat and do not follow the droop
            assert!(off < 0.04, "corner {i} is {off} m away");
        }
    }
}
