// The things in and on the water: corals, animals, ice. See things.rs for the numbers that place them.
//
// The same model is drawn several ways: straight, as its reflection in the water, from the sun for shadows, and as it
// looks through a flat water surface. For the last one every corner is put where the light from it leaves the water,
// which Snell's law gives. The water shader then looks these pictures up through the real, moving surface.

/// One way of looking at things.
struct Way {
    view: mat4x4f,
    plane: vec4f,
    edge: f32,  // the view ends at the edge of the cut face
    via: u32,   // 0 straight, 1 through the water surface or cut face 'plane', 2 mirrored by the water
    water: u32, // 1 for the shadows under water, which only what is in the water casts
}
struct Kind {
    pivots: array<vec4f, 4>,
    axes: array<vec4f, 4>,
    low: vec3f,    // the box around its corners: where it begins
    lag: f32,      // how far along its swing the tail lags behind the head
    size: vec3f,   // and how big it is
    rig: u32,      // 0 stands still, 1 solid with joints, 2 has a spine
    gloss: vec3f,  // strength and roughness of its shine, and how much light comes through it
    sideways: u32, // swings like a fish, and not up and down like a whale
    skin: u32,     // 0 plain, 1 whale, 2 coral, 3 ice, 4 fish
}
@group(2) @binding(0) var<uniform> way: Way;
@group(3) @binding(0) var<uniform> kind: Kind;

struct Copy {
    @location(0) place: vec4f, // in that box
    @location(1) rig: vec4f,   // how it moves with its joints or its spine
    @location(2) normal: vec2f, // folded flat
    @location(3) paint: vec4f, // square root of the colour, and openness
    @location(4) a: vec4f,
    @location(5) b: vec4f,
    @location(6) c: vec4f,
    @location(7) d: vec4f,
    @location(8) e: vec4f,
}
/// The middle of a pixel may lie beside a small triangle, where its numbers would run away: so take the part it covers.
struct Part {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(perspective, centroid) p: vec3f,
    @location(1) @interpolate(perspective, centroid) n: vec3f,
    @location(2) @interpolate(perspective, centroid) q: vec3f,     // in the frame of the model
    @location(3) @interpolate(perspective, centroid) paint: vec4f,
    @location(4) @interpolate(perspective, centroid) on: vec3f,    // where the light from it passes through the plane
    @location(5) @interpolate(perspective, centroid) far: f32,     // and how far behind the plane it is
    @location(6) @interpolate(flat, either) own: vec4f, // whatever makes this copy different
}
const FAR = 26.0;

struct Pose {
    p: vec3f,
    n: vec3f,
    own: vec4f, // what the painting needs to know about this copy
}

