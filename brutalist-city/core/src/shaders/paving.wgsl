// Pavements: slabs in four patterns with bands of small setts, granite curbs, and studded slabs where the curb is let down.
// On all of them `p.uv` is in meters from the middle of the street, and along it.

// On a pavement the tone, 0 to 255, says which part of it this is. Whatever lies above these two is slabs.
const TONE_STUDS = 0.5;
const TONE_CURB = 1.5;

// The pattern follows from the seed.
const SLABS = 0;            // 1.5 by 0.75 m, laid like bricks
const LARGE_SLABS = 1;      // 2.4 by 1.2 m, each row moved by another step
const SQUARES = 2;          // 4.8 m, cast in place
const STRIPS = 3;           // 1.6 by 0.4 m, in changing colors

fn paving(p: Place) -> Surface {
    let tone = p.tone * 255.0;
    if tone < TONE_STUDS {
        return studded_slabs(p);
    }
    if tone < TONE_CURB {
        return curb(p);
    }
    return slabs(p);
}

/// One slab or sett.
struct Slab {
    pattern: i32,
    sett: bool,         // a small one, in a band
    at: vec2f,          // meters from its corner
    size: vec2f,
    a: vec4f,           // random values
    b: vec4f,
}

/// Bands of setts run along the street next to the curb, and across it where they please.
fn slab_at(at: vec2f, seed: f32) -> Slab {
    let pattern = i32(wrap(seed, 4.0));
    let x = abs(at.x);
    let stretch = floor(at.y / 9.6);
    let h = random(vec2f(stretch * 3.0 + 11.0, f32(pattern) * 7.0 + 2.0));
    let y = at.y - stretch * 9.6 - 0.6 - h.y * 7.0;
    var along = false;
    var across = false;
    switch pattern {
        case SLABS: { across = h.x < 0.55 && y > 0.0 && y < 0.6; }
        case LARGE_SLABS: { across = h.x < 0.4 && y > 0.0 && y < 0.3; }
        default: {}
    }
    if pattern == SLABS || pattern == LARGE_SLABS {
        along = (x > 9.0 && x < 9.5) || (x > 17.0 && x < 17.3);
    } else if pattern == STRIPS {
        along = x > 13.2 && x < 13.6;
    }

    var q = at;
    var size: vec2f;
    if along {
        size = vec2f(0.1, 0.2);
        q.y += wrap(floor(at.x / size.x), 2.0) * 0.1;
    } else if across {
        size = vec2f(0.2, 0.1);
        q.x += wrap(floor(at.y / size.y), 2.0) * 0.1;
    } else {
        switch pattern {
            case SLABS: {
                size = vec2f(1.5, 0.75);
                q.x += wrap(floor(at.y / size.y), 2.0) * 0.75;
            }
            case LARGE_SLABS: {
                size = vec2f(2.4, 1.2);
                q.x += floor(random(vec2f(floor(at.y / size.y), 3.0)).x * 4.0) * 0.6;
            }
            case SQUARES: {
                size = vec2f(4.8);
            }
            default: {
                size = vec2f(1.6, 0.4);
                q.x += floor(random(vec2f(floor(at.y / size.y), 5.0)).x * 8.0) * 0.2;
            }
        }
    }
    let sett = along || across;
    let id = floor(q / size);
    return Slab(pattern, sett, q - id * size, size, random(id + select(0.0, 200.0, sett)), random(id + vec2f(31.0, 177.0)));
}

fn slab_color(slab: Slab, at: vec2f, f: Fields) -> vec3f {
    if slab.sett {
        return vec3f(0.175, 0.150, 0.135);
    }
    if slab.pattern == SQUARES {
        return vec3f(0.370, 0.355, 0.325);
    }
    if slab.pattern == STRIPS {
        return select(vec3f(0.400, 0.300, 0.235), vec3f(0.365, 0.335, 0.290), rand1(floor(at.y / 9.6) * 0.37 + 0.2) >= 0.45);
    }
    return mix(vec3f(0.375, 0.366, 0.345), vec3f(0.430, 0.380, 0.315), ease(0.3, 0.7, f.wide.y));
}

