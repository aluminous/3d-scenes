// Skin, faces and hair.

// Where skin shows.
const NECK_AND_ARMS = 0u;
const HANDS_AND_LEGS = 1u;
const MANS_FACE = 2u;
const BEARDED_FACE = 3u;
const WOMANS_FACE = 4u;
const EAR = 5u;

// Tags of a skull: what grows on it is painted on, unless it is under a cap.
const HAIR_GROWS = 2u;
const HAIR_THINS = 3u;

// Hair with a style of its own.
const GRAY_HAIR = 2u;
const CURLS = 3u;

/// Six colors of skin, from light to dark.
fn skin_color(who: Person) -> vec3f {
    switch i32(pow(who.skin, 1.25) * 5.99) {
        case 0: { return vec3f(0.60, 0.385, 0.285); }
        case 1: { return vec3f(0.54, 0.335, 0.235); }
        case 2: { return vec3f(0.47, 0.285, 0.185); }
        case 3: { return vec3f(0.35, 0.198, 0.122); }
        case 4: { return vec3f(0.232, 0.126, 0.078); }
        default: { return vec3f(0.142, 0.077, 0.051); }
    }
}

/// Seven colors of hair. With dark skin go the first three.
fn hair_color(who: Person) -> vec3f {
    switch min(i32(who.hair * 6.99), select(6, 2, who.skin > 0.62)) {
        case 0: { return vec3f(0.014, 0.012, 0.011); }      // black
        case 1: { return vec3f(0.030, 0.019, 0.013); }
        case 2: { return vec3f(0.062, 0.036, 0.020); }      // dark brown
        case 3: { return vec3f(0.105, 0.058, 0.030); }      // brown
        case 4: { return vec3f(0.17, 0.062, 0.026); }       // red
        case 5: { return vec3f(0.30, 0.20, 0.095); }        // dark blond
        default: { return vec3f(0.44, 0.33, 0.18); }        // blond
    }
}

// ---- faces. The eyes of a figure at rest are 1.644 m above the ground, its mouth 1.579 m

struct Face {
    is_woman: bool,
    front: f32,         // 1 on the front of the head, fading to 0 towards the ears
    hairs: f32,         // noise as fine as single hairs
    bare: vec3f,        // the skin before anything grows or is painted on it
}

/// How much of another tone there is in a soft round patch.
fn blush(p: Spot, middle: vec2f, size: vec2f) -> f32 {
    let off = (vec2f(p.aside, p.model.y) - middle) / size;
    return exp(-dot(off, off));
}

/// A beard, or on men without one the shadow of it.
fn beard(s: ptr<function, Surface>, p: Spot, who: Person, f: Face) {
    let y = p.model.y;
    let cheek = y + 0.012 * ease(0.03, 0.07, p.aside) - 0.030 * ease(0.045, 0.070, p.aside);
    let jaw = ease(1.607, 1.588, cheek) * ease(-0.012, 0.012, p.model.z) * ease(1.520, 1.552, y + 0.02 * f.hairs);
    let mustache = inside(abs(y - 1.5935) - 0.0065, p.pixel) * inside(p.aside - 0.030, p.pixel) * f.front;
    let grown = max(jaw, mustache);
    if p.style == BEARDED_FACE {
        let color = hair_color(who) * (0.55 + 0.9 * f.hairs);
        (*s).color = mix((*s).color, color, grown * (0.72 + 0.28 * f.hairs));
    } else {
        (*s).color *= mix(vec3f(1.0), vec3f(0.80, 0.82, 0.86), grown * (0.25 + 0.45 * who.pattern));
    }
}

/// Lips and the line between them. One woman in three wears lipstick.
fn mouth(s: ptr<function, Surface>, p: Spot, who: Person, f: Face) {
    let u = p.aside / 0.0235;
    let y = p.model.y - 1.5790;
    let arch = 1.0 - u * u;
    let upper = 0.0056 * arch - 0.0015 * exp(-p.aside * p.aside / 1.8e-5);
    let lower = 0.0076 * arch;
    var lips = 0.0;
    if u < 1.05 {
        lips = inside(max(y - upper, -lower - y), p.pixel) * f.front;
    }
    var color = f.bare * vec3f(0.98, 0.62, 0.60);
    if f.is_woman && who.pattern < 0.34 {
        color = mix(vec3f(0.40, 0.045, 0.045), vec3f(0.46, 0.12, 0.12), who.top);
    }
    (*s).color = mix((*s).color, color, lips * select(0.62, 0.9, f.is_woman));
    (*s).roughness = mix((*s).roughness, 0.34, lips);
    (*s).color *= 1.0 - 0.66 * line(y - 0.0010 * sin(u * 3.0), 0.00065, p.pixel) * step(u, 1.06) * f.front;
}

