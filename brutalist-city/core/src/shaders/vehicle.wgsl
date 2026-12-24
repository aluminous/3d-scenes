// What stands out from the body of a vehicle: bright metal, tires, dark glass, lamps.

/// How far round the hub a point lies, from -0.5 to 0.5 for a full circle.
fn round_share(at: vec2f) -> f32 {
    return atan2(at.y, at.x) / TAU;
}

// ---- metal and rubber

/// Bumpers, handles and trim, mirrors, and the discs of the wheels, whose uv runs from -1 to 1.
fn bright_metal(s: ptr<function, Surface>, p: Spot) {
    let r = length(p.uv);
    (*s).color = vec3f(0.56, 0.57, 0.58);
    (*s).roughness = 0.08;
    (*s).kind = CHROME;
    switch p.part {
        case 2u: { // a mirror
            (*s).color = vec3f(0.72, 0.74, 0.76);
            (*s).roughness = 0.03;
        }
        case 3u: { // the disc of a wheel: a ring of ten holes, and polished only near the rim
            var hole = 0.0;
            if r < 0.60 {
                let aside = (fract(round_share(p.uv) * 10.0) - 0.5) * TAU / 10.0 * r;
                hole = 1.0 - ease(-0.012, 0.012, length(vec2f(aside, r - 0.455)) - 0.036);
            }
            (*s).color = mix(vec3f(0.40, 0.405, 0.41), vec3f(0.010), hole * step(0.36, r));
            (*s).roughness = 0.34;
            if hole > 0.5 || r < 0.62 {
                (*s).kind = PLAIN;
                (*s).color *= 0.9;
            }
        }
        case 4u: { // the cap over the hub
            (*s).color = vec3f(0.55, 0.56, 0.57);
            (*s).color *= 1.0 - 0.5 * line(r - 0.21, 0.006, p.pixel) - 0.4 * line(r - 0.09, 0.005, p.pixel);
            (*s).roughness = 0.10;
        }
        default: {}
    }
}

/// A tire: blocks of tread around the edge, two fine rings on its side, and gray from the road.
fn tire(s: ptr<function, Surface>, p: Spot) {
    let r = length(p.uv);
    let dirt = textureSampleLevel(grunge, grain, p.uv * 0.4 + p.seed, 1.0).r;
    var color = vec3f(0.026, 0.026, 0.028) * (0.85 + 0.3 * dirt);
    if r > 0.965 {
        let clear = saturate(0.03 / p.pixel * 0.6 - 0.2);
        let blocks = step(0.25, fract(round_share(p.uv) * 54.0 + 0.35 * sign(p.model.x) * r));
        color *= mix(0.8, 0.45 + 0.55 * blocks, clear);
    } else {
        color *= 1.0 - 0.35 * line(r - 0.84, 0.008, p.pixel) - 0.3 * line(r - 0.72, 0.006, p.pixel);
    }
    (*s).color = mix(color, vec3f(0.105, 0.095, 0.080), 0.35 * fract(p.seed * 23.0));
    (*s).roughness = 0.84;
}

fn rubber(s: ptr<function, Surface>, p: Spot) {
    switch p.part {
        case 1u: { // trim
            (*s).color = vec3f(0.028, 0.028, 0.030);
            (*s).roughness = 0.52;
        }
        case 2u: { tire(s, p); }
        default: { // the dark hollow around a wheel
            (*s).color = vec3f(0.016, 0.016, 0.018);
            (*s).roughness = 0.9;
        }
    }
}

// ---- glass

/// The windows of a car far away, dark but for a faint light at night. Behind a windscreen the backs of two seats just show.
fn dark_glass(s: ptr<function, Surface>, p: Spot) {
    (*s).color = vec3f(0.018, 0.022, 0.022);
    if p.part == 1u {
        let aside = abs(abs(p.uv.x - 0.5) - 0.21);
        let off_seat = max(aside - 0.075, p.uv.y - 0.42 + aside * aside * 14.0);
        (*s).color += vec3f(0.030, 0.027, 0.024) * (1.0 - ease(0.0, 0.05, off_seat));
    }
    (*s).glow = vec3f(1.0, 0.62, 0.30) * 0.015 * frame.lamp;
    (*s).roughness = 0.05;
    (*s).kind = GLASS;
}

// ---- lamps

