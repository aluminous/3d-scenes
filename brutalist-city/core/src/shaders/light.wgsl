// Lights the city: sun or moon, the sky, what facades and wet streets throw back. Weather lies on the surfaces here as well.

/// Where a pixel lies in the city.
struct Spot {
    p: vec3f,           // relative to the camera
    v: vec3f,           // direction from the camera
    plane: vec3f,       // which way the surface faces there, without its bumps
    away: f32,
    world: vec3f,       // comes round every 3072 m, and every size of a cell of noise below divides that
    flat_at: vec2f,     // on the ground
    turned_at: vec2f,   // the same, turned, so that two noises never line up
    pixel: f32,         // meters that a pixel of the finished picture covers there
    turn: f32,          // two values that differ from pixel to pixel. They drift at different rates: in step, their difference
    turn2: f32,         // would stay on the screen as a hatch
    open: f32,          // 1 under the open sky, 0 below a roof
    sky: f32,           // how much of the sky one sees from there
    ao: f32,            // dark corners
    wet: f32,
}

/// What it is made of.
struct Surface {
    color: vec3f,
    glow: vec3f,
    normal: vec3f,
    roughness: f32,
    kind: f32,
    indoors: bool,
    sky_indoors: f32,   // light from the sky that gets inside to this point
    pores: f32,         // 1 is a closed surface
}

// ---- the sky behind everything

fn stars(v: vec3f) -> vec3f {
    let a = v * 190.0;
    let cell = floor(a);
    let f = a - cell - 0.5;
    let h = rand2(cell.xy + cell.z * 37.0);
    let shine = ease(0.985, 1.0, h) * exp(-dot(f, f) * 26.0);
    return shine * frame.stars * mix(vec3f(1.0, 0.8, 0.6), vec3f(0.7, 0.85, 1.0), rand1(h * 99.0)) * 0.5 * saturate(v.y * 5.0);
}

fn moon(v: vec3f) -> vec3f {
    let near = dot(v, frame.moon);
    let craters = textureSampleLevel(cloud_noise, repeating, (v - frame.moon).xy * 38.0 + 0.3, 2.0).r;
    let disc = ease(0.99985, 0.99990, near) * vec3f(0.9, 0.95, 1.0) * (0.4 + 0.9 * craters) * frame.stars * 1.3;
    return disc + frame.stars * vec3f(0.5, 0.6, 0.8) * 0.06 * pow(saturate(near), 900.0);
}

fn sky_behind(v: vec3f, uv: vec2f) -> vec3f {
    var c = sky_color(v);
    if frame.stars > 0.01 {
        if v.y > 0.0 {
            c += stars(v);
        }
        c += moon(v);
    }
    let near = dot(v, frame.sun);
    c += frame.sun_color * frame.disc * (ease(0.99994, 0.99998, near) * 34.0 + pow(saturate(near), 2600.0) * 0.5);
    let cloud = textureSampleLevel(cloud_layer, clamped, uv, 0.0);
    return c * cloud.a + cloud.rgb;
}

// ---- how open a place is

/// How much of the sky one sees from a point above the street: four ways, three steps each through the map of heights.
fn sky_seen(s: Spot, n: vec3f) -> f32 {
    let up = abs(n.y);
    let ahead = atan2(n.z, n.x);
    let level = up > 0.6;
    let outward = normalize(n.xz + 1e-4);
    var sum = 0.0;
    var weight = 0.0;
    for (var i = 0; i < 4; i++) {
        let f = (f32(i) + s.turn) / 4.0;
        let angle = select(ahead + (f - 0.5) * PI * 0.94, f * TAU, up >= 0.6);
        let way = vec2f(cos(angle), sin(angle));
        var slope = 0.0;
        for (var k = 0; k < 3; k++) {
            let r = 2.2 * pow(5.2, f32(k) + s.turn2 * 0.9);
            slope = max(slope, (city_height(s.p.xz + way * r + n.xz * 0.7) - s.world.y) / r);
        }
        let hidden = slope / sqrt(1.0 + slope * slope);
        let share = select(max(0.15, dot(way, outward)), 1.0, level);
        sum += share * (1.0 - hidden * mix(0.9, 1.0, up) * select(1.0, hidden, level));
        weight += share;
    }
    return sum / weight;
}

