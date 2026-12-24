//! The coral reef: a reef flat with a small sand cay, spurs of coral that reach out from it, and coral heads that
//! stand on white sand. Then everything that grows on it, and the fish and the turtle that live there.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::f64::consts::{FRAC_PI_4, TAU};
use std::iter;
use std::rc::Rc;

use crate::corals::Coral::{self, *};
use crate::corals::{self, Hue, Plant};
use crate::fish::{self, Fish, Loner, Manner, Place, School, Threat, Who};
use crate::math::{Rng, V3, mix, mix3, smooth, v3};
use crate::ocean::{COARSE, HALF};
use crate::quality::Quality;
use crate::reach::Ray;
use crate::shape::{Fine, Model};
use crate::terrain::{Baked, Spot, hash, noise, soft_min};
use crate::things::{Kind, Rig, Skin};
use crate::turtle::{self, Turtle};
use crate::work::{Job, pause};
use crate::world::{Found, Life, World};

/// A coral head on the sand, or the cay, whose height counts from the water.
struct Mound {
    x: f64,
    z: f64,
    r: f64,
    tall: f64,
}
impl Mound {
    /// Distance to its middle.
    fn far(&self, x: f64, z: f64) -> f64 {
        (x - self.x).hypot(z - self.z)
    }
}
const HEADS: [Mound; 7] = [
    Mound { x: 2.65, z: 3.05, r: 1.25, tall: 1.50 },
    Mound { x: -0.75, z: 4.45, r: 1.00, tall: 1.25 },
    Mound { x: 4.45, z: -0.35, r: 1.05, tall: 1.40 },
    Mound { x: 0.75, z: 1.75, r: 0.80, tall: 0.85 },
    Mound { x: 4.60, z: 2.10, r: 0.52, tall: 0.55 },
    Mound { x: 1.15, z: 4.70, r: 0.45, tall: 0.42 },
    Mound { x: -0.35, z: 2.75, r: 0.50, tall: 0.50 },
];
const CAY: Mound = Mound { x: -3.35, z: -3.45, r: 1.15, tall: 0.40 };

/// Distance to the middle of the cay, in its radii.
fn off_cay(x: f64, z: f64) -> f64 {
    (x - CAY.x).hypot((z - CAY.z) * 1.1) / CAY.r
}
/// Height of the sand.
fn bed(x: f64, z: f64) -> f64 {
    -4.55 + 0.26 * noise(x * 0.25 + 2.0, z * 0.25 + 8.0) + 0.10 * noise(x * 0.7, z * 0.7 + 3.0)
}

/// Height of the ground at a point, without its relief.
pub fn height(x: f64, z: f64) -> f64 {
    let d = soft_min(z + HALF, x + HALF, 3.0) + 0.5 * noise(x * 0.45 + 9.0, z * 0.45) + 0.16 * noise(x * 1.3, z * 1.3 + 4.0);
    // Spurs of coral, with grooves of sand between them
    let spur = 0.5 + 0.5 * ((x - z) * 1.237425 + 1.6 * noise((x - z) * 0.247485, 2.5) + 0.4).sin();
    let out = d - 1.45 - 1.15 * spur;
    let flat = -0.58 - 0.05 * d + 0.13 * noise(x * 0.9 + 3.0, z * 0.9);
    let slope = -0.72 - 1.55 * out - 0.26 * (out * 4.6 + 2.0 * noise(x * 0.5, z * 0.5 + 40.0)).sin(); // with ledges
    let bed = bed(x, z);
    let mut y = -soft_min(-soft_min(flat, slope, 0.40), -bed, 0.8);
    for head in &HEADS {
        let far = head.far(x, z);
        if far < 2.0 * head.r {
            let q = far / (head.r * (1.0 + 0.42 * noise(x * 1.2 + head.x, z * 1.2 + head.z)));
            y = -soft_min(-y, -(bed + head.tall * (1.05 - q.powf(2.3))), 0.30);
        }
    }
    let c = off_cay(x, z) / (1.0 + 0.25 * noise(x * 0.8 + 30.0, z * 0.8));
    -soft_min(-y, 0.62 * c * c - CAY.tall, 0.22)
}

/// How much of a place is living reef and not sand.
fn living(x: f64, z: f64, h: f64) -> f64 {
    smooth(0.16, 0.42, h - bed(x, z) + 0.16 * noise(x * 2.1, z * 2.1 + 60.0)) * smooth(0.95, 1.35, off_cay(x, z) + 0.3 * noise(x * 1.3 + 5.0, z * 1.3))
}

