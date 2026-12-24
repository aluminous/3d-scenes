// What the passes before the scene have worked out, and how to look it up: the surface, the yacht, light and shadow.

@group(1) @binding(0) var surf: texture_2d<f32>;     // height, slope x, slope z, squeeze (1 flat, 0 folding over)
@group(1) @binding(1) var shift: texture_2d<f32>;    // sideways shift of the water that ended up here
@group(1) @binding(2) var foam_map: texture_2d<f32>; // foam on the surface, air stirred into the water, wet ground
@group(1) @binding(3) var flow: texture_2d<f32>;     // coarse currents
@group(1) @binding(4) var caustics: texture_2d<f32>; // sunlight under water, see caustic.wgsl
@group(1) @binding(5) var shadow_map: texture_depth_2d; // of the yacht
@group(1) @binding(6) var cast_map: texture_depth_2d;   // of whatever else stands out of the water
@group(1) @binding(7) var sunk_map: texture_depth_2d;   // of the things in the water, along frame.ray
@group(1) @binding(8) var seen: texture_2d_array<f32>;  // things as seen 0 through the cut faces, 1 through flat water, 2 mirrored by it
@group(1) @binding(9) var seen_at: texture_2d_array<f32>; // how far behind the surface they are, and how much of the pixel they fill

fn level(x: vec2f) -> f32 {
    return textureSampleLevel(surf, clamped, on_map(x), 0.0).x;
}

// ------------------------------------------------------------------ the yacht as a distance field, for rays to find it

fn boat_distance(q: vec3f) -> f32 { // q in the frame of the yacht. Exact inside the field, a little too much outside
    let away = max(max(frame.field_min - q, q - frame.field_min - frame.field_size), vec3f(0.0));
    return length(away) + textureSampleLevel(boat_field, clamped, saturate((q - frame.field_min) / frame.field_size), 0.0).r;
}
fn boat_normal(q: vec3f, w: f32) -> vec3f { // averaged over a width w, in block space
    let e = vec2f(w, -w);
    let n = e.xyy * boat_distance(q + e.xyy) + e.yyx * boat_distance(q + e.yyx) + e.yxy * boat_distance(q + e.yxy) + e.xxx * boat_distance(q + e.xxx);
    return normalize((vec4f(n, 0.0) * frame.to_boat).xyz + 1e-6);
}
fn field_span(ro: vec3f, rd: vec3f) -> vec2f { // where a ray enters and leaves the field: nowhere if x > y
    let i = 1.0 / rd;
    let a = (frame.field_min - ro) * i;
    let b = (frame.field_min + frame.field_size - ro) * i;
    let n = min(a, b);
    let f = max(a, b);
    return vec2f(max(max(n.x, n.y), max(n.z, 0.0)), min(f.x, min(f.y, f.z)));
}

struct Meeting {
    t: f32,     // how far along, or 1e9
    cover: f32, // how much of the cone the boat fills
    q: vec3f,   // where on the boat
}
/// The boat as met by a thin cone of light (block space) that starts w wide and widens by 'grow' per unit.
fn meet_boat(ro: vec3f, rd: vec3f, far: f32, w: f32, grow: f32) -> Meeting {
    var met = vec4f(vec3f(0.0), 1e9); // where, and how far along
    let o = (frame.to_boat * vec4f(ro, 1.0)).xyz;
    let d = (frame.to_boat * vec4f(rd, 0.0)).xyz;
    let span = field_span(o, d);
    if span.x >= span.y {
        return Meeting(met.w, 0.0, met.xyz);
    }
    let end = min(span.y, far);
    var t = span.x;
    var best = 1.0;
    for (var i = 0; i < 26; i++) {
        if t > end {
            break;
        }
        let p = o + d * t;
        let s = textureSampleLevel(boat_field, clamped, (p - frame.field_min) / frame.field_size, 0.0).r;
        let wide = clamp(w + grow * t, 0.004, 0.07);
        let touch = max(0.005, 0.2 * wide); // or it would slip through the thin roof
        let k = max(s - touch, 0.0) / wide;
        if k < best {
            best = k;
            met = vec4f(p, t);
        }
        if s < touch {
            break;
        }
        t += max(s, 0.012);
    }
    return Meeting(met.w, 1.0 - ramp(0.0, 1.0, best), met.xyz);
}
/// How much of the sun the boat lets through towards a point, with a soft edge.
fn boat_shade(p: vec3f) -> f32 {
    let o = (frame.to_boat * vec4f(p, 1.0)).xyz;
    let d = (frame.to_boat * vec4f(frame.sun, 0.0)).xyz;
    let span = field_span(o, d);
    if span.x >= span.y {
        return 1.0;
    }
    var t = span.x;
    var past = 1.0;
    for (var i = 0; i < 14; i++) {
        if t > span.y {
            break;
        }
        let s = textureSampleLevel(boat_field, clamped, (o + d * t - frame.field_min) / frame.field_size, 0.0).r;
        past = min(past, 0.5 + 0.5 * s / 0.022);
        if past <= 0.0 {
            return 0.0;
        }
        t += clamp(s, 0.03, 0.4);
    }
    return past * past * (3.0 - 2.0 * past);
}

