//! What people have left in the country: poles with wires, fences, houses, bales of hay, a sign, and a bicycle.

use crate::atlas::BLADES;
use crate::land::{END, LIP, Land};
use crate::mesh::{Copy, Look, Mesh, Part, Rib, whole};
use crate::noise::{Rng, fbm3, mix, smooth};
use crate::stage::Stage;
use crate::woods::FARM;
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

/// Layers of the scanned surfaces.
const THATCH: u8 = 4;
const SCHIST: u8 = 5;
const WOOD: u8 = 8;
const WALL: u8 = 9;
const TILES: u8 = 10;
/// Painted and polished things have no scan but a number, see `paint` in things.wgsl.
const PAINT: u8 = 15;
#[derive(Clone, Copy)]
enum Paint {
    Rubber,
    Chrome,
    Celeste,
    Leather,
    Wicker,
    Shutter,
    Glass,
    White,
    Steel,
    Blue,
}

fn still(ao: f32, layer: u8) -> Look {
    Look { ao, sway: 0.0, phase: 0.5, layer }
}

/// Gives everything in a mesh one paint.
fn coat(mut m: Mesh, paint: Paint) -> Mesh {
    for v in &mut m.verts {
        v.uv[0] = ((paint as usize as f32 + 0.5) / 256.0 * 65535.0) as u16;
        v.mat[3] = PAINT;
    }
    m
}

/// A bar with a round section.
fn bar(points: &[Vec3], r: f32, sides: usize, paint: Paint) -> Mesh {
    let mut m = Mesh::default();
    let path: Vec<_> = points.iter().map(|p| (*p, r)).collect();
    m.tube(&path, sides, 1.0, 1.0, |_, _, _| 1.0, |_| still(1.0, 0));
    coat(m, paint)
}

fn ring(mid: Vec3, r: f32, thick: f32, around: usize, sides: usize, paint: Paint) -> Mesh {
    let points: Vec<_> =
        (0..=around).map(|k| mid + vec3((k as f32 / around as f32 * TAU).cos(), (k as f32 / around as f32 * TAU).sin(), 0.0) * r).collect();
    bar(&points, thick, sides, paint)
}

/// A flat piece seen from its front: lower left, lower right, upper left, upper right. Its texture is as large as `size` metres.
fn plate(m: &mut Mesh, c: [Vec3; 4], size: f32, off: Vec2, look: [Look; 2]) {
    let n = (c[1] - c[0]).cross(c[2] - c[0]);
    let (wide, high) = (c[1].distance(c[0]), c[2].distance(c[0]));
    let uv = [vec2(0.0, high), vec2(wide, high), vec2(0.0, 0.0), vec2(wide, 0.0)];
    let v = std::array::from_fn::<u32, 4, _>(|k| m.put(c[k], n, 0.0, whole((uv[k] + off) / size), look[k / 2]));
    m.quad(Part::Solid, v[0], v[1], v[2], v[3]);
}

