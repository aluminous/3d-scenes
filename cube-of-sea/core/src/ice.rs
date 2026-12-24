//! The ice: the edge of a snowy shelf, an iceberg that shows a tenth of itself above the water, floes that drift and
//! tip, and the penguins that live on them.

use std::f64::consts::TAU;
use std::rc::Rc;

use crate::Quality;
use crate::floes::{Berg, Floe, LUMP, TALL, berg, berg_at, chunk, collide, floe};
use crate::math::{V3, flat, mix, mix3, random, smooth, v3};
use crate::ocean::{GRAVITY, HALF, Ocean};
use crate::penguins::{Flock, JOINTS, Penguin, penguin};
use crate::reach::Ray;
use crate::terrain::{Baked, Spot, noise, soft_min};
use crate::things::{Kind, RIGID, Rig, Skin};
use crate::work::Job;
use crate::world::{Finger, Found, Held, Life, World};

/// How far a point is in front of the edge of the shelf; negative on it.
pub fn off_shelf(x: f64, z: f64) -> f64 {
    // Broken along cracks: a zigzag of flat faces rather than curves
    let zig = |t: f64| (t.rem_euclid(2.0) - 1.0).abs() - 0.5;
    let cracks = 0.9 * zig(x * 0.37 + 0.31 * z + 0.4) + 0.42 * zig(x * 0.93 - 0.71 * z + 0.2) + 0.16 * noise(x * 2.1, z * 2.1);
    soft_min(z + HALF, x + HALF, 1.4) - 1.75 - 0.75 * cracks - 0.4 * noise(x * 0.35 + 8.0, z * 0.35)
}
/// The way off the shelf from a point.
pub fn seaward(x: f64, z: f64) -> V3 {
    const E: f64 = 0.12;
    v3(off_shelf(x + E, z) - off_shelf(x - E, z), 0.0, off_shelf(x, z + E) - off_shelf(x, z - E)).normalize_or_zero()
}

/// Height of the ground at a point. Water level is at 0.
pub fn height(x: f64, z: f64) -> f64 {
    let d = off_shelf(x, z);
    let snow = 0.66 + 0.11 * noise(x * 0.5 + 4.0, z * 0.5) + 0.05 * noise(x * 1.6, z * 1.6 + 9.0) - 0.10 * smooth(-0.5, 0.0, d);
    // Down the cliff, a foot of ice under the water, then a slope of frozen gravel
    let wall = if d < 0.16 { 0.5 - 5.2 * d } else { -0.33 - 0.55 * (d - 0.16) - 2.4 * (d - 0.42).max(0.0) };
    let foot = -2.7 - 0.85 * (d - 1.1);
    let bed = -4.7 + 0.36 * noise(x * 0.27 + 15.0, z * 0.27) + 0.12 * noise(x * 0.9, z * 0.9 + 33.0);
    -soft_min(-soft_min(snow, wall.max(foot), 0.07), -bed, 0.8)
}

/// How far the ground is ice at a height, and not gravel.
fn icy(x: f64, z: f64, h: f64) -> f64 {
    smooth(-2.75, -2.35, h + 0.5 * noise(x * 0.9 + 2.0, z * 0.9))
}
/// Drifts of snow on the shelf, and gravel where the ice ends.
pub fn relief(x: f64, z: f64, h: f64, _slope: f64) -> f64 {
    let drift = if h > 0.4 { 0.012 * noise(x * 3.1 + 2.0 * noise(x, z), z * 1.3) } else { 0.0 };
    drift + (1.0 - icy(x, z, h)) * (0.05 * noise(x * 4.3, z * 4.3).abs() + 0.025 * noise(x * 11.0, z * 11.0))
}
pub fn tint(x: f64, z: f64, &Spot { h, slope, open }: &Spot) -> [f64; 4] {
    let (steep, deep) = (smooth(0.6, 1.6, slope), smooth(0.1, -0.5, h));
    let stones = (1.0 + 0.8 * noise(x * 1.9, z * 1.9)) * mix(0.5, 1.0, open);
    let ice = mix3([0.90, 0.94, 0.97], [0.42, 0.74, 0.86], (0.75 * steep).max(0.8 * deep));
    let [r, g, b] = mix3([0.17, 0.165, 0.16].map(|c| c * stones), ice, icy(x, z, h));
    [r, g, b, 1.0]
}

