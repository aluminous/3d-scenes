// What the lamps add to a pixel. See lamp.wgsl for why there are no structs.

@group(1) @binding(21) var<storage, read> lamps_of_tiles: array<u32>;

fn lamps_at(pixel: vec2i, depth: f32) -> vec3f {
    let color = textureLoad(paint_color, pixel, 0);
    let shape = textureLoad(paint_shape, pixel, 0);
    let p = position_at((vec2f(pixel) + 0.5) / frame.size, depth);
    let away = length(p);
    let normal = unfold(shape.xy);
    let roughness = max(shape.z * shape.z, 0.02);
    // dark corners, and what gets through the fog. The sky is not lit
    let share = color.a * exp(-fog_density(frame.camera.y) * away) * select(0.0, 1.0, depth < 1.0);
    let seen = vec4f(p / away, select(1e4, away, depth < 1.0));
    let paint = vec4f(color.rgb * color.rgb / PI, share);

    let tile = pixel / LAMP_TILE;
    let across = (i32(frame.size.x) + LAMP_TILE - 1) / LAMP_TILE;
    let first = u32(tile.y * across + tile.x) * LAMP_WORDS;
    let count = (u32(frame.lamps) + 31u) / 32u;
    var surface = vec3f(0.0);
    var air = vec3f(0.0);
    var one = begin_pick(pixel);
    for (var word = 0u; word < count; word++) {
        var bits = lamps_of_tiles[first + word];
        while bits != 0u {
            let number = word * 32u + firstTrailingBit(bits);
            let lamp = lamps[number * 2u];
            let light = lamps[number * 2u + 1u];
            let ahead = ahead_of(light.w);
            let source = source_of(lamp, light.w, ahead);
            let lit = light_on_surface(source, light, ahead, p, seen.xyz, paint, vec4f(normal, roughness));
            surface += lit;
            air += light_in_air(source, light, lamp.y, seen);
            one = pick(one, number, lit);
            bits &= bits - 1u;
        }
    }
    return surface * light_gets_there(one, pixel, p, normal) + air;
}

/// What the surface at p throws back of a lamp. `source`: see source_of. `light`: see lamps. `v`: direction from the camera.
/// `paint`: color and how much of the light comes back to the camera. `shape`: normal and roughness.
fn light_on_surface(source: vec4f, light: vec4f, ahead: vec2f, p: vec3f, v: vec3f, paint: vec4f, shape: vec4f) -> vec3f {
    let to_lamp = source.xyz - p;
    let square = dot(to_lamp, to_lamp);
    if paint.w <= 0.0 || square >= source.w * source.w {
        return vec3f(0.0);
    }
    let d = sqrt(square);
    let l = to_lamp / d;
    let a = shape.w;
    let h = saturate(dot(shape.xyz, normalize(l - v)));
    let q = h * h * (a * a - 1.0) + 1.0;
    let shine = a * a / (PI * q * q) * 0.045 / (0.3 + 0.7 * saturate(-dot(shape.xyz, v)));
    return (paint.rgb + shine * 4.0 / (shine + 4.0)) * beam_on(light.w, source.w, ahead, l, d, shape.xyz) * paint.w * light.rgb;
}

/// The glow of a point of light in even fog, in one formula. `height`: that of the lamp above the camera. `seen`: direction from the
/// camera and how far one can see.
fn light_in_air(source: vec4f, light: vec4f, height: f32, seen: vec4f) -> vec3f {
    let car = light.w > HEADLIGHTS;
    let halo = select(source.w, 1.7, car);
    let nearest_at = dot(source.xyz, seen.xyz);
    let aside = max(dot(source.xyz, source.xyz) - nearest_at * nearest_at, 0.0);
    let begin = max(0.0, nearest_at - halo);
    let end = min(seen.w, nearest_at + halo);
    if aside >= halo * halo || end <= begin {
        return vec3f(0.0);
    }
    let h = sqrt(aside + 0.05);
    let glow = (atan((end - nearest_at) / h) - atan((begin - nearest_at) / h)) / h;
    let k = 1.0 - aside / (halo * halo);
    return light.rgb * glow * k * k * k * (fog_density(frame.camera.y + height) + 0.0004) * 0.035 * select(1.0, 0.22, car)
        * exp(-fog_density(frame.camera.y) * max(nearest_at, 0.0));
}
