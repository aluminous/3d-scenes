// The water itself. One shader for the surface and the cut faces.

struct Side {
    @builtin(position) at: vec4f,
    @location(0) p: vec3f,
    @location(1) @interpolate(flat, either) face: u32, // 0 the top, 1..4 the cut faces +x -x +z -z, 5 the underside
}

struct Corner {
    uv: vec2f, // on the top or the underside, or along a cut face and up
    face: u32,
}
/// The mesh of the block: its top as a grid, then the four cut faces as strips, and its underside.
fn corner(i: u32) -> Corner {
    let row = frame.shell + 1;
    let n = f32(frame.shell);
    if i < row * row {
        return Corner(vec2f(f32(i % row), f32(i / row)) / n, 0);
    }
    let k = i - row * row;
    if k >= 8 * row {
        return Corner(vec2f(f32(k & 1), f32((k >> 1) & 1)), 5);
    }
    return Corner(vec2f(f32(k % (2 * row) / 2) / n, f32(k & 1)), 1 + k / (2 * row));
}
/// Where a corner of a cut face is, seen from above.
fn on_face(c: Corner) -> vec2f {
    let along = c.uv.x * 2.0 - 1.0;
    let side = select(-1.0, 1.0, (c.face & 1) == 1);
    return select(vec2f(along, side), vec2f(side, along), c.face < 3) * HALF;
}
fn facing_away(face: u32) -> bool {
    if face == 5 {
        return frame.eye.y > frame.base;
    }
    let toward = select(frame.eye.z, frame.eye.x, face < 3);
    return face > 0 && toward * select(-1.0, 1.0, (face & 1) == 1) < HALF;
}
/// Places a corner, or leaves out the whole face.
fn place(p: vec3f, face: u32) -> Side {
    return Side(select(frame.view * vec4f(p, 1.0), vec4f(2.0, 2.0, 2.0, 1.0), facing_away(face)), p, face);
}

@vertex
fn water_mesh(@builtin(vertex_index) i: u32) -> Side {
    let c = corner(i);
    if c.face == 0 {
        let x = (c.uv - 0.5) * SIDE;
        return place(vec3f(x.x, level(x), x.y), 0);
    }
    let x = on_face(c);
    let low = land(x);
    return place(vec3f(x.x, mix(low, max(level(x), low), c.uv.y), x.y), c.face);
}

fn surface_normal(x: vec2f) -> vec3f {
    let s = textureSampleLevel(surf, clamped, on_map(x), 0.0);
    return normalize(vec3f(-s.y, 1.0, -s.z));
}
fn fresnel(c: f32, eta: f32) -> f32 { // eta: index on this side / index on the far side
    let s2 = eta * eta * (1.0 - c * c);
    if s2 >= 1.0 {
        return 1.0;
    }
    let t = sqrt(1.0 - s2);
    let a = (eta * c - t) / (eta * c + t);
    let b = (c - eta * t) / (c + eta * t);
    return 0.5 * (a * a + b * b);
}

// A pixel sees a thin cone, not a ray, and the cone opens where the surface bends within the pixel. What it lands on is
// averaged over its width there: 'pixel' at the surface, and 'spread' more for every unit of length.
var<private> pixel: f32;
var<private> spread: f32;
var<private> blur: f32;

/// The beam through the cut face without its pattern, cheap enough for every step through the haze.
fn plain_beam(p: vec3f, k: vec3f) -> vec3f {
    let t = (p.x - sign(frame.sun.x) * HALF) / frame.ray_x.x;
    let e = p - frame.ray_x * t;
    return frame.beam_x * exp(-k * t) * ramp(0.02, -0.05, e.y) * ramp(frame.bed.x, frame.bed.y, e.y) * ramp(HALF, HALF - 0.05, abs(e.z)) * 0.9;
}
/// Light scattered towards the eye along a stretch of water. 'through' is what is left of the light behind it.
fn haze(ro: vec3f, rd: vec3f, len: f32, through: ptr<function, vec3f>) -> vec3f {
    let k = frame.absorb + frame.scatter;
    let dt = len / f32(frame.haze);
    let fade = exp(-k * dt);
    let c = dot(rd, frame.ray);
    let phase = 0.24 + 0.36 * pow(saturate(0.5 - 0.5 * c), 3.0) + 0.12 * c * c;
    var t = *through * exp(-k * dt * 0.5);
    var sum = vec3f(0.0);
    for (var i = 0u; i < frame.haze; i++) {
        let p = ro + rd * (f32(i) + 0.5) * dt;
        let shaft = caustic(p, 4.2 + blur); // soft enough for the few steps not to show
        let sun = frame.beam * exp(-k * max(-p.y, 0.0) / -frame.ray.y) * mix(1.0, shaft, 0.85) * step(1e-4, shaft) + plain_beam(p, k);
        sum += t * (sun * phase + ambient(p) * 0.8);
        t *= fade;
    }
    *through *= exp(-k * len);
    return sum * frame.scatter * dt;
}

