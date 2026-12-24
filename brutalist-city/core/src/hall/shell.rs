//! What runs all along a hall: the floor, the galleries, the roof.

use super::{
    DROP, EDGE, FLOOR, GLASS, Hall, LAMPS, LAMPS_IN, LENGTH, LEVEL, OPENING, PARAPET, RIM, ROOF_LAMPS, SLAB, THICK,
    TOP, WALL, ceiling, downlight, handrail,
};
use crate::builder::{Builder, Face, M};
use crate::city::shapes::{BACK, BOTTOM, FRONT, SIDES, only, paneled};
use crate::math::{hash, v3};

/// It is made in pieces of this length.
const PIECE: f64 = 4.;
const PIECES: i32 = 16;

pub fn shell(b: &mut Builder, hall: &Hall) {
    for k in 0..PIECES {
        let z = hall.z0 + f64::from(k) * PIECE;
        let piece = Piece { hall, k, z: [z, z + PIECE] };
        piece.floor(b);
        for side in [1., -1.] {
            for story in 0..3 {
                piece.gallery(b, side, story);
            }
        }
        for side in [1., -1.] {
            piece.ceiling(b, side);
            piece.lamps(b, side);
        }
        piece.beam(b);
        piece.glazing(b);
        piece.outside(b);
    }
}

struct Piece<'a> {
    hall: &'a Hall,
    k: i32,
    z: [f64; 2],
}

/// What a face of the shell looks like. Start from `LOOK`.
#[derive(Clone, Copy)]
struct Look {
    mat: M,
    seed: f64,
    /// Width and height of the panels of its pattern.
    panel: [f64; 2],
    /// How open to the light it is at both ends of its line in the cross-section.
    open: [f64; 2],
    /// The height of the ceiling whose lamps shine on it.
    lamps: Option<f64>,
}

const LOOK: Look = Look { mat: M::Cast, seed: 0.5, panel: [4.; 2], open: [1.; 2], lamps: None };

/// The seed of floors and carpets. Their patterns do not depend on it.
const ANY: f64 = 0.005;