/// Living crusts that cover the rock in patches, large and small: which one is here (0 to 1), and how far in from its
/// edge (0: bare rock). They are cut out of a solid pattern, so that they do not run down steep walls in streaks.
fn crusts(x: f64, y: f64, z: f64) -> [(f64, f64); 2] {
    [(x, 0.42), (x + 7.0, 0.19)].map(|(x, size)| {
        let p = v3(x, y, z) / size;
        let p = p + v3(0.5, 0.4, -0.5) * noise(p.x * 1.7, p.z * 1.7 + y) - 0.5;
        let (mut id, mut most) = (0.0, 0.0);
        for n in 0..8 {
            let cell = p.floor() + v3((n & 1) as f64, (n >> 1 & 1) as f64, (n >> 2) as f64);
            let (a, b) = ((cell.x + cell.y * 57.0) as i64, (cell.z + cell.y * 23.0) as i64);
            let middle = cell + 0.7 * (v3(hash(a + 37, b + 11), hash(a + 71, b + 53), hash(a + 5, b + 91)) - 0.5);
            let inside = 1.0 - p.distance(middle) / (0.40 + 0.48 * hash(a, b));
            if inside > most {
                (id, most) = (hash(a, b) * 7.13 % 1.0, inside);
            }
        }
        (id, most)
    })
}

/// Lumps and crusts on the reef, and ripples on the sand.
pub fn relief(x: f64, z: f64, h: f64, slope: f64) -> f64 {
    let (reef, ridge) = (living(x, z, h), 1.0 - 2.4 * noise(x * 1.7 + 8.0, z * 1.7).abs());
    let mut lumps = 0.10 * ridge * ridge + 0.13 * noise(x * 3.1 + 8.0, z * 3.1).abs() + 0.07 * noise(x * 6.6, z * 6.6 + 3.0).abs() + 0.035 * noise(x * 13.0, z * 13.0);
    if reef > 0.0 {
        let [(_, large), (_, small)] = crusts(x, h, z);
        lumps += 0.065 * large.sqrt() + 0.035 * small.sqrt();
    }
    reef * (lumps - 0.12) + (1.0 - reef) * 0.8 * crate::sand::relief(x, z, h, slope)
}

/// Old coral rock, grown over with algae: ochre, olive, and the pink of the crusts that hold a reef together.
const ROCK: [[f64; 3]; 6] = [[0.36, 0.30, 0.17], [0.27, 0.27, 0.13], [0.47, 0.41, 0.27], [0.42, 0.25, 0.26], [0.31, 0.29, 0.17], [0.40, 0.31, 0.33]];
const CRUSTS: [[f64; 3]; 10] = [
    [0.40, 0.27, 0.07], [0.21, 0.29, 0.07], [0.31, 0.24, 0.10], [0.50, 0.19, 0.22], [0.24, 0.27, 0.09],
    [0.46, 0.17, 0.045], [0.27, 0.16, 0.36], [0.45, 0.35, 0.17], [0.10, 0.27, 0.17], [0.34, 0.09, 0.13],
];

/// Colour of the rock, and how much of it there is on the sand.
pub fn tint(x: f64, z: f64, spot: &Spot) -> [f64; 4] {
    let reef = living(x, z, spot.h);
    if reef == 0.0 {
        return [0.0; 4];
    }
    let rock = |n: f64| {
        let u = ((0.5 + n) * ROCK.len() as f64).clamp(0.0, ROCK.len() as f64 - 1.001);
        mix3(ROCK[u as usize], ROCK[u as usize + 1], smooth(0.25, 0.75, u.fract()))
    };
    let mut c = mix3(rock(noise(x * 0.8 + 70.0, z * 0.8)), rock(0.9 * noise(x * 2.7, z * 2.7 + 70.0)), 0.5);
    c = mix3(c, [0.62, 0.57, 0.45], 0.35 * smooth(0.1, 0.5, noise(x * 4.1 + 3.0, z * 4.1)));
    for (id, inside) in crusts(x, spot.h, z) {
        // It grows at the edge, where it is palest
        let crust = mix3(CRUSTS[(id * 9.99) as usize], [0.85; 3], 0.16 * smooth(0.22, 0.05, inside));
        c = mix3(c, crust, 0.88 * smooth(0.0, 0.10, inside));
    }
    let [r, g, b] = c.map(|v| v * mix(0.34, 1.12, spot.open));
    [r, g, b, reef]
}

