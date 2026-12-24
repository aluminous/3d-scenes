// Nine sheets of foliage that crowns, bushes, grass and flowers are cut out of. Red is light and dark, green what it is (0 a
// leaf, 1 a petal), blue which way the surface leans, alpha the cut-out.

/// What covers the pixel so far, and how far up it lies.
var<private> best: vec4f;
var<private> best_height: f32;

/// A random value for each part of a sheet. `use_for` tells apart what it is for.
fn part_random(i: i32, use_for: i32) -> f32 {
    return cell_value(vec2i(i, use_for), vec2i(4096), 3);
}

/// Lays something over what is there. `inside`: how far the pixel lies within its outline.
fn lay(inside: f32, height: f32, look: vec3f) {
    let a = saturate(inside * 512.0 + 0.5);
    if (a > 0.02 && height > best_height && a >= min(0.5, best.a + 0.02)) || a > best.a {
        best_height = height;
        best = vec4f(look, max(a, best.a));
    }
}

struct Leaf {
    stalk: vec2f,
    toward: vec2f,
    length: f32,
    width: f32,
    teeth: f32,
    height: f32,
    tone: f32,
}

fn lay_leaf(p: vec2f, leaf: Leaf) {
    let q = p - leaf.stalk;
    let u = dot(q, leaf.toward) / leaf.length;
    let v = dot(q, vec2f(-leaf.toward.y, leaf.toward.x));
    if u < -0.02 || u > 1.02 {
        return;
    }
    let k = saturate(u);
    let teeth = 1.0 + 0.16 * cos(u * leaf.teeth) * step(0.5, leaf.teeth);
    let edge = leaf.width * sin(PI * pow(k, 0.62)) * (1.0 - 0.35 * k) * teeth;
    let r = abs(v) / leaf.width;
    let veins = 1.0 - 0.30 * ease(0.06, 0.0, r) - 0.10 * ease(0.35, 0.0, abs(fract(u * 6.0 - r * 1.4) - 0.5));
    let bright = saturate((0.42 + 0.62 * leaf.tone) * veins * (0.80 + 0.30 * u));
    lay(edge - abs(v), leaf.height, vec3f(bright, 0.0, 0.5 + 0.5 * clamp(v / leaf.width, -1.0, 1.0)));
}

fn lay_twig(p: vec2f, a: vec2f, b: vec2f, width: f32, bright: f32) {
    let d = b - a;
    let h = saturate(dot(p - a, d) / dot(d, d));
    lay(width * (1.0 - 0.6 * h) - length(p - a - d * h), -1.0, vec3f(bright, 0.0, 0.5));
}

/// A point anywhere in a disc in the middle of the sheet.
fn in_disc(i: i32, angle_use: i32, radius_use: i32, radius: f32) -> vec2f {
    let a = part_random(i, angle_use) * 6.283;
    return 0.5 + sqrt(part_random(i, radius_use)) * radius * vec2f(cos(a), sin(a));
}

/// Twigs with broad or with small leaves.
fn leafy_twigs(p: vec2f, broad: bool) {
    let long = select(0.110, 0.165, broad);
    for (var i = 0; i < 7; i++) {
        let a = (f32(i) / 6.0 - 0.5) * 2.4;
        lay_twig(p, vec2f(0.5, 0.04), vec2f(0.5 + sin(a) * 0.38, 0.30 + cos(a) * 0.42), 0.007, 0.0);
    }
    for (var i = 0; i < select(130, 84, broad); i++) {
        let c = in_disc(i, 1, 2, 0.5 - long * 0.62);
        let b = atan2(c.x - 0.5, c.y - 0.32) + (part_random(i, 3) - 0.5) * 1.9;
        let d = vec2f(sin(b), cos(b));
        let l = long * mix(0.72, 1.0, part_random(i, 4));
        let width = l * mix(0.27, 0.36, part_random(i, 5));
        lay_leaf(p, Leaf(c - d * l * 0.5, d, l, width, select(0.0, 26.0, broad), part_random(i, 6), part_random(i, 7)));
    }
}