fn eyebrows(s: ptr<function, Surface>, p: Spot, who: Person, f: Face) {
    let u = (p.aside - 0.0125) / 0.0335; // from 0 to 1, outward
    let y = p.model.y - (1.6598 + 0.0042 * sin(saturate(u) * 2.3) - 0.0010 * u);
    let thick = mix(0.0031, 0.0012, saturate(u)) * select(1.25, 0.80, f.is_woman);
    let brow = inside(abs(y) - thick, p.pixel) * inside(-u * 0.0335, p.pixel) * inside((u - 1.0) * 0.0335, p.pixel);
    (*s).color = mix((*s).color, hair_color(who) * 0.75, brow * f.front * (0.70 + 0.3 * f.hairs));
}

fn iris_color(who: Person) -> vec3f {
    if who.skin > 0.55 {
        return vec3f(0.055, 0.026, 0.014);
    }
    return select(vec3f(0.075, 0.050, 0.022), vec3f(0.060, 0.110, 0.130), who.hair < 0.45);
}

/// Eyes that wander to and fro with the clock of their owner, follow the turn of the head, and blink now and then.
fn eyes(s: ptr<function, Surface>, p: Spot, who: Person, f: Face) {
    let u = (p.aside - 0.0320) / 0.0143; // from -1 to 1 across an eye
    let y = p.model.y - 1.6440;
    let gaze = 0.0021 * sin(floor(p.clock * 7.0 + who.skin * 9.0) * 4.7) + 0.0016 * p.look;
    let blink = pow(max(0.0, sin(frame.time * (1.1 + who.hair) + who.skin * 40.0)), 120.0);
    let lower_lid = -0.0036 * (1.0 - u * u);
    let upper_lid = mix(0.0050 * (1.0 - u * u * u * u * 0.6 - u * u * 0.4), lower_lid, blink);
    var open = 0.0;
    if abs(u) < 1.0 {
        open = inside(max(y - upper_lid, lower_lid - y), p.pixel) * f.front;
    }
    let from_iris = length(vec2f(p.model.x - sign(p.model.x) * 0.0320 - gaze, y - 0.0006));
    var color = vec3f(0.47, 0.445, 0.42);
    color *= (1.0 - 0.55 * ease(-0.001, 0.0050, y)) * (1.0 - 0.25 * ease(0.6, 1.0, abs(u))); // in the shadow of the lid
    color = mix(color, iris_color(who), inside(from_iris - 0.0058, p.pixel));
    color = mix(color, vec3f(0.008), inside(from_iris - 0.0025, p.pixel));
    (*s).color = mix((*s).color, color, open);
    (*s).roughness = mix((*s).roughness, 0.10, open);

    let lashes = line(y - upper_lid, select(0.0007, 0.0011, f.is_woman), p.pixel) * step(abs(u), 1.06) * f.front;
    (*s).color *= 1.0 - select(0.62, 0.86, f.is_woman) * lashes;
    let crease = line(y - 0.0092 + 0.0030 * u * u, 0.0008, p.pixel) * step(abs(u), 0.95) * f.front;
    (*s).color *= 1.0 - 0.24 * crease;
}

/// How far above the edge of the hair a point lies, in units of the width over which it gets thicker. The edge runs from the brow
/// over the temples down behind the ears.
fn above_hairline(p: Spot, is_woman: bool) -> f32 {
    let thins = p.tag == HAIR_THINS;
    let angle = atan2(p.aside, p.model.z); // 0 in front
    var edge = mix(select(select(1.706, 1.701, is_woman), 1.712, thins), 1.655, ease(0.55, 1.05, angle));
    edge = mix(edge, select(1.628, 1.60, is_woman), ease(1.05, 1.40, angle));
    edge = mix(edge, select(1.565, 1.60, thins), ease(1.75, 2.3, angle));
    return (p.model.y - edge) / 0.016;
}