// ---------------------------------------------------------------- everything on and in the water

const BERG: [f64; 2] = [2.95, -0.85];
/// Place and radius of each floe, and which of the two shapes it has.
const FLOES: [([f64; 2], f64, usize); 7] =
    [([-1.65, -1.35], 1.00, 0), ([0.5, -2.35], 0.72, 1), ([3.1, 3.2], 0.92, 0), ([0.9, 3.9], 0.60, 1), ([-2.3, 1.0], 0.56, 1), ([4.3, 1.5], 0.46, 1), ([4.35, -3.2], 0.40, 1)];
/// How many of them, from the first on, are big enough for penguins.
pub const RAFTS: usize = 5;
const LUMPS: [([f64; 2], f64); 7] = [([-0.6, -3.0], 0.17), ([1.5, -3.1], 0.11), ([-3.0, -0.3], 0.13), ([4.2, 0.6], 0.15), ([2.2, 4.2], 0.12), ([-1.4, 2.6], 0.14), ([-0.9, -0.2], 0.09)];
const MOST: usize = 18; // lumps
/// Where penguins stand at first: a few together on either side of the shelf, and some on the floes.
const ON_SHELF: [[f64; 2]; 13] = [
    [-3.9, 0.6], [-4.15, 0.3], [-3.95, -0.1], [-4.4, 0.55], [-0.9, -4.05], [-0.5, -4.2], [-0.75, -4.5], [2.3, -4.15], [2.6, -4.4], [-3.75, 2.9], [-3.6, -3.3], [-3.1, -3.4], [-3.3, -3.75],
];
const ON_RAFTS: [(usize, [f64; 2]); 5] = [(0, [0.25, 0.2]), (0, [-0.2, 0.35]), (0, [0.05, -0.3]), (2, [0.1, -0.2]), (2, [-0.35, 0.15])];

pub struct Ice {
    /// The iceberg, the two shapes of floes, lumps and penguins.
    kinds: [Kind; 5],
    few: bool,
    pub berg: Berg,
    /// The floes, and after them the lumps.
    floes: Vec<Floe>,
    made: usize, // how many there have been so far, to number them
    /// Good places to stand on the shelf.
    spots: Vec<[f64; 2]>,
    birds: Vec<Penguin>,
    pub time: f64,
}

impl Ice {
    fn new(kinds: [Kind; 5], few: bool) -> Self {
        let grid = |i: usize| -4.7 + 0.2 * i as f64;
        let spots = (0..48 * 48).map(|i| [grid(i / 48), grid(i % 48)]).filter(|[x, z]| (-1.0..-0.26).contains(&off_shelf(*x, *z))).collect();
        let mut ice = Ice { kinds, few, berg: Berg::new(BERG, 1.24), floes: vec![], made: 0, spots, birds: vec![], time: 0.0 };
        ice.reset();
        ice
    }

    /// Adds a floe or a lump, and gives it a number.
    fn add(&mut self, kind: usize, r: f64, at: [f64; 2], yaw: f64) -> &mut Floe {
        self.made += 1;
        self.floes.push(Floe::new(self.made, kind, r, at, yaw));
        self.floes.last_mut().unwrap()
    }
    /// The big ones, that stay.
    pub fn floes(&self) -> &[Floe] {
        &self.floes[..FLOES.len()]
    }

    /// A finger on a floe weighs it down and pulls it along.
    fn hold(&mut self, fingers: &mut [Finger], dt: f64) {
        for finger in fingers {
            let Some(held) = &mut finger.held else { continue };
            let Some(f) = self.floes.iter_mut().find(|f| f.id == held.what) else { continue }; // it has melted away
            held.age += dt;
            let [x, z] = finger.to;
            let pull = flat(v3(x, 0.0, z) - f.top(held.at)) * 42.0 - flat(f.v) * 9.0;
            f.press(held.at, pull.clamp(V3::splat(-16.0), V3::splat(16.0)) - V3::Y * (0.34 * GRAVITY * smooth(0.0, 0.25, held.age)), dt);
        }
    }
}

