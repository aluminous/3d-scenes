//! Grows plants. Broadleaf trees and old pines grow by space colonisation: shoots creep towards free light inside a
//! crown shape, so no two limbs fork alike. Other conifers are built whorl by whorl. Every plant becomes a mesh at
//! three levels of detail.
mod broadleaf;
mod conifer;
mod hollows;
mod props;

use crate::maths::{acos, atan2, cos, exp, pow, sin};
use crate::mesh::{Card, Mesh, Ring, Skin, TURN, card, clump, even, tube};
use crate::noise::{Rng, clamp01, lerp, smooth};
use crate::species::{Bark, Kind, Leaf, Species, Wood, pal, trees, wood};
use crate::vec3::{V3, v3};
pub use props::{far_boulder, grow_props};

/// A plant before it becomes triangles.
#[derive(Default)]
struct Plant {
    limbs: Vec<Limb>,
    leaves: Vec<Spray>,
}

/// A trunk, a limb or a twig.
struct Limb {
    rings: Vec<Ring>,
    skin: Skin,
    part: Part,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    /// Always drawn. Spreads into roots at its foot.
    Trunk,
    /// Drawn where it is thick enough to be seen.
    Limb,
    /// The same, but never from far away.
    Stub,
}

/// A spray of leaves, and on which levels of detail it appears.
struct Spray {
    card: Card,
    shown: Shown,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// On every level, but fewer and larger ones the farther away.
    Thinned,
    /// The same without growing: beards of moss.
    Moss,
    /// On the levels whose bits are set.
    On(u8),
}

/// Limbs thinner than this are left out, for each level of detail.
const THINNEST: [f64; 3] = [0.0062, 0.026, 0.065];
/// A ring is left out unless it is this far from the last one, or the limb bends by this angle.
const LONGEST: [f64; 3] = [1.3, 2.6, 4.2];
const SHARPEST: [f64; 3] = [0.2, 0.42, 0.6];

/// Grows tree `i` of [`trees`] at three levels of detail. The last one only ever casts far shadows.
pub fn grow_tree(i: usize) -> [Mesh; 3] {
    let tree = &trees()[i];
    let number = i as u32;
    let mut rand = Rng::new(1000 + number * 97);
    let mut plant = match tree.kind {
        Kind::Broad => broadleaf::grow(tree, &mut rand),
        Kind::Conifer => conifer::grow(tree, &mut rand),
    };
    hollows::shade(&mut plant.leaves);
    let mut rand = Rng::new(number * 31 + 7);
    let foot = Foot::new(tree, &mut rand);
    [0, 1, 2].map(|level| {
        let mut mesh = Mesh::default();
        for limb in &plant.limbs {
            draw_limb(&mut mesh, limb, &foot, level);
        }
        if level == 0 {
            foot.draw_roots(&mut mesh, &mut rand);
        }
        draw_leaves(&mut mesh, &plant.leaves, level, tree.leaf.is_needles(), &mut Rng::new(3 + number));
        mesh
    })
}

fn draw_limb(mesh: &mut Mesh, limb: &Limb, foot: &Foot, level: usize) {
    if limb.part == Part::Trunk {
        let rings = foot.add_rings(&limb.rings, level);
        let r = rings[0].r;
        let sides = match level {
            0 if r > 0.5 => 26,
            0 if r > 0.12 => 18,
            0 => 10,
            1 if r > 0.5 => 12,
            1 => 8,
            _ if r > 0.3 => 6,
            _ => 4,
        };
        let rings = simplify(&rings, foot.height * 4.5, level);
        tube(mesh, &rings, sides, limb.skin, |x, z, y| foot.swell(x, z, y));
        return;
    }
    if limb.rings[1].r < THINNEST[level] || limb.part == Part::Stub && level > 0 {
        return;
    }
    let r = limb.rings[0].r;
    let sides = match level {
        0 if r > 0.25 => 12,
        0 if r > 0.12 => 9,
        0 if r > 0.05 => 7,
        0 if r > 0.02 => 5,
        1 if r > 0.12 => 6,
        1 if r > 0.05 => 4,
        _ => 3,
    };
    tube(mesh, &simplify(&limb.rings, -9.0, level), sides, limb.skin, even);
}