// ------------------------------------------------------------------ light in the air

/// What a ray sees when it leaves the scene: a soft studio sky. d in world space.
fn sky_world(d: vec3f, sunny: f32) -> vec3f {
    let c = mix(mix(frame.horizon, frame.zenith, pow(saturate(d.y), 0.65)), frame.ground, ramp(0.05, -0.8, d.y));
    let k = max(dot(d, frame.sun_world), 0.0);
    return c + frame.glow * (0.22 * pow(k, 4.0) + 0.6 * pow(k, 40.0)) * sunny;
}
fn sky(d: vec3f) -> vec3f {
    return sky_world(frame.to_world * d, 1.0);
}
/// The same sky for reflections: a bright band low down gives waves their shape.
fn sky_mirror(d: vec3f) -> vec3f {
    let w = frame.to_world * d;
    return sky_world(w, 0.45) * (0.55 + 2.1 * exp(-abs(w.y - 0.12) * 4.2));
}
/// Soft light on a surface facing n.
fn sky_light(n: vec3f) -> vec3f {
    let y = (frame.to_world * n).y;
    return mix(frame.sky_side, select(frame.sky_down, frame.sky_up, y > 0.0), abs(y));
}
/// Reflection of the sun: GGX without Fresnel, times the cosine. a: roughness
fn glint(n: vec3f, v: vec3f, a: f32) -> f32 {
    let nh = max(dot(n, normalize(v + frame.sun)), 0.0);
    let nl = max(dot(n, frame.sun), 0.0);
    let nv = max(dot(n, v), 0.02);
    let a2 = a * a;
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let g = nl / (nl * (1.0 - a * 0.5) + a * 0.5) / (nv * (1.0 - a * 0.5) + a * 0.5);
    return a2 / (PI * d * d) * g * 0.25;
}

/// How much light gets past, averaged over eight places around one on a shadow map.
fn past(map: texture_depth_2d, c: vec3f, soft: f32) -> f32 {
    return (textureSampleCompareLevel(map, shade, c.xy + soft * vec2f(0.125, 0.375), c.z)
        + textureSampleCompareLevel(map, shade, c.xy + soft * vec2f(-0.125, -0.375), c.z)
        + textureSampleCompareLevel(map, shade, c.xy + soft * vec2f(0.625, -0.125), c.z)
        + textureSampleCompareLevel(map, shade, c.xy + soft * vec2f(-0.375, 0.625), c.z)
        + textureSampleCompareLevel(map, shade, c.xy + soft * vec2f(-0.625, -0.625), c.z)
        + textureSampleCompareLevel(map, shade, c.xy + soft * vec2f(-0.875, 0.125), c.z)
        + textureSampleCompareLevel(map, shade, c.xy + soft * vec2f(0.375, -0.875), c.z)
        + textureSampleCompareLevel(map, shade, c.xy + soft * vec2f(0.875, 0.875), c.z)) * 0.125;
}
fn off_map(c: vec3f) -> bool {
    return any(abs(c - 0.5) > vec3f(0.4995));
}
/// Shadows of what stands out of the water. soft: how wide their edges are, as a share of the map
fn cast_at(p: vec3f, soft: f32) -> f32 {
    let c = (frame.to_cast * vec4f(p, 1.0)).xyz;
    if off_map(c) {
        return 1.0;
    }
    return past(cast_map, vec3f(c.xy, c.z - 0.0012), soft);
}
/// How much sun gets past everything in the air. pixel: its size at p
fn sun_at(p: vec3f, n: vec3f, pixel: f32) -> f32 {
    var light = 1.0;
    if (frame.things & 2) != 0 {
        light = cast_at(p + n * 0.02, 0.0012);
    }
    let c = (frame.to_shadow * vec4f(p + n * 0.012, 1.0)).xyz;
    if off_map(c) {
        return light;
    }
    // Averaged over the whole pixel, or the shadow of a thin handrail falls apart into dashes
    let wide = min(pixel, 0.05);
    let soft = max(1.1 / f32(textureDimensions(shadow_map).x), 0.14 * wide); // the map is 3.8 wide
    return light * past(shadow_map, vec3f(c.xy, c.z - 0.0006 - 0.06 * wide), soft);
}