// ---------------------------------------------------------------- what grows on it

/// Its colours. The first ones are the commonest.
fn hues(coral: Coral) -> &'static [Hue] {
    match coral {
        Staghorn => &[[[0.36, 0.20, 0.055], [0.80, 0.66, 0.38]], [[0.30, 0.27, 0.05], [0.72, 0.70, 0.28]], [[0.10, 0.16, 0.40], [0.34, 0.52, 0.95]]],
        Bush => &[[[0.26, 0.07, 0.36], [0.62, 0.32, 0.88]], [[0.58, 0.09, 0.17], [0.98, 0.42, 0.46]], [[0.20, 0.30, 0.05], [0.60, 0.78, 0.18]], [[0.56, 0.25, 0.03], [0.98, 0.64, 0.15]]],
        Fingers => &[[[0.46, 0.30, 0.05], [0.82, 0.62, 0.18]], [[0.22, 0.27, 0.07], [0.50, 0.60, 0.20]], [[0.32, 0.18, 0.36], [0.62, 0.42, 0.70]]],
        Fan => &[[[0.42, 0.03, 0.30], [0.78, 0.10, 0.52]], [[0.66, 0.06, 0.02], [0.96, 0.22, 0.05]], [[0.68, 0.40, 0.02], [0.96, 0.72, 0.14]]],
        Maze => &[[[0.36, 0.25, 0.07], [0.5, 0.4, 0.14]], [[0.20, 0.29, 0.06], [0.36, 0.46, 0.1]], [[0.28, 0.21, 0.09], [0.4, 0.3, 0.14]]],
        Stars => &[[[0.42, 0.24, 0.07], [0.5, 0.4, 0.14]], [[0.17, 0.27, 0.10], [0.3, 0.5, 0.2]], [[0.42, 0.15, 0.11], [0.6, 0.3, 0.2]]],
        Boulder => &[[[0.42, 0.33, 0.10], [0.58, 0.48, 0.18]], [[0.25, 0.30, 0.09], [0.42, 0.48, 0.18]], [[0.32, 0.23, 0.38], [0.48, 0.38, 0.54]]],
        Cauliflower => &[[[0.54, 0.11, 0.18], [0.96, 0.46, 0.50]], [[0.44, 0.31, 0.12], [0.88, 0.72, 0.40]], [[0.36, 0.07, 0.33], [0.80, 0.32, 0.74]], [[0.20, 0.27, 0.05], [0.56, 0.68, 0.22]]],
        Table => &[[[0.33, 0.22, 0.055], [0.70, 0.54, 0.20]], [[0.19, 0.24, 0.07], [0.46, 0.56, 0.22]], [[0.32, 0.18, 0.14], [0.70, 0.46, 0.36]]],
        Lettuce => &[[[0.50, 0.15, 0.03], [0.94, 0.44, 0.12]], [[0.17, 0.29, 0.05], [0.46, 0.66, 0.15]], [[0.34, 0.09, 0.28], [0.68, 0.32, 0.66]]],
        Pipes => &[[[0.82, 0.50, 0.02], [1.00, 0.76, 0.14]], [[0.32, 0.09, 0.56], [0.58, 0.32, 0.84]], [[0.84, 0.22, 0.03], [1.00, 0.46, 0.12]]],
        Anemone => &[[[0.46, 0.44, 0.17], [0.96, 0.46, 0.80]]],
        Starfish => &[[[0.90, 0.24, 0.02], [1.00, 0.50, 0.08]], [[0.03, 0.10, 0.72], [0.12, 0.30, 0.95]], [[0.72, 0.03, 0.04], [0.95, 0.26, 0.15]]],
    }
}

#[derive(Clone, Copy)]
enum Zone {
    Flat,
    Slope,
    Head,
    Sand,
}

