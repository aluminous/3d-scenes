// Towers on the skyline, 300 m away and more: no fine grain, and windows that are only painted on.

/// The color of the mix, lifts, runs and the lines between the panels.
fn skyline_concrete(p: Place) -> Surface {
    let size = vec2f(9.0, 6.6);
    let id = floor(p.uv / size);
    let at = p.uv - id * size;
    let edge = min(at, size - at);
    let h = random(id * vec2f(61.0, 37.0) + p.seed * 3.0);
    let small = noise(p.at / vec2f(5.0, 8.0) + p.tone * 31.0);
    let wide = noise(mat2x2f(0.91, -0.42, 0.42, 0.91) * p.at / vec2f(19.0, 27.0) + (small.xy - 0.5) * 0.30 + p.tone * 91.0);
    let runs = fading_noise(vec2f(p.at.x / 1.5 + p.seed, p.at.y / 37.0), 1.5, p.footprint.x);

    var s = plain_surface(concrete_mix(p.tone));
    s.color *= (1.0 + (h.x - 0.5) * 0.2 * detail(6.0, p.pixel)) * (0.80 + 0.3 * wide.x);
    var soot = (mix(wide.z, small.z, 0.35) - 0.5) * 1.1;
    soot += 0.9 * saturate(runs.x * 1.7 - 0.5 - p.run / 26.0) + 0.3 * saturate(runs.y * 1.7 - 0.6 - (size.y - at.y) / 5.0);
    s.color = mix(s.color, vec3f(0.175, 0.160, 0.145), ease(0.10, 1.1, soot) * 0.60);
    s.color *= 1.0 - 0.5 * max(line(edge.x, 0.03, p.footprint.x), line(edge.y, 0.03, p.footprint.y));
    s.roughness = 0.9;
    return s;
}

/// How the windows of a facade are set out.
struct Facade {
    cell: vec2f,        // meters from one window to the next
    low: vec2f,         // where the window begins and ends in its cell, 0 to 1
    high: vec2f,
}

fn facade(pick: f32) -> Facade {
    switch i32(pick * 5.0) {
        case 0: { return Facade(vec2f(3.6, 3.5), vec2f(0.22, 0.26), vec2f(0.78, 0.78)); }
        case 1: { return Facade(vec2f(2.5, 3.6), vec2f(0.3, 0.06), vec2f(0.72, 0.94)); }        // upright slits
        case 2: { return Facade(vec2f(8.0, 3.6), vec2f(0.02, 0.42), vec2f(0.98, 0.88)); }       // bands
        case 3: { return Facade(vec2f(5.2, 3.4), vec2f(0.12, 0.3), vec2f(0.9, 0.86)); }
        default: { return Facade(vec2f(4.1, 7.2), vec2f(0.2, 0.1), vec2f(0.8, 0.92)); }         // two floors high
    }
}

/// 1 between `low` and `high`, with soft edges.
fn between(low: f32, high: f32, soft: f32, x: f32) -> f32 {
    return ease(low - soft, low + soft, x) * (1.0 - ease(high - soft, high + soft, x));
}

fn skyline(p: Place) -> Surface {
    var s = skyline_concrete(p);
    if abs(p.normal.y) >= 0.5 {
        return s;
    }
    let seed = p.seed / 255.0;
    let plan = facade(rand1(seed * 41.0));
    let id = floor(p.uv / plan.cell);
    let at = fract(p.uv / plan.cell);
    let soft = p.footprint / plan.cell;
    let glazed = between(plan.low.x, plan.high.x, soft.x, at.x) * between(plan.low.y, plan.high.y, soft.y, at.y);
    if glazed <= 0.0 || p.uv.y < 6.0 {
        return s;
    }
    let cluster = random(floor(id / vec2f(5.0, 4.0)) * vec2f(3.0, 7.0) + p.seed * 5.0);
    if cluster.x < 0.26 {
        return s; // here and there a block of the wall has no windows, and neither has the foot
    }

    let h = random(id + p.seed * vec2f(3.0, 7.0));
    let on = step(h.x, frame.lit * 0.75) * step(0.12, frame.lit + 0.1);
    s.color = mix(s.color, vec3f(0.028, 0.03, 0.033) * (1.0 + at.y) * (0.7 + 0.7 * h.w), glazed);
    // a few red ones; in some towers all the others are offices
    var kind = select(PANE_FLAT, PANE_OFFICE, rand1(seed * 9.0) >= 0.7);
    if h.x * 20.0 < 0.8 {
        kind = PANE_RED;
    }
    s.glow = lamp_color(kind, h.y) * on * glazed * frame.window_glow * 0.75 * (0.4 + h.z);
    s.roughness = mix(s.roughness, 0.3, glazed);
    return s;
}