impl Life for Ice {
    fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.berg = Berg::new(BERG, 1.24);
        self.floes.clear();
        for (i, (at, r, kind)) in FLOES.into_iter().enumerate() {
            self.add(kind, r, at, i as f64 * 1.7);
        }
        for (at, r) in LUMPS {
            self.add(LUMP, r, at, random() * 6.0);
        }
        let on_shelf = ON_SHELF.iter().enumerate().filter(|(i, _)| !self.few || i % 3 > 0).map(|(_, [x, z])| self.nearest(*x, *z));
        let on_rafts = ON_RAFTS.iter().map(|&(i, at)| Foothold { on: Deck::Raft(i), at });
        self.birds = on_shelf.chain(on_rafts).map(|f| Penguin::new(self, f)).collect();
        for (i, b) in self.birds.iter_mut().enumerate().filter(|(i, _)| i % 4 == 3 || *i == 6) {
            b.wait = 0.6 * i as f64; // these go first
        }
    }

    fn press(&self, ocean: &mut Ocean) {
        for f in &self.floes {
            f.weigh(ocean);
        }
    }

    fn live(&mut self, world: &mut World, dt: f64) {
        self.time += dt;
        let n = (dt * 90.0 - 1e-6).ceil();
        for _ in 0..n as usize {
            self.berg.step(&world.flow, dt / n);
            for f in &mut self.floes {
                f.step(world, dt / n);
            }
            self.hold(&mut world.fingers, dt / n);
            collide(&mut world.boat, &mut self.floes, &mut self.berg);
        }
        // Lumps melt away once there are many of them
        let many = self.floes.len() > FLOES.len() + 9;
        self.floes.retain_mut(|f| {
            f.age += dt;
            if many && f.kind == LUMP && f.age > 40.0 {
                f.shrink(0.004 * dt);
            }
            f.r > 0.03
        });
        // One bird after the other looks at the rest and moves
        let mut birds = std::mem::take(&mut self.birds);
        let n = (dt * 60.0 - 1e-6).ceil();
        for _ in 0..n as usize {
            for i in 0..birds.len() {
                let (before, [bird, after @ ..]) = birds.split_at_mut(i) else { break };
                bird.live(world, dt / n, &Flock { ice: self, before, after });
            }
        }
        self.birds = birds;
    }

    fn show(&mut self, _world: &World, ahead: f64) {
        for k in &mut self.kinds {
            k.copies.clear();
        }
        let [big, small @ .., birds] = &mut self.kinds;
        // The first of their own numbers is their size, for the grain of the ice, and the second shifts that
        big.solid(&self.berg.axes, self.berg.pos + self.berg.v * ahead, V3::ONE, [0.0; 4], [1.0, 0.0, 0.0, 0.0]);
        for f in &self.floes {
            small[f.kind].solid(&f.axes, f.pos + f.v * ahead, V3::splat(f.r), [0.0; 4], [f.r, f.home[0], 0.0, 0.0]);
        }
        for b in &self.birds {
            b.show(birds, ahead);
        }
    }

    fn bars(&self, x: f64, z: f64) -> bool {
        self.catch(x, z).is_some() || flat(v3(x, 0.0, z) - self.berg.pos).length() < 1.5
    }

    // ------------------------------------------------ for people

    fn catch(&self, x: f64, z: f64) -> Option<Held> {
        self.floes.iter().find_map(|f| {
            let at = f.local(x, z);
            let easy = if f.r < 0.3 { 0.1 } else { 0.0 }; // small ones are hard to hit
            (at[0].hypot(at[1]) * f.r < f.r * 0.95 + easy).then(|| Held { what: f.id, at: at.map(|v| v.clamp(-0.85, 0.85)), age: 0.0 })
        })
    }

    /// What a ray meets: a penguin, or a wall of ice that a piece can break off.
    fn find(&self, _world: &World, ray: &Ray) -> Option<Found> {
        let bent = ray.into_water().unwrap_or(*ray);
        let birds = self.birds.iter().enumerate().filter_map(|(i, b)| {
            let (t, miss) = if b.body().is_some() { &bent } else { ray }.past(b.pos);
            (t > 0.0 && miss < b.size * 0.5).then(|| (i, b.pos.distance(ray.from)))
        });
        if let Some((i, _)) = birds.min_by(|a, b| a.1.total_cmp(&b.1)) {
            return Some(Found::Animal(i));
        }
        // Straight on from where it enters the block until it runs into the berg or the cliff
        let into = |from: f64, to: f64| if to == 0.0 { 0.0 } else { (-4.9 * to.signum() - from) / to };
        let down = if ray.to.y < 0.0 { (1.7 - ray.from.y) / ray.to.y } else { 0.0 };
        let start = down.max(into(ray.from.x, ray.to.x)).max(into(ray.from.z, ray.to.z)).max(0.0);
        for p in (0..200).map(|i| ray.at(start + 0.07 * i as f64)) {
            if p.y < 0.06 {
                return None;
            }
            if flat(p).abs().max_element() > 4.9 {
                continue;
            }
            let q = p - self.berg.pos;
            if flat(q).length() < 1.8 && berg_at(q) < 0.0 {
                return Some(Found::Ice(p, flat(q).normalize_or_zero()));
            }
            if p.y < 0.8 && height(p.x, p.z) > p.y {
                return (off_shelf(p.x, p.z) > -0.30).then(|| Found::Ice(p, seaward(p.x, p.z)));
            }
        }
        None
    }

    fn poke(&mut self, world: &mut World, found: Found) {
        let (p, reach) = match found {
            Found::Animal(i) => (self.birds[i].pos, 1.1),
            Found::Ice(p, _) => (p, 1.5),
        };
        for (i, b) in self.birds.iter_mut().enumerate() {
            if flat(b.pos - p).length() < reach {
                b.scare(if found == Found::Animal(i) { 0.0 } else { 0.15 + 0.5 * random() });
            }
        }
        let Found::Ice(wall, way) = found else { return };
        // A piece comes away, with some crumbs
        for i in 0..4 {
            let stray = || if i > 0 { random() - 0.5 } else { 0.0 };
            let r = if i > 0 { 0.05 + 0.05 * random() } else { 0.16 + 0.08 * random() };
            let v = v3(way.x * (0.5 + random() * 0.5) + stray(), 0.4 * random(), way.z * (0.5 + random() * 0.5) + stray());
            let at = wall + way * (r + 0.12);
            let y = at.y.max(0.35) + if i > 0 { 0.2 * random() } else { 0.0 };
            if self.floes.len() == FLOES.len() + MOST {
                self.floes.remove(FLOES.len()); // the oldest makes room
            }
            let f = self.add(LUMP, r, [at.x, at.z], random() * 6.0);
            f.pos.y = y;
            f.v = v;
            f.w = v3(6.0 * random() - 3.0, 6.0 * random() - 3.0, 6.0 * random() - 3.0);
        }
        for _ in 0..14 {
            let v = v3(way.x * random() + random() - 0.5, 0.6 * random(), way.z * random() + random() - 0.5);
            world.spray.mist(wall, v, 0.05 + 0.06 * random(), 0.6 + 0.5 * random());
        }
    }
}

