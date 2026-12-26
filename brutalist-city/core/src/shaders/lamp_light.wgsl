// What the lamps add to a pixel.

@group(1) @binding(21) var<storage, read> lamps_of_tiles: array<u32>;

// An Adreno 830 made this light blue and violet while lamps and pixels went into lamp_light() as structs. So they are plain vectors.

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

    let tile = pixel / TILE;
    let across = (i32(frame.size.x) + TILE - 1) / TILE;
    let first = u32(tile.y * across + tile.x) * WORDS;
    let count = (u32(frame.lamps) + 31u) / 32u;
    var sum = vec3f(0.0);
    for (var word = 0u; word < count; word++) {
        var bits = lamps_of_tiles[first + word];
        while bits != 0u {
            let i = (word * 32u + firstTrailingBit(bits)) * 2u;
            sum += lamp_light(lamps[i], lamps[i + 1u], p, seen, paint, vec4f(normal, roughness));
            bits &= bits - 1u;
        }
    }
    return sum;
}

/// `lamp` and `light`: see lamps. `seen`: direction from the camera and how far one can see. `paint`: color and how much of the light
/// comes back to the camera. `shape`: normal and roughness.
fn lamp_light(lamp: vec4f, light: vec4f, p: vec3f, seen: vec4f, paint: vec4f, shape: vec4f) -> vec3f {
    let car = light.w > HEADLIGHTS;
    var place = lamp.xyz;
    var ahead = vec2f(0.0);
    var range = lamp.w;
    if car { // its lamps stand behind the middle of what they light
        let a = (light.w - 4.0) * 6.3466518;
        ahead = vec2f(sin(a), cos(a));
        place -= vec3f(ahead.x, 0.0, ahead.y) * 7.6;
        range = 17.5;
    }

    var c = vec3f(0.0);
    let to_lamp = place - p;
    let square = dot(to_lamp, to_lamp);
    if paint.w > 0.0 && square < range * range {
        let d = sqrt(square);
        let l = to_lamp / d;
        let fade = 1.0 - square * square / (range * range * range * range);
        var facing = saturate(dot(shape.xyz, l));
        var beam = 1.0;
        if car {
            beam = ease(0.70, 0.97, -dot(l.xz, ahead)) * (0.05 + 0.95 * ease(-0.03, 0.035, l.y)) * ease(0.6, 5.5, d);
            facing = mix(facing * 0.26, facing * 0.5 + 0.20, ease(0.5, 0.9, shape.y));
        } else if light.w > DOWNLIGHT {
            beam = ease(0.02, 0.55, l.y) * 1.1 + 0.03;
        }
        let a = shape.w;
        let h = saturate(dot(shape.xyz, normalize(l - seen.xyz)));
        let q = h * h * (a * a - 1.0) + 1.0;
        let shine = a * a / (PI * q * q) * 0.045 / (0.3 + 0.7 * saturate(-dot(shape.xyz, seen.xyz)));
        c = (paint.rgb + shine * 4.0 / (shine + 4.0)) * facing * fade * fade * beam / (square + 0.6) * paint.w;
    }

    // the glow of a point of light in even fog, in one formula
    let halo = select(range, 1.7, car);
    let nearest_at = dot(place, seen.xyz);
    let aside = max(dot(place, place) - nearest_at * nearest_at, 0.0);
    let begin = max(0.0, nearest_at - halo);
    let end = min(seen.w, nearest_at + halo);
    if aside < halo * halo && end > begin {
        let h = sqrt(aside + 0.05);
        let glow = (atan((end - nearest_at) / h) - atan((begin - nearest_at) / h)) / h;
        let k = 1.0 - aside / (halo * halo);
        c += glow * k * k * k * (fog_density(frame.camera.y + lamp.y) + 0.0004) * 0.035 * select(1.0, 0.22, car)
            * exp(-fog_density(frame.camera.y) * max(nearest_at, 0.0));
    }
    return c * light.rgb;
}
