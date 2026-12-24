// The rooms behind the windows. They are not built: for each pixel a ray is followed through an empty box with a few smaller
// boxes in it, which make up the furniture.

// What a room is used for.
const LIVING_ROOM = 0u;
const KITCHEN = 1u;
const OFFICE = 2u;
const BARE_ROOM = 3u;       // nothing but concrete
const SHOP = 4u;
const CAFE = 5u;

// What the boxes are made of.
const THING_SHELL = 0u;     // the room itself: floor, walls and ceiling
const THING_WOOD = 1u;
const THING_LEGS = 2u;      // thin dark metal
const THING_FABRIC = 3u;
const THING_FRONTS = 4u;    // doors of cupboards
const THING_SHELVES = 5u;
const THING_SCREEN = 6u;
const THING_CONCRETE = 7u;
const THING_STEEL = 8u;     // fridges and filing cabinets
const THING_PLINTH = 9u;
const THING_GOODS = 10u;    // on show in a shop window

// What stands on the shelves. In a shop it follows from the seed of the glass, and the sign suits it: see trade() in builder.rs.
const BOOKS = 0u;
const BOTTLES = 1u;
const POTS = 2u;
const CLOTH = 3u;

/// One room. In it x runs to the right, y up and z away from the glass, all in meters from the lower left corner at the front.
struct Room {
    size: vec3f,
    kind: u32,          // LIVING_ROOM and so on
    pane: u32,          // the kind of window it has
    goods: u32,         // what stands on its shelves
    mirrored: bool,     // furnished the other way round
    seed: f32,          // four random values, 0 to 1, that everything else follows from
    a: f32,
    b: f32,
    c: f32,
}

struct Ray {
    start: vec3f,
    dir: vec3f,
    inverse: vec3f,     // 1 divided by the direction
}

fn ray_along(start: vec3f, dir: vec3f) -> Ray {
    return Ray(start, dir, 1.0 / (dir + 1e-5));
}

/// The nearest thing a ray has met so far.
struct Hit {
    away: f32,          // meters
    normal: vec3f,
    thing: u32,
}

/// Where a ray meets the floor, the ceiling or a wall of an empty room.
fn hit_shell(room: Room, ray: Ray) -> Hit {
    // the inverse says which wall lies ahead: a direction just below zero may have a positive one
    let ahead = ray.inverse > vec3f(0.0);
    let corner = vec3f(select(0.0, room.size.x, ahead.x), select(0.0, room.size.y, ahead.y), room.size.z);
    let sides = (corner - ray.start) * ray.inverse;
    let away = min(sides.x, min(sides.y, sides.z));
    var normal = vec3f(0.0, 0.0, -1.0);
    if away == sides.x {
        normal = vec3f(-sign(ray.dir.x), 0.0, 0.0);
    } else if away == sides.y {
        normal = vec3f(0.0, -sign(ray.dir.y), 0.0);
    }
    return Hit(away, normal, THING_SHELL);
}

// ---- furniture

/// A box between two corners. In every second room left and right are exchanged.
fn block(room: Room, ray: Ray, hit: ptr<function, Hit>, low: vec3f, high: vec3f, thing: u32) {
    let left = select(low.x, room.size.x - high.x, room.mirrored);
    let right = select(high.x, room.size.x - low.x, room.mirrored);
    let p = (vec3f(left, low.yz) - ray.start) * ray.inverse;
    let q = (vec3f(right, high.yz) - ray.start) * ray.inverse;
    let near_sides = min(p, q);
    let far_sides = max(p, q);
    let enters = max(near_sides.x, max(near_sides.y, near_sides.z));
    let leaves_again = min(far_sides.x, min(far_sides.y, far_sides.z));
    if enters < leaves_again && enters > 0.02 && enters < (*hit).away {
        (*hit).away = enters;
        (*hit).thing = thing;
        if enters == near_sides.x {
            (*hit).normal = vec3f(-sign(ray.inverse.x), 0.0, 0.0);
        } else if enters == near_sides.y {
            (*hit).normal = vec3f(0.0, -sign(ray.inverse.y), 0.0);
        } else {
            (*hit).normal = vec3f(0.0, 0.0, -sign(ray.inverse.z));
        }
    }
}

