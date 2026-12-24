// The inside of cars and buses, seen through their panes, and the lit windows of buses and boats too far away to look into.

/// Soft noise over everything inside, for wear.
fn wear(p: Spot) -> f32 {
    return noise(p.model.xz * 31.0 + p.model.y * 23.0 + p.seed * 50.0).x;
}

/// The seats of a car, with seams down the middle: black, tan, wine red, sand or dark green.
fn car_seat(p: Spot) -> vec3f {
    let pick = fract(p.seed * 31.7);
    var color = vec3f(0.035, 0.060, 0.050);
    if pick < 0.30 {
        color = vec3f(0.030, 0.030, 0.033);
    } else if pick < 0.52 {
        color = vec3f(0.230, 0.115, 0.050);
    } else if pick < 0.68 {
        color = vec3f(0.135, 0.022, 0.020);
    } else if pick < 0.84 {
        color = vec3f(0.180, 0.165, 0.140);
    }
    let clear = saturate(0.02 / p.pixel - 0.3);
    let seam = line(fract(p.uv.x / 0.085) * 0.085 - 0.042, 0.003, p.pixel) * step(abs(p.uv.x), 0.17);
    return color * (1.0 - 0.4 * seam * clear) * (0.86 + 0.28 * wear(p));
}

/// The hard-wearing cloth in a bus: squares and diamonds in orange and green on brown.
fn bus_seat(p: Spot) -> vec3f {
    let cell = floor(p.uv / 0.075);
    let at = abs(fract(p.uv / 0.075) - 0.5);
    let pick = rand2(cell + floor(p.model.z / 0.41) * 7.0);
    let ground = vec3f(0.125, 0.040, 0.022);
    let orange = vec3f(0.52, 0.235, 0.045);
    let figure = select(orange, vec3f(0.060, 0.085, 0.080), pick < 0.33);
    let away = select(at.x + at.y, max(at.x, at.y), pick < 0.5);
    let clear = saturate(0.05 / p.pixel * 0.6 - 0.3);
    return mix(mix(ground, orange, 0.30), mix(ground, figure, step(away, 0.30)), clear);
}

/// Everything inside. The lights are on in a bus, but not in a car.
fn cabin(s: ptr<function, Surface>, p: Spot) {
    if dot((*s).normal, p.ray) > 0.01 * p.distance { // the far side of a floor or a lining
        (*s).color = vec3f(0.020);
        return;
    }
    let lit = is_on(p, LIT_INSIDE);
    var color: vec3f;
    var roughness = 0.7;
    switch p.part {
        case 0u: {
            color = car_seat(p);
            roughness = 0.5;
        }
        case 1u: { // dark plastic
            color = vec3f(0.022, 0.022, 0.024);
            roughness = 0.62;
        }
        case 2u: { // the headlining
            color = vec3f(0.40, 0.38, 0.33);
        }
        case 3u: { // the inside of a door
            color = vec3f(0.085, 0.075, 0.062) * (0.9 + 0.2 * wear(p));
            color *= 1.0 - 0.5 * line(p.uv.y - 0.62, 0.004, p.pixel);
        }
        case 4u: {
            color = bus_seat(p);
            roughness = 0.95;
        }
        case 5u: { // the floor of a bus
            color = vec3f(0.085, 0.088, 0.090) * (0.8 + 0.4 * wear(p));
            roughness = 0.6;
        }
        case 6u: { // its ceiling, with two rows of tubes
            color = vec3f(0.62, 0.60, 0.54);
            if lit {
                let tube = 1.0 - ease(0.055, 0.070, abs(abs(p.uv.x) - 0.52));
                (*s).glow = vec3f(1.0, 0.90, 0.72) * tube * step(0.12, fract(p.uv.y / 1.25)) * 6.5;
            }
        }
        case 7u: { // its walls, brown below and cream above
            color = select(vec3f(0.42, 0.40, 0.34), vec3f(0.155, 0.120, 0.080), p.model.y < 1.15);
            color *= 1.0 - 0.3 * line(p.model.y - 1.15, 0.006, p.pixel);
        }
        default: { // yellow poles to hold on to
            color = vec3f(0.62, 0.34, 0.035);
            roughness = 0.3;
        }
    }
    (*s).color = color;
    (*s).roughness = roughness;
    if lit {
        (*s).glow += color * vec3f(1.0, 0.88, 0.70) * 0.62;
    }
}

/// A lit window of a bus or a boat, `size` meters large: bright towards the ceiling, the backs of the seats below, and at a few
/// of them the head and shoulders of somebody.
fn lit_window(s: ptr<function, Surface>, p: Spot) {
    let at = p.uv;
    let pick = rand1(f32(p.part) * 3.7 + p.seed * 91.0);
    let to_edge = min(at, 1.0 - at) * p.size;
    let border = 1.0 - ease(0.025, 0.025 + p.pixel * p.size.x, min(to_edge.x, to_edge.y));

    let seat = step(at.y, 0.30) * step(0.12, abs(at.x - 0.5));
    let neck = vec2f(0.34 + 0.3 * pick, 0.40);
    let off_head = length((at - neck - vec2f(0.0, 0.12)) * p.size * 1.1) - 0.115;
    let off_shoulders = max(abs(at.x - neck.x) * p.size.x - 0.20, at.y - neck.y + 0.06);
    let somebody = (1.0 - ease(0.0, 0.02, min(off_head, off_shoulders))) * step(0.45, pick);

    let lamps = select(frame.lamp, 1.0, p.indoors);
    var glow = vec3f(1.0, 0.74, 0.42) * (0.30 + 0.55 * ease(0.2, 1.0, at.y));
    glow *= (1.0 - 0.75 * seat) * (1.0 - 0.88 * somebody) * (0.05 + 0.95 * lamps) * frame.window_glow * 2.3;
    (*s).color = mix(vec3f(0.020, 0.023, 0.024), vec3f(0.03), border);
    (*s).glow = glow * (1.0 - border);
    (*s).roughness = 0.05;
    (*s).kind = select(GLASS, PLAIN, border > 0.5);
}