// ---- weather

/// Rings that drops make in standing water. A slope.
fn ripples(p: vec2f, time: f32) -> vec2f {
    var slope = vec2f(0.0);
    for (var k = 0; k < 2; k++) {
        let q = p * select(3.3, 2.1, k == 0) + f32(k) * 7.7;
        let cell = floor(q);
        let h = rand22(cell);
        let age = fract(time * (0.7 + h.x * 0.5) + h.y);
        let v = q - cell - 0.5 - (h - 0.5) * 0.4;
        let d = length(v);
        let w = (d - age * 0.5) * 34.0;
        slope += v / max(d, 1e-3) * sin(w) * exp(-w * w * 0.06) * (1.0 - age) * step(d, 0.5);
    }
    return slope;
}

/// Puddles gather where the ground lies low and has open pores; everything else darkens and shines a little.
fn wet_ground(m: ptr<function, Surface>, s: Spot) {
    var n = noise(s.flat_at / 6.0).x * 0.50 + noise(s.flat_at.yx / 3.0 + 19.0).y * 0.30;
    n += fading_noise(s.turned_at / 0.6, 0.6, s.pixel).z * 0.13 + fading_noise(s.flat_at / 0.1875, 0.1875, s.pixel).x * 0.07;
    let low = n + (1.0 - (*m).pores) * 0.10;
    let puddle = ease(0.555 - 0.115 * frame.wet, 0.585 - 0.085 * frame.wet, low) * ease(0.3, 0.8, s.wet);
    let damp = s.wet * ease(0.62, 0.30, abs(n - 0.5) * (1.4 - frame.rain));
    (*m).color *= mix(1.0, 0.46, max(s.wet * 0.8, damp)) * mix(1.0, 0.5, puddle);
    (*m).roughness = mix(mix((*m).roughness, 0.26 + 0.30 * n, s.wet), 0.025, puddle);

    let drops = frame.rain * s.open * detail(0.22, s.pixel);
    var slope = vec2f(0.0);
    if drops > 0.0 {
        slope = ripples(s.flat_at, frame.time) * drops;
    }
    if puddle > 0.01 && s.away < 90.0 {
        let gusts = fading_noise(s.turned_at / 0.6 + frame.time * vec2f(0.9, 0.5), 0.6, s.pixel).xy - 0.5;
        let shiver = noise(s.flat_at / 0.24 - frame.time * vec2f(0.6, 1.1)).xy - 0.5;
        slope += (gusts * 0.5 + shiver * 0.35 * detail(0.24, s.pixel)) * 0.16 * (0.3 + frame.rain) * puddle;
    }
    let calm = mix((*m).normal, vec3f(0.0, 1.0, 0.0), max(puddle, s.wet * 0.35));
    (*m).normal = normalize(calm + vec3f(slope.x, 0.0, slope.y) * (0.05 + 0.12 * puddle));
}

/// Water runs down a wall in streaks.
fn wet_wall(m: ptr<function, Surface>, s: Spot) {
    let along = s.world.x + s.world.z;
    let streaks = fading_noise(vec2f(along / 0.5, s.world.y / 7.0), 0.5, s.pixel).x * 0.6
        + fading_noise(vec2f(along / 0.125 + 7.0, s.world.y / 2.3), 0.125, s.pixel).y * 0.4;
    let up = (*m).normal.y;
    var w = s.wet * step(-0.5, up);
    if up <= 0.5 {
        w *= mix(0.45, 1.0, ease(0.62 - 0.35 * frame.rain, 0.70 - 0.30 * frame.rain, streaks + 0.12 * frame.wet));
    }
    (*m).color *= mix(1.0, 0.50, w);
    (*m).roughness = mix((*m).roughness, mix(0.52, 0.24, ease(0.4, 0.62, streaks)), w);
}

