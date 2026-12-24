// Clear glass of cars and buses, laid over the finished picture: a reflection, and what is behind it a little darker.

@fragment
fn paint_pane(in: PaneCorner) -> @location(0) vec4f {
    let shown = in.light.z;
    if shown < 1.0 {
        let d = dither(in.pixel.xy, wrap(frame.number, 8.0));
        if (shown > 0.0 && d >= shown) || (shown <= 0.0 && d < -shown) {
            discard;
        }
    }
    let v = normalize(in.p);
    var n = normalize(in.normal);
    if dot(n, v) > 0.0 {
        n = -n;
    }
    let turn = spread(in.pixel.xy, 0.7548777);
    let slant = 1.0 - saturate(-dot(n, v));
    let one_side = 0.04 + 0.96 * pow(slant, 5.0);
    let share = 2.0 * one_side / (1.0 + one_side); // glass reflects on both sides

    var c = frame.lamp_indoors * 0.05;
    if in.light.x < 0.0 {
        let r = reflect(v, n);
        var s = 2.0 * pow(1.35, turn);
        var wall = 0.0;
        for (var i = 0; i < 15 && wall < 1.0; i++) {
            let q = in.p + r * s;
            wall = max(wall, saturate((city_height(q.xz) - q.y - frame.map.w) / (0.13 * s) + 0.5));
            s *= 1.38;
        }
        let facing = normalize(vec3f(-r.x, 0.12, -r.z));
        let facade = sky_light(facing) * 0.2 + frame.light_color * max(0.0, dot(facing, frame.light)) * 0.035;
        c = mix(panorama_color(vec3f(r.x, max(r.y, 0.02), r.z), 0.0), facade, select(wall, 1.0, r.y < -0.02));
    }
    c *= share;
    let sunny = saturate(dot(n, frame.light));
    if sunny > 0.0 && max(frame.light_color.r, frame.light_color.b) > 1e-4 {
        let h = saturate(dot(n, normalize(frame.light - v)));
        let a = 0.0050;
        let d = h * h * (a * a - 1.0) + 1.0;
        c += min(a * a / (PI * d * d) * 0.25 * share, 24.0) * sunny * soft_light(in.p, n, turn) * frame.light_color;
    }
    let clear = exp(-fog_depth(frame.camera.y, v.y, length(in.p)));
    return vec4f(c * clear, (1.0 - 0.84 * (1.0 - share)) * clear);
}
