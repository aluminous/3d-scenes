//! Ferns, shrubs, stones and everything else that is not a tree.
use crate::maths::{atan2, cos, half, hypot, sin};
use crate::mesh::{Canvas, Card, Corner, Mesh, Ring, Skin, TURN, card, clump, even, tube};
use crate::noise::{Rng, clamp01, lerp, smooth};
use crate::scans::{Scan, Scans};
use crate::species::{Bark, Leaf, pal, wood};
use crate::vec3::{UP, V3, v3};

const PLANK: f64 = wood(Bark::Wood, "none").code();

/// Everything that is not a tree, in the order of [`crate::species::kind`].
pub fn grow_props(scans: &Scans) -> Vec<Mesh> {
    const FERN: f64 = Leaf::Fern.code(pal("fern"));
    let stone = |scan: &Scan, bark: Bark| scanned(scan, wood(bark, "none").code(), 0.0);
    let [fern, fern2] = &scans.ferns;
    let [rock, rock2, rock3] = &scans.rocks;
    vec![
        scanned(fern, FERN, 0.9),
        scanned(fern2, FERN, 0.9),
        shrub(5, Leaf::Shrub),
        shrub(9, Leaf::Sprig),
        stone(rock, Bark::Rock),
        stone(rock2, Bark::Rocks),
        stone(rock3, Bark::Rock2),
        stone(&scans.log, Bark::Log),
        reeds(),
        lilies(),
        plank(),
        post(),
        lamp(),
        stump(&scans.stump),
        stone(&scans.boulder, Bark::Boulder),
        fallen(21, 2.7, 0.045, wood(Bark::Spruce, "twig").code(), 9),
        fallen(34, 1.9, 0.030, wood(Bark::Oak, "none").code(), 7),
        fallen(47, 8.5, 0.115, wood(Bark::Pine, "silver").code(), 12),
        knees(),
        heath(),
    ]
}

/// The boulder as it is drawn far away.
pub fn far_boulder(scans: &Scans) -> Mesh {
    scanned(&scans.far_boulder, wood(Bark::Boulder, "none").code(), 0.0)
}

/// A scanned mesh. What moves in the wind moves more the higher it is, and sees less sky the further in it is.
fn scanned(scan: &Scan, code: f64, sway: f64) -> Mesh {
    let mut mesh = Mesh::default();
    for corner in &scan.corners {
        let [x, y, z, nx, ny, nz, u, v] = corner.map(f64::from);
        let at = v3(x / 1000.0, y / 1000.0, z / 1000.0);
        let sky = if sway > 0.0 { clamp01(0.45 + hypot([at.x, at.z])) } else { 1.0 };
        mesh.corner(Corner {
            at,
            normal: v3(nx, ny, nz),
            uv: [u / 4096.0, v / 4096.0],
            dat: [code, sway * at.y.max(0.0), atan2(at.z, at.x) * 2.0, sky],
        });
    }
    mesh.i.clone_from(&scan.i);
    mesh
}

/// A stump. Its roots follow the slope of the ground, or the low side would come out of it, and the scan is open
/// underneath. The cut stays level.
fn stump(scan: &Scan) -> Mesh {
    let mut mesh = scanned(scan, wood(Bark::Stump, "none").code(), 0.0);
    for corner in &mut mesh.v {
        let root = 1.0 - smooth(0.1, 0.5, corner.pos[1].into());
        corner.dat[1] = half(-root);
        corner.pos[1] -= 0.13 * root as f32; // what follows the ground is not sunk into it like the rest
    }
    mesh
}

/// A tube through some points, given with their radius. The wind moves its ends as told, and in between accordingly.
fn pipe(mesh: &mut Mesh, points: &[(V3, f64)], sides: usize, code: f64, grain: f64, wind: [f64; 2], phase: f64) {
    let last = (points.len() - 1) as f64;
    let ring =
        |(i, &(at, r)): (usize, &(V3, f64))| Ring { at, r, wind: lerp(wind[0], wind[1], i as f64 / last), tint: 1.0 };
    let rings: Vec<Ring> = points.iter().enumerate().map(ring).collect();
    tube(mesh, &rings, sides, Skin { code, grain, phase }, even);
}

const STILL: [f64; 2] = [0.0, 0.0];
/// For what follows the slope of the ground, see [`crate::mesh::Vertex::dat`].
const ROOTED: [f64; 2] = [-1.0, -1.0];

