// The clear sky as a table: light scattered by air, dust and ozone, for every direction and height above the horizon.

const EARTH = 6360.0;           // kilometers
const TOP_OF_AIR = 6460.0;
const AIR = vec3f(5.802, 13.558, 33.1) * 1e-3;      // what a kilometer of clean air at the ground scatters
const DUST = 3.996e-3;
const DUST_LOSS = 4.44e-3;
const OZONE = vec3f(0.65, 1.881, 0.085) * 1e-3;

/// How much air, dust and ozone there is at a height, compared with where each is densest.
fn density(height: f32) -> vec3f {
    return vec3f(exp(-height / 8.0), exp(-height / 1.2) * frame.mie, max(0.0, 1.0 - abs(height - 25.0) / 15.0));
}

fn loss(d: vec3f) -> vec3f {
    return AIR * d.x + vec3f(DUST_LOSS) * d.y + OZONE * d.z;
}

/// How far it is from o in direction d to the far side of a ball round the middle of the earth.
fn to_shell(o: vec3f, d: vec3f, radius: f32) -> f32 {
    let b = dot(o, d);
    let h = b * b - (dot(o, o) - radius * radius);
    return select(-b + sqrt(max(h, 0.0)), -1.0, h < 0.0);
}

/// How much of the sun's light gets to a point.
fn sunlight_at(p: vec3f, sun: vec3f) -> vec3f {
    let b = dot(p, sun);
    let h = b * b - (dot(p, p) - EARTH * EARTH);
    if b < 0.0 && h > 0.0 && -b - sqrt(h) > 0.0 {
        return vec3f(0.0); // the earth is in the way
    }
    let stride = to_shell(p, sun, TOP_OF_AIR) / 8.0;
    var sum = vec3f(0.0);
    for (var i = 0; i < 8; i++) {
        sum += density(length(p + sun * (f32(i) + 0.5) * stride) - EARTH) * stride;
    }
    return exp(-loss(sum));
}

/// The light that comes from direction d when the sun, or the moon, stands at `sun`.
fn scattered(d: vec3f, sun: vec3f) -> vec3f {
    let eye = vec3f(0.0, EARTH + 0.15, 0.0);
    let reach = to_shell(eye, d, TOP_OF_AIR);
    let c = dot(d, sun);
    let by_air = 3.0 / (16.0 * PI) * (1.0 + c * c);
    let g = 0.78;
    let k = 1.0 + g * g - 2.0 * g * c;
    let by_dust = (1.0 - g * g) / (4.0 * PI * k * sqrt(k));

    var passed = vec3f(0.0);
    var once = vec3f(0.0);
    var often = vec3f(0.0);
    var begin = 0.0;
    for (var i = 0; i < 24; i++) {
        let end = reach * pow(f32(i + 1) / 24.0, 2.2);
        let stride = end - begin;
        let p = eye + d * (begin + end) * 0.5;
        begin = end;
        let here = density(length(p) - EARTH);
        passed += here * stride;
        let through = exp(-loss(passed));
        once += through * sunlight_at(p, sun) * (AIR * here.x * by_air + vec3f(DUST) * here.y * by_dust) * stride;
        often += through * (AIR * here.x + DUST * here.y) * stride * exp(-loss(here * 12.0));
    }
    let e = saturate((sun.y + 0.12) / 0.4);
    return once + often * 0.062 * vec3f(0.86, 0.97, 1.1) * e * e;
}

@fragment
fn paint_sky_table(in: Full) -> @location(0) vec4f {
    let height = in.uv.y * in.uv.y * PI * 0.5;
    let turn = (in.uv.x - 0.5) * TAU;
    let d = vec3f(sin(turn) * cos(height), sin(height), cos(turn) * cos(height));
    var c = scattered(d, frame.sun) * frame.sun_power * frame.sun_tint;
    if frame.night > 0.0 {
        c += scattered(d, frame.moon) * 0.05 * frame.night;
    }
    c += frame.night_color * (0.35 + 0.65 * exp(-height * 3.2));
    c = mix(c, luminance(c) * vec3f(0.90, 1.02, 1.08), frame.wash) * (1.0 + 1.6 * frame.wash);

    // in clear air an evening sky runs from cream over the roofs to a pale cold blue
    let near_sun = max(0.0, dot(d, normalize(vec3f(frame.sun.x, 0.05, frame.sun.z))));
    let cold = mix(vec3f(1.02, 1.04, 0.70), vec3f(0.62, 1.08, 1.12), ease(0.02, 0.62, height));
    let tint = mix(cold, vec3f(1.34, 0.98, 0.42), pow(near_sun, 9.0) * 0.7);
    c = mix(c, luminance(c) * tint * 2.1, frame.evening * (1.0 - 0.45 * pow(near_sun, 24.0)));

    let closed = frame.overcast * (0.62 + 0.55 * sin(height) + frame.pale * 0.62 * (1.0 - sin(height)));
    return vec4f(mix(c, closed, frame.over), 1.0);
}
