// Things that stand about or drive around: trees, cars, buses, furniture. They are drawn into the same pictures as the city and
// share its light, fog and reflections. Every material has its own function in one of the files leaves, coachwork, vehicle,
// cabin and furniture.

// What a face is made of: the numbers of `M` in builder.rs.
const M_METAL = 6u;
const M_LEAF = 12u;
const M_BARK = 18u;
const M_PAINT = 19u;
const M_CHROME = 20u;
const M_RUBBER = 21u;
const M_CAR_GLASS = 22u;
const M_HEAD_LAMP = 23u;
const M_TAIL_LAMP = 24u;
const M_FURNITURE = 25u;
const M_WOOD = 26u;
const M_SHELL = 27u;
const M_LIT_WINDOW = 28u;
const M_POSTER = 33u;
const M_CABIN = 38u;

// The lights of a vehicle that are on.
const BRAKES = 1u;
const TURNS_LEFT = 2u;
const TURNS_RIGHT = 4u;
const LIT_INSIDE = 8u;
const PARKED = 32u; // none of the lamps

struct Thing {
    @builtin(position) pixel: vec4f,
    @location(0) ray: vec3f,            // from the camera to this point
    @location(1) model: vec3f,          // where it lies on the model
    @location(2) normal: vec4f,         // and how open to the sky the place is
    @location(3) uv: vec2f,
    @location(4) before: vec3f,         // where on the screen it was a frame ago, still to be divided by z
    @location(5) @interpolate(flat, either) what: vec2u,    // material and part
    @location(6) @interpolate(flat, either) size: vec2f,
    @location(7) @interpolate(flat, either) light: vec3f,   // light indoors from sky (-1 outdoors) and lamps, share shown
    @location(8) @interpolate(flat, either) about: vec3f,   // seed, distance from the camera, lights
}

/// Where a pixel lies on a thing, and what is known about that thing.
struct Spot {
    ray: vec3f,         // from the camera to this point
    world: vec3f,       // in the city
    model: vec3f,       // meters on the model: x to its left, y up, z ahead
    uv: vec2f,
    uv_dx: vec2f,       // how much that changes to the next pixel sideways
    uv_dy: vec2f,       // and to the next one up
    pixel: f32,         // how much of it a pixel covers
    size: vec2f,        // two numbers for the whole face, often its size in meters: every part says what it does with them
    part: u32,          // which part of a thing it is, or which sort of a material
    seed: f32,          // 0 to 1, by thing
    distance: f32,      // of the thing from the camera
    indoors: bool,
    lights: u32,        // see BRAKES and what follows
}

fn is_on(p: Spot, light: u32) -> bool {
    return (p.lights & light) != 0u;
}

@vertex
fn thing_vertex(c: Corner) -> Thing {
    let at = place_thing(c);
    let p = at.position;
    let p_before = p + frame.camera_step - c.moved.xyz;
    var out: Thing;
    out.pixel = view * vec4f(p, 1.0);
    out.ray = p;
    out.model = c.position;
    out.normal = vec4f(at.normal, c.normal.w);
    out.uv = c.uv_size.xy;
    out.before = (frame.last_view * vec4f(p_before, 1.0)).xyw;
    out.what = c.what.xy;
    out.size = c.uv_size.zw;
    out.light = c.light.xyz;
    out.about = vec3f(c.shape.y, length(c.place.xyz), c.extra.w);
    return out;
}

fn spot_at(in: Thing, uv_dx: vec2f, uv_dy: vec2f) -> Spot {
    var p: Spot;
    p.ray = in.ray;
    p.world = in.ray + frame.camera;
    p.model = in.model;
    p.uv = in.uv;
    p.uv_dx = uv_dx;
    p.uv_dy = uv_dy;
    p.pixel = length(abs(uv_dx) + abs(uv_dy)) * 0.7 + 1e-5;
    p.size = in.size;
    p.part = in.what.y;
    p.seed = in.about.x;
    p.distance = in.about.y;
    p.indoors = in.light.x >= 0.0;
    p.lights = u32(in.about.z + 0.002);
    return p;
}

/// What a point shows before its material is known.
fn bare(in: Thing) -> Surface {
    return Surface(vec3f(0.4), vec3f(0.0), normalize(in.normal.xyz), 0.8, PLAIN, in.normal.w);
}

@fragment
fn leaf_paint(in: Thing) -> MovingPaint {
    let p = spot_at(in, dpdx(in.uv) * frame.fine, dpdy(in.uv) * frame.fine);
    if dissolved(in.pixel.xy, in.light.z) {
        discard;
        return MovingPaint();
    }
    var s = bare(in);
    foliage(&s, p);
    light_indoors(&s, in.light.x, in.light.y);
    return paint(s, in.normal.w, in.pixel.xy, in.before);
}

/// Anything but leaves.
@fragment
fn thing_paint(in: Thing) -> MovingPaint {
    let p = spot_at(in, dpdx(in.uv) * frame.fine, dpdy(in.uv) * frame.fine);
    if dissolved(in.pixel.xy, in.light.z) {
        discard;
        return MovingPaint();
    }
    var s = bare(in);
    switch in.what.x {
        case M_BARK: { bark(&s, p); }
        case M_PAINT: { coachwork(&s, p); }
        case M_CHROME: { bright_metal(&s, p); }
        case M_RUBBER: { rubber(&s, p); }
        case M_CAR_GLASS: { dark_glass(&s, p); }
        case M_HEAD_LAMP: {
            if p.part < 2u {
                head_lamp(&s, p);
            } else {
                taxi_sign(&s, p);
            }
        }
        case M_TAIL_LAMP: { corner_lamp(&s, p); }
        case M_CABIN: { cabin(&s, p); }
        case M_LIT_WINDOW: { lit_window(&s, p); }
        case M_FURNITURE: { furniture(&s, p); }
        case M_WOOD: { wood(&s, p); }
        case M_SHELL: { shell(&s, p); }
        case M_POSTER: {
            s.color = poster(p.uv, p.seed * 50.0 + f32(p.part), p.pixel);
            s.roughness = 0.5;
        }
        case M_METAL: {
            s.color = vec3f(0.035, 0.036, 0.040);
            s.roughness = 0.4;
        }
        default: {}
    }
    light_indoors(&s, in.light.x, in.light.y);
    return paint(s, in.normal.w, in.pixel.xy, in.before);
}
