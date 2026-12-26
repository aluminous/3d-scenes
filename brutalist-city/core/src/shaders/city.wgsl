// Every wall, floor, road, window and room of the city. Here are the numbers that the builder writes into the corners of its
// faces, and here the material is picked. Where to look for one:
//   concrete.wgsl  boards, ridges, joints, holes         stains.wgsl    soot, rust, lime, cracks, moss, lichen
//   skyline.wgsl   towers far away                       paving.wgsl    slabs, setts, curbs
//   road.wgsl      lanes, marks, repairs, covers         ground.wgsl    lawn, beds, grilles, gravel, water
//   window.wgsl    frames, glass, curtains, lamplight    rooms.wgsl     furniture and what it is made of
//   hall.wgsl      floors of the great halls             fittings.wgsl  metal, wood, panels, signs, lamps
//   graphic.wgsl   posters and inks                      place.wgsl     what all of them share
//   fallen.wgsl    petals and leaves on the ground

// Materials, `M` in builder.rs. The numbers that are missing belong to things and people.
const M_CAST = 0u;          // concrete from smooth molds
const M_BOARD = 1u;         // from upright boards
const M_BOARDH = 2u;        // from level ones
const M_RIB = 3u;           // with ridges
const M_SOFFIT = 4u;        // seen from below
const M_GLASS = 5u;
const M_METAL = 6u;
const M_ASPHALT = 7u;
const M_WATER = 8u;
const M_LAMP = 9u;
const M_SOIL = 10u;
const M_PEBBLE = 11u;
const M_GLOW = 13u;
const M_FAR = 14u;
const M_SIGN = 15u;
const M_PAVE = 16u;
const M_BEACON = 17u;
const M_WOOD = 26u;
const M_COLOR = 30u;
const M_CARPET = 31u;
const M_FLOOR = 32u;
const M_POSTER = 33u;
const M_WORDS = 34u;
const M_LAWN = 35u;
const M_DOWNLIGHT = 36u;

// Flags of a face, `flag` in builder.rs.
const FLAG_SOLID_SIDES = 1u;    // no joints at the sides
const FLAG_GRILLE = 2u;         // on soil: an iron grille lies over it
const FLAG_SILL = 4u;           // below a sill
const FLAG_SHELTER = 8u;        // below an overhang
const FLAG_STAGGER = 16u;       // panels laid like bricks
const FLAG_ROUND = 32u;         // runs around a curve
const FLAG_INSIDE = 64u;        // indoors
const FLAG_SPILL = 128u;        // a reveal that catches the light of its own window

// Kinds of windows by who is behind them, `pane` in builder.rs.
const PANE_FLAT = 0u;
const PANE_RED = 1u;            // flats with burnt red ceilings
const PANE_OFFICE = 2u;
const PANE_DARK = 3u;           // nobody is ever in
const PANE_SHOP = 4u;
const PANE_CAFE = 5u;

/// A corner of a face, `Vertex` in builder.rs, and the stretch of the city that it belongs to.
struct Built {
    @location(0) position: vec3f,
    @location(1) normal: vec4f,         // and how open to the sky
    @location(2) uv_size: vec4f,        // place on the face, then the size of the face
    @location(3) what: vec4u,           // material, seed, run, tone
    @location(4) more: vec4u,           // hang, flags, light from the sky, light from lamps
    @location(5) offset_fade: vec4f,    // from the camera to the stretch, then how much of it has appeared
    @location(6) chunk_z: f32,          // where the stretch begins along the city
}

struct Corner {
    @invariant @builtin(position) clip: vec4f,
    @location(0) ray: vec3f,            // from the camera
    @location(1) normal: vec4f,
    @location(2) uv: vec2f,
    @location(3) water: vec2f,          // see `run` and `hang` in place.wgsl
    @location(4) light: vec2f,          // indoors, square roots of what comes from the sky and from lamps
    @location(5) @interpolate(flat, either) size: vec2f,
    @location(6) @interpolate(flat, either) about: vec4f,   // seed, tone, how much has appeared, place of the camera in the city
    @location(7) @interpolate(flat, either) kinds: vec3u,   // material, flags, kind of window
}

/// The kind of window: on glass its own, on a reveal that of the window beside it.
fn pane_at(built: Built) -> u32 {
    if built.what.x != M_GLASS {
        return built.more.z / 42u;
    }
    return min(built.what.z / 42u, PANE_CAFE);
}

