// Every lamp is a box around the space it lights. A pixel of that box lights whatever it covers, and adds the glow in the fog.

struct Lamp {
    @builtin(position) pixel: vec4f,
    @location(0) @interpolate(flat, either) place: vec4f,   // and how far the light reaches
    @location(1) @interpolate(flat, either) light: vec4f,   // color, and what kind of lamp it is
}

/// Kinds from 4 up are the headlights of a car. The part behind the point says which way it drives.
const HEADLIGHTS = 3.5;
/// These shine downward.
const DOWNLIGHT = 2.5;

/// The corners of the triangles of a box, three bits to each: which side it is on along x, y and z.
const BOX = vec4u(0x2eb1a250u, 0x3294c237u, 0x344a0f9bu, 0x0002f759u);

@vertex
fn lamp_box(@builtin(vertex_index) i: u32, @location(0) place: vec4f, @location(1) light: vec4f) -> Lamp {
    let k = BOX[i / 10u] >> (i % 10u * 3u);
    let corner = vec3f(vec3u(k, k >> 1u, k >> 2u) & vec3u(1u)) * 2.0 - 1.0;
    return Lamp(frame.view * vec4f(place.xyz + corner * place.w, 1.0), place, light);
}

@fragment
fn paint_lamp(in: Lamp) -> @location(0) vec4f {
    let here = vec2i(in.pixel.xy);
    let depth = textureLoad(depth_map, here, 0);
    let p = position_at(in.pixel.xy / frame.size, depth);
    let away = length(p);
    let v = p / away;
    let car = in.light.w > HEADLIGHTS;
    let reach = in.place.w;
    var lamp = in.place.xyz;
    var ahead = vec2f(0.0);
    if car { // its lamps stand behind the middle of what they light
        let a = (in.light.w - 4.0) * 6.3466518;
        ahead = vec2f(sin(a), cos(a));
        lamp -= vec3f(ahead.x, 0.0, ahead.y) * 7.6;
    }
    let clear = exp(-fog_density(frame.camera.y) * away);

    var c = vec3f(0.0);
    let to_lamp = lamp - p;
    let square = dot(to_lamp, to_lamp);
    let range = select(reach, 17.5, car);
    if square < range * range && depth < 1.0 {
        let color = textureLoad(paint_color, here, 0);
        let shape = textureLoad(paint_shape, here, 0);
        let n = unfold(shape.xy);
        let d = sqrt(square);
        let l = to_lamp / d;
        let fade = 1.0 - square * square / (range * range * range * range);
        var facing = saturate(dot(n, l));
        var beam = 1.0;
        if in.light.w > DOWNLIGHT {
            beam = ease(0.02, 0.55, l.y) * 1.1 + 0.03;
        }
        if car {
            beam = ease(0.70, 0.97, -dot(l.xz, ahead)) * (0.05 + 0.95 * ease(-0.03, 0.035, l.y)) * ease(0.6, 5.5, d);
            facing = mix(facing * 0.26, facing * 0.5 + 0.20, ease(0.5, 0.9, n.y));
        }
        let a = max(shape.z * shape.z, 0.02);
        let h = saturate(dot(n, normalize(l - v)));
        let q = h * h * (a * a - 1.0) + 1.0;
        let shine = a * a / (PI * q * q) * 0.045 / (0.3 + 0.7 * saturate(-dot(n, v)));
        c = (color.rgb * color.rgb / PI + shine * 4.0 / (shine + 4.0)) * in.light.rgb;
        c *= facing * fade * fade * beam / (square + 0.6) * color.a * clear;
    }

    // the glow of a point of light in even fog, in one formula
    let halo = select(reach, 1.7, car);
    let nearest_at = dot(lamp, v);
    let aside = max(dot(lamp, lamp) - nearest_at * nearest_at, 0.0);
    let begin = max(0.0, nearest_at - halo);
    let end = min(select(away, 1e4, depth >= 1.0), nearest_at + halo);
    if end > begin {
        let h = sqrt(aside + 0.05);
        let glow = (atan((end - nearest_at) / h) - atan((begin - nearest_at) / h)) / h;
        let k = saturate(1.0 - aside / (halo * halo));
        c += in.light.rgb * glow * k * k * k * (fog_density(frame.camera.y + in.place.y) + 0.0004) * 0.035
            * select(1.0, 0.22, car) * exp(-fog_density(frame.camera.y) * max(nearest_at, 0.0));
    }
    return vec4f(c, 1.0);
}
