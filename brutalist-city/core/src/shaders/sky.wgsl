// The sky: a table of its colors, and clouds that a ray is marched through.

/// The clear sky in one direction.
fn sky_color(d: vec3f) -> vec3f {
    let height = asin(clamp(d.y, -1.0, 1.0));
    let v = sqrt(saturate(height / (PI * 0.5)));
    let u = atan2(d.x, d.z) / TAU + 0.5;
    return textureSampleLevel(sky_table, around, vec2f(u, mix(0.5 / 96.0, 1.0 - 0.5 / 96.0, v)), 0.0).rgb;
}

/// How much light goes on in a direction after it has met a droplet. c: cosine of the turn, g: how much it prefers to go straight
/// on.
fn forward_scatter(c: f32, g: f32) -> f32 {
    let k = 1.0 + g * g - 2.0 * g * c;
    return (1.0 - g * g) / (4.0 * PI * k * sqrt(k));
}

fn cloud_texture(q: vec2f) -> vec4f {
    return textureSampleLevel(cloud_noise, repeating, q, 0.0);
}

/// Noise in three dimensions out of slices of a flat texture: billows, and small curls.
fn cloud_slices(q: vec2f, z: f32) -> vec2f {
    let k = floor(z);
    let f = z - k;
    let shift = vec2f(0.371, 0.173);
    return mix(cloud_texture(q + k * shift).rg, cloud_texture(q + (k + 1.0) * shift).rg, f * f * (3.0 - 2.0 * f));
}

/// How dense the clouds are at a point. h: how high in their layer it is, 0 to 1.
fn cloud_density(p: vec3f, h: f32) -> f32 {
    let q = p.xz + frame.cloud_drift * 1000.0;
    var n = cloud_texture(q / 15500.0 + h * 0.02).r * 0.62;
    n += cloud_slices(mat2x2f(0.8, 0.6, -0.6, 0.8) * q / 4700.0, p.y / 300.0).x * 0.3;
    n += cloud_slices((mat2x2f(0.6, 0.8, -0.8, 0.6) * q + p.y * vec2f(0.6, -0.35)) / 2100.0, p.y / 62.0).y * 0.21;
    n += (cloud_slices((q - p.y * vec2f(0.5, 0.8)) / 640.0, p.y / 23.0).y - 0.5) * 0.11;
    n += (cloud_texture(q / 52000.0).b - 0.5) * 0.32;
    let profile = ease(0.0, 0.16, h) * (1.0 - ease(0.45, 1.0, h));
    let least = mix(0.98, 0.28, frame.cover);
    return saturate((n * mix(0.72, 1.0, profile) * (0.8 + 0.2 * profile) - least + frame.cover * 0.05) * 3.6) * profile;
}

/// Where a closed cover of clouds is thinner. Read once, where the ray enters, so that it stays crisp.
fn thin_places(at: vec2f) -> f32 {
    let bend = vec2f(cloud_slices(at / 5200.0, 1.3).x, cloud_slices(at / 5200.0, 4.7).x) - 0.5;
    let q = at + bend * 2600.0;
    let n = cloud_slices(q / 9800.0, 0.6).x * 0.72 + cloud_slices(q / 2700.0, 2.2).x * 0.24 + cloud_texture(q / 1500.0).g * 0.1;
    return ease(0.34, 0.70, n - 0.03);
}

/// Light of the clouds in a direction, and how much of what is behind them comes through. `start`: where in the first step to
/// begin.
fn clouds(d: vec3f, steps: i32, start: f32) -> vec4f {
    if d.y < 0.015 || frame.cover < 0.01 {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }
    let base = 1300.0;
    let thick = mix(260.0, 1300.0, frame.cover * frame.cover);
    let near = base / (d.y + 0.012);
    let far = (base + thick) / (d.y + 0.012);
    let stride = (far - near) / (1.0 + (far - near) / 14000.0) / f32(steps);
    let straight = dot(d, frame.cloud_light);
    let phase = mix(forward_scatter(straight, 0.72), forward_scatter(straight, -0.18), 0.45) * 4.0 * PI * 0.5 + 0.18;
    let bright = thin_places(d.xz * near + frame.cloud_drift * 1000.0);
    let to_sun = normalize(frame.cloud_light + vec3f(0.0, 0.12, 0.0));

    var light = vec3f(0.0);
    var through = 1.0;
    var t = near + stride * start;
    for (var i = 0; i < steps; i++) {
        let p = d * t;
        let h = saturate((d.y * t - base) / thick);
        let density = cloud_density(p, h);
        if density > 0.002 {
            // three more looks towards the sun tell how deep in the cloud the point lies
            var depth = 0.0;
            for (var k = 1; k <= 3; k++) {
                let s = f32(k * k) * 55.0;
                depth += cloud_density(p + to_sun * s, saturate(h + to_sun.y * s / thick)) * s * 0.9;
            }
            let sun = exp(-depth * 0.0085) * 0.75 + exp(-depth * 0.0016) * 0.25;
            let powder = 1.0 - exp(-density * 6.0);
            var glow = frame.cloud_sun * sun * phase * powder;
            glow += frame.cloud_shade * (0.35 + 0.75 * h) * (1.0 - frame.cloud_dark * (1.0 - h) * 0.85)
                * mix(1.0, mix(0.2, 2.3, bright), frame.cover * frame.cover * (0.35 + 0.65 * frame.cloud_dark));
            glow += frame.flash * vec3f(0.75, 0.82, 1.0) * 6.0
                * exp(-3.5 * acos(clamp(dot(d, frame.flash_dir), -1.0, 1.0))) * (0.4 + density);
            let taken = 1.0 - exp(-density * 0.012 * stride);
            light += through * taken * glow;
            through *= 1.0 - taken;
            if through < 0.01 {
                break;
            }
        }
        t += stride;
    }
    let horizon = ease(0.015, 0.14, d.y);
    return vec4f(light * horizon, mix(1.0, through, horizon));
}