fn turned(q: vec3f, k: vec3f, a: f32) -> vec3f {
    let c = cos(a);
    let s = sin(a);
    return q * c + cross(k, q) * s + k * dot(k, q) * (1.0 - c);
}
fn place_of(in: Copy) -> vec3f {
    return kind.low + kind.size * in.place.xyz;
}
fn normal_of(in: Copy) -> vec3f {
    let e = in.normal;
    let z = 1.0 - abs(e.x) - abs(e.y);
    return normalize(vec3f(e + min(z, 0.0) * sign(e), z));
}
/// Soft things go to and fro with the water, or only with the wind.
fn still(in: Copy) -> Pose {
    var p = place_of(in);
    if in.rig.x > 0.0 {
        var swell = vec2f(0.0);
        if p.y <= 0.3 {
            swell = textureSampleLevel(shift, clamped, on_map(p.xz), 0.0).xy * exp(0.45 * p.y);
        }
        let swing = 0.10 * vec2f(sin(frame.sway.x + p.x * 1.3 + in.rig.y * 6.0), cos(frame.sway.y + p.z * 1.5 + in.rig.y * 9.0));
        let lean = (swing + swell) * in.rig.x;
        p += vec3f(lean.x, -dot(lean, lean) * 0.9, lean.y);
    }
    return Pose(p, normal_of(in), in.rig);
}
fn solid(in: Copy) -> Pose {
    var q = place_of(in);
    var m = normal_of(in);
    let j = i32(in.rig.x + 0.5) - 1;
    if j >= 0 {
        let a = in.d[j] * in.rig.y;
        q = kind.pivots[j].xyz + turned(q - kind.pivots[j].xyz, kind.axes[j].xyz, a);
        m = turned(m, kind.axes[j].xyz, a);
    }
    return Pose(in.a.xyz * q.x + in.b.xyz * q.y + in.c.xyz * q.z + vec3f(in.a.w, in.b.w, in.c.w), normalize(in.a.xyz * m.x + in.b.xyz * m.y + in.c.xyz * m.z), in.e);
}
/// A smooth curve through four points, at 0, 1/3, 2/3 and 1 of the way from nose to tail.
fn spine(in: Copy, s: f32) -> vec3f {
    let a = s * 3.0;
    return in.a.xyz * (-(a - 1.0) * (a - 2.0) * (a - 3.0) / 6.0) + in.b.xyz * (a * (a - 2.0) * (a - 3.0) / 2.0)
         + in.c.xyz * (-a * (a - 1.0) * (a - 3.0) / 2.0) + in.d.xyz * (a * (a - 1.0) * (a - 2.0) / 6.0);
}
fn beat(in: Copy, s: f32) -> f32 { // the stroke of the tail: least at the shoulders
    let e = (s - 0.27) / 0.73;
    return in.b.w * e * e * sin(in.a.w - kind.lag * s);
}
fn swimmer(in: Copy) -> Pose {
    // The rig: where along the spine it is attached, how far out on a fin, height and side of the root of that fin
    let s = in.rig.x;
    var q = place_of(in);
    var m = normal_of(in);
    if in.rig.y > 0.0 {
        let a = -in.c.w * sign(in.rig.w) * ramp(0.0, 0.35, in.rig.y);
        let root = vec3f(0.0, in.rig.zw);
        q = root + turned(q - root, vec3f(1.0, 0.0, 0.0), a);
        m = turned(m, vec3f(1.0, 0.0, 0.0), a);
    }
    let t0 = normalize(spine(in, max(s - 0.05, 0.0)) - spine(in, min(s + 0.05, 1.0)));
    var side = normalize(cross(t0, in.e.xyz));
    let along = select(cross(side, t0), side, kind.sideways == 1);
    let a = max(s - 0.02, 0.0);
    let b = min(s + 0.02, 1.0);
    let t = normalize(spine(in, a) + along * beat(in, a) - spine(in, b) - along * beat(in, b));
    side = normalize(side - t * dot(side, t));
    let up = cross(side, t);
    let own = vec4f(in.d.w, in.a.w, in.b.w, in.e.w);
    return Pose(spine(in, s) + along * beat(in, s) + (t * (q.x - 0.5 + s) + up * q.y + side * q.z) * in.e.w, normalize(t * m.x + up * m.y + side * m.z), own);
}
fn posed(in: Copy) -> Pose {
    switch kind.rig {
        case 0: { return still(in); }
        case 1: { return solid(in); }
        default: { return swimmer(in); }
    }
}

