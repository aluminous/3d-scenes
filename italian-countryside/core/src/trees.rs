//! Trees and bushes: a trunk whose branches grow towards the light in the masses of a crown, and twigs at their ends.

use crate::atlas::{BROOM_TWIG, CYPRESS_TWIG, Cell, ELM_TWIG, OAK_TWIG, OLIVE_TWIG, PINE_TWIG, POPLAR_TWIG, SHEET};
use crate::mesh::*;
use crate::noise::{Rng, fbm3, mix, smooth};
use crate::stage::Stage;
use glam::{Vec2, Vec3, vec2, vec3};
use std::collections::HashMap;

/// Meshes by number in the [`Stage`], several of each sort.
#[derive(Default, Debug)]
pub struct Trees {
    /// The large one that hangs over the track.
    pub old_oak: u16,
    pub oaks: Vec<u16>,
    pub elms: Vec<u16>,
    pub bushes: Vec<u16>,
    pub olives: Vec<u16>,
    pub cypresses: Vec<u16>,
    pub poplars: Vec<u16>,
    pub pines: Vec<u16>,
    pub brooms: Vec<u16>,
    pub firs: Vec<u16>,
    /// What each sort's pictures from afar are drawn of: its mesh, its middle and half the size of the picture.
    pub portraits: Vec<Portrait>,
}

pub struct Portrait {
    pub mesh: Mesh,
    pub mid: f32,
    pub half: f32,
    /// Sprays of many twigs, which make up the crown a little farther off, each with half its size.
    pub boughs: Vec<(Mesh, f32)>,
}

impl std::fmt::Debug for Portrait {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} triangles, {:.1} m", self.mesh.tris(), self.half)
    }
}

struct Sort {
    /// Whole height, where the crown begins, half its width, and half the width of the trunk; metres.
    tall: f32,
    clear: f32,
    wide: f32,
    trunk: f32,
    /// Share of the crown's width by height within it.
    form: fn(f32) -> f32,
    /// How many masses of leaves there are, and how large each is as a share of half the crown's width.
    clumps: usize,
    clump: f32,
    /// How far out the masses sit: 0 anywhere, 1 only at the edge.
    shell: f32,
    /// How uneven the outline of the crown is.
    lumps: f32,
    /// How far the trunk goes up through the crown.
    stem: f32,
    /// How much branches strive up, and how crooked they are.
    rise: f32,
    twist: f32,
    /// How far the crown is off the foot.
    lean: Vec2,
    cells: &'static [Cell],
    /// Length of a twig, how many there are close up, and how much they point up.
    twig: f32,
    cards: usize,
    up: f32,
    /// Stems out of the ground.
    stems: usize,
    /// Length of a shoot in twigs, how many twigs it has, and how far they stand off from it.
    shoot: f32,
    leaves: usize,
    spread: f32,
    /// Metres that shoots stand off from the branches.
    loose: f32,
    /// Share of the shoots that close the outside of the crown, wherever the branches are.
    skin: f32,
    /// How much they turn their upper side to the sky, instead of any way.
    flat: f32,
}

const ROUND: fn(f32) -> f32 = |t| (1.0 - (t * 2.0 - 0.86).abs().powf(2.4) * 0.78).max(0.0).powf(0.62);
const OAK: Sort = Sort {
    tall: 12.5,
    clear: 2.6,
    wide: 6.4,
    trunk: 0.40,
    form: ROUND,
    clumps: 64,
    clump: 0.23,
    shell: 0.66,
    lumps: 0.42,
    stem: 0.42,
    rise: 0.10,
    twist: 0.7,
    lean: Vec2::ZERO,
    cells: OAK_TWIG,
    twig: 0.42,
    cards: 13400,
    up: 0.22,
    stems: 1,
    shoot: 1.9,
    leaves: 7,
    spread: 1.0,
    loose: 0.55,
    skin: 0.0,
    flat: 0.75,
};

struct Node {
    at: Vec3,
    from: usize,
    r: f32,
    /// Steps to the farthest tip beyond it.
    left: u32,
}