fn face(s: ptr<function, Surface>, p: Spot, who: Person) {
    let is_woman = p.style == WOMANS_FACE;
    let front = ease(0.0, 0.05, p.model.z);
    // shadows around the eyes, warm cheeks, and a warm tip of the nose
    let sockets = 0.50 * blush(p, vec2f(0.0320, 1.6455), vec2f(0.021, 0.0125)) * front;
    let cheeks = select(0.42, 0.62, is_woman) * blush(p, vec2f(0.0440, 1.6090), vec2f(0.020, 0.016)) * front;
    let nose = 0.5 * blush(p, vec2f(0.0, 1.6125), vec2f(0.013, 0.012)) * front;
    (*s).color *= mix(vec3f(1.0), vec3f(0.74, 0.62, 0.60), sockets);
    (*s).color *= mix(vec3f(1.0), vec3f(1.10, 0.80, 0.76), cheeks);
    (*s).color *= mix(vec3f(1.0), vec3f(1.06, 0.82, 0.78), nose);

    let f = Face(is_woman, front, own_noise(p.model.xy * 420.0, p).x, (*s).color);
    if !is_woman {
        beard(s, p, who, f);
    }
    mouth(s, p, who, f);
    let nostril = length(vec2f(p.aside - 0.0056, (p.model.y - 1.6050) * 1.5)) - 0.0026;
    (*s).color *= 1.0 - 0.72 * inside(nostril, p.pixel) * step(0.075, p.model.z);
    eyebrows(s, p, who, f);
    eyes(s, p, who, f);
    if p.tag >= HAIR_GROWS {
        let ragged = own_noise(vec2f(atan2(p.model.x, p.model.z) * 60.0, p.model.y * 90.0), p).x - 0.5;
        let grown = ease(-1.1, 0.5, above_hairline(p, is_woman) + ragged * 1.3);
        let color = hair_color(who) * select(1.0, 6.0, p.tag == HAIR_THINS) * (0.6 + 0.7 * f.hairs);
        (*s).color = mix((*s).color, color, grown * 0.88);
    }
}

/// Skin anywhere. Bare legs are part of this, and so are the thin stockings that some wear on them.
fn skin(s: ptr<function, Surface>, p: Spot, who: Person) {
    (*s).color = skin_color(who) * (0.93 + 0.14 * p.small.x);
    (*s).roughness = 0.50;
    switch p.style {
        case MANS_FACE, BEARDED_FACE, WOMANS_FACE: { face(s, p, who); }
        case EAR: {
            let hollow = inside(length(vec2f(p.model.z + 0.012, (p.model.y - 1.637) * 0.62)) - 0.0065, p.pixel);
            (*s).color *= mix(vec3f(1.02, 0.84, 0.80), vec3f(0.62, 0.40, 0.36), hollow * 0.6);
        }
        case HANDS_AND_LEGS: {
            let on_leg = p.aside < 0.3 && p.model.y < 0.95;
            if !on_leg {
                (*s).color *= mix(vec3f(1.0), vec3f(1.05, 0.86, 0.82), 0.5 * p.small.y);
            } else if who.legs < 0.40 {
                (*s).color = select(vec3f(0.16, 0.09, 0.065), vec3f(0.020, 0.020, 0.023), who.legs < 0.24);
                (*s).roughness = 0.6;
            } else {
                (*s).color *= 1.0 - 0.10 * bump(p.model.y - 0.50, 0.045); // the knee
            }
        }
        default: {}
    }
}

// ---- hair

/// Hair, in strands or in curls. Returns how far these stand out, in meters.
fn hair(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    var color = hair_color(who);
    if p.style == GRAY_HAIR {
        color = mix(vec3f(0.26), vec3f(0.52), who.hair) * vec3f(1.0, 0.985, 0.95);
    }
    let y = p.model.y;
    let angle = atan2(p.model.x, -p.model.z - 0.01);
    if p.style == CURLS {
        let large = own_noise(vec2f(angle * 14.0, y * 110.0), p);
        let small = own_noise(vec2f(angle * 26.0 + 3.0, y * 200.0), p);
        (*s).color = color * (0.45 + 0.75 * large.x + 0.3 * small.x);
        (*s).roughness = 0.72;
        return (large.y * 0.0040 + small.y * 0.0018) * fine(0.012, p.pixel);
    }
    let strands = own_noise(vec2f(angle * 34.0, y * 16.0), p);
    let single = own_noise(vec2f(angle * 120.0, y * 30.0), p);
    (*s).color = color * (0.55 + 0.60 * strands.x + 0.35 * (single.x - 0.5) * fine(0.004, p.pixel) + 0.2);
    (*s).roughness = 0.52;
    return (strands.y * 0.0022 + single.y * 0.0006) * fine(0.01, p.pixel);
}
