// What comes back along a ray from whatever it has met. A face has a single color here: its boards, joints and stains are too
// fine to tell apart in a mirror or in the light that a wall throws back. Only windows and lamps are looked at more closely.

// Materials that give light or shine, `M` in builder.rs.
const M_GLASS = 5u;
const M_WATER = 8u;
const M_LAMP = 9u;
const M_LEAF = 12u;
const M_GLOW = 13u;
const M_FAR = 14u;
const M_BEACON = 17u;
const M_PAINT = 19u;
const M_CHROME = 20u;
const M_CAR_GLASS = 22u;
const M_HEAD_LAMP = 23u;
const M_TAIL_LAMP = 24u;
const M_LIT_WINDOW = 28u;
const M_WORDS = 34u;
const M_DOWNLIGHT = 36u;

// The lights of a vehicle that are on, as in thing.wgsl.
const BRAKES = 1u;
const PARKED = 32u;

/// For every part of the avenue, how many lamps shine there, then which. `LampsAlong` in render/rays.rs has the same numbers.
@group(1) @binding(28) var<storage, read> lamps_along: array<u32>;

const PARTS_FROM = -96.0;       // where the first part begins, relative to the camera
const PART_LONG = 8.0;
const PARTS = 64;
const IN_A_PART = 16u;

/// What gets from the lamps nearby to a surface that faces n, whether anything stands in between or not.
fn lamps_near(p: vec3f, n: vec3f) -> vec3f {
    let part = i32(floor((p.z - PARTS_FROM) / PART_LONG));
    if part < 0 || part >= PARTS {
        return vec3f(0.0);
    }
    let first = u32(part) * IN_A_PART;
    var sum = vec3f(0.0);
    for (var i = 1u; i <= lamps_along[first]; i++) {
        let number = lamps_along[first + i] * 2u;
        let light = lamps[number + 1u];
        let ahead = ahead_of(light.w);
        let source = source_of(lamps[number], light.w, ahead);
        let to_lamp = source.xyz - p;
        let d = length(to_lamp);
        if d < source.w {
            sum += light.rgb * beam_on(light.w, source.w, ahead, to_lamp / d, d, n);
        }
    }
    return sum / PI;
}

/// Two looks over the roofs miss balconies, awnings and trees. Rays find so much of the light that is guessed that way.
const AS_RAYS_FIND = 0.54;

/// How much of the sky one sees from a point, out of two looks over the roofs.
fn sky_over(p: vec3f, n: vec3f, turn: f32) -> f32 {
    let y = p.y + frame.camera.y;
    let level = abs(n.y) > 0.6;
    var sum = 0.0;
    for (var i = 0; i < 2; i++) {
        let f = (f32(i) + turn) * 0.5;
        let angle = select(atan2(n.z, n.x) + (f - 0.5) * PI * 0.94, f * TAU, level);
        let way = vec2f(cos(angle), sin(angle));
        let near = (city_height(p.xz + way * 7.0) - y) / 7.0;
        let slope = max(0.0, max(near, (city_height(p.xz + way * 26.0) - y) / 26.0));
        sum += 0.5 - 0.5 * slope / sqrt(1.0 + slope * slope);
    }
    return mix(0.34 + 0.10 * saturate(y / 60.0), 1.0, sum);
}

// ---- what gives light

/// A window, as if everything in the room behind it ran together.
fn window_shine(uv: vec2f, size: vec2f, number: f32, pane: u32, inside: bool) -> vec3f {
    let seed = number / 256.0;
    let has_shop = pane >= PANE_SHOP;
    let width = size.x / max(1.0, floor(size.x / select(4.4, 7.0, has_shop) + 0.5));
    let level = select(0.0, floor(uv.y / 3.2), size.y > 4.5);
    let window = floor(uv.x / width) + level * 5.0;
    let on = lamp_on(seed, window, pane);
    if on <= 0.0 {
        return vec3f(0.0);
    }
    var room = room_seed(seed, window);
    var strength = 1.35;
    if pane == PANE_RED {
        room = fract(room * 1.7);
        strength = mix(1.5, 1.0, frame.lamp);
    } else if has_shop {
        strength = 1.45;
    }
    let shine = lamp_color(pane, rand1(room * 91.0)) * on * 0.42 * (0.7 + 0.6 * rand1(room * 37.0));
    return shine / (1.0 + luminance(shine) * 0.85) * frame.window_glow * strength * select(1.0, 0.66, inside);
}