fn slabs(p: Place) -> Surface {
    let at = p.uv;
    let slab = slab_at(at, p.seed);
    let sett = select(0.0, 1.0, slab.sett);
    let small = patchwork(at, 3.0, p.pixel);
    let middle = noise(at / 6.0 + (small.xy - 0.5) * 0.22);
    let wide = looping_noise(at / 24.0 + (middle.xy - 0.5) * 0.28, 128.0);
    let places = shuffle(p.at, wide, middle, small, 5.0);
    let f = Fields(wide, middle, small, dirt_at(p, places, 0.2, 0.4), places);
    var sand = vec4f(0.5, 0.5, 0.535, 0.0);
    if p.pixel < 0.4 {
        sand = mix(shuffled(cast_face, 3.0, p, places), sand, ease(0.2, 0.4, p.pixel));
    }
    let shown = detail(min(slab.size.x, slab.size.y), p.pixel);

    var s = plain_surface(slab_color(slab, at, f));
    s.color *= 1.0 + (slab.a.x - 0.5) * mix(0.24, 0.60, sett) * shown;
    s.color *= 1.0 + (slab.a.y - 0.5) * vec3f(0.10, 0.0, -0.10) * shown;
    let replaced = step(0.955, slab.b.x) * (1.0 - sett); // now and then a new one, lighter or darker
    s.color *= mix(1.0, select(0.78, 1.22, slab.b.y < 0.5), replaced * shown);
    s.color *= (0.80 + 0.40 * wide.x) * (0.86 + 0.28 * middle.x) * (0.88 + 0.24 * small.x) * (0.45 + 1.02 * sand.b);
    if p.pixel < 0.035 {
        worn_stones(&s, p, slab, places);
    }
    s.slope += (sand.xy - 0.5) * 0.9 + (slab.a.zw - 0.5) * 0.045 * shown * (1.0 - 0.4 * sett);
    s.pores *= 1.0 - 0.5 * sand.a;
    slab_joints(&s, p, slab, f);
    if p.pixel < 0.05 && slab.b.z > 0.985 && !slab.sett {
        cracked_slab(&s, p, slab, f);
    }

    // spills, what feet carry along, chewing gum
    let spilled = (wide.z - 0.5) * 1.1 + (middle.z - 0.5) * 1.0 + (small.z - 0.5) * 0.8;
    s.color *= 1.0 - 0.24 * ease(-0.05, 0.95, spilled + (f.dirt.cloud - 0.5) + (f.dirt.spots - 0.05) * 0.5);
    s.color *= 1.0 + 0.14 * ease(0.1, 0.6, (middle.y - 0.5) * 1.4 + (f.dirt.cloud - 0.5) * 0.6);
    let gum = ease(0.4, 0.9, f.dirt.spots) * step(0.80, small.y) * 0.25 * detail(0.05, p.pixel);
    s.color = mix(s.color, select(vec3f(0.10), vec3f(0.45, 0.45, 0.43), slab.a.w >= 0.5), gum);
    if frame.snow > 0.01 {
        // open pores tell the snow where it has been trodden away
        s.pores = mix(s.pores, 0.47, frame.snow * trodden(at) * saturate(0.2 + 1.2 * f.dirt.cloud));
    }
    s.roughness = 0.80 - 0.10 * sand.b + 0.05 * sett;
    s.kind = GROUND;
    return s;
}

/// Worn faces show the stones in them.
fn worn_stones(s: ptr<function, Surface>, p: Place, slab: Slab, places: Shuffle) {
    var much = 0.25;
    if slab.sett {
        much = 0.8;
    } else if slab.pattern == SQUARES {
        much = 0.75;
    }
    much *= detail(0.04, p.pixel);
    let stones = textureSampleGrad(stone, grain, p.uv / 0.4 + places.first, p.at_dx / 0.4, p.at_dy / 0.4);
    (*s).color *= mix(1.0, 0.66 + 0.66 * stones.b, much);
    (*s).slope += (stones.xy - 0.5) * 1.3 * much;
}

/// Joints filled with dirt or with green, rounded edges, and here and there a chipped corner.
fn slab_joints(s: ptr<function, Surface>, p: Place, slab: Slab, f: Fields) {
    let cloud = f.dirt.cloud - 0.5;
    let edge = min(slab.at, slab.size - slab.at);
    let chip = length(max(0.10 * slab.b.z * slab.b.z * slab.b.z - edge, vec2f(0.0)));
    let away = min(edge.x, edge.y) - chip * step(0.6, slab.b.w) * 0.8;
    let half_width = select(0.0055, 0.008, slab.sett);
    var joint = 1.0 - ease(half_width + cloud * 0.004 - p.pixel * 0.4, half_width + p.pixel * 0.9, away);
    joint *= min(1.0, half_width * 2.8 / p.pixel);
    let rounded = (1.0 - ease(half_width, half_width + 0.02 + p.pixel, away)) * saturate(0.05 / p.pixel);
    (*s).slope -= off_nearest_edge(slab.at, slab.size, edge) * rounded * select(0.35, 0.9, slab.sett);

    let green = 0.35 * ease(0.50, 0.74, f.middle.w * 0.6 + f.wide.w * 0.4 + (f.small.y - 0.5) * 0.5);
    let filling = mix(vec3f(0.050, 0.044, 0.036), vec3f(0.060, 0.080, 0.028) * (0.6 + f.dirt.cloud), green);
    (*s).color = mix((*s).color, filling, joint * 0.9);
    (*s).pores *= 1.0 - 0.5 * joint;

    // moss creeps out of the joint in crumbs, thick in some places and missing in others
    let creeps = green * 0.75 - away / 0.032 + (f.small.w - 0.5) * 2.2 + cloud * 1.4;
    if p.pixel < 0.048 && green > 0.02 && creeps > -0.75 {
        let n = fading_noise(p.uv / 0.03, 0.03, p.pixel);
        let crumbs = n.x * 0.55 + fading_noise(p.uv.yx / 0.012, 0.012, p.pixel).y * 0.45;
        let much = ease(0.0, 0.30, creeps + (crumbs - 0.5) * 1.5) * detail(0.06, p.pixel);
        let color = mix(vec3f(0.030, 0.033, 0.018), vec3f(0.088, 0.092, 0.040), crumbs) * (0.7 + 0.6 * f.dirt.cloud);
        (*s).color = mix((*s).color, color, much * 0.9);
        (*s).slope += (n.zw - 0.5) * 0.7 * much;
    }
}