/// Everything that stands in a room.
fn furniture(room: Room, ray: Ray, hit: ptr<function, Hit>) {
    switch room.kind {
        case LIVING_ROOM: { living_room(room, ray, hit); }
        case KITCHEN: { kitchen(room, ray, hit); }
        case OFFICE: { office(room, ray, hit); }
        case SHOP: { shop(room, ray, hit); }
        case CAFE: { cafe(room, ray, hit); }
        default: { bare_room(room, ray, hit); }
    }
}

fn living_room(room: Room, ray: Ray, hit: ptr<function, Hit>) {
    let w = room.size.x;
    let d = room.size.z;
    // a sofa with its back and one arm
    let x = 0.35 + room.a * 0.5;
    let z = d * 0.55;
    block(room, ray, hit, vec3f(x, 0.0, z), vec3f(x + 2.0, 0.42, z + 0.85), THING_FABRIC);
    block(room, ray, hit, vec3f(x, 0.42, z + 0.62), vec3f(x + 2.0, 0.88, z + 0.85), THING_FABRIC);
    block(room, ray, hit, vec3f(x, 0.42, z), vec3f(x + 0.2, 0.62, z + 0.85), THING_FABRIC);
    // a low table
    block(room, ray, hit, vec3f(x + 0.5, 0.34, 1.1), vec3f(x + 1.5, 0.40, 1.7), THING_WOOD);
    block(room, ray, hit, vec3f(x + 0.55, 0.0, 1.15), vec3f(x + 0.62, 0.34, 1.22), THING_LEGS);
    block(room, ray, hit, vec3f(x + 1.38, 0.0, 1.58), vec3f(x + 1.45, 0.34, 1.65), THING_LEGS);
    // books, and a block of concrete to sit on
    block(room, ray, hit, vec3f(w - 1.15, 0.0, d - 0.36), vec3f(w - 0.12, 2.05, d), THING_SHELVES);
    block(room, ray, hit, vec3f(w - 0.62, 0.0, 0.35), vec3f(w - 0.3, 0.5, 0.67), THING_CONCRETE);
}

fn kitchen(room: Room, ray: Ray, hit: ptr<function, Hit>) {
    let w = room.size.x;
    let d = room.size.z;
    // cupboards below and above, and a fridge
    block(room, ray, hit, vec3f(0.0, 0.0, d - 0.62), vec3f(w * 0.72, 0.9, d), THING_FRONTS);
    block(room, ray, hit, vec3f(0.0, 0.9, d - 0.65), vec3f(w * 0.72, 0.94, d), THING_WOOD);
    block(room, ray, hit, vec3f(0.2, 1.5, d - 0.36), vec3f(w * 0.62, 2.15, d), THING_FRONTS);
    block(room, ray, hit, vec3f(w * 0.74, 0.0, d - 0.66), vec3f(w * 0.74 + 0.62, 1.85, d), THING_STEEL);
    // a table and a chair
    let x = w * 0.3;
    block(room, ray, hit, vec3f(x, 0.7, 1.2), vec3f(x + 1.3, 0.75, 2.0), THING_WOOD);
    block(room, ray, hit, vec3f(x + 0.6, 0.0, 1.55), vec3f(x + 0.7, 0.7, 1.65), THING_LEGS);
    block(room, ray, hit, vec3f(x - 0.45, 0.0, 1.4), vec3f(x - 0.08, 0.45, 1.8), THING_LEGS);
    block(room, ray, hit, vec3f(x - 0.45, 0.45, 1.4), vec3f(x - 0.4, 0.92, 1.8), THING_LEGS);
}

fn office(room: Room, ray: Ray, hit: ptr<function, Hit>) {
    let w = room.size.x;
    let d = room.size.z;
    // two desks, one behind the other, each with its legs, a screen on a foot, and the back of a chair
    for (var i = 0; i < 2; i++) {
        let x = 0.3 + room.a * 0.6 * f32(i);
        let z = 0.8 + f32(i) * 2.1;
        block(room, ray, hit, vec3f(x, 0.7, z), vec3f(x + 1.5, 0.74, z + 0.7), THING_FRONTS);
        block(room, ray, hit, vec3f(x + 0.03, 0.0, z + 0.05), vec3f(x + 0.08, 0.7, z + 0.65), THING_LEGS);
        block(room, ray, hit, vec3f(x + 1.42, 0.0, z + 0.05), vec3f(x + 1.47, 0.7, z + 0.65), THING_LEGS);
        block(room, ray, hit, vec3f(x + 0.45, 0.86, z + 0.3), vec3f(x + 1.05, 1.22, z + 0.34), THING_SCREEN);
        block(room, ray, hit, vec3f(x + 0.7, 0.74, z + 0.32), vec3f(x + 0.8, 0.9, z + 0.36), THING_LEGS);
        block(room, ray, hit, vec3f(x + 0.5, 0.46, z + 0.95), vec3f(x + 1.0, 1.05, z + 1.02), THING_LEGS);
    }
    // a filing cabinet with a box on it
    block(room, ray, hit, vec3f(w - 0.95, 0.0, d - 0.5), vec3f(w - 0.05, 1.35, d), THING_STEEL);
    block(room, ray, hit, vec3f(w - 0.9, 1.35, d - 0.45), vec3f(w - 0.4, 1.62, d - 0.1), THING_WOOD);
}

