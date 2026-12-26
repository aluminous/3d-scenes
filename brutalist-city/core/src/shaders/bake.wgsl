// Textures that are painted once, when the scene starts. They hold only what is finer than half a meter. Everything larger comes
// from noise in world space, so that no texture is ever seen twice in the same way.
//
// Most are painted as a relief first: height in meters, brightness, pores or another mask. to_slope() turns that into what is
// kept.

/// The one for layer `l`, 0 to 2.
fn for_layer(l: i32, first: f32, second: f32, third: f32) -> f32 {
    return select(select(third, second, l == 1), first, l == 0);
}

/// One of sixteen planks of .14 by 3 m, as it prints into concrete.
@fragment
fn plank(in: Sheet) -> @location(0) vec4f {
    let j = in.layer;
    let seed = j * 37 + 5;
    let x = in.uv.x;
    let y = in.uv.y;
    let row = vec2i(64);
    let h = vec4f(
        cell_value(vec2i(j, 0), row, 1),
        cell_value(vec2i(j, 1), row, 1),
        cell_value(vec2i(j, 2), row, 1),
        cell_value(vec2i(j, 3), row, 1),
    );
    let bend = hills(vec2f(0.37, y * 2.0), vec2i(64, 2), seed);
    let wave = hills(vec2f(x * 1.6, y * 6.0), vec2i(64, 6), seed + 1);
    let fine = hills(vec2f(x * 3.0, y * 17.0), vec2i(64, 17), seed + 2);

    // growth rings: flat sawn boards show arches, quarter sawn ones run straight
    var ring: f32;
    if j % 4 == 1 {
        ring = x * mix(1.0, 1.7, h.y) + bend * 0.12 + wave * 0.10;
    } else {
        let middle = 0.5 + (h.x - 0.5) * 1.1 + bend * 0.25;
        ring = (x - middle) * (x - middle) * mix(1.6, 4.6, h.y) + wave * 0.34;
        ring += hills(vec2f(0.61, y * 3.0), vec2i(64, 3), seed + 3) * mix(0.5, 2.0, h.z);
    }
    var knot = 0.0;
    var knot_rings = 0.0;
    for (var k = 0; k < 2; k++) {
        if (j + k) % 3 != 0 {
            continue;
        }
        let across = x - mix(0.2, 0.8, cell_value(vec2i(j, 4 + k), row, 2));
        let along = fract(y - cell_value(vec2i(j, 6 + k), row, 2) + 0.5) - 0.5;
        let r = mix(0.007, 0.017, h.w);
        let d = length(vec2f(across, along) * vec2f(0.14, 3.0) * vec2f(1.0, 0.72)) * (1.0 + 0.25 * fine);
        ring += 1.1 * exp(-d * d / (r * r * 5.0));
        knot = max(knot, ease(r, r * 0.72, d));
        knot_rings += (0.5 + 0.5 * cos(d * 2100.0)) * ease(r, r * 0.5, d);
    }

    let clean = cell_value(vec2i(j, 8), row, 3);
    let porous = cell_value(vec2i(j, 9), row, 3);
    var late = fract(ring * mix(5.0, 10.0, h.w));
    late = ease(0.1, 0.88, late) * (1.0 - ease(0.92, 1.0, late));
    late *= mix(0.3, 1.0, ease(-0.25, 0.3, hills(vec2f(x * 2.0, y * 4.0), vec2i(64, 4), seed + 4))) * mix(0.5, 2.0, clean);
    let f1 = hills(vec2f(x * 34.0, y * 16.0), vec2i(64, 16), seed + 5);
    let f2 = hills(vec2f(x * 17.0, y * 7.0), vec2i(64, 7), seed + 6);
    let f3 = hills(vec2f(x * 60.0, y * 60.0), vec2i(64, 60), seed + 7);
    let split = ease(0.030, 0.0, abs(x - mix(0.15, 0.85, h.z) - bend * 0.06 - wave * 0.02))
        * ease(0.02, 0.22, hills(vec2f(0.2, y * 5.0), vec2i(64, 5), seed + 8));
    let w = scatter(vec2f(x * 6.0, y * 128.0), vec2i(64, 128), seed + 9);
    var pore = ease(0.34 * w.z - 0.06, 0.12 * w.z, w.x) * step(mix(0.99, 0.86, porous * porous), w.z);
    let v = scatter(vec2f(x * 12.0, y * 256.0), vec2i(64, 256), seed + 10);
    pore = max(pore, 0.6 * ease(0.3, 0.12, v.x) * step(mix(1.0, 0.90, porous), v.z));
    var saw = 0.5;
    if j % 5 == 2 {
        saw = 0.5 + 0.5 * sin((y * 3.0 + x * 0.012 + fine * 0.004) * 6.2831 / 0.0165);
    }
    let edge = ease(0.0055, 0.0, min(x, 1.0 - x) * 0.14 + fine * 0.004 + f3 * 0.003);

    let height = -late * 0.00055 + f1 * 0.0011 + f2 * 0.0010 + f3 * 0.0004 - split * 0.0016 - knot * 0.0008 + knot_rings * 0.0003
        + (saw - 0.5) * 0.00022 - pore * 0.0032 - edge * 0.0018 + (x - 0.5) * (x - 0.5) * 0.0014 * (h.x - 0.4);
    let bright = 0.55 - late * 0.125 + (f1 * 0.30 + f2 * 0.30) * mix(1.25, 0.55, clean) + f3 * 0.14 - split * 0.26 - knot * 0.12
        - knot_rings * 0.06 + (saw - 0.5) * 0.035 - pore * 0.30 - edge * 0.16 + wave * 0.10;
    return vec4f(height, bright, pore, 1.0);
}

