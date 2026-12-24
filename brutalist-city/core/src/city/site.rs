//! The stretch of avenue that a chunk covers.

use crate::builder::{Builder, Face, M};
use crate::math::{Vec2, Vec3, v2, v3};
use crate::path::{District, L, beside, path_dx, wrap};

/// The stretch of avenue that a chunk covers. Everywhere in here `o` is meters to the side of the center line and `z`
/// meters along the whole avenue, while the points that come out are counted from the start of the chunk.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub i: i32,
    /// Where it starts.
    pub z0: f64,
}

/// The size of the pattern on most of the ground.
const PATTERN: [f64; 2] = [-2.4; 2];

impl Site {
    pub fn new(i: i32) -> Self {
        Self { i, z0: f64::from(i) * L }
    }

    /// Where it ends.
    pub fn z1(&self) -> f64 {
        self.z0 + L
    }

    /// A point seen from above.
    pub fn at(&self, o: f64, z: f64) -> Vec2 {
        beside(z, o) - v2(0., self.z0)
    }

    pub fn point(&self, o: f64, y: f64, z: f64) -> Vec3 {
        let at = self.at(o, z);
        v3(at.x, y, at.y)
    }

    /// Lets `b` work there from now on, turned like the avenue and by `turn` more, until its `pop`.
    pub fn stand(&self, b: &mut Builder, [o, y, z]: [f64; 3], turn: f64) {
        let at = self.at(o, z);
        b.push(at.x, y, at.y, heading(z) + turn);
    }

    /// How far along a pattern on the ground is there. Patterns run on from chunk to chunk.
    pub fn pattern(&self, z: f64) -> f64 {
        wrap(self.z0) + z - self.z0
    }

    /// The corners of a piece of ground, seen from above. `y` is how high it lies at each of its two edges along the
    /// avenue.
    pub fn patch(&self, o: [f64; 2], y: [f64; 2], z: [f64; 2]) -> [Vec3; 4] {
        [
            self.point(o[0], y[0], z[1]),
            self.point(o[1], y[1], z[1]),
            self.point(o[1], y[1], z[0]),
            self.point(o[0], y[0], z[0]),
        ]
    }

    /// The corners of an upright face along the avenue, `o` meters from the center line. Somebody who looks at it sees
    /// `z[0]` on the left. `low` is the height of its lower edge on the left and on the right.
    pub fn upright(&self, o: f64, z: [f64; 2], low: [f64; 2], top: f64) -> [Vec3; 4] {
        [self.point(o, low[0], z[0]), self.point(o, low[1], z[1]), self.point(o, top, z[1]), self.point(o, top, z[0])]
    }

    /// What a piece of ground looks like.
    pub fn paving(&self, o: [f64; 2], z: [f64; 2], mat: M, seed: f64) -> Face {
        let [near, far] = z.map(|z| self.pattern(z));
        Face::new([o[0], far, o[1], near], PATTERN, mat, seed).e([1., 0., 0., 1.])
    }
}

/// How high the foot of a building lies: as far below the pavement as `PAVEMENT` in facade/shops.rs says, so that what stands
/// in front of a shop stands on the ground.
pub fn foot(district: District) -> f64 {
    match district {
        District::Water => 0.07,
        District::Garden => 0.03,
        District::Housing | District::Ministry | District::Monolith => 0.1,
    }
}

/// Which way the avenue runs.
pub fn heading(z: f64) -> f64 {
    path_dx(z).atan()
}