/// Goods up to the ceiling, a counter, and something on show in the window.
fn shop(room: Room, ray: Ray, hit: ptr<function, Hit>) {
    let w = room.size.x;
    let d = room.size.z;
    block(room, ray, hit, vec3f(0.0, 0.0, d - 0.38), vec3f(w, 2.35, d), THING_SHELVES);
    block(room, ray, hit, vec3f(w * 0.52, 0.0, d - 2.0), vec3f(w * 0.52 + 1.9, 0.98, d - 1.4), THING_WOOD);
    block(room, ray, hit, vec3f(0.0, 0.0, 1.6), vec3f(0.38, 2.1, d - 0.6), THING_SHELVES);
    for (var i = 0; i < 3; i++) {
        let x = 0.35 + f32(i) * (w - 1.1) / 2.6;
        let plinth = 0.30 + 0.22 * rand1(room.seed * 31.0 + f32(i));
        let top = 0.62 + 0.55 * rand1(room.seed * 17.0 + f32(i));
        block(room, ray, hit, vec3f(x, 0.0, 0.35), vec3f(x + 0.62, plinth, 0.95), THING_PLINTH);
        block(room, ray, hit, vec3f(x + 0.12, plinth, 0.50), vec3f(x + 0.46, top, 0.80), THING_GOODS);
    }
}

/// A bar with bottles behind it, and tables with two chairs each.
fn cafe(room: Room, ray: Ray, hit: ptr<function, Hit>) {
    let w = room.size.x;
    let d = room.size.z;
    block(room, ray, hit, vec3f(w * 0.18, 0.0, d - 1.15), vec3f(w * 0.92, 1.05, d - 0.65), THING_FRONTS);
    block(room, ray, hit, vec3f(w * 0.18, 1.05, d - 1.2), vec3f(w * 0.94, 1.10, d - 0.60), THING_WOOD);
    block(room, ray, hit, vec3f(w * 0.24, 1.45, d - 0.30), vec3f(w * 0.86, 2.25, d), THING_SHELVES);
    for (var i = 0; i < 3; i++) {
        let x = 0.35 + f32(i) * (w - 1.2) / 2.4;
        let z = 0.55 + wrap(f32(i), 2.0);
        block(room, ray, hit, vec3f(x, 0.70, z), vec3f(x + 0.72, 0.74, z + 0.72), THING_WOOD);
        block(room, ray, hit, vec3f(x + 0.33, 0.0, z + 0.33), vec3f(x + 0.39, 0.70, z + 0.39), THING_LEGS);
        block(room, ray, hit, vec3f(x - 0.42, 0.42, z + 0.18), vec3f(x - 0.05, 0.46, z + 0.54), THING_FABRIC);
        block(room, ray, hit, vec3f(x - 0.42, 0.46, z + 0.18), vec3f(x - 0.38, 0.86, z + 0.54), THING_FABRIC);
        block(room, ray, hit, vec3f(x + 0.78, 0.42, z + 0.18), vec3f(x + 1.12, 0.46, z + 0.54), THING_FABRIC);
        block(room, ray, hit, vec3f(x + 1.08, 0.46, z + 0.18), vec3f(x + 1.12, 0.86, z + 0.54), THING_FABRIC);
    }
}