impl Piece<'_> {
    /// A face that shows in the cross-section as a line between two points, each given as meters to the left and up.
    /// With the left of the hall on the right-hand side of the paper, what is solid lies to the left of the line.
    fn face(&self, b: &mut Builder, from: [f64; 2], to: [f64; 2], look: Look) {
        let Look { mat, seed, panel, open: [a0, a1], lamps } = look;
        let [z0, z1] = self.z;
        let pattern = self.z.map(|z| self.hall.site.pattern(self.hall.along(z)));
        let at = |[o, y]: [f64; 2], z: f64| self.hall.point(o, y, z);
        let size = panel.map(|size| -size);
        // meters to the side of the row of lamps and below it
        let [row0, row1] = [from, to].map(|[o, y]| [(o.abs() - LAMPS).abs(), lamps.unwrap_or(0.) - y]);

        let level = (to[0] - from[0]).abs() > (to[1] - from[1]).abs();
        let (corners, uv, open, row) = if level {
            let corners = [at(from, z0), at(to, z0), at(to, z1), at(from, z1)];
            (corners, [from[0], pattern[0], to[0], pattern[1]], [a0, a1, a1, a0], [row0, row1, row1, row0])
        } else {
            let corners = [at(to, z0), at(to, z1), at(from, z1), at(from, z0)];
            (corners, [pattern[0], to[1], pattern[1], from[1]], [a1, a1, a0, a0], [row1, row1, row0, row0])
        };
        b.row = lamps.map(|_| row);
        b.quad(corners, Face::new(uv, size, mat, seed).a(open));
        b.row = None;
    }

    /// The same on the left of the hall (`side` is 1) or, mirrored, on the right (-1).
    fn face_on(&self, b: &mut Builder, side: f64, from: [f64; 2], to: [f64; 2], look: Look) {
        if side > 0. {
            self.face(b, from, to, look);
        } else {
            let mirror = |[o, y]: [f64; 2]| [-o, y];
            let [a0, a1] = look.open;
            self.face(b, mirror(to), mirror(from), Look { open: [a1, a0], ..look });
        }
    }

    /// Split where its pattern changes: a pale strip in the middle, carpets beside it, then flagstones.
    fn floor(&self, b: &mut Builder) {
        const SPLIT: [f64; 7] = [0., 1.55, 3.4, 5.4, 7.2, 9.6, WALL + 0.1];
        for strip in SPLIT.windows(2) {
            let lamps = (strip[0] > 5.).then(|| ceiling(0));
            let look = Look { mat: M::Floor, seed: ANY, lamps, ..LOOK };
            for side in [1., -1.] {
                self.face_on(b, side, [strip[1], FLOOR], [strip[0], FLOOR], look);
            }
        }
    }

    fn gallery(&self, b: &mut Builder, side: f64, story: usize) {
        let (edge, y) = (EDGE[story], LEVEL[story]);
        let inner = edge + THICK;
        let middle = (edge + WALL) / 2.;
        let (top, below) = (y + PARAPET, y - SLAB);
        let hem = below - DROP;
        let seed = hash(self.k >> 1, self.hall.site.i * 9 + story as i32 * 3 + side as i32);
        let lamps = Some(ceiling(story + 1));
        let mut face = |from: [f64; 2], to: [f64; 2], look: Look| self.face_on(b, side, from, to, look);

        let soffit = Look { mat: M::Soffit, seed, panel: [4., 2.4], ..LOOK };
        face([inner, below], [middle, below], Look { open: [0.55, 0.85], ..soffit });
        face([middle, below], [WALL, below], Look { open: [0.85, 0.6], ..soffit });

        let front = [[8., RIM], [4., RIM], [5.333, RIM]][story];
        face([edge, top], [edge, hem], Look { mat: M::Board, seed, panel: front, ..LOOK });
        face([edge, hem], [inner, hem], Look { seed: 0.3, ..LOOK });
        face([inner, hem], [inner, below], Look { seed: 0.3, open: [1., 0.6], ..LOOK });
        face([inner, top], [edge, top], Look { seed: 0.4, ..LOOK });
        let inside = Look { mat: M::BoardH, seed: seed + 0.2, panel: [4., PARAPET], lamps, ..LOOK };
        face([inner, y], [inner, top], Look { open: [0.6, 1.], ..inside });

        let floor = Look { mat: if story == 0 { M::Carpet } else { M::Floor }, seed: ANY, lamps, ..LOOK };
        face([middle, y], [inner, y], Look { open: [1., 0.7], ..floor });
        face([WALL, y], [middle, y], Look { open: [0.7, 1.], ..floor });

        let [from, to] = self.z.map(|z| self.hall.point(side * (edge + THICK / 2.), top, z));
        handrail(b, from, to);
        if self.k % 2 == 1 {
            b.stick(from, from + v3(0., 0.13, 0.), 0.014, 0.014, M::Metal, 3);
        }
    }

    /// The highest ceiling, and the side of the opening in it.
    fn ceiling(&self, b: &mut Builder, side: f64) {
        let soffit = Look { mat: M::Soffit, seed: 0.4, panel: [4., 2.4], open: [1., 0.7], ..LOOK };
        self.face_on(b, side, [OPENING, TOP], [WALL, TOP], soffit);
        let reveal = Look { mat: M::BoardH, seed: 0.6, panel: [4., 1.9], ..LOOK };
        self.face_on(b, side, [OPENING, GLASS + 0.5], [OPENING, TOP], reveal);
    }

    /// One of each row in the ceilings.
    fn lamps(&self, b: &mut Builder, side: f64) {
        for story in 0..4 {
            let y = ceiling(story);
            for o in std::iter::once(LAMPS).chain(EDGE.get(story).map(|edge| edge + LAMPS_IN)) {
                self.hall.stand(b, [side * o, 0., self.z[0] + PIECE / 2.], 0.);
                b.block([-0.21, y - 0.03, -0.21], [0.21, y + 0.1, 0.21], M::Cast, 0.5, only(SIDES));
                downlight(b, [0., y - 0.032, 0.], 0.17);
                b.pop();
            }
        }
    }

    /// Between the panes of the roof, with two lamps under it.
    fn beam(&self, b: &mut Builder) {
        let z = self.z[0];
        if z <= 5. || z >= LENGTH - 5. {
            return;
        }
        self.hall.stand(b, [0., 0., z], 0.);
        let beam = paneled(FRONT | BACK | BOTTOM, 4.2, 1.5);
        let seed = hash(self.k, self.hall.site.i);
        b.block([-OPENING, TOP - 0.1, -0.2], [OPENING, GLASS, 0.2], M::BoardH, seed, beam);
        for x in [-ROOF_LAMPS, ROOF_LAMPS] {
            let y = TOP - 0.45;
            b.block([x - 0.2, y, -0.2], [x + 0.2, TOP - 0.1, 0.2], M::Metal, 0.5, only(SIDES));
            downlight(b, [x, y, 0.], 0.18);
        }
        b.pop();
    }

    /// The bars that hold the panes.
    fn glazing(&self, b: &mut Builder) {
        for o in [-4.2, 0., 4.2] {
            let [from, to] = self.z.map(|z| self.hall.point(o, GLASS, z));
            b.stick(from, to, 0.05, 0.05, M::Metal, 4);
        }
    }

    /// The glass, the roof beside it and the outer walls. They lie in the open.
    fn outside(&self, b: &mut Builder) {
        const OUTER: f64 = WALL + 5.;
        let indoors = b.bake.take();
        self.face(b, [OPENING, GLASS + 0.1], [-OPENING, GLASS + 0.1], Look { mat: M::Roof, ..LOOK });
        let top = GLASS + 0.5;
        let gravel = Look { mat: M::Pebble, panel: [6., 6.], ..LOOK };
        let seed = hash(self.k >> 1, self.hall.site.i + 5);
        let wall = Look { mat: M::Board, seed, panel: [8., 4.6], ..LOOK };
        for side in [1., -1.] {
            self.face_on(b, side, [OUTER, top], [OPENING, top], gravel);
            self.face_on(b, side, [OUTER, 0.], [OUTER, top], wall);
        }
        b.bake = indoors;
    }
}
