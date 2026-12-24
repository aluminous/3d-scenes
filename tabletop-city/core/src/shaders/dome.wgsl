// The sky behind everything, and the small picture of it that surfaces mirror.

struct Ray {
    @builtin(position) clip: vec4f,
    @location(0) d: vec3f,
}
// `to_clip` holds the way back here: from corners of the picture to directions.
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Ray {
    let p = vec2f(f32(i & 1u) * 4. - 1., f32(i >> 1u) * 4. - 1.);
    let d = to_clip * vec4f(p, 1., 1.);
    return Ray(vec4f(p, 1., 1.), d.xyz / d.w);
}

fn star(p: vec3f) -> f32 {
    return fract(sin(dot(p, vec3f(12.9898, 78.233, 37.719))) * 43758.5);
}
@fragment
fn fs(ray: Ray) -> @location(0) vec4f {
    if frame.map > 0u {
        return vec4f(.03, .05, .09, 0.);
    }
    var d = normalize(ray.d);
    d = normalize(vec3f(d.x, d.y + .042, d.z));
    var c = sky(vec3f(d.x, max(d.y, .004), d.z), frame.sky_look, frame.drift);
    if frame.night > .01 && d.y > 0. {
        if star(floor(d * 190.)) >= .9965 {
            let f = fract(d * 190.) - .5;
            let clear = 1. - clouds_at(d, frame.drift).a;
            c += exp(-dot(f, f) * 26.) * frame.night * .8 * clear * rise(.03, .25, d.y);
        }
    }
    return vec4f(c, 0.);
}

struct Flat {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
}
@vertex
fn vs_mirrored(@builtin(vertex_index) i: u32) -> Flat {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Flat(vec4f(uv * 2. - 1., 0., 1.) * vec4f(1., -1., 1., 1.), uv);
}
@fragment
fn fs_mirrored(p: Flat) -> @location(0) vec4f {
    let turn = p.uv.x * 6.2831853;
    let up = (p.uv.y - .5) * 3.14159;
    let d = vec3f(sin(turn) * cos(up), sin(up), -cos(turn) * cos(up));
    let c = sky(normalize(vec3f(d.x, max(d.y, .02), d.z)), frame.sky_look, 0.);
    return vec4f(min(c, vec3f(6.)), 1.);
}