/// A head lamp, round or square: ribbed glass over a reflector, bright in the middle.
fn head_lamp(s: ptr<function, Surface>, p: Spot) {
    let is_round = p.part == 0u;
    let at = select(p.uv * 2.0 - 1.0, p.uv, is_round);
    let to_middle = length(at);
    let r = select(max(abs(at.x), abs(at.y)), to_middle, is_round);
    let clear = saturate(0.012 / p.pixel * select(4.0, 8.0, is_round) - 0.3);
    let rib = sin(at.x * select(44.0, 30.0, is_round)) * clear;
    var color = mix(vec3f(0.50, 0.51, 0.52), vec3f(0.74, 0.75, 0.74), 0.5 + 0.5 * rib);
    color *= 1.0 - 0.45 * ease(0.55, 1.0, r) * step(0.0, -at.y + 0.2);
    color *= 1.0 - 0.5 * (1.0 - ease(0.10, 0.16, to_middle)); // the bulb
    (*s).color = color;
    (*s).roughness = 0.10;
    (*s).kind = CHROME;
    (*s).normal = normalize((*s).normal + vec3f(rib * 0.16, 0.0, 0.0));
    if !is_on(p, PARKED) && (frame.lamp > 0.25 || p.indoors) {
        (*s).glow = vec3f(1.0, 0.90, 0.70) * frame.lamp * (10.0 + 44.0 * (1.0 - ease(0.1, 0.8, to_middle)));
    }
}

/// The letters of the word, counted from A.
const TAXI = array(19.0, 0.0, 23.0, 8.0);

/// The sign on the roof of a taxi. Its front and back, which are part 4, bear the word.
fn taxi_sign(s: ptr<function, Surface>, p: Spot) {
    var letter = 0.0;
    if p.part == 4u {
        let along = p.uv.x * 4.0;
        let number = TAXI[min(u32(along), 3u)];
        letter = glyph(number, vec2f(fract(along), (p.uv.y + 0.05) / 1.1), p.uv_dx * 4.0, p.uv_dy);
    }
    (*s).color = mix(vec3f(0.70, 0.68, 0.60), vec3f(0.02), letter);
    (*s).glow = vec3f(1.0, 0.72, 0.30) * (1.0 - letter) * 2.6 * frame.lamp;
    (*s).roughness = 0.4;
}

/// The lamps at the corners: red ones that shine brighter while the car brakes, amber ones that blink before a turn, and white
/// ones. The globes that flash beside a crossing are of the same kind. `size.y` is how high a lamp is, in meters.
fn corner_lamp(s: ptr<function, Surface>, p: Spot) {
    let clear = saturate(0.012 / p.pixel * 0.8 - 0.2);
    let rib = mix(1.0, 0.72 + 0.28 * sin(p.uv.y * p.size.y / 0.0045), clear);
    let lamp = select(frame.lamp, 0.0, is_on(p, PARKED));
    (*s).roughness = 0.18;
    switch p.part {
        case 0u: { // red
            let bright = select(0.40 * lamp, 1.05 + 0.55 * frame.lamp, is_on(p, BRAKES));
            (*s).color = vec3f(0.36, 0.016, 0.012) * rib;
            (*s).glow = vec3f(1.0, 0.003, 0.002) * bright * (0.55 + 0.45 * rib);
        }
        case 1u: { // amber
            let turning = is_on(p, select(TURNS_RIGHT, TURNS_LEFT, p.model.x > 0.0));
            let lit = turning && fract(frame.time * 1.45 + p.seed * 7.0) < 0.52;
            (*s).color = vec3f(0.50, 0.19, 0.018) * rib;
            (*s).glow = vec3f(1.0, 0.36, 0.012) * select(0.03 * lamp, 2.6 + 1.6 * frame.lamp, lit);
        }
        case 3u: { // a globe beside a crossing
            let flash = ease(0.0, 0.08, sin(frame.time * 3.9 + p.seed * 40.0));
            let shade = 0.55 + 0.45 * abs((*s).normal.y);
            (*s).color = vec3f(0.66, 0.27, 0.022);
            (*s).glow = vec3f(1.0, 0.40, 0.030) * flash * (1.3 + 3.4 * frame.lamp) * shade;
        }
        default: { (*s).color = vec3f(0.52, 0.52, 0.50) * rib; }
    }
}