/// A wall with a passage, stairs behind it, and a bench in front.
fn bare_room(room: Room, ray: Ray, hit: ptr<function, Hit>) {
    let w = room.size.x;
    let h = room.size.y;
    let d = room.size.z;
    let passage = w * (0.3 + 0.3 * room.a);
    let front = 1.7 + room.b;
    let back = 1.9 + room.b;
    block(room, ray, hit, vec3f(0.0, 0.0, front), vec3f(passage, h, back), THING_CONCRETE);
    block(room, ray, hit, vec3f(passage + 1.05, 0.0, front), vec3f(w + 0.1, h, back), THING_CONCRETE);
    block(room, ray, hit, vec3f(passage - 0.02, 2.1, front), vec3f(passage + 1.1, h, back), THING_CONCRETE);
    for (var i = 0; i < 4; i++) {
        let x = passage + f32(i) * 0.32;
        block(room, ray, hit, vec3f(x - 0.4, 0.0, d - 1.2), vec3f(x - 0.08, 0.18 + f32(i) * 0.2, d - 0.1), THING_CONCRETE);
    }
    block(room, ray, hit, vec3f(0.2, 0.38, 0.7), vec3f(1.7, 0.46, 1.1), THING_WOOD);
    block(room, ray, hit, vec3f(0.3, 0.0, 0.75), vec3f(0.4, 0.38, 1.05), THING_CONCRETE);
    block(room, ray, hit, vec3f(1.5, 0.0, 0.75), vec3f(1.6, 0.38, 1.05), THING_CONCRETE);
}

// ---- what they look like

/// What a ray sees where it ends.
struct Skin {
    color: vec3f,
    glow: f32,          // lamps in the ceiling of an office, and screens
}

/// The mip level to read baked textures of 3 m at, whose texels measure 3 mm.
fn indoor_level(pixel: f32, last: f32) -> f32 {
    return clamp(log2(pixel / 0.003 + 1e-3), 0.0, last);
}

/// Stains on plaster and floors, from fine to broad.
struct Mottle {
    cloud: f32,
    dashes: f32,
    middle: f32,
    broad: f32,
}

fn mottle(at: vec2f, level: f32) -> Mottle {
    let g = textureSampleLevel(grunge, grain, at / 3.0, level);
    let middle = noise(at / 0.6).x;
    let broad = noise(at / 1.3 + 9.0).y;
    return Mottle(g.r, g.g, g.r * 0.55 + middle * 0.45, g.r * 0.35 + broad * 0.65);
}

/// How bright boards are that lie side by side, 0.16 m each, along x.
fn boarding(at: vec2f, seed: f32, pixel: f32) -> f32 {
    let row = floor(at.y / 0.16);
    let h = random(vec2f(row * 7.0 + floor(seed * 400.0), row * 3.0));
    let on_plank = vec2f(fract(at.y / 0.16), at.x / 3.0 + h.x * 3.0);
    let which = min(i32(h.y * 16.0), 15);
    return textureSampleLevel(planks, along_plank, on_plank, which, indoor_level(pixel, 7.0)).b;
}

/// Concrete in a room.
fn indoor_concrete(room: Room, at: vec2f, pixel: f32) -> f32 {
    return textureSampleLevel(cast_face, grain, (at + room.seed * 7.0) / 3.0, indoor_level(pixel, 8.0)).b;
}

/// The surface at a point of a room. `at` is in meters like the room itself.
fn skin_at(room: Room, at: vec3f, normal: vec3f, thing: u32, pixel: f32) -> Skin {
    var on_face = at.xy;
    if abs(normal.y) > 0.5 {
        on_face = at.xz;
    } else if abs(normal.x) > 0.5 {
        on_face = at.zy;
    }
    var color: vec3f;
    switch thing {
        case THING_SHELL: {
            return shell(room, at, on_face, normal, pixel);
        }
        case THING_WOOD: {
            color = vec3f(0.36, 0.2, 0.1) * (0.35 + 1.3 * boarding(on_face, room.seed, pixel));
        }
        case THING_LEGS: {
            color = vec3f(0.045, 0.04, 0.038);
        }
        case THING_FABRIC: {
            let green_or_ocher = mix(vec3f(0.16, 0.24, 0.2), vec3f(0.42, 0.34, 0.2), step(0.6, room.a));
            color = mix(vec3f(0.45, 0.12, 0.06), green_or_ocher, step(0.4, room.b));
            color *= 0.7 + 0.6 * stains_at(room, on_face, pixel).middle;
        }
        case THING_FRONTS: {
            color = fronts(room, on_face, pixel);
        }
        case THING_SHELVES: {
            color = shelves(room, select(at.x, at.z, abs(normal.x) > 0.5), at.y, pixel);
        }
        case THING_SCREEN: {
            let on = step(0.35, rand1(room.seed * 991.0 + floor(at.z)));
            let lines = 0.3 + 0.7 * step(0.35, fract(at.y * 14.0 + at.x));
            return Skin(vec3f(0.03), on * lines);
        }
        case THING_STEEL: {
            let gap = abs(fract(at.y / 0.45) - 0.5) * 0.45;
            color = vec3f(0.42, 0.43, 0.41) * (0.75 + 0.25 * ease(0.0, 0.02 + pixel, gap));
        }
        case THING_PLINTH: {
            color = vec3f(0.66, 0.63, 0.56);
        }
        case THING_GOODS: {
            color = goods_on_show(rand1(floor(at.x * 1.7) + room.seed * 51.0));
        }
        default: {
            color = vec3f(0.46, 0.43, 0.39) * (0.35 + 1.25 * indoor_concrete(room, on_face, pixel));
        }
    }
    return Skin(color, 0.0);
}