@vertex
fn thing_mesh(in: Copy) -> Part {
    let pose = posed(in);
    let p = pose.p;
    var at = way.view * vec4f(p, 1.0);
    var on = p;
    var far = 0.0;
    if way.via == 2 {
        let m = vec3f(p.x, -p.y, p.z);
        on = frame.eye + (m - frame.eye) * (frame.eye.y / (frame.eye.y - m.y));
        far = distance(m, on) * select(-1.0, 1.0, m.y < 0.0);
        at = way.view * vec4f(m, 1.0);
    } else if way.via == 1 {
        // Where on the plane does the light from here pass on its way to the eye?
        let hc = dot(way.plane.xyz, frame.eye) - way.plane.w;
        let hp = way.plane.w - dot(way.plane.xyz, p);
        let foot = frame.eye - way.plane.xyz * hc;
        let to = p + way.plane.xyz * hp - foot;
        let d = max(length(to), 1e-5);
        var x: f32;
        if hp <= 0.0 { // not in the water at all: a straight line
            x = d * hc / max(hc + hp, 0.05);
        } else {
            x = d * hc / (hc + hp / INDEX);
            for (var i = 0; i < 3; i++) {
                let u = d - x;
                let a = sqrt(x * x + hc * hc);
                let b = sqrt(u * u + hp * hp);
                x = clamp(x - (x / a - INDEX * u / b) / (hc * hc / (a * a * a) + INDEX * hp * hp / (b * b * b)), 0.0, d);
            }
        }
        on = foot + to * (x / d);
        far = distance(p, on) * select(1.0, -1.0, hp < 0.0);
        at = way.view * vec4f(on, 1.0);
    }
    if way.via != 0 {
        at.z = (far + 1.5) / FAR * at.w; // nearest first, counted from the surface
    }
    return Part(at, p, pose.n, place_of(in), vec4f(in.paint.rgb * in.paint.rgb, in.paint.a), on, far, pose.own);
}

fn over_water(p: vec3f) -> f32 {
    return p.y - level(p.xz);
}

@fragment
fn thing_shadow(in: Part) {
    let over = over_water(in.p);
    if (way.water == 1 && over > 0.03) || (way.water == 0 && over < -0.12) {
        discard;
    }
}

// ------------------------------------------------------------------ skins

struct Skin {
    c: vec3f,
    n: vec3f,
    gloss: vec3f,
}

fn lod_of(dx: vec3f, dy: vec3f) -> f32 {
    return max(0.5 * log2(max(max(dot(dx, dx), dot(dy, dy)), 1e-12)) + 10.0, 0.0);
}
/// The noise laid on from three sides, so that it does not stretch.
fn wrapped(q: vec3f, n: vec3f, scale: f32) -> vec4f {
    var w = abs(n) + 0.02;
    w *= w * w;
    w /= w.x + w.y + w.z;
    let lod = lod_of(dpdx(q) * scale, dpdy(q) * scale);
    return noise(q.zy * scale, lod) * w.x + noise(q.xz * scale, lod) * w.y + noise(q.xy * scale, lod) * w.z;
}
/// Tilts the normal by a relief in block units: h is its height at every pixel.
fn tilted(p: vec3f, n: vec3f, hx: f32, hy: f32) -> vec3f {
    let px = dpdx(p);
    let py = dpdy(p);
    let a = cross(py, n);
    let b = cross(n, px);
    let d = dot(px, a);
    return normalize(abs(d) * n - sign(d) * (hx * a + hy * b) + 1e-9 * n);
}
fn bumped(p: vec3f, n: vec3f, h: f32) -> vec3f {
    return tilted(p, n, dpdx(h), dpdy(h));
}
/// The same for a relief that is known by its slope along some coordinate.
fn sloped(p: vec3f, n: vec3f, at: f32, slope: f32) -> vec3f {
    return tilted(p, n, slope * dpdx(at), slope * dpdy(at));
}
/// The web of cells on the side that faces its way the most, and its slope along the axes. Only for what stands still.
fn cells(q: vec3f, n: vec3f, scale: f32) -> vec4f {
    let a = abs(n);
    let lod = lod_of(dpdx(q) * scale, dpdy(q) * scale);
    let e = exp2(max(lod, 0.5)) / 1024.0;
    let top = a.y > max(a.x, a.z);
    let side = a.x > a.z;
    let at = select(select(q.xy, q.zy, side), q.xz, top) * scale;
    let h = noise(at, lod).r;
    let d = (vec2f(noise(at + vec2f(e, 0.0), lod).r, noise(at + vec2f(0.0, e), lod).r) - h) / e * scale;
    return vec4f(select(select(vec3f(d, 0.0), vec3f(0.0, d.yx), side), vec3f(d.x, 0.0, d.y), top), h);
}

