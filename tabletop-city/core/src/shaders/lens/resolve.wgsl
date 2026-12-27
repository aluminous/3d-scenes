// Puts the occlusion into the picture, lets water mirror what stands behind it, and works out how blurred each pixel
// will be: the alpha of the result, negative in front of what is sharp.
@group(0) @binding(2) var colour: texture_2d<f32>;
@group(0) @binding(3) var distances: texture_2d<f32>;
@group(0) @binding(4) var occlusion: texture_2d<f32>;
@group(0) @binding(5) var noise_map: texture_3d<f32>;
@group(0) @binding(6) var tiled: sampler;

fn noise(p: vec3f) -> vec4f {
    return textureSampleLevel(noise_map, tiled, p, 0.);
}
// Where in the picture a place in the camera's space appears.
fn shown(p: vec3f) -> vec2f {
    return (p.xy / (-p.z * lens.spread) - lens.shift) * .5 + .5;
}
fn metres(uv: vec2f) -> f32 {
    return distance_in(distances, uv);
}

// The picture with what the water at this pixel mirrors. `strength` is how much it does.
fn mirror(c: vec3f, uv: vec2f, z: f32, strength: f32) -> vec3f {
    let p = seen(uv, z);
    let world = (lens.to_world * vec4f(p, 1.)).xyz;
    let n = waves(world.xz, lens.time, .22, .8 + z * .0025);
    let r = reflect(normalize(p), normalize((vec4f(n, 0.) * lens.to_world).xyz));
    var hit = vec2f(0.);
    var found = 0.;
    var gap = 0.;
    var t = 5.;
    var before = 0.;
    for (var i = 0; i < 34; i++) {
        let q = p + r * t;
        var u = shown(q);
        if u.x < 0. || u.x > 1. || u.y > 1. || u.y < 0. {
            break;
        }
        let behind = -q.z - metres(u);
        if behind > 0. && behind < 8. + t * .3 {
            // the ray has just gone behind something: find the spot where it did
            var a = before;
            var b = t;
            for (var k = 0; k < 5; k++) {
                let h = (a + b) * .5;
                let m = p + r * h;
                let v = shown(m);
                if -m.z > metres(v) {
                    b = h;
                    u = v;
                } else {
                    a = h;
                }
            }
            hit = u;
            gap = -(p + r * b).z - metres(u);
            found = (1. - rise(.8, 1., max(abs(u.x - .5) * 2., u.y))) * (1. - rise(250., 700., t));
            break;
        }
        before = t;
        t *= 1.135;
    }
    if found <= 0. {
        return c;
    }
    // Water sees a bridge from below: where the picture shows its upper side, or the ray slips in under its edge,
    // mirror a shaded underside instead.
    var h = read(colour, hit).rgb;
    let e = pixel(distances);
    let a = seen(hit, metres(hit));
    let right = hit + vec2f(e.x, 0.);
    let above = hit + vec2f(0., e.y);
    let m = normalize(cross(seen(right, metres(right)) - a, seen(above, metres(above)) - a));
    let up = vec3f(lens.to_world[0].y, lens.to_world[1].y, lens.to_world[2].y);
    let high = (lens.to_world * vec4f(a, 1.)).y - world.y;
    let top = max(rise(.5, .85, dot(m, up)), rise(.5, 1.4, gap)) * rise(2.5, 5., high) * (1. - rise(700., 1500., z));
    h = mix(h, dot(h, vec3f(.33)) * vec3f(.27, .34, .4), top);
    return mix(c, h, found * clamp(strength * 1.5 + .16, 0., .85));
}

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let first = read(colour, p.uv);
    if lens.map > 0u {
        return vec4f(first.rgb, 0.);
    }
    var c = first.rgb;
    let z = metres(p.uv);
    let blur = lens.blur;
    var spot = blur * .2;
    if z < lens.sky {
        let near = select(mix(read(occlusion, p.uv).r, 1., rise(1400., 3200., z)), 1., lens.shaded > 0u);
        // water and bright things are hardly shaded
        var open = select(near, mix(1., near, .3), first.a > 0.);
        open = mix(open, 1., clamp(dot(c, vec3f(.33)) - 1.1, 0., .8));
        c *= mix(pow(vec3f(open), vec3f(1.22, 1.1, .96)), vec3f(1.), .08);
        if first.a > .03 {
            c = mirror(c, p.uv, z, first.a);
        }
        // the blur of a real lens, and the band across the picture that makes it look small
        spot = blur * (z - lens.focus) / z;
        spot *= select(1., .58, spot < 0.);
        spot += sign(z - lens.focus) * blur * .28 * rise(.16, .6, abs(p.uv.y - lens.band));
        spot = min(spot, blur * .9);
    }
    spot = sign(spot) * max(abs(spot) - blur * .035, 0.);
    return vec4f(min(c, vec3f(12.)), clamp(spot, -blur * 1.6, blur * 1.6));
}