fn seabed(p: vec3f, dist: f32) -> vec3f {
    let size = (pixel + spread * dist) * 1.4;
    let lod = log2(size * 1024.0); // detail that a pixel can still show, for a map of 1024 to the unit
    let g = textureSampleLevel(terrain, clamped, on_map(p.xz), map_lod(size, terrain));
    var n = vec3f(g.y, sqrt(max(1.0 - g.y * g.y - g.z * g.z, 0.02)), g.z);
    let side = select(p.xy, p.zy, abs(n.x) > abs(n.z));
    let s = sand_lod(select(side, p.xz, abs(n.y) > 0.55), lod - 0.4);
    n = normalize(n + vec3f(s.y, 0.0, s.z) * 1.2);
    let d = max(-p.y, 0.0);
    let k = frame.absorb + frame.scatter;
    let focus = max(0.35 + dist * 0.05 + blur, map_lod(size, caustics) - 0.5);
    var light = frame.beam * exp(-k * d / -frame.ray.y) * caustic(p, focus) * max(dot(n, -frame.ray), 0.0);
    if (frame.things & 1) != 0 {
        light *= sunk_at(p, 0.004 + 0.0012 * d);
    }
    let a = across(p);
    light += frame.beam_x * exp(-k * a.y) * a.x * max(dot(n, -frame.ray_x), 0.0);
    light += ambient(p) * mix(0.35, 1.0, g.w) * g.w * (0.75 + 0.25 * n.y);
    // Darker, coarser grains gather between the ripples
    let ripple = (g.x - textureSampleLevel(terrain, clamped, on_map(p.xz), 4.5).x) / 0.036;
    // Further into the water the pattern is stronger, to survive the haze, and the sand paler, to keep the water clear
    let far = ramp(0.2, 3.0, dist);
    var c = sand_colour(0.5 + mix(0.9, 1.9, far) * (s.x - 0.5) + 0.22 * clamp(ripple, -1.0, 1.0), 0.0);
    c *= mix(vec3f(1.0), vec3f(0.93, 1.10, 1.24), far);
    let at = select(select(p.xy, p.zy, abs(n.x) > abs(n.z)), p.xz, abs(n.y) > 0.45);
    var frayed = p.xz;
    if frame.stuff == 1 {
        frayed += 0.11 * (noise(at * 0.45, max(lod - 1.2, 0.0)).ba - 0.5); // the crusts on a reef have ragged edges
    }
    let other = textureSampleLevel(ground_tint, clamped, on_map(frayed), map_lod(size, ground_tint));
    if other.a > 0.0 {
        let knobs = noise(at * 0.31, max(lod - 1.7, 0.0)).r;
        let fine = noise(at * 0.83 + 0.4, max(lod - 0.3, 0.0)).b;
        c = mix(c, other.rgb * other.rgb * (0.45 + 0.55 * knobs + 0.7 * fine + 0.9 * (s.x - 0.5)), other.a);
    }
    return c * light;
}

