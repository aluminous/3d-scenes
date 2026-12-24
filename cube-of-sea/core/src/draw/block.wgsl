// What the water lies on: sand, rock, ice. Its mesh is laid out like that of the water, and has an underside as well.

@vertex
fn block_mesh(@builtin(vertex_index) i: u32) -> Side {
    let c = corner(i);
    if c.face == 0 {
        let x = (c.uv - 0.5) * SIDE;
        return place(vec3f(x.x, land(x), x.y), 0);
    }
    if c.face == 5 {
        let x = (c.uv - 0.5) * SIDE;
        return place(vec3f(x.x, frame.base, x.y), 5);
    }
    let x = on_face(c);
    return place(vec3f(x.x, mix(frame.base, land(x), c.uv.y), x.y), c.face);
}

// Bits of the noise at some scale. lod: of a map of 1024 to the unit
fn scaled(at: vec2f, scale: f32, lod: f32) -> vec4f {
    return noise(at * scale, max(lod + log2(scale), 0.0));
}
fn grain(at: vec2f, scale: f32, lod: f32) -> f32 {
    return scaled(at, scale, lod).a - 0.5;
}
fn cloud(at: vec2f, lod: f32) -> f32 {
    return noise(at, max(lod, 0.0)).b - 0.5;
}
fn cell(at: vec2f, scale: f32, lod: f32) -> f32 { // 0 between cells, up to 1 inside
    return scaled(at, scale, lod).r;
}
fn groove(at: vec2f, scale: f32, wide: f32, lod: f32) -> f32 { // flat, with a groove between cells
    return ramp(0.0, wide, cell(at, scale, lod));
}

/// Layers of rock that were tipped over and cracked: their relief, and the bands and joints in it.
fn rock(at: vec2f, lod: f32) -> vec3f {
    let s = at.y + 0.22 * at.x + 0.5 * cloud(at * vec2f(0.05, 0.10), lod - 3.0);
    let loose = ramp(-0.12, 0.16, cloud(at * 0.07 + 0.21, lod - 3.0));
    let band = cloud(vec2f(at.x * 0.02, s * 0.22), lod - 2.0) + 0.7 * cloud(vec2f(at.x * 0.03 + 0.4, s * 0.75), lod - 0.4);
    let w = vec2f(at.x + 0.35 * s, s * 1.5) + 0.12 * cloud(at * 0.5, lod);
    let joint = mix(1.0, groove(w, 0.16, 0.035, lod), 0.15 + 0.75 * loose) * mix(1.0, groove(w + 0.37, 0.41, 0.06, lod), 0.10 + 0.40 * loose);
    return vec3f(0.16 * band + 0.012 * joint + 0.016 * grain(at, 0.9, lod) + 0.05 * cloud(at * 0.6, lod), band, joint);
}
fn pores(q: vec2f, lod: f32) -> f32 {
    return 0.62 * cell(q, 0.42, lod) + 0.38 * cell(q, 1.15, lod);
}

/// Two directions along a cut face, sideways and up, and the one that it faces.
struct Face {
    along: mat2x3f,
    out: vec3f,
}
fn cut_face(face: u32) -> Face {
    if face == 5 {
        return Face(mat2x3f(1.0, 0.0, 0.0, 0.0, 0.0, 1.0), vec3f(0.0, -1.0, 0.0));
    }
    let side = select(-1.0, 1.0, (face & 1) == 1);
    if face < 3 {
        return Face(mat2x3f(0.0, 0.0, 1.0, 0.0, 1.0, 0.0), vec3f(side, 0.0, 0.0));
    }
    return Face(mat2x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0), vec3f(0.0, 0.0, side));
}