/// Lets branches grow until they have reached all points of the crown. Returns them and the middles of the masses of leaves.
fn branches(s: &Sort, r: &mut Rng) -> (Vec<Node>, Vec<(Vec3, f32)>) {
    let crown = s.tall - s.clear;
    let step = (s.tall / 40.0).clamp(0.09, 0.42);
    let off = |h: f32| vec3(s.lean.x, 0.0, s.lean.y) * smooth(0.0, s.tall * 0.8, h);
    let mut masses = vec![];
    let turn = r.f() * 6.28;
    for k in 0..s.clumps {
        let t = loop {
            let t = r.f();
            if r.f() < (s.form)(t).max(0.12) {
                break t;
            }
        };
        let size = s.clump * s.wide * r.range(0.72, 1.25);
        let out = ((s.form)(t) * s.wide * mix(r.f().sqrt(), 1.0, s.shell) - size * 0.55).max(0.0);
        let a = turn + k as f32 * 2.39996 + r.s() * 0.5;
        let out = out * (1.0 + s.lumps * fbm3(vec3(a.cos(), t * 1.6, a.sin()) * 0.95 + turn * 9.0, 2, 10));
        let h = (s.clear + crown * t).min(s.tall - size * 0.6);
        masses.push((vec3(a.cos() * out, h, a.sin() * out) + off(h), size));
    }
    let each = (3000 / s.clumps).clamp(8, 60);
    let mut points = vec![];
    for (c, size) in &masses {
        for _ in 0..each {
            let p = *c + r.dir() * *size * r.f().powf(0.45) * vec3(1.0, 0.86, 1.0);
            if p.y > s.clear * 0.55 {
                points.push((p, f32::MAX, 0usize));
            }
        }
    }

    // some light falls between the masses, which makes branches fork on their way to them
    let inner = points.len() / 5;
    for _ in 0..inner {
        let t = r.f();
        let a = r.f() * 6.28;
        let out = (s.form)(t) * s.wide * r.f().sqrt() * 0.8;
        let h = s.clear + crown * t;
        points.push((vec3(a.cos() * out, h, a.sin() * out) + off(h), f32::MAX, 0));
    }

    let mut nodes = vec![Node { at: Vec3::ZERO, from: 0, r: 0.0, left: 0 }];
    let top = s.clear + crown * s.stem;
    let bend = [r.f() * 6.28, r.f() * 6.28, r.range(0.7, 1.3), r.range(1.7, 2.6)];
    for k in 0..s.stems {
        let away = if s.stems > 1 { vec2((k as f32 * 2.4).cos(), (k as f32 * 2.4).sin()) * s.wide * 0.22 } else { Vec2::ZERO };
        let n = (top / step).ceil().max(2.0) as usize;
        let mut from = 0;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let sway = vec2((t * 3.1 * bend[2] + bend[0]).sin() - bend[0].sin(), (t * 3.1 * bend[3] + bend[1]).sin() - bend[1].sin());
            let side = sway * s.twist * top * 0.035 + away * t;
            nodes.push(Node { at: vec3(side.x, top * t, side.y) + off(top * t), from, r: 0.0, left: 0 });
            from = nodes.len() - 1;
        }
    }
    let trunk = nodes.len();
    let kill = (step * 1.7).powi(2);
    let mut last: Vec<Vec3> = vec![Vec3::ZERO; nodes.len()];
    let mut fresh = 0;
    for _ in 0..260 {
        for (p, d, near) in &mut points {
            for (k, n) in nodes.iter().enumerate().skip(fresh) {
                // branches leave the trunk only where the crown begins
                if k < trunk && n.at.y < s.clear * 0.8 {
                    continue;
                }
                let e = n.at.distance_squared(*p);
                if e < *d {
                    (*d, *near) = (e, k);
                }
            }
        }
        fresh = nodes.len();
        points.retain(|p| p.1 > kill);
        let mut pull = vec![Vec3::ZERO; nodes.len()];
        // only what is close to a branch draws it, unless nothing is
        let reach = (s.wide * 0.42).max(step * 4.0).powi(2);
        let any = points.iter().any(|p| p.1 < reach);
        for (p, d, near) in &points {
            if *d < reach || !any {
                pull[*near] += (*p - nodes[*near].at).normalize_or_zero();
            }
        }
        for k in 0..fresh {
            if pull[k] == Vec3::ZERO {
                continue;
            }
            // branches leave the trunk upwards and level out, and wander on their way
            let q = nodes[k].at;
            let out = ((q.x * q.x + q.z * q.z).sqrt() / s.wide).min(1.0);
            let bent =
                vec3(fbm3(q * 0.8 / step.max(0.2) * 0.3, 2, 5), fbm3(q * 0.24 / step.max(0.2), 2, 6), fbm3(q * 0.24 / step.max(0.2), 2, 7));
            let lift = s.rise + 0.55 * (1.0 - out).powi(2) * (1.0 - s.stem);
            let dir =
                (pull[k].normalize_or(Vec3::Y) + Vec3::Y * lift + bent * s.twist * 1.3 + r.dir() * s.twist * 0.22).normalize_or(Vec3::Y);
            if dir.dot(last[k]) > 0.985 {
                continue;
            }
            last[k] = dir;
            nodes.push(Node { at: nodes[k].at + dir * step, from: k, r: 0.0, left: 0 });
            last.push(Vec3::ZERO);
        }
        if nodes.len() == fresh || nodes.len() > 7000 {
            break;
        }
    }

    // a branch is as strong as all that it carries
    const E: f32 = 2.35;
    let tip = 0.004 + 0.0002 * s.tall;
    let mut load = vec![0.0f32; nodes.len()];
    for k in (0..nodes.len()).rev() {
        let own = if load[k] == 0.0 { tip } else { load[k].powf(1.0 / E) };
        nodes[k].r = own;
        if k > 0 {
            let from = nodes[k].from;
            load[from] += own.powf(E);
            nodes[from].left = nodes[from].left.max(nodes[k].left + 1);
        }
    }
    let more = (s.trunk - tip) / (nodes[0].r - tip).max(1e-3);
    for n in &mut nodes {
        n.r = tip + (n.r - tip) * more;
        n.r *= 1.0 + 0.55 * (-n.at.y / (s.trunk * 1.4)).exp();
    }
    // take the kinks out
    for _ in 0..2 {
        let mut main = vec![0usize; nodes.len()];
        for k in 1..nodes.len() {
            let f = nodes[k].from;
            if main[f] == 0 || nodes[k].r > nodes[main[f]].r {
                main[f] = k;
            }
        }
        let old: Vec<Vec3> = nodes.iter().map(|n| n.at).collect();
        for k in trunk..nodes.len() {
            let after = if main[k] == 0 { old[k] } else { old[main[k]] };
            nodes[k].at = old[k] * 0.5 + (old[nodes[k].from] + after) * 0.25;
        }
    }
    (nodes, masses)
}

