// The yacht. Its model is plain: windows, planks and stripes are painted on here. See yacht.rs for the numbers of the paints.

struct Hull {
    @builtin(position) at: vec4f,
    @location(0) p: vec3f, // in block space
    @location(1) n: vec3f,
    @location(2) q: vec3f, // in its own frame
    @location(3) l: vec3f,
    @location(4) @interpolate(flat, either) paint: u32,
}

@vertex
fn yacht_mesh(@location(0) place: vec3f, @location(1) normal: vec3f, @location(2) paint: u32) -> Hull {
    var q = place;
    if paint == 8 { // the flag
        let u = saturate((-1.603 - q.x) / 0.2);
        q.z += u * 0.035 * sin(u * 7.0 - frame.flag.x);
        q.y += u * 0.014 * sin(u * 5.0 - frame.flag.y);
    }
    let p = (frame.from_boat * vec4f(q, 1.0)).xyz;
    return Hull(frame.view * vec4f(p, 1.0), p, (frame.from_boat * vec4f(normal, 0.0)).xyz, q, normal, paint);
}

/// The yacht as the sun sees it.
@vertex
fn yacht_shadow(@location(0) place: vec3f) -> @builtin(position) vec4f {
    let c = (frame.to_shadow * frame.from_boat * vec4f(place, 1.0)).xyz;
    return vec4f(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, c.z, 1.0);
}