// ---------------------------------------------------------------- places to stand, for the penguins

/// What there is to stand on: the shelf, or one of the first floes.
#[derive(Clone, Copy, PartialEq)]
pub enum Deck {
    Shelf,
    Raft(usize),
}

/// A place to stand: a point of the block on the shelf, and radii from the middle on a floe.
#[derive(Clone, Copy)]
pub struct Foothold {
    pub on: Deck,
    pub at: [f64; 2],
}

impl Ice {
    /// Where that is, and which way is up there.
    pub fn at(&self, Foothold { on, at: [u, v] }: Foothold) -> (V3, V3) {
        match on {
            Deck::Shelf => (v3(u, height(u, v), v), V3::Y),
            Deck::Raft(i) => (self.floes[i].top([u, v]), self.floes[i].axes.y_axis),
        }
    }
    /// How fast it moves.
    pub fn speed(&self, on: Deck) -> V3 {
        match on {
            Deck::Shelf => V3::ZERO,
            Deck::Raft(i) => self.floes[i].v,
        }
    }
    /// How far it is from the edge.
    pub fn room(&self, Foothold { on, at: [u, v] }: Foothold) -> f64 {
        match on {
            Deck::Shelf => -off_shelf(u, v) - 0.04,
            Deck::Raft(i) => (0.84 - u.hypot(v)) * self.floes[i].r,
        }
    }
    /// The nearest way off that ends in open water.
    pub fn out(&self, Foothold { on, at: [u, v] }: Foothold) -> V3 {
        let Deck::Raft(i) = on else { return seaward(u, v) };
        let f = &self.floes[i];
        let to = f.axes.x_axis * u + f.axes.z_axis * v;
        let straight = to.z.atan2(to.x + 1e-6);
        let way = |a: f64| v3(a.cos(), 0.0, a.sin());
        let open = |d: &V3| {
            let p = f.pos + *d * (f.r + 0.8);
            flat(p).abs().max_element() < 4.7 && (p.x - BERG[0]).hypot(p.z - BERG[1]) > 1.7 && off_shelf(p.x, p.z) > 0.7
        };
        // To either side in turn, further and further round
        (0..16).map(|i| way(straight + ((i + 1) / 2) as f64 * if i % 2 == 1 { 0.4 } else { -0.4 })).find(open).unwrap_or(way(straight))
    }
    /// The foothold at a point of the block.
    pub fn foothold(&self, on: Deck, x: f64, z: f64) -> Foothold {
        let at = match on {
            Deck::Shelf => [x, z].map(|v| v.clamp(-4.8, 4.8)),
            Deck::Raft(i) => self.floes[i].local(x, z),
        };
        Foothold { on, at }
    }
    /// Any good one.
    pub fn some(&self, on: Deck) -> Foothold {
        let at = match on {
            Deck::Shelf => self.spots[(random() * self.spots.len() as f64) as usize],
            Deck::Raft(_) => {
                let (s, c) = (random() * TAU).sin_cos();
                let l = 0.58 * random().sqrt();
                [l * c, l * s]
            }
        };
        Foothold { on, at }
    }
    /// The one on the shelf that is nearest to a point.
    pub fn nearest(&self, x: f64, z: f64) -> Foothold {
        let far = |p: &[f64; 2]| (p[0] - x).hypot(p[1] - z);
        Foothold { on: Deck::Shelf, at: *self.spots.iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap() }
    }
    /// The one on a floe that a falling bird comes down on, if there is one.
    pub fn under(&self, p: V3, size: f64) -> Option<Foothold> {
        (0..RAFTS).map(|i| self.foothold(Deck::Raft(i), p.x, p.z)).find(|f| self.room(*f) > 0.08 && p.y < self.at(*f).0.y + 0.15 * size)
    }

