//! Lawns, a path that takes its time, and what stands beside it.

use crate::builder::{Builder, LOFT, Loft, M, circle};
use crate::city::planting::{TURN, bed, plant};
use crate::city::shapes::{STANDING, inside_out, only, ring};
use crate::city::site::Site;
use crate::kinds::{Kind, Plant};
use crate::math::{Rng, Vec3, sat, v3};
use crate::path::{L, cam_at, garden_path};
use crate::people::sitter;
use std::f64::consts::FRAC_PI_2;

/// How far from the center line the lawn reaches.
const EDGE: f64 = 9.2;

/// Ground that is taken: meters from the center line, distance along the avenue, radius.
struct Taken {
    o: f64,
    z: f64,
    r: f64,
    /// The radius of the crown, if it is a tree.
    crown: f64,
}

impl Taken {
    fn distance(&self, o: f64, z: f64) -> f64 {
        (self.o - o).hypot(self.z - z)
    }
}

/// The first thing on the lawn is one to sit on. It stands as high as the lowest ground round it, and the lawn makes
/// way.
struct Feature {
    o: f64,
    z: f64,
    r: f64,
    y: f64,
}

struct Garden<'a> {
    site: &'a Site,
    taken: Vec<Taken>,
    feature: Option<Feature>,
}

pub fn garden(b: &mut Builder, rng: &mut Rng, site: &Site) {
    let mut garden = Garden { site, taken: Vec::new(), feature: None };
    garden.choose_feature(rng);
    garden.lawn(b);
    garden.path(b);
    garden.build_feature(b, rng);
    garden.beds(b, rng);
    garden.benches(b, rng);
    garden.trees(b, rng);
    garden.low_plants(b, rng);
}

/// Mounds on either side of the path, higher towards the middle of the lawn and flat at both ends of the chunk.
fn mound(o: f64, z: f64) -> f64 {
    let path = garden_path(z);
    let beside_path = sat(((o - path).abs() - 2.) / 3.4).powi(2);
    let inside_curb = sat((8.9 - o.abs()) / 2.6);
    let wave = 0.45 + 0.55 * (z / 9.3 + if o > path { 0. } else { 2.4 }).sin();
    let t = z % L;
    0.03 + 1.05 * beside_path * inside_curb * wave * sat(t.min(L - t) / 9. + 0.35)
}

