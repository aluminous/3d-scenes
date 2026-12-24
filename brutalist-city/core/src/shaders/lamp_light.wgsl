// What the lamps add to a pixel.

@group(1) @binding(21) var<storage, read> lamps_of_tiles: array<u32>;

/// What one sees there.
struct Seen {
    p: vec3f,
    v: vec3f,           // direction from the camera
    away: f32,
    solid: bool,        // not the sky
    color: vec3f,
    normal: vec3f,
    roughness: f32,
    open: f32,          // dark corners
    clear: f32,         // what gets through the fog
}

fn lamps_at(pixel: vec2i, depth: f32) -> vec3f {
    let color = textureLoad(paint_color, pixel, 0);
    let shape = textureLoad(paint_shape, pixel, 0);
    var s: Seen;
    s.p = position_at((vec2f(pixel) + 0.5) / frame.size, depth);
    s.away = length(s.p);
    s.v = s.p / s.away;
    s.solid = depth < 1.0;
    s.color = color.rgb * color.rgb / PI;
    s.open = color.a;
    s.normal = unfold(shape.xy);
    s.roughness = max(shape.z * shape.z, 0.02);
    s.clear = exp(-fog_density(frame.camera.y) * s.away);

    let tile = pixel / TILE;
    let across = (i32(frame.size.x) + TILE - 1) / TILE;
    let first = u32(tile.y * across + tile.x) * WORDS;
    let count = (u32(frame.lamps) + 31u) / 32u;
    var sum = vec3f(0.0);
    for (var word = 0u; word < count; word++) {
        var bits = lamps_of_tiles[first + word];
        while bits != 0u {
            sum += lamp_light(lamps[word * 32u + firstTrailingBit(bits)], s);
            bits &= bits - 1u;
        }
    }
    return sum;
}

fn lamp_light(lamp: Lamp, s: Seen) -> vec3f {
    let car = lamp.kind > HEADLIGHTS;
    var place = lamp.place;
    var ahead = vec2f(0.0);
    var range = lamp.reach;
    if car { // its lamps stand behind the middle of what they light
        let a = (lamp.kind - 4.0) * 6.3466518;
        ahead = vec2f(sin(a), cos(a));
        place -= vec3f(ahead.x, 0.0, ahead.y) * 7.6;
        range = 17.5;
    }

    var c = vec3f(0.0);
    let to_lamp = place - s.p;
    let square = dot(to_lamp, to_lamp);
    if s.solid && square < range * range {
        let d = sqrt(square);
        let l = to_lamp / d;
        let fade = 1.0 - square * square / (range * range * range * range);
        var facing = saturate(dot(s.normal, l));
        var beam = 1.0;
        if car {
            beam = ease(0.70, 0.97, -dot(l.xz, ahead)) * (0.05 + 0.95 * ease(-0.03, 0.035, l.y)) * ease(0.6, 5.5, d);
            facing = mix(facing * 0.26, facing * 0.5 + 0.20, ease(0.5, 0.9, s.normal.y));
        } else if lamp.kind > DOWNLIGHT {
            beam = ease(0.02, 0.55, l.y) * 1.1 + 0.03;
        }
        let a = s.roughness;
        let h = saturate(dot(s.normal, normalize(l - s.v)));
        let q = h * h * (a * a - 1.0) + 1.0;
        let shine = a * a / (PI * q * q) * 0.045 / (0.3 + 0.7 * saturate(-dot(s.normal, s.v)));
        c = (s.color + shine * 4.0 / (shine + 4.0)) * facing * fade * fade * beam / (square + 0.6) * s.open * s.clear;
    }

    // the glow of a point of light in even fog, in one formula
    let halo = select(range, 1.7, car);
    let nearest_at = dot(place, s.v);
    let aside = max(dot(place, place) - nearest_at * nearest_at, 0.0);
    let begin = max(0.0, nearest_at - halo);
    let end = min(select(1e4, s.away, s.solid), nearest_at + halo);
    if aside < halo * halo && end > begin {
        let h = sqrt(aside + 0.05);
        let glow = (atan((end - nearest_at) / h) - atan((begin - nearest_at) / h)) / h;
        let k = 1.0 - aside / (halo * halo);
        c += glow * k * k * k * (fog_density(frame.camera.y + lamp.place.y) + 0.0004) * 0.035 * select(1.0, 0.22, car)
            * exp(-fog_density(frame.camera.y) * max(nearest_at, 0.0));
    }
    return c * lamp.light;
}