/// Leaves out rings that change little. All below the height `low` stay, and so do the ends.
fn simplify(rings: &[Ring], low: f64, level: usize) -> Vec<Ring> {
    let last = rings.len() - 1;
    let mut kept = vec![rings[0]];
    for i in 1..last {
        let (before, ring) = (kept[kept.len() - 1], rings[i]);
        let longest = LONGEST[level] * if ring.r < 0.03 { 0.7 } else { 1.0 };
        let sharpest = SHARPEST[level] * if ring.r < 0.02 { 1.5 } else { 1.0 };
        let bend = || {
            let (a, b) = ((ring.at - before.at).unit(), (rings[i + 1].at - ring.at).unit());
            acos(a.dot(b).clamp(-1.0, 1.0))
        };
        if ring.at.y < low || ring.at.distance(before.at) > longest || bend() > sharpest {
            kept.push(ring);
        }
    }
    kept.push(rings[last]);
    kept
}

fn draw_leaves(mesh: &mut Mesh, leaves: &[Spray], level: usize, needles: bool, rand: &mut Rng) {
    let growth = [1.0, 1.34, 2.7][level];
    let share = [1.0, 0.50, 0.10][level];
    let segments = if level == 0 { 2 } else { 1 };
    for Spray { card: c, shown } in leaves {
        let drawn = match shown {
            Shown::On(levels) => levels & (1 << level) != 0,
            Shown::Thinned | Shown::Moss => rand.next() <= share,
        };
        if !drawn {
            continue;
        }
        let size = if *shown == Shown::Thinned { growth } else { 1.0 };
        // a larger spray also starts further back, so that its middle stays in place
        let at = if size > 1.0 { c.at + c.along * (-(size - 1.0) * c.h * 0.4) } else { c.at };
        let spray = Card { at, w: c.w * size, h: c.h * size, ..*c };
        // Needles sit so close that one would see where they were cut apart
        let loose = level == 0 && !needles && *shown == Shown::Thinned;
        if loose { clump(mesh, &spray) } else { card(mesh, &spray, segments) }
    }
}

/// The foot of a trunk, where it spreads into its roots.
struct Foot<'a> {
    tree: &'a Species,
    /// Directions of the main roots.
    roots: Vec<f64>,
    /// Height by which most of the flare is gone.
    height: f64,
}

impl<'a> Foot<'a> {
    fn new(tree: &'a Species, rand: &mut Rng) -> Self {
        let count = match tree.kind {
            Kind::Broad => tree.roots,
            Kind::Conifer if tree.h > 6.0 => 6,
            Kind::Conifer => 0,
        };
        let direction = |k| (k as f64 + (rand.next() - 0.5) * 0.6) / count as f64 * TURN;
        let height = tree.flare_h.unwrap_or(tree.r * 1.5 + 0.18);
        Foot { tree, roots: (0..count).map(direction).collect(), height }
    }

    /// How much wider the trunk is towards x and z at height y: swollen above every root, and folded.
    fn swell(&self, x: f64, z: f64, y: f64) -> f64 {
        let a = atan2(z, x);
        let flare = self.tree.flare * exp(-y.max(0.0) / self.height);
        let root = self.roots.iter().fold(0.0, |sum, root| sum + pow(cos(a - root).max(0.0), 10.0));
        let folds = self.tree.flute * (1.0 - y / (self.tree.h * 0.16)).max(0.0);
        1.0 + flare * (0.3 + 0.75 * root) + folds * (sin(a * 5.0 + 1.0) * 0.15 + sin(a * 3.0 + 4.0) * 0.12)
    }

    /// Adds rings where the trunk changes its width quickly.
    fn add_rings(&self, trunk: &[Ring], level: usize) -> Vec<Ring> {
        const NEAR: [f64; 10] = [-0.2, 0.0, 0.1, 0.22, 0.38, 0.6, 0.9, 1.3, 1.9, 2.8];
        const FAR: [f64; 3] = [0.0, 0.5, 1.4];
        let heights: &[f64] = if level == 0 { &NEAR } else { &FAR };
        let mut heights = heights.iter().map(|share| share * self.height * 1.6).peekable();
        let mut rings = vec![trunk[0]];
        for pair in trunk.windows(2) {
            let (below, above) = (pair[0], pair[1]);
            while let Some(y) = heights.next_if(|&y| y < above.at.y) {
                let t = (y - below.at.y) / (above.at.y - below.at.y);
                if t > 0.03 && t < 0.97 {
                    rings.push(Ring {
                        at: below.at.towards(above.at, t),
                        r: lerp(below.r, above.r, t),
                        wind: lerp(below.wind, above.wind, t),
                        tint: match self.tree.tone {
                            Some([low, high]) => smooth(low, high, y / self.tree.h),
                            None => lerp(below.tint, above.tint, t),
                        },
                    });
                }
            }
            rings.push(above);
        }
        rings
    }

