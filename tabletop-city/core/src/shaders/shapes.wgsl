// Corners of everything in the city.

struct Corner {
    @location(0) pos: vec3f,
    @location(1) nor: vec4f,
    @location(2) uv: vec2f,
    @location(3) mat: vec4u,
    @location(4) col: vec4f,
}
struct Point {
    @builtin(position) clip: vec4f,
    @location(0) spot: vec3f,
    @location(1) normal: vec3f,
    // walls: bays and floors, streets: metres
    @location(2) uv: vec2f,
    // texture layer, number of the building or half the width of a street, kind of surface, flag
    @location(3) @interpolate(flat) mat: vec4f,
    @location(4) col: vec4f,
}
fn point(p: vec3f, n: vec3f, uv: vec2f, mat: vec4f, col: vec4f) -> Point {
    return Point(to_clip * vec4f(p, 1.), p, n, uv, mat, col);
}

@vertex
fn vs_still(c: Corner) -> Point {
    return point(c.pos, c.nor.xyz, c.uv, vec4f(c.mat), c.col);
}

// Turned and stretched: rows of a matrix, and two numbers of its own.
struct Placed {
    @location(5) x: vec4f,
    @location(6) y: vec4f,
    @location(7) z: vec4f,
    @location(8) own: vec2f,
}
@vertex
fn vs_placed(c: Corner, at: Placed) -> Point {
    let p = vec4f(c.pos, 1.);
    let n = c.nor.xyz;
    let normal = vec3f(dot(at.x.xyz, n), dot(at.y.xyz, n), dot(at.z.xyz, n));
    return point(vec3f(dot(at.x, p), dot(at.y, p), dot(at.z, p)), normal, c.uv, vec4f(c.mat), c.col);
}

struct Bark {
    @location(0) pos: vec3f,
    @location(1) nor: vec3f,
    // how much light reaches it; 1 for bark
    @location(2) uv: vec2f,
}
@vertex
fn vs_tree(c: Bark, at: Placed) -> Point {
    let p = vec4f(c.pos, 1.);
    let normal = vec3f(dot(at.x.xyz, c.nor), dot(at.y.xyz, c.nor), dot(at.z.xyz, c.nor));
    return point(vec3f(dot(at.x, p), dot(at.y, p), dot(at.z, p)), normal, c.uv, vec4f(0.), vec4f(at.own, 0., 1.));
}

struct Leaf {
    // where it grows, and from there to this corner
    @location(0) pos: vec3f,
    @location(1) off: vec3f,
    @location(2) nor: vec3f,
    @location(3) uv: vec2f,
}
@vertex
fn vs_leaf(c: Leaf, at: Placed) -> Point {
    let o = vec3f(at.x.w, at.y.w, at.z.w);
    // leaves come out as you approach
    let k = 1. - rise(105., 175., distance(o, frame.eye));
    let t = frame.time;
    let flutter = vec3f(
        sin(t * 1.6 + c.pos.y * 1.7 + o.x),
        sin(t * 2.1 + c.pos.x * 1.3),
        cos(t * 1.3 + c.pos.y * 1.1 + o.z),
    );
    let p = vec4f(c.pos + c.off * k - c.nor * .3 * (1. - k) + flutter * .035 * k, 1.);
    let normal = vec3f(dot(at.x.xyz, c.nor), dot(at.y.xyz, c.nor), dot(at.z.xyz, c.nor));
    return point(vec3f(dot(at.x, p), dot(at.y, p), dot(at.z, p)), normal, c.uv, vec4f(0.), vec4f(at.own, 0., 1.));
}