    /// Bends a way through the water round the iceberg, the shelf, the floes and the yacht.
    pub fn clear(&self, world: &World, p: V3, mut want: V3) -> V3 {
        let way = flat(p - self.berg.pos);
        let gap = way.length() - mix(1.5, 0.5, smooth(-1.4, -3.3, p.y));
        want += way.normalize_or_zero() * ((0.6 - gap).max(0.0) * 3.2);
        let gap = off_shelf(p.x, p.z) - 0.1 - 0.35 * (-p.y - 0.6).max(0.0);
        if gap < 0.6 {
            want += seaward(p.x, p.z) * ((0.6 - gap) * 3.0);
        }
        if p.y > -0.75 {
            let over = self.floes().iter().filter(|f| flat(p - f.pos).length() < f.r + 0.25).count() + (world.off_yacht(p) < 0.4) as usize;
            want.y -= over as f64 * (p.y + 0.75) * 5.0;
        }
        want.normalize_or_zero()
    }
}

/// Builds everything.
pub fn fill(_ground: Rc<Baked>, quality: Quality, error: f64) -> Job<Box<dyn Life>> {
    Job::new(async move {
        let few = quality == Quality::Low;
        let coarse = if few { 1.35 } else { 1.0 };
        let ice = |model| Kind::new(model, RIGID, Skin::Ice, [0.7, 0.22, 0.35]);
        let kinds = [
            ice(berg(0.062 * coarse).await.lighten(error).await),
            ice(floe(3, TALL[0], 0.05 * coarse).await.lighten(error).await),
            ice(floe(8, TALL[1], 0.05 * coarse).await.lighten(error / 0.72).await),
            ice(chunk(5).await.lighten(error / 0.17).await),
            Kind::new(penguin(0.018 * coarse).await.lighten(error / 0.46).await, Rig::Solid(JOINTS), Skin::Plain, [0.4, 0.34, 0.0]),
        ];
        Box::new(Ice::new(kinds, few)) as Box<dyn Life>
    })
}
