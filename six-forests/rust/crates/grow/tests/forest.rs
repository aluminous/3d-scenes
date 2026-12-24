//! A seed has to grow the same forest on every machine, and after every change that is not meant to alter it. The
//! fingerprints were taken when it was the one that the JavaScript version grew: land, planting, props and clouds bit
//! for bit, and the trees but for 129 of their corners, where rounding decides which side of a hanging twig is lit.
//! Since then the sprays of broad leaves close by have come to consist of several pieces, the steep rim of the map has
//! gullies, reeds are grown blade by blade, and stumps and the knees of cypresses follow the slope of the ground.
use bytemuck::cast_slice;
use grow::mesh::{Mesh, Vertex};
use grow::noise::{Noise, Rng, smooth};
use grow::scans::Scans;
use grow::small::{self, Debris, Small};
use grow::species::{self, NT, kind};
use grow::world::{Grower, HALF, Progress, World, generate};
use grow::{trees, volume};
use std::sync::LazyLock;

static WORLD: LazyLock<World> = LazyLock::new(|| generate(42));

/// FNV-1a.
fn fingerprint<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> u64 {
    let step = |hash: u64, &byte: &u8| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
    parts.into_iter().flatten().fold(0xcbf2_9ce4_8422_2325, step)
}

// ---- chance

#[test]
fn chance_repeats_itself() {
    let mut rand = Rng::new(42);
    assert_eq!([rand.next(), rand.next()], [0.601_103_751_920_163_6, 0.448_290_558_997_541_67]);
    let noise = Noise::new(42);
    assert_eq!(noise.n2(1.3, -2.7), 0.271_898_150_808_655_7);
    assert_eq!(noise.fbm(300.25, -12.5, 4), 0.124_790_653_052_799_28);
    assert_eq!(noise.ridge(-7.1, 3.9, 5), 0.579_974_703_840_236_6);
}

#[test]
fn smooth_goes_either_way() {
    assert_eq!([1.0, 2.0, 3.0, 4.0].map(|x| smooth(2.0, 4.0, x)), [0.0, 0.0, 0.5, 1.0]);
    assert_eq!([1.0, 2.0, 3.0, 4.0].map(|x| smooth(4.0, 2.0, x)), [1.0, 1.0, 0.5, 0.0]);
}

// ---- the world

#[test]
fn a_seed_always_grows_the_same_world() {
    let known = [
        (&*WORLD, 41_122, 66_955, 0x7a1c_e661_272c_fd7c, 0xc4a8_2658_977b_d3c2),
        (&generate(7), 40_702, 67_028, 0xbc51_5745_68cf_3270, 0xdec7_45c1_4e01_249b),
    ];
    for (world, trees, count, land, plants) in known {
        assert_eq!((world.trees, world.count), (trees, count));
        assert_eq!(fingerprint([cast_slice(&world.h), &world.nrm, &world.ba, &world.bb]), land, "{}: land", world.seed);
        let inland = |plant: &&[f32; 8]| f64::hypot(plant[0].into(), plant[2].into()) < 550.0;
        let inland: Vec<_> = world.cells.data.iter().filter(inland).copied().collect();
        assert_eq!(fingerprint([cast_slice(&inland)]), plants, "{}: plants", world.seed);
    }
}

/// What the camera and the lamplight go by.
#[test]
fn a_seed_always_has_the_same_sights() {
    for (world, known) in [(&*WORLD, 0xcfad_b47a_9e50_f10d), (&generate(7), 0x4717_0515_24c3_e567)] {
        let mut sights = Vec::new();
        sights.extend(world.trail.iter().flat_map(|p| [p.x, p.y, p.z, p.g, p.a, f64::from(p.deck)]));
        sights.extend(world.lamps.iter().flat_map(|lamp| [lamp.x, lamp.y, lamp.z]));
        sights.extend(world.glades.iter().flat_map(|glade| [glade.x, glade.z, glade.r]));
        sights.extend(world.shores.iter().flat_map(|shore| [shore.q, shore.x, shore.z, shore.a]));
        sights.extend(world.sites.iter().flat_map(|site| [site.x, site.z, site.a]));
        assert_eq!(fingerprint([cast_slice(&sights)]), known, "{}", world.seed);
    }
}

#[test]
fn it_grows_in_small_steps() {
    let mut grower = Grower::new(42);
    let mut labels = Vec::new();
    while let Progress::Working(label) = grower.step() {
        labels.push(label);
    }
    labels.dedup();
    let known =
        ["Raising the hills", "Eroding valleys", "Sorting biomes", "Planting saplings", "Planting 41,122 trees"];
    assert_eq!(labels, known);
}

