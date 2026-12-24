// Streets, walls, roofs, and all that is plainly coloured.

// How far away walls still show depth.
const RELIEF_REACH = 520.;

// Close by, the clouds in the asphalt give way to its grain.
fn asphalt(c: vec3f, dx: vec2f, dy: vec2f) -> vec3f {
    if dist > 330. {
        return c;
    }
    let mean = textureSampleLevel(colour_map, maps, vec2f(.5), ASPHALT, 12.).rgb;
    let fine = textureSampleGrad(colour_map, maps, spot.xz * .29, ASPHALT, dx * .29, dy * .29).rgb;
    return mix(c, mix(mean, c, .34) * mix(vec3f(1.), fine / mean, .85), rise(330., 130., dist));
}
// 1 on a painted line of half width w, d metres from its middle; thin lines grow pale far away.
fn line(d: f32, w: f32) -> f32 {
    let a = fwidth(d) + 1e-4;
    return saturate((w - abs(d)) / a + .5) * min(1., w * 2. / a);
}

const STREET = 1;
const AVENUE = 2;
const HIGHWAY = 3;
const RAIL = 4;
const CROSSING = 5;
const PATH = 6;
const PITCH = 7;
const HELIPAD = 8;

// Streets, rails and other ground with lines on it. `hw` is half the width of a street.
fn ground(layer: i32, kind: i32, uv: vec2f, hw: f32, tint: vec3f, dx: vec2f, dy: vec2f) {
    let x = uv.x;
    let y = uv.y;
    let a = abs(x);
    var wear = .5;
    if look > .001 {
        // card has no grain
        wear = noise(vec3f(spot.xz / 60., .2)).r;
        let own = select(ASPHALT, layer, layer < 20);
        var t = textureSampleGrad(colour_map, maps, spot.xz * .06, own, dx * .06, dy * .06).rgb;
        if layer == ASPHALT || layer > 20 {
            t = asphalt(t, dx, dy);
        }
        photo = tint * (t * t) * 1.75 * (.8 + .4 * wear);
    }
    var white = 0.;
    var yellow = 0.;
    var lamps = 0.;
    switch kind {
        case STREET: {
            white = line(x, .09) * step(fract(y / 9.), .5) * .9 + line(a - hw + select(2.4, .5, hw < 5.5), .06) * .6;
            lamps = 1.;
        }
        case AVENUE: {
            yellow = line(a - .32, .1);
            if hw > 11. {
                yellow *= .8;
                white = (line(a - 4.5, .1) + line(a - 7.8, .1)) * step(fract(y / 10.), .45) + line(a - 11.1, .09)
                    + line(a - 1.3, .06) * .7;
                if a > 11.1 {
                    photo *= mix(vec3f(1.), vec3f(1.25, .86, .74), .55);
                    card *= vec3f(.965, .98, 1.);
                }
            } else {
                white = line(a - hw * .5, .1) * step(fract(y / 10.), .45) + line(a - hw + .8, .09);
            }
            lamps = 1.;
        }
        case HIGHWAY: {
            white = (line(a - 4.3, .12) + line(a - 8., .12)) * step(fract(y / 14.), .42) + line(a - 11.6, .13)
                + line(a - .9, .13);
            lamps = .8;
        }
        case RAIL: {
            let b = abs(a - 2.5);
            let sleeper = step(fract(y / 1.3), .34) * step(b, 1.3);
            let near = rise(900., 250., dist);
            photo = mix(photo * 1.2, vec3f(.10, .085, .07), sleeper * .75 * near);
            let rail = line(b - .75, .09);
            photo = mix(photo, vec3f(.42), rail);
            shine = rail * .5;
            card *= 1. - .13 * sleeper * near;
            card = mix(card, vec3f(.42, .5, .6), rail * .8);
        }
        case CROSSING: {
            white = step(fract(x / 1.25 + .25), .5) * rise(700., 300., dist) + .5 * rise(300., 700., dist);
            white *= .85;
            lamps = 1.;
        }
        case PATH: {
            photo = tint * .62 * (.85 + .3 * wear);
        }
        case PITCH: {
            let mown = step(.5, fract(x / 13.));
            photo = tint * mix(.42, .55, mown);
            card *= mix(.95, 1.02, mown);
            let s = abs(uv);
            white = line(max(s.x - 50., s.y - 32.), .22) + line(x, .2) * step(s.y, 32.) + line(length(uv) - 9., .2)
                + line(max(abs(s.x - 42.) - 8., s.y - 18.), .2);
            if s.x > 50.6 || s.y > 32.6 {
                white = 0.;
            }
            rough = .95;
        }
        case HELIPAD: {
            let s = abs(uv);
            photo = tint * .5;
            let letter = step(s.x, 2.4) * step(s.y, 2.8) * max(step(1.5, s.x), step(s.y, .45));
            white = line(length(uv) - 6.8, .3) + letter;
        }
        default: {
            // open ground, greener far from the middle
            let c = noise(vec3f(spot.xz / 700., .6)).r;
            let far = rise(2400., 3600., length(spot.xz + vec2f(0., 250.)));
            photo *= mix(vec3f(1.), mix(vec3f(1.5, 1.4, 1.2), vec3f(.9, 1.15, .7), rise(.4, .6, c)), far);
        }
    }
    if kind < 3 && dist < 260. {
        patches(x, y, hw, kind);
    }
    white = saturate(white);
    if dist < 300. && white > 0. {
        let worn = noise(vec3f(spot.xz * .23, .37)).g * .45 + noise(vec3f(spot.xz * 1.9, .61)).r * .55;
        white *= 1. - .42 * rise(300., 120., dist) * rise(.44, .78, worn);
    }
    photo = mix(photo, vec3f(.62), white * .85);
    photo = mix(photo, vec3f(.72, .48, .08), saturate(yellow) * .8);
    card = mix(card, vec3f(.94), saturate(white + yellow) * .85);
    if lamps > 0. {
        let p = vec2f(a - select(hw - 1.2, 9.5, kind == HIGHWAY), rest(y, 26.) - 13.);
        glow = lamps * exp(-dot(p, p) / 46.) * .55 * frame.night * .8;
        photo = max(photo, vec3f(.05));
    }
}
// Manhole covers and mended patches in the lanes.
fn patches(x: f32, y: f32, hw: f32, kind: i32) {
    let k = rise(260., 170., dist);
    let h = hash(vec2f(floor(y / 37.), floor(dot(spot.xz, vec2f(.004, .0031)))));
    let lane = hw * select(.5, .36, kind == STREET) * select(-1., 1., h > .5);
    let q = vec2f(x - lane, (fract(y / 37.) - .5) * 37. - (h - .5) * 22.);
    let r = length(q);
    let cover = (1. - rise(.33, .36, r)) * k;
    let ring = line(r - .40, .045) * k;
    let b = abs(fract(q * 7.) - .5);
    photo = mix(photo, vec3f(.075, .073, .07) * (.7 + .9 * step(.3, max(b.x, b.y))), cover);
    photo = mix(photo, vec3f(.02), ring * .7);
    shine = cover * .3;
    rough = mix(rough, .45, cover);
    card *= 1. - .16 * ring - .07 * cover;
    let s = abs(vec2f(x + lane * 1.02, (fract(y / 37. + .31) - .5) * 37.)) - vec2f(1.05, 1. + 3.4 * h);
    let d = max(s.x, s.y);
    photo *= 1. - .24 * k * step(.45, h) * (1. - rise(-.03, .03, d));
    photo = mix(photo, vec3f(.02), line(d, .035) * .5 * k * step(.45, h));
}