impl Garden<'_> {
    fn has_room(&self, o: f64, z: f64, r: f64) -> bool {
        (o - garden_path(z)).abs() > r + 1.9
            && o.abs() + r < 9.
            && self.taken.iter().all(|taken| taken.distance(o, z) > taken.r + r)
    }

    /// Looks for a place on the side of the path that has more room, and takes it.
    fn find(&mut self, rng: &mut Rng, r: f64) -> Option<[f64; 2]> {
        for _ in 0..14 {
            let z = self.site.z0 + rng.range(r + 1.5, L - r - 1.5);
            let path = garden_path(z);
            let o = if path > 0. { rng.range(r - 8.8, path - r - 2.) } else { rng.range(path + r + 2., 8.8 - r) };
            if self.has_room(o, z, r) {
                self.taken.push(Taken { o, z, r, crown: 0. });
                return Some([o, z]);
            }
        }
        None
    }

    fn choose_feature(&mut self, rng: &mut Rng) {
        let r = if self.site.i % 3 == 0 { 3.3 } else { 2.4 };
        self.feature = self.find(rng, r).map(|[o, z]| {
            let y = circle(o, z, r, 16).iter().map(|c| mound(c.at.x, c.at.y)).fold(f64::INFINITY, f64::min);
            Feature { o, z, r, y }
        });
    }

    /// The height of the lawn.
    fn height(&self, o: f64, z: f64) -> f64 {
        let y = mound(o, z);
        self.feature.as_ref().map_or(y, |feature| {
            let away = (o - feature.o).hypot(z - feature.z) - feature.r;
            y.min(feature.y + 0.4 * away.max(0.))
        })
    }

    fn lawn(&self, b: &mut Builder) {
        const NX: usize = 14;
        const NZ: usize = 20;
        let o = |k: usize| -EDGE + k as f64 / NX as f64 * 2. * EDGE;
        let z = |j: usize| self.site.z0 + j as f64 / NZ as f64 * L;
        let row = |j: usize| -> Vec<(Vec3, [i8; 3])> { (0..=NX).map(|k| self.lawn_point(o(k), z(j))).collect() };
        let mut near = row(0);
        for j in 0..NZ {
            let far = row(j + 1);
            for k in 0..NX {
                let corners = [far[k], far[k + 1], near[k + 1], near[k]];
                let face = self.site.paving([o(k), o(k + 1)], [z(j), z(j + 1)], M::Lawn, 0.3);
                b.quad(corners.map(|(at, _)| at), face);
                let first = b.verts.len() - 4;
                for (vertex, (_, normal)) in b.verts[first..].iter_mut().zip(corners) {
                    vertex.normal = normal;
                }
            }
            near = far;
        }
    }

    /// A point of the lawn, and which way it slopes there.
    fn lawn_point(&self, o: f64, z: f64) -> (Vec3, [i8; 3]) {
        const E: f64 = 0.3;
        let slope_x = (self.height(o - E, z) - self.height(o + E, z)) / (2. * E);
        let slope_z = (self.height(o, z - E) - self.height(o, z + E)) / (2. * E);
        let up = 127. / v3(slope_x, 1., slope_z).length();
        let normal = [slope_x * up, up, slope_z * up].map(|n| n as i8);
        (self.site.point(o, self.height(o, z), z), normal)
    }

    /// Slabs between two low edges.
    fn path(&self, b: &mut Builder) {
        const PIECES: i32 = 24;
        // a little lower than the pavement, which it runs into where it swings out far
        const Y: f64 = 0.09;
        for j in 0..PIECES {
            let z = [j, j + 1].map(|j| self.site.z0 + f64::from(j) / f64::from(PIECES) * L);
            let middle = z.map(garden_path);
            for (reach, y, mat, seed) in [
                ([-1.55, 1.55], Y, M::Pave, 3.5 / 256.),
                ([-1.7, -1.55], Y + 0.04, M::Cast, 0.5),
                ([1.55, 1.7], Y + 0.04, M::Cast, 0.5),
            ] {
                let corners = [(1, reach[0]), (1, reach[1]), (0, reach[1]), (0, reach[0])]
                    .map(|(end, o)| self.site.point(middle[end] + o, y, z[end]));
                let width = [middle[1] + reach[0], middle[1] + reach[1]];
                b.quad(corners, self.site.paving(width, z, mat, seed));
            }
        }
    }

    fn build_feature(&self, b: &mut Builder, rng: &mut Rng) {
        let Some(feature) = &self.feature else { return };
        self.site.stand(b, [feature.o, feature.y - 0.03, feature.z], 0.);
        match self.site.i % 3 {
            0 => pool(b, rng),
            1 => climbing_blocks(b, rng),
            _ => {
                ring(b, v3(0., 2.3, 0.), [1.35, 2.2], 1.1, rng.unit());
                b.block([-1.1, 0., -0.9], [1.1, 0.42, 0.9], M::Cast, rng.unit(), only(STANDING));
            }
        }
        b.pop();
    }

    fn beds(&mut self, b: &mut Builder, rng: &mut Rng) {
        use Plant::{Bush, Fern, Flowers, Grass};
        const MIXES: [&[Plant]; 3] = [&[Flowers, Flowers, Bush], &[Flowers, Grass, Flowers], &[Bush, Flowers, Fern]];
        for _ in 0..3 {
            if let Some([o, z]) = self.find(rng, 1.9) {
                let mix = rng.pick(&MIXES);
                self.site.stand(b, [o, 0., z], 0.);
                bed(b, rng, [-1.7, 1.7], [0., 0.42], [-1.7, 1.7], mix, 1.25);
                b.pop();
            }
        }
    }

    /// Benches beside the path, some of them taken.
    fn benches(&self, b: &mut Builder, rng: &mut Rng) {
        for k in 0..4 {
            let z = self.site.z0 + (f64::from(k) + rng.range(0.25, 0.75)) * L / 4.;
            let side = if rng.chance(0.5) { 1. } else { -1. };
            let o = garden_path(z) + side * 2.35;
            if o.abs() >= 8.6 {
                continue;
            }
            let yaw = -side * FRAC_PI_2;
            self.site.stand(b, [o, 0.06, z], 0.);
            b.prop(Kind::Bench, [0.; 3], yaw, 1., rng.unit(), 1.);
            for along in [-0.6, 0.45] {
                if rng.chance(0.5) {
                    sitter(b, rng, [0., 0., along], yaw, false);
                }
            }
            b.pop();
        }
    }

    /// Trees, clear of the path, of each other and of the way the camera takes.
    fn trees(&mut self, b: &mut Builder, rng: &mut Rng) {
        use Plant::{Birch, Cherry, Pine, Plane};
        const SPECIES: [[Plant; 3]; 3] = [[Cherry, Birch, Plane], [Plane, Cherry, Cherry], [Birch, Pine, Cherry]];
        let species = SPECIES[(self.site.i >> 1).rem_euclid(3) as usize];
        for _ in 0..26 {
            let z = self.site.z0 + rng.unit() * L;
            let o = rng.range(-8.4, 8.4);
            let kind = rng.pick(&species);
            let size = if kind == Cherry { rng.range(0.8, 1.15) } else { rng.range(0.55, 0.85) };
            let (crown, height) = match kind {
                Cherry => (3.2, 6.4),
                Birch => (2.8, 11.),
                Plane => (5.4, 13.4),
                _ => (4., 14.6),
            };
            let (crown, height) = (crown * size, height * size);
            let camera = cam_at(z);
            let in_the_way = (o - camera.off).abs() < crown + 1.7 && camera.y < height + 2.;
            let over_the_curb = kind == Cherry && o.abs() + 2.4 * size > 9.6;
            let crowded =
                self.taken.iter().any(|other| other.crown > 0. && other.distance(o, z) < (other.crown + crown) * 0.62);
            if !self.has_room(o, z, 0.4) || over_the_curb || in_the_way || crowded {
                continue;
            }
            self.taken.push(Taken { o, z, r: 0.4, crown });
            let at = self.site.point(o, self.height(o, z) - 0.05, z);
            plant(b, rng, kind, at.into(), size);
        }
    }

    /// Grasses, shrubs and flowers in little groups.
    fn low_plants(&self, b: &mut Builder, rng: &mut Rng) {
        use Plant::{Bush, Fern, Flowers, Grass};
        for _ in 0..34 {
            let z = self.site.z0 + rng.unit() * L;
            let o = rng.range(-8.6, 8.6);
            let kind = rng.pick(&[Grass, Grass, Bush, Fern, Flowers]);
            if !self.has_room(o, z, 0.3) {
                continue;
            }
            for _ in 0..rng.int(1, 4) {
                let o = o + rng.range(-0.7, 0.7);
                let z = (z + rng.range(-0.7, 0.7)).clamp(self.site.z0, self.site.z1());
                if (o - garden_path(z)).abs() > 2. {
                    let at = self.site.point(o, self.height(o, z) - 0.05, z);
                    let size = rng.range(0.7, 1.2);
                    plant(b, rng, kind, at.into(), size);
                }
            }
        }
    }
}