#[test]
fn everything_lies_in_its_cell() {
    let cells = &WORLD.cells;
    assert_eq!((cells.start.len(), cells.data.len()), (cells.n * cells.n + 1, WORLD.count));
    for (i, range) in cells.start.windows(2).enumerate() {
        for thing in &cells.data[range[0] as usize..range[1] as usize] {
            let place = |along: f32| ((f64::from(along) + HALF) / cells.size) as usize;
            assert_eq!(place(thing[2]) * cells.n + place(thing[0]), i);
            assert!((thing[7] as usize) < kind::COUNT);
        }
    }
    let trees = cells.data.iter().filter(|thing| (thing[7] as usize) < NT).count();
    assert_eq!(trees, WORLD.trees);
}

#[test]
fn the_trail_is_a_dry_loop() {
    let trail = &WORLD.trail;
    for (i, p) in trail.iter().enumerate() {
        let next = &trail[(i + 1) % trail.len()];
        assert!((p.x - next.x).hypot(p.z - next.z) < 2.0, "a gap after step {i}");
        assert!(p.y > 0.5, "step {i} is under water");
        assert_eq!(p.y > WORLD.height_at(p.x, p.z), p.deck, "step {i} floats or sinks");
        let near = &trail[WORLD.trail_near(p.x, p.z)];
        assert!((p.x - near.x).hypot(p.z - near.z) < 2.0, "step {i} does not find itself");
    }
}

#[test]
fn the_world_goes_on_beyond_its_edge() {
    for (x, z) in [(1e9, 0.0), (-1e9, 1e9), (0.0, -HALF), (HALF, HALF)] {
        assert!(WORLD.height_at(x, z).is_finite() && WORLD.ground(x, z) >= WORLD.height_at(x, z));
        assert!(WORLD.bio_at(x, z, WORLD.biome_of(x, z)) > 0.0);
    }
}

#[test]
fn trees_stand_on_the_ground() {
    let trees = WORLD.cells.data.iter().filter(|plant| (plant[7] as usize) < NT);
    for [x, y, z] in trees.map(|tree| [tree[0], tree[1], tree[2]].map(f64::from)) {
        let above = y - WORLD.height_at(x, z);
        // On a slope their foot goes deeper
        assert!((-1.7..0.01).contains(&above), "{above} metres above the ground at {x}, {z}");
    }
}

// ---- plants

/// Every triangle has its corners, and every corner a triangle.
fn check(name: &str, corners: usize, triangles: impl ExactSizeIterator<Item = usize>) {
    assert!(triangles.len() > 0 && triangles.len().is_multiple_of(3), "{name}: broken triangles");
    let mut used = vec![false; corners];
    for corner in triangles {
        used[corner] = true;
    }
    assert!(used.iter().all(|&used| used), "{name}: unused corners");
}

fn check_mesh(name: &str, mesh: &Mesh) {
    check(name, mesh.v.len(), mesh.i.iter().map(|&corner| corner as usize));
    for [x, y, z] in mesh.v.iter().map(|v| v.pos) {
        assert!(x.hypot(z) <= mesh.r * 1.001 && y <= mesh.h, "{name}: larger than it says");
    }
}

#[test]
fn trees_always_grow_the_same() {
    let all: Vec<[Mesh; 3]> = (0..NT).map(trees::grow_tree).collect();
    for (tree, levels) in species::trees().iter().zip(&all) {
        for mesh in levels {
            check_mesh(tree.id, mesh);
        }
        let [near, middle, far] = levels.each_ref().map(|mesh| mesh.i.len());
        assert!(near > middle && middle > far, "{}: {near}, {middle}, {far}", tree.id);
        let height = f64::from(levels[0].h) / tree.h;
        assert!((0.8..1.2).contains(&height), "{} grew to {height} of its height", tree.id);
    }
    let near = || all.iter().map(|levels| &levels[0]);
    let far = all.iter().flat_map(|levels| &levels[1..]).flat_map(parts);
    let bark = near().map(|mesh| cast_slice(&mesh.v[..mesh.v.partition_point(Vertex::is_bark)]));
    assert_eq!(fingerprint(far.chain(bark)), 0xd968_f2ad_6df8_3a10, "bark, and trees far away");
    assert_eq!(fingerprint(near().flat_map(parts)), 0x1ac8_a915_9574_fc2a, "trees close by");
}

fn parts(mesh: &Mesh) -> [&[u8]; 2] {
    [cast_slice(&mesh.v), cast_slice(&mesh.i)]
}

