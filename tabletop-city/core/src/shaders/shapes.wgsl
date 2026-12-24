// Corners of everything in the city, and where each of them is.

struct Corner {
    @location(0) pos: vec3f,
    @location(1) nor: vec4f,
    @location(2) uv: vec2f,
    @location(3) mat: vec4u,
    @location(4) col: vec4f,
}
// Turned and stretched: rows of a matrix, and two numbers of its own.
struct Placed {
    @location(5) x: vec4f,
    @location(6) y: vec4f,
    @location(7) z: vec4f,
    @location(8) own: vec2f,
}
fn placed(at: Placed, pos: vec3f) -> vec3f {
    let p = vec4f(pos, 1.);
    return vec3f(dot(at.x, p), dot(at.y, p), dot(at.z, p));
}

// All trees, two numbers at a time: three rows of a matrix, then two numbers of its own.
@group(0) @binding(2) var<storage, read> trees: array<array<vec2f, 7>>;
fn tree(number: u32) -> Placed {
    let t = &trees[number];
    return Placed(vec4f(t[0], t[1]), vec4f(t[2], t[3]), vec4f(t[4], t[5]), t[6]);
}

struct Bark {
    @location(0) pos: vec3f,
    @location(1) nor: vec3f,
    // how much light reaches it; 1 for bark
    @location(2) uv: vec2f,
}

struct Leaf {
    // where it grows, and from there to this corner
    @location(0) pos: vec3f,
    @location(1) off: vec3f,
    @location(2) nor: vec3f,
    @location(3) uv: vec2f,
}
fn leaf(c: Leaf, at: Placed) -> vec3f {
    let o = vec3f(at.x.w, at.y.w, at.z.w);
    // leaves come out as you approach
    let k = 1. - rise(105., 175., distance(o, frame.eye));
    let t = frame.time;
    let flutter = vec3f(
        sin(t * 1.599699 + c.pos.y * 1.7 + o.x),
        sin(t * 2.0998405 + c.pos.x * 1.3),
        cos(t * 1.299991 + c.pos.y * 1.1 + o.z),
    );
    return placed(at, c.pos + c.off * k - c.nor * .3 * (1. - k) + flutter * .035 * k);
}

// A vehicle or a thing on the street: place and size, heading and lights, paint and rhythm of its indicators.
struct Thing {
    @location(5) place: vec4f,
    @location(6) state: vec4f,
    @location(7) paint: vec4f,
}
// Which way it faces: ahead, up, right.
fn heading(at: Thing) -> mat3x3f {
    let ahead = normalize(at.state.xyz);
    let right = normalize(vec3f(-ahead.z, 0., ahead.x));
    return mat3x3f(ahead, cross(right, ahead), right);
}
fn thing(at: Thing, pos: vec3f, lamp: u32) -> vec3f {
    // the beam in front of headlights is only there when the lights are on
    let size = at.place.w * select(1., 0., lamp == 9u && floor(at.state.w + .5) < 7.5);
    return at.place.xyz + heading(at) * pos * size;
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
// Where a corner of somebody is as they walk or sit; also turns its normal.
fn figure(c: Corner, at: Figure, normal: ptr<function, vec3f>) -> vec3f {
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
    *normal = ahead * n.x + vec3f(0., n.y, 0.) + right * n.z;
    return at.place.xyz + (ahead * q.x + vec3f(0., q.y, 0.) + right * q.z) * at.place.w;
}
