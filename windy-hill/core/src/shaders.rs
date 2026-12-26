//! The shaders, each joined from the pieces it needs. All of them know where the places are.

macro_rules! join {
    ($($piece:literal)*) => {
        concat!(
            // they are ours: derivatives in branches are wanted
            "diagnostic(off, derivative_uniformity);\n",
            include_str!("shaders/places.wgsl"),
            $("\n", include_str!(concat!("shaders/", $piece, ".wgsl"))),*
        )
    };
}

// the ground and what grows on it
pub const HILL: &str = join!("frame" "common" "shadow" "gbuf" "lattice" "dash" "pave" "coast" "hill");
pub const PLAIN: &str = join!("frame" "common" "gbuf" "lattice" "dash" "land" "coast" "plain");
pub const ISLE: &str = join!("frame" "common" "gbuf" "lattice" "land" "isle");
pub const SOW_GRASS: &str =
    join!("frame" "common" "stirred" "shadow" "lattice" "pave" "land" "grown" "sow" "blades" "sway" "sow_grass");
pub const SOW_SLAB: &str = join!("frame" "common" "shadow" "lattice" "pave" "grown" "sow" "sow_slab");
pub const SOW_TURF: &str =
    join!("frame" "common" "stirred" "shadow" "lattice" "pave" "grown" "sow" "blades" "sow_turf");
pub const SOW_FLOWER: &str = join!("frame" "common" "stirred" "shadow" "grown" "sow" "sway" "sow_flower");
pub const SOW_WEED: &str = join!("frame" "common" "stirred" "shadow" "lattice" "pave" "grown" "sow" "sow_weed");
pub const RECKON: &str = join!("grown" "reckon");
pub const GRASS: &str = join!("frame" "gbuf" "grown" "harvest" "grass");
pub const SLAB: &str = join!("frame" "common" "shadow" "gbuf" "lattice" "pave" "grown" "harvest" "slab");
pub const FLOWER: &str = join!("frame" "common" "gbuf" "grown" "harvest" "flower");
pub const WEED: &str = join!("frame" "common" "gbuf" "grown" "harvest" "weed");
pub const BLOOM: &str = join!("frame" "common" "shadow" "gbuf" "lattice" "bloom");
pub const BEND: &str = join!("frame" "common" "stirred" "sway" "bend");
pub const REED: &str = join!("frame" "common" "shadow" "gbuf" "lattice" "bank" "reed");
pub const TARN: &str = join!("frame" "common" "stirred" "shadow" "gbuf" "lattice" "bank" "pond" "tarn");
// what stands on it
pub const PICK: &str = join!("frame" "copy" "pick");
pub const ROCK: &str = join!("frame" "common" "shadow" "gbuf" "lattice" "stone" "strip" "copy" "boulder" "laid" "rock");
pub const ROCK_LAY: &str = join!("frame" "strip" "copy" "boulder" "lay");
pub const BARK: &str = join!("frame" "common" "shadow" "gbuf" "bark");
pub const LEAF: &str = join!("frame" "common" "shadow" "gbuf" "leaf");
pub const CRAFT: &str = join!("frame" "common" "shadow" "gbuf" "craft");
pub const SOLID_SHADOW: &str = join!("frame" "solid_shadow");
pub const FAR: &str = join!("frame" "common" "gbuf" "far");
pub const FAR_SHADE: &str = join!("frame" "common" "gbuf" "far_shade");
// the air
pub const BIRD: &str = join!("frame" "common" "gbuf" "bird");
pub const GULL: &str = join!("frame" "common" "gbuf" "gull");
pub const STARLING: &str = join!("frame" "common" "gbuf" "starling" "speck");
pub const PETAL: &str = join!("frame" "common" "shadow" "gbuf" "petal" "flutter");
pub const SPRAY: &str = join!("frame" "common" "shadow" "gbuf" "spray");
pub const SKY: &str = join!("frame" "common" "gbuf" "sky");
pub const MOTE: &str = join!("frame" "common" "swarm" "gbuf" "mote");
pub const LAMP: &str = join!("frame" "common" "gbuf" "lamp");
// the page
pub const BRIGHT: &str = join!("frame" "common" "page" "bright");
pub const BLUR: &str = join!("frame" "common" "page" "blur");
pub const RAYS: &str = join!("frame" "common" "page" "rays");
pub const INK: &str = join!("frame" "common" "page" "veil" "lamps" "ink");
pub const LENS: &str = join!("frame" "common" "page" "blurs" "lens");
pub const FINISH: &str = join!("frame" "common" "page" "blurs" "finish");
// worked out before the first frame, and the clouds, a little in every frame
pub const CARVE: &str = join!("frame" "common" "lattice" "stone" "job" "carve");
pub const BOUND: &str = join!("frame" "common" "job" "strip" "bound");
pub const MARBLE: &str = join!("marble");
pub const PORTRAIT_LEAF: &str = join!("frame" "gbuf" "portrait_leaf");
pub const PORTRAIT_WOOD: &str = join!("frame" "gbuf" "portrait_wood");
pub const CLOUD: &str = join!("cloud");
// what a touch does to grass and water, what flies in the wind, the light of fireflies, and mist
pub const STIR: &str = join!("bank" "stir");
pub const FLOCK: &str = join!("starling" "flock");
pub const DRIFT: &str = join!("frame" "common" "bank" "petal" "drift");
pub const GATHER: &str = join!("frame" "common" "swarm" "lamps" "gather");
pub const MIST: &str = join!("frame" "common" "shadow" "veil" "mist");