/// Smooth cast concrete, 3 m: sand, a trace of plywood grain, air pores in two sizes.
@fragment
fn cast_concrete(in: Sheet) -> @location(0) vec4f {
    let t = in.uv;
    let soft = rough_hills(t, 11, 5, 9);
    let sand = rough_hills(t, 120, 3, 17);
    let grain = hills(t * vec2f(210.0, 12.0), vec2i(210, 12), 31) * 0.6 + hills(t * vec2f(420.0, 30.0), vec2i(420, 30), 32) * 0.4;
    let q = t + vec2f(hills(t * 70.0, vec2i(70), 51), hills(t * 70.0, vec2i(70), 52)) * 0.0035;
    let a = scatter(q * 52.0, vec2i(52), 5);
    let b = scatter(q * 130.0, vec2i(130), 6);
    let r = mix(0.04, 0.17, a.z * a.z);
    var pore = ease(r, r * 0.55, a.x) * step(0.70, fract(a.z * 7.3));
    pore = max(pore, 0.7 * ease(0.24, 0.1, b.x) * step(0.86, b.z));
    let height = soft * 0.0024 + sand * 0.0017 + grain * 0.00035 - pore * 0.0042;
    return vec4f(height, 0.54 + soft * 0.30 + sand * 0.34 + grain * 0.10 - pore * 0.34, pore, 1.0);
}

/// Dirt, 3 m. Red a ragged cloud, green short broken vertical dashes, blue spots, alpha the distance to a crack.
@fragment
fn dirt(in: Sheet) -> @location(0) vec4f {
    let t = in.uv;
    let cloud = rough_hills(t, 6, 7, 1);
    let sway = hills(t * vec2f(14.0, 8.0), vec2i(14, 8), 71) * 0.006 + hills(t * vec2f(60.0, 30.0), vec2i(60, 30), 72) * 0.0014;
    let q = t + vec2f(sway, 0.0);
    let dashes = hills(q * vec2f(64.0, 5.0), vec2i(64, 5), 3) * 0.52 + hills(q * vec2f(140.0, 13.0), vec2i(140, 13), 4) * 0.62
        + hills(q * vec2f(290.0, 31.0), vec2i(290, 31), 5) * 0.48 + rough_hills(t, 26, 4, 61) * 0.55;
    let p = t + vec2f(hills(t * 90.0, vec2i(90), 21), hills(t * 90.0, vec2i(90), 22)) * 0.003;
    let w = scatter(p * 38.0, vec2i(38), 23);
    let v = scatter(p * 100.0, vec2i(100), 24);
    let spots = max(ease(0.30 * w.z, 0.13 * w.z, w.x) * step(0.55, w.z), 0.75 * ease(0.26, 0.1, v.x) * step(0.78, v.z));
    let e = scatter((t + vec2f(rough_hills(t, 9, 5, 41), rough_hills(t, 9, 5, 47)) * 0.10) * 6.0, vec2i(6), 33);
    return saturate(vec4f(cloud * 1.15 + 0.5, dashes * 0.80 + 0.5, spots, (e.y - e.x) * 6.0));
}