// Walls and roofs with maps of their own.
fn textured(p: Point, layer: i32, flag: i32, tint: vec3f, dx: vec2f, dy: vec2f, gx: vec2f, gy: vec2f) {
    let seed = p.mat.y;
    var across = vec3f(1., 0., 0.);
    var up = vec3f(0., 0., 1.);
    if abs(normal.y) <= .96 {
        across = normalize(cross(vec3f(0., 1., 0.), normal));
        up = cross(normal, across);
    }
    var uv = p.uv * .25;
    let near = rise(RELIEF_REACH, RELIEF_REACH * .55, dist);
    let deep = near > 0. && layer < 13;
    if deep {
        // walk along the line of sight through the relief
        let eye = vec3f(dot(to_eye, across), dot(to_eye, up), dot(to_eye, normal));
        let slope = -eye.xy / max(eye.z, .22) * .046 * near / 9.;
        var h = 1.;
        var s = textureSampleGrad(relief_map, maps, uv, layer, gx, gy).b;
        for (var i = 0; i < 9; i++) {
            if s >= h {
                break;
            }
            h -= 1. / 9.;
            uv += slope;
            s = textureSampleGrad(relief_map, maps, uv, layer, gx, gy).b;
        }
        uv -= slope * saturate((s - h) * 9.);
    }
    var a = textureSampleGrad(colour_map, maps, uv, layer, gx, gy);
    var f = textureSampleGrad(finish_map, maps, uv, layer, gx, gy);
    var r = textureSampleGrad(relief_map, maps, uv, layer, gx, gy);
    let sun = vec3f(dot(frame.sun, across), dot(frame.sun, up), dot(frame.sun, normal));
    if deep && sun.z > .02 {
        // and from there on toward the sun
        let way = sun.xy / max(sun.z, .2) * .046;
        var k = 0.;
        for (var i = 1; i <= 5; i++) {
            let f = f32(i) / 5. * (1. - r.b);
            k = max(k, textureSampleGrad(relief_map, maps, uv + way * f, layer, gx, gy).b - r.b - f - .02);
        }
        open_sun = mix(1., 1. - saturate(k * 7.), near);
    }
    if layer == PAVERS && dist < 420. {
        // smaller stones close by
        let z = select(2., 3., flag == 2);
        let k = rise(420., 230., dist);
        a = mix(a, textureSampleGrad(colour_map, maps, uv * z, layer, gx * z, gy * z), k);
        f = mix(f, textureSampleGrad(finish_map, maps, uv * z, layer, gx * z, gy * z), k);
        r = mix(r, textureSampleGrad(relief_map, maps, uv * z, layer, gx * z, gy * z), k);
    }
    var c = a.rgb;
    if layer == ASPHALT {
        c = asphalt(c, dx, dy);
    }
    c *= c;
    let tilt = r.xy * 2. - 1.;
    normal = normalize(normal + (across * tilt.x + up * tilt.y) * 1.5);
    open_sky = r.a;
    rough = f.r;
    shine = f.g;
    glass = f.b;
    photo = c * mix(vec3f(1.), tint * 1.12, a.a);

    // every window is its own: far away they blend into one
    let footprint = max(length(gx), length(gy)) * 4.;
    let blend = rise(.35, 1.1, footprint);
    let cell = floor(uv * 4.);
    let one = mix(hash(cell + seed * 3.1), .5, blend);
    if glass > .02 && layer < 13 {
        windows(uv, cell, layer, seed, one, blend, across, up);
    }

    let pane = mix(vec3f(.20, .30, .43), vec3f(.42, .52, .64), one * .6);
    card = mix(card * (.955 + .1 * f.a), pane, glass * select(.84, .5, layer < 2));
    if layer >= 13 {
        card *= .93 + .16 * dot(c, vec3f(.33));
    }
    if layer == 19 {
        card = vec3f(dot(card, vec3f(.333))) * vec3f(1., .995, .97);
    }
    if layer == 12 {
        card = mix(card, c * .5 + .35, .15 * (1. - a.a));
    }
    if layer == PAVERS && flag == 2 {
        // lamps along brick lanes
        let q = vec2f(abs(p.uv.x * 4.) - 3.4, rest(p.uv.y * 4., 21.) - 10.5);
        glow = (.22 + .78 * exp(-dot(q, q) / 50.)) * .3 * frame.night;
    }
}
// Whether there is light in a room. After so many seconds that may have changed, for each room at its own time. The
// clock starts again after 80 such evenings.
const EVENING = 125.;
fn lit(room: vec2f, share: f32) -> f32 {
    if frame.lit <= 0. {
        return 0.;
    }
    let evening = floor(frame.time / EVENING + hash(room + 5.1)) % 80.;
    return step(hash(room + evening * vec2f(17.3, 9.1)), share * frame.lit);
}
// Blinds, crooked panes and lights behind the windows.
fn windows(uv: vec2f, cell: vec2f, layer: i32, seed: f32, one: f32, blend: f32, across: vec3f, up: vec3f) {
    var other = hash(cell.yx + seed * 1.7 + 9.);
    crooked = (across * (one - .5) + up * (other - .5)) * .075 * rise(1500., 200., dist);
    let near = rise(900., 300., dist);
    let blind = step(1. - other * .75, fract(uv.y * 4.)) * step(.45, one);
    photo = mix(photo, vec3f(.42, .39, .33) * (.6 + .5 * one), blind * glass * .55 * near * f32(layer >= 2));
    rough = mix(rough, .35, blind * .5 * near);
    photo *= mix(1., .7 + .6 * one, glass * .5);
    if layer < 2 {
        photo *= mix(1., .55, glass);
    }
    // some houses are busier than others
    let busy = .35 + 1.1 * hash(vec2f(seed, 4.));
    let share = select(.30, .9, layer == 12) * busy;
    var on = lit(cell + seed * 5.3 + 2., share);
    if layer < 3 {
        // whole floors of offices
        on = max(on * .8, lit(vec2f(cell.y, seed), .13 * busy));
    }
    on = mix(on, share * frame.lit * .95, blend);
    other = mix(other, .5, blend);
    glow = on * glass * (.35 + .95 * other);
    glow_colour = mix(vec3f(1., .56, .24), vec3f(.86, .92, 1.), step(.8, other) * .8);
    if layer == 12 {
        glow_colour = mix(glow_colour, vec3f(1., .75, .45), .5);
    }
}