/// Reef fish, in the order of fish.rs: back, belly, fins.
fn fish_colours(who: i32) -> mat3x3f {
    switch who {
        case 0: { return mat3x3f(0.03, 0.42, 0.50, 0.42, 0.88, 0.80, 0.10, 0.50, 0.62); }
        case 1: { return mat3x3f(0.95, 0.26, 0.05, 1.00, 0.56, 0.26, 0.90, 0.18, 0.34); }
        case 2: { return mat3x3f(0.92, 0.20, 0.01, 1.00, 0.36, 0.05, 0.96, 0.25, 0.02); }
        case 3: { return mat3x3f(1.00, 0.70, 0.01, 1.00, 0.82, 0.06, 1.00, 0.62, 0.01); }
        case 4: { return mat3x3f(0.01, 0.07, 0.72, 0.03, 0.16, 0.90, 0.01, 0.05, 0.55); }
        case 5: { return mat3x3f(1.00, 0.72, 0.10, 0.95, 0.95, 0.88, 1.00, 0.66, 0.02); }
        case 6: { return mat3x3f(0.62, 0.66, 0.18, 0.78, 0.86, 0.84, 0.40, 0.46, 0.44); }
        case 7: { return mat3x3f(0.02, 0.52, 0.50, 0.16, 0.76, 0.56, 0.75, 0.22, 0.45); }
        default: { return mat3x3f(0.05, 0.16, 0.24, 0.82, 0.88, 0.90, 0.45, 0.55, 0.60); }
    }
}
fn stripe(x: f32, at: f32, wide: f32, px: f32) -> f32 {
    return ramp(wide + px, wide - px, abs(x - at));
}
fn fish_skin(q: vec3f, own: vec4f, paint: vec3f, n: vec3f) -> Skin {
    // The paint tells the parts: red is how far out on a fin, green how high on the body
    let who = i32(own.x + 0.5);
    let black = vec3f(0.012, 0.012, 0.018);
    let s = 0.5 - q.x;
    let y = q.y;
    let high = paint.g;
    let fin = ramp(0.10, 0.22, paint.r);
    let body = 1.0 - fin;
    let px = 0.7 * fwidth(s);
    let tail = paint.b > 0.5;
    let colours = fish_colours(who);
    var k = mix(colours[1], colours[0], ramp(0.30, 0.78, high));
    if who == 0 {
        k *= 0.85 + 0.3 * ramp(0.2, 0.5, abs(fract(s * 14.0 + y * 6.0) - 0.5) * 2.0);
    }
    k = mix(k, colours[2] * (0.75 + 0.35 * sin(paint.r * 40.0) * ramp(0.03, 0.0, px)), fin);
    var eye_at = vec2f(0.115, 0.028);
    var size = 0.026;
    switch who {
        case 1: {
            k = mix(k, vec3f(1.0, 0.72, 0.10), select(0.0, ramp(0.3, 0.9, paint.r), tail));
        }
        case 2: { // clownfish: three white bands with black edges
            let bands = vec3f(s - 0.265 - 0.25 * y * y, s - 0.52 + 0.05 * cos(y * 14.0), s - 0.80);
            let white = max(max(stripe(bands.x, 0.0, 0.045, px), stripe(bands.y, 0.0, 0.050, px)), stripe(bands.z, 0.0, 0.030, px));
            let dark = max(max(stripe(bands.x, 0.0, 0.063, px), stripe(bands.y, 0.0, 0.068, px)), stripe(bands.z, 0.0, 0.048, px));
            k = mix(mix(k, black, max(dark, fin * ramp(0.80, 0.92, paint.r))), vec3f(0.95), white);
            eye_at = vec2f(0.110, 0.045);
        }
        case 3: {
            k = mix(k, vec3f(1.0), stripe(s, 0.79, 0.022, px) * stripe(y, 0.0, 0.012, px));
            eye_at = vec2f(0.128, 0.040);
        }
        case 4: { // blue tang: a black palette on its side, and a yellow tail
            let ring = abs(length(vec2f(s - 0.50, (y - 0.045) * 1.9)) - 0.215);
            k = mix(k, black, ramp(0.050 + px, 0.050 - px, ring) * ramp(-0.10, -0.02, y) * body);
            k = mix(k, vec3f(1.0, 0.66, 0.02), ramp(0.80, 0.86, s) * (1.0 - select(0.0, 0.9, tail) * ramp(0.75, 0.95, abs(high * 2.0 - 1.0))));
            eye_at = vec2f(0.128, 0.040);
        }
        case 5: { // butterflyfish: fine lines, and a band that hides the eye
            let line = s * 42.0 + y * 34.0;
            k = mix(k, k * 0.55, ramp(0.35, 0.75, sin(line)) * ramp(2.0, 0.8, fwidth(line)) * body * 0.6);
            k = mix(k, black, stripe(s + 0.12 * y, 0.135, 0.022, px));
            k = mix(k, black, stripe(s, 0.80, 0.014, px));
            eye_at = vec2f(0.128, 0.040);
        }
        case 6: {
            for (var i = 0; i < 5; i++) {
                k = mix(k, vec3f(0.02, 0.03, 0.05), stripe(s, 0.235 + 0.128 * f32(i), 0.024, px) * ramp(0.10, 0.3, high) * body);
            }
        }
        case 7: { // parrotfish: scales edged with pink
            var g = vec2f(s * 30.0, y * 34.0);
            g.x += fract(0.5 * floor(g.y));
            let edge = ramp(0.30, 0.52, length(fract(g) - 0.5)) * ramp(0.045, 0.012, px);
            k = mix(k, vec3f(0.80, 0.24, 0.42), edge * 0.65 * body * ramp(0.16, 0.24, s));
            k = mix(k, vec3f(0.85, 0.30, 0.45), stripe(y, -0.045 + 0.10 * s, 0.010, px) * ramp(0.22, 0.12, s));
            eye_at = vec2f(0.110, 0.045);
            size = 0.017;
        }
        default: {}
    }
    let eye = length(vec2f(s, y) - eye_at);
    k = mix(k, select(vec3f(0.95, 0.85, 0.55), black, who == 5), ramp(size + px, size - px, eye) * body);
    k = mix(k, black, ramp(size * 0.68 + px, size * 0.68 - px, eye) * body);
    return Skin(k, n, vec3f(kind.gloss.x * (1.0 - 0.7 * fin), kind.gloss.y, mix(kind.gloss.z, 0.55, fin))); // light comes through the fins
}
fn whale_skin(p: vec3f, q: vec3f, m: vec3f, own: vec4f, paint: vec3f, normal: vec3f) -> Skin {
    let s = 0.5 - q.x;
    let side = abs(q.z);
    let size = own.w;
    let f = wrapped(q, m, 5.3);
    var c = paint * (0.62 + 0.76 * wrapped(q, m, 1.7).b);
    c += vec3f(0.20, 0.22, 0.22) * ramp(0.66, 0.80, f.a) * 0.45; // scars and barnacles
    let jaw = q.y + 1.35 * s * s; // height above the mouth
    let body = ramp(0.125, 0.105, side); // and not on the flippers
    let px = fwidth(q.y);
    let line = ramp(0.0050 + px, 0.0010, abs(jaw)) * ramp(0.205, 0.195, s) * body * ramp(0.012, 0.003, px);
    // Pleats from the chin to the navel
    let a = atan2(side, 0.012 - q.y) * 9.5;
    let wide = fwidth(a);
    let dip = abs(sin(a));
    let pleat = pow(dip + 0.4 * min(wide, 1.0), 0.5);
    let below = select(q.y + mix(0.054, 0.034, (s - 0.2) / 0.36), jaw, s < 0.2);
    let on = ramp(0.015, 0.05, s) * ramp(0.56, 0.44, s) * ramp(-0.004, -0.016, below) * body * ramp(1.4, 0.5, wide);
    var n = sloped(p, normal, a, size * 0.0030 * on * sign(sin(a)) * cos(a) / max(sqrt(dip), 0.35));
    n = sloped(p, n, q.y, 0.55 * line * sign(jaw) * ramp(0.0, 0.002, abs(jaw)));
    n = bumped(p, n, size * 0.0005 * f.a);
    c *= 1.0 - on * 0.72 * (1.0 - min(pleat, 1.0)) - 0.75 * line;
    let eye = length(vec2f(s - 0.207, (q.y + 0.036) * 1.3)) + 9.0 * step(0.13, side);
    return Skin(mix(c, vec3f(0.006), ramp(0.0075, 0.005, eye)), n, vec3f(kind.gloss.x * (1.0 - 0.4 * on), kind.gloss.yz));
}
/// Corals and palms. own.z: the pattern, see corals.rs, and own.w: how fine it is
fn coral_skin(p: vec3f, model: vec3f, m: vec3f, own: vec4f, paint: vec3f, normal: vec3f) -> Skin {
    let q = model * own.w;
    var c = paint * (0.74 + 0.52 * wrapped(q, m, 0.45).b);
    var n = normal;
    switch i32(own.z + 0.5) {
        case 0: { // little cups all over
            let r = cells(q, m, 2.3);
            let t = saturate((r.w - 0.02) / 0.43);
            n = normalize(n - 0.0085 * 14.0 * t * (1.0 - t) * r.xyz);
            c *= 0.70 + 0.42 * t * t * (3.0 - 2.0 * t);
        }
        case 1: { // the winding furrows of a brain coral
            let a = 6.2832 * (dot(q, vec3f(0.62, 0.35, 0.70)) * 15.0 + 6.5 * wrapped(q, m, 0.9).b);
            let clear = ramp(3.0, 1.2, fwidth(a));
            n = sloped(p, n, a, 0.0045 * cos(a) * clear);
            c *= mix(0.42, 1.22, 0.5 + 0.5 * sin(a) * clear);
        }
        case 2: { // cups with thick walls
            let r = cells(q, m, 1.25);
            let t = saturate((r.w - 0.10) / 0.32);
            n = normalize(n + 0.0095 * 18.0 * t * (1.0 - t) * r.xyz);
            c *= mix(1.25, 0.42, t * t * (3.0 - 2.0 * t));
        }
        case 3: {
            c *= 0.80 + 0.40 * wrapped(q, m, 1.6).a;
        }
        case 6: {
            let ring = sin(model.y * 95.0 + 5.0 * wrapped(q, m, 0.8).b);
            c *= 0.88 + 0.18 * ring * ramp(3.0, 1.0, fwidth(model.y * 95.0));
        }
        default: {}
    }
    return Skin(c, n, kind.gloss);
}
/// Ice. own.x is its size, so that the grain is as fine on a big piece as on a small one
fn ice_skin(p: vec3f, model: vec3f, m: vec3f, own: vec4f, paint: vec3f, normal: vec3f) -> Skin {
    let q = model * own.x + own.y;
    let t = wrapped(q, m, 0.12);
    let snow = ramp(0.60, 0.88, normal.y) * ramp(-0.05, 0.03, p.y);
    let n = bumped(p, normal, (0.045 * t.b + 0.016 * wrapped(q, m, 0.50).b) * mix(1.0, 0.45, snow));
    let c = paint * mix(0.74 + 0.52 * t.b, 1.0, 0.7 * snow);
    let crack = ramp(0.050, 0.008, t.r) * (1.0 - snow);
    return Skin(mix(c, vec3f(0.24, 0.58, 0.72), 0.45 * crack), n, vec3f(kind.gloss.x * mix(1.0, 0.25, snow), mix(kind.gloss.y, 0.5, snow), kind.gloss.z));
}
fn skin(in: Part, n: vec3f) -> Skin {
    let m = normalize(cross(dpdx(in.q), dpdy(in.q)) + 1e-12); // the way the model faces here, or the opposite
    switch kind.skin {
        case 1: { return whale_skin(in.p, in.q, m, in.own, in.paint.rgb, n); }
        case 2: { return coral_skin(in.p, in.q, m, in.own, in.paint.rgb, n); }
        case 3: { return ice_skin(in.p, in.q, m, in.own, in.paint.rgb, n); }
        case 4: { return fish_skin(in.q, in.own, in.paint.rgb, n); }
        default: { return Skin(in.paint.rgb, n, kind.gloss); }
    }
}