// ------------------------------------------------------------------ light under water

/// Sunlight through the surface, focused by the waves.
fn caustic(p: vec3f, lod: f32) -> f32 {
    let uv = on_map(p.xz - frame.ray.xz * (p.y / frame.ray.y));
    let e = smoothstep(vec2f(0.0), vec2f(0.015), min(uv, 1.0 - uv));
    return textureSampleLevel(caustics, clamped, uv, lod).r * e.x * e.y;
}
/// Sunlight that entered through the cut face across x, and how far it has come.
fn across(p: vec3f) -> vec2f {
    let side = sign(frame.sun.x) * HALF;
    let t = (p.x - side) / frame.ray_x.x;
    let e = p - frame.ray_x * t;
    let v = ramp(0.02, -0.05, e.y) * ramp(HALF, HALF - 0.05, abs(e.z)) * ramp(0.0, 0.08, e.y - land(vec2f(side, e.z)));
    let dance = textureSampleLevel(caustics, clamped, fract(e.zy * 0.085 + 0.31) * 0.8 + 0.1, 1.5 + 3.0 / (1.0 + t)).r;
    return vec2f(v * (0.35 + 0.65 * min(dance, 3.0)), t);
}
/// Soft light in the water from the sky and through the cut faces.
fn ambient(p: vec3f) -> vec3f {
    let k = frame.absorb + frame.scatter;
    let s = exp(-k * (HALF - p.x) * 1.2) + exp(-k * (HALF - p.z) * 1.2) + 0.45 * exp(-k * (HALF + p.x) * 1.2);
    return frame.sky_up * exp(-k * max(-p.y, 0.0) * 1.25) * 0.8 + frame.sky_side * s * frame.sides;
}
/// How much of the sunlight in the water gets past the things in it. The waves blur the shadows: more, the longer they are.
fn sunk_at(p: vec3f, soft: f32) -> f32 {
    let c = (frame.to_sunk * vec4f(p, 1.0)).xyz;
    if off_map(c) {
        return 1.0;
    }
    return past(sunk_map, vec3f(c.xy, c.z - 0.0015), soft);
}

// ------------------------------------------------------------------ sand

/// Lightness of the grains, slope along both axes, and wind ripples. The map covers 1.6 units, and again 2.7 units turned
/// round, so that it does not visibly repeat.
fn sand_mix(a: vec4f, b: vec4f) -> vec4f {
    return vec4f(a.x + 0.7 * (b.x - 0.5), a.yz - 0.5 + 0.6 * (b.zy - 0.5), a.w);
}
fn sand_lod(at: vec2f, lod: f32) -> vec4f { // 'lod' is for a map of 1024 to the unit
    return sand_mix(textureSampleLevel(sand_map, slanted, at / 1.6, max(lod - 0.68, 0.0)), textureSampleLevel(sand_map, slanted, at.yx / 2.7 + 0.37, max(lod - 1.43, 0.0)));
}
fn sand_grad(at: vec2f, dx: vec2f, dy: vec2f) -> vec4f { // or say how far apart pixels are on the sand
    return sand_mix(textureSampleGrad(sand_map, slanted, at / 1.6, dx / 1.6, dy / 1.6), textureSampleGrad(sand_map, slanted, at.yx / 2.7 + 0.37, dx.yx / 2.7, dy.yx / 2.7));
}
fn sand_colour(light: f32, wet: f32) -> vec3f { // light: of the grains, 0.5 on average
    let c = mix(vec3f(0.42, 0.29, 0.17), vec3f(0.98, 0.90, 0.76), saturate(0.72 + 0.95 * (light - 0.5)));
    return c * mix(vec3f(1.0), 0.40 + 0.24 * c, wet); // water between the grains darkens it and deepens the colour
}