// A vehicle or a thing on the street: place and size, heading and lights, paint and rhythm of its indicators.
struct Thing {
    @location(5) place: vec4f,
    @location(6) state: vec4f,
    @location(7) paint: vec4f,
}
fn bit(state: f32, value: f32) -> f32 {
    return rest(floor(state / value), 2.);
}
// How bright a lamp shines. Lamps of a vehicle: 6 brakes, 7 and 8 indicators, 9 headlights. From 10 on they
// belong to signals: red, amber and green for cars, then stop and walk for people.
fn lamp_light(lamp: f32, state: f32, rhythm: f32) -> f32 {
    let night = frame.night;
    if lamp == 6. {
        return bit(state, 1.) * (1.5 + night) + night * 1.1;
    }
    if lamp == 7. || lamp == 8. {
        return bit(state, select(4., 2., lamp == 7.)) * step(.5, fract(frame.time * 1.4 + rhythm)) * 2.6;
    }
    if lamp == 9. {
        return .25 + night * 1.5;
    }
    let walk = floor(state / 8.);
    var on = 0.;
    if lamp < 12.5 {
        on = bit(state, select(select(4., 2., lamp < 11.5), 1., lamp < 10.5));
    } else if lamp < 13.5 {
        on = step(walk, .5);
    } else {
        on = select(walk, step(.5, fract(frame.time * 1.3)), walk > 1.5);
    }
    return on * (2.4 + 2.6 * night);
}
@vertex
fn vs_thing(c: Corner, at: Thing) -> Point {
    let ahead = normalize(at.state.xyz);
    let right = normalize(vec3f(-ahead.z, 0., ahead.x));
    let up = cross(right, ahead);
    let state = floor(at.state.w + .5);
    let lamp = f32(c.mat.w);
    var mat = vec4f(c.mat);
    var col = c.col;
    if c.mat.y > 0u {
        col = vec4f(at.paint.rgb, col.a);
    }
    if lamp >= 6. {
        mat.y = lamp_light(lamp, state, at.paint.a);
    }
    // the beam in front of headlights is only there when the lights are on
    let size = at.place.w * select(1., 0., lamp == 9. && state < 7.5);
    let p = at.place.xyz + (ahead * c.pos.x + up * c.pos.y + right * c.pos.z) * size;
    return point(p, ahead * c.nor.x + up * c.nor.y + right * c.nor.z, c.uv, mat, col);
}