fn fill(d: f32) -> f32 {
    return saturate(0.5 - d / max(fwidth(d), 1e-5));
}
fn round_rect(p: vec2f, half: vec2f, r: f32) -> f32 {
    let q = abs(p) - half + r;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
/// How quickly the hull recedes along the normal, looked at over some distance.
fn recedes(q: vec3f, l: vec3f, far: f32) -> f32 {
    return saturate((boat_distance(q + l * far) + 0.012) / far);
}

@fragment
fn yacht(in: Hull) -> @location(0) vec4f {
    let q = in.q;
    let v = normalize(frame.eye - in.p);
    var n = normalize(in.n);
    var l = normalize(in.l);
    if dot(n, v) < 0.0 {
        n = -n;
        l = -l;
    }
    var c = vec3f(0.86, 0.865, 0.855); // gelcoat
    var rough = 0.32;
    var coat = 1.0;
    var metal = 0.0;
    var glass = 0.0;
    switch in.paint {
        case 0: {
            let side = step(abs(l.y), 0.75);
            c = mix(c, vec3f(0.018, 0.050, 0.085), fill(q.y - 0.012));
            let s = saturate((q.x + 1.5) / 3.0);
            c = mix(c, vec3f(0.02, 0.075, 0.13), fill(abs(q.y - 0.052 - 0.035 * s * s * s) - 0.009) * side); // boot stripe
            // Long cabin windows and two portholes
            let bend = q.y - 0.028 * s * s;
            var w = round_rect(vec2f(q.x - 0.02, bend - 0.205), vec2f(0.40, 0.026), 0.022);
            w = max(w, -(abs(q.x + 0.12) - 0.006));
            w = max(w, -(abs(q.x - 0.16) - 0.006));
            w = min(w, length(vec2f(q.x - 0.60, bend - 0.212)) - 0.027);
            w = min(w, length(vec2f(q.x - 0.74, bend - 0.216)) - 0.027);
            glass = fill(w) * side * step(abs(q.z) + 0.2, 1.0) * step(-1.45, q.x);
        }
        case 1: {
            // Deckhouse: side windows that sweep forward, and a wrapped windscreen
            let k = q.y - 0.31;
            var a = round_rect(vec2f(q.x + k * 0.30 + 0.27, q.y - 0.560), vec2f(0.285, 0.088), 0.03);
            let b = max(round_rect(vec2f(q.x + k * 0.95 - 0.43, q.y - 0.560), vec2f(0.20, 0.088), 0.03), 0.044 - (q.x + k * 0.30));
            a = max(a, -(abs(q.x + k * 0.30 + 0.27) - 0.007));
            let on_side = ramp(0.42, 0.52, abs(l.z));
            var front = round_rect(vec2f(q.z, q.y - 0.565), vec2f(0.232, 0.118), 0.05);
            front = max(front, -(abs(abs(q.z) - 0.085) - 0.006));
            glass = max(fill(min(a, b)) * on_side, fill(front) * (1.0 - on_side) * step(0.22, q.x) * step(0.12, l.x));
        }
        case 2: {
            // Teak planks with dark caulking
            let z = q.z / 0.030;
            let id = floor(z);
            let line = saturate((abs(fract(z) - 0.5) - 0.44) / max(fwidth(z), 0.03) + 0.5) * saturate(1.6 - fwidth(z) * 2.2);
            let grain = noise(vec2f(q.x * 0.35 + id * 0.37, q.z * 3.0), 0.0).b;
            let tone = fract(sin(id * 12.9898) * 43758.5453);
            c = mix(vec3f(0.44, 0.245, 0.120), vec3f(0.58, 0.350, 0.185), 0.35 * tone + 0.65 * grain);
            c = mix(c, vec3f(0.05, 0.035, 0.025), line * 0.75);
            rough = 0.62;
            coat = 0.0;
        }
        case 3: {
            c = vec3f(0.60, 0.405, 0.240) * (0.92 + 0.16 * noise(q.xz * 1.7, 0.0).b);
            rough = 0.78;
            coat = 0.0;
        }
        case 4: {
            glass = 1.0;
        }
        case 5: {
            c = vec3f(0.78, 0.80, 0.81);
            rough = 0.2;
            metal = 0.45;
            coat = 0.0;
        }
        case 6: {
            c = vec3f(0.74, 0.745, 0.735);
            rough = 0.6;
            coat = 0.0;
        }
        case 7: {
            c = vec3f(0.045, 0.05, 0.055);
            rough = 0.5;
            coat = 0.2;
        }
        case 8: {
            c = vec3f(0.86, 0.13, 0.055);
            rough = 0.85;
            coat = 0.0;
        }
        default: {}
    }
    c = mix(c, vec3f(0.010, 0.018, 0.022), glass);
    rough = mix(rough, 0.05, glass);
    coat = max(coat, glass);

    let open = mix(0.30, 1.0, recedes(q, l, 0.05) * 0.3 + recedes(q, l, 0.14) * 0.35 + recedes(q, l, 0.30) * 0.35);
    let sun = sun_at(in.p, n, min(length(dpdx(in.p)), length(dpdy(in.p))));
    let high = max(q.y, 0.0);
    // Light coming back up from the water, with the caustics dancing in it
    let below = clamp(on_map(in.p.xz) + n.xz * 0.05 + vec2f(0.13, -0.11), vec2f(0.05), vec2f(0.95));
    let dance = textureSampleLevel(caustics, clamped, below, 1.5).r;
    let bounce = frame.bounce * (0.5 - 0.5 * n.y) * (0.35 + 0.55 * min(dance, 4.0) * exp(-high * 3.0)) * mix(1.0, 0.45, ramp(0.0, 1.0, high));
    let light = frame.sunlight * max(dot(n, frame.sun), 0.0) * sun + sky_light(n) * open + bounce * 2.0;
    var col = c * (1.0 - metal) * light * 0.80;

    // Reflections
    let r = reflect(-v, n);
    let height = (frame.to_world * r).y;
    var mirrored: vec3f;
    if height > 0.0 {
        mirrored = sky_mirror(r);
    } else {
        mirrored = mix(frame.pool, frame.pool_far, exp(height * 6.0));
    }
    let f = 0.04 + 0.96 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    col += mirrored * open * (coat * f * (1.0 - rough * 0.6) + metal * c * 0.95);
    col += frame.sunlight * sun * glint(n, v, max(rough, 0.09)) * (mix(0.04, 0.10, coat) + metal * 0.7) * 2.2;
    return vec4f(min(col, vec3f(12.0)), 1.0);
}