/// A round pool with a rim to sit on and a bowl of water in the middle that runs over. The shaders know its measures: see
/// fountain.wgsl and water() in ground.wgsl.
fn pool(b: &mut Builder, rng: &mut Rng) {
    const RIM: f64 = 0.46;
    let round = Loft { round: true, ..LOFT };
    let (outer, inner) = (circle(0., 0., 3., 28), circle(0., 0., 2.58, 28));
    let seed = rng.unit();
    let wall = Loft { panel: Some(3.), panel_h: Some(RIM), ..round };
    b.loft((&outer, 0.), (&outer, RIM), M::BoardH, seed, wall);
    b.loft((&outer, RIM), (&inner, RIM + 0.01), M::Cast, seed, Loft { e: [1., 1.], ..LOFT });
    let inside = inside_out(&inner);
    b.loft((&inside, 0.2), (&inside, RIM + 0.01), M::Cast, seed, LOFT);
    b.cap(&inner, 0.33, true, M::Water, seed, 1., 1.);

    let (stem, bowl) = (circle(0., 0., 0.42, 12), circle(0., 0., 0.62, 12));
    b.loft((&stem, 0.2), (&stem, 1.5), M::Board, seed, Loft { panel: Some(1.3), ..round });
    b.loft((&stem, 1.5), (&bowl, 1.7), M::Cast, seed, round);
    b.loft((&bowl, 1.7), (&bowl, 1.82), M::Cast, seed, round);
    b.cap(&bowl, 1.82, true, M::Water, seed, 1., 1.);
    b.fountain();

    for _ in 0..7 {
        let (s, c) = (rng.unit() * TURN).sin_cos();
        let size = rng.range(0.7, 1.);
        plant(b, rng, Plant::Grass, [s * 2.1, 0.3, c * 2.1], size);
    }
    // people on the rim, none in another's lap
    let mut seats: Vec<f64> = Vec::new();
    for _ in 0..3 {
        let mut yaw = rng.unit() * TURN;
        while seats.iter().any(|seat| (yaw - seat).cos() > 0.97) {
            yaw += 0.3;
        }
        seats.push(yaw);
        sitter(b, rng, [yaw.sin() * 2.85, 0.02, yaw.cos() * 2.85], yaw, false);
    }
}

/// Blocks that go up like a winding stair, for children to climb on.
fn climbing_blocks(b: &mut Builder, rng: &mut Rng) {
    const R: f64 = 1.35;
    for k in 0..6 {
        let turn = f64::from(k) / 6. * TURN;
        let h = 0.45 + 0.42 * f64::from(k);
        let mat = if k % 2 == 0 { M::Board } else { M::Cast };
        b.push(turn.cos() * R, 0., turn.sin() * R, turn);
        b.block([-0.55, 0., -0.55], [0.55, h, 0.55], mat, rng.unit(), only(STANDING));
        b.pop();
    }
    sitter(b, rng, [R + 0.3, 0., 0.], 1.57, false);
}
