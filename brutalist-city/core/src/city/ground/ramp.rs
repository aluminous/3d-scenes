//! Where the road dips to run beneath a hall, a garden or a canal: the ramps, and the first meters of the tunnels.

use crate::builder::{BLOCK, Block, Builder, Face, M, flag};
use crate::city::planting::bed;
use crate::city::shapes::on_side;
use crate::city::site::Site;
use crate::kinds::{Kind, Plant};
use crate::math::{PI, Rng, hash};
use crate::path::{DIP, L, Place, open, place, road_y};

/// How far from the center line the walls beside the road begin and end.
const INNER: f64 = 8.;
const OUTER: f64 = 8.4;
/// The walls are built in pieces of this length.
const PIECE: f64 = 4.;
/// Beside a road that lies lower than this, the wall rises to a parapet.
const DEEP: f64 = -0.45;

pub fn here(site: &Site) -> bool {
    road_y(site.z0 + 1.) < -0.01 || road_y(site.z1() - 1.) < -0.01
}

pub fn road(b: &mut Builder, site: &Site) {
    const PIECES: i32 = 20;
    for k in 0..PIECES {
        let z = [k, k + 1].map(|k| site.z0 + f64::from(k) / f64::from(PIECES) * L);
        let o = [-INNER, INNER];
        let mut corners = site.patch(o, [0.; 2], z);
        for (corner, z) in corners.iter_mut().zip([z[1], z[1], z[0], z[0]]) {
            corner.y = road_y(z);
        }
        b.quad(corners, site.paving(o, z, M::Asphalt, 0.2));
    }
}

pub fn walls(b: &mut Builder, site: &Site) {
    for k in 0..16 {
        let from = site.z0 + f64::from(k) * PIECE;
        let z = [from, from + PIECE];
        for side in [1., -1.] {
            if z.iter().all(|&z| road_y(z) > -0.02) {
                let curb = Face::sized(PIECE, 0.16, M::Cast, 0.5).e([0.5, 0., 0., 0.5]);
                b.quad(site.upright(side * INNER, seen_from_road(side, z), [0.; 2], 0.16), curb);
            } else {
                wall(b, site, side, z);
            }
        }
    }
}

/// The two distances from left to right, as somebody on the road sees them who looks to this side.
fn seen_from_road(side: f64, [from, to]: [f64; 2]) -> [f64; 2] {
    if side > 0. { [from, to] } else { [to, from] }
}

fn wall(b: &mut Builder, site: &Site, side: f64, z: [f64; 2]) {
    let deep = |z: [f64; 2]| z.iter().any(|&z| road_y(z) < DEEP);
    let top = if deep(z) { 1.12 } else { 0.17 };
    let [left, right] = seen_from_road(side, z);
    let foot = [road_y(left), road_y(right)];
    let e = foot.map(|y| ((y - top) / 7.).exp());
    let u = side * site.pattern(left);
    let inside = Face::new([u, foot[0], u + PIECE, top], [-4., -3.3], M::Board, hash(site.i, 63 + side as i32));
    b.flags = flag::SILL;
    b.quad(site.upright(side * INNER, [left, right], foot, top), inside.e([e[0], e[1], 1., 1.]));
    b.flags = 0;
    if !deep(z) {
        return;
    }
    let coping = Face::sized(OUTER - INNER, PIECE, M::Cast, 0.4).e([1., 0., 0., 1.]);
    b.quad(site.patch(on_side(side, [INNER, OUTER]), [top; 2], z), coping);
    let outside = Face::sized(PIECE, 1., M::BoardH, 0.3).e([0.7, 0.7, 1., 1.]);
    b.quad(site.upright(side * OUTER, [right, left], [0.16; 2], top), outside);
    // where the parapet begins, one sees its end
    for (z, next, right_way) in [(z[0], z[0] - PIECE, side < 0.), (z[1], z[1] + PIECE, side > 0.)] {
        if deep([z, next]) {
            continue;
        }
        let [a, c] = if right_way { [INNER, OUTER] } else { [OUTER, INNER] }.map(|o| side * o);
        let corners = [(a, 0.), (c, 0.), (c, top), (a, top)].map(|(o, y)| site.point(o, y, z));
        b.quad(corners, Face::sized(OUTER - INNER, top, M::Cast, 0.4).e([0.8, 0.8, 1., 1.]));
    }
}