struct Cut {
    colour: vec3f,
    tilt: vec2f, // of the surface
    gloss: f32,
}
/// Rock and ice where the block is cut. at: place on the cut. below: how far under the ground. lod: for a map of 1024 to the
/// unit. crust and bank: colours of what lies on top, and of loose sand.
fn cut_through(at: vec2f, below: f32, y: f32, lod: f32, crust: vec4f, bank: vec3f) -> Cut {
    let e = vec2f(max(0.012, 1.5 * exp2(lod) / 1024.0), 0.0);
    if frame.stuff == 1 {
        // Old reef: a sponge of coral skeletons, packed tighter further down, with sand in its pockets
        let tight = ramp(0.2, 2.6, below);
        let w = at + 0.10 * vec2f(cloud(at * 0.31, 2.0), cloud(at * 0.31 + 0.5, 2.0));
        let h = pores(w, lod);
        let pit = ramp(mix(0.50, 0.66, tight), mix(0.62, 0.86, tight), h);
        // Old coral heads, with a ring for every year
        let shell = cell(w * vec2f(1.0, 1.25) + 0.3, 0.085, lod - 1.0);
        let old = ramp(0.02, 0.12, cloud(at * 0.045 + 0.13, lod - 3.0));
        let ring = sin(shell * 88.0) * ramp(2.4, 0.8, fwidth(shell) * 88.0) * ramp(0.02, 0.10, shell) * old;
        let tilt = vec2f(pores(w + e.xy, lod) - h, pores(w + e.yx, lod) - h) / e.x * mix(0.024, 0.016, old);
        let band = cloud(vec2f(at.x * 0.012, y * 0.17), lod - 2.5) + 0.6 * cloud(vec2f(at.x * 0.03, y * 0.6), lod - 0.7);
        var c = mix(vec3f(0.66, 0.58, 0.45), vec3f(0.86, 0.79, 0.65), saturate(0.55 + 1.5 * band + 0.9 * grain(at, 0.8, lod)));
        c *= (1.0 - 0.62 * pit * (1.0 - 0.7 * old)) * (1.0 + 0.06 * ring);
        c = mix(c, crust.rgb * 1.1, crust.a * ramp(0.16, 0.05, below + 0.10 * cloud(at * 0.5, lod - 1.0)) * 0.8); // alive on top
        let loose = (1.0 - crust.a) * ramp(0.75, 0.45, below + 0.5 * cloud(at * 0.13, lod - 3.0));
        return Cut(mix(c, bank, loose), tilt * (1.0 - loose), 0.0);
    }
    if frame.stuff == 2 || y < frame.seam + 0.5 * cloud(vec2f(at.x * 0.09, 0.7), 2.0) {
        // Layers of dark rock, tipped over and cracked. Mud lies on top in the deep, and stones are frozen into it under the ice
        let r = rock(at, lod);
        let tilt = (vec2f(rock(at + e.xy, lod).x, rock(at + e.yx, lod).x) - r.x) / e.x;
        let c = mix(vec3f(0.115, 0.125, 0.14), vec3f(0.27, 0.27, 0.27), saturate(0.42 + 1.6 * r.y + 0.8 * grain(at, 0.7, lod))) * mix(0.42, 1.0, r.z);
        if frame.stuff == 2 {
            let mud = ramp(0.42, 0.22, below + 0.4 * cloud(at * 0.15, lod - 3.0));
            let ooze = vec3f(0.33, 0.30, 0.26) * (0.85 + 0.9 * grain(at, 0.9, lod) + 0.5 * cloud(vec2f(at.x * 0.04, y * 0.9), lod - 0.3));
            return Cut(mix(c, ooze, mud), tilt * (1.0 - 0.8 * mud), 0.0);
        }
        return Cut(c * (1.15 + 0.5 * cloud(at * 0.4, lod)), tilt, 0.12);
    }
    // A year of snow in every layer, pressed into blue ice further down
    let age = ramp(0.0, 2.8, below);
    let s = y + 0.12 * cloud(vec2f(at.x * 0.06, 0.2), 2.0) + 0.02 * at.x;
    let year = 0.6 * cloud(vec2f(at.x * 0.01, s * 0.62), lod - 0.7) + 0.5 * cloud(vec2f(at.x * 0.02 + 0.3, s * 1.7), lod + 0.7);
    let crack = ramp(0.05, 0.0, cell(at + 0.3 * cloud(at * 0.2, 2.0), 0.11, lod)) * age;
    var c = mix(vec3f(0.92, 0.96, 0.98), vec3f(0.34, 0.66, 0.80), saturate(0.12 + 0.86 * age + 0.75 * year));
    c = mix(c, vec3f(0.80, 0.93, 0.97), 0.6 * crack);
    c *= 1.0 + 0.25 * grain(at, 0.9, lod) * (1.0 - 0.7 * age);
    let tilt = (vec2f(groove(at + e.xy, 0.11, 0.05, lod), groove(at + e.yx, 0.11, 0.05, lod)) - groove(at, 0.11, 0.05, lod)) / e.x * 0.006 * age;
    return Cut(c, tilt, 0.15 + 0.55 * age);
}

/// Snow on top, and the bare face of the ice where it has broken off.
fn snow(p: vec3f, v: vec3f, normal: vec3f, tint: vec3f, open: f32, sun: f32, pixel: f32, lod: f32) -> vec3f {
    let steep = abs(normal.x) > abs(normal.z);
    let bare = ramp(0.80, 0.55, normal.y);
    let at = select(p.xy, p.zy, steep);
    let e = vec2f(max(0.012, 1.5 * pixel), 0.0);
    let year = cloud(vec2f(at.x * 0.02, p.y * 0.8), lod - 0.4);
    let long = vec2f(1.0, 0.45);
    let soft = vec2f(grain(p.xz + e.xy, 0.7, lod), grain(p.xz + e.yx, 0.7, lod)) - grain(p.xz, 0.7, lod);
    let chip = vec2f(cell((at + e.xy) * long, 0.35, lod), cell((at + e.yx) * long, 0.35, lod)) - cell(at * long, 0.35, lod);
    let n = normalize(normal - vec3f(soft.x, 0.0, soft.y) / e.x * 0.03 * (1.0 - bare) - select(vec3f(chip, 0.0), vec3f(0.0, chip.yx), steep) / e.x * 0.05 * bare);
    let c = mix(tint, tint * (0.9 + 0.7 * year), bare);
    let spark = ramp(0.80, 0.95, noise(p.xz * 1.9 + v.xz * 0.35, 0.0).a) * ramp(3.0, 1.0, lod);
    let light = frame.sunlight * max(0.86 * dot(n, frame.sun) + 0.14, 0.0) * sun + sky_light(n) * open + vec3f(0.02, 0.10, 0.15) * bare; // some light comes through it
    let shine = 0.35 * sky_mirror(reflect(-v, n)) * (0.04 + 0.96 * pow(1.0 - saturate(dot(n, v)), 5.0)) + frame.sunlight * glint(n, v, 0.22) * sun * 0.05;
    return c * 0.72 * light + frame.sunlight * sun * spark * 0.35 * (1.0 - bare) + bare * shine;
}