/// A shoot: a thin branch with twigs to both sides, which is one picture from afar.
#[derive(Clone)]
struct Shoot {
    at: Vec3,
    dir: Vec3,
    side: Vec3,
    /// How it is lit: as part of the mass of leaves that it belongs to, and how much it goes its own way.
    n: Vec3,
    own: Vec3,
    open: f32,
    sway: f32,
    phase: f32,
}

/// Share of the light from the sky that comes through the other shoots.
fn open(shoots: &mut [Shoot], s: &Sort) {
    let size = s.twig * s.shoot;
    let c = s.shoot / 1.8;
    let cell = s.twig * 1.3 * c;
    let key = |p: Vec3| (p / cell).floor().as_ivec3();
    let mut full: HashMap<glam::IVec3, f32> = HashMap::new();
    for t in shoots.iter() {
        *full.entry(key(t.at + t.dir * size * 0.5)).or_default() += 0.21 * s.leaves as f32 / (c * c);
    }
    for t in shoots.iter_mut() {
        let from = t.at + t.dir * size * 0.5;
        let out = vec3(t.n.x, 0.0, t.n.z).normalize_or(Vec3::X);
        let side = vec3(out.z, 0.0, -out.x);
        let ways = [
            Vec3::Y,
            (Vec3::Y + out).normalize(),
            out,
            (side + Vec3::Y * 0.5).normalize(),
            (Vec3::Y * 0.5 - side).normalize(),
            (out - Vec3::Y * 0.6).normalize(),
        ];
        let sum: f32 = ways
            .iter()
            .map(|w| (-0.42 * (1..=4).map(|k| full.get(&key(from + *w * cell * k as f32)).copied().unwrap_or(0.0)).sum::<f32>()).exp())
            .sum();
        t.open = sum / ways.len() as f32;
    }
}

/// Different shoots to a sort of tree.
const SPRAYS: usize = 4;
/// And boughs of many shoots for each of its two coarser levels.
const BOUGHS: usize = 2;
/// As levels get coarser: share of the shoots that are drawn, how much larger they are, and the thinnest branches.
const LEVELS: [(f32, f32, f32); 4] = [(1.0, 1.0, 0.0), (1.0, 1.0, 0.012), (0.85, 1.35, 0.035), (0.27, 2.6, 0.11)];
/// How many more shoots the tree has whose picture is seen from afar. There, nobody would take sky between the leaves for anything
/// but a hole.
const FULLER: f32 = 1.7;

/// A twig of a shoot, in the shoot's own frame and in its lengths: x across, y along it, z to the light.
struct Twig {
    foot: Vec3,
    dir: Vec3,
    side: Vec3,
    n: Vec3,
    long: f32,
    phase: f32,
    dark: f32,
    cell: Cell,
}

fn shoot(s: &Sort, r: &mut Rng) -> Vec<Twig> {
    let twig = 1.0 / s.shoot;
    let n = s.leaves;
    let mut all: Vec<Twig> = (0..n)
        .map(|k| {
            // to one side and to the other, but never as evenly as the parts of one leaf, which it would look like from afar
            let t = ((k as f32 + r.f()) / n as f32).min(1.0);
            let flank = if k + 1 == n { r.s() * 0.6 } else { (k % 2) as f32 * 2.0 - 1.0 };
            let turn = flank * mix(1.30, 0.45, t) * r.range(0.45, 1.25) * s.spread + r.s() * 0.30;
            let dir = vec3(turn.sin(), turn.cos(), r.s() * 0.40).normalize();
            let foot = vec3(r.s() * 0.10 * s.spread, mix(0.02, 1.0 - twig * 0.95, t), r.s() * 0.10);
            let face = (Vec3::Z + r.dir() * 0.62).normalize();
            let side = dir.cross(face).normalize_or(Vec3::X);
            let long = twig * r.range(0.62, 1.10);
            Twig { foot, dir, side, n: side.cross(dir), long, phase: r.f(), dark: 0.0, cell: s.cells[r.below(s.cells.len())] }
        })
        .collect();
    // those behind are in the shade of those before them
    all.sort_by(|a, b| a.foot.z.total_cmp(&b.foot.z));
    all.iter_mut().enumerate().for_each(|(k, t)| t.dark = mix(0.55, 1.0, k as f32 / (n - 1) as f32));
    all
}