/// The hull as seen by rays inside the water.
fn boat_in_water(p: vec3f, q: vec3f) -> vec3f {
    let n = boat_normal(q, 0.03);
    let k = frame.absorb + frame.scatter;
    let bounce = caustic(vec3f(p.x, -2.5, p.z), 3.0);
    var light = ambient(p) * (0.55 + 0.45 * n.y) + frame.bounce * (0.4 + 0.6 * bounce) * max(-n.y, 0.0);
    light += frame.beam * exp(-k * max(-p.y, 0.0)) * max(dot(n, -frame.ray), 0.0) * caustic(p + n * 0.05, 1.0);
    let paint = mix(vec3f(0.035, 0.07, 0.10), vec3f(0.02, 0.05, 0.09), ramp(0.005, 0.025, q.y)); // antifouling, boot stripe
    return mix(paint, vec3f(0.86, 0.87, 0.86), ramp(0.04, 0.06, q.y)) * light;
}
/// The boat above the water, as ripples show it: without its details, which they blur.
fn boat_in_air(q: vec3f) -> vec3f {
    let n = boat_normal(q, 0.08);
    let bottom = ramp(0.08, -0.02, q.y);
    let glass = ramp(0.42, 0.56, q.y) * ramp(0.80, 0.66, q.y);
    return vec3f(0.86, 0.87, 0.86) * (1.0 - 0.9 * bottom) * (1.0 - 0.55 * glass) * (frame.sunlight * 0.4 * max(dot(n, frame.sun), 0.0) + sky_light(n));
}

/// Distance to the ground, or 1e9.
fn hit_land(ro: vec3f, rd: vec3f, far: f32) -> f32 {
    var t = 0.0;
    var before = 0.0;
    for (var i = 0u; i < frame.land; i++) {
        let p = ro + rd * t;
        let gap = p.y - land(p.xz);
        if gap < 0.0 {
            for (var j = 0; j < 5; j++) {
                let m = 0.5 * (before + t);
                let c = ro + rd * m;
                if c.y < land(c.xz) {
                    t = m;
                } else {
                    before = m;
                }
            }
            return 0.5 * (before + t);
        }
        before = t;
        t += max(gap * 0.62, 0.03);
        if t > far {
            return 1e9;
        }
    }
    return select(1e9, t, t < far);
}
/// Distance to the surface from below, or 1e9.
fn hit_surface(ro: vec3f, rd: vec3f, far: f32) -> f32 {
    let a = max((-1.2 - ro.y) / rd.y, 0.02);
    let b = min((1.6 - ro.y) / rd.y, far);
    if a >= b {
        return 1e9;
    }
    let dt = (b - a) / 12.0;
    var t = a;
    for (var i = 0; i < 13; i++) {
        let p = ro + rd * t;
        if p.y > level(p.xz) {
            var before = t - dt;
            for (var j = 0; j < 4; j++) {
                let m = 0.5 * (before + t);
                let c = ro + rd * m;
                if c.y > level(c.xz) {
                    t = m;
                } else {
                    before = m;
                }
            }
            return max(0.5 * (before + t), 0.01);
        }
        t += dt;
    }
    return 1e9;
}

fn wavelets(uv: vec2f, lod: f32) -> vec2f { // slope of a fine grain
    return vec2f(noise(uv + vec2f(0.004, 0.0), lod).a, noise(uv + vec2f(0.0, 0.004), lod).a) - noise(uv, lod).a;
}

// The things in the water are drawn beforehand, as they look through a flat surface. This finds what a ray that was bent
// by a wave meets instead: it walks along the ray, and asks at every step what flat water shows of that place.