fn wet_leaves(m: ptr<function, Surface>, s: Spot) {
    let w = s.wet * ease(-0.3, 0.5, (*m).normal.y);
    (*m).color *= mix(vec3f(1.0), vec3f(0.72, 0.76, 0.74), w);
    (*m).roughness = mix((*m).roughness, 0.5, w * 0.6);
}

/// The canal: waves of four sizes, rings of rain, and duckweed.
fn water(m: ptr<function, Surface>, s: Spot) {
    let t = frame.time;
    var slope = (noise(s.flat_at / 3.0 + t * vec2f(0.05, 0.09)).xy - 0.5) * 0.55;
    slope += (noise(s.turned_at / 1.2 - t * vec2f(0.13, 0.07)).xy - 0.5) * 0.40;
    slope += (fading_noise(s.flat_at.yx / 0.5 + t * vec2f(-0.21, 0.17), 0.5, s.pixel).zw - 0.5) * 0.26;
    slope += (fading_noise(s.turned_at / 0.2 + t * vec2f(0.4, 0.31), 0.2, s.pixel).xy - 0.5) * 0.16;
    slope *= (0.055 + 0.05 * noise(s.flat_at / 6.0 + t * 0.01).x) / (1.0 + s.away * 0.004);
    if frame.rain > 0.0 {
        slope += ripples(s.flat_at * 0.8, t) * frame.rain * 0.12 * detail(0.28, s.pixel);
    }
    let stirred = saturate(2.0 - 2.0 * (*m).pores); // see water() in ground.wgsl
    if stirred > 0.01 {
        let rings = ripples(s.flat_at * 1.7, t * 2.3) + ripples(s.turned_at * 2.6 + 5.0, t * 2.9);
        slope += rings * stirred * 0.09 * detail(0.3, s.pixel);
    }
    (*m).normal = normalize(vec3f(-slope.x, 1.0, -slope.y));

    let weed = ease(0.56, 0.74, noise(s.flat_at / 6.0 + t * vec2f(0.004, 0.012)).w * 0.6
        + noise(s.turned_at / 1.2 + t * 0.02).z * 0.25 + fading_noise(s.turned_at / 0.24, 0.24, s.pixel).y * 0.15);
    (*m).color = mix((*m).color, vec3f(0.034, 0.070, 0.040), weed * 0.6);
    (*m).roughness = mix((*m).roughness, 0.2, weed);
    if stirred > 0.6 {
        // froth, right below the rim of the bowl
        let bubbles = fading_noise(s.flat_at / 0.08 + t * vec2f(1.1, 0.7), 0.08, s.pixel).x * 0.6
            + fading_noise(s.turned_at / 0.05 - t * vec2f(0.9, 1.3), 0.05, s.pixel).y * 0.4;
        (*m).color = mix((*m).color, vec3f(0.42, 0.46, 0.46), ease(0.45, 0.75, bubbles) * ease(0.6, 1.0, stirred) * 0.8);
    }
}

/// Snow lies on what faces up, and sticks to walls on the side the wind comes from.
fn snow(m: ptr<function, Surface>, s: Spot) {
    let n = (*m).normal;
    let fine = fading_noise(s.flat_at / 0.375, 0.375, s.pixel).y;
    let patches = noise(s.flat_at / 6.0).z * 0.45 + noise(s.turned_at / 1.2).x * 0.33 + fine * 0.22;
    var depth = ease(0.35, 0.72, n.y + (patches - 0.5) * 0.42) * s.open;
    if n.y < 0.6 {
        let u = vec2f(s.world.x + s.world.z, s.world.y);
        let v = vec2f(0.8 * u.x + 0.6 * u.y, -0.6 * u.x + 0.8 * u.y);
        let windward = saturate(dot(n.xz, vec2f(0.55, -0.83)) * 1.3 + 0.12) * (1.0 - saturate(n.y));
        let clumps = fading_noise(v / 0.6, 0.6, s.pixel).x * 0.24 + fading_noise(u / 0.3, 0.3, s.pixel).y * 0.28
            + fading_noise(v / 0.12, 0.12, s.pixel).z * 0.28 + fading_noise(u / 0.05, 0.05, s.pixel).w * 0.20;
        let sticks = ease(0.40, 0.80, clumps + (1.0 - (*m).pores) * 0.45 + 0.25 * exp(-s.world.y / 0.6));
        depth = max(depth, windward * s.open * sticks * 0.42);
    }
    var bumpy = n;
    if (*m).kind == GROUND {
        depth *= 1.0 - 0.85 * ease(0.62, 0.22, (*m).pores); // where people walk and wheels run it is trodden away
        let bumps = (noise(s.flat_at / 0.75).xy - 0.5) + (fading_noise(s.turned_at / 0.2, 0.2, s.pixel).xy - 0.5);
        bumpy += vec3f(bumps.x, 0.0, bumps.y) * 0.10 * depth;
    }
    depth *= frame.snow * select(1.0, 0.35, (*m).kind == WATER);
    (*m).color = mix((*m).color, vec3f(0.78, 0.81, 0.86) * (0.94 + 0.12 * fine), depth);
    (*m).roughness = mix((*m).roughness, 0.75, depth);
    (*m).normal = normalize(mix(bumpy, vec3f(0.0, 1.0, 0.0), depth * 0.4));
}

