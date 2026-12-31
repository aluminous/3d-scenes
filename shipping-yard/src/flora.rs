//! The planting list: every species and variant the yard uses, built one at a
//! time so the page can show progress.
use crate::grow::{broad::*, m, palm::*, tree::*, vine::*, water::*};
use crate::mesh::{FMesh, Leaf, Shape};
use crate::util::Rng;
use crate::world::Bank;
use std::collections::HashMap;

pub struct Species {
    pub name: &'static str,
    keep: f32,
    fade: f32,
    sort: Sort,
    /// How far the wind bends it, and how much its leaves bob.
    wind: (f32, f32),
    make: Box<dyn Fn(usize) -> FMesh>,
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Plant,
    /// Its crown stays well above the visitor.
    Tree,
    /// Looks the same at every detail level.
    Animal,
}

impl Species {
    /// Common name, for the progress line.
    pub fn words(&self) -> &'static str {
        match self.name {
            "coconut" => "coconut palms",
            "areca" => "areca palms",
            "pygmy" => "date palms",
            "fanpalm" | "fanclump" => "fan palms",
            "fern" => "ferns",
            "treefern" => "tree ferns",
            "banana" => "bananas",
            "heliconia" => "heliconias",
            "taro" => "taro",
            "monstera" => "monstera",
            "nest" => "bird's nest ferns",
            "bromeliad" => "bromeliads",
            "spider" => "spider plants",
            "hibiscus" => "hibiscus",
            "jasmine" => "jasmine",
            "croton" => "crotons",
            "geranium" => "geraniums",
            "cordyline" => "cordylines",
            "turf" | "tuft" => "grass",
            "reeds" => "reeds",
            "ivy_s" | "ivy_m" | "ivy_l" | "ivy_n" => "ivy",
            "pothos" | "pothos_n" => "pothos",
            "bougain" | "pinkvine" => "bougainvillea",
            "creeper" | "creeper_l" | "climber" => "creepers",
            "liana" => "lianas",
            "pads" | "lotus" => "water lilies",
            "papyrus" => "papyrus",
            "rain" | "fig" | "slim" | "sapling" | "fartree" => "canopy trees",
            "butterfly" => "butterflies",
            "bird" => "egrets",
            _ => "undergrowth",
        }
    }
}

/// `Species::wind` of a plant.
fn wind(name: &str) -> (f32, f32) {
    match name {
        "coconut" => (0.45, 1.2),
        "rain" | "fig" => (0.34, 1.0),
        "slim" => (0.40, 1.0),
        "fartree" => (0.10, 0.5),
        "sapling" => (0.14, 1.0),
        "areca" | "banana" | "fanpalm" | "papyrus" | "reeds" => (0.17, 1.0),
        "heliconia" | "taro" | "treefern" => (0.11, 0.9),
        "liana" => (0.30, 0.4),
        "ivy_l" | "ivy_m" => (0.16, 0.6),
        "ivy_s" | "ivy_n" | "pothos" | "pothos_n" | "bougain" | "pinkvine" => (0.11, 0.8),
        "carpet" | "creeper" | "creeper_l" | "climber" => (0.02, 0.4),
        "litter" => (0.0, 0.0),
        "pads" => (0.0, 0.12),
        "monstera" | "nest" | "bromeliad" | "fern" => (0.05, 0.7),
        "pygmy" | "fanclump" | "spider" | "bush" | "loose" | "broad" | "hibiscus" | "jasmine" | "croton"
        | "geranium" | "cordyline" | "turf" | "tuft" | "weeds" | "lotus" => (0.09, 0.8),
        _ => panic!("nobody has said how the wind moves {name}"),
    }
}

/// Leaf vertices, short and long indices of the whole list, full and light.
const ROOM: [[usize; 3]; 2] = [[2_270_000, 4_050_000, 920_000], [575_000, 1_025_000, 0]];

#[derive(Default)]
pub struct Flora {
    ids: HashMap<&'static str, Vec<u32>>,
    winds: HashMap<&'static str, (f32, f32)>,
}