    /// Roots leave the trunk high, meet the ground, wander along it half buried, and dive. The shader lays them on the
    /// slope, which it knows from their negative wind.
    fn draw_roots(&self, mesh: &mut Mesh, rand: &mut Rng) {
        let tree = self.tree;
        let tall = tree.h > 30.0;
        if tree.kind == Kind::Conifer && !tall {
            return;
        }
        let skin = Skin { code: tree.bark.code(), grain: tree.grain * 0.6, phase: 0.0 };
        for direction in &self.roots {
            let thickness = tree.r * (0.55 + 0.3 * rand.next());
            let reach = if tall { 1.7 + 1.3 * rand.next() } else { 3.2 + 2.6 * rand.next() };
            let length = tree.r * reach + 0.5;
            let turn = (rand.next() - 0.5) * 0.6;
            let wave = rand.next() * TURN;
            let rings = [0.0, 0.1, 0.2, 0.32, 0.45, 0.6, 0.8, 1.0].map(|f| {
                let r = thickness * (1.0 - f * 0.82) * 0.62;
                let a = direction + turn * f * f + 0.16 * f * sin(f * 8.0 + wave);
                let out = tree.r * 0.55 + length * f;
                let buried = 0.35 - 1.75 * f * f + 0.25 * sin(f * 11.0 + wave) * f;
                let y = (tree.r * 1.1 + 0.05) * exp(-f * 8.0) + r * buried - 0.10 * f;
                Ring { at: v3(cos(a) * out, y, sin(a) * out), r, wind: -smooth(0.02, 0.34, f), tint: 0.0 }
            });
            tube(mesh, &rings, 7, skin, even);
        }
    }
}

/// A random vector that reaches up to x, y and z to either side.
fn shake(rand: &mut Rng, x: f64, y: f64, z: f64) -> V3 {
    v3(rand.signed() * x, rand.signed() * y, rand.signed() * z)
}

/// A dead stub on the trunk.
fn add_stub(plant: &mut Plant, tree: &Species, rand: &mut Rng, from: V3, trunk: f64, stretch: f64) {
    const GREY: Wood = wood(Bark::Wood, "grey");
    const BURNT: Wood = wood(Bark::Wood, "burnt");
    let a = rand.next() * TURN;
    let length = (0.25 + rand.next() * rand.next() * 1.5) * stretch;
    let mut way = v3(cos(a), rand.signed() * 0.35 - 0.05, sin(a)).unit();
    let mut at = from + way * trunk;
    let mut points = vec![from, at];
    for _ in 0..3 {
        way = (way + v3(rand.signed() * 0.35, rand.signed() * 0.3 - 0.05, rand.signed() * 0.35)).unit();
        at = at + way * (length / 3.0);
        points.push(at);
    }
    let r = 0.012 + length * 0.012;
    let sway = clamp01(from.y / tree.h) * 0.45;
    let ring =
        |(i, (at, share)): (usize, (V3, f64))| Ring { at, r: r * share, wind: sway + i as f64 * 0.05, tint: 1.0 };
    let bark = if tree.bark.tint == BURNT.tint { BURNT } else { GREY };
    plant.limbs.push(Limb {
        rings: points.into_iter().zip([1.5, 1.2, 1.0, 0.8, 0.4]).enumerate().map(ring).collect(),
        skin: Skin { code: bark.code(), grain: 0.5, phase: a },
        part: Part::Stub,
    });
}

/// A beard of moss below a limb.
fn moss(rand: &mut Rng, from: V3, [least, more]: [f64; 2], wind: f64, phase: f64) -> Spray {
    const CODE: f64 = Leaf::Moss.code(pal("moss"));
    let a = rand.next() * TURN;
    let size = least + rand.next() * more;
    let card = Card {
        at: from + v3(0.0, -size * 1.5, 0.0),
        across: v3(cos(a), 0.0, sin(a)),
        w: size * 0.6,
        h: size * 1.5,
        normal: v3(rand.signed(), 0.4, rand.signed()).unit(),
        code: CODE,
        wind,
        phase,
        sky: 0.85,
        ..Card::PLAIN
    };
    Spray { card, shown: Shown::Moss }
}