// ------------------------------------------------------------------ light

struct Seen {
    @location(0) colour: vec4f,
    @location(1) far: vec4f, // distance and cover
}

/// Under water. The water shader adds the haze in front and the shine of the surface.
@fragment
fn thing_in_water(in: Part, @builtin(front_facing) front: bool) -> Seen {
    let p = in.p;
    if max(abs(in.on.x), abs(in.on.z)) > way.edge || max(abs(p.x), abs(p.z)) > HALF + 0.002 || over_water(p) > 0.015 {
        discard;
    }
    let v = normalize(in.on - p);
    let it = skin(in, normalize(in.n) * select(-1.0, 1.0, front));
    let n = it.n;
    let open = in.paint.a;
    let d = max(-p.y, 0.0);
    let k = frame.absorb + frame.scatter;
    let nl = dot(n, -frame.ray);
    let sun = frame.beam * exp(-k * d / -frame.ray.y) * caustic(p, 0.7) * sunk_at(p + n * 0.03, 0.0025);
    let a = across(p);
    var light = sun * (max(nl, 0.0) + it.gloss.z * (0.35 + 0.65 * max(-nl, 0.0)));
    light += frame.beam_x * exp(-k * a.y) * a.x * max(dot(n, -frame.ray_x), 0.0);
    light += ambient(p) * open * (0.66 + 0.34 * n.y);
    light += frame.bounce * open * exp(-k * d) * (0.35 + 0.65 * min(caustic(p - vec3f(0.0, 0.6, 0.0), 3.0), 2.0)) * (0.5 - 0.5 * n.y);
    let shine = sun * it.gloss.x * pow(max(dot(n, normalize(v - frame.ray)), 0.0), 2.0 / (it.gloss.y * it.gloss.y)) * 0.6;
    return Seen(vec4f(min(it.c * light + shine, vec3f(8.0)), 1.0), vec4f(in.far, 1.0, 0.0, 0.0));
}