/// How a coral grows.
struct Habit {
    /// Its smallest and its largest size.
    from: f64,
    to: f64,
    /// How upright it stands on a slope.
    upright: f64,
    /// For a size of 1: its height, and how deep it is sunk into the rock.
    tall: f64,
    sink: f64,
    /// How much it likes each zone.
    likes: [f64; 4],
}
fn habit(coral: Coral) -> Habit {
    match coral {
        Table => Habit { from: 0.28, to: 0.55, upright: 0.95, tall: 0.62, sink: 0.0, likes: [0.25, 1.0, 1.0, 0.0] },
        Staghorn => Habit { from: 0.22, to: 0.40, upright: 0.75, tall: 1.22, sink: 0.05, likes: [0.4, 1.0, 1.0, 0.02] },
        Boulder => Habit { from: 0.18, to: 0.44, upright: 0.15, tall: 0.60, sink: 0.36, likes: [0.8, 1.0, 0.8, 0.06] },
        Maze => Habit { from: 0.18, to: 0.40, upright: 0.12, tall: 0.50, sink: 0.34, likes: [0.9, 0.9, 1.0, 0.03] },
        Stars => Habit { from: 0.16, to: 0.36, upright: 0.12, tall: 0.50, sink: 0.34, likes: [0.8, 0.9, 1.0, 0.03] },
        Lettuce => Habit { from: 0.16, to: 0.32, upright: 0.6, tall: 0.86, sink: 0.08, likes: [0.5, 1.0, 1.0, 0.0] },
        Fan => Habit { from: 0.28, to: 0.46, upright: 0.75, tall: 1.25, sink: 0.02, likes: [0.0, 1.0, 1.0, 0.0] },
        Fingers => Habit { from: 0.15, to: 0.30, upright: 0.7, tall: 0.92, sink: 0.05, likes: [0.8, 0.8, 1.0, 0.02] },
        Cauliflower => Habit { from: 0.10, to: 0.22, upright: 0.5, tall: 0.62, sink: 0.26, likes: [1.0, 1.0, 1.0, 0.02] },
        Bush => Habit { from: 0.11, to: 0.24, upright: 0.65, tall: 0.84, sink: 0.08, likes: [1.0, 1.0, 1.0, 0.01] },
        Pipes => Habit { from: 0.15, to: 0.28, upright: 0.85, tall: 1.08, sink: 0.05, likes: [0.0, 1.0, 1.0, 0.0] },
        Starfish => Habit { from: 0.10, to: 0.15, upright: 0.0, tall: 0.19, sink: 0.0, likes: [0.0, 0.03, 0.06, 1.0] },
        Anemone => Habit { from: 0.30, to: 0.34, upright: 0.5, tall: 0.86, sink: 0.04, likes: [0.0, 1.0, 1.0, 1.0] },
    }
}

/// What grows together, the biggest first.
const GARDENS: [&[Coral]; 5] = [
    &[Table, Staghorn, Table, Bush, Cauliflower, Lettuce, Bush, Cauliflower, Fingers, Bush],
    &[Maze, Boulder, Stars, Fan, Bush, Cauliflower, Maze, Fingers, Cauliflower, Bush],
    &[Staghorn, Staghorn, Boulder, Lettuce, Cauliflower, Cauliflower, Bush, Stars, Bush],
    &[Fan, Pipes, Lettuce, Stars, Cauliflower, Fingers, Pipes, Bush, Cauliflower, Maze],
    &[Boulder, Table, Fingers, Lettuce, Bush, Cauliflower, Maze, Cauliflower, Bush],
];

/// A coral, and where it stands.
struct Stand {
    coral: Coral,
    x: f64,
    z: f64,
    size: f64,
    /// Height of its top.
    top: f64,
    /// Its foot in the rock, the way it grows, and how it is turned about that.
    at: V3,
    up: V3,
    yaw: f64,
}
impl Stand {
    /// Plainer models will do for small and distant ones: how fine, and whether it is one of the smallest.
    fn detail(&self, quality: Quality, exact: bool) -> (Fine, bool) {
        let near = HALF - self.x.max(self.z) < 2.4 && self.size > if self.coral == Staghorn { 0.27 } else { 0.17 };
        let fine = match quality {
            Quality::Low if !exact => Fine::Rough,
            Quality::High if near => Fine::Rich,
            _ => Fine::Plain,
        };
        (fine, self.size < 0.165 && matches!(self.coral, Bush | Cauliflower))
    }
}

/// Decides where everything stands.
struct Plan<'a> {
    ground: &'a Baked,
    dice: Rng,
    list: Vec<Stand>,
}