@vertex
fn city_vertex(built: Built) -> Corner {
    let material = built.what.x;
    let flags = built.more.y;
    let run = f32(built.what.z);
    let hang = f32(built.more.x);

    var corner: Corner;
    // the same as in city_depth.wgsl, to the last bit
    corner.clip = view * vec4f(built.position + built.offset_fade.xyz, 1.0);
    corner.ray = built.position + built.offset_fade.xyz;
    corner.normal = built.normal;
    corner.uv = built.uv_size.xy;
    corner.size = built.uv_size.zw;
    if (flags & FLAG_INSIDE) != 0u && material != M_GLASS {
        corner.water = vec2f(run, hang) * 0.02;
    } else {
        corner.water = vec2f(run * 0.2, select(hang * 0.125, 40.0, hang > 254.5));
    }
    corner.light = vec2f(built.more.zw) / 255.0;
    // seen from the stretch, so that z does not come round between two corners
    let camera_z = built.chunk_z - built.offset_fade.z;
    corner.about = vec4f(f32(built.what.y), f32(built.what.w) / 255.0, built.offset_fade.w, camera_z);
    corner.kinds = vec3u(material, flags, pane_at(built));
    return corner;
}

/// Has to be called where every pixel passes, as it looks at the next ones.
fn place_at(corner: Corner) -> Place {
    // to the next pixel of the finished picture. Those of the ray stay exact however far down the avenue it is
    let ray_dx = dpdx(corner.ray) * frame.fine;
    let ray_dy = dpdy(corner.ray) * frame.fine;
    let uv_dx = dpdx(corner.uv) * frame.fine;
    let uv_dy = dpdy(corner.uv) * frame.fine;

    var p: Place;
    p.world = corner.ray + vec3f(frame.camera.xy, corner.about.w);
    p.ray = corner.ray;
    p.normal = normalize(corner.normal.xyz);
    if abs(p.normal.y) < 0.94 {
        p.right = normalize(cross(vec3f(0.0, 1.0, 0.0), p.normal));
        p.up = cross(p.normal, p.right);
    } else {
        p.right = vec3f(1.0, 0.0, 0.0);
        p.up = vec3f(0.0, 0.0, 1.0);
    }
    p.uv = corner.uv;
    p.uv_dx = uv_dx;
    p.uv_dy = uv_dy;
    p.size = corner.size;
    p.seed = corner.about.x;
    p.tone = corner.about.y;
    p.flags = corner.kinds.y;
    p.pane = corner.kinds.z;
    p.open = corner.normal.w;
    p.run = corner.water.x;
    p.hang = corner.water.y;

    if abs(p.normal.y) >= 0.7 {
        p.at = p.world.xz;
        p.at_dx = ray_dx.xz;
        p.at_dy = ray_dy.xz;
    } else if has(p, FLAG_ROUND) {
        p.at = vec2f(p.uv.x + p.seed * 3.1, p.world.y);
        p.at_dx = vec2f(uv_dx.x, ray_dx.y);
        p.at_dy = vec2f(uv_dy.x, ray_dy.y);
    } else {
        // walls that stand one behind the other are shifted, so that they never show the same stains
        p.at = vec2f(dot(p.world, p.right) + dot(p.world, p.normal) * 3.7, p.world.y);
        p.at_dx = vec2f(dot(ray_dx, p.right), ray_dx.y);
        p.at_dy = vec2f(dot(ray_dy, p.right), ray_dy.y);
    }
    p.footprint = vec2f(length(vec2f(p.at_dx.x, p.at_dy.x)), length(vec2f(p.at_dx.y, p.at_dy.y))) + 1e-4;
    p.pixel = max(p.footprint.x, p.footprint.y);
    return p;
}

// Several shaders paint the city, each for a few materials: some cards take their time for all that a shader could do, whatever
// it does for a pixel, and every card has to keep room for it.

/// The ground outdoors.
fn ground(material: u32, p: Place) -> Surface {
    var s: Surface;
    var fallen_there = 1.0;
    switch material {
        case M_ASPHALT: {
            s = asphalt(p);
            fallen_there = 0.4; // wheels blow the rest away
        }
        case M_WATER: { s = water(p); }
        case M_SOIL: { s = soil(p); }
        case M_PEBBLE: { s = gravel(p); }
        case M_LAWN: { s = lawn(p); }
        default: { s = paving(p); }
    }
    fallen_on(&s, p, fallen_there);
    return s;
}

