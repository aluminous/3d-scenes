//! What one sees in the distance: plain towers, and the plain that the city stands on.

use super::shapes::{STANDING, paneled};
use crate::builder::{BLOCK, Block, Builder, Chunk, Face, M};
use crate::math::{Rng, Vec2, v2, v3};
use crate::path::{path_x, wrap};

/// The skyline comes in strips of this length along the avenue.
pub const FAR: f64 = 512.;

/// A tower far away: where the middle of its front stands, which way that looks, and its width, depth and height.
pub struct Tower {
    pub at: Vec2,
    pub yaw: f64,
    pub size: [f64; 3],
}

impl Tower {
    pub fn build(&self, b: &mut Builder, rng: &mut Rng) {
        let [w, d, h] = self.size;
        b.push(self.at.x, 0., self.at.y, self.yaw);
        b.tone = rng.int(20, 235);
        const FAR_AWAY: Block = Block { t: 0.8, ..BLOCK };
        b.block([-w / 2., 0., -d], [w / 2., h, 0.], M::Far, rng.unit(), FAR_AWAY);
        // a part that juts out
        if rng.chance(0.6) {
            let out = rng.range(2., 6.);
            let y = h * rng.range(0.4, 0.75);
            let top = y + rng.range(8., 20.);
            b.block([-w / 2. - out, y, -d], [w / 2. + out, top, out * 0.8], M::Far, rng.unit(), FAR_AWAY);
        }
        // a stair tower at one side
        if rng.chance(0.7) {
            let s = rng.range(4., 7.);
            let x = if rng.chance(0.5) { -w / 2. - s } else { w / 2. };
            let top = h + rng.range(4., 16.);
            b.block([x, 0., -d * 0.7], [x + s, top, -d * 0.2], M::Rib, rng.unit(), paneled(STANDING, s, 6.));
        }
        if rng.chance(0.6) {
            let top = h + rng.range(4., 10.);
            b.block([-w * 0.3, h, -d * 0.8], [w * 0.2, top, -d * 0.2], M::Far, rng.unit(), FAR_AWAY);
        }
        b.pop();
    }
}

/// Strip `j` of the skyline. It is light enough to reach well past the detailed city.
pub fn build_far(j: i32) -> Chunk {
    let mut b = Builder::new();
    let mut rng = Rng::new(j.wrapping_mul(15_485_863).wrapping_add(99));
    let z0 = f64::from(j) * FAR;
    for _ in 0..64 {
        distant_tower(&mut rng, z0).build(&mut b, &mut rng);
    }
    plain(&mut b, z0);
    b.done()
}

fn distant_tower(rng: &mut Rng, z0: f64) -> Tower {
    let side = if rng.chance(0.5) { 1. } else { -1. };
    let z = rng.unit() * FAR;
    // most of them stand near, and the far ones are taller
    let away = rng.unit().powf(1.4);
    let x = path_x(z0 + z) + side * (290. + away * 1250.);
    let giant = rng.chance(0.14);
    let yaw = rng.range(-0.5, 0.5) - side * 1.57;
    let (w, d) = (rng.range(26., 62.), rng.range(20., 44.));
    let h = if giant { rng.range(150., 260.) } else { rng.range(30., 120.) };
    Tower { at: v2(x, z), yaw, size: [w, d, h * (1. + away * 0.35)] }
}

/// The ground outside the detailed strip.
fn plain(b: &mut Builder, z0: f64) {
    const PIECES: i32 = 8;
    const SEED: f64 = 2.5 / 256.;
    for k in 0..PIECES {
        let [near, far] = [k, k + 1].map(|k| f64::from(k) / f64::from(PIECES) * FAR);
        for [o0, o1] in [[-260., -56.], [-2600., -260.], [56., 260.], [260., 2600.]] {
            let at = |o: f64, z: f64| v3(path_x(z0 + z) + o, 0., z);
            let along = [wrap(z0) + far, wrap(z0) + near];
            let face = Face::new([o0, along[0], o1, along[1]], [-2.4; 2], M::Pave, SEED);
            b.quad([at(o0, far), at(o1, far), at(o1, near), at(o0, near)], face.e([1., 0., 0., 1.]));
        }
    }
}