/// Its twigs as cards. `place` says where a point and a direction of the shoot's frame are, and `look` how dark and how loose a point is.
fn twigs(m: &mut Mesh, all: &[Twig], place: &dyn Fn(Vec3) -> Vec3, turn: &dyn Fn(Vec3) -> Vec3, look: &dyn Fn(&Twig, f32) -> Look) {
    for t in all {
        let ([x, y, w, h], stalk) = t.cell;
        let wide = t.long * w as f32 / h as f32;
        let uv = |a: f32, b: f32| vec2(x as f32 + w as f32 * a, y as f32 + h as f32 * (1.0 - b)) / SHEET;
        let v = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(a, b)| {
            let p = t.foot + t.dir * t.long * b + t.side * wide * (a - stalk);
            m.put(place(p), turn(t.n + (t.side * (a - 0.5) + t.dir * (b - 0.35)) * 0.9), 0.0, uv(a, b), look(t, b))
        });
        m.quad(Part::Leaf, v[0], v[1], v[2], v[3]);
    }
}

/// The wood of a shoot.
fn stalk(s: &Sort) -> Vec<(Vec3, f32)> {
    let end = 1.0 - 0.8 / s.shoot;
    (0..3).map(|i| (vec3(0.0, i as f32 * 0.5 * end, -0.01), 0.0065 * (1.0 - 0.3 * i as f32))).collect()
}

/// A shoot as it is painted, from its lit side.
fn spray(s: &Sort, all: &[Twig]) -> Mesh {
    let mut m = Mesh::default();
    let size = s.twig * s.shoot;
    let ribs: Vec<(Vec3, f32)> = stalk(s).iter().map(|(p, r)| (*p * size, r * 1.4 * size)).collect();
    m.tube(&ribs, 3, 1.0, 1.0, |_, _, _| 1.0, |_| Look { ao: 0.5, sway: 0.0, phase: 0.5, layer: 7 });
    twigs(&mut m, all, &|p| p * size, &|n| n, &|t, _| Look { ao: t.dark, sway: 0.0, phase: t.phase, layer: 1 });
    m
}

/// What stands for many shoots farther off: a mass of them that is `larger` times as large as one. Were it one shoot, only larger,
/// its leaves would look as large as plates.
fn bough(s: &Sort, sorts: &[Vec<Twig>], larger: f32, r: &mut Rng) -> Mesh {
    let mut m = Mesh::default();
    let size = s.twig * s.shoot;
    let all = size * larger;
    let n = (larger * larger * 1.15).round() as usize;
    // where the middles of the shoots are: as far from each other as they get, in a rounded mass
    let room = vec2(0.5 - 0.40 / larger, 0.5 - 0.40 / larger);
    let mut mids: Vec<Vec2> = vec![];
    while mids.len() < n {
        let tries = (0..12).map(|_| {
            let a = r.f() * std::f32::consts::TAU;
            vec2(a.cos(), a.sin()) * r.f().sqrt() * room
        });
        let gap = |p: &Vec2| mids.iter().map(|q| q.distance(*p)).fold(1.0, f32::min);
        let best = tries.max_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap();
        mids.push(best);
    }
    for (k, mid) in mids.iter().enumerate() {
        // they grow away from the foot of the bough, and those behind are in the shade of those before them
        let near = k as f32 / (n - 1).max(1) as f32;
        let mid = vec3(mid.x, mid.y + 0.5, (near - 0.5) * 0.3) * all;
        let from = vec3(0.0, -0.15 * all, 0.0);
        let dir = ((mid - from).normalize() + vec3(r.s() * 0.55 * s.spread, r.s() * 0.45 * s.spread, r.s() * 0.30)).normalize();
        let side = dir.cross(Vec3::Z + r.dir() * 0.35).normalize();
        let face = side.cross(dir);
        let foot = mid - dir * size * 0.5;
        let place = |p: Vec3| foot + (side * p.x + dir * p.y + face * p.z) * size;
        let turn = |n: Vec3| (side * n.x + dir * n.y + face * n.z).normalize_or(Vec3::Z);
        let dark = mix(0.50, 1.0, near);
        let wood = |ao: f32| Look { ao, sway: 0.0, phase: 0.5, layer: 7 };
        let thick = 0.0065 * size;
        let bent = vec3(foot.x * 0.35, foot.y * 0.5, foot.z);
        m.tube(
            &[(vec3(0.0, 0.0, foot.z), thick * 1.8), (bent, thick * 1.5), (foot, thick)],
            3,
            1.0,
            1.0,
            |_, _, _| 1.0,
            |_| wood(0.35 * dark),
        );
        let ribs: Vec<(Vec3, f32)> = stalk(s).iter().map(|(p, r)| (place(*p), r * size)).collect();
        m.tube(&ribs, 3, 1.0, 1.0, |_, _, _| 1.0, |_| wood(0.5 * dark));
        let look = |t: &Twig, _: f32| Look { ao: t.dark * dark, sway: 0.0, phase: (t.phase + k as f32 * 0.37).fract(), layer: 1 };
        twigs(&mut m, &sorts[(k + r.below(SPRAYS)) % SPRAYS], &place, &turn, &look);
    }
    m
}