// ---- reflections

/// Follows a ray across the picture. Returns where it meets something; w is 0 if it does not.
///
/// On every step from in front of the picture to behind it the ray closes in on the crossing, and it counts only if there is a
/// surface there. Judging the coarse step itself would give an answer that changes from frame to frame, and shows as speckle.
fn seen_in_picture(p: vec3f, r: vec3f, turn: f32) -> vec4f {
    var t = 0.25 + turn * 0.3;
    var before = 0.0;
    var in_front = true;
    for (var i = 0; i < 30; i++) {
        let c = frame.view * vec4f(p + r * t, 1.0);
        if c.w < 0.1 {
            break;
        }
        let uv = on_screen(c);
        if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) {
            break;
        }
        let behind = c.w - seen_at(uv);
        if behind > 0.0 && in_front {
            var a = before;
            var b = t;
            var gap = behind;
            for (var k = 0; k < 6; k++) {
                let middle = (a + b) * 0.5;
                let e = frame.view * vec4f(p + r * middle, 1.0);
                let g = e.w - seen_at(on_screen(e));
                if g > 0.0 {
                    b = middle;
                    gap = g;
                } else {
                    a = middle;
                }
            }
            if gap < 0.12 + b * 0.02 {
                return vec4f(p + r * b, 1.0);
            }
        }
        in_front = behind <= 0.0;
        before = t;
        t += max(0.3, t * 0.17);
        if t > 420.0 {
            break;
        }
    }
    return vec4f(0.0);
}

/// What a ray meets that leaves the picture: facades out of the map of heights, or the sky, behind some fog.
fn seen_beyond(p: vec3f, r: vec3f, roughness: f32, turn: f32) -> vec3f {
    var s = 2.0 * pow(1.25, turn);
    var wall = 0.0;
    var hit = 900.0;
    for (var i = 0; i < 24 && wall < 1.0; i++) {
        let q = p + r * s;
        wall = max(wall, saturate((city_height(q.xz) - q.y - frame.map.w) / (0.05 * s) + 0.5));
        if wall > 0.5 {
            hit = min(hit, s);
        }
        s *= 1.25;
    }
    let sky = panorama_color(vec3f(r.x, max(r.y, 0.02), r.z), roughness * 6.0);
    let c = mix(sky, facade_color(r), select(wall, 1.0, r.y < -0.02));
    let fog = mix(frame.cloud_shade * 0.62, sky_color(normalize(vec3f(r.x, 0.06, r.z))) * frame.fog_tint, 0.5);
    return mix(c, fog, 1.0 - exp(-fog_depth(p.y + frame.camera.y, max(r.y, 0.01), hit) * 0.8));
}