/// One slab in seventy is broken in two.
fn cracked_slab(s: ptr<function, Surface>, p: Place, slab: Slab, f: Fields) {
    let turn = slab.a.z * 3.14;
    let across = vec2f(cos(turn), sin(turn));
    let through = slab.size * (0.3 + 0.4 * slab.a.xy);
    let beside = dot(slab.at - through, across) + (f.small.z - 0.5) * 0.22 + (f.dirt.cloud - 0.5) * 0.05;
    (*s).color *= 1.0 - 0.75 * line(abs(beside), 0.004, p.pixel);
    (*s).slope += across * sign(beside) * 0.03;
}

/// Granite, 0.914 m to a stone.
fn curb(p: Place) -> Surface {
    let at = p.uv;
    let long = 0.9142857;
    let i = floor(at.y / long);
    let y = at.y - i * long;
    let h = random(vec2f(i, p.seed + 5.0));
    let crystals = fading_noise(at / 0.0075, 0.0075, p.pixel);
    let dark_crystals = fading_noise(mat2x2f(0.6, -0.8, 0.8, 0.6) * at / 0.0125 + 3.0, 0.0125, p.pixel);
    let broad = noise(vec2f(at.y / 1.9, at.x * 0.7 + p.seed));
    let mottled = fading_noise(at / 0.21, 0.21, p.pixel);

    var s = plain_surface(mix(vec3f(0.300, 0.300, 0.296), vec3f(0.390, 0.372, 0.345), h.x));
    s.color *= (0.86 + 0.28 * crystals.x) * (0.84 + 0.32 * mottled.x) * (0.88 + 0.24 * broad.x);
    s.color *= 1.0 - 0.42 * ease(0.56, 0.74, dark_crystals.x * 0.6 + crystals.y * 0.4);
    let joint = line(min(y, long - y), 0.0045, p.pixel);
    s.color = mix(s.color, vec3f(0.060, 0.054, 0.045), joint * 0.85);
    if abs(p.normal.y) < 0.7 {
        // The face towards the road is black at the foot and scraped by tires. Where the pavement reaches out at a crossing x is
        // the height on that face, everywhere else it still counts from the middle of the street.
        var up = at.x;
        if abs(at.x) >= 1.0 {
            up = select(-7.86 - at.x, at.x - 8.0, at.x > 0.0);
        }
        s.color *= mix(0.42, 1.0, ease(-0.01, 0.075, up + (broad.y - 0.5) * 0.06));
        s.color *= 1.0 - 0.55 * ease(0.60, 0.80, noise(vec2f(at.y / 0.8, up / 0.035)).x) * step(0.03, up);
    }
    s.slope = (crystals.xy - 0.5) * 0.06 + (h.zw - 0.5) * 0.035;
    s.pores = 1.0 - 0.4 * joint;
    s.roughness = 0.66;
    s.kind = GROUND;
    return s;
}

/// Slabs with rows of studs, which tell a foot where the curb is let down.
fn studded_slabs(p: Place) -> Surface {
    let at = p.uv;
    let id = floor(at / 0.4);
    let q = at - id * 0.4;
    let edge = min(q, 0.4 - q);
    let from_stud = (fract(q / 0.0666667) - 0.5) * 0.0666667;
    let away = length(from_stud);
    let h = random(id + 77.0);
    let mottled = fading_noise(at / 0.11, 0.11, p.pixel);
    let worn = noise(at / 1.7 + 5.0);
    let shown = detail(0.045, p.pixel);
    let joint = line(min(edge.x, edge.y), 0.0035, p.pixel);

    var s = plain_surface(mix(vec3f(0.430, 0.310, 0.155), vec3f(0.500, 0.380, 0.215), h.x));
    s.color *= (0.84 + 0.30 * mottled.x) * (0.80 + 0.36 * worn.x);
    let top = 1.0 - ease(0.0105, 0.0140, away);
    let foot = ease(0.0125, 0.0150, away) * (1.0 - ease(0.0165, 0.0215, away));
    s.color *= 1.0 + shown * (0.22 * top - 0.30 * foot);
    s.color *= 1.0 - 0.55 * joint;
    let flank = ease(0.0085, 0.0120, away) * (1.0 - ease(0.0140, 0.0165, away));
    s.slope = from_stud / max(away, 1e-3) * shown * 0.60 * flank;
    s.pores = 1.0 - 0.25 * joint;
    s.roughness = 0.80;
    s.kind = GROUND;
    return s;
}