// A person or a dog: place and size; heading, phase and length of the step, -1 for those who sit; colours of the
// top and the skin; colours of the legs, and eight bits for hair and what they carry.
struct Figure {
    @location(5) place: vec4f,
    @location(6) walk: vec4f,
    @location(7) top: vec4f,
    @location(8) legs: vec4f,
}
fn turn(p: vec2f, a: f32) -> vec2f {
    let c = cos(a);
    let s = sin(a);
    return vec2f(c * p.x - s * p.y, s * p.x + c * p.y);
}
fn hair(kind: i32) -> vec3f {
    switch kind {
        case 0, 1: { return vec3f(.13, .10, .09); }
        case 2, 3: { return vec3f(.27, .18, .12); }
        case 4: { return vec3f(.44, .30, .18); }
        case 5: { return vec3f(.76, .62, .40); }
        case 6: { return vec3f(.62, .61, .60); }
        default: { return vec3f(.50, .24, .12); }
    }
}
fn bag(kind: i32) -> vec3f {
    switch kind {
        case 0: { return vec3f(.16, .17, .20); }
        case 1: { return vec3f(.20, .30, .46); }
        case 2: { return vec3f(.62, .30, .18); }
        default: { return vec3f(.52, .47, .38); }
    }
}
@vertex
fn vs_figure(c: Corner, at: Figure) -> Point {
    // 1 top, 2 legs, 3 skin, 4 hair, 5 shoes, 7 skirt, 8 bag, 9 hat, 10 long hair, 11 lower legs
    let part = i32(c.mat.y);
    // 1 to 4 legs, thigh then shin; 5 and 6 arms
    let limb = i32(c.mat.w);
    let bits = i32(at.legs.a * 255. + .5);
    let stride = max(at.walk.w, 0.);
    let sits = step(at.walk.w, -.5);
    let phase = at.walk.z;
    var q = c.pos;
    var n = c.nor.xyz;
    if limb > 0 && limb < 5 {
        let a = phase + select(0., 3.14159, (limb & 1) == 0);
        let thigh = mix(stride * .46 * sin(a) + stride * .04, 1.48, sits);
        if limb > 2 {
            let shin = mix(stride * (.12 + .95 * max(0., cos(a + .25))), 1.44, sits);
            let knee = vec2f(c.uv.x, .5);
            q = vec3f(turn(q.xy - knee, -shin) + knee, q.z);
            n = vec3f(turn(n.xy, -shin), n.z);
        }
        let hip = vec2f(c.uv.x, .92);
        q = vec3f(turn(q.xy - hip, thigh) + hip, q.z);
        n = vec3f(turn(n.xy, thigh), n.z);
    } else if limb > 4 {
        let a = phase + select(0., 3.14159, limb == 5);
        let swing = mix(stride * .42 * sin(a) + .04, .55, sits);
        let shoulder = vec2f(0., 1.4);
        q = vec3f(turn(q.xy - shoulder, swing) + shoulder, q.z);
        n = vec3f(turn(n.xy, swing), n.z);
    } else if part != 7 {
        // they lean forward a little
        q.x += (q.y - .9) * .05 * stride;
    }
    // not everybody wears a skirt, carries a bag, has a hat or long hair
    let skirt = part == 7 && ((bits & 8) == 0 || sits > .5);
    let missing = skirt || (part == 8 && (bits & 16) == 0) || (part == 9 && (bits & 32) == 0)
        || (part == 10 && (bits & 64) == 0);
    if missing {
        q = vec3f(0., 1.2, 0.);
    }
    if part == 7 {
        q.x += (1. - q.y) * .22 * stride * sin(phase) * sign(c.nor.x) * .3;
    }
    // children have larger heads
    if at.place.w < .85 && q.y > 1.46 {
        q = vec3f(0., 1.46, 0.) + (q - vec3f(0., 1.46, 0.)) * 1.32;
    }
    q.y -= .075 * stride * stride * sin(phase) * sin(phase) + sits * .36;
    let ahead = vec3f(at.walk.x, 0., at.walk.y);
    let right = vec3f(-at.walk.y, 0., at.walk.x);
    let p = at.place.xyz + (ahead * q.x + vec3f(0., q.y, 0.) + right * q.z) * at.place.w;
    let normal = ahead * n.x + vec3f(0., n.y, 0.) + right * n.z;

    let light_skin = mix(vec3f(.95, .79, .69), vec3f(.80, .60, .46), rise(0., .5, at.top.a));
    let skin = mix(light_skin, vec3f(.38, .25, .18), rise(.5, 1., at.top.a));
    // a number from 0 to 3 that differs from person to person
    let which = (i32(at.top.r * 97. + at.top.g * 53. + at.top.b * 31.) + bits) & 3;
    let bare = part == 11 && (bits & 128) != 0;
    var col = at.legs.rgb;
    var tone = .985;
    // shades of blue in the paper look
    var blue = 0.;
    switch part {
        case 1: { col = at.top.rgb; }
        case 3: { col = skin; }
        case 4, 10: { col = hair(bits & 7); }
        case 5: { col = vec3f(.16, .15, .15); }
        case 8: { col = bag(which); }
        case 9: { col = mix(at.top.rgb, vec3f(.86, .80, .66), .6); }
        default: { if bare { col = skin; } }
    }
    switch part {
        case 1, 7: { blue = select(0., 20. + f32(which), which < 3); }
        case 2: { blue = select(23., 24., which < 2); }
        case 11: { if !bare { blue = select(23., 24., which < 2); } }
        case 4, 10: { blue = 25.; }
        case 5, 8: { blue = 23.; }
        case 9: { blue = 22.; }
        default: {}
    }
    if part == 4 || part == 8 || part == 10 {
        tone = .93;
    }
    return point(p, normal, c.uv, vec4f(255., 0., 0., blue), vec4f(col, tone));
}