fn stains_at(room: Room, on_face: vec2f, pixel: f32) -> Mottle {
    return mottle(on_face + room.seed * 13.0, indoor_level(pixel, 8.0));
}

/// Plaster in one of a few colors, or bare concrete.
fn wall_color(room: Room, on_face: vec2f, pixel: f32) -> vec3f {
    if room.kind == BARE_ROOM || room.pane == PANE_RED {
        return vec3f(0.5, 0.45, 0.4) * (0.45 + 1.1 * indoor_concrete(room, on_face, pixel));
    }
    let warm = mix(vec3f(0.74, 0.62, 0.44), vec3f(0.6, 0.36, 0.2), step(0.6, room.a));
    let cool = mix(vec3f(0.42, 0.52, 0.48), vec3f(0.66, 0.63, 0.58), room.c);
    return mix(warm, cool, step(0.55, room.b));
}

/// Floor, walls and ceiling.
fn shell(room: Room, at: vec3f, on_face: vec2f, normal: vec3f, pixel: f32) -> Skin {
    if normal.y > 0.5 {
        return Skin(floor_color(room, at, on_face, pixel), 0.0);
    }
    let stains = stains_at(room, on_face, pixel);
    if normal.y < -0.5 {
        return ceiling(room, at, on_face, stains, pixel);
    }
    var color = wall_color(room, on_face, pixel);
    color *= (0.72 + 0.5 * stains.cloud) * (1.0 - 0.25 * ease(0.55, 0.8, stains.broad));
    if abs(normal.z) > 0.5 {
        if room.kind == LIVING_ROOM {
            color = picture_on_wall(room, at.xy, stains, color);
        } else if room.kind == KITCHEN && at.y > 0.94 && at.y < 1.5 {
            // tiles above the worktop
            let from_middle = abs(fract(at.xy / 0.15) - 0.5);
            let pale = mix(vec3f(0.7, 0.72, 0.68), vec3f(0.5, 0.55, 0.5), step(0.6, rand2(floor(at.xy / 0.15))));
            color = pale * (0.7 + 0.3 * step(max(from_middle.x, from_middle.y), 0.46));
        }
    }
    return Skin(color, 0.0);
}

/// Linoleum in offices, bare concrete, or boards.
fn floor_color(room: Room, at: vec3f, on_face: vec2f, pixel: f32) -> vec3f {
    if room.kind == OFFICE {
        return vec3f(0.13, 0.15, 0.17) * (0.7 + 0.6 * stains_at(room, on_face, pixel).middle);
    }
    if room.kind == BARE_ROOM {
        return vec3f(0.3) * (0.4 + indoor_concrete(room, on_face, pixel));
    }
    let every_other = step(0.5, fract(at.x * 3.7 + floor(at.z * 0.8) * 0.37));
    let wood = mix(vec3f(0.30, 0.17, 0.085), vec3f(0.22, 0.12, 0.06), every_other);
    return wood * (0.45 + 1.1 * boarding(on_face.yx * 1.3, room.seed, pixel));
}

