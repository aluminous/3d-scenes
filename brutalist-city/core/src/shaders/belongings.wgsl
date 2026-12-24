// What people carry or put on over their clothes: bags, hats, scarves, umbrellas, spectacles, phones, cups.

/// Where the left hand is on the figure at rest: bags hang from it. The right one, which holds umbrellas, phones and cups, is on
/// the other side of x = 0.
const HAND = REST[19];

/// How far the ribs of knitwear stand out around the head or the neck, 0 to 1.
fn ribs(angle: f32, count: f32) -> f32 {
    return 0.5 + 0.5 * sin(angle * count);
}

// ---- bags

/// Leather for bags: tan, dark brown or brown.
fn bag_leather(who: Person) -> vec3f {
    if who.hair < 0.5 {
        return vec3f(0.165, 0.075, 0.030);
    }
    if who.hair < 0.8 {
        return vec3f(0.040, 0.026, 0.020);
    }
    return vec3f(0.20, 0.115, 0.050);
}

/// A briefcase with a brass lock below the edge of its lid.
fn briefcase(s: ptr<function, Surface>, p: Spot, who: Person) {
    let up = p.uv.y;
    var color = bag_leather(who) * (0.80 + 0.4 * p.small.x);
    color *= 1.0 - 0.65 * line((up - 0.90) * 0.3, 0.0010, p.pixel);
    let past_lock = max(abs(p.model.z - HAND.z) - 0.018, abs(up - 0.86) * 0.3 - 0.012);
    let on_side = step(0.5, abs((*s).normal.x));
    (*s).color = mix(color, vec3f(0.50, 0.42, 0.22), inside(past_lock, p.pixel) * on_side);
    (*s).roughness = 0.36;
}

/// A paper bag from a shop: in two colors, with a disc on it, or plain.
fn shopping_bag(s: ptr<function, Surface>, p: Spot, who: Person) {
    let up = p.uv.y;
    let paper = select(yarn(who.legs + 0.43), vec3f(0.64, 0.61, 0.53), who.pattern < 0.6);
    var printed = 0.0;
    if who.pattern < 0.35 {
        printed = step(up, 0.42);
    } else if who.pattern < 0.7 {
        printed = inside(length(vec2f(p.model.z - HAND.z, (up - 0.52) * 0.37)) - 0.095, p.pixel);
    }
    (*s).color = mix(paper, yarn(who.legs), printed);
    (*s).roughness = 0.7;
}

/// A bag that hangs from the shoulder.
fn shoulder_bag(s: ptr<function, Surface>, p: Spot, who: Person) {
    var color = select(yarn(who.legs), bag_leather(who), who.pattern < 0.6);
    color *= 0.82 + 0.36 * p.small.x;
    let flap = line(p.model.y - 0.985, 0.0011, p.pixel);
    let strap = line(p.model.z + 0.025, 0.0009, p.pixel);
    (*s).color = color * (1.0 - 0.5 * flap - 0.4 * strap);
    (*s).roughness = 0.42;
}

/// A rucksack with a pocket, a lid and a pale label. Returns how far the pocket stands out, in meters.
fn rucksack(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    let x = p.model.x;
    let y = p.model.y;
    var color = yarn(who.legs * 1.7) * (0.80 + 0.3 * p.small.x);
    var height = 0.0;
    if p.model.z < -0.15 {
        let past_pocket = max(abs(x) - 0.105, abs(y - 1.13) - 0.075);
        color *= 1.0 - 0.65 * line(past_pocket, 0.0014, p.pixel);
        height = 0.004 * inside(past_pocket, p.pixel);
        color *= 1.0 - 0.6 * line(y - 1.315 + 2.4 * x * x, 0.0016, p.pixel);
        color = mix(color, vec3f(0.60, 0.58, 0.52), inside(max(abs(x) - 0.022, abs(y - 1.255) - 0.012), p.pixel));
    }
    (*s).color = color;
    (*s).roughness = 0.7;
    return height;
}

/// Bags. Returns how far their dents stand out, in meters.
fn bag(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    switch p.style {
        case 1u: {
            briefcase(s, p, who);
            return 0.0;
        }
        case 2u: {
            shopping_bag(s, p, who);
            return 0.0030 * p.large.x;
        }
        case 3u: {
            shoulder_bag(s, p, who);
            return 0.0030 * p.large.x;
        }
        default: { return rucksack(s, p, who) + 0.0025 * p.large.x; }
    }
}

// ---- hats, scarves and umbrellas

/// A woolen scarf in broad stripes, in tartan or plain. Its two ends hang down in front.
fn scarf(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    let first = yarn(who.legs + 0.21);
    let second = yarn(who.legs + 0.67);
    var along = atan2(p.model.x, p.model.z) * 0.10 + p.model.y * 0.3;
    if p.model.y < 1.44 && p.in_front && p.aside < 0.06 {
        along = p.model.y;
    }
    var color = first;
    if who.pattern < 0.45 {
        color = mix(first, second, step(0.5, fract(along / 0.075)));
    } else if who.pattern < 0.7 {
        color = patterned(first, second, vec2f(p.model.x, along), TARTAN, p);
    }
    (*s).color = color * (0.80 + 0.4 * p.small.x);
    let threads = own_noise(p.model.xy * 70.0, p).x;
    return 0.0016 * threads + 0.0030 * p.large.x;
}

