// What surfaces need to know of the corners.

struct Point {
    @builtin(position) clip: vec4f,
    @location(0) spot: vec3f,
    @location(1) normal: vec3f,
    // walls: bays and floors, streets: metres
    @location(2) uv: vec2f,
    // texture layer, number of the building or half the width of a street (-1 for people and dogs), kind of surface, flag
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

fn turned(at: Placed, n: vec3f) -> vec3f {
    return vec3f(dot(at.x.xyz, n), dot(at.y.xyz, n), dot(at.z.xyz, n));
}
@vertex
fn vs_placed(c: Corner, at: Placed) -> Point {
    var mat = vec4f(c.mat);
    if c.mat.w == FLAG_RED {
        // a warning light blinks to a beat of its own
        mat.y = at.own.x;
    }
    return point(placed(at, c.pos), turned(at, c.nor.xyz), c.uv, mat, c.col);
}
@vertex
fn vs_tree(c: Bark, at: Placed) -> Point {
    return point(placed(at, c.pos), turned(at, c.nor), c.uv, vec4f(0.), vec4f(at.own, 0., 1.));
}
@vertex
fn vs_leaf(c: Leaf, at: Placed) -> Point {
    return point(leaf(c, at), turned(at, c.nor), c.uv, vec4f(0.), vec4f(at.own, 0., 1.));
}

fn bit(state: f32, value: f32) -> f32 {
    return rest(floor(state / value), 2.);
}
// How bright a lamp shines, which is a flag. From FLAG_SIGNAL_RED on they belong to signals: red, amber and green for cars,
// then stop and walk for people.
fn lamp_light(lamp: u32, state: f32, rhythm: f32) -> f32 {
    let night = frame.night;
    if lamp == FLAG_TAIL {
        return bit(state, 1.) * (1.5 + night) + night * 1.1;
    }
    if lamp == FLAG_LEFT || lamp == FLAG_RIGHT {
        return bit(state, select(4., 2., lamp == FLAG_LEFT)) * step(.5, fract(frame.time * 1.4 + rhythm)) * 2.6;
    }
    if lamp == FLAG_TAXI {
        return .25 + night * 1.5;
    }
    let walk = floor(state / 8.);
    var on = 0.;
    if lamp <= FLAG_SIGNAL_GREEN {
        on = bit(state, select(select(4., 2., lamp <= FLAG_SIGNAL_AMBER), 1., lamp <= FLAG_SIGNAL_RED));
    } else if lamp <= FLAG_SIGNAL_WAIT {
        on = step(walk, .5);
    } else {
        on = select(walk, step(.5, fract(frame.time * 1.3)), walk > 1.5);
    }
    return on * (2.4 + 2.6 * night);
}
@vertex
fn vs_thing(c: Corner, at: Thing) -> Point {
    let lamp = c.mat.w;
    var mat = vec4f(c.mat);
    var col = c.col;
    if c.mat.y > 0u {
        col = vec4f(at.paint.rgb, col.a);
    }
    if lamp >= FLAG_TAIL {
        mat.y = lamp_light(lamp, floor(at.state.w + .5), at.paint.a);
    }
    return point(thing(at, c.pos, c.mat.w), heading(at) * c.nor.xyz, c.uv, mat, col);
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
    var normal: vec3f;
    let p = figure(c, at, &normal);
    let part = i32(c.mat.y);
    let bits = i32(at.legs.a * 255. + .5);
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
    return point(p, normal, c.uv, vec4f(255., -1., 0., blue), vec4f(col, tone));
}