impl Plan<'_> {
    fn zone(&self, x: f64, z: f64) -> Zone {
        let y = self.ground.height(x, z);
        if living(x, z, y) < 0.35 {
            Zone::Sand
        } else if y > -1.15 {
            Zone::Flat
        } else if HEADS.iter().any(|h| h.far(x, z) < h.r * 1.05) {
            Zone::Head
        } else {
            Zone::Slope
        }
    }

    fn plant(&mut self, coral: Coral, x: f64, z: f64, size: f64) {
        let Habit { upright, tall, sink, .. } = habit(coral);
        let land = |x, z| self.ground.height(x, z);
        let (y, n) = (land(x, z), v3(land(x - 0.08, z) - land(x + 0.08, z), 0.16, land(x, z - 0.08) - land(x, z + 0.08)).normalize());
        let (at, up) = (v3(x, y, z) - n * ((sink + 0.02) * size), n.lerp(V3::Y, upright).normalize());
        self.list.push(Stand { coral, x, z, size, top: y + size * tall, at, up, yaw: self.dice.next() * TAU });
    }

    /// Plants it if it can grow there. big: from 0 to 1. need: how much room it wants
    fn put(&mut self, coral: Coral, x: f64, z: f64, big: f64, need: f64) -> bool {
        let Habit { from, to, tall, likes, .. } = habit(coral);
        let edge = HALF - x.abs().max(z.abs());
        if edge < from * 0.8 {
            return false;
        }
        let size = mix(from, to, big).min(edge / 0.95).min((-0.22 - self.ground.height(x, z)) / tall); // small enough to fit in
        if size < from * 0.6 || self.dice.next() > likes[self.zone(x, z) as usize] || CAY.far(x, z) < CAY.r + size + 0.05 {
            return false;
        }
        let crowded = self.list.iter().any(|o| {
            let need = if coral == Fan || o.coral == Fan { need * 0.5 } else { need };
            (o.x - x).hypot(o.z - z) < need * (o.size + size)
        });
        if !crowded {
            self.plant(coral, x, z, size);
        }
        !crowded
    }

    /// Tries it at any place in a square.
    fn toss(&mut self, coral: Coral, [from, to]: [f64; 2], big: f64, need: f64) -> bool {
        let [x, z] = [(); 2].map(|_| mix(from, to, self.dice.next()));
        let big = big * self.dice.next();
        self.put(coral, x, z, big, need)
    }
}

async fn plan(ground: &Baked, few: bool) -> Vec<Stand> {
    let mut plan = Plan { ground, dice: Rng(12), list: vec![] };
    plan.plant(Anemone, 3.55, 3.95, 0.34);
    // Gardens first: along the glass, on the heads, at the brink of the slope, and on the flat
    let mut spots = vec![];
    for Mound { x, z, r, .. } in HEADS.iter().filter(|h| h.tall > 0.8) {
        spots.push([*x, *z]);
        spots.extend([1.0, 2.0, 3.0].map(|i| (i * 2.1 + x).sin_cos()).map(|(s, c)| [x + 0.62 * r * c, z + 0.62 * r * s]));
    }
    for _ in 0..900 {
        if spots.len() == if few { 45 } else { 74 } {
            break;
        }
        let (u, edge) = (plan.dice.next(), HALF - 0.28 - 0.35 * plan.dice.next());
        let x = if u < 0.22 { edge } else { plan.dice.next() * 9.4 - 4.7 };
        let z = if (0.22..0.44).contains(&u) { edge } else { plan.dice.next() * 9.4 - 4.7 };
        let good = match plan.zone(x, z) {
            Zone::Sand => false,
            Zone::Flat => plan.dice.next() >= 0.45,
            _ => true,
        };
        if good && spots.iter().all(|[a, b]| (a - x).hypot(b - z) >= 0.62) {
            spots.push([x, z]);
        }
    }
    pause().await;
    for (i, [x, z]) in spots.into_iter().enumerate() {
        let garden = GARDENS[(plan.dice.next() * GARDENS.len() as f64) as usize];
        let n = if few { 7 } else { garden.len() };
        for (k, coral) in garden[..n].iter().enumerate() {
            let out = if k == 0 { 0.0 } else { 0.16 + 0.62 * (k as f64 / n as f64).sqrt() };
            for _ in 0..7 {
                let ((s, c), l) = ((plan.dice.next() * TAU).sin_cos(), out * (0.6 + 0.7 * plan.dice.next()));
                let big = plan.dice.next().powf(1.5) * if k < 2 { 1.0 } else { 0.8 };
                if plan.put(*coral, x + l * c, z + l * s, big, 0.60) {
                    break;
                }
            }
        }
        if i % 12 == 0 {
            pause().await;
        }
    }
    // Then small ones wherever there is still room, and starfish and a few lone corals on the sand
    const ALL: [f64; 2] = [-4.9, 4.9];
    const SMALL: [Coral; 8] = [Cauliflower, Bush, Fingers, Stars, Maze, Lettuce, Cauliflower, Bush];
    for coral in SMALL.iter().cycle().take(if few { 900 } else { 1500 }) {
        plan.toss(*coral, ALL, 0.45, 0.74);
    }
    let mut left = 5;
    for _ in 0..400 {
        if left > 0 && plan.toss(Starfish, [1.5, 4.9], 1.0, 1.2) {
            left -= 1;
        }
    }
    for coral in [Staghorn, Boulder, Fingers, Maze, Bush, Stars] {
        (0..200).any(|_| plan.toss(coral, ALL, 0.6, 1.1)); // until it finds a place
    }
    plan.list
}