/// Everything but concrete, glass and the ground outdoors.
fn fitting(material: u32, p: Place) -> Surface {
    switch material {
        case M_METAL: { return metal(p); }
        case M_LAMP: { return lamp_glass(p); }
        case M_GLOW: { return glowing_slats(p); }
        case M_FAR: { return skyline(p); }
        case M_SIGN: { return stenciled_number(p); }
        case M_BEACON: { return beacon(p); }
        case M_WOOD: { return wooden_boards(p); }
        case M_COLOR: { return lining(p); }
        case M_CARPET: { return carpet(p); }
        case M_FLOOR: { return hall_floor(p); }
        case M_POSTER: { return framed_poster(p); }
        case M_WORDS: { return lettering(p); }
        case M_DOWNLIGHT: { return downlight(p); }
        default: { return plain_surface(vec3f(0.4)); }
    }
}

/// Adds the light indoors and that of windows nearby, and writes it all down.
fn painted(corner: Corner, material: u32, p: Place, surface: Surface) -> Paint {
    var s = surface;
    if has(p, FLAG_SPILL) && material < M_GLASS {
        // the light of the window next to it, if somebody is in
        let seed = p.seed / 256.0;
        let tint = lamp_color(p.pane, rand1(room_seed(seed, 0.0) * 91.0));
        s.glow += s.color * tint * lamp_on(seed, 0.0, p.pane) * corner.light.y * frame.window_glow * 0.62;
    }
    if has(p, FLAG_INSIDE) && material != M_GLASS {
        let lamps = corner.light.y * corner.light.y * 1.55 + downlights(p);
        s.glow += s.color * frame.lamp_indoors * lamps;
        s.kind = INDOORS + min(0.97, corner.light.x * corner.light.x);
    }

    let normal = normalize(p.normal - p.right * s.slope.x - p.up * s.slope.y);
    return Paint(
        vec4f(sqrt(saturate(s.color)), saturate(s.pores * p.open)),
        vec4f(fold(normal), s.roughness, s.kind),
        vec4f(s.glow, saturate(s.pores)),
    );
}

@fragment
fn paint_concrete(corner: Corner) -> Paint {
    let p = place_at(corner);
    return painted(corner, corner.kinds.x, p, concrete(corner.kinds.x, p));
}

@fragment
fn paint_window(corner: Corner) -> Paint {
    let p = place_at(corner);
    return painted(corner, M_GLASS, p, window(p));
}

@fragment
fn paint_ground(corner: Corner) -> Paint {
    let p = place_at(corner);
    return painted(corner, corner.kinds.x, p, ground(corner.kinds.x, p));
}

@fragment
fn paint_fitting(corner: Corner) -> Paint {
    let p = place_at(corner);
    return painted(corner, corner.kinds.x, p, fitting(corner.kinds.x, p));
}

// The same for stretches that are still appearing. Those above leave out no pixel, so that a card can skip what is hidden. One
// shader for all materials would do here, as speed does not matter for a second or two, but it grew to more than twice the size
// of any other, and the first real phone did not get past making the shaders.

/// Whether this pixel is still left out.
fn not_yet(corner: Corner) -> bool {
    let fade = corner.about.z;
    return fade < 1.0 && dither(corner.clip.xy, wrap(frame.number, 8.0)) >= fade;
}

@fragment
fn appearing_concrete(corner: Corner) -> Paint {
    let p = place_at(corner);
    if not_yet(corner) {
        discard;
        return Paint();
    }
    return painted(corner, corner.kinds.x, p, concrete(corner.kinds.x, p));
}

@fragment
fn appearing_window(corner: Corner) -> Paint {
    let p = place_at(corner);
    if not_yet(corner) {
        discard;
        return Paint();
    }
    return painted(corner, M_GLASS, p, window(p));
}

@fragment
fn appearing_ground(corner: Corner) -> Paint {
    let p = place_at(corner);
    if not_yet(corner) {
        discard;
        return Paint();
    }
    return painted(corner, corner.kinds.x, p, ground(corner.kinds.x, p));
}

@fragment
fn appearing_fitting(corner: Corner) -> Paint {
    let p = place_at(corner);
    if not_yet(corner) {
        discard;
        return Paint();
    }
    return painted(corner, corner.kinds.x, p, fitting(corner.kinds.x, p));
}