/// What is reflected towards r: the picture of the frame before where the ray meets something in it, else a guess.
fn reflected(p: vec3f, r: vec3f, m: Surface, turn: f32) -> vec3f {
    let hit = seen_in_picture(p, r, turn);
    var share = 0.0;
    var uv = vec2f(0.0);
    if hit.w > 0.0 && frame.restart < 0.5 {
        let c = frame.last_view * vec4f(hit.xyz + frame.camera_step, 1.0);
        if c.w > 0.0 {
            uv = c.xy / c.w * 0.5 + 0.5;
            let edge = min(uv, 1.0 - uv);
            share = ease(0.0, 0.09, edge.x) * ease(0.0, 0.09, edge.y);
        }
    }
    var beyond = vec3f(0.0);
    if share < 1.0 {
        if m.indoors { // walls about as light as this place
            beyond = sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * m.sky_indoors * 0.3 + frame.lamp_indoors * 0.10;
        } else {
            beyond = seen_beyond(p, r, m.roughness, turn);
        }
    }
    if share > 0.0 {
        // the few rays that happen to meet a lamp in the ceiling would show as specks on the floor
        let most = select(40.0, mix(40.0, 0.8 * frame.lamp_indoors.r, ease(0.05, 0.20, m.roughness)), m.indoors);
        let seen = textureSampleLevel(history, clamped, uv, 0.0).rgb;
        return mix(beyond, seen * min(1.0, most / max(max(seen.r, seen.g), max(seen.b, 1e-4))), share);
    }
    return beyond;
}

/// A rough surface reflects a little to all sides. Picks one direction out of the lobe, without its far tail, which is all noise.
fn rough_reflection(v: vec3f, n: vec3f, roughness: f32, turn: f32, turn2: f32) -> vec3f {
    let a = roughness * roughness;
    let angle = TAU * turn;
    let y = turn2 * 0.62;
    let up = sqrt((1.0 - y) / (1.0 + (a * a * 0.6 - 1.0) * y));
    let out = sqrt(1.0 - up * up);
    let t = normalize(select(cross(n, vec3f(1.0, 0.0, 0.0)), cross(n, vec3f(0.0, 1.0, 0.0)), abs(n.y) < 0.9));
    return reflect(v, t * cos(angle) * out + cross(n, t) * sin(angle) * out + n * up);
}

/// How much is reflected at the angle under which one sees the surface.
fn mirror_share(m: Surface, s: Spot, facing: f32) -> f32 {
    let slant = 1.0 - facing;
    if m.kind == WATER {
        return 0.05 + 0.95 * pow(slant, 3.6) * (1.0 - m.roughness);
    }
    var straight = 0.03;
    if m.kind == GLASS {
        straight = 0.07;
    } else if m.kind == ENAMEL {
        straight = 0.045;
    } else if m.kind == CHROME {
        straight = 0.55;
    }
    let share = straight + (1.0 - straight) * pow(slant, 5.0) * (1.0 - m.roughness * 0.75);
    if m.kind == GROUND {
        return share * mix(saturate(s.wet * 1.6) * ease(0.5, 0.4, m.roughness), 1.0, step(m.roughness, 0.05));
    }
    return share;
}

// ---- light

/// How much of the sun, or the moon, gets to a point: shadows of buildings, of clouds, and of the pores of the surface.
fn sun_reaches(m: Surface, s: Spot, facing: f32) -> f32 {
    if max(frame.light_color.r, frame.light_color.b) <= 1e-4 {
        return 0.0;
    }
    var lit = 0.0;
    if m.kind == LEAF {
        lit = soft_light(s.p, m.normal * 0.2, frame.light, s.turn);
    } else if facing >= 0.0 {
        lit = soft_light(s.p, m.normal, s.plane, s.turn);
    }
    if lit <= 0.0 {
        return 0.0;
    }
    let to_cloud = frame.light.xz / max(frame.light.y, 0.12) * 600.0;
    let cloud = textureSampleLevel(cloud_noise, repeating, (s.world.xz + to_cloud) / 3072.0 + frame.cloud_drift * 0.34, 1.0).r;
    lit *= mix(1.0, ease(0.3, 0.62, 1.05 - cloud), frame.cloud_shadow);
    if m.kind == PLAIN || m.kind == GROUND {
        lit *= mix(1.0, saturate(facing * 1.6 + 2.2 * m.pores * m.pores - 1.1), 0.75);
    }
    return select(lit, lit * 0.5, m.indoors);
}

