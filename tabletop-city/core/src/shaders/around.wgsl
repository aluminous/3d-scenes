// What a surface knows of its surroundings: shadows, buildings nearby, reflections, haze.

@group(1) @binding(3) var tiled: sampler;
@group(1) @binding(4) var smooth_edge: sampler;
@group(1) @binding(5) var shade_sampler: sampler_comparison;
@group(1) @binding(6) var noise_map: texture_3d<f32>;
@group(1) @binding(7) var near_map: texture_depth_2d;
@group(1) @binding(8) var far_map: texture_depth_2d;
@group(1) @binding(9) var mirrored_sky: texture_2d<f32>;
@group(1) @binding(10) var height_map: texture_2d<f32>;
@group(1) @binding(11) var shore_map: texture_2d<f32>;
// of materials
@group(1) @binding(12) var maps: sampler;
@group(1) @binding(13) var colour_map: texture_2d_array<f32>;
@group(1) @binding(14) var finish_map: texture_2d_array<f32>;
@group(1) @binding(15) var relief_map: texture_2d_array<f32>;
@group(1) @binding(16) var lamp_map: texture_2d<f32>;

// The pixel that is being painted, how far away the surface is there, along the line of sight, and how much further to the right
// and below.
var<private> pixel: vec2f;
var<private> away: f32;
var<private> slope: vec2f;
// `clip` as `Point` has it.
fn begin_pixel(clip: vec4f) {
    pixel = clip.xy;
    away = 1. / clip.w;
    slope = vec2f(dpdx(away), dpdy(away));
}

fn noise(p: vec3f) -> vec4f {
    return textureSampleLevel(noise_map, tiled, p, 0.);
}

// How bright the rim of the circle is here in which a new look spreads.
var<private> rim: f32;
// 0 paper, 1 realistic.
fn look_at(p: vec3f) -> f32 {
    rim = 0.;
    if frame.look_out == frame.look_in {
        // no circle is under way
        return frame.look_in;
    }
    let d = length(p.xz - frame.wipe.xy) + p.y * .4 + 16. * sin(p.x * .021) * sin(p.z * .017);
    let inside = 1. - rise(frame.wipe.z - 14., frame.wipe.z, d);
    rim = frame.wipe.w * exp(-abs(d - frame.wipe.z) / 9.);
    return mix(frame.look_out, frame.look_in, inside);
}

fn sunlit(map: texture_depth_2d, p: vec3f, spread: f32) -> f32 {
    // a map says nothing of what lies past its far end, and when the sun is low that begins well inside its outline
    if p.z >= 1. {
        return 1.;
    }
    var s = textureSampleCompareLevel(map, shade_sampler, p.xy, p.z) * .2;
    // eight more in a ring, by turns further out and closer in
    var way = vec2f(.92106, .38942) * spread;
    for (var i = 0; i < 8; i++) {
        let r = select(.75, 1.35, (i & 1) == 0);
        s += textureSampleCompareLevel(map, shade_sampler, p.xy + way * r, p.z) * .1;
        way = vec2f(way.x - way.y, way.x + way.y) * .70711;
    }
    return s;
}
// 1 in the sun, 0 in the shadow of something.
fn shadow(p: vec3f, n: vec3f) -> f32 {
    let off = n * (1. + 1.6 * (1. - saturate(dot(n, frame.sun))));
    let a = (frame.near_shade * vec4f(p + off * frame.shade_step.x, 1.)).xyz;
    let e = abs(a.xy - .5);
    let w = rise(.5, .45, max(e.x, e.y));
    var far = 1.;
    var near = 1.;
    if w < 1. {
        let b = (frame.far_shade * vec4f(p + off * frame.shade_step.y, 1.)).xyz;
        let f = abs(b.xy - .5);
        if max(f.x, f.y) < .5 {
            far = sunlit(far_map, b, frame.shade_spread.y);
        }
    }
    if w > 0. {
        near = sunlit(near_map, a, frame.shade_spread.x);
    }
    return mix(far, near, w);
}
fn cloud_shadow(p: vec3f) -> f32 {
    let q = (p.xz - frame.sun.xz / max(frame.sun.y, .2) * p.y) / 5200. + vec2f(frame.time * .0011, frame.time * .0004);
    return 1. - .42 * rise(.47, .62, noise(vec3f(q, .5)).r) * (1. - frame.night);
}

// Heights in metres: of what stands here, of the buildings around on average, of the ground.
fn heights_at(p: vec2f) -> vec3f {
    let uv = (p - frame.heights.xy) * frame.heights.zw;
    return textureSampleLevel(height_map, smooth_edge, uv, 0.).rgb * 360.;
}
// Distance inland in metres, and whether the shore is natural.
fn shore_at(p: vec2f) -> vec2f {
    let uv = (p - frame.shore.xy) * frame.shore.zw;
    return textureSampleLevel(shore_map, smooth_edge, uv, 0.).rg * vec2f(330., 1.);
}
// How much of the sky is left between the buildings.
fn openness(p: vec3f, n: vec3f) -> f32 {
    let k = heights_at(p.xz + n.xz * 14.);
    let o = saturate((k.g * 1.15 - (p.y - k.b)) / (k.g + 9.));
    return 1. - .68 * o * o * (1.2 - .2 * o);
}
fn mirrored(r: vec3f, blur: f32) -> vec3f {
    let uv = vec2f(fract(atan2(r.x, -r.z) / 6.2831853), asin(clamp(r.y, -1., 1.)) / 3.14159 + .5);
    return textureSampleLevel(mirrored_sky, sky_sampler, uv, blur * 6.).rgb;
}
// How much the haze hides at this distance.
fn thickness_over(metres: f32) -> f32 {
    let far = metres - frame.haze.x;
    if far <= 0. {
        return 0.;
    }
    return saturate(1. - exp(-pow(far / frame.haze.y, 1.25) * 1.9));
}
fn thickness(p: vec3f) -> f32 {
    return thickness_over(length(frame.eye - p));
}
fn haze(c: vec3f, p: vec3f, to_eye: vec3f, look: f32) -> vec3f {
    let k = thickness(p);
    if k <= 0. {
        return c;
    }
    let there = vec3f(-to_eye.x, max(-to_eye.y, .015), -to_eye.z);
    return mix(c, sky_gradient(normalize(there), look), k);
}
// How strongly a surface of this roughness gleams when its normal is this close to the ideal one.
fn gleam(nh: f32, rough: f32) -> f32 {
    let r = rough * rough;
    let a = r * r;
    let d = nh * nh * (a - 1.) + 1.;
    return a / (3.14159 * d * d + 1e-5);
}