/// The windows of a tower on the skyline: their light, then 1, and all 0 between them. See skyline.wgsl.
fn far_window(uv: vec2f, number: f32) -> vec4f {
    let seed = number / 255.0;
    let plan = facade(rand1(seed * 41.0));
    let id = floor(uv / plan.cell);
    let at = fract(uv / plan.cell);
    if any(at < plan.low) || any(at > plan.high) || uv.y < 6.0 {
        return vec4f(0.0);
    }
    if random(floor(id / vec2f(5.0, 4.0)) * vec2f(3.0, 7.0) + number * 5.0).x < 0.26 {
        return vec4f(0.0);
    }
    let h = random(id + number * vec2f(3.0, 7.0));
    var kind = select(PANE_FLAT, PANE_OFFICE, rand1(seed * 9.0) >= 0.7);
    if h.x * 20.0 < 0.8 {
        kind = PANE_RED;
    }
    let on = step(h.x, frame.lit * 0.75) * step(0.12, frame.lit + 0.1);
    return vec4f(lamp_color(kind, h.y) * on * frame.window_glow * 0.75 * (0.4 + h.z), 1.0);
}

/// The light that a lamp gives off by itself. `number`: the seed of the face or, on a vehicle, which part it is.
fn lamp_shine(material: u32, number: u32, lights: u32) -> vec3f {
    switch material {
        case M_LAMP: {
            var tint = vec3f(0.72, 0.88, 1.0);
            if number < 90u {
                tint = vec3f(1.0, 0.52, 0.18);
            } else if number < 166u {
                tint = vec3f(1.0, 0.7, 0.42);
            }
            return tint * 26.0 * frame.lamp;
        }
        case M_DOWNLIGHT: { return frame.lamp_indoors * 6.0; }
        case M_BEACON: {
            let pulse = ease(0.55, 0.9, sin(frame.time * 2.2 + f32(number) * 0.16));
            return vec3f(1.0, 0.03, 0.015) * (1.0 + 44.0 * pulse) * frame.lamp;
        }
        case M_HEAD_LAMP: {
            return vec3f(1.0, 0.90, 0.70) * 26.0 * frame.lamp * select(0.0, 1.0, (lights & PARKED) == 0u);
        }
        case M_TAIL_LAMP: {
            if number != 0u || (lights & PARKED) != 0u {
                return vec3f(0.0);
            }
            return vec3f(1.0, 0.003, 0.002) * select(0.40 * frame.lamp, 1.05 + 0.55 * frame.lamp, (lights & BRAKES) != 0u);
        }
        default: { return vec3f(0.0); }
    }
}

// ---- altogether

/// How much a material mirrors when one looks straight at it. 0 for all that does not shine.
fn polish(material: u32) -> f32 {
    switch material {
        case M_GLASS, M_CAR_GLASS: { return 0.07; }
        case M_WATER: { return 0.05; }
        case M_PAINT: { return 0.045; }
        case M_CHROME: { return 0.55; }
        default: { return 0.0; }
    }
}