/// Its levels, and the tree that is painted for afar. `first`: where its shoots are among the pictures.
fn grow(s: &Sort, seed: u64, first: u8, sorts: &[Vec<Twig>]) -> (Vec<Mesh>, Mesh) {
    let mut r = Rng::new(seed);
    let (nodes, masses) = branches(s, &mut r);
    let mid = vec3(s.lean.x * 0.8, s.clear + (s.tall - s.clear) * 0.42, s.lean.y * 0.8);
    let ends: Vec<usize> = (1..nodes.len()).filter(|k| nodes[*k].left <= 5 && nodes[*k].at.y > s.clear * 0.5).collect();
    let sway = |n: &Node| 0.45 * (1.0 - (n.r / s.trunk).min(1.0).sqrt()) * (n.at.y / s.tall).clamp(0.0, 1.0);
    let usual = s.cards / s.leaves;
    let mut shoots: Vec<Shoot> = (0..(usual as f32 * FULLER) as usize)
        .map(|_| {
            // more of them near the tips
            let k = loop {
                let k = ends[r.below(ends.len())];
                if r.f() < 1.0 - 0.14 * nodes[k].left as f32 {
                    break k;
                }
            };
            let (n, f) = (&nodes[k], &nodes[nodes[k].from]);
            // thin twigs that are not drawn carry them away from the branch
            let mut at = f.at.lerp(n.at, r.f()) + r.dir() * r.f() * s.loose;
            let mut along = (n.at - f.at).normalize_or(Vec3::Y);
            if r.f() < s.skin {
                let t = loop {
                    let t = r.f();
                    if r.f() < (s.form)(t) {
                        break t;
                    }
                };
                let a = r.f() * std::f32::consts::TAU;
                let round = vec3(a.cos(), 0.0, a.sin());
                let high = (s.tall - s.clear) * t;
                let lumps = 1.0 + 0.28 * fbm3(vec3(round.x * 1.4, high * 0.9 / s.wide, round.z * 1.4) + seed as f32, 3, 9);
                let out = (s.form)(t) * s.wide * lumps * mix(0.62, 0.96, r.f().sqrt());
                at = vec3(s.lean.x, 0.0, s.lean.y) * t + round * out + Vec3::Y * (s.clear + high);
                along = (Vec3::Y + round * 0.45).normalize();
            }
            let (mass, _) = masses.iter().min_by(|a, b| a.0.distance_squared(at).total_cmp(&b.0.distance_squared(at))).unwrap();
            let shape = vec3(1.0 / s.wide, 2.0 / (s.tall - s.clear), 1.0 / s.wide);
            let out = ((at - mid) * shape).normalize_or(Vec3::Y);
            let of_mass = (at - *mass).normalize_or(Vec3::Y);
            let dir =
                (along * 0.60 + out * 0.38 + of_mass * 0.20 + Vec3::Y * s.up + r.dir() * 0.80 * s.spread.max(0.4)).normalize_or(Vec3::Y);
            // leaves turn to the light, some more than others
            let light = (Vec3::Y * s.flat + out * 0.55 + r.dir() * 0.75).normalize_or(Vec3::Y);
            let side = dir.cross(light).normalize_or(Vec3::X);
            let face = side.cross(dir);
            let lit = of_mass * 0.40 + out * 0.45 + Vec3::Y * 0.12;
            Shoot { at, dir, side, n: lit, own: face * 0.55, open: 1.0, sway: sway(n), phase: r.f() }
        })
        .collect();
    let mut full = shoots.clone();
    open(&mut full, s);
    open(&mut shoots[..usual], s);

    let paint = |level: usize, shoots: &[Shoot]| {
        let (_, larger, thin) = LEVELS[level];
        let mut m = Mesh::default();
        wood(&mut m, &nodes, s, level, thin * s.trunk / 0.40, &sway);
        let size = s.twig * s.shoot * larger;
        // farther off, neighbours are lit alike, or each picture would look like one large leaf
        let (own, round) = [(1.0, 0.75), (0.50, 0.85), (0.22, 0.40), (0.12, 0.35)][level];
        for (k, t) in shoots.iter().enumerate() {
            let face = t.side.cross(t.dir);
            let lit = (t.n + t.own * own).normalize_or(Vec3::Y);
            // larger ones that stand for others have the same middle
            let foot = t.at - t.dir * (size * 0.5 - s.twig * s.shoot * 0.5);
            let ao = mix(0.20, 1.0, smooth(0.10, 0.62, t.open));
            if level == 0 {
                let place = |p: Vec3| foot + (t.side * p.x + t.dir * p.y + face * p.z) * size;
                let turn = |n: Vec3| lit + (t.side * n.x + t.dir * n.y + face * (n.z - 0.6)) * round;
                let ribs: Vec<(Vec3, f32)> = stalk(s).iter().map(|(p, r)| (place(*p), r * size)).collect();
                let wood = Look { ao: ao * 0.8, sway: t.sway, phase: t.phase, layer: 7 };
                m.tube(&ribs, 3, 1.0, 1.0, |_, _, _| 1.0, |_| wood);
                twigs(&mut m, &sorts[k % SPRAYS], &place, &turn, &|w, b| Look {
                    ao: ao * mix(w.dark, 1.0, 0.45) * mix(0.86, 1.0, b),
                    sway: t.sway + 0.10 * w.foot.y + 0.14 * b,
                    phase: (t.phase + w.phase * 0.35).fract(),
                    layer: 1,
                });
                continue;
            }
            // near by the picture is folded along its middle and hangs over at its end, so that it is never seen as a line
            let fold = if level == 1 { 0.24 } else { 0.0 };
            let mut point = |a: f32, b: f32| {
                let back = fold * ((a - 0.5).abs() * 2.0 - 0.5) + fold * 0.7 * b * b;
                let p = foot + (t.dir * b + t.side * (a - 0.5) - face * back) * size;
                let picture = if level == 1 { k % SPRAYS } else { SPRAYS + (level - 2) * BOUGHS + k % BOUGHS };
                let l = Look { ao: ao * mix(0.86, 1.0, b), sway: t.sway + 0.20 * b, phase: t.phase, layer: first + picture as u8 };
                m.put(p, lit + (t.side * (a - 0.5) + t.dir * (b - 0.35)) * round, 0.0, vec2(a, 1.0 - b), l)
            };
            if level == 1 {
                let v = [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (0.0, 1.0), (0.5, 1.0), (1.0, 1.0)].map(|(a, b)| point(a, b));
                m.quad(Part::Spray, v[0], v[1], v[3], v[4]);
                m.quad(Part::Spray, v[1], v[2], v[4], v[5]);
            } else {
                let v = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(a, b)| point(a, b));
                m.quad(Part::Spray, v[0], v[1], v[2], v[3]);
            }
        }
        m
    };
    let levels = LEVELS.iter().enumerate().map(|(level, (share, ..))| paint(level, &shoots[..(usual as f32 * share) as usize])).collect();
    (levels, paint(0, &full))
}