fn shrub(seed: u32, leaf: Leaf) -> Mesh {
    let (mut mesh, mut rand) = (Mesh::default(), Rng::new(seed));
    let code = leaf.code(pal("shrub"));
    for i in 0..9 {
        let phase = f64::from(i);
        let a = rand.next() * TURN;
        let e = 0.5 + rand.next() * 0.8;
        let way = v3(cos(a) * cos(e), sin(e), sin(a) * cos(e));
        let stem = [(v3(0.0, -0.05, 0.0), 0.022), (way * 0.5, 0.014), (v3(0.0, 0.1, 0.0) + way, 0.006)];
        pipe(&mut mesh, &stem, 4, wood(Bark::Spruce, "twig").code(), 0.3, [0.1, 0.5], phase);
        for _ in 0..6 {
            let along = v3(rand.next() - 0.5, rand.next() * 0.7 + 0.1, rand.next() - 0.5).unit();
            let beside = v3((rand.next() - 0.5) * 0.4, 0.0, (rand.next() - 0.5) * 0.4);
            let at = beside + way * (0.45 + rand.next() * 0.6);
            let across = along.cross(v3(rand.next() - 0.5, rand.next() - 0.5, rand.next() - 0.5)).unit();
            let normal = (at.unit() + UP * 0.5).unit();
            let sky = 0.35 + 0.65 * clamp01(at.length());
            let spray = Card { at, along, across, w: 0.5, h: 0.5, normal, code, wind: 0.5, phase, sky, droop: 0.1 };
            clump(&mut mesh, &spray);
        }
    }
    mesh
}

/// Tufts of long blades that bend outwards, and a few cattails between them.
fn reeds() -> Mesh {
    const TUFTS: usize = 12;
    let (mut mesh, mut rand) = (Mesh::default(), Rng::new(8));
    for tuft in 0..TUFTS {
        let e = tuft as f64 * 2.4; // spread like the seeds of a sunflower
        let out = 0.78 * (tuft as f64 / TUFTS as f64).sqrt();
        let foot = v3(cos(e) * out, -0.2, sin(e) * out);
        let tall = (1.75 - 0.55 * out) * (0.78 + 0.34 * rand.next());
        for blade in 0..5 {
            reed(&mut mesh, &mut rand, foot, tall, blade, e);
        }
        if tuft % 4 == 1 {
            cattail(&mut mesh, &mut rand, foot, tall * 1.12, e);
        }
    }
    mesh
}

/// One of the five blades of a tuft. The picture of reeds shows a whole tuft from the side, so a blade takes its colour
/// from a spot in there that is all leaf.
fn reed(mesh: &mut Mesh, rand: &mut Rng, foot: V3, tall: f64, blade: usize, e: f64) {
    const LEAF: [f64; 3] = [0.385, 0.564, 0.605];
    let turn = e + (blade as f64 + 0.7 * rand.next()) * TURN / 5.0;
    let way = v3(cos(turn), 0.0, sin(turn));
    let twist = turn + 1.4 * (rand.next() - 0.5);
    let across = v3(-sin(twist), 0.0, cos(twist));
    let h = tall * (0.62 + 0.42 * rand.next());
    let (lean, bend) = (0.03 + 0.12 * rand.next(), 0.04 + 0.34 * rand.next() * rand.next());
    let width = 0.011 + 0.005 * rand.next();
    let spot = LEAF[blade % 3] + 0.02 * (rand.next() - 0.5);
    let code = Leaf::Reed.code(pal("reed"));
    let phase = e + blade as f64 * 0.4;
    let first = mesh.count();
    for (t, wide) in [(0.0, 0.7), (0.3, 1.0), (0.58, 0.9), (0.82, 0.55), (1.0, 0.0)] {
        let bent = bend * t * t * t;
        let at = foot + way * (0.02 + h * (lean * t + bent)) + UP * (h * (t - 0.45 * bent));
        for side in if t < 1.0 { &[-1.0, 1.0][..] } else { &[0.0] } {
            mesh.corner(Corner {
                at: at + across * (width * wide * side),
                normal: way * 0.5 + UP * 0.6 + across * (0.5 * side),
                uv: [spot + 0.002 * side, 0.02 + 0.13 * t],
                dat: [code, 0.8 * t * t, phase, 0.35 + 0.65 * t],
            });
        }
    }
    for a in [first, first + 2, first + 4] {
        mesh.triangle([a, a + 1, a + 2]);
        mesh.triangle([a + 1, a + 3, a + 2]);
    }
    mesh.triangle([first + 6, first + 7, first + 8]);
}

