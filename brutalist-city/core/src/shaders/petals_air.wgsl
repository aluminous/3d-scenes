// Petals and leaves on their way down. Like rain they are laid over the finished picture, so that blending the frames cannot
// wipe them away.

struct Petal {
    @builtin(position) pixel: vec4f,
    @location(0) at: vec2f,     // on the petal, 1 at its edge
    @location(1) @interpolate(flat, either) color: vec4f,   // with its light, and how much of a pixel it covers
}

@vertex
fn falling_petal(tree: Tree, @builtin(vertex_index) vertex: u32) -> Petal {
    let i = f32(vertex / 6u);
    let cherry = tree.shape.w > 0.5;
    let crown = crown_of(tree);
    let own = rand22(vec2f(i, tree.shape.y * 97.0));

    // each comes down again and again, every time from another place in the crown
    let speed = 0.55 + 0.4 * own.x;
    let lasts = (crown.y + crown.z + 1.0) / speed;
    let falls = frame.time / lasts + own.y;
    let time = fract(falls) * lasts;
    let start = rand22(vec2f(i + 311.0, floor(falls) + tree.shape.y * 53.0));
    let high = rand22(vec2f(floor(falls) + 7.0, i * 1.37 + tree.shape.y * 29.0));
    let out = sqrt(start.y);
    var p = vec3f(cos(start.x * TAU) * out * crown.x, crown.y, sin(start.x * TAU) * out * crown.x);
    p.y += crown.z * sqrt(1.0 - 0.8 * start.y) * (high.x * 1.7 - 1.0) - speed * time;

    // the wind takes it along, and it swings to and fro
    let swing = time * (1.6 + 1.2 * own.y) + own.x * 40.0;
    let gust = 0.7 + 0.5 * sin(frame.time * 0.31 + tree.shape.y * 9.0);
    let drift = vec2f(0.8, 0.45) * frame.wind * gust * 0.35 * time + vec2f(sin(swing), cos(swing * 0.83)) * 0.2 * min(time, 1.0);
    p += tree.place.xyz + vec3f(drift.x, 0.07 * sin(swing * 2.0), drift.y);

    let at = frame.steady_view * vec4f(p, 1.0);
    let away = length(p);
    let shown = f32(loses_any(tree) && (cherry || i < 16.0) && at.w > 0.3) * ease(0.0, 0.5, time)
        * ease(lasts, lasts - 0.5, time) * ease(PETALS_SEEN, PETALS_SEEN * 0.64, away) * saturate(tree.light.z);

    // As it turns over it looks narrow and wide again. A pixel is the least it covers, and then the pixel shows less of it
    let size = select(vec2f(0.055, 0.045), vec2f(0.021, 0.016), cherry);
    let tumble = abs(cos(swing * 1.7 + high.y * 6.0));
    let pixel = at.w / (frame.zoom * frame.size.y * 0.5);
    let half_size = max(size * vec2f(1.0, 0.3 + 0.7 * tumble), vec2f(pixel * 0.7));
    let covers = min(1.0, size.x * size.y * (0.3 + 0.7 * tumble) / (half_size.x * half_size.y));
    let turn = swing * 0.6 + own.y * TAU;
    let corner = corner_of(vertex);
    let q = corner * half_size;
    let aside = vec2f(q.x * cos(turn) - q.y * sin(turn), q.x * sin(turn) + q.y * cos(turn));
    var clip = at + vec4f(aside * frame.zoom * vec2f(frame.size.y / frame.size.x, 1.0), 0.0, 0.0);

    // light shines through as well
    let to_light = saturate(dot(p / max(away, 0.1), frame.light));
    let sun = frame.light_color * quick_light(p) * (0.35 + 0.35 * tumble + 0.5 * pow(to_light, 4.0)) / PI;
    let light = sun + sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * 0.8 + vec3f(1.0, 0.7, 0.45) * 0.02 * frame.lamp;
    let color = select(mix(vec3f(0.42, 0.31, 0.05), vec3f(0.30, 0.17, 0.04), own.x),
        mix(vec3f(0.88, 0.54, 0.61), vec3f(0.95, 0.80, 0.83), own.x), cherry);

    // outside of the picture if there is nothing to see
    clip = select(vec4f(2.0, 2.0, 0.5, 1.0), vec4f(clip.x, -clip.y, 0.5 * clip.w, clip.w), shown * covers > 0.01);
    return Petal(clip, corner, vec4f(color * light, shown * covers));
}

@fragment
fn paint_petal(in: Petal) -> @location(0) vec4f {
    // in.pixel.w is 1 / distance
    if 1.0 / in.pixel.w > seen_at(in.pixel.xy / frame.size) {
        discard;
    }
    let a = ease(1.0, 0.55, length(in.at)) * in.color.a;
    return vec4f(in.color.rgb * a, a);
}