/// Bark over the branches that are thicker than `thin`.
fn wood(m: &mut Mesh, nodes: &[Node], s: &Sort, level: usize, thin: f32, sway: &dyn Fn(&Node) -> f32) {
    let mut main = vec![0usize; nodes.len()];
    for k in 1..nodes.len() {
        let f = nodes[k].from;
        if main[f] == 0 || nodes[k].r > nodes[main[f]].r {
            main[f] = k;
        }
    }
    let mut starts: Vec<(usize, usize)> = vec![(0, 0)];
    starts.extend((1..nodes.len()).filter(|k| main[nodes[*k].from] != *k).map(|k| (nodes[k].from, k)));
    for (from, first) in starts {
        if nodes[first].r < thin {
            continue;
        }
        let mut path = vec![];
        let mut sways = vec![];
        if from != first {
            path.push((nodes[from].at, nodes[first].r.min(nodes[from].r) * 1.1));
            sways.push(sway(&nodes[from]));
        }
        let mut k = first;
        loop {
            path.push((nodes[k].at, nodes[k].r));
            sways.push(sway(&nodes[k]));
            k = main[k];
            if k == 0 || nodes[k].r < thin * 0.6 {
                break;
            }
        }
        if path.len() < 2 {
            continue;
        }
        // farther off every second or third joint is enough
        if level > 0 {
            let every = level + 1;
            let last = path.len() - 1;
            let keep = |i: &usize| i % every == 0 || *i == last;
            path = (0..=last).filter(keep).map(|i| path[i]).collect();
            sways = (0..=last).filter(keep).map(|i| sways[i]).collect();
        }
        let r = path[0].1;
        let sides = [
            if r > 0.14 {
                18
            } else if r > 0.05 {
                7
            } else if r > 0.018 {
                5
            } else {
                3
            },
            5,
            4,
            3,
        ][level];
        let around = (r * 6.28 / 1.3).round().clamp(1.0, 4.0);
        let n = path.len() - 1;
        // old trunks are uneven and widen to their roots
        let old = if r > 0.1 && level < 2 { 1.0 } else { 0.0 };
        let shape = |a: f32, p: Vec3, r: f32| {
            let foot = (-p.y / (s.trunk * 1.5)).exp() * (0.5 + 0.5 * (a * 5.0 + 1.0).sin()) * 0.55;
            let q = vec3(a.cos(), p.y / r.max(0.05) * 0.35, a.sin());
            1.0 + old * (0.13 * fbm3(q * 1.6, 3, 8) + foot)
        };
        m.tube(&path, sides, around, 2.2, shape, |t| {
            let i = (t * n as f32).round() as usize;
            let deep = smooth(0.0, s.clear * 0.6, path[i].0.y);
            Look { ao: mix(1.0, 0.70, deep), sway: sways[i], phase: 0.5, layer: 7 }
        });
    }
}