/// A box from corner to corner, open below.
fn block(m: &mut Mesh, lo: Vec3, hi: Vec3, size: f32, layer: u8, ao: f32) {
    let p = |x: usize, y: usize, z: usize| vec3([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
    let l = [still(ao, layer); 2];
    plate(m, [p(0, 0, 1), p(1, 0, 1), p(0, 1, 1), p(1, 1, 1)], size, vec2(lo.x.abs(), 0.0), l);
    plate(m, [p(1, 0, 0), p(0, 0, 0), p(1, 1, 0), p(0, 1, 0)], size, vec2(hi.x.abs(), 0.3), l);
    plate(m, [p(1, 0, 1), p(1, 0, 0), p(1, 1, 1), p(1, 1, 0)], size, vec2(lo.z.abs(), 0.7), l);
    plate(m, [p(0, 0, 0), p(0, 0, 1), p(0, 1, 0), p(0, 1, 1)], size, vec2(hi.z.abs(), 1.1), l);
    plate(m, [p(0, 1, 1), p(1, 1, 1), p(0, 1, 0), p(1, 1, 0)], size, Vec2::ZERO, l);
}

// ---- wires and wood

/// Wires between points, each hanging through a little.
fn wires(spans: &[(Vec3, Vec3, f32)], half: f32) -> Mesh {
    let mut m = Mesh::default();
    for (a, b, sag) in spans {
        let n = (a.distance(*b) / 4.0).ceil().clamp(2.0, 12.0) as usize;
        let ribs: Vec<Rib> = (0..=n)
            .map(|k| {
                let t = k as f32 / n as f32;
                Rib { at: a.lerp(*b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t), half, t: 0.4 }
            })
            .collect();
        // piece by piece, each turned to the eye by its own direction: a wire that leads away would twist otherwise
        ribs.windows(2).for_each(|pair| m.stem(pair, BLADES[3], |_| still(1.0, 0)));
    }
    m
}

/// A post out of a split trunk, `high` over the ground and a little in it.
fn post(r: &mut Rng, high: f32, thick: f32, sides: usize) -> Mesh {
    let mut m = Mesh::default();
    let turn = r.f() * 9.0;
    let path = [
        (vec3(0.0, -0.25, 0.0), thick * 1.1),
        (vec3(r.s() * 0.02, high * 0.5, r.s() * 0.02), thick),
        (vec3(r.s() * 0.03, high - 0.012, r.s() * 0.03), thick * 0.9),
        (vec3(0.0, high, 0.0), thick * 0.72),
        (vec3(0.0, high + 0.004, 0.0), 0.001),
    ];
    m.tube(
        &path,
        sides,
        1.0,
        1.2,
        |a, p, _| 1.0 + 0.22 * fbm3(vec3(a.cos(), p.y * 0.6, a.sin()) * 1.3 + turn, 2, 31),
        |t| still(mix(0.45, 1.0, smooth(0.0, 0.5, t)), WOOD),
    );
    m
}

fn rail(m: &mut Mesh, r: &mut Rng, a: Vec3, b: Vec3, thick: f32) {
    let turn = r.f() * 9.0;
    let path: Vec<_> = (0..=3).map(|k| (a.lerp(b, k as f32 / 3.0) + Vec3::Y * r.s() * 0.012, thick * r.range(0.86, 1.1))).collect();
    m.tube(&path, 7, 1.0, 1.2, |ang, p, _| 1.0 + 0.16 * fbm3(vec3(ang.cos(), p.x + p.z, ang.sin()) + turn, 2, 32), |_| still(0.92, WOOD));
}

/// A board from `a` to `b` with broken edges; `up` is out of its broad side.
fn board(m: &mut Mesh, r: &mut Rng, a: Vec3, b: Vec3, up: Vec3, wide: f32, thick: f32) {
    let way = (b - a).normalize();
    let side = way.cross(up).normalize();
    let up = side.cross(way);
    let (x, y, c) = (wide * 0.5, thick * 0.5, thick * 0.2);
    let rim = [
        vec2(x, c - y),
        vec2(x, y - c),
        vec2(x - c, y),
        vec2(c - x, y),
        vec2(-x, y - c),
        vec2(-x, c - y),
        vec2(c - x, -y),
        vec2(x - c, -y),
    ]
    .map(|p| side * p.x + up * p.y);
    let (shift, l) = (vec2(r.f(), r.f()) * 7.0, still(0.95, WOOD));
    let mut round = 0.0;
    for k in 0..8 {
        let (p, q) = (rim[k], rim[(k + 1) % 8]);
        plate(m, [a + q, a + p, b + q, b + p], 1.1, shift + vec2(round, 0.0), [l; 2]);
        round += p.distance(q);
    }
    for (at, out) in [(a, -way), (b, way)] {
        let v = rim.map(|p| m.put(at + p, out, 0.0, whole(shift + vec2(p.dot(side), p.dot(up)) / 1.1), l));
        for k in 1..7 {
            let (p, q) = if out == way { (v[k + 1], v[k]) } else { (v[k], v[k + 1]) };
            m.tri(Part::Solid, v[0], p, q);
        }
    }
}

/// A bench of old boards. Who sits on it looks along z.
fn bench(r: &mut Rng) -> Mesh {
    let mut m = Mesh::default();
    let back = vec3(0.0, 0.24, 0.97).normalize();
    for x in [-0.60f32, 0.62] {
        m.add(&post(r, 0.415, 0.052, 10), Quat::IDENTITY, 1.0, vec3(x, 0.0, 0.15));
        rail(&mut m, r, vec3(x, -0.2, -0.13), vec3(x, 0.89, -0.40), 0.043);
        rail(&mut m, r, vec3(x, 0.385, 0.24), vec3(x, 0.375, -0.30), 0.036);
    }
    // three to sit on and two to lean against
    for (y, z, up) in
        [(0.437, -0.155, Vec3::Y), (0.434, -0.008, Vec3::Y), (0.438, 0.139, Vec3::Y), (0.605, -0.272, back), (0.775, -0.314, back)]
    {
        let (a, b) = (vec3(-0.90 + r.s() * 0.015, y, z), vec3(0.90 + r.s() * 0.015, y + r.s() * 0.005, z));
        board(&mut m, r, a, b, up, 0.137, 0.036);
    }
    m
}

/// A telegraph pole with two arms.
const POLE: f32 = 7.4;
const ARMS: [(f32, f32); 2] = [(POLE - 0.35, 0.78), (POLE - 1.0, 0.62)];
fn pole() -> Mesh {
    let mut m = Mesh::default();
    let path = [
        (vec3(0.0, -0.4, 0.0), 0.145),
        (vec3(0.02, 2.4, 0.0), 0.13),
        (vec3(0.03, 5.0, 0.02), 0.112),
        (vec3(0.0, POLE - 0.02, 0.0), 0.095),
        (vec3(0.0, POLE + 0.03, 0.0), 0.01),
    ];
    m.tube(
        &path,
        12,
        2.0,
        1.6,
        |a, p, _| 1.0 + 0.05 * fbm3(vec3(a.cos(), p.y * 0.3, a.sin()) * 2.0, 2, 33),
        |t| still(mix(0.6, 1.0, smooth(0.0, 0.2, t)), WOOD),
    );
    for (y, half) in ARMS {
        block(&mut m, vec3(-half - 0.08, y - 0.05, 0.09), vec3(half + 0.08, y + 0.05, 0.18), 1.2, WOOD, 0.9);
        for side in [-1.0, 1.0] {
            let at = vec3(side * half, y + 0.05, 0.135);
            m.add(&bar(&[at, at + Vec3::Y * 0.07], 0.009, 5, Paint::Steel), Quat::IDENTITY, 1.0, Vec3::ZERO);
            let mut bell = Mesh::default();
            let up = |d: f32| at + Vec3::Y * d;
            bell.tube(
                &[(up(0.05), 0.030), (up(0.075), 0.036), (up(0.10), 0.024), (up(0.125), 0.030), (up(0.16), 0.018), (up(0.165), 0.001)],
                9,
                1.0,
                1.0,
                |_, _, _| 1.0,
                |_| still(1.0, 0),
            );
            m.add(&coat(bell, Paint::White), Quat::IDENTITY, 1.0, Vec3::ZERO);
        }
    }
    m
}

// ---- houses

struct Hole {
    /// Left, right, lower and upper edge on the wall.
    at: [f32; 4],
    door: bool,
}

/// An upright wall from `a` to `b` as seen from outside, with windows and doors in it. `gable`: how far its middle rises above `high`.
fn wall(m: &mut Mesh, a: Vec3, b: Vec3, high: f32, gable: f32, holes: &[Hole]) {
    const SIZE: f32 = 3.4;
    let wide = a.distance(b);
    let right = (b - a) / wide;
    let out = right.cross(Vec3::Y).normalize();
    let at = |x: f32, y: f32| a + right * x + Vec3::Y * y;
    let (mut xs, mut ys) = (vec![0.0, wide], vec![-1.4, 0.4, high]);
    for h in holes {
        xs.extend(&h.at[..2]);
        ys.extend(&h.at[2..]);
    }
    let sort = |v: &mut Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    };
    sort(&mut xs);
    sort(&mut ys);
    let dim = |y: f32| {
        still(mix(0.62, 1.0, smooth(-0.1, 1.2, y)) * mix(1.0, 0.72, smooth(high - 0.9, high, y) * (gable == 0.0) as u8 as f32), WALL)
    };
    for y in ys.windows(2) {
        for x in xs.windows(2) {
            let mid = vec2(x[0] + x[1], y[0] + y[1]) * 0.5;
            if holes.iter().any(|h| mid.x > h.at[0] && mid.x < h.at[1] && mid.y > h.at[2] && mid.y < h.at[3]) {
                continue;
            }
            plate(
                m,
                [at(x[0], y[0]), at(x[1], y[0]), at(x[0], y[1]), at(x[1], y[1])],
                SIZE,
                vec2(x[0], 12.0 - y[1]),
                [dim(y[0]), dim(y[1])],
            );
        }
    }
    if gable > 0.0 {
        let l = still(0.95, WALL);
        let uv = |x: f32, y: f32| whole(vec2(x, 12.0 - y) / SIZE);
        let v = [(0.0, high), (wide, high), (wide * 0.5, high + gable)].map(|(x, y)| m.put(at(x, y), out, 0.0, uv(x, y), l));
        m.tri(Part::Solid, v[0], v[1], v[2]);
    }
    for h in holes {
        let [x0, x1, y0, y1] = h.at;
        let deep = -out * 0.24;
        let l = [still(0.7, WALL); 2];
        // the sides of the opening, and what closes it
        plate(m, [at(x0, y0), at(x0, y0) + deep, at(x0, y1), at(x0, y1) + deep], SIZE, Vec2::ZERO, l);
        plate(m, [at(x1, y0) + deep, at(x1, y0), at(x1, y1) + deep, at(x1, y1)], SIZE, Vec2::ZERO, l);
        plate(m, [at(x0, y1) + deep, at(x1, y1) + deep, at(x0, y1), at(x1, y1)], SIZE, Vec2::ZERO, [still(0.4, WALL); 2]);
        plate(m, [at(x0, y0), at(x1, y0), at(x0, y0) + deep, at(x1, y0) + deep], SIZE, Vec2::ZERO, [still(1.0, WALL); 2]);
        let mut pane = Mesh::default();
        plate(&mut pane, [at(x0, y0) + deep, at(x1, y0) + deep, at(x0, y1) + deep, at(x1, y1) + deep], 1.0, Vec2::ZERO, [still(0.8, 0); 2]);
        m.add(&coat(pane, if h.door { Paint::Shutter } else { Paint::Glass }), Quat::IDENTITY, 1.0, Vec3::ZERO);
        // stone over it and under it
        let slab = |m: &mut Mesh, lo: f32, hi: f32, more: f32, front: f32| {
            let c = |x: f32, y: f32, z: f32| at(x, y) + out * z;
            let l = [still(1.0, SCHIST); 2];
            plate(
                m,
                [c(x0 - more, lo, front), c(x1 + more, lo, front), c(x0 - more, hi, front), c(x1 + more, hi, front)],
                1.5,
                Vec2::ZERO,
                l,
            );
            plate(m, [c(x0 - more, hi, front), c(x1 + more, hi, front), c(x0 - more, hi, 0.0), c(x1 + more, hi, 0.0)], 1.5, Vec2::ZERO, l);
        };
        slab(m, y1, y1 + 0.17, 0.14, 0.025);
        if !h.door {
            slab(m, y0 - 0.10, y0, 0.10, 0.09);
            // shutters, folded back against the wall
            for side in [-1.0f32, 1.0] {
                let half = (x1 - x0) * 0.5;
                let (from, to) = if side < 0.0 { (x0 - half - 0.02, x0 - 0.02) } else { (x1 + 0.02, x1 + half + 0.02) };
                let mut leaf = Mesh::default();
                let c = |x: f32, y: f32, z: f32| at(x, y) + out * z;
                plate(
                    &mut leaf,
                    [c(from, y0, 0.05), c(to, y0, 0.05), c(from, y1, 0.05), c(to, y1, 0.05)],
                    1.0,
                    Vec2::ZERO,
                    [still(1.0, 0); 2],
                );
                plate(
                    &mut leaf,
                    [c(from, y0, 0.0), c(from, y0, 0.05), c(from, y1, 0.0), c(from, y1, 0.05)],
                    1.0,
                    Vec2::ZERO,
                    [still(1.0, 0); 2],
                );
                plate(&mut leaf, [c(to, y0, 0.05), c(to, y0, 0.0), c(to, y1, 0.05), c(to, y1, 0.0)], 1.0, Vec2::ZERO, [still(1.0, 0); 2]);
                m.add(&coat(leaf, Paint::Shutter), Quat::IDENTITY, 1.0, Vec3::ZERO);
            }
        }
    }
}

/// A house of four walls under a tiled roof whose ridge runs along x. `lo` and `hi` are its corners on the ground.
fn house(m: &mut Mesh, lo: Vec2, hi: Vec2, high: f32, rise: f32, r: &mut Rng) {
    let c = |x: f32, z: f32| vec3(x, 0.0, z);
    let windows = |wide: f32, r: &mut Rng, door: bool| {
        let n = (wide / 3.4).floor().max(1.0) as usize;
        let mut holes = vec![];
        for floor in 0..(high / 3.0).floor() as usize {
            for k in 0..n {
                let mid = (k as f32 + 0.5) * wide / n as f32 + r.s() * 0.12;
                let y = floor as f32 * 3.0;
                if door && floor == 0 && k == n / 2 {
                    holes.push(Hole { at: [mid - 0.62, mid + 0.62, 0.05, 2.25], door: true });
                } else if r.f() < 0.86 {
                    holes.push(Hole { at: [mid - 0.46, mid + 0.46, y + 1.05, y + 2.35], door: false });
                }
            }
        }
        holes
    };
    let (w, d) = (hi.x - lo.x, hi.y - lo.y);
    wall(m, c(lo.x, hi.y), c(hi.x, hi.y), high, 0.0, &windows(w, r, true));
    wall(m, c(hi.x, lo.y), c(lo.x, lo.y), high, 0.0, &windows(w, r, false));
    wall(m, c(hi.x, hi.y), c(hi.x, lo.y), high, rise, &windows(d, r, false));
    wall(m, c(lo.x, lo.y), c(lo.x, hi.y), high, rise, &windows(d, r, false));
    // the roof reaches over the walls
    let (over, side) = (0.55, 0.32);
    let slope = rise / (d * 0.5);
    let ridge = high + rise + 0.10;
    let eaves = high + 0.10 - over * slope;
    let mid = (lo.y + hi.y) * 0.5;
    for way in [1.0f32, -1.0] {
        let edge = mid + way * (d * 0.5 + over);
        let (a, b) = if way > 0.0 { (lo.x - side, hi.x + side) } else { (hi.x + side, lo.x - side) };
        let roof = [vec3(a, eaves, edge), vec3(b, eaves, edge), vec3(a, ridge, mid), vec3(b, ridge, mid)];
        plate(m, roof, 4.4, vec2(way * 1.3 + 2.0, 0.0), [still(1.0, TILES); 2]);
        // its edge and what is seen from below
        let down = Vec3::Y * 0.14;
        plate(m, [roof[0] - down, roof[1] - down, roof[0], roof[1]], 1.6, Vec2::ZERO, [still(0.9, TILES); 2]);
        plate(m, [roof[2] - down, roof[3] - down, roof[0] - down, roof[1] - down], 1.4, Vec2::ZERO, [still(0.35, WOOD), still(0.55, WOOD)]);
        for (p, q) in [(roof[1], roof[3]), (roof[2], roof[0])] {
            plate(m, [p - down, q - down, p, q], 1.6, Vec2::ZERO, [still(0.9, TILES); 2]);
        }
    }
    let mut top = Mesh::default();
    top.tube(
        &[(vec3(lo.x - side, ridge - 0.02, mid), 0.11), (vec3(hi.x + side, ridge - 0.02, mid), 0.11)],
        8,
        1.0,
        1.4,
        |_, _, _| 1.0,
        |_| still(1.0, TILES),
    );
    m.add(&top, Quat::IDENTITY, 1.0, Vec3::ZERO);
}

fn chimney(m: &mut Mesh, x: f32, z: f32, foot: f32, top: f32) {
    block(m, vec3(x - 0.36, foot, z - 0.30), vec3(x + 0.36, top, z + 0.30), 3.0, WALL, 1.0);
    for s in [-0.26, 0.26] {
        block(m, vec3(x + s - 0.06, top, z - 0.26), vec3(x + s + 0.06, top + 0.28, z + 0.26), 1.6, TILES, 0.7);
    }
    block(m, vec3(x - 0.45, top + 0.28, z - 0.40), vec3(x + 0.45, top + 0.36, z + 0.40), 2.0, TILES, 1.0);
}

/// A square tower with a flat pyramid of tiles.
fn tower(m: &mut Mesh, at: Vec2, half: f32, high: f32, rise: f32, openings: bool) {
    let c = |x: f32, z: f32| vec3(at.x + x * half, 0.0, at.y + z * half);
    let ends = [(c(-1.0, 1.0), c(1.0, 1.0)), (c(1.0, 1.0), c(1.0, -1.0)), (c(1.0, -1.0), c(-1.0, -1.0)), (c(-1.0, -1.0), c(-1.0, 1.0))];
    for (a, b) in ends {
        let mut holes = vec![];
        if openings {
            holes.push(Hole { at: [half - 0.32, half + 0.32, high - 2.3, high - 1.2], door: false });
        } else {
            // a belfry
            holes.push(Hole { at: [half - 0.62, half + 0.62, high - 3.9, high - 1.1], door: false });
        }
        wall(m, a, b, high, 0.0, &holes);
        let mid = vec3(at.x, high + rise, at.y);
        let out = (b - a).normalize().cross(Vec3::Y);
        let (p, q) = (
            a + Vec3::Y * (high - 0.05) + out * 0.4 - (b - a).normalize() * 0.4,
            b + Vec3::Y * (high - 0.05) + out * 0.4 + (b - a).normalize() * 0.4,
        );
        let n = (q - p).cross(mid - p);
        let l = still(1.0, TILES);
        let wide = p.distance(q);
        let long = mid.distance((p + q) * 0.5);
        let v =
            [(p, vec2(0.0, long)), (q, vec2(wide, long)), (mid, vec2(wide * 0.5, 0.0))].map(|(p, uv)| m.put(p, n, 0.0, whole(uv / 4.4), l));
        m.tri(Part::Solid, v[0], v[1], v[2]);
        plate(m, [q - out * 0.5, p - out * 0.5, q, p], 1.4, Vec2::ZERO, [still(0.4, WOOD); 2]);
    }
}

// ---- the bicycle

const WHEEL: f32 = 0.345;

fn wheel(m: &mut Mesh, hub: Vec3, fine: bool) {
    let (n, k) = if fine { (40, 8) } else { (16, 4) };
    let mut put = |p: Mesh| m.add(&p, Quat::IDENTITY, 1.0, Vec3::ZERO);
    put(ring(hub, WHEEL - 0.016, 0.016, n, k, Paint::Rubber));
    put(ring(hub, WHEEL - 0.036, 0.009, n, k, Paint::Chrome));
    if !fine {
        return;
    }
    put(bar(&[hub - Vec3::Z * 0.045, hub + Vec3::Z * 0.045], 0.016, 8, Paint::Chrome));
    let mut spokes = Mesh::default();
    for i in 0..32 {
        let a = i as f32 / 32.0 * TAU;
        let side = if i % 2 == 0 { 0.028 } else { -0.028 };
        let lean = if i % 4 < 2 { 0.35 } else { -0.35 };
        let p = |a: f32, r: f32| hub + vec3(a.cos() * r, a.sin() * r, 0.0);
        let ribs =
            [Rib { at: p(a + lean, 0.018) + Vec3::Z * side, half: 0.0011, t: 0.5 }, Rib { at: p(a, WHEEL - 0.040), half: 0.0011, t: 0.5 }];
        spokes.stem(&ribs, BLADES[3], |_| still(1.0, 0));
    }
    put(spokes);
}

/// A city bicycle on its wheels; it stands along x, and leans when it is placed.
fn bicycle(fine: bool) -> Mesh {
    let mut m = Mesh::default();
    let sides = if fine { 9 } else { 5 };
    let (rear, front) = (vec3(-0.53, WHEEL, 0.0), vec3(0.55, WHEEL, 0.0));
    let (crank, seat) = (vec3(-0.09, 0.285, 0.0), vec3(-0.24, 0.80, 0.0));
    let (head, neck) = (vec3(0.355, 0.86, 0.0), vec3(0.405, 0.665, 0.0));
    wheel(&mut m, rear, fine);
    wheel(&mut m, front, fine);
    let z = Vec3::Z;
    let mut put = |p: Mesh| m.add(&p, Quat::IDENTITY, 1.0, Vec3::ZERO);
    let c = Paint::Celeste;
    put(bar(&[crank, seat], 0.0150, sides, c));
    put(bar(&[seat + vec3(0.012, -0.045, 0.0), head + vec3(0.008, -0.03, 0.0)], 0.0135, sides, c));
    put(bar(&[crank, neck], 0.0155, sides, c));
    put(bar(&[head, neck], 0.0185, sides, c));
    for s in [-1.0, 1.0] {
        put(bar(&[crank + z * s * 0.03, rear + z * s * 0.052], 0.0085, sides, c));
        put(bar(&[seat + vec3(0.0, -0.06, s * 0.012), rear + z * s * 0.052], 0.0075, sides, c));
        put(bar(
            &[
                neck + vec3(0.0, -0.015, s * 0.042),
                neck + vec3(0.032, -0.12, s * 0.046),
                neck + vec3(0.088, -0.26, s * 0.046),
                front + z * s * 0.046,
            ],
            0.0095,
            sides,
            c,
        ));
        // the bars sweep back to the grips
        let mid = head + vec3(-0.035, 0.145, 0.0);
        put(bar(
            &[
                mid,
                mid + vec3(0.045, 0.015, s * 0.10),
                mid + vec3(0.03, 0.045, s * 0.20),
                mid + vec3(-0.07, 0.045, s * 0.265),
                mid + vec3(-0.17, 0.035, s * 0.285),
            ],
            0.0105,
            sides,
            Paint::Chrome,
        ));
        put(bar(&[mid + vec3(-0.075, 0.045, s * 0.266), mid + vec3(-0.19, 0.034, s * 0.289)], 0.0155, sides, Paint::Leather));
        // pedals
        let arm = vec3(0.10, -0.13, 0.0) * s;
        put(bar(&[crank + z * s * 0.065, crank + arm + z * s * 0.075], 0.0085, sides, Paint::Chrome));
        put(bar(&[crank + arm + z * s * 0.085, crank + arm + z * s * 0.175], 0.020, 4, Paint::Rubber));
    }
    put(bar(&[neck + z * -0.045, neck + z * 0.045], 0.013, sides, c));
    put(bar(&[head, head + vec3(-0.035, 0.145, 0.0)], 0.0115, sides, Paint::Chrome));
    put(bar(&[seat, seat + vec3(-0.032, 0.115, 0.0)], 0.0115, sides, Paint::Chrome));
    // mudguards
    for (hub, from, to) in [(rear, 0.10f32, PI + 0.35), (front, 0.95, PI + 0.55)] {
        let arc: Vec<_> =
            (0..=16).map(|k| mix(from, to, k as f32 / 16.0)).map(|a| hub + vec3(a.cos(), a.sin(), 0.0) * (WHEEL + 0.022)).collect();
        let mut guard = Mesh::default();
        for w in arc.windows(2) {
            let up = [(w[0] - hub).normalize(), (w[1] - hub).normalize()];
            let v = [w[1] - z * 0.026, w[0] - z * 0.026, w[1] + z * 0.026, w[0] + z * 0.026];
            let n = [up[1] - z * 0.7, up[0] - z * 0.7, up[1] + z * 0.7, up[0] + z * 0.7];
            let i = std::array::from_fn::<u32, 4, _>(|k| guard.put(v[k], n[k], 0.0, Vec2::ZERO, still(1.0, 0)));
            guard.quad(Part::Solid, i[0], i[1], i[2], i[3]);
            let i = std::array::from_fn::<u32, 4, _>(|k| guard.put(v[k], -n[k], 0.0, Vec2::ZERO, still(0.5, 0)));
            guard.quad(Part::Solid, i[1], i[0], i[3], i[2]);
        }
        put(coat(guard, c));
    }
    // chain wheel, chain and its guard
    put(ring(crank + z * 0.045, 0.088, 0.005, 20, 4, Paint::Chrome));
    put(bar(&[crank + vec3(0.0, 0.092, 0.045), rear + vec3(0.0, 0.035, 0.045)], 0.004, 4, Paint::Steel));
    put(bar(&[crank + vec3(0.0, -0.092, 0.045), rear + vec3(0.0, -0.035, 0.045)], 0.004, 4, Paint::Steel));
    put(ring(rear + z * 0.045, 0.036, 0.006, 12, 4, Paint::Steel));
    // saddle
    let mut saddle = Mesh::default();
    let s = seat + vec3(-0.045, 0.145, 0.0);
    let path: Vec<_> = [(-0.135, 0.004), (-0.115, 0.066), (-0.06, 0.078), (0.0, 0.052), (0.06, 0.028), (0.125, 0.020), (0.142, 0.004)]
        .iter()
        .map(|(x, r)| (s + vec3(*x, 0.0, 0.0), *r))
        .collect();
    saddle.tube(&path, 12, 1.0, 1.0, |a, _, _| if a.sin() * 0.0 + a.cos() < 0.0 { 1.0 } else { 0.9 }, |_| still(1.0, 0));
    for v in &mut saddle.verts {
        v.pos[1] = s.y + (v.pos[1] - s.y) * if v.pos[1] > s.y { 0.42 } else { 0.7 };
    }
    put(coat(saddle, Paint::Leather));
    // a basket before the bars
    let b = head + vec3(0.215, 0.02, 0.0);
    let mut basket = Mesh::default();
    for row in 0..5 {
        let t = row as f32 / 4.0;
        let (x, w) = (mix(0.095, 0.130, t), mix(0.135, 0.175, t));
        let rim: Vec<_> = (0..=20)
            .map(|k| {
                let a = k as f32 / 20.0 * TAU;
                let q = vec2(a.cos(), a.sin());
                let k = (q.x.abs().powf(4.0) + q.y.abs().powf(4.0)).powf(-0.25);
                b + vec3(q.x * k * x, mix(-0.10, 0.11, t), q.y * k * w)
            })
            .collect();
        basket.add(&bar(&rim, if row == 4 { 0.011 } else { 0.0065 }, 5, Paint::Wicker), Quat::IDENTITY, 1.0, Vec3::ZERO);
        if let (0, true) = (row, fine) {
            for k in 0..20 {
                let a = k as f32 / 20.0 * TAU;
                let q = vec2(a.cos(), a.sin());
                let k = (q.x.abs().powf(4.0) + q.y.abs().powf(4.0)).powf(-0.25);
                let p = |x: f32, w: f32, y: f32| b + vec3(q.x * k * x, y, q.y * k * w);
                basket.add(
                    &bar(&[p(0.095, 0.135, -0.10), p(0.130, 0.175, 0.11)], 0.0055, 4, Paint::Wicker),
                    Quat::IDENTITY,
                    1.0,
                    Vec3::ZERO,
                );
            }
        }
    }
    put(basket);
    put(bar(&[b + vec3(0.06, -0.135, 0.0), b + vec3(0.10, -0.135, 0.0), b + vec3(0.135, -0.135, 0.0)], 0.034, 12, Paint::Chrome));
    m
}

/// The round sign of a cycle path.
fn sign() -> Mesh {
    let mut m = Mesh::default();
    let mut put = |p: Mesh| m.add(&p, Quat::IDENTITY, 1.0, Vec3::ZERO);
    put(bar(&[vec3(0.0, -0.4, 0.0), vec3(0.0, 1.2, 0.0), vec3(0.0, 2.55, 0.0)], 0.030, 12, Paint::Steel));
    let mid = vec3(0.0, 2.30, 0.045);
    let disc = |r: f32, z: f32, paint: Paint| {
        let mut d = Mesh::default();
        let c = d.put(mid + Vec3::Z * z, Vec3::Z, 0.0, Vec2::ZERO, still(1.0, 0));
        let rim: Vec<u32> = (0..36)
            .map(|k| {
                d.put(
                    mid + vec3((k as f32 / 36.0 * TAU).cos() * r, (k as f32 / 36.0 * TAU).sin() * r, z),
                    Vec3::Z,
                    0.0,
                    Vec2::ZERO,
                    still(1.0, 0),
                )
            })
            .collect();
        (0..36).for_each(|k| d.tri(Part::Solid, c, rim[k], rim[(k + 1) % 36]));
        coat(d, paint)
    };
    put(disc(0.30, 0.0, Paint::White));
    put(disc(0.285, 0.003, Paint::Blue));
    let mut back = disc(0.30, 0.0, Paint::Steel);
    back.verts.iter_mut().for_each(|v| (v.pos[0], v.pos[2], v.nrm[2]) = (-v.pos[0], v.pos[2] - 0.006, -127));
    put(back);
    // a bicycle in lines
    let p = |x: f32, y: f32| mid + vec3(x, y - 0.015, 0.006);
    for x in [-0.105, 0.105] {
        put(ring(p(x, -0.05), 0.068, 0.0075, 22, 4, Paint::White));
    }
    let lines: [&[Vec3]; 7] = [
        &[p(-0.105, -0.05), p(-0.05, 0.055), p(0.06, 0.055)],
        &[p(-0.105, -0.05), p(-0.015, -0.05), p(0.06, 0.055)],
        &[p(-0.015, -0.05), p(-0.062, 0.085)],
        &[p(-0.085, 0.088), p(-0.035, 0.088)],
        &[p(0.105, -0.05), p(0.055, 0.092)],
        &[p(0.055, 0.092), p(0.090, 0.105)],
        &[p(0.055, 0.092), p(0.040, 0.105)],
    ];
    lines.iter().for_each(|l| put(bar(l, 0.0075, 4, Paint::White)));
    m
}

/// A round bale of hay on its side.
fn bale(r: &mut Rng, sides: usize) -> Mesh {
    let mut m = Mesh::default();
    let (wide, big) = (0.62, 0.76);
    let turn = r.f() * 9.0;
    let path = [
        (vec3(0.0, big * 0.96, -wide), big * 0.97),
        (vec3(0.0, big * 0.96, -wide * 0.4), big),
        (vec3(0.0, big * 0.96, wide * 0.4), big),
        (vec3(0.0, big * 0.96, wide), big * 0.97),
    ];
    let lumpy = move |a: f32, p: Vec3, _: f32| 1.0 + 0.035 * fbm3(vec3(a.cos() * 2.0, a.sin() * 2.0, p.z * 1.2) + turn, 3, 41);
    m.tube(&path, sides, 5.0, 1.0, lumpy, |_| still(0.95, THATCH));
    for v in &mut m.verts {
        // it lies on its own weight, in the shade below
        v.pos[1] = v.pos[1].max(0.03);
        v.mat[0] = (255.0 * smooth(-0.1, 0.9, v.pos[1]).max(0.35)) as u8;
    }
    for z in [-1.0f32, 1.0] {
        let mid = vec3(0.0, big * 0.96, z * wide);
        let l = still(0.9, THATCH);
        let c = m.put(mid + Vec3::Z * z * 0.02, Vec3::Z * z, 0.0, whole(vec2(4.0, 4.0)), l);
        let rim: Vec<u32> = (0..sides)
            .map(|k| {
                let a = k as f32 / sides as f32 * TAU;
                let q = vec3(a.cos(), a.sin(), 0.0) * big * 0.97;
                m.put(
                    (mid + q).max(vec3(-9.0, 0.03, -9.0)),
                    (Vec3::Z * z + q * 0.25).normalize(),
                    0.0,
                    whole(vec2(4.0 + a * 2.0, 4.0 + 0.7)),
                    l,
                )
            })
            .collect();
        for k in 0..sides {
            let (a, b) = (rim[k], rim[(k + 1) % sides]);
            if z > 0.0 { m.tri(Part::Solid, c, a, b) } else { m.tri(Part::Solid, c, b, a) }
        }
    }
    m
}

/// A stone the size of a fist, flat and round; `fine`: how often its faces are divided.
pub fn pebble(seed: u64, fine: usize, layer: u8) -> Mesh {
    let mut r = Rng::new(seed);
    let (flat, long, turn) = (r.range(0.45, 0.8), r.range(0.7, 1.0), r.f() * 40.0);
    let mut m = Mesh::default();
    let n = 4 + 3 * fine;
    let rows = 2 + 2 * fine;
    let point = |i: usize, j: usize| {
        let (a, b) = (i as f32 / n as f32 * TAU, j as f32 / rows as f32 * PI);
        let d = vec3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
        d * (1.0 + 0.34 * fbm3(d * 1.3 + turn, 2, 51)) * vec3(1.0, flat, long)
    };
    for j in 0..=rows {
        for i in 0..=n {
            let p = point(i % n, j);
            let nrm = p / vec3(1.0, flat * flat, long * long);
            m.put(
                p + Vec3::Y * flat * 0.45,
                nrm,
                0.0,
                whole(vec2(turn % 1.0 + i as f32 / n as f32 * 0.4, j as f32 / rows as f32 * 0.2)),
                still(mix(0.5, 1.0, smooth(-0.6, 0.5, p.y)), layer),
            );
        }
    }
    for j in 0..rows as u32 {
        for i in 0..n as u32 {
            let w = n as u32 + 1;
            m.quad(Part::Solid, j * w + i, j * w + i + 1, (j + 1) * w + i, (j + 1) * w + i + 1);
        }
    }
    m
}

// ---- where they are

/// Points beside the track every `step` metres from `from` to `to`, `off` metres to the right of its middle.
fn beside(land: &Land, from: f32, to: f32, step: f32, off: f32) -> Vec<(Vec3, Vec2)> {
    let n = ((to - from) / step).floor() as usize;
    (0..=n)
        .map(|k| {
            let m = land.mark(from + k as f32 * step);
            let p = vec2(m.pos.x, m.pos.z) + vec2(-m.dir.y, m.dir.x) * off;
            (land.at(p), m.dir)
        })
        .collect()
}

pub fn place(stage: &mut Stage, land: &Land) -> Vec<(u16, Copy)> {
    stage.name = "buildings, fences and poles";
    let mut out = vec![];
    let mut r = Rng::new(4711);
    let old = |r: &mut Rng| vec3(1.0, 0.97, 0.92) * r.range(0.85, 1.2);
    let yaw = |d: Vec2| d.x.atan2(d.y);
    // something that is made once for its place: `base` is where its own origin lies
    let mut once = |out: &mut Vec<(u16, Copy)>, m: Mesh, far: f32, base: Vec3, tint: Vec3| {
        let kind = stage.kind(vec![(m, far), (Mesh::default(), 1e9)]);
        out.push((kind, Copy { pos: base, tint, give: 0.0, ..Default::default() }));
    };
    let wire = Vec3::splat(0.10);

    // telegraph poles along the plain
    let along = beside(land, -291.0, 520.0, 45.0, 6.8);
    let base = along[12].0;
    let mut spans = vec![];
    let ends = |(p, d): &(Vec3, Vec2)| {
        let side = vec3(-d.y, 0.0, d.x);
        ARMS.iter().flat_map(|(y, half)| [-1.0, 1.0].map(|s| *p + side * (s * half) + Vec3::Y * (y + 0.17)).to_vec()).collect::<Vec<_>>()
    };
    for w in along.windows(2) {
        spans.extend(ends(&w[0]).into_iter().zip(ends(&w[1])).map(|(a, b)| (a - base, b - base, 0.62)));
    }
    once(&mut out, wires(&spans, 0.0042), 1e9, base, wire);

    // a fence of posts and wire on the right of the poppies
    let from = land.progress(vec2(34.0, 274.0));
    let to = land.progress(vec2(-6.0, 178.0));
    let posts = beside(land, from, to, 2.7, 3.7);
    let base = posts[posts.len() / 2].0;
    let mut spans = vec![];
    let mut fence = Mesh::default();
    let tops: Vec<Vec3> = posts
        .iter()
        .map(|(p, _)| {
            let lean = Quat::from_euler(glam::EulerRot::XYZ, r.s() * 0.09, r.f() * 6.0, r.s() * 0.09);
            let (high, thick) = (r.range(1.05, 1.28), r.range(0.036, 0.055));
            fence.add(&post(&mut r, high, thick, 7), lean, 1.0, *p - base);
            lean * Vec3::Y
        })
        .collect();
    for k in 0..posts.len() - 1 {
        for h in [0.34, 0.66, 0.98] {
            let at = |k: usize| posts[k].0 + tops[k] * h - base;
            spans.push((at(k), at(k + 1), r.range(0.01, 0.05)));
        }
    }
    once(&mut out, fence, 160.0, base, vec3(1.0, 0.98, 0.95));
    once(&mut out, wires(&spans, 0.0016), 160.0, base, wire * 1.5);

    // rustic rails on the left, with crossed poles between the posts
    for (a, b, off) in [
        (vec2(20.0, 250.0), vec2(1.0, 208.0), -3.8),
        (vec2(-20.0, -38.0), vec2(-54.0, -76.0), 3.9),
        (vec2(114.0, -748.0), vec2(118.0, -800.0), 3.6),
    ] {
        let line = beside(land, land.progress(a), land.progress(b), 2.3, off);
        let base = line[line.len() / 2].0;
        let mut m = Mesh::default();
        for (p, _) in &line {
            m.add(&post(&mut r, 1.12, 0.062, 9), Quat::from_rotation_y(r.f() * 6.0), 1.0, *p - base);
        }
        for w in line.windows(2) {
            let (p, q) = (w[0].0 - base, w[1].0 - base);
            let up = |y: f32| Vec3::Y * y;
            let on = (q - p).cross(Vec3::Y).normalize() * 0.05;
            rail(&mut m, &mut r, p + up(1.04), q + up(1.04), 0.046);
            rail(&mut m, &mut r, p + up(0.16) + on, q + up(0.98) + on, 0.036);
            rail(&mut m, &mut r, p + up(0.98) - on, q + up(0.16) - on, 0.036);
        }
        once(&mut out, m, 260.0, base, vec3(1.12, 1.02, 0.90));
    }

    // the farm: a house with a wing and a dovecote
    let facing = vec2(0.93, 0.37);
    let mut farm = Mesh::default();
    house(&mut farm, vec2(-8.0, -4.6), vec2(8.0, 4.6), 6.3, 2.0, &mut r);
    chimney(&mut farm, 4.6, -1.7, 6.6, 9.0);
    chimney(&mut farm, -5.2, 1.4, 6.8, 8.9);
    house(&mut farm, vec2(8.0, -4.2), vec2(15.5, 2.6), 3.4, 1.5, &mut r);
    tower(&mut farm, vec2(-9.8, -2.4), 2.1, 10.6, 1.1, true);
    let mut plain = Mesh::default();
    house(&mut plain, vec2(-5.6, -3.8), vec2(5.6, 3.8), 5.9, 1.8, &mut r);
    chimney(&mut plain, 2.6, 1.3, 6.2, 8.3);
    let mut barn = Mesh::default();
    house(&mut barn, vec2(-7.5, -4.0), vec2(7.5, 4.0), 3.6, 1.9, &mut r);
    let mut church = Mesh::default();
    house(&mut church, vec2(-9.0, -4.4), vec2(9.0, 4.4), 7.6, 2.4, &mut r);
    tower(&mut church, vec2(-10.8, -5.6), 1.9, 19.5, 2.4, false);
    let stone = vec3(1.34, 1.16, 0.92);
    let kinds: Vec<u16> = [farm, plain, barn, church].into_iter().map(|m| stage.kind(vec![(m, 1e9)])).collect();
    let mut build = |kind: usize, p: Vec2, d: Vec2, light: f32| {
        // as deep as its lowest corner
        let low = [vec2(7.0, 5.0), vec2(-7.0, 5.0), vec2(7.0, -5.0), vec2(-7.0, -5.0)]
            .iter()
            .map(|o| land.smooth_height(p + *o))
            .fold(f32::MAX, f32::min);
        let y = mix(low, land.smooth_height(p), 0.5);
        out.push((kinds[kind], Copy { pos: vec3(p.x, y, p.y), yaw: yaw(d), tint: stone * light, give: 0.0, ..Default::default() }));
    };
    build(0, FARM, facing, 1.0);
    build(2, FARM + vec2(8.0, 27.0), vec2(-facing.y, facing.x), 0.95);
    // single farms on the slopes, and a village round its church
    for (x, z, dx, dz, k) in [
        (-610.0, 260.0, 0.8, 0.6, 1),
        (-590.0, 281.0, -0.6, 0.8, 2),
        (470.0, 40.0, -0.9, 0.3, 1),
        (-420.0, -520.0, 0.5, 0.86, 1),
        (640.0, -190.0, -0.7, 0.7, 1),
        (300.0, 640.0, -0.3, 0.95, 1),
        (322.0, 655.0, 0.95, 0.3, 2),
        (-330.0, 690.0, 0.9, -0.2, 1),
    ] {
        build(k, vec2(x, z), vec2(dx, dz).normalize(), r.range(0.85, 1.1));
    }
    for (hill, around, count) in [(vec2(-1180.0, -640.0), 62.0, 26), (vec2(1240.0, 260.0), 50.0, 15), (vec2(-820.0, 1330.0), 55.0, 17)] {
        // up to the top of the hill
        let mut top = hill;
        for _ in 0..90 {
            let step = [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y].map(|d| top + d * 9.0);
            top = step.into_iter().fold(top, |a, b| if land.smooth_height(b) > land.smooth_height(a) { b } else { a });
        }
        build(3, top, vec2(0.4, 0.9).normalize(), 1.0);
        for k in 0..count {
            let a = k as f32 * 2.39996;
            let p = top + vec2(a.cos(), a.sin() * 0.8) * (22.0 + around * ((k as f32 + 0.5) / count as f32).sqrt());
            let d = Vec2::from_angle(a + (r.below(3) as f32 - 1.0) * 1.4 + r.s() * 0.2);
            build(if r.f() < 0.8 { 1 } else { 2 }, p, d, r.range(0.80, 1.25));
        }
    }

    // hay in the mown fields
    let bales: Vec<u16> =
        (0..3).map(|_| stage.kind(vec![(bale(&mut r, 26), 60.0), (bale(&mut r, 10), 420.0), (Mesh::default(), 1e9)])).collect();
    for (at, turn, count) in
        [(vec2(26.0, 392.0), 0.3, 9), (vec2(150.0, 200.0), 1.1, 10), (vec2(-120.0, 170.0), 0.7, 8), (vec2(150.0, -330.0), 0.2, 7)]
    {
        for k in 0..count {
            let p = at + Vec2::from_angle(turn).rotate(vec2((k % 4) as f32 * 19.0 + r.s() * 6.0, (k / 4) as f32 * 22.0 + r.s() * 6.0));
            if land.lane(p).abs() > 7.0 && land.water(p).is_none() && land.cover_at(p).wood < 0.1 && land.normal(p).y > 0.97 {
                let c = Copy {
                    pos: land.at(p) - Vec3::Y * 0.02,
                    yaw: turn + r.s() * 0.5,
                    scale: r.range(0.95, 1.08),
                    tint: vec3(1.5, 1.32, 0.95) * r.range(0.85, 1.1),
                    give: 0.0,
                    ..Default::default()
                };
                out.push((bales[k % 3], c));
            }
        }
    }

    // the poles themselves
    let kind = stage.kind(vec![(pole(), 1e9)]);
    for (p, d) in &along {
        out.push((
            kind,
            Copy {
                pos: *p,
                yaw: yaw(*d),
                lean: vec2(r.s(), r.s()) * 0.02,
                tint: old(&mut r) * vec3(1.0, 0.92, 0.84),
                give: 0.0,
                ..Default::default()
            },
        ));
    }

    // signs of the cycle path, turned to those who come
    let kind = stage.kind(vec![(sign(), 90.0), (Mesh::default(), 1e9)]);
    for (s, off) in [(196.0, 2.9), (land.progress(vec2(44.0, -512.0)), -2.8)] {
        let (p, d) = beside(land, s, s, 1.0, off)[0];
        out.push((kind, Copy { pos: p, yaw: yaw(-d) + 0.12, lean: vec2(0.02, -0.015), give: 0.0, ..Default::default() }));
    }

    // a bench before the waterfall
    let to = vec2(LIP.x, LIP.z);
    let kind = stage.kind(vec![(bench(&mut r), 90.0), (Mesh::default(), 1e9)]);
    let p = END + (to - END).normalize().perp() * 3.7;
    out.push((kind, Copy { pos: land.at(p), yaw: yaw(to - p), tint: vec3(1.12, 1.05, 0.96), give: 0.0, ..Default::default() }));

    // a bicycle against the rails
    let kind = stage.kind(vec![(bicycle(true), 24.0), (bicycle(false), 130.0), (Mesh::default(), 1e9)]);
    let d = land.mark(land.progress(land.rest)).dir;
    out.push((
        kind,
        Copy { pos: land.at(land.rest), yaw: (-d.y).atan2(d.x), lean: vec2(d.y, -d.x) * 0.19, give: 0.0, ..Default::default() },
    ));
    out
}