impl Flora {
    /// Ask for the memory once: growing the arrays bit by bit would need up to
    /// twice as much, and web pages never give memory back.
    pub fn make_room(bank: &mut Bank, light: bool) {
        let [v, short, long] = ROOM[light as usize];
        bank.fv.reserve_exact(v);
        bank.fi.short.reserve_exact(short);
        bank.fi.long.reserve_exact(long);
    }
    /// Build a species at four detail levels; `light` leaves out the finest, and
    /// of trees also the next.
    pub fn add(&mut self, bank: &mut Bank, s: &Species, light: bool) {
        let mut lods = vec![];
        if !light || s.sort == Sort::Animal {
            lods.push((s.make)(0));
        }
        if s.sort != Sort::Animal {
            if !light || s.sort == Sort::Plant {
                lods.push((s.make)(1).flat());
            }
            let low = (s.make)(2).flat();
            let far = low.far();
            lods.extend([low, far]);
        }
        let id = bank.leaf(lods, s.keep, s.fade);
        self.ids.entry(s.name).or_default().push(id);
        self.winds.insert(s.name, s.wind);
    }
    /// `Species::wind`
    pub fn wind(&self, name: &str) -> (f32, f32) {
        *self.winds.get(name).unwrap_or_else(|| panic!("no species {name}"))
    }
    pub fn pick(&self, name: &str, rng: &mut Rng) -> u32 {
        let v = self.ids.get(name).unwrap_or_else(|| panic!("no species {name}"));
        v[rng.n(v.len())]
    }
    pub fn nth(&self, name: &str, k: usize) -> u32 {
        let v = self.ids.get(name).unwrap_or_else(|| panic!("no species {name}"));
        v[k % v.len()]
    }
    pub fn all(&self, name: &str) -> &[u32] {
        &self.ids[name]
    }
}

/// Canopy trees keep their shape parameters so hangers can find the limbs.
#[rustfmt::skip] // rows to compare
pub fn tree_kinds() -> Vec<(&'static str, u64, Tree)> {
    let rain = Tree { height: 12.5, trunk_r: 0.36, fork: 4.0, spread: 7.6, levels: 4, umbrella: 0.75, clusters: 5, leaves: 62, leaf: 0.170, aspect: 0.52, cluster_r: 0.92, mat: m::CANOPY, buttress: 0.55, hue: (0.25, 0.75) };
    let fig = Tree { height: 9.5, trunk_r: 0.44, fork: 2.6, spread: 5.4, levels: 4, umbrella: 0.25, clusters: 5, leaves: 62, leaf: 0.155, aspect: 0.54, cluster_r: 0.80, mat: m::CANOPY, buttress: 0.9, hue: (0.05, 0.55) };
    let slim = Tree { height: 10.5, trunk_r: 0.17, fork: 5.2, spread: 3.0, levels: 3, umbrella: 0.1, clusters: 6, leaves: 70, leaf: 0.130, aspect: 0.48, cluster_r: 0.72, mat: m::CANOPY, buttress: 0.0, hue: (0.35, 0.95) };
    let small = Tree { height: 3.6, trunk_r: 0.055, fork: 1.0, spread: 1.6, levels: 3, umbrella: 0.15, clusters: 4, leaves: 44, leaf: 0.092, aspect: 0.52, cluster_r: 0.44, mat: m::CANOPY, buttress: 0.0, hue: (0.35, 1.0) };
    vec![
        ("rain", 41, rain),
        ("rain", 77, Tree { height: 11.0, spread: 6.6, fork: 3.4, ..rain }),
        ("fig", 19, fig),
        ("slim", 23, slim),
        ("slim", 58, Tree { height: 8.6, fork: 3.8, spread: 2.7, ..slim }),
        ("sapling", 31, small),
        ("sapling", 64, Tree { height: 2.7, fork: 0.7, spread: 1.35, hue: (0.55, 1.0), ..small }),
    ]
}