/// How high the ceiling of the tunnel is below a place.
fn ceiling(place: Place) -> f64 {
    if place == Place::Canal { -2.4 } else { -1.5 }
}

/// Over the mouth of each tunnel, a beam with something growing on it.
pub fn mouths(b: &mut Builder, rng: &mut Rng, site: &Site) {
    const MIX: [Plant; 5] = [Plant::Bush, Plant::Flowers, Plant::Grass, Plant::Bush, Plant::Fern];
    for (z, next, turn) in [(site.z0, site.i - 1, 0.), (site.z1(), site.i + 1, PI)] {
        if open(next) {
            continue;
        }
        site.stand(b, [0., 0., z], turn);
        let beam = Block { bottom: Some(M::Soffit), panel: Some([4.35, 2.45]), ..BLOCK };
        b.block([-8.7, ceiling(place(next)), -0.5], [8.7, 0.95, 0.05], M::Board, 0.35, beam);
        bed(b, rng, [-8.2, 8.2], [0.16, 0.76], [-1.9, -0.5], &MIX, 1.2);
        for k in 0..6 {
            if rng.chance(0.75) {
                let at = [-6.8 + f64::from(k) * 2.7, 0.95, 0.02];
                b.prop(Kind::Trail, at, 0., rng.range(1., 1.5), rng.unit(), 1.);
            }
        }
        b.pop();
    }
}

/// The road on its way beneath a hall, a garden or a canal, as far as one can see into it from the street. It is lit
/// from the ceiling.
pub fn tunnels(b: &mut Builder, site: &Site) {
    let roof = ceiling(place(site.i));
    for (next, at_end) in [(site.i - 1, false), (site.i + 1, true)] {
        if !open(next) {
            continue;
        }
        b.bake = Some(Box::new(move |at, _, _| {
            let inside = if at_end { L - at.z } else { at.z };
            [0.5 * (-inside / 6.).exp(), 0.42]
        }));
        for k in 0..11 {
            let k = f64::from(k);
            let from = if at_end { site.z1() - (k + 1.) * PIECE } else { site.z0 + k * PIECE };
            tunnel(b, site, [from, from + PIECE], roof);
        }
        b.bake = None;
    }
}

fn tunnel(b: &mut Builder, site: &Site, [from, to]: [f64; 2], roof: f64) {
    let o = [-INNER, INNER];
    let road = Face::new([o[0], to - site.z0, o[1], from - site.z0], [-2.4; 2], M::Asphalt, 0.2);
    b.quad(site.patch(o, [-DIP; 2], [from, to]), road);

    let [near, far] = [site.pattern(from), site.pattern(to)];
    let above = |o: [f64; 2], y: f64, [from, to]: [f64; 2]| {
        [(o[0], from), (o[1], from), (o[1], to), (o[0], to)].map(|(o, z)| site.point(o, y, z))
    };
    let ceiling = Face::new([o[0], near, o[1], far], [-4.; 2], M::Soffit, 0.3);
    b.quad(above(o, roof, [from, to]), ceiling);
    let wall = |seed| Face::new([near, -DIP, far, roof], [-4., -2.6], M::BoardH, seed);
    b.quad(site.upright(INNER, [from, to], [-DIP; 2], roof), wall(0.4));
    b.quad(site.upright(-INNER, [to, from], [-DIP; 2], roof), wall(0.7));
    for left in [-3.2, 3.2] {
        let lamp = Face::new([0., 0., 1., 1.], [0.4, 2.4], M::Downlight, 0.5);
        b.quad(above([left, left + 0.4], roof - 0.03, [from + 0.8, from + 3.2]), lamp);
    }
}