struct Thing {
    colour: vec4f, // and cover
    t: f32,        // distance along the ray
}
fn softly(grow: f32, t: f32) -> f32 { // a small wave spreads one pixel over many
    return clamp(log2(1.0 + grow * max(t, 0.0) / pixel), 0.0, 4.0);
}
fn on_screen(p: vec3f) -> vec2f {
    let s = frame.view * vec4f(p, 1.0);
    return vec2f(0.5, -0.5) * s.xy / s.w + 0.5;
}
fn thing_behind_cut(at: vec2i) -> Thing { // the cut faces are flat already
    let d = textureLoad(seen_at, at, 0, 0).xy;
    if d.y < 0.01 {
        return Thing(vec4f(0.0), 1e9);
    }
    return Thing(textureLoad(seen, at, 0, 0), d.x / d.y);
}
fn thing_ahead(ro: vec3f, rd: vec3f, end: f32) -> Thing {
    var r = refract(normalize(ro - frame.eye), vec3f(0.0, 1.0, 0.0), 1.0 / INDEX); // the way the ray would have taken through flat water
    let dt = end / f32(frame.search);
    var t = dt;
    var before = 0.0;
    for (var i = 0u; i < frame.search; i++) {
        var depth = 0.0;
        for (var j = 0; j < 2; j++) { // at first where the ray is by now, then right where it met something
            let p = ro + rd * t;
            var x = p;
            depth = p.y / r.y;
            if p.y < 0.0 {
                r = refract(normalize(p - r * depth - frame.eye), vec3f(0.0, 1.0, 0.0), 1.0 / INDEX);
                depth = p.y / r.y;
                x = p - r * depth;
            }
            let uv = on_screen(x);
            let lod = softly(spread, t);
            let d = textureSampleLevel(seen_at, clamped, uv, 1, lod).xy;
            if d.y < 0.05 {
                break;
            }
            let there = d.x / d.y;
            if j == 0 {
                if there > depth + 0.05 || there < before - 0.35 {
                    break;
                }
                t += there - depth;
            } else if abs(there - depth) < 0.45 {
                return Thing(textureSampleLevel(seen, clamped, uv, 1, lod), max(t, 0.0));
            }
        }
        before = depth;
        t = dt * f32(i + 2);
    }
    return Thing(vec4f(0.0), 1e9);
}
/// The same for the mirror image of whatever stands out of the water.
fn thing_mirrored(ro: vec3f, rd: vec3f, grow: f32) -> vec4f {
    var t = 0.45;
    var before = 0.0;
    for (var i = 0; i < 6; i++) {
        let next = t * 1.75;
        var depth = 0.0;
        for (var j = 0; j < 2; j++) {
            var p = ro + rd * t;
            p.y = -p.y;
            depth = p.y / normalize(p - frame.eye).y;
            let uv = on_screen(p);
            let lod = softly(grow, t);
            let d = textureSampleLevel(seen_at, clamped, uv, 2, lod).xy;
            if d.y < 0.05 {
                break;
            }
            let there = d.x / d.y;
            if j == 0 {
                if there > depth + 0.05 || there < before - 0.4 {
                    break;
                }
                t += there - depth;
            } else if abs(there - depth) < 0.5 {
                return textureSampleLevel(seen, clamped, uv, 2, lod);
            }
        }
        before = depth;
        t = next;
    }
    return vec4f(0.0);
}

// What a ray in the water runs into
const FACE_X = 1;
const FACE_Z = 2;
const SURFACE = 3;
const LAND = 4;
const BOAT = 5;

/// Follows a ray through the water: seabed, hull, things, mirror images in the faces, and out again.
fn trace(from_: vec3f, towards: vec3f, face: u32, at: vec2i) -> vec3f {
    var ro = from_;
    var rd = towards;
    var through = vec3f(1.0);
    var sum = vec3f(0.0);
    var total = 0.0;
    for (var b = 0u; b < frame.bounces; b++) {
        let w = (select(vec2f(-1.0), vec2f(1.0), rd.xz > vec2f(0.0)) * HALF - ro.xz) / rd.xz;
        var end = max(min(w.x, w.y), 0.0);
        var hit = select(FACE_Z, FACE_X, w.x < w.y);
        if rd.y > 0.0 {
            let t = hit_surface(ro, rd, end);
            if t < end {
                end = t;
                hit = SURFACE;
            }
        }
        var met = vec4f(0.0); // the thing in the way: its colour and cover, and how far off it is
        var off = 1e9;
        let ask = b == 0 && (frame.things & 1) != 0;
        if ask && face != 0 {
            let thing = thing_behind_cut(at);
            met = thing.colour;
            off = thing.t;
            if met.a > 0.98 {
                end = min(end, off + 0.05);
            }
        }
        var t = hit_land(ro, rd, end);
        if t < end {
            end = t;
            hit = LAND;
        }
        if ask && face == 0 {
            let thing = thing_ahead(ro, rd, end);
            met = thing.colour;
            off = thing.t;
        }
        let boat = meet_boat(ro, rd, end, pixel + spread * total, spread);
        t = boat.t;
        if met.a > 0.0 && off < min(t, end + 0.3) {
            let near = min(off, end);
            sum += haze(ro, rd, near, &through) + through * met.rgb;
            through *= 1.0 - met.a;
            if met.a > 0.98 {
                return sum;
            }
            ro += rd * near;
            end -= near;
            t -= near;
            total += near;
        }
        if boat.cover > 0.98 {
            end = t;
            hit = BOAT;
        } else if boat.cover > 0.0 { // past the edge of the hull
            sum += through * exp(-(frame.absorb + frame.scatter) * t) * boat.cover * boat_in_water(ro + rd * t, boat.q);
            through *= 1.0 - boat.cover;
        }
        sum += haze(ro, rd, end, &through);
        total += end;
        let p = ro + rd * end;
        if hit == LAND {
            return sum + through * seabed(p, total);
        }
        if hit == BOAT {
            return sum + through * boat_in_water(p, boat.q);
        }
        var n: vec3f;
        if hit == FACE_X {
            n = vec3f(-sign(rd.x), 0.0, 0.0);
        } else if hit == FACE_Z {
            n = vec3f(0.0, 0.0, -sign(rd.z));
        } else {
            n = -surface_normal(p.xz);
        }
        let f = fresnel(max(dot(n, -rd), 0.0), INDEX);
        if f < 0.999 {
            let away = refract(rd, n, INDEX);
            var beyond = sky(away);
            if hit == SURFACE {
                let above = meet_boat(p, away, 9.0, 0.01, 0.03);
                if above.cover > 0.0 {
                    beyond = mix(beyond, boat_in_air(above.q), above.cover);
                }
                beyond = mix(beyond, frame.sky_up * 0.8 + 0.2, saturate(textureSampleLevel(foam_map, clamped, on_map(p.xz), 1.0).r) * 0.7);
            }
            sum += through * (1.0 - f) * beyond;
        }
        through *= f;
        if max(through.g, through.b) < 0.02 {
            return sum;
        }
        rd = reflect(rd, n);
        ro = p + n * 0.004;
    }
    return sum + through * ambient(ro) * frame.scatter / (frame.absorb + frame.scatter) * 1.5;
}