pub fn species() -> Vec<Species> {
    let mut v: Vec<Species> = vec![];
    fn sp(v: &mut Vec<Species>, name: &'static str, keep: f32, fade: f32, make: impl Fn(usize) -> FMesh + 'static) {
        let sort = if ["rain", "fig", "slim", "fartree"].contains(&name) { Sort::Tree } else { Sort::Plant };
        v.push(Species { name, keep, fade, sort, wind: wind(name), make: Box::new(make) });
    }
    let leaf = |len: f32, width: f32, droop: f32, rows: usize, shape: Shape| Leaf {
        len,
        width,
        fold: 0.24,
        droop,
        twist: 0.0,
        rows,
        shape,
    };

    // palms
    for (s, h) in [(11, 8.4), (23, 6.4), (37, 10.6)] {
        sp(&mut v, "coconut", 0.9, 0.006, move |q| coconut(s, h, q));
    }
    for s in [3, 14, 27] {
        sp(&mut v, "areca", 1.0, 0.007, move |q| areca(s, q));
    }
    for (s, t) in [(5, 0.45), (9, 0.95), (15, 0.12)] {
        sp(&mut v, "pygmy", 1.0, 0.007, move |q| pygmy(s, t, q));
    }
    for (s, t) in [(4, 1.5), (8, 2.6)] {
        sp(&mut v, "fanpalm", 1.0, 0.007, move |q| fan(s, t, q));
    }
    sp(&mut v, "fanclump", 1.0, 0.007, |q| fan(12, 0.0, q));
    for s in [2, 6, 13] {
        sp(&mut v, "fern", 0.9, 0.010, move |q| sword_fern(s, q));
    }
    for (s, t) in [(5, 1.5), (9, 2.4)] {
        sp(&mut v, "treefern", 1.0, 0.007, move |q| tree_fern(s, t, q));
    }

    // broad leaves
    for (s, h) in [(3, 2.5), (8, 3.3)] {
        sp(&mut v, "banana", 1.0, 0.007, move |q| banana(s, h, q));
    }
    for (s, f) in [(4, 5), (10, 3)] {
        sp(&mut v, "heliconia", 1.0, 0.007, move |q| heliconia(s, f, q));
    }
    for s in [7, 16] {
        sp(&mut v, "taro", 1.0, 0.008, move |q| taro(s, q));
        sp(&mut v, "monstera", 1.0, 0.008, move |q| monstera(s, q));
    }
    let nest = Rosette {
        n: 26,
        len: 0.68,
        width: 0.125,
        el: (1.40, 0.30),
        droop: 0.75,
        fold: 0.22,
        mat: m::NEST,
        heart: None,
        shape: Shape::Strap,
        base_r: 0.05,
    };
    sp(&mut v, "nest", 1.0, 0.009, move |q| rosette(3, &nest, q));
    sp(&mut v, "nest", 1.0, 0.009, move |q| rosette(12, &Rosette { n: 20, len: 0.5, ..nest }, q));
    let brom = Rosette {
        n: 24,
        len: 0.36,
        width: 0.046,
        el: (1.35, 0.35),
        droop: 0.75,
        fold: 0.42,
        mat: m::SHRUB,
        heart: Some((m::CORDYLINE, 8)),
        shape: Shape::Strap,
        base_r: 0.03,
    };
    sp(&mut v, "bromeliad", 1.0, 0.010, move |q| rosette(5, &brom, q));
    let spider = Rosette {
        n: 46,
        len: 0.46,
        width: 0.020,
        el: (1.48, 0.45),
        droop: 1.35,
        fold: 0.35,
        mat: m::GRASS,
        heart: None,
        shape: Shape::Lance,
        base_r: 0.04,
    };
    sp(&mut v, "spider", 1.0, 0.010, move |q| rosette(8, &spider, q));

    // shrubs
    let bush = Shrub {
        h: 0.92,
        spread: 1.0,
        stems: 17,
        shoots: 7,
        leaves: 15,
        leaf: leaf(0.088, 0.052, 0.09, 2, Shape::Oval),
        mat: m::SHRUB,
        flower: None,
        hue: (0.30, 0.85),
    };
    sp(&mut v, "bush", 1.0, 0.008, move |q| shrub(3, &bush, q));
    sp(&mut v, "bush", 1.0, 0.008, move |q| shrub(17, &Shrub { h: 0.68, stems: 15, hue: (0.5, 1.0), ..bush }, q));
    let loose = Shrub {
        h: 1.15,
        spread: 0.85,
        stems: 8,
        shoots: 6,
        leaves: 11,
        leaf: leaf(0.135, 0.062, 0.30, 4, Shape::Oval),
        mat: m::SHRUB,
        flower: None,
        hue: (0.55, 1.0),
    };
    sp(&mut v, "loose", 1.0, 0.008, move |q| shrub(9, &loose, q));
    sp(&mut v, "loose", 1.0, 0.008, move |q| shrub(21, &Shrub { h: 1.5, stems: 9, hue: (0.25, 0.8), ..loose }, q));
    let broad = Shrub {
        h: 1.65,
        spread: 0.8,
        stems: 7,
        shoots: 5,
        leaves: 9,
        leaf: leaf(0.215, 0.120, 0.30, 5, Shape::Oval),
        mat: m::MONSTERA,
        flower: None,
        hue: (0.35, 1.0),
    };
    sp(&mut v, "broad", 1.0, 0.008, move |q| shrub(6, &broad, q));
    let hib = Shrub {
        h: 1.35,
        spread: 0.85,
        stems: 9,
        shoots: 6,
        leaves: 11,
        leaf: leaf(0.095, 0.058, 0.20, 3, Shape::Oval),
        mat: m::SHRUB,
        flower: Some((m::BRACT, 0.55, 0.062, 5)),
        hue: (0.15, 0.6),
    };
    sp(&mut v, "hibiscus", 1.0, 0.008, move |q| shrub(4, &hib, q));
    let jas = Shrub {
        h: 0.8,
        spread: 1.0,
        stems: 9,
        shoots: 6,
        leaves: 10,
        leaf: leaf(0.060, 0.030, 0.15, 3, Shape::Oval),
        mat: m::SHRUB,
        flower: Some((m::BLOSSOM, 0.85, 0.022, 5)),
        hue: (0.2, 0.8),
    };
    sp(&mut v, "jasmine", 1.0, 0.009, move |q| shrub(11, &jas, q));
    let cro = Shrub {
        h: 0.85,
        spread: 0.8,
        stems: 9,
        shoots: 4,
        leaves: 13,
        leaf: leaf(0.165, 0.048, 0.30, 4, Shape::Lance),
        mat: m::CROTON,
        flower: None,
        hue: (0.05, 0.85),
    };
    sp(&mut v, "croton", 1.0, 0.009, move |q| shrub(13, &cro, q));
    let ger = Shrub {
        h: 0.34,
        spread: 1.0,
        stems: 13,
        shoots: 4,
        leaves: 8,
        leaf: leaf(0.060, 0.054, 0.09, 2, Shape::Heart),
        mat: m::SHRUB,
        flower: Some((m::BRACT, 0.9, 0.026, 5)),
        hue: (0.4, 0.9),
    };
    sp(&mut v, "geranium", 1.0, 0.012, move |q| shrub(15, &ger, q));
    for (s, c) in [(3, 4), (7, 6)] {
        sp(&mut v, "cordyline", 1.0, 0.008, move |q| cordyline(s, c, m::CORDYLINE, q));
    }

    // low cover
    for (s, h, n) in [(1, 0.24, 80), (2, 0.34, 90), (3, 0.18, 70)] {
        sp(&mut v, "turf", 0.8, 0.013, move |q| grass(s, h, n, q));
    }
    for (s, h, n) in [(4, 0.62, 100), (5, 0.85, 110)] {
        sp(&mut v, "tuft", 0.9, 0.010, move |q| grass(s, h, n, q));
    }
    sp(&mut v, "reeds", 1.0, 0.008, |q| grass(6, 1.5, 120, q));
    for (s, n, z, mat) in [(1, 760, 0.044, m::SHRUB), (2, 560, 0.056, m::FERN), (3, 980, 0.034, m::SHRUB)] {
        sp(&mut v, "carpet", 0.8, 0.013, move |q| carpet(s, 0.62, n, z, mat, q));
    }
    sp(&mut v, "weeds", 0.8, 0.012, |q| carpet(5, 0.45, 170, 0.095, m::SHRUB, q));
    for s in [1, 2, 3] {
        sp(&mut v, "litter", 0.8, 0.016, move |q| litter(s, 1.0, 60, q));
    }

    // climbers
    let ivy = Curtain {
        width: 2.4,
        drop: 2.3,
        strands: 58,
        step: 0.042,
        leaf: 0.094,
        mat: m::IVY,
        belly: 0.06,
        hue: (0.10, 0.80),
        flower: None,
        min: 0.20,
    };
    sp(&mut v, "ivy_s", 0.8, 0.007, move |q| curtain(3, &ivy, q));
    sp(&mut v, "ivy_s", 0.8, 0.007, move |q| curtain(9, &Curtain { drop: 1.7, ..ivy }, q));
    sp(&mut v, "ivy_m", 0.8, 0.007, move |q| curtain(5, &Curtain { drop: 4.5, strands: 62, belly: 0.10, ..ivy }, q));
    sp(&mut v, "ivy_l", 0.8, 0.007, move |q| {
        curtain(8, &Curtain { width: 3.1, drop: 7.4, strands: 72, step: 0.050, leaf: 0.108, belly: 0.16, ..ivy }, q)
    });
    sp(&mut v, "ivy_n", 0.8, 0.007, move |q| curtain(14, &Curtain { width: 1.1, drop: 3.2, strands: 30, ..ivy }, q));
    let pot = Curtain {
        width: 2.2,
        drop: 1.5,
        strands: 28,
        step: 0.056,
        leaf: 0.130,
        mat: m::POTHOS,
        belly: 0.10,
        hue: (0.3, 1.0),
        flower: None,
        min: 0.25,
    };
    sp(&mut v, "pothos", 0.9, 0.007, move |q| curtain(6, &pot, q));
    sp(&mut v, "pothos_n", 0.9, 0.007, move |q| {
        curtain(16, &Curtain { width: 0.5, drop: 0.8, strands: 10, leaf: 0.095, ..pot }, q)
    });
    let bou = Curtain {
        width: 2.5,
        drop: 2.5,
        strands: 66,
        step: 0.046,
        leaf: 0.076,
        mat: m::SHRUB,
        belly: 0.46,
        hue: (0.2, 0.8),
        flower: Some((m::BRACT, 0.46, 0.036)),
        min: 0.32,
    };
    sp(&mut v, "bougain", 0.9, 0.007, move |q| curtain(7, &bou, q));
    sp(&mut v, "pinkvine", 0.9, 0.007, move |q| {
        curtain(
            10,
            &Curtain {
                width: 1.8,
                drop: 3.7,
                strands: 46,
                flower: Some((m::PINK, 0.30, 0.040)),
                leaf: 0.090,
                belly: 0.32,
                min: 0.28,
                ..bou
            },
            q,
        )
    });
    sp(&mut v, "creeper", 0.8, 0.007, |q| creeper(3, 2.6, 2.3, 850, 0.078, m::IVY, q));
    sp(&mut v, "creeper", 0.8, 0.007, |q| creeper(8, 1.6, 1.7, 420, 0.070, m::IVY, q));
    sp(&mut v, "creeper_l", 0.8, 0.007, |q| creeper(5, 4.4, 4.6, 2300, 0.090, m::IVY, q));
    sp(&mut v, "climber", 0.9, 0.007, |q| trunk_climber(3, 0.30, 3.4, 78, 0.23, m::MONSTERA, q));
    sp(&mut v, "climber", 0.9, 0.007, |q| trunk_climber(9, 0.18, 2.8, 90, 0.16, m::POTHOS, q));
    sp(&mut v, "liana", 0.8, 0.006, |q| lianas(4, 2.4, 3.8, 10, 0.55, q));
    sp(&mut v, "liana", 0.8, 0.006, |q| lianas(12, 1.8, 5.0, 11, 0.12, q));

    // water
    sp(&mut v, "pads", 0.9, 0.008, |q| pads(3, 1.15, 24, 2, q));
    sp(&mut v, "pads", 0.9, 0.008, |q| pads(8, 0.85, 14, 1, q));
    sp(&mut v, "lotus", 1.0, 0.008, |q| lotus(5, 13, 3, q));
    sp(&mut v, "lotus", 1.0, 0.008, |q| lotus(9, 9, 2, q));
    sp(&mut v, "papyrus", 1.0, 0.008, |q| papyrus(4, 17, q));

    // trees last: they are the heaviest
    for (name, seed, t) in tree_kinds() {
        let sk = skeleton(seed, &t);
        let keep = if name == "sapling" { 0.9 } else { 0.55 };
        sp(&mut v, name, keep, 0.004, move |q| tree(seed, &t, &sk, q));
    }

    let far = Crown {
        height: 11.5,
        spread: 6.0,
        base: 4.6,
        lobes: 17,
        leaves: 7200,
        leaf: 0.36,
        trunk_r: 0.34,
        hue: (0.05, 0.60),
    };
    for (seed, c) in [
        (5, far),
        (6, Crown { height: 9.6, spread: 7.2, base: 5.2, lobes: 19, hue: (0.30, 0.85), ..far }),
        (7, Crown { height: 13.6, spread: 4.7, base: 4.0, lobes: 18, hue: (0.10, 0.75), ..far }),
        (
            8,
            Crown {
                height: 10.4,
                spread: 5.2,
                base: 3.4,
                lobes: 14,
                leaf: 0.40,
                leaves: 6000,
                hue: (0.45, 1.0),
                ..far
            },
        ),
    ] {
        sp(&mut v, "fartree", 3.4, 0.004, move |q| crown(seed, &c, q));
    }

    // visitors: a wing beat as a run of poses
    for k in 0..8 {
        let a = (k as f32 / 8.0 * std::f32::consts::TAU).sin();
        v.push(Species {
            name: "butterfly",
            keep: 1.0,
            fade: 0.004,
            sort: Sort::Animal,
            wind: (0.0, 0.0),
            make: Box::new(move |_| butterfly(0.55 + 0.75 * a)),
        });
        v.push(Species {
            name: "bird",
            keep: 1.0,
            fade: 0.0008,
            sort: Sort::Animal,
            wind: (0.0, 0.0),
            make: Box::new(move |_| bird(a)),
        });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn the_room_asked_for_fits() {
        for light in [false, true] {
            let (mut bank, mut flora) = (Bank::default(), Flora::default());
            species().iter().for_each(|s| flora.add(&mut bank, s, light));
            let have = [bank.fv.len(), bank.fi.short.len(), bank.fi.long.len()];
            for (have, room) in have.into_iter().zip(ROOM[light as usize]) {
                assert!(have <= room && room <= have * 26 / 25, "{have} of {room}");
            }
        }
    }

    #[test]
    fn the_far_level_is_cheap_and_shows_as_much_leaf() {
        let (mut bank, mut flora) = (Bank::default(), Flora::default());
        for s in species().iter().filter(|s| ["fern", "bush", "ivy_s", "reeds", "carpet"].contains(&s.name)) {
            flora.add(&mut bank, s, false);
            let d = bank.defs.last().unwrap();
            let area = |k: usize| -> f32 {
                let l = &d.lods[k];
                let p = |i: u32| Vec3::from(bank.fv[(l.base + i as i32) as usize].pos);
                bank.fi.of(l).chunks(3).map(|t| (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).length() * 0.5).sum()
            };
            let n: Vec<u32> = d.lods.iter().map(|l| l.count / 3).collect();
            assert!(n[0] > n[1] && n[1] > n[2] && n[2] > n[3] * 2, "{}: {n:?} triangles", s.name);
            let k = area(3) / area(2);
            assert!((0.85..1.15).contains(&k), "{}: {k} times the leaf area", s.name);
        }
    }
}