/// An umbrella with eight panels: black, in one color, or in two that take turns. Below it is darker.
fn umbrella(s: ptr<function, Surface>, p: Spot, who: Person) {
    if dot((*s).normal, p.ray) > 0.0 {
        (*s).normal = -(*s).normal;
    }
    let angle = atan2(p.model.z - HAND.z - 0.01, p.model.x + HAND.x);
    let panel = i32(floor((angle / TAU + 0.5) * 8.0));
    var color = yarn(who.pattern * 4.0);
    if who.legs < 0.42 {
        color = vec3f(0.018, 0.019, 0.022);
    } else if who.legs >= 0.60 && (panel & 1) == 1 {
        color = select(yarn(who.pattern * 4.0 + 0.37), vec3f(0.64, 0.62, 0.56), who.legs < 0.8);
    }
    (*s).color = color * select(1.0, 0.55, (*s).normal.y < 0.0);
    (*s).roughness = 0.45;
    (*s).pores = 0.9;
}

/// What is put on last. Returns how far its threads stand out, in meters.
fn extra(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    switch p.style {
        case 1u: { // a flat cap of tweed
            let ground = suit_cloth(who.legs) * 1.4;
            let tweed = patterned(ground, vec3f(0.30, 0.24, 0.15), p.model.xz, TARTAN, p);
            (*s).color = tweed * (0.8 + 0.4 * p.small.x) * (1.0 - 0.4 * line(p.model.x, 0.0009, p.pixel));
            return 0.0;
        }
        case 2u: { // a knitted hat
            let rib = ribs(atan2(p.model.x, p.model.z), 62.0);
            (*s).color = yarn(who.legs) * (0.75 + 0.35 * rib);
            return 0.0016 * rib;
        }
        case 3u: { return scarf(s, p, who); }
        default: {
            umbrella(s, p, who);
            return 0.0;
        }
    }
}

/// The collar and the cuffs of a shirt that show under a sweater, or the high neck of a sweater.
fn worn_below(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    let shade = 0.92 + 0.16 * p.small.x;
    if p.style == 1u {
        let rib = ribs(atan2(p.model.x, p.model.z + 0.02), 70.0);
        (*s).color = roll_neck_yarn(who.pattern) * shade * (0.86 + 0.18 * rib);
        return 0.0008 * rib;
    }
    let edge = line(p.model.y - 1.5030 + 0.02 * p.model.z / 0.06, 0.0012, p.pixel);
    (*s).color = shirt_cloth(who.pattern) * shade * (1.0 - 0.4 * edge);
    return 0.0;
}

// ---- hard things

/// The screen of a phone: rows of something, now and then another picture.
fn phone_screen(s: ptr<function, Surface>, p: Spot, who: Person) {
    (*s).color = vec3f(0.012);
    (*s).roughness = 0.06;
    (*s).kind = GLASS;
    let to_edge = min(p.uv, 1.0 - p.uv);
    if min(to_edge.x, to_edge.y) > 0.05 {
        let picture = floor(frame.time * 0.13) + who.hair * 9.0;
        let bright = step(0.45, rand2(floor(p.uv * vec2f(3.0, 9.0)) + picture));
        (*s).glow = mix(vec3f(0.10, 0.13, 0.17), vec3f(0.50, 0.55, 0.62), bright) * 0.9;
    }
}

fn hard_thing(s: ptr<function, Surface>, p: Spot, who: Person) {
    switch p.style {
        case 1u: { // spectacles, with a dark or a golden frame
            (*s).color = select(vec3f(0.42, 0.30, 0.12), vec3f(0.020, 0.017, 0.016), who.hair < 0.6);
            (*s).roughness = 0.25;
        }
        case 2u: { // the pole and the ribs of an umbrella, with a wooden handle below the hand
            let handle = p.model.y < HAND.y - 0.01;
            (*s).color = select(vec3f(0.055, 0.055, 0.060), vec3f(0.13, 0.060, 0.025), handle);
            (*s).roughness = select(0.35, 0.4, handle);
        }
        case 3u: { phone_screen(s, p, who); }
        case 4u: { // the body of a phone
            (*s).color = vec3f(0.028, 0.029, 0.032);
            (*s).roughness = 0.22;
        }
        default: { // a paper cup, with a sleeve around it and a black lid. It lies on its side, as the arm hangs down
            let along = p.model.z - HAND.z;
            (*s).color = vec3f(0.66, 0.64, 0.59);
            if abs(along) < 0.022 {
                (*s).color = vec3f(0.20, 0.105, 0.045);
            } else if along > 0.050 {
                (*s).color = vec3f(0.030, 0.028, 0.028);
            }
            (*s).roughness = 0.55;
        }
    }
}
