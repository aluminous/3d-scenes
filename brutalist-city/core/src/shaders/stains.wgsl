// What the weather makes of concrete: soot that runs down in streaks, rust, lime, cracks, moss and lichen.

/// How much of everything lies at a point.
struct Stains {
    soot: f32,          // near 0 it stays clean, near 1 it is covered; the dirt decides in between
    rust: f32,          // 0 to 1, as is the lime
    lime: f32,
}

/// Two kinds of runs in which water comes down a wall.
struct Runs {
    wide: vec4f,        // two thirds of a meter across
    narrow: vec4f,      // as wide as a hand
}

/// Returns how sooty the concrete is, 0 to 1. `trail` is the rust that runs from the hole of a tie.
fn weather(s: ptr<function, Surface>, p: Place, face: Face, panel: Panel, f: Fields, above_stop: f32, trail: f32) -> f32 {
    let cloud = f.dirt.cloud - 0.5;
    let dashes = f.dirt.dashes - 0.5;
    var stains = Stains(soot_anywhere(p, face, f), 0.0, 0.0);
    if face.wall {
        let runs = Runs(
            fading_noise(vec2f(p.at.x / 0.66 + 31.0, p.at.y / 23.0), 0.66, p.footprint.x),
            fading_noise(vec2f(p.at.x / 0.17 + face.shift, p.at.y / 6.0), 0.17, p.footprint.x),
        );
        stains.soot += soot_on_wall(p, face, panel, f, runs);
        stains.rust = max(rust_on_wall(p, f, runs), trail * 0.45 * (0.75 + dashes));
        stains.lime = lime_on_wall(panel, f, runs, above_stop);
        if !has(p, FLAG_SHELTER) {
            // rain washes pale runs between the dark ones
            (*s).color *= 1.0 + 0.20 * saturate(1.1 - runs.wide.x * 2.0) * exp(-p.run / 8.0);
        }
    } else if face.top {
        stains.soot += 0.10 + 0.5 * (f.small.w - 0.5) + 0.35 * fading_noise(p.at / 0.55, 0.55, p.pixel).x - 0.17;
    } else {
        // from below, damp creeps in from the joints
        let edge = min(panel.edge.x, panel.edge.y);
        stains.soot += -0.25 + 0.5 * exp(-edge / 0.14) * (f.small.y - 0.2);
        stains.rust = ease(0.76, 0.88, f.small.w + cloud * 0.3) * 0.22;
        stains.lime = ease(0.62, 0.80, f.small.y + cloud * 0.4) * exp(-edge / 0.10) * 0.4;
    }
    if p.pixel < 0.5 && !face.soffit {
        stains.lime = max(stains.lime, cracks(s, p, face, f));
    }

    // the dirt breaks it all up: solid soot first, then dense strokes that run down, then a few flecks
    let blur = mix(0.80, 0.42, detail(0.55, p.pixel));
    let ragged = dashes * 1.50 + cloud * 1.05;
    let soot = ease(0.58 - blur, 0.58 + blur, stains.soot + ragged);
    let film = ease(-0.35, 1.0, stains.soot + ragged * 0.55);
    (*s).color *= mix(vec3f(1.0), vec3f(0.76, 0.715, 0.665), film * 0.75);
    lay_soot(s, f.dirt, soot);
    lay_rust(s, f.dirt, stains.rust * (1.0 - 0.55 * soot));
    lay_lime(s, f.dirt, stains.lime);
    moss(s, p, face, f);
    if p.pixel < 0.06 {
        lichen(s, p, face, f, soot);
    }
    return soot;
}

// ---- where stains gather

/// What makes soot likely on any face: age, bad luck, and hardly seeing the sky.
fn soot_anywhere(p: Place, face: Face, f: Fields) -> f32 {
    let patches = (f.wide.z - 0.5) * 1.05 + (f.middle.z - 0.5) * 0.75 + (f.small.z - 0.5) * 0.55;
    return patches + (face.age - 0.78) * 0.80 + (1.0 - p.open) * 0.30 - 0.30;
}