// Stones and road have three layers of points strewn about, written out one by one. An Adreno 830 (E031.47.18.56) refused to
// compile them when they called scatter() in a loop, which none of the other shaders here does.

/// The one that is higher. x: height, y: shade, z: what it is.
fn upper(a: vec3f, b: vec3f) -> vec3f {
    return select(a, b, b.x > a.x);
}

/// `n` stones across. `least`: how many cells stay empty.
fn stone_layer(t: vec2f, n: i32, size: f32, seed: i32, least: f32) -> vec3f {
    let w = scatter(t * f32(n), vec2i(n), seed);
    let r = mix(0.36, 0.62, fract(w.z * 5.1));
    let e = min((w.y - w.x) * 1.5, 1.0 - w.x / r) * step(least, w.z);
    let g = saturate(e * 2.2);
    let h = sqrt(g * (2.0 - g)) * size * 0.021 * (0.7 + 0.5 * fract(w.z * 3.3));
    return vec3f(h, fract(w.z * 17.7), 1.0);
}

/// Stones, 1.5 m: gravel on roofs as it is, the stone in worn concrete at a smaller scale.
@fragment
fn stones(in: Sheet) -> @location(0) vec4f {
    let t = in.uv + vec2f(rough_hills(in.uv, 30, 3, 1), rough_hills(in.uv, 30, 3, 2)) * 0.018;
    var top = upper(vec3f(0.0, 0.3, 0.0), stone_layer(t, 30, 1.0, 11, 0.30));
    top = upper(top, stone_layer(t, 56, 0.62, 18, 0.12));
    top = upper(top, stone_layer(t, 104, 0.36, 25, 0.12));
    let f = rough_hills(in.uv, 150, 2, 40);
    let bright = mix(0.22, 0.32 + 0.52 * top.y + f * 0.3, top.z) * mix(0.45, 1.0, ease(0.0, 0.009, top.x));
    return vec4f(top.x + f * 0.0010, bright, top.z, 1.0);
}

/// `n` stones across. `radius`: of the smallest and the largest in cells, then what picks one.
fn road_layer(t: vec2f, n: i32, size: f32, seed: i32, least: f32, radius: vec3f, mask: f32) -> vec3f {
    let w = scatter(t * f32(n), vec2i(n), seed);
    let r = mix(radius.x, radius.y, fract(w.z * radius.z));
    let e = min((w.y - w.x) * 1.4, 1.0 - w.x / r) * step(least, w.z);
    let g = ease(0.0, 0.36, e);
    let h = g * size * (0.80 + 0.30 * fract(w.z * 3.3));
    return vec3f(select(0.0, h, g > 0.02), fract(w.z * 17.7), mask);
}

/// Road, 1.2 m: stones rolled flat into a dark binder, most of them small, and a few large chippings.
/// The mask is 0 in the binder, .5 on a small stone, 1 on a chipping.
@fragment
fn road(in: Sheet) -> @location(0) vec4f {
    let t = in.uv + vec2f(rough_hills(in.uv, 40, 2, 1), rough_hills(in.uv, 40, 2, 2)) * 0.010;
    let small = vec3f(0.34, 0.56, 5.1);
    var top = upper(vec3f(0.0), road_layer(t, 27, 1.0, 31, 0.22, vec3f(0.15, 0.25, 7.3), 1.0));
    top = upper(top, road_layer(t, 84, 0.74, 42, 0.10, small, 0.5));
    top = upper(top, road_layer(t, 176, 0.46, 53, 0.10, small, 0.5));
    let f = rough_hills(in.uv, 160, 2, 40);
    let bright = mix(0.17 + f * 0.16, 0.34 + 0.42 * top.y + f * 0.24, ease(0.05, 0.5, top.x));
    return vec4f(top.x * 0.0034 + f * 0.0009, bright, top.z, 1.0);
}