/// A stalk with a brown head. Each part takes its colour from one spot of the picture of reeds.
fn cattail(mesh: &mut Mesh, rand: &mut Rng, foot: V3, tall: f64, phase: f64) {
    let tilt = v3(rand.next() - 0.5, 0.0, rand.next() - 0.5) * 0.16;
    let code = Leaf::Reed.code(pal("reed"));
    let mut part = |rings: &[(f64, f64)], sides: u32, uv: [f64; 2]| {
        for (i, &(y, r)) in rings.iter().enumerate() {
            let first = mesh.count();
            for side in 0..=sides {
                let a = f64::from(side) / f64::from(sides) * TURN;
                let normal = v3(cos(a), 0.0, sin(a));
                let wind = 0.35 * (y / tall) * (y / tall);
                let at = foot + tilt * y + UP * y + normal * r;
                mesh.corner(Corner { at, normal, uv, dat: [code, wind, phase, 0.9] });
            }
            for a in (first..first + sides).filter(|_| i > 0) {
                let below = a - sides - 1;
                mesh.triangle([below, a, below + 1]);
                mesh.triangle([below + 1, a, a + 1]);
            }
        }
    };
    let head = tall - 0.28;
    part(&[(0.0, 0.006), (head + 0.01, 0.004)], 3, [0.605, 0.1]);
    part(&[(head, 0.003), (head + 0.015, 0.017), (head + 0.165, 0.016), (head + 0.18, 0.003)], 6, [0.575, 0.74]);
    part(&[(head + 0.18, 0.003), (tall, 0.002)], 3, [0.385, 0.1]);
}

/// Floating leaves around a flower of two crossed cards.
fn lilies() -> Mesh {
    let (mut mesh, mut rand) = (Mesh::default(), Rng::new(12));
    for i in 0..6 {
        let a = rand.next() * TURN;
        let out = if i > 0 { 0.35 + rand.next() * 0.7 } else { 0.0 };
        let size = 0.34 + rand.next() * 0.4;
        let t = rand.next() * TURN;
        let (along, across) = (v3(cos(t), 0.0, sin(t)), v3(-sin(t), 0.0, cos(t)));
        let half = |c: f64| c * size / 2.0;
        let at = v3(cos(a) * out - half(cos(t)), 0.004 * f64::from(i), sin(a) * out - half(sin(t)));
        let code = Leaf::Lily.code(pal("lily"));
        card(&mut mesh, &Card { at, along, across, w: size, h: size, code, ..Card::PLAIN }, 1);
    }
    for lean in [-0.4, 0.4] {
        let petals = Card {
            at: v3(0.12, 0.0, 0.05),
            along: v3(lean, 0.9, 0.1).unit(),
            across: v3(0.1, 0.0, 1.0).unit(),
            w: 0.2,
            h: 0.2,
            code: Leaf::Flower.code(pal("flower")),
            ..Card::PLAIN
        };
        card(&mut mesh, &petals, 1);
    }
    mesh
}

/// A box of wood. The grain runs along its height if that is its longest side.
fn block(mesh: &mut Mesh, middle: [f64; 3], size: [f64; 3], code: f64) {
    let upright = size[1] > size[0] && size[1] > size[2];
    for axis in 0..3 {
        for side in [1.0, -1.0] {
            let mut n = [0.0; 3];
            n[axis] = side;
            // two directions along this face
            let a = [if axis == 0 { 0.0 } else { 1.0 }, 0.0, if axis == 0 { 1.0 } else { 0.0 }];
            let normal = v3(n[0], n[1], n[2]);
            let b = normal.cross(v3(a[0], a[1], a[2]));
            let b = [b.x, b.y, b.z];
            let first = mesh.count();
            for (i, j) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let [x, y, z] = [0, 1, 2].map(|k| middle[k] + (n[k] + a[k] * i + b[k] * j) * size[k] / 2.0);
                let (u, v) = if upright { (x + z, y) } else { (z + y, x) };
                let uv = [u * 1.1, v * 0.55 + 0.3];
                mesh.corner(Corner { at: v3(x, y, z), normal, uv, dat: [code, 0.0, 0.0, 1.0] });
            }
            mesh.triangle([first, first + 1, first + 2]);
            mesh.triangle([first, first + 2, first + 3]);
        }
    }
}

fn plank() -> Mesh {
    let mut mesh = Mesh::default();
    block(&mut mesh, [0.0, -0.03, 0.0], [2.05, 0.06, 0.3], PLANK);
    mesh
}

fn post() -> Mesh {
    let mut mesh = Mesh::default();
    pipe(&mut mesh, &[(v3(0.0, -2.2, 0.0), 0.08), (v3(0.0, 0.12, 0.0), 0.075)], 8, PLANK, 0.4, STILL, 0.0);
    mesh
}

fn lamp() -> Mesh {
    let mut mesh = Mesh::default();
    block(&mut mesh, [0.0, 0.72, 0.0], [0.09, 1.5, 0.09], PLANK);
    block(&mut mesh, [0.13, 1.42, 0.0], [0.36, 0.05, 0.06], PLANK);
    block(&mut mesh, [0.27, 1.31, 0.0], [0.13, 0.2, 0.13], wood(Bark::Glow, "none").code());
    block(&mut mesh, [0.27, 1.43, 0.0], [0.2, 0.035, 0.2], PLANK);
    mesh
}