/// Tufts of pine needles.
fn needles(p: vec2f) {
    lay_twig(p, vec2f(0.5, 0.02), vec2f(0.5, 0.80), 0.012, 0.0);
    for (var i = 0; i < 18; i++) {
        let q = p - in_disc(i, 11, 12, 0.30);
        let radius = mix(0.13, 0.19, part_random(i, 13));
        let l = length(q);
        if l > radius {
            continue;
        }
        let g = atan2(q.y, q.x) / 6.283 * 46.0 + part_random(i, 14) * 9.0;
        let needle = i32(floor(g));
        if l > radius * mix(0.7, 1.0, part_random(needle + 60 * i + 500, 15)) {
            continue;
        }
        let across = 0.5 * (1.0 - 0.55 * l / radius) - abs(fract(g) - 0.5);
        let bright = 0.40 + 0.6 * l / radius * part_random(needle + i * 60 + 700, 17) + 0.1;
        lay(across * l * 0.136 * 1.5, part_random(i, 16) - l * 2.0, vec3f(bright, 0.0, 0.5 + 0.5 * q.x / radius));
    }
}

/// Leaflets in pairs. Each has teeth of its own and ends in a point.
fn fern_frond(p: vec2f) {
    let x = p.x - 0.5;
    let y = p.y;
    let width = 0.47 * pow(sin(PI * pow(saturate(y * 0.93 + 0.07), 0.72)), 0.8);
    lay_twig(p, vec2f(0.5, 0.0), vec2f(0.5, 0.98), 0.010, 0.0);
    let rows = 19.0;
    let s = (y - abs(x) * 0.45) * rows;
    let row = i32(floor(s)) + select(0, 40, x > 0.0);
    let off = fract(s) - 0.5;
    let u = abs(x) / max(width * mix(0.84, 1.0, part_random(row, 91)), 0.01);
    if y > 0.03 && u < 1.0 {
        let teeth = 0.66 + 0.34 * abs(cos(abs(x) * 82.0 + sign(off) * 0.5));
        let leaflet = 0.45 * pow(1.0 - u, 0.45) * teeth;
        let rib = ease(0.09, 0.0, abs(off));
        let bright = 0.42 + 0.30 * u + 0.25 * part_random(row, 92) - 0.22 * rib;
        lay((leaflet - abs(off)) / rows, 1.0, vec3f(bright, 0.0, 0.5 + 0.9 * off));
    }
}

/// Cherry blossom.
fn blossom(p: vec2f) {
    for (var i = 0; i < 5; i++) {
        let a = (f32(i) / 4.0 - 0.5) * 2.6;
        lay_twig(p, vec2f(0.5, 0.02), vec2f(0.5 + sin(a) * 0.38, 0.30 + cos(a) * 0.45), 0.009, 0.0);
    }
    for (var i = 0; i < 10; i++) {
        let a = part_random(i, 31) * 6.283;
        let c = in_disc(i, 31, 32, 0.42);
        let d = vec2f(sin(a * 3.0), cos(a * 3.0));
        lay_leaf(p, Leaf(c - d * 0.05, d, 0.085, 0.018, 0.0, -0.5 + part_random(i, 33) * 0.2, part_random(i, 34)));
    }
    for (var i = 0; i < 170; i++) {
        let q = p - in_disc(i, 21, 22, 0.455);
        let radius = mix(0.026, 0.041, part_random(i, 23));
        let l = length(q);
        if l > radius {
            continue;
        }
        let petals = abs(cos((atan2(q.y, q.x) + part_random(i, 24) * 6.0) * 2.5));
        let edge = radius * (0.70 + 0.30 * sqrt(petals));
        let bright = saturate(0.55 + 0.45 * l / radius - 0.3 * step(l, radius * 0.2) - 0.15 * ease(0.25, 0.0, petals));
        lay(edge - l, part_random(i, 25), vec3f(bright, 1.0, 0.5 + 0.4 * q.x / radius));
    }
}

/// Six strands of ivy that hang down.
fn ivy(p: vec2f) {
    for (var s = 0; s < 6; s++) {
        let at = 0.10 + 0.16 * f32(s) + (part_random(s, 41) - 0.5) * 0.06;
        let end = mix(0.0, 0.45, part_random(s, 42) * part_random(s, 42));
        if p.y > end {
            let x = at + 0.022 * sin(p.y * 17.0 + f32(s) * 2.0);
            lay(0.0045 - abs(p.x - x), -1.0, vec3f(0.0, 0.0, 0.5));
        }
        for (var i = 0; i < 15; i++) {
            let k = i + s * 20;
            let y = 1.0 - (f32(i) + part_random(k, 43) * 0.6) / 15.0;
            if y < end {
                continue;
            }
            let c = vec2f(at + 0.022 * sin(y * 17.0 + f32(s) * 2.0), y);
            let b = select(-1.0, 1.0, i % 2 == 0) * (1.5 + 0.5 * part_random(k, 44));
            let l = mix(0.075, 0.105, part_random(k, 45));
            lay_leaf(p, Leaf(c, vec2f(sin(b), cos(b)), l, 0.034, 0.0, part_random(k, 46), part_random(k, 47)));
        }
    }
}