/// Pictures to a sort of tree: from all sides, its shoots and its boughs. With 16 sorts, no more than an array of pictures may have.
pub const PICTURES: u8 = (crate::afar::SIDES as usize + SPRAYS + 2 * BOUGHS) as u8;

/// How far each level is used for a tree of 12 metres.
const FAR: [f32; 5] = [15.0, 50.0, 125.0, 310.0, 1e9];

pub fn grow_all(stage: &mut Stage) -> Trees {
    let mut t = Trees::default();
    stage.name = "trees";
    let mut add = |s: &Sort, seed: u64, portraits: &mut Vec<Portrait>| {
        let first = portraits.len() as u8 * PICTURES;
        let mut r = Rng::new(seed + 500);
        let sorts: Vec<Vec<Twig>> = (0..SPRAYS).map(|_| shoot(s, &mut r)).collect();
        let (mut levels, full) = grow(s, seed, first + crate::afar::SIDES as u8, &sorts);
        let (lo, hi) = levels[0].verts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v.pos[1]), hi.max(v.pos[1])));
        let side = levels[0].verts.iter().map(|v| vec2(v.pos[0], v.pos[2]).length()).fold(0.0, f32::max);
        let half = side.max((hi - lo.max(0.0)) * 0.5) * 1.02;
        let mid = (hi + lo.max(0.0)) * 0.5;
        // the last level is a picture that turns to the eye
        let mut far = Mesh::default();
        let l = Look { ao: 1.0, sway: 0.0, phase: 0.0, layer: first };
        let v = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0f32)]
            .map(|(a, b): (f32, f32)| far.put(vec3(a * half, mid + b * half, 0.0), Vec3::Y, 0.0, vec2(a * 0.5 + 0.5, 0.5 - b * 0.5), l));
        far.quad(Part::Far, v[0], v[1], v[2], v[3]);
        let shoot = s.twig * s.shoot * 0.5;
        let mut boughs: Vec<(Mesh, f32)> = sorts.iter().map(|all| (spray(s, all), shoot)).collect();
        for (_, larger, _) in &LEVELS[2..] {
            boughs.extend((0..BOUGHS).map(|_| (bough(s, &sorts, *larger, &mut r), shoot * larger)));
        }
        portraits.push(Portrait { mesh: full, mid, half, boughs });
        levels.push(far);
        let size = (s.tall.max(s.wide * 2.0) / 12.0).clamp(0.30, 1.4);
        if s.tall < 6.0 {
            // few enough triangles to skip the coarse levels, whose sprays are as large as a whole bush
            let far = levels.pop().unwrap();
            levels.truncate(2);
            levels.push(far);
            return stage.kind(levels.into_iter().zip([26.0 * size, 190.0 * size, 1e9]).collect());
        }
        stage.kind(levels.into_iter().zip(FAR.map(|f| f * size)).collect())
    };
    let p = &mut t.portraits;
    t.old_oak = add(
        &Sort {
            tall: 13.5,
            clear: 3.3,
            wide: 7.6,
            trunk: 0.50,
            clumps: 92,
            clump: 0.21,
            lumps: 0.0,
            lean: vec2(-1.2, 0.6),
            cards: 21000,
            twig: 0.38,
            twist: 0.9,
            stem: 0.16,
            rise: 0.30,
            ..OAK
        },
        1,
        p,
    );
    t.oaks.push(add(&OAK, 2, p));
    t.oaks.push(add(&Sort { tall: 10.0, clear: 1.9, wide: 5.6, trunk: 0.34, clumps: 52, cards: 9200, ..OAK }, 3, p));
    t.oaks.push(add(&Sort { tall: 14.0, clear: 3.4, wide: 6.0, trunk: 0.42, shell: 0.55, rise: 0.25, ..OAK }, 4, p));
    let elm = Sort {
        tall: 11.0,
        clear: 1.8,
        wide: 3.9,
        trunk: 0.24,
        clumps: 34,
        clump: 0.34,
        stem: 0.55,
        rise: 0.35,
        cells: ELM_TWIG,
        twig: 0.42,
        cards: 7600,
        up: 0.4,
        loose: 0.4,
        ..OAK
    };
    t.elms.push(add(&elm, 5, p));
    t.elms.push(add(&Sort { tall: 7.5, clear: 1.0, wide: 3.1, trunk: 0.15, ..elm }, 6, p));
    let bush = Sort {
        tall: 3.1,
        clear: 0.15,
        wide: 1.9,
        trunk: 0.045,
        clumps: 22,
        clump: 0.42,
        shell: 0.5,
        stem: 0.4,
        twig: 0.33,
        cards: 2700,
        stems: 5,
        shoot: 1.9,
        leaves: 6,
        loose: 0.12,
        ..elm
    };
    t.bushes.push(add(&bush, 7, p));
    t.bushes.push(add(&Sort { tall: 2.2, wide: 1.7, cells: OAK_TWIG, twig: 0.32, ..bush }, 8, p));
    let olive = Sort {
        tall: 5.2,
        clear: 1.25,
        wide: 2.7,
        trunk: 0.25,
        clumps: 24,
        clump: 0.36,
        shell: 0.55,
        stem: 0.10,
        rise: 0.25,
        twist: 1.3,
        cells: OLIVE_TWIG,
        twig: 0.34,
        cards: 4000,
        up: 0.35,
        shoot: 1.8,
        leaves: 5,
        spread: 0.7,
        loose: 0.15,
        ..OAK
    };
    t.olives.push(add(&olive, 9, p));
    t.olives.push(add(&Sort { tall: 4.5, clear: 1.0, wide: 2.5, trunk: 0.29, ..olive }, 10, p));
    let flame: fn(f32) -> f32 = |t| (smooth(-0.10, 0.16, t) * (1.0 - t.powf(2.1))).max(0.0).powf(0.75);
    let cypress = Sort {
        lumps: 0.0,
        tall: 13.0,
        clear: 0.5,
        wide: 1.15,
        trunk: 0.19,
        form: flame,
        clumps: 110,
        clump: 0.42,
        shell: 0.70,
        stem: 0.92,
        rise: 0.9,
        twist: 0.12,
        cells: CYPRESS_TWIG,
        twig: 0.36,
        cards: 11000,
        up: 2.4,
        shoot: 1.6,
        leaves: 5,
        spread: 0.30,
        loose: 0.10,
        skin: 0.92,
        ..OAK
    };
    t.cypresses.push(add(&cypress, 11, p));
    t.cypresses.push(add(&Sort { tall: 10.0, wide: 0.95, clumps: 90, cards: 8000, ..cypress }, 12, p));
    let poplar = Sort {
        tall: 19.0,
        clear: 1.6,
        wide: 2.3,
        trunk: 0.27,
        clumps: 100,
        clump: 0.38,
        shell: 0.6,
        stem: 0.9,
        rise: 0.8,
        twig: 0.46,
        cards: 7600,
        cells: POPLAR_TWIG,
        up: 0.9,
        shoot: 1.8,
        leaves: 5,
        spread: 0.7,
        loose: 0.2,
        twist: 0.2,
        skin: 0.35,
        ..cypress
    };
    t.poplars.push(add(&poplar, 13, p));
    let dome: fn(f32) -> f32 = |t| (1.0 - t * t * 0.92).max(0.0).sqrt() * smooth(-0.25, 0.12, t);
    let pine = Sort {
        tall: 13.5,
        clear: 9.6,
        wide: 5.4,
        trunk: 0.33,
        form: dome,
        clumps: 58,
        clump: 0.21,
        shell: 0.35,
        stem: 0.10,
        rise: 0.10,
        twist: 0.35,
        cells: PINE_TWIG,
        twig: 0.42,
        cards: 7500,
        flat: 0.10,
        lumps: 0.15,
        up: 0.7,
        shoot: 1.6,
        leaves: 5,
        spread: 0.9,
        loose: 0.2,
        ..OAK
    };
    t.pines.push(add(&pine, 14, p));
    let broom = Sort {
        tall: 1.75,
        clear: 0.05,
        wide: 1.15,
        trunk: 0.03,
        clumps: 16,
        clump: 0.42,
        stem: 0.4,
        stems: 7,
        rise: 0.6,
        twist: 0.2,
        cells: BROOM_TWIG,
        twig: 0.52,
        cards: 520,
        up: 0.9,
        shoot: 1.35,
        leaves: 4,
        spread: 0.4,
        loose: 0.0,
        ..OAK
    };
    t.brooms.push(add(&broom, 15, p));
    let cone: fn(f32) -> f32 = |t| (1.02 - t).max(0.02) * smooth(-0.08, 0.05, t);
    let fir = Sort {
        lumps: 0.0,
        tall: 8.5,
        clear: 0.4,
        wide: 2.1,
        trunk: 0.14,
        form: cone,
        clumps: 90,
        clump: 0.26,
        shell: 0.55,
        stem: 0.96,
        rise: -0.05,
        twist: 0.12,
        cells: CYPRESS_TWIG,
        twig: 0.50,
        cards: 3000,
        up: 0.1,
        shoot: 1.7,
        leaves: 5,
        spread: 0.7,
        loose: 0.0,
        ..OAK
    };
    t.firs.push(add(&fir, 16, p));
    t
}