/// A fallen branch of some length and thickness, with twigs. It lies on the ground and bends with it.
fn fallen(seed: u32, length: f64, thickness: f64, code: f64, twigs: usize) -> Mesh {
    const JOINTS: usize = 8;
    let (mut mesh, mut rand) = (Mesh::default(), Rng::new(seed));
    let mut way = v3(1.0, 0.02, rand.signed() * 0.2).unit();
    let mut p = v3(-length / 2.0, thickness * 0.6, 0.0);
    let mut stem = Vec::new();
    for i in 0..=JOINTS {
        stem.push((p, lerp(thickness, thickness * 0.16, i as f64 / JOINTS as f64)));
        let bend = v3(0.0, rand.signed() * 0.10 - p.y * 0.35, rand.signed() * 0.22);
        way = (way + bend).unit();
        p = p + way * (length / JOINTS as f64);
    }
    pipe(&mut mesh, &stem, 7, code, 0.5, STILL, 0.0);
    for k in 0..twigs {
        let f = 0.18 + 0.8 * (k as f64 + rand.next() * 0.6) / twigs as f64;
        let i = ((f * JOINTS as f64) as usize).min(JOINTS - 1);
        let from = stem[i].0.towards(stem[i + 1].0, f * JOINTS as f64 - i as f64);
        let side = if k % 2 == 1 { 1.0 } else { -1.0 };
        let length = length * (0.12 + 0.2 * rand.next()) * (1.15 - f * 0.6);
        let r = thickness * 0.42 * (1.1 - f * 0.6);
        let mut way = v3(0.75, 0.18 + 0.35 * rand.next(), side * (0.5 + rand.next() * 0.6)).unit();
        let mut end = from;
        let mut twig = vec![(from, r)];
        for share in [0.8, 0.6, 0.4, 0.2] {
            end = end + way * (length / 4.0);
            end.y = end.y.max(0.012);
            twig.push((end, r * share));
            way = (way + v3(rand.signed() * 0.25, -0.18, rand.signed() * 0.35)).unit();
        }
        pipe(&mut mesh, &twig, 4, code, 0.4, STILL, 0.0);
        if length <= 0.3 {
            continue;
        }
        for (j, &(from, _)) in twig.iter().enumerate().take(4).skip(1) {
            let side = if j % 2 == 1 { 1.0 } else { -1.0 };
            let way = v3(0.6 + rand.next() * 0.4, 0.2 * rand.signed(), side * (0.4 + rand.next() * 0.5)).unit();
            let mut tip = from + way * (length * 0.3);
            tip.y = tip.y.max(0.01);
            pipe(&mut mesh, &[(from, r * 0.4), (tip, r * 0.12)], 3, code, 0.4, STILL, 0.0);
        }
    }
    mesh
}

/// Knees that cypress roots put up out of the water.
fn knees() -> Mesh {
    let (mut mesh, mut rand) = (Mesh::default(), Rng::new(6));
    for _ in 0..8 {
        let a = rand.next() * TURN;
        let out = 0.2 + rand.next() * 1.3;
        let h = 0.18 + rand.next() * rand.next() * 0.75;
        let (x, z) = (cos(a) * out, sin(a) * out);
        let w = 0.07 + h * 0.12;
        let knee = [
            (v3(x, -0.3, z), w * 1.7),
            (v3(x, 0.0, z), w * 1.3),
            (v3(x + 0.02, h * 0.45, z), w * 0.85),
            (v3(x + 0.04 * rand.next(), h * 0.85, z), w * 0.55),
            (v3(x + 0.04, h, z), w * 0.12),
        ];
        pipe(&mut mesh, &knee, 7, wood(Bark::Cypress, "none").code(), 0.5, ROOTED, 0.0);
    }
    mesh
}

/// Bilberry.
fn heath() -> Mesh {
    let (mut mesh, mut rand) = (Mesh::default(), Rng::new(19));
    for i in 0..15 {
        let a = rand.next() * TURN;
        let out = rand.next().sqrt() * 0.5;
        let along = v3((rand.next() - 0.5) * 1.1, 1.0, (rand.next() - 0.5) * 1.1).unit();
        let h = 0.24 + rand.next() * 0.2;
        let t = rand.next() * TURN;
        let at = v3(cos(a) * out, -0.03, sin(a) * out);
        let sprig = Card {
            at,
            along,
            across: along.cross(v3(cos(t), 0.0, sin(t))).unit(),
            w: h * 1.1,
            h,
            normal: v3(at.x * 0.7, 1.0, at.z * 0.7).unit(),
            code: Leaf::Sprig.code(pal("heath")),
            wind: 0.4,
            phase: f64::from(i),
            sky: 0.75,
            ..Card::PLAIN
        };
        card(&mut mesh, &sprig, 1);
    }
    mesh
}