fn soot_on_wall(p: Place, face: Face, panel: Panel, f: Fields, runs: Runs) -> f32 {
    let height = max(p.world.y, 0.0);
    let to_top = panel.size.y - panel.at.y;
    let tall = mix(0.12, 1.0, saturate((p.run + height - 0.6) / 7.0)); // planters and curbs collect less water than a tower
    var soot = 0.10 * face.worn + (runs.wide.w - 0.5) * 0.60 + (runs.narrow.w - 0.5) * 0.38;
    if has(p, FLAG_SHELTER) {
        // under an overhang no rain washes it off
        let depth = 1.05 * exp(-p.run / 0.75) + 0.85 * exp(-p.run / (1.6 + 2.2 * f.middle.y));
        soot += depth * (0.6 + 0.5 * face.age) + 0.35 * saturate(runs.narrow.x * 1.6 - 0.5 - p.run / 4.0);
    } else {
        // runs from the edge at the top, long and short ones
        let long = saturate(runs.wide.x * 1.9 - 0.58 - p.run / (8.0 + 10.0 * f.middle.w));
        let short = saturate(runs.narrow.x * 1.9 - 0.66 - p.run / (3.0 + 4.0 * runs.wide.y));
        soot += face.age * (0.85 * long * long + 0.62 * short) * (0.35 + 1.1 * f.middle.y) * tall;
    }
    if has(p, FLAG_SILL) {
        soot += 0.80 * saturate(runs.narrow.y * 1.8 - 0.5 - to_top / (0.4 + 1.5 * runs.wide.y)); // below a sill
    } else {
        soot += 0.55 * saturate(runs.narrow.y * 1.7 - 0.66 - to_top / 1.1) * panel.shown; // below a joint
    }
    // splashes from the street
    soot += (0.34 * exp(-height / 0.42) + 0.14 * exp(-height / 1.9)) * tall;
    // drops that hang from the lower edge before they fall
    let hanging = 0.75 * exp(-p.hang / 0.35) + 0.75 * saturate(1.05 - p.hang / (2.6 * f.small.y + 0.4));
    return soot + hanging * ease(0.25, 0.7, f.middle.y + 0.35 * f.small.x - 0.1);
}

/// Only some buildings rust.
fn rust_on_wall(p: Place, f: Fields, runs: Runs) -> f32 {
    let prone = 0.55 * ease(0.55, 0.98, fract(p.tone * 5.3 + 0.13));
    let patches = (f.wide.y - 0.5) * 0.9 + (f.middle.y - 0.5) * 0.7 + (f.small.y - 0.5) * 0.5;
    let streaks = (runs.wide.y - 0.5) * 1.5 + (runs.narrow.x - 0.5) * 0.9;
    let broken = (f.dirt.dashes - 0.5) * 2.1 + (f.dirt.cloud - 0.5) * 0.5;
    return ease(0.0, 0.85, patches + streaks + prone * 0.34 - 0.42 + broken) * 0.62 * prone;
}

/// White runs below a joint, and from the line where the pouring stopped.
fn lime_on_wall(panel: Panel, f: Fields, runs: Runs, above_stop: f32) -> f32 {
    let dashes = f.dirt.dashes - 0.5;
    let damp = ease(0.50, 0.72, f.middle.w + 0.25 * (f.small.w - 0.5));
    let lime = ease(0.60, 0.80, runs.narrow.z + dashes * 0.35) * damp * ease(2.6, 0.1, panel.size.y - panel.at.y) * 0.40;
    if above_stop >= 0.0 {
        return lime;
    }
    return max(lime, ease(0.62, 0.85, runs.narrow.z + dashes * 0.3) * exp(above_stop / 0.45) * 0.45);
}

// ---- cracks

/// At most one crack to a cell. It wanders, tapers to nothing at both ends, and sometimes it forks.
fn crack_at(at: vec2f, cell: vec2f, salt: f32, slant: f32, odds: f32) -> Crack {
    let i = floor(at / cell);
    let a = random(i + salt);
    if a.w > odds {
        return NO_CRACK;
    }
    let b = random(i + salt + vec2f(57.0, 23.0));
    let from_middle = at - (i + 0.5) * cell;
    let to_border = cell * 0.5 - abs(from_middle);
    let o = from_middle - (a.xy - 0.5) * cell * vec2f(0.35, 0.2);
    let turn = (a.z - 0.5) * slant;
    let along = o.x * sin(turn) + o.y * cos(turn);
    let reach = cell.y * (0.18 + 0.24 * b.x);
    if abs(along) >= reach {
        return NO_CRACK;
    }
    var beside = o.x * cos(turn) - o.y * sin(turn);
    beside += (noise(vec2f(along / 0.93 + a.x * 97.0, b.y * 97.0)).x - 0.5) * 0.75;
    beside += (noise(vec2f(along / 0.23 + a.y * 97.0, b.z * 97.0)).y - 0.5) * 0.22;
    beside += (noise(vec2f(along / 0.06, b.w * 97.0)).z - 0.5) * 0.045;

    var away = abs(beside);
    var open = 1.0 - square(along / reach);
    let past_fork = along - (b.y - 0.35) * reach;
    if b.z > 0.45 && past_fork > 0.0 {
        let wander = (noise(vec2f(along / 0.17, b.x * 97.0)).w - 0.5) * 0.16 * min(1.0, past_fork * 3.0);
        let branch = abs(beside + past_fork * select(-0.55, 0.55, b.w > 0.5) + wander);
        if branch < away {
            away = branch;
            open *= 0.6;
        }
    }
    return Crack(away, open * saturate(min(to_border.x, to_border.y) * 3.0));
}