/// Light that the sunny parts of the street throw back, relative to that of the sun.
fn thrown_back(m: Surface, s: Spot) -> f32 {
    let usual = usual_bounce(m.normal, s.sky);
    let known = saturate(min(s.p.z - frame.bounced.x, frame.bounced.y - s.p.z) / 24.0 - 0.25);
    if known <= 0.0 {
        return usual;
    }
    let found = textureSampleLevel(bounced, around, place_in_grid(s.p + m.normal * 3.0), 0.0);
    // the rest has gone to and fro many times, so it comes from everywhere
    return mix(usual, max(dot(found.xyz, m.normal) + found.w, 0.0) * 0.9 + usual * 0.55, known);
}

/// Light from the sky, and what the street throws back.
fn light_all_round(m: Surface, s: Spot) -> vec3f {
    if m.indoors {
        return sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * m.sky_indoors;
    }
    let down = saturate(0.5 - 0.5 * m.normal.y);
    var sky = sky_light(m.normal) * frame.ambient * mix(s.sky, mix(0.45, 1.0, s.open), down * 0.6);
    if m.kind == LEAF {
        sky *= 1.5; // leaves pass light on to one another
    }
    return sky + frame.light_color * thrown_back(m, s) * vec3f(1.05, 0.98, 0.88);
}

/// The glint of the sun itself.
fn glint(m: Surface, s: Spot, facing: f32, to_eye: f32) -> f32 {
    let half_way = normalize(frame.light - s.v);
    let a = max(m.roughness * m.roughness, 0.004);
    let c = saturate(dot(m.normal, half_way));
    let d = c * c * (a * a - 1.0) + 1.0;
    let k = a * 0.5 + 0.05;
    let shape = a * a / (PI * d * d) / ((to_eye * (1.0 - k) + k) * (facing * (1.0 - k) + k) * 4.0);
    let share = 0.04 + 0.96 * pow(1.0 - saturate(dot(half_way, -s.v)), 5.0);
    let smooth_kind = m.kind == GLASS || m.kind == WATER || m.kind > 6.0;
    return min(shape * share, select(4.0, 60.0, smooth_kind)) * facing;
}

