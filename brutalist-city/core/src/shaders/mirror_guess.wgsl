// What things mirror, found in the picture itself. Beyond its edges, and behind whatever stands in front, it is only a guess: see
// mirror_traced.wgsl for cards that can do better.

/// Follows a ray across the picture. Returns where it meets something; w is 0 if it does not.
///
/// On every step from in front of the picture to behind it the ray closes in on the crossing, and it counts only if there is a
/// surface there. Judging the coarse step itself would give an answer that changes from frame to frame, and shows as speckle.
fn seen_in_picture(p: vec3f, r: vec3f, turn: f32) -> vec4f {
    var t = 0.25 + turn * 0.3;
    var before = 0.0;
    var in_front = true;
    for (var i = 0; i < 30; i++) {
        let c = frame.view * vec4f(p + r * t, 1.0);
        if c.w < 0.1 {
            break;
        }
        let uv = on_screen(c);
        if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) {
            break;
        }
        let behind = c.w - seen_at(uv);
        if behind > 0.0 && in_front {
            var a = before;
            var b = t;
            var gap = behind;
            for (var k = 0; k < 6; k++) {
                let middle = (a + b) * 0.5;
                let e = frame.view * vec4f(p + r * middle, 1.0);
                let g = e.w - seen_at(on_screen(e));
                if g > 0.0 {
                    b = middle;
                    gap = g;
                } else {
                    a = middle;
                }
            }
            if gap < 0.12 + b * 0.02 {
                return vec4f(p + r * b, 1.0);
            }
        }
        in_front = behind <= 0.0;
        before = t;
        t += max(0.3, t * 0.17);
        if t > 420.0 {
            break;
        }
    }
    return vec4f(0.0);
}

/// What a ray meets that leaves the picture: facades out of the map of heights, or the sky, behind some fog.
fn seen_beyond(p: vec3f, r: vec3f, roughness: f32, turn: f32) -> vec3f {
    var s = 2.0 * pow(1.25, turn);
    var wall = 0.0;
    var hit = 900.0;
    for (var i = 0; i < 24 && wall < 1.0; i++) {
        let q = p + r * s;
        wall = max(wall, saturate((city_height(q.xz) - q.y - frame.map.w) / (0.05 * s) + 0.5));
        if wall > 0.5 {
            hit = min(hit, s);
        }
        s *= 1.25;
    }
    let sky = panorama_color(vec3f(r.x, max(r.y, 0.02), r.z), roughness * 6.0);
    let c = mix(sky, facade_color(r), select(wall, 1.0, r.y < -0.02));
    let fog = mix(frame.cloud_shade * 0.62, sky_color(normalize(vec3f(r.x, 0.06, r.z))) * frame.fog_tint, 0.5);
    return mix(c, fog, 1.0 - exp(-fog_depth(p.y + frame.camera.y, max(r.y, 0.01), hit) * 0.8));
}

/// What is reflected towards r: the picture of the frame before where the ray meets something in it, else a guess.
fn reflected(s: Spot, m: Surface, r: vec3f) -> vec3f {
    let p = s.p + m.normal * 0.06;
    let hit = seen_in_picture(p, r, s.turn);
    var share = 0.0;
    var uv = vec2f(0.0);
    if hit.w > 0.0 && frame.restart < 0.5 {
        let c = frame.last_view * vec4f(hit.xyz + frame.camera_step, 1.0);
        if c.w > 0.0 {
            uv = c.xy / c.w * 0.5 + 0.5;
            let edge = min(uv, 1.0 - uv);
            share = ease(0.0, 0.09, edge.x) * ease(0.0, 0.09, edge.y);
        }
    }
    var beyond = vec3f(0.0);
    if share < 1.0 {
        if m.indoors { // walls about as light as this place
            beyond = sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * m.sky_indoors * 0.3 + frame.lamp_indoors * 0.10;
        } else {
            beyond = seen_beyond(p, r, m.roughness, s.turn);
        }
    }
    var c = beyond;
    if share > 0.0 {
        c = mix(beyond, without_specks(textureSampleLevel(history, clamped, uv, 0.0).rgb, m), share);
    }
    if m.kind == GROUND {
        c *= mix(0.10, 1.0, ease(0.10, 0.50, s.ao)); // under a bus there is only the bus to see
    }
    return c;
}