fn ceiling(room: Room, at: vec3f, on_face: vec2f, stains: Mottle, pixel: f32) -> Skin {
    var color: vec3f;
    var glow = 0.0;
    if room.pane == PANE_RED {
        // burnt red paint that comes off in large patches
        let paint_left = ease(0.3, 0.72, stains.broad * 0.6 + boarding(on_face.yx, room.seed, pixel) * 0.4);
        color = vec3f(0.95, 0.5, 0.42) * mix(0.12, 1.5, paint_left) * (0.7 + 0.6 * stains.dashes);
    } else {
        color = wall_color(room, on_face, pixel) * 0.9;
    }
    if room.kind == OFFICE {
        // panels in a grid, and long lamps
        let lamp = abs(fract(vec2f(at.x / 1.5, at.z / 2.4)) - 0.5) * vec2f(1.5, 2.4);
        glow = step(lamp.x, 0.13) * step(lamp.y, 0.62);
        let from_line = min(abs(fract(at.x / 0.6) - 0.5), abs(fract(at.z / 0.6) - 0.5));
        color *= 0.75 + 0.25 * ease(0.0, 0.03 + pixel, from_line);
    }
    return Skin(color * (0.7 + 0.5 * stains.cloud), glow);
}

/// A framed picture on the wall at the back of a living room: a disc on a pale ground.
fn picture_on_wall(room: Room, at: vec2f, stains: Mottle, wall: vec3f) -> vec3f {
    let q = at - vec2f(room.size.x * (0.3 + 0.35 * room.a), 1.62);
    let half_size = vec2f(0.3 + 0.25 * room.b, 0.24 + 0.2 * room.c);
    if any(abs(q) >= half_size) {
        return wall;
    }
    if any(abs(q) >= half_size - 0.035) {
        return vec3f(0.05); // the frame
    }
    let ring = abs(length(q * vec2f(1.0, 1.3) - 0.03) - 0.12) - 0.05 * stains.broad;
    let red_or_blue = mix(vec3f(0.6, 0.1, 0.04), vec3f(0.1, 0.16, 0.22), step(0.5, room.c));
    return mix(vec3f(0.75, 0.68, 0.55), red_or_blue, ease(0.02, 0.03, ring)) * (0.7 + 0.6 * stains.cloud);
}

/// Doors of 0.6 m, painted or of wood.
fn fronts(room: Room, on_face: vec2f, pixel: f32) -> vec3f {
    var color = vec3f(0.72, 0.68, 0.6);
    if room.b >= 0.55 {
        color = vec3f(0.5, 0.28, 0.14) * (0.4 + 1.2 * boarding(on_face.yx, room.seed, pixel));
    }
    let gap = abs(fract(on_face.x / 0.6) - 0.5) * 0.6;
    return color * (0.4 + 0.6 * ease(0.0, 0.02 + pixel, gap)) * (0.8 + 0.3 * stains_at(room, on_face, pixel).cloud);
}

fn goods_on_show(pick: f32) -> vec3f {
    if pick < 0.25 {
        return vec3f(0.62, 0.16, 0.05);
    }
    if pick < 0.5 {
        return vec3f(0.05, 0.26, 0.28);
    }
    if pick < 0.75 {
        return vec3f(0.72, 0.48, 0.08);
    }
    return vec3f(0.66, 0.60, 0.50);
}

// ---- shelves

/// Boards 0.36 m apart and what stands on them. `x` runs along the shelves, `y` up.
fn shelves(room: Room, x: f32, y: f32, pixel: f32) -> vec3f {
    let row = floor(y / 0.36);
    let up = fract(y / 0.36);
    if up < 0.08 {
        return vec3f(0.2, 0.11, 0.06);
    }
    let above = (up - 0.08) * 0.36; // meters above the board
    switch room.goods {
        case BOTTLES: { return bottles(room.seed, x, row, above, pixel); }
        case POTS: { return pots(room.seed, x, row, above, pixel); }
        case CLOTH: { return folded_cloth(room.seed, x, row, above, pixel); }
        default: { return books(room.seed, x, row, up); }
    }
}

fn books(seed: f32, x: f32, row: f32, up: f32) -> vec3f {
    let h = rand2(vec2f(floor(x / 0.045), row + seed * 91.0));
    if up > 0.55 + 0.35 * h || h > 0.93 {
        return vec3f(0.035, 0.022, 0.015); // the dark above and between them
    }
    let blue_or_cream = mix(vec3f(0.12, 0.2, 0.25), vec3f(0.62, 0.52, 0.34), step(0.5, fract(h * 7.0)));
    return mix(vec3f(0.5, 0.1, 0.05), blue_or_cream, step(0.35, fract(h * 13.0))) * (0.6 + 0.5 * h);
}

/// Things in a row on a shelf: one in each place of this width.
struct OnShelf {
    x: f32,             // meters from its middle
    number: f32,
    h: f32,             // random values, 0 to 1
    k: f32,
}