@fragment
fn block(in: Side) -> @location(0) vec4f {
    let p = in.p;
    let v = normalize(frame.eye - p);
    let px = dpdx(p);
    let py = dpdy(p);
    let pixel = max(length(px), length(py));
    let lod = log2(max(pixel * 1024.0, 1.0));
    let uv = on_map(p.xz);
    let top = in.face == 0;
    let dye = textureSampleLevel(ground_tint, clamped, uv, select(2.0, 0.0, top));
    let tint = vec4f(dye.rgb * dye.rgb, dye.a);
    var n: vec3f;
    var c: vec3f;
    var open: f32;
    var film = 0.0;
    var gloss = 0.0;
    var sun = 1.0;
    if top {
        let g = textureSampleLevel(terrain, clamped, uv, 0.0);
        n = vec3f(g.y, sqrt(max(1.0 - g.y * g.y - g.z * g.z, 0.02)), g.z);
        open = g.w;
        // Wet and shiny where a wave has just been, and always damp a little above the waterline
        film = textureSampleLevel(foam_map, clamped, uv, 0.0).b;
        let wet = max(film, 0.85 * ramp(0.15, 0.05, p.y + 0.14 * (noise(p.xz * 0.23, 1.0).b - 0.5)));
        for (var i = 1; i <= 12; i++) {
            let t = 0.05 * f32(i);
            let c = p + n * 0.02 + frame.sun * t;
            sun = min(sun, 0.5 + 0.5 * (c.y - land(c.xz)) / (0.05 + 0.10 * t));
        }
        sun = ramp(0.0, 1.0, sun) * sun_at(p, n, pixel);
        if frame.stuff == 3 {
            return vec4f(snow(p, v, n, tint.rgb, open, sun, pixel, lod), 1.0);
        }
        var s = sand_grad(p.xz, px.xz, py.xz);
        // The wind ripples dry sand; waves wash it smooth
        let e = max(0.004, 0.7 * pixel);
        let dry = ramp(0.10, 0.24, p.y) * (1.0 - wet);
        let w = vec2f(sand_grad(p.xz + vec2f(e, 0.0), px.xz, py.xz).w, sand_grad(p.xz + vec2f(0.0, e), px.xz, py.xz).w) - s.w;
        n = normalize(n - vec3f(w.x, 0.0, w.y) / e * 0.016 * dry + vec3f(s.y, 0.0, s.z) * mix(0.9, 0.25, wet));
        s.x += 0.10 * dry * (s.w - 0.5);
        c = mix(sand_colour(s.x, wet), tint.rgb * (0.6 + 0.8 * s.x), tint.a);
    } else {
        // Cut through: packed in layers, some of them coarser or darker
        let face = cut_face(in.face);
        let at = p * face.along;
        open = 0.82 + 0.18 * ramp(frame.base, frame.base + 1.6, p.y);
        var s = sand_grad(at, px * face.along, py * face.along);
        let high = textureSampleLevel(terrain, clamped, uv, 4.0).x; // the layers follow the surface, less so further down
        let y = mix(p.y, frame.base + 3.0 * (p.y - frame.base) / (high - frame.base), 0.6) + 0.2 * noise(vec2f(at.x * 0.05, 0.3), 2.0).b;
        let layers = noise(vec2f(at.x * 0.005, y * 0.15), lod - 2.5).b + 0.7 * noise(vec2f(0.5 + at.x * 0.01, y * 0.55), lod - 0.9).b - 0.85;
        s.x = 0.53 + 0.62 * (s.x - 0.5) + 0.7 * layers;
        var tilt = s.yz * 0.5;
        c = sand_colour(s.x, 0.0);
        if frame.stuff > 0 {
            let cut = cut_through(at, land(p.xz) - p.y, p.y, lod, tint, c);
            c = cut.colour;
            gloss = cut.gloss;
            tilt = tilt * select(0.0, 0.4, frame.stuff == 1) - cut.tilt;
        }
        n = normalize(face.along * tilt + face.out);
    }
    var col = c * 0.68 * (frame.sunlight * max(dot(n, frame.sun), 0.0) * sun + sky_light(n) * open);
    col += 0.5 * film * (frame.sunlight * glint(n, v, 0.2) * sun + 0.04 * sky(reflect(-v, n)));
    if gloss > 0.0 {
        col += gloss * (0.04 + 0.5 * pow(1.0 - saturate(dot(n, v)), 5.0)) * sky_mirror(reflect(-v, n));
    }
    return vec4f(col, 1.0);
}