#[test]
fn species_are_told_apart() {
    let mut names: Vec<_> = species::trees().iter().map(|tree| tree.id).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), NT);
    for tree in species::trees() {
        assert!(tree.home.iter().sum::<f64>() > 0.0 && tree.tier < 3 && tree.stems > 0, "{}", tree.id);
        assert!(tree.pal * 3 < species::palette().len() && tree.bark.tint * 2 < species::tints().len(), "{}", tree.id);
    }
}

/// A file of nine models with one triangle each.
fn scans(model: &str) -> String {
    let names = ["fern0", "fern1", "rock0", "rock1", "rock2", "log", "stump", "boulder", "boulderlo"];
    format!("{{{}}}\n", names.map(|name| format!("\"{name}\": {model}")).join(", "))
}

#[test]
fn props_come_in_order() {
    let scans =
        scans(r#"{"v": [0,0,0,0,127,0,0,0, 1000,0,0,0,127,0,4096,0, 0,-500,700,0,127,0,0,4096], "i": [0, 1, 2]}"#);
    let scans = Scans::parse(&scans).unwrap();
    let props = trees::grow_props(&scans);
    assert_eq!(props.len(), kind::COUNT - NT);
    for (i, prop) in props.iter().enumerate() {
        check_mesh(&format!("prop {i}"), prop);
    }
    assert_eq!(props[kind::ROCK - NT].v[1].pos, [1.0, 0.0, 0.0]);
    assert_eq!(trees::far_boulder(&scans).v[2].pos, [0.0, -0.5, 0.7]);
    let height = |kind: usize| props[kind - NT].h;
    assert!(height(kind::LAMP) > 1.4 && height(kind::PLANK) < 0.01 && height(kind::REED) > height(kind::HEATH));
    let shrubs = kind::SHRUB - NT..=kind::SHRUB2 - NT;
    let others = props.iter().enumerate().filter(|(i, _)| !shrubs.contains(i)).flat_map(|(_, mesh)| parts(mesh));
    assert_eq!(fingerprint(others), 0xb3bc_cd0f_2d17_9050, "all but the shrubs");
    assert_eq!(fingerprint(props[shrubs.clone()].iter().flat_map(parts)), 0xd758_07ab_686f_6293, "shrubs");
}

#[test]
fn broken_scans_are_refused() {
    let error = |json: &str| Scans::parse(json).err().unwrap();
    assert_eq!(error("{}"), "no model called fern0");
    assert_eq!(error("[]"), "byte 0: expected {");
    assert_eq!(error(&scans(r#"{"v": [], "i": [0]}"#)), "corner 0 does not exist");
    assert!(error(&scans(r#"{"v": [1.5]}"#)).contains("expected a whole number"));
    assert!(error(r#"{"fern0": {"v": [1, 2"#).contains("expected"));
}

#[test]
fn small_shapes_are_whole() {
    let mut all: Vec<u8> = Vec::new();
    let mut check = |name: &str, shape: &Small| {
        for part in [cast_slice(&shape.pos), cast_slice(&shape.normal), cast_slice(&shape.c), cast_slice(&shape.i)] {
            all.extend_from_slice(part);
        }
        check(name, shape.pos.len(), shape.i.iter().map(|&corner| corner.into()));
        for extra in [shape.normal.len(), shape.c.len()] {
            assert!(extra == 0 || extra == shape.pos.len(), "{name}: something is missing");
        }
    };
    for kind in [Debris::Twig, Debris::Stone, Debris::Mushroom, Debris::Cone, Debris::Clover] {
        check(&format!("{kind:?}"), &small::debris(kind));
    }
    check("blade", &small::blade(4));
    check("sheet", &small::sheet(2, 2));
    check("flower", &small::flower());
    check("bird", &small::bird());
    check("grid", &small::grid(5, 3));
    for (level, cells) in [64, 32, 16, 8].into_iter().enumerate() {
        let chunk = small::ground_chunk(level);
        check("ground", &chunk);
        assert_eq!(chunk.pos.len(), (cells + 3) * (cells + 3));
        assert_eq!(chunk.pos.iter().filter(|pos| pos[1] == 0.0).count(), (cells + 1) * (cells + 1));
    }
    assert_eq!(fingerprint([&all[..]]), 0xd637_3d3f_5f65_11d2);
}

#[test]
fn every_frond_is_there() {
    let tuft = small::tuft(12, 5);
    check("tuft", tuft.pos.len(), tuft.i.iter().map(|&corner| corner.into()));
    assert_eq!((tuft.pos.len(), tuft.i.len()), (12 * 6 * 3, 12 * 5 * 2 * 6));
}

#[test]
fn clouds_always_look_the_same() {
    let volume = volume::volume_noise();
    assert_eq!(volume.len(), 64 * 64 * 64 * 2);
    assert_eq!(fingerprint([&volume[..]]), 0xcf33_58a0_d157_1dcf);
}