/// The meshes of all the corals and of the palms, and where the corals stand.
async fn planted(ground: &Baked, quality: Quality, error: f64) -> (Model, Model, Vec<Stand>) {
    let mut list = plan(ground, quality == Quality::Low).await;
    // The nearest first, seen from the usual side: they save the work of drawing what they hide
    list.sort_by(|a, b| (b.x + b.z).total_cmp(&(a.x + a.z)));
    let detail = |s: &Stand| (s.coral, s.detail(quality, error == 0.0));
    let mut models = HashMap::new();
    for s in &list {
        if let Entry::Vacant(e) = models.entry(detail(s)) {
            let (coral, (fine, tiny)) = *e.key();
            let mut list = vec![];
            for m in corals::models(coral, fine, tiny).await {
                list.push(m.lighten(error / habit(coral).to).await);
            }
            e.insert(list);
        }
    }
    let (mut garden, mut r) = (vec![], Rng(5));
    for s in &list {
        let (hues, models) = (hues(s.coral), &models[&detail(s)]);
        let hue = hues[(r.next().powf(1.5) * hues.len() as f64) as usize];
        let tone = V3::from([(); 3].map(|_| 0.82 + 0.36 * r.next()));
        let hue = hue.map(|c| (V3::from(c) * tone).to_array());
        let model = &models[(r.next() * models.len() as f64) as usize];
        // Fans stand across the view, everything else as it likes
        let yaw = if s.coral == Fan { 0.9 * (r.next() - 0.5) - FRAC_PI_4 } else { s.yaw };
        garden.push(Plant { model, at: s.at, up: s.up, yaw, size: s.size, hue, light: mix(0.8, 1.0, r.next()) });
    }

    const PALM: Hue = [[0.30, 0.22, 0.14], [0.085, 0.235, 0.018]];
    const SHRUB: Hue = [[0.05, 0.15, 0.015], [0.16, 0.34, 0.05]];
    let (trees, shrubs) = ([3, 8].map(|seed| corals::palm(seed, quality != Quality::High)), [2, 13].map(|seed| corals::lettuce(seed, Fine::Plain)));
    let foot = |x: f64, z: f64| v3(x, ground.height(x, z), z);
    let palm = |model, x, z, size, lean: [f64; 2], yaw| Plant { model, at: foot(x, z), up: v3(lean[0], 1.0, lean[1]).normalize(), yaw, size, hue: PALM, light: 1.0 };
    let mut palms = vec![
        palm(&trees[0], -3.5, -3.6, 1.30, [0.10, 0.16], 0.4),
        palm(&trees[1], -3.05, -3.75, 1.02, [0.20, -0.10], 2.2),
        palm(&trees[1], -3.75, -3.15, 0.84, [-0.18, 0.14], 4.6),
    ];
    // And shrubs at their feet
    for i in 0..9 {
        let ((s, c), l) = ((i as f64 * 2.4 + r.next()).sin_cos(), 0.12 + 0.30 * (i as f64 / 9.0).sqrt());
        let at = foot(-3.42 + l * c * 1.3, -3.52 + l * s) - V3::Y * 0.01;
        palms.push(Plant { model: &shrubs[i % 2], at, up: V3::Y, yaw: r.next() * 6.0, size: 0.075 + 0.06 * r.next(), hue: SHRUB, light: 1.0 });
    }
    (corals::grow(&garden).await, corals::grow(&palms).await, list)
}

// ---------------------------------------------------------------- who lives there

/// The number of the cell at x or z, if n of them span the block.
fn cell(v: f64, n: usize) -> usize {
    (((v + HALF) / (2.0 * HALF / n as f64)) as usize).min(n - 1)
}