fn on_shelf(seed: f32, x: f32, row: f32, width: f32) -> OnShelf {
    let number = floor(x / width);
    let h = rand2(vec2f(number * 1.7, row * 3.1 + seed * 91.0));
    return OnShelf((fract(x / width) - 0.5) * width, number, h, fract(h * 17.0));
}

/// How much light the side of something round gets.
fn roundness(x: f32, radius: f32) -> f32 {
    return sqrt(max(0.0, 1.0 - x * x / (radius * radius)));
}

fn bottles(seed: f32, x: f32, row: f32, above: f32, pixel: f32) -> vec3f {
    let o = on_shelf(seed, x, row, 0.088);
    var color = vec3f(0.115, 0.085, 0.060);
    let radius = mix(0.031, 0.0095, ease(0.15, 0.195, above));
    if o.h < 0.93 && abs(o.x) < radius && above < 0.25 + 0.04 * o.k {
        if o.k < 0.35 {
            color = vec3f(0.045, 0.13, 0.045);
        } else if o.k < 0.6 {
            color = vec3f(0.33, 0.13, 0.02);
        } else if o.k < 0.8 {
            color = vec3f(0.035, 0.022, 0.018);
        } else {
            color = vec3f(0.40, 0.46, 0.42);
        }
        if above > 0.045 && above < 0.115 { // the label
            color = mix(vec3f(0.62, 0.56, 0.42), vec3f(0.50, 0.10, 0.05), step(0.7, fract(o.h * 41.0)));
        }
        color *= 0.55 + 0.6 * roundness(o.x, radius) + 0.5 * step(abs(o.x + 0.012), 0.004);
    }
    return mix(vec3f(0.17, 0.14, 0.075), color, detail(0.088, pixel));
}

fn pots(seed: f32, x: f32, row: f32, above: f32, pixel: f32) -> vec3f {
    let o = on_shelf(seed, x, row, 0.27);
    var color = vec3f(0.42, 0.38, 0.31) * 0.62;
    let up = above / (0.10 + 0.17 * o.k);
    if o.h < 0.9 && up < 1.0 {
        let belly = sin(PI * pow(up, mix(0.6, 1.3, fract(o.h * 29.0))) * 0.88);
        let radius = (0.045 + 0.055 * fract(o.h * 41.0)) * (0.50 + 0.62 * belly);
        if abs(o.x) < radius {
            color = glaze(fract(o.h * 7.0)) * (0.45 + 0.7 * roundness(o.x, radius));
            if fract(o.h * 61.0) > 0.6 { // some are striped
                color *= mix(1.0, 0.55, step(0.5, fract(up * 4.0)));
            }
        }
    }
    return mix(vec3f(0.33, 0.27, 0.20), color, detail(0.27, pixel));
}

fn glaze(pick: f32) -> vec3f {
    if pick < 0.3 {
        return vec3f(0.66, 0.62, 0.54);
    }
    if pick < 0.48 {
        return vec3f(0.045, 0.25, 0.26);
    }
    if pick < 0.64 {
        return vec3f(0.56, 0.32, 0.06);
    }
    if pick < 0.8 {
        return vec3f(0.44, 0.15, 0.06);
    }
    return vec3f(0.045);
}

fn folded_cloth(seed: f32, x: f32, row: f32, above: f32, pixel: f32) -> vec3f {
    let o = on_shelf(seed, x, row, 0.36);
    var color = vec3f(0.115, 0.085, 0.060);
    if abs(o.x) < 0.145 && above < 0.07 + 0.22 * o.k {
        let layer = floor(above / 0.047);
        color = dye(rand2(vec2f(o.number * 3.0 + layer, row + seed * 47.0)));
        color *= 0.6 + 0.4 * ease(0.0, 0.4, fract(above / 0.047));
    }
    return mix(vec3f(0.24, 0.18, 0.13), color, detail(0.36, pixel));
}

fn dye(pick: f32) -> vec3f {
    if pick < 0.2 {
        return vec3f(0.60, 0.15, 0.05);
    }
    if pick < 0.4 {
        return vec3f(0.05, 0.20, 0.24);
    }
    if pick < 0.6 {
        return vec3f(0.62, 0.57, 0.46);
    }
    if pick < 0.8 {
        return vec3f(0.56, 0.36, 0.08);
    }
    return vec3f(0.13, 0.16, 0.10);
}