/// Tall grass with plumes.
fn plumes(p: vec2f) {
    for (var i = 0; i < 30; i++) {
        let t = p.y / mix(0.55, 0.97, part_random(i, 53));
        if t > 1.0 {
            continue;
        }
        let x = 0.5 + (part_random(i, 51) - 0.5) * 0.16 + (part_random(i, 52) - 0.5) * 0.86 * t * t;
        let what = select(0.0, 0.8, part_random(i, 56) > 0.8);
        let light = 0.45 + 0.55 * t * part_random(i, 55);
        lay(0.0085 * (1.0 - t * t) - abs(p.x - x), part_random(i, 54), vec3f(light, what, 0.5));
    }
    for (var i = 0; i < 6; i++) {
        let t = p.y / mix(0.80, 0.99, part_random(i, 62));
        if t > 1.0 || t < 0.0 {
            continue;
        }
        let x = 0.5 + (part_random(i, 61) - 0.5) * 0.62 * t * t;
        let k = saturate((t - 0.66) / 0.34);
        let width = (0.003 + 0.019 * sin(PI * sqrt(k))) * (0.72 + 0.5 * hills(p * vec2f(90.0, 40.0), vec2i(90), i));
        lay(width - abs(p.x - x), 2.0, vec3f(0.30 + 0.65 * k, 1.0, 0.5));
    }
}

/// One long blade.
fn blade(p: vec2f) {
    let x = p.x - 0.5;
    let width = 0.47 * ease(-0.02, 0.22, p.y) * pow(max(0.0, 1.0 - p.y), 0.62) * 1.25;
    let bright = 0.62 - 0.26 * ease(0.10, 0.0, abs(x)) + 0.10 * sin(x * 90.0) + 0.22 * ease(0.30, 0.42, abs(x));
    lay(min(width, 0.47) - abs(x), 1.0, vec3f(bright, 0.0, 0.5 + x));
}

fn flowers(p: vec2f) {
    for (var i = 0; i < 16; i++) {
        let a = (part_random(i, 71) - 0.5) * 1.5;
        let stalk = vec2f(0.5 + (part_random(i, 72) - 0.5) * 0.5, 0.0);
        let l = mix(0.28, 0.48, part_random(i, 73));
        lay_leaf(p, Leaf(stalk, vec2f(sin(a), cos(a)), l, 0.022, 0.0, -0.5 + 0.3 * part_random(i, 74), part_random(i, 75)));
    }
    for (var i = 0; i < 13; i++) {
        let foot = 0.5 + (part_random(i, 81) - 0.5) * 0.42;
        let c = vec2f(clamp(foot + (part_random(i, 83) - 0.5) * 0.40, 0.09, 0.91), mix(0.42, 0.92, part_random(i, 82)));
        lay_twig(p, vec2f(foot, 0.0), c, 0.0062, 0.42);
        let q = (p - c) * vec2f(1.0, 1.25);
        let radius = mix(0.045, 0.080, part_random(i, 84));
        let l = length(q);
        if l >= radius {
            continue;
        }
        let petals = abs(cos(atan2(q.y, q.x) * 4.0 + part_random(i, 85) * 6.0));
        let bright = select(0.55 + 0.45 * l / radius - 0.20 * ease(0.3, 0.0, petals), 0.20, l < radius * 0.26);
        lay(radius * (0.76 + 0.24 * petals) - l, part_random(i, 86), vec3f(saturate(bright), 1.0, 0.5 + 0.4 * q.x / radius));
    }
}

@fragment
fn foliage(in: Sheet) -> @location(0) vec4f {
    let p = in.uv;
    // the color of the empty parts matters: it blends into the smaller versions
    var what = 0.0;
    if in.layer == 4 {
        what = 1.0;
    } else if in.layer == 8 {
        what = ease(0.36, 0.48, p.y);
    }
    best = vec4f(0.5, what, 0.5, 0.0);
    best_height = -9.0;
    switch in.layer {
        case 0: { leafy_twigs(p, true); }
        case 1: { leafy_twigs(p, false); }
        case 2: { needles(p); }
        case 3: { fern_frond(p); }
        case 4: { blossom(p); }
        case 5: { ivy(p); }
        case 6: { plumes(p); }
        case 7: { blade(p); }
        default: { flowers(p); }
    }
    return best;
}