@fragment
fn water(in: Side) -> @location(0) vec4f {
    let p = in.p;
    let v = normalize(frame.eye - p);
    let px = dpdx(p);
    let py = dpdy(p);
    let foot = max(length(px), length(py)); // size of a pixel on the water
    let top = in.face == 0;
    let uv = on_map(p.xz);
    // Slopes are averaged over the pixel, or far ripples would turn into glitter
    let s = textureSampleLevel(surf, clamped, uv, max(0.25 * log2(max(dot(px, px) * dot(py, py), 1e-12)) + map_lod(1.0, surf), 0.0));
    let up = normalize(vec3f(-s.y, 1.0, -s.z));
    let bevel = max(0.055, foot * 3.0); // the block's edges are slightly rounded
    var n: vec3f;
    var rim = 0.0;
    if top {
        if land(p.xz) > p.y + 0.04 { // under the coast
            discard;
        }
        if boat_distance((frame.to_boat * vec4f(p, 1.0)).xyz) < -0.03 {
            discard;
        }
        let e = saturate((bevel - (HALF - abs(p.xz))) / bevel);
        n = normalize(up + vec3f(e.x * e.x * sign(p.x), 0.0, e.y * e.y * sign(p.z)) * 1.6);
        rim = max(e.x, e.y);
    } else {
        let s = select(-1.0, 1.0, (in.face & 1) == 1);
        let side = select(vec3f(0.0, 0.0, s), vec3f(s, 0.0, 0.0), in.face < 3);
        let along = select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 0.0, 1.0), in.face < 3);
        let a = dot(p, along);
        let high = max(bevel - (level(p.xz) - p.y), 0.0) / bevel;
        let end = max(bevel - (HALF - abs(a)), 0.0) / bevel;
        // Still water would give a dead flat face; a film running down it does not
        let film = vec2f(a * 0.09, p.y * 0.045 + frame.side_drift);
        let bend = noise(film + vec2f(0.03, 0.0), 2.0).b - noise(film, 2.0).b;
        n = normalize(side + along * bend * 0.12 + up * high * high + along * sign(a) * end * end * 0.9);
    }
    let nx = dpdx(n);
    let ny = dpdy(n);
    let turn = dot(nx, nx) + dot(ny, ny);
    var c = dot(n, v);
    if c < 0.03 {
        n = normalize(n + v * (0.03 - c));
        c = 0.03;
    }

    var f = fresnel(c, 1.0 / INDEX);
    if top {
        f = min(f * 2.1 + 0.005, 1.0); // a polished look: twice the mirror of real water, so that waves show from above
    }
    pixel = foot;
    blur = select(0.0, 0.6, top);
    spread = min(sqrt(turn) * (1.0 - c / sqrt(INDEX * INDEX - 1.0 + c * c)), 0.25);
    var refracted = trace(p - n * 0.003, refract(-v, n, 1.0 / INDEX), in.face, vec2i(in.at.xy));

    let foam = textureSampleLevel(foam_map, clamped, uv, 0.0);
    var sun = 1.0;
    var r = reflect(-v, n);
    var mirrored: vec3f;
    if top {
        sun = sun_at(p, up, foot);
        r.y = abs(r.y);
        mirrored = sky_mirror(r);
        // A steep wave can sweep the whole yacht across a few pixels: its mirror image then blurs away
        let grow = 0.02 + 2.0 * sqrt(turn);
        let boat = meet_boat(p + n * 0.02, r, 9.0, foot + 0.01, grow);
        let cover = boat.cover * (1.0 - ramp(0.07, 0.21, foot + grow * min(boat.t, 9.0)));
        if cover > 0.0 {
            mirrored = mix(mirrored, boat_in_air(boat.q), cover);
        }
        if (frame.things & 2) != 0 {
            let c = thing_mirrored(p, r, 2.0 * sqrt(turn));
            mirrored = mix(mirrored, c.rgb / max(c.a, 1e-3), c.a * (1.0 - cover));
        }
        // Air stirred into the water lights it up from within
        refracted = mix(refracted, vec3f(0.42, 0.86, 0.80) * (frame.sunlight * 0.32 * sun + frame.sky_up * 0.55), saturate(foam.g) * 0.62);
    } else {
        mirrored = sky(r);
    }

    var col = mix(refracted, mirrored, f);
    let hv = normalize(v + frame.sun);
    let x = p.xz - textureSampleLevel(shift, clamped, uv, 0.0).xy; // rides on the waves
    var facet = n;
    if top && dot(n, hv) > 0.85 {
        // Wavelets too small for the surface map. They only show where they break up the sun's reflection
        let lod = max(log2(foot * 0.62 * 1024.0), 0.0) + 0.5;
        let g = wavelets(x * 0.62 + frame.wavelets, lod) + wavelets(x.yx * 0.62 + frame.wavelets_across, lod).yx;
        facet = normalize(n + frame.ripple * (1.0 - rim) * vec3f(g.x, 0.0, g.y));
    }
    // Where the surface turns within a pixel, the sun's reflection spreads instead of sparkling
    let gloss = sqrt(0.005 + min(0.5 * turn, 0.3));
    col += frame.sunlight * PI * glint(facet, v, gloss) * fresnel(max(dot(hv, v), 0.0), 1.0 / INDEX) * sun;

    if top {
        // Foam is a lace of bubble films: sheets first, then threads around ever bigger holes
        let at = x * 0.30 + 0.10 * (vec2f(noise(x * 0.11, 0.0).b, noise(x * 0.11 + 0.5, 0.0).b) - 0.5);
        let lod = log2(max(foot * 0.30 * 1024.0, 1.0));
        let small = 0.55 * noise(at * 2.3 + 0.3, lod + 1.2).r;
        let web = 0.62 * noise(at, lod).r + small;
        let to_sun = 0.62 * noise(at + normalize(frame.sun.xz) * 0.004, lod).r + small;
        let cover = ramp(web - 0.05, web + 0.28, foam.r);
        let bubbles = noise(at * 3.1, lod + 1.6).g;
        let relief = clamp(1.0 + (web - to_sun) * 2.6, 0.70, 1.16); // the lit and shaded sides of the threads
        let lit = vec3f(0.93, 0.95, 0.95) * (frame.sunlight * max(dot(up, frame.sun), 0.0) * sun * relief + sky_light(up)) * (0.80 + 0.20 * bubbles);
        col = mix(col, lit * 0.80, cover * (0.30 + 0.62 * ramp(0.08, 0.75, foam.r)));
    } else {
        // Edge of the foam layer, seen from the side
        let band = ramp(0.02 + 0.05 * foam.r, 0.0, level(p.xz) - p.y) * ramp(0.1, 0.6, foam.r);
        col = mix(col, vec3f(0.9) * (frame.sunlight * 0.4 + frame.sky_side), band * 0.8);
    }
    return vec4f(min(col, vec3f(7.0)), 1.0);
}