/// Light that comes back from where a ray has ended. `start` and `way`: of that ray. `turn`: from 0 to 1, differs from pixel to
/// pixel. `lamps_show`: whether one sees the lamps themselves. Where their light has already been counted they must not.
fn light_from(met: Met, start: vec3f, way: vec3f, turn: f32, lamps_show: bool) -> vec3f {
    let side = sides[met.side];
    let member = members[met.member];
    let material = side.color >> 24u;
    let p = start + way * met.away;
    let n = met.normal;
    let number = side.about & 0xffu;
    let flags = (side.about >> 8u) & 0xffu;
    let seen = unpack4x8unorm(side.about).zw;
    var color = unpack4x8unorm(select(side.color, member.paint, (side.color & 0xffffffu) == 0xffffffu)).rgb;
    color *= color;

    var indoors = unpack2x16float(member.light);
    if indoors.x < 0.0 && (flags & SIDE_INSIDE) != 0u && material != M_GLASS {
        indoors = seen * seen * vec2f(1.0, SIDE_LAMPS);
    }
    let is_indoors = indoors.x >= 0.0;

    // light on it
    let open = saturate(unpack4x8snorm(side.facing).w);
    var light = vec3f(0.0);
    let slant = dot(n, frame.light);
    if max(frame.light_color.r, frame.light_color.b) > 1e-4 && (slant > 0.0 || material == M_LEAF) {
        let received = select(slant, 0.3 + 0.25 * slant, material == M_LEAF) * select(1.0, 0.5, is_indoors);
        light += frame.light_color * received / PI * quick_light(p + n * 0.15);
    }
    if is_indoors {
        light += (sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * indoors.x + frame.lamp_indoors * indoors.y) * open;
    } else {
        let sky = sky_over(p, n, turn);
        let share = open * select(AS_RAYS_FIND, 0.8, material == M_LEAF || material == M_FAR);
        light += (sky_light(n) * frame.ambient * sky + frame.light_color * thrown_back(p, n, sky) * vec3f(1.05, 0.98, 0.88))
            * share;
        if frame.lamp > 0.0 {
            light += lamps_near(p, n) * open;
        }
    }
    var c = color * light;

    // light of its own
    switch material {
        case M_GLASS, M_FAR: {
            let size = vec2f(vec2u(side.size & 0xffffu, side.size >> 16u)) / 64.0;
            let uv = mix(side.uv.xy, side.uv.zw, met.at);
            if material == M_GLASS {
                c += window_shine(uv, size, f32(number), flags & 7u, (flags & SIDE_INSIDE) != 0u);
            } else if abs(n.y) < 0.5 {
                let window = far_window(uv, f32(number));
                c = mix(c, vec3f(0.03) * light + window.rgb, window.a);
            }
        }
        case M_GLOW: { c += vec3f(1.0, 0.43, 0.13) * 0.62 * frame.glow; }
        case M_WORDS: { c += vec3f(1.0, 0.70, 0.42) * 0.45 * (0.25 + frame.lamp) * frame.window_glow * max(frame.shop, 0.35); }
        case M_LIT_WINDOW: {
            let on = select(frame.lamp, 1.0, is_indoors);
            c += vec3f(1.0, 0.74, 0.42) * 0.9 * (0.05 + 0.95 * on) * frame.window_glow;
        }
        case M_LAMP, M_DOWNLIGHT, M_BEACON, M_HEAD_LAMP, M_TAIL_LAMP: {
            if lamps_show {
                c += lamp_shine(material, number, member.paint >> 24u);
            }
        }
        default: {
            if (flags & SIDE_SPILL) != 0u && material < M_GLASS {
                let seed = f32(number) / 256.0;
                let pane = flags & 7u;
                c += color * lamp_color(pane, rand1(room_seed(seed, 0.0) * 91.0)) * lamp_on(seed, 0.0, pane) * seen.y
                    * frame.window_glow * 0.62;
            }
        }
    }

    // and what it mirrors in turn: the sky, or the houses across the street
    let straight = polish(material);
    if straight > 0.0 && !is_indoors {
        let share = straight + (1.0 - straight) * pow(1.0 - saturate(-dot(n, way)), 5.0);
        let r = reflect(way, n);
        let behind = city_height(p.xz + r.xz * 16.0) > p.y + r.y * 16.0 + frame.camera.y;
        c = mix(c, select(panorama_color(r, 2.0), facade_color(r), behind || r.y < 0.0), share);
    }
    return c;
}