const SOLAR = 10;
const METAL = 11;
const PANE = 13;

// Blues of people's clothes in the paper look.
fn blue(flag: i32) -> vec3f {
    switch flag {
        case 20: { return vec3f(.035, .24, .66); }
        case 21: { return vec3f(.06, .38, .80); }
        case 22: { return vec3f(.30, .60, .88); }
        case 23: { return vec3f(.05, .15, .34); }
        case 24: { return vec3f(.40, .52, .68); }
        default: { return vec3f(.33, .43, .57); }
    }
}
// Surfaces of one colour, and lamps.
fn plain(p: Point, kind: i32, flag: i32, tint: vec3f) {
    if kind == METAL {
        rough = .38;
        shine = .55;
    } else if kind == PANE {
        rough = .08;
        shine = .8;
        glass = .8;
        card = mix(card, vec3f(.62, .74, .86), .7);
        photo *= .4;
        let g = abs(fract(p.uv * vec2f(3., 1.)) - .5);
        let bar = rise(.46, .475, max(g.x, g.y)) * step(.5, p.mat.y);
        card = mix(card, vec3f(.93), bar);
        photo = mix(photo, vec3f(.6), bar);
        shine *= 1. - bar * .8;
    } else if kind == SOLAR {
        let g = fract(p.uv * 2.);
        let bar = 1. - step(.06, g.x) * step(.06, g.y);
        photo = mix(photo, vec3f(.45), bar * .6);
        shine = .7;
        rough = .2;
        card = mix(vec3f(.36, .47, .62), vec3f(.75), bar);
    }
    if flag > 19 {
        card = blue(flag);
        return;
    }
    let night = frame.night;
    switch flag {
        case 0: {}
        case 1: { card = tint * 1.05; }
        case 2: { glow = frame.lit; }
        case 3: {
            // warning lights blink; what is part of a crane has a whole number here, and glows steadily
            let beat = abs(fract(frame.time * .5 + p.mat.y) - .5) * 2.;
            glow = night * select(mix(1.2, 5., rise(.35, .65, beat)), 3., fract(p.mat.y) == 0.);
            glow_colour = vec3f(1., .12, .06);
            card = mix(card, vec3f(.9, .5, .45), .5);
        }
        case 4: {
            glow = night * 1.7;
            glow_colour = tint * 1.6;
        }
        case 5: {
            glow = night * 2.6;
            glow_colour = tint;
        }
        case 6: {
            // brakes
            glow = p.mat.y;
            glow_colour = vec3f(1., .07, .04);
            card = mix(card, vec3f(.88, .46, .42), .6);
        }
        case 7, 8, 9: {
            // indicators, then the sign of a taxi
            glow = p.mat.y;
            glow_colour = select(vec3f(1., .46, .05), vec3f(1., .86, .5), flag == 9);
            card = mix(card, vec3f(.95, .80, .58), .6);
        }
        default: {
            // signals: red, amber, green, stop, walk
            glow = p.mat.y;
            glow_colour = vec3f(.05, .95, .38);
            if flag == 10 || flag == 13 {
                glow_colour = vec3f(1., .05, .03);
            } else if flag == 11 {
                glow_colour = vec3f(1., .50, .04);
            }
            photo = glow_colour * .10;
            card = mix(vec3f(.26, .30, .36), glow_colour, .2);
        }
    }
}

@fragment
fn fs(p: Point) -> @location(0) vec4f {
    begin(p);
    let layer = i32(p.mat.x + .5);
    let kind = i32(p.mat.z + .5);
    let flag = i32(p.mat.w + .5);
    let dx = dpdx(p.spot.xz);
    let dy = dpdy(p.spot.xz);
    let gx = dpdx(p.uv * .25);
    let gy = dpdy(p.uv * .25);
    let tint = p.col.rgb * p.col.rgb;
    if kind > 0 && kind < 10 {
        ground(layer, kind, p.uv, p.mat.y, tint, dx, dy);
    } else if layer < 32 {
        textured(p, layer, flag, tint, dx, dy, gx, gy);
    } else {
        plain(p, kind, flag, tint);
    }
    // pools of light below street lamps
    var lamps = select(1.9, 4.6, layer == ASPHALT);
    if (kind > 0 && kind <= 5) || (layer == PAVERS && flag == 2) {
        lamps = 0.;
    }
    return finished(tint, lamps, (flag == 3 || (flag > 5 && flag < 15)) && layer > 32, false, layer < 2);
}