/// Rough grass, 1.5 m: tufts of bent blades lying over each other. The mask marks the dead ones, which are the color of straw.
@fragment
fn grass(in: Sheet) -> @location(0) vec4f {
    var height = 0.0;
    var shade = 0.0;
    var dead = 0.0;
    let dry_patch = rough_hills(in.uv, 5, 3, 60);
    for (var l = 0; l < 3; l++) {
        let n = for_layer(l, 10.0, 15.0, 23.0);
        let period = vec2i(i32(n));
        let p = in.uv * n;
        let cell = 1.5 / n;
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let c = vec2i(floor(p)) + vec2i(x, y);
                let s = 71 + l * 40;
                let o = (p - vec2f(c) - vec2f(cell_value(c, period, s), cell_value(c, period, s + 1))) * cell;
                if dot(o, o) > 0.03 {
                    continue;
                }
                let dry = cell_value(c, period, s + 2);
                for (var k = 0; k < 8; k++) {
                    let a = (f32(k) + cell_value(c, period, s + 4 + k) * 1.6) * 0.7854;
                    let q = cell_value(c, period, s + 14 + k);
                    let long = mix(0.05, 0.155, q) * select(1.0, 0.62, l == 2);
                    let d = vec2f(cos(a), sin(a));
                    let u = dot(o, d);
                    if u < 0.0 || u > long {
                        continue;
                    }
                    let side = dot(o, vec2f(-d.y, d.x));
                    let middle = (q - 0.5) * 9.0 * u * u;
                    let t = u / long;
                    let e = abs(side - middle);
                    let w = 0.0034 * (1.0 - t * t) * (0.7 + 0.6 * cell_value(c, period, s + 24 + k));
                    if e > w {
                        continue;
                    }
                    let z = 0.006 * f32(2 - l) + 0.052 * q * sin(t * 2.3) + 0.003 * (1.0 - e / w) + 0.01 * dry;
                    if z > height {
                        height = z;
                        shade = (0.30 + 0.70 * sqrt(t)) * (0.55 + 0.75 * cell_value(c, period, s + 34 + k));
                        shade *= 1.0 - 0.35 * step(side, middle);
                        dead = step(0.60 + dry_patch * 0.9, dry * 0.55 + 0.5 * cell_value(c, period, s + 44 + k));
                    }
                }
            }
        }
    }
    let f = rough_hills(in.uv, 90, 3, 41);
    return vec4f(height * 0.55 + f * 0.0015, select(0.14 + f * 0.16, shade * 0.80, height > 0.0), dead, 1.0);
}

fn inverse_cells(uv: vec2f, n: i32, seed: i32) -> f32 {
    return 1.0 - (scatter(uv * f32(n), vec2i(n), seed).x * 0.6 + scatter(uv * f32(n * 2), vec2i(n * 2), seed + 20).x * 0.27
        + scatter(uv * f32(n * 4), vec2i(n * 4), seed + 40).x * 0.13);
}

/// For clouds and other weather: billows, small curls, wide areas, and plain random values.
@fragment
fn billows(in: Sheet) -> @location(0) vec4f {
    let soft = rough_hills(in.uv, 4, 7, 1) * 1.1 + 0.5;
    let wide = rough_hills(in.uv, 3, 5, 55) * 1.3 + 0.5;
    return saturate(vec4f(soft * 0.62 + inverse_cells(in.uv, 5, 3) * 0.5 - 0.08, inverse_cells(in.uv, 14, 90), wide,
        cell_value(vec2i(in.pixel.xy), vec2i(4096), 9)));
}

// ---- from a relief to what is kept

@group(0) @binding(0) var relief: texture_2d<f32>;
/// Meters that the relief measures.
override ACROSS = 3.0;
override UP = 3.0;
/// The steepest slope that can be told apart.
override STEEPEST = 0.55;
/// The relief ends at its sides instead of coming round.
override ENDS = false;

/// Red and green carry the slope, blue the brightness, alpha the mask.
@fragment
fn to_slope(in: Sheet) -> @location(0) vec4f {
    let n = vec2i(textureDimensions(relief));
    let here = vec2i(in.pixel.xy);
    var left = here.x - 1;
    var right = here.x + 1;
    if ENDS {
        left = max(left, 0);
        right = min(right, n.x - 1);
    }
    let a = textureLoad(relief, vec2i((left + n.x) % n.x, here.y), 0).r;
    let b = textureLoad(relief, vec2i(right % n.x, here.y), 0).r;
    let c = textureLoad(relief, vec2i(here.x, (here.y - 1 + n.y) % n.y), 0).r;
    let d = textureLoad(relief, vec2i(here.x, (here.y + 1) % n.y), 0).r;
    let slope = vec2f(b - a, d - c) * vec2f(n) / vec2f(ACROSS, UP) * 0.5;
    let k = textureLoad(relief, here, 0);
    return saturate(vec4f(slope / STEEPEST * 0.5 + 0.5, k.g, k.b));
}