const COVER: usize = 100;
/// The height of the ground with everything that stands on it, so that nobody swims through a coral.
fn cover(ground: &Baked, corals: &[Stand]) -> Vec<f32> {
    let middle = |i: usize| (i as f64 + 0.5) / COVER as f64 * 2.0 * HALF - HALF;
    let mut cover: Vec<_> = (0..COVER * COVER).map(|o| ground.height(middle(o % COVER), middle(o / COVER)) as f32).collect();
    for s in corals.iter().filter(|s| s.coral != Anemone) {
        for j in cell(s.z - s.size, COVER)..=cell(s.z + s.size, COVER) {
            for i in cell(s.x - s.size, COVER)..=cell(s.x + s.size, COVER) {
                if (middle(i) - s.x).hypot(middle(j) - s.z) < s.size {
                    let top = &mut cover[j * COVER + i];
                    *top = top.max(s.top as f32);
                }
            }
        }
    }
    cover
}

/// Where the turtle goes.
const TURTLE: [V3; 6] = [v3(1.3, -1.25, 3.6), v3(3.6, -1.7, 1.2), v3(2.6, -1.1, -1.4), v3(0.3, -0.95, -0.6), v3(-1.0, -1.3, 1.4), v3(-0.4, -1.9, 3.5)];

struct Animals {
    schools: [School; 3],
    loners: Vec<Loner>,
    turtle: Turtle,
    /// What frightens them.
    threats: Vec<Threat>,
}

impl Animals {
    fn new(corals: &[Stand], few: bool) -> Self {
        let n = |many: usize, less: usize| if few { less } else { many };
        let schools = [
            School::new(Who::Chromis, n(38, 23), 0.23, 0.95, 0.36, |t| v3(0.9 + 1.9 * (t * 0.11).sin(), -1.75 + 0.4 * (t * 0.17).sin(), 1.5 + 1.9 * (t * 0.093).cos())),
            School::new(Who::Anthias, n(30, 18), 0.20, 0.75, 0.26, |t| v3(2.7 + 0.7 * (t * 0.21).sin(), -2.15 + 0.2 * (t * 0.31).sin(), 3.0 + 0.7 * (t * 0.17).cos())),
            School::new(Who::Sergeant, n(12, 7), 0.24, 0.70, 0.30, |t| v3(-1.2 + 0.7 * (t * 0.10).sin(), -1.05, 2.2 + 1.8 * (t * 0.08).cos())),
        ];
        // Good places to nibble: just above the corals. Those in front are nearest to the open water
        let good = corals.iter().filter(|s| s.top < -0.9 && !matches!(s.coral, Anemone | Starfish));
        let all: Rc<[V3]> = good.map(|s| v3(s.x.clamp(-4.6, 4.6), s.top + 0.16, s.z.clamp(-4.6, 4.6))).collect();
        let front: Rc<[V3]> = all.iter().copied().filter(|p| p.x.max(p.z) > 2.2).collect();
        let home = [v3(0.10, 0.36, 0.06), v3(-0.12, 0.33, 0.10), v3(0.02, 0.44, -0.10), v3(0.16, 0.30, 0.15)];
        let home: Rc<[V3]> = corals.iter().filter(|s| s.coral == Anemone).flat_map(|s| home.map(|p| s.at + p)).collect();
        let mut loners = vec![];
        let mut add = |n, who, size, spots: &Rc<[V3]>, speed, stay, nibble| loners.extend((0..n).map(|_| Loner::new(who, size, spots.clone(), Manner { speed, stay, nibble })));
        add(2, Who::Butterfly, 0.25, &front, 0.35, 4.0, 0.4);
        add(2, Who::Blue, 0.28, &front, 0.42, 3.0, 0.4);
        add(n(4, 2), Who::Yellow, 0.22, &front, 0.40, 2.0, 0.4);
        add(n(2, 1), Who::Parrot, 0.46, &all, 0.46, 5.0, 0.9);
        add(3, Who::Clown, 0.15, &home, 0.22, 1.2, 0.2);
        Animals { schools, loners, turtle: Turtle::new(0.86, &TURTLE), threats: vec![] }
    }

    fn fish(&self) -> impl Iterator<Item = &Fish> {
        self.schools.iter().flat_map(|s| &s.fish).chain(self.loners.iter().map(|l| &l.fish))
    }
}

struct Reef {
    /// Corals, palms, slim, tall and stout fish, and the turtle.
    kinds: [Kind; 6],
    ground: Rc<Baked>,
    cover: Vec<f32>,
    corals: Vec<Stand>,
    few: bool,
    animals: Animals,
}

impl Life for Reef {
    fn kinds(&self) -> &[Kind] {
        &self.kinds
    }
    fn reset(&mut self) {
        self.animals = Animals::new(&self.corals, self.few);
    }

