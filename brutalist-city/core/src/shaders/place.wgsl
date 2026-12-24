// What every material of the city works with: where a pixel lies, what it shows so far, and how to read the baked textures so
// that nobody ever sees them repeat.

/// Where a pixel lies on a surface, and how large it is there.
struct Place {
    world: vec3f,       // in the city; z comes round every 3072 m, and every size of a cell of noise divides that
    ray: vec3f,         // from the camera to this point
    normal: vec3f,
    right: vec3f,       // directions along the surface
    up: vec3f,
    uv: vec2f,          // meters on this face, or on a pattern that runs on over several; on signs and lamps from 0 to 1
    uv_dx: vec2f,       // how much that changes to the next pixel sideways
    uv_dy: vec2f,       // and to the next one up
    size: vec2f,        // meters across and up the face; below 0, the size of the panels of a pattern that runs on over several
    at: vec2f,          // meters along and up on walls, x and z on floors. It runs on from face to face
    at_dx: vec2f,
    at_dy: vec2f,
    footprint: vec2f,   // meters that a pixel covers in both directions of `at`
    pixel: f32,         // the larger of the two
    seed: f32,          // 0 to 255, by face
    tone: f32,          // 0 to 1, by building
    pane: u32,          // the kind of window, on glass: see PANE_FLAT and what follows
    flags: u32,         // see FLAG_SOLID_SIDES and what follows
    open: f32,          // how much of the sky it sees
    run: f32,           // meters below the edge that rain runs down from. Indoors, to the side of a row of ceiling lights
    hang: f32,          // meters above a hanging edge, 40 for none. Indoors, below that row of lights
}

fn has(p: Place, flag: u32) -> bool {
    return (p.flags & flag) != 0u;
}

/// What a pixel shows, as it builds up.
struct Surface {
    color: vec3f,
    glow: vec3f,        // light it gives off
    slope: vec2f,       // how it leans, along `right` and `up` of its place
    pores: f32,         // 1 is a closed surface; pits, joints and cracks have less
    roughness: f32,
    kind: f32,          // how it is lit: see PLAIN and what follows in common.wgsl
}

fn plain_surface(color: vec3f) -> Surface {
    return Surface(color, vec3f(0.0), vec2f(0.0), 1.0, 0.85, PLAIN);
}

/// Two places in a baked texture, and how far to blend from the first to the second.
struct Shuffle {
    first: vec2f,
    second: vec2f,
    blend: f32,
}

/// The two places change with the noise and also climb steadily, so that two spots one texture apart rarely share them.
/// The climb comes to 2048 and 4096 over the 3072 m after which everything comes round, hence the wrap.
fn shuffle(at: vec2f, wide: vec4f, middle: vec4f, small: vec4f, salt: f32) -> Shuffle {
    let climb = wide.w * 30.0 + middle.w * 12.0 + small.w * 5.0 + dot(at, vec2f(2.0, 4.0) / 3.0);
    let stage = floor(climb);
    let first = rand22(vec2f(wrap(stage, 2048.0), salt));
    let second = rand22(vec2f(wrap(stage + 1.0, 2048.0), salt));
    return Shuffle(first, second, climb - stage);
}

/// Reads a baked texture that covers this many meters, a little sharper than usual. In the blend the brighter place wins ground.
fn shuffled(image: texture_2d<f32>, meters: f32, p: Place, s: Shuffle) -> vec4f {
    let at = p.at / meters;
    let dx = p.at_dx / meters * 0.75;
    let dy = p.at_dy / meters * 0.75;
    let a = textureSampleGrad(image, grain, at + s.first, dx, dy);
    let b = textureSampleGrad(image, grain, at + s.second, dx, dy);
    return mix(a, b, ease(0.28, 0.72, s.blend - 0.15 * dot(a - b, vec4f(1.0))));
}

/// The texture `grunge`, once more with names.
struct Dirt {
    cloud: f32,         // ragged patches
    dashes: f32,        // short broken strokes that run down
    spots: f32,
    crazing: f32,       // distance to the nearest line of a fine net of cracks
}

const AVERAGE_DIRT = Dirt(0.5, 0.5, 0.056, 0.81);

/// Dirt, fading to its average while a pixel grows from `near` to `far` meters.
fn dirt_at(p: Place, s: Shuffle, near: f32, far: f32) -> Dirt {
    if p.pixel >= far {
        return AVERAGE_DIRT;
    }
    let average = vec4f(AVERAGE_DIRT.cloud, AVERAGE_DIRT.dashes, AVERAGE_DIRT.spots, AVERAGE_DIRT.crazing);
    let d = mix(shuffled(grunge, 3.0, p, s), average, ease(near, far, p.pixel));
    return Dirt(d.r, d.g, d.b, d.a);
}

/// Soft random values in three sizes, each bent a little by the finer one, and dirt that breaks up their edges.
struct Fields {
    wide: vec4f,        // patches of 13 m and more
    middle: vec4f,      // about 5 m
    small: vec4f,       // 1 or 2 m
    dirt: Dirt,
    shuffle: Shuffle,   // where to read the baked textures
}

/// Where the nearest crack runs.
struct Crack {
    away: f32,          // meters to it
    open: f32,          // how far it has opened there, 0 to 1
}

const NO_CRACK = Crack(9.0, 0.0);

/// How much of a pixel lies on a line of this half width, `away` from its middle. Lines too fine for a pixel fade, not break up.
fn line(away: f32, half_width: f32, pixel: f32) -> f32 {
    return (1.0 - ease(half_width - pixel * 0.5, half_width + pixel, away)) * min(1.0, half_width * 2.4 / pixel);
}

fn square(x: f32) -> f32 {
    return x * x;
}

/// A soft hump around 0.
fn bump(x: f32, width: f32) -> f32 {
    return exp(-square(x / width));
}

/// Which side of the middle of a stone or a panel a point lies on: -1 or 1 in both directions.
fn side_of(at: vec2f, size: vec2f) -> vec2f {
    return select(vec2f(1.0), vec2f(-1.0), at < size * 0.5);
}

/// Points away from the nearest edge of a stone, straight across it.
fn off_nearest_edge(at: vec2f, size: vec2f, edge: vec2f) -> vec2f {
    let side = side_of(at, size);
    return select(vec2f(0.0, side.y), vec2f(side.x, 0.0), edge.x < edge.y);
}