/// Cracks, and a fine net of them where the surface dried too fast. Returns the lime that sweats out of a few.
fn cracks(s: ptr<function, Surface>, p: Place, face: Face, f: Fields) -> f32 {
    let slant = select(6.0, 1.5, face.wall);
    let crack = crack_at(p.at + face.shift, vec2f(5.0, 7.0), floor(face.shift), slant, 0.10);
    let dark = line(crack.away, 0.0042 * crack.open, p.pixel) * step(0.001, crack.open) * (0.55 + 0.8 * f.dirt.dashes);
    let dry = ease(0.70, 0.86, f.middle.x) * ease(0.50, 0.70, f.small.z);
    let net = (1.0 - ease(0.0, 0.06, f.dirt.crazing)) * min(1.0, 0.007 / p.pixel) * dry * 0.6;
    (*s).color *= 1.0 - 0.62 * max(dark, net * 0.7);
    (*s).pores *= 1.0 - 0.4 * max(dark, net);
    let near = ease(0.11, 0.01, crack.away + (f.dirt.cloud - 0.5) * 0.09);
    return saturate(crack.open * 3.0) * near * ease(0.52, 0.72, f.small.w) * 0.55;
}

// ---- what they look like

/// Soot darkens what is under it, so that the boards still show, and it flakes.
fn lay_soot(s: ptr<function, Surface>, dirt: Dirt, soot: f32) {
    let tint = mix(vec3f(0.70, 0.645, 0.59), vec3f(0.49, 0.465, 0.44), soot * soot) * (0.66 + 0.7 * dirt.cloud);
    let flaked = 0.35 * ease(0.45, 0.80, dirt.spots + dirt.cloud * 0.45);
    (*s).color = mix((*s).color, (*s).color * tint + vec3f(0.010, 0.009, 0.008), soot * (0.97 - flaked));
}

/// Rust is a stain, not a paint.
fn lay_rust(s: ptr<function, Surface>, dirt: Dirt, rust: f32) {
    let tint = mix(vec3f(0.44, 0.27, 0.17), vec3f(0.86, 0.52, 0.30), saturate(dirt.cloud * 1.7 - 0.4));
    (*s).color *= mix(vec3f(1.0), tint, rust);
}

fn lay_lime(s: ptr<function, Surface>, dirt: Dirt, lime: f32) {
    let patchy = 0.35 + 0.75 * saturate(dirt.cloud * 1.6 - 0.3);
    (*s).color = mix((*s).color, vec3f(0.66, 0.665, 0.62), lime * patchy * 0.55);
}

/// Green where it stays damp: near the ground, below the upper edge, on top of things.
fn moss(s: ptr<function, Surface>, p: Place, face: Face, f: Fields) {
    var damp = 0.0;
    if face.wall {
        damp = 0.45 * exp(-max(p.world.y, 0.0) / 0.5);
        if !has(p, FLAG_SHELTER) {
            damp += 0.35 * exp(-p.run / 0.4);
        }
    } else if face.top {
        damp = 0.42;
    }
    let patches = (f.middle.w - 0.5) * 1.3 + (f.small.x - 0.5) * 0.6;
    let ragged = (f.dirt.cloud - 0.5) * 1.3 + (f.dirt.dashes - 0.5) * 0.5;
    let much = ease(0.62, 1.30, damp * 0.70 + patches + ragged);
    let color = mix(vec3f(0.050, 0.054, 0.036), vec3f(0.120, 0.122, 0.070), saturate(f.dirt.cloud * 1.5 - 0.3));
    (*s).color = mix((*s).color, color, much * select(0.60, 0.62, face.top));
}

/// Small pale and yellow rosettes where it stays dry.
fn lichen(s: ptr<function, Surface>, p: Place, face: Face, f: Fields, soot: f32) {
    let cloud = f.dirt.cloud - 0.5;
    let high = select(exp(-p.run / 1.2), 0.5, face.top);
    let patches = ease(0.70, 0.92, f.small.y * 0.8 + f.small.x * 0.2 + cloud * 0.35 + 0.16 * high);
    let much = ease(0.35, 0.8, f.dirt.spots + cloud * 0.5) * patches * 0.20 * (1.0 - 0.6 * soot) * detail(0.07, p.pixel);
    let color = mix(vec3f(0.44, 0.46, 0.33), vec3f(0.46, 0.38, 0.13), step(0.7, f.small.w));
    (*s).color = mix((*s).color, color, much);
}