    fn live(&mut self, world: &mut World, dt: f64) {
        let Animals { schools, loners, turtle, threats } = &mut self.animals;
        threats.retain_mut(|t| {
            t.left -= dt;
            t.left > 0.0
        });
        // Fingers, and the yacht when it was dropped, only count as long as they are there
        threats.extend(world.fingers.iter().map(|f| Threat { at: v3(f.x, -0.25, f.z), reach: 1.9, left: 0.0 }));
        if world.boat.v.y.abs() > 1.6 && world.boat.pos.y < 0.6 {
            threats.push(Threat { at: world.boat.pos, reach: 2.8, left: 0.0 });
        }
        let land = |x, z| self.cover[cell(z, COVER) * COVER + cell(x, COVER)] as f64;
        let rock = |x, z| self.ground.height(x, z);
        let steps = (dt * 60.0 - 1e-6).ceil();
        let dt = dt / steps;
        for _ in 0..steps as usize {
            let level = |x, z| world.flow.0[cell(z, COARSE) * COARSE + cell(x, COARSE)][3] as f64;
            let place = Place { land: &land, rock: &rock, level: &level };
            schools.iter_mut().for_each(|s| s.live(dt, threats, &place));
            loners.iter_mut().for_each(|l| l.live(dt, threats, &place));
            turtle.live(world, dt, threats, land);
        }
    }

    fn show(&mut self, _world: &World, ahead: f64) {
        self.kinds[2..].iter_mut().for_each(|kind| kind.copies.clear());
        let [_, _, slim, disc, stout, turtle] = &mut self.kinds;
        for f in self.animals.fish() {
            let kind = match f.who {
                Who::Chromis | Who::Anthias | Who::Sergeant => &mut *slim,
                Who::Yellow | Who::Blue | Who::Butterfly => &mut *disc,
                Who::Clown | Who::Parrot => &mut *stout,
            };
            f.show(kind, ahead);
        }
        self.animals.turtle.show(turtle, ahead);
    }

    /// Animal 0 is the turtle, all others are fish.
    fn find(&self, _world: &World, ray: &Ray) -> Option<Found> {
        let bent = ray.into_water()?;
        let bodies = iter::once((self.animals.turtle.pos, 0.36)).chain(self.animals.fish().map(|f| (f.pos, 0.06 + f.size * 0.4)));
        let hits = bodies.enumerate().filter_map(|(i, (pos, reach))| {
            let (t, near) = bent.past(pos);
            (t > 0.0 && near < reach).then_some((i, t))
        });
        hits.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| Found::Animal(i))
    }
    fn poke(&mut self, _world: &mut World, found: Found) {
        match found {
            Found::Animal(0) => self.animals.turtle.scare(),
            Found::Animal(i) => {
                let fish = self.animals.fish().nth(i - 1).map(|f| f.pos);
                self.animals.threats.extend(fish.map(|at| Threat { at, reach: 1.5, left: 0.35 }));
            }
            Found::Ice(..) => {}
        }
    }
}

/// Builds everything, with a pause now and then.
pub fn fill(ground: Rc<Baked>, quality: Quality, error: f64) -> Job<Box<dyn Life>> {
    Job::new(async move {
        let few = quality == Quality::Low;
        let (garden, palms, corals) = planted(&ground, quality, error).await;
        let still = |model, gloss| Kind::new(model, Rig::Still, Skin::Coral, gloss);
        let [slim, disc, stout] = [fish::SLIM, fish::DISC, fish::STOUT].map(|body| Kind::new(fish::build(&body, if few { Fine::Plain } else { Fine::Rich }), Rig::Spine { lag: 3.4, sideways: true }, Skin::Fish, [0.8, 0.26, 0.10]));
        pause().await;
        let turtle = turtle::build(if few { 0.024 } else { 0.0165 }).await.lighten(error / 0.86).await;
        let turtle = Kind::new(turtle, Rig::Solid(turtle::JOINTS), Skin::Plain, [0.5, 0.35, 0.0]);
        let kinds = [Kind { over: false, ..still(garden, [0.18, 0.42, 0.22]) }, Kind { under: false, ..still(palms, [0.30, 0.38, 0.45]) }, slim, disc, stout, turtle];
        Box::new(Reef { kinds, cover: cover(&ground, &corals), animals: Animals::new(&corals, few), ground, corals, few }) as Box<dyn Life>
    })
}