@fragment
fn paint_light(in: Full) -> @location(0) vec4f {
    let here = vec2i(in.pixel.xy);
    let depth = textureLoad(depth_map, here, 0);
    var s: Spot;
    s.p = position_at(in.uv, depth);
    s.v = normalize(s.p);
    let plane = normalize(cross(dpdx(s.p), dpdy(s.p)));
    if depth >= 1.0 {
        return vec4f(sky_behind(s.v, in.uv), 1.0);
    }

    let color = textureLoad(paint_color, here, 0);
    let shape = textureLoad(paint_shape, here, 0);
    let glow = textureLoad(paint_glow, here, 0);
    var m: Surface;
    m.color = color.rgb * color.rgb;
    m.glow = glow.rgb;
    m.pores = glow.a;
    m.normal = unfold(shape.xy);
    m.roughness = shape.z;
    m.indoors = shape.w > 4.5 && shape.w < 6.0;
    m.sky_indoors = shape.w - INDOORS;
    m.kind = select(shape.w, INDOORS, m.indoors);

    // where an edge runs between the pixels, their places do not tell which way the surface faces
    let facing_us = plane * -sign(dot(plane, s.v));
    s.plane = select(m.normal, facing_us, dot(facing_us, m.normal) > 0.7);
    s.away = length(s.p);
    s.world = s.p + frame.camera;
    s.flat_at = s.world.xz;
    s.turned_at = vec2f(0.6 * s.flat_at.x + 0.8 * s.flat_at.y, -0.8 * s.flat_at.x + 0.6 * s.flat_at.y);
    s.turn = spread(in.pixel.xy, 0.7548777);
    s.turn2 = spread(in.pixel.yx + vec2f(37.0, 17.0), 0.5698403);
    s.pixel = s.away * 1.1 / frame.zoom / frame.size.y * 2.0 * frame.fine;
    if m.kind == GROUND || m.kind == WATER {
        s.pixel /= pow(max(0.05, -s.v.y), 0.7); // a pixel covers more ground the flatter it is seen
    }

    var roof = 1.0;
    s.sky = 1.0;
    if !m.indoors {
        let around_here = s.p.xz + (vec2f(s.turn, s.turn2) - 0.5) * 1.4 + m.normal.xz * 0.6;
        roof = ease(0.6, 2.2, city_height(around_here) - s.world.y);
        s.sky = sky_seen(s, m.normal);
    }
    s.open = 1.0 - roof;
    s.sky = mix(s.sky, 1.0, ease(230.0, 330.0, s.away) * 0.6);
    // light that has already gone to and fro between facades fills the street
    s.sky = mix(0.34 + 0.10 * saturate(s.world.y / 60.0), 1.0, s.sky) * mix(1.0, 0.5, roof * step(-0.5, m.normal.y));
    s.ao = color.a * textureSampleLevel(occlusion, clamped, in.uv, 0.0).r;
    s.wet = select(frame.wet * s.open, 0.0, m.kind == GLASS || m.kind > 6.0);

    if s.wet > 0.0 || frame.rain > 0.0 {
        if m.kind == GROUND {
            wet_ground(&m, s);
        } else if m.kind == PLAIN {
            wet_wall(&m, s);
        } else if m.kind == LEAF {
            wet_leaves(&m, s);
        }
    }
    if m.kind == WATER {
        water(&m, s);
    }
    if frame.snow > 0.01 && m.kind != GLASS && m.kind < 6.0 && !m.indoors {
        snow(&m, s);
    }

    let slant = dot(m.normal, frame.light);
    let sun = sun_reaches(m, s, slant);
    var received = saturate(slant);
    if m.kind == LEAF {
        received = 0.55 * saturate(slant * 0.5 + 0.5) + 0.5 * pow(saturate(dot(s.v, frame.light)), 4.0);
        s.ao = mix(s.ao, 1.0, 0.25);
    }
    var c = m.color * frame.light_color * received * sun / PI;
    // in a corner light goes to and fro and takes on the color of the walls
    let corner = mix(vec3f(1.0), m.color * 1.6 + 0.25, 0.35 * (1.0 - s.ao));
    c += m.color * light_all_round(m, s) * s.ao * corner * select(1.0, 0.25, m.kind == CHROME);
    if m.indoors {
        m.glow *= 0.35 + 0.65 * s.ao;
    }

    let to_eye = saturate(-dot(m.normal, s.v));
    let mirrors = m.kind == GLASS || m.kind == WATER || m.kind > 6.0 || (m.indoors && m.roughness < 0.45)
        || (m.roughness < 0.5 && (m.kind == GROUND || s.wet > 0.2));
    if mirrors {
        let share = mirror_share(m, s, to_eye);
        if share > 0.0 {
            var r = reflect(s.v, m.normal);
            if m.roughness > 0.09 {
                r = rough_reflection(s.v, m.normal, m.roughness, s.turn, s.turn2);
            }
            if m.kind == GROUND || m.kind == WATER {
                r.y = abs(r.y) + 0.004;
            }
            var mirrored = reflected(s.p + m.normal * 0.06, normalize(r), m, s.turn);
            if m.kind == GROUND {
                mirrored *= mix(0.10, 1.0, ease(0.10, 0.50, s.ao)); // under a bus there is only the bus to see
            }
            c = mix(c, mirrored, share);
        }
    }
    if sun > 0.0 && slant > 0.0 {
        c += glint(m, s, slant, to_eye) * sun * frame.light_color;
    }
    if frame.flash > 0.0 {
        let hit = 0.4 + 1.3 * saturate(dot(m.normal, frame.flash_dir));
        c += frame.flash * m.color * vec3f(0.7, 0.8, 1.0) * hit * s.sky * 3.0;
    }
    return vec4f(c + m.glow, 1.0);
}
