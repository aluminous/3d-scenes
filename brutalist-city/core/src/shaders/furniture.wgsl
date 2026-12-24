// What stands about in streets and halls: seats, tables, parasols, pots, bins, beacons, bus stops.

/// Dyed cloth in fourteen muted colors. `pick` may be any number.
fn dye(pick: f32) -> vec3f {
    switch i32(fract(pick) * 14.0) {
        case 0: { return vec3f(0.30, 0.040, 0.022); }       // brick red
        case 1: { return vec3f(0.42, 0.235, 0.050); }       // ocher
        case 2: { return vec3f(0.030, 0.060, 0.115); }      // navy blue
        case 3: { return vec3f(0.055, 0.125, 0.115); }      // petrol
        case 4: { return vec3f(0.23, 0.175, 0.115); }       // camel
        case 5: { return vec3f(0.40, 0.36, 0.285); }        // linen
        case 6: { return vec3f(0.050, 0.050, 0.056); }      // charcoal
        case 7: { return vec3f(0.120, 0.130, 0.060); }      // olive
        case 8: { return vec3f(0.22, 0.24, 0.26); }         // gray
        case 9: { return vec3f(0.36, 0.115, 0.050); }       // rust
        case 10: { return vec3f(0.10, 0.17, 0.27); }        // blue
        case 11: { return vec3f(0.48, 0.46, 0.42); }        // pale gray
        case 12: { return vec3f(0.26, 0.030, 0.080); }      // raspberry
        default: { return vec3f(0.080, 0.070, 0.065); }     // dark brown
    }
}

/// A parasol: red, ocher, petrol or cream, and half of them with every second panel in white.
fn parasol(p: Spot) -> vec3f {
    if fract(p.seed * 7.0) > 0.45 && fract(p.uv.x * 0.5 + 0.25) >= 0.5 {
        return vec3f(0.66, 0.64, 0.57);
    }
    switch i32(p.seed * 4.0) {
        case 0: { return vec3f(0.66, 0.15, 0.045); }
        case 1: { return vec3f(0.70, 0.42, 0.06); }
        case 2: { return vec3f(0.035, 0.20, 0.20); }
        default: { return vec3f(0.62, 0.59, 0.51); }
    }
}

/// The flag of a bus stop: a white bus on red. It is drawn from boxes: a body with cut corners, minus two windows and two lamps,
/// plus two wheels.
fn bus_flag(p: Spot) -> vec3f {
    let at = vec2f(abs(p.uv.x - 0.5), p.uv.y - 0.54);
    let blur = p.pixel * 2.2;
    let from_middle = abs(at.y - 0.02);
    let off_body = max(max(at.x - 0.24, from_middle - 0.25), at.x + from_middle - 0.455);
    var bus = 1.0 - ease(-blur, blur, off_body);
    bus *= ease(-blur, blur, max(at.x - 0.185, abs(at.y - 0.115) - 0.085));
    bus *= ease(-blur, blur, max(at.x - 0.185, abs(at.y + 0.055) - 0.045));
    bus *= ease(-blur, blur, length(vec2f(at.x - 0.155, at.y + 0.165)) - 0.030);
    bus = max(bus, 1.0 - ease(-blur, blur, max(abs(at.x - 0.155) - 0.045, abs(at.y + 0.265) - 0.045)));
    return mix(vec3f(0.50, 0.022, 0.016), vec3f(0.68, 0.67, 0.63), bus);
}

/// A timetable too small to read: rows of dark figures in nine columns under a red head.
fn timetable(p: Spot) -> vec3f {
    if p.uv.y > 0.87 {
        return vec3f(0.50, 0.022, 0.016);
    }
    let cell = p.uv * vec2f(9.0, 30.0);
    let i = floor(cell);
    let within = step(0.06, p.uv.x) * step(p.uv.x, 0.94) * step(p.uv.y, 0.84);
    let filled = step(0.25, rand1(i.x * 3.1 + i.y * 7.7 + floor(p.seed * 31.0)));
    let figure = step(0.35, fract(cell.y)) * step(0.18, fract(cell.x)) * filled * within;
    return mix(vec3f(0.62, 0.61, 0.57), vec3f(0.05, 0.05, 0.06), figure * 0.75 * saturate(0.012 / p.pixel));
}

/// The parts of street furniture, most of which come in one color only.
fn furniture(s: ptr<function, Surface>, p: Spot) {
    switch p.part {
        case 10u: { // dark steel
            (*s).color = vec3f(0.030, 0.031, 0.034);
            (*s).roughness = 0.42;
        }
        case 11u: { // terrazzo
            let chips = noise(p.world.xz / 0.03 + 7.0).x;
            (*s).color = vec3f(0.56, 0.545, 0.50) * (0.88 + 0.24 * chips);
            (*s).roughness = 0.35;
        }
        case 12u: { // light shines through the cloth of a parasol as through a leaf
            (*s).color = parasol(p);
            (*s).kind = LEAF;
        }
        case 13u: { // upholstery
            let at = vec2f(p.model.x * 21.0 + p.model.z * 17.0 + p.model.y * 2.0, p.model.y * 4.6);
            let worn = noise(at + p.seed * 50.0).x;
            (*s).color = dye(floor(p.seed * 5.0) * 0.19 + 0.05) * 1.1 * (0.85 + 0.3 * worn);
        }
        case 14u: { // concrete
            let dirt = textureSampleLevel(grunge, grain, (p.model.xy + p.model.z) * 0.45 + p.seed, 1.5).r;
            (*s).color = vec3f(0.40, 0.395, 0.37) * (0.72 + 0.5 * dirt);
            (*s).roughness = 0.88;
        }
        case 15u: { // the post of a beacon, black and white
            let off_ring = abs(fract(p.model.y / 0.62) - 0.5) * 0.62 - 0.155;
            (*s).color = mix(vec3f(0.018), vec3f(0.66, 0.65, 0.61), ease(-p.pixel, p.pixel, off_ring));
            (*s).roughness = 0.30;
        }
        case 16u: {
            (*s).color = bus_flag(p);
            (*s).glow = (*s).color * 0.30 * frame.lamp;
            (*s).roughness = 0.32;
        }
        case 17u: {
            (*s).color = timetable(p);
            (*s).roughness = 0.22;
        }
        default: {}
    }
}

/// Slats of dark hardwood, or if the part is 1 molded plywood. The grain runs along x.
fn wood(s: ptr<function, Surface>, p: Spot) {
    let plywood = p.part == 1u;
    let along = p.uv.x / 0.9 + floor(p.uv.y / 0.11) * 7.0 + p.seed * 9.0;
    let color = select(vec3f(0.255, 0.130, 0.058), vec3f(0.40, 0.215, 0.095), plywood);
    (*s).color = color * (0.68 + 0.62 * noise(vec2f(along, p.uv.y / 0.012)).x);
    (*s).roughness = select(0.55, 0.35, plywood);
}

/// Seats molded in one piece: white, orange, petrol or yellow.
fn shell(s: ptr<function, Surface>, p: Spot) {
    let pick = fract(p.seed * 5.1);
    (*s).color = vec3f(0.60, 0.42, 0.055);
    if pick < 0.40 {
        (*s).color = vec3f(0.66, 0.64, 0.58);
    } else if pick < 0.62 {
        (*s).color = vec3f(0.62, 0.20, 0.035);
    } else if pick < 0.80 {
        (*s).color = vec3f(0.035, 0.20, 0.205);
    }
    (*s).roughness = 0.28;
    (*s).kind = ENAMEL;
}