/// Above the water, seen straight or in its reflection.
fn in_air(in: Part, front: bool) -> vec4f {
    let p = in.p;
    let mirrored = way.via == 2;
    let over = over_water(p);
    if over < select(-0.06, -0.01, mirrored) {
        discard;
    }
    let v = normalize(select(frame.eye, frame.eye * vec3f(1.0, -1.0, 1.0), mirrored) - p);
    let it = skin(in, normalize(in.n) * select(1.0, -1.0, front == mirrored)); // a mirror turns things inside out
    let n = it.n;
    let open = in.paint.a;
    let sun = sun_at(p, n, min(length(dpdx(p)), length(dpdy(p))));
    let nl = dot(n, frame.sun);
    let dance = textureSampleLevel(caustics, clamped, clamp(on_map(p.xz) + n.xz * 0.04, vec2f(0.04), vec2f(0.96)), 1.5).r;
    var light = frame.sunlight * sun * (max(nl, 0.0) + it.gloss.z * (0.30 + 0.45 * max(-nl, 0.0))) + sky_light(n) * open;
    light += frame.bounce * 2.0 * open * (0.5 - 0.5 * n.y) * (0.35 + 0.5 * min(dance, 4.0)) * exp(-2.0 * max(over, 0.0));
    var col = it.c * light * 0.80;
    let f = 0.03 + (0.97 - 0.7 * min(2.0 * it.gloss.y, 1.0)) * pow(1.0 - saturate(dot(n, v)), 5.0);
    col += sky_mirror(reflect(-v, n)) * f * it.gloss.x * open;
    col += frame.sunlight * sun * glint(n, v, max(it.gloss.y, 0.08)) * it.gloss.x * 0.10;
    return vec4f(min(col, vec3f(12.0)), 1.0);
}
@fragment
fn thing_in_air(in: Part, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    return in_air(in, front);
}
@fragment
fn thing_in_mirror(in: Part, @builtin(front_facing) front: bool) -> Seen {
    return Seen(in_air(in, front), vec4f(in.far, 1.0, 0.0, 0.0));
}
