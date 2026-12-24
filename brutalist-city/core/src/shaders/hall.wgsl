// Floors of the great halls, and the light of the lamps in their ceilings.

/// The floor of a hall: a pale strip with dark tiled squares, carpet on each side of it, flagstones beyond.
/// Here `p.uv` is in meters from the middle of the hall, and along it.
fn hall_floor(p: Place) -> Surface {
    let x = abs(p.uv.x);
    if x > 5.45 {
        return flagstones(p);
    }
    if x > 1.55 && x < 5.35 {
        return carpet(p);
    }
    let to_square = max(x, abs(wrap(p.uv.y, 16.0) - 8.0));
    if to_square < 1.32 {
        return dark_tiles(p);
    }

    // slabs of 1.2 m
    let q = p.uv / 1.2 + vec2f(0.5, 0.0);
    let i = floor(q);
    let edge = (0.5 - abs(q - i - 0.5)) * 1.2;
    let h = random(i + 57.0);
    let polish = fading_noise(p.uv / 0.3, 0.3, p.pixel);
    let worn = noise(p.uv / 2.1);
    var s = plain_surface(vec3f(0.565, 0.535, 0.475) * (0.90 + 0.20 * h.x) * (0.90 + 0.2 * worn.x) * (0.95 + 0.1 * polish.x));
    s.color *= 1.0 - 0.55 * line(min(edge.x, edge.y), 0.004, p.pixel);
    if x > 5.2 {
        s.color = vec3f(0.16, 0.15, 0.14); // a dark border where the carpet ends
    }
    s.roughness = 0.20 + 0.12 * polish.y;
    return s;
}

/// Tiles of 0.12 m, bluish black and a few brown ones.
fn dark_tiles(p: Place) -> Surface {
    let from_middle = abs(fract(p.uv / 0.12) - 0.5) * 0.12;
    let joint = 1.0 - ease(0.004, 0.006 + p.pixel, 0.06 - max(from_middle.x, from_middle.y));
    let h = random(floor(p.uv / 0.12) + 13.0);
    var s = plain_surface(mix(vec3f(0.050, 0.056, 0.062), vec3f(0.105, 0.090, 0.070), step(0.80, h.x)));
    s.color *= (0.7 + 0.6 * h.y) * (1.0 - 0.5 * joint * detail(0.12, p.pixel));
    s.roughness = 0.24;
    return s;
}

/// Squared slabs in many sizes. A coarse grid whose cells are cut in two, or not, up to three times, one way or the other.
fn flagstones(p: Place) -> Surface {
    let cell = vec2f(2.4, 1.8);
    var q = p.uv;
    q.x += step(1.0, wrap(floor(p.uv.y / cell.y), 2.0)) * 0.8;
    let i = floor(q / cell);
    var at = q - i * cell;
    var size = cell;
    var h = random(i + 401.0);
    for (var k = 0; k < 3; k++) {
        let cut = h[k];
        if k > 0 && cut > 0.72 {
            break;
        }
        let share = 0.36 + 0.28 * fract(cut * 7.3);
        if size.x > size.y * 1.05 {
            let middle = size.x * share;
            if at.x < middle {
                size.x = middle;
            } else {
                at.x -= middle;
                size.x -= middle;
                h = h.yzwx + 0.137;
            }
        } else {
            let middle = size.y * share;
            if at.y < middle {
                size.y = middle;
            } else {
                at.y -= middle;
                size.y -= middle;
                h = h.wxyz + 0.271;
            }
        }
        h = fract(h);
    }

    let edge = min(at, size - at);
    let joint = (1.0 - ease(0.005, 0.008 + p.pixel * 0.7, min(edge.x, edge.y))) * min(1.0, 0.016 / p.pixel);
    let clouded = fading_noise(p.uv / 0.55 + h.zw * 9.0, 0.55, p.pixel);
    let speckles = fading_noise(p.uv.yx / 0.12, 0.12, p.pixel);
    let worn = noise(p.uv / 3.1 + 7.0);
    var s = plain_surface(mix(vec3f(0.330, 0.335, 0.330), vec3f(0.520, 0.505, 0.470), fract(h.z * 3.7)));
    s.color *= (0.86 + 0.28 * clouded.x) * (0.92 + 0.16 * speckles.x) * (0.86 + 0.28 * worn.x) * (1.0 - 0.62 * joint);
    s.slope = (h.xy - 0.5) * 0.016 + (speckles.xy - 0.5) * 0.02;
    s.pores = 1.0 - 0.3 * joint;
    s.roughness = mix(0.24, 0.75, joint) + 0.12 * clouded.y;
    return s;
}

/// Deep red, with a pile that catches the light.
fn carpet(p: Place) -> Surface {
    let worn = noise(p.uv / 2.3);
    let tufts = fading_noise(p.uv / 0.05, 0.05, p.pixel);
    let threads = fading_noise(p.uv / vec2f(0.012, 0.03), 0.012, p.pixel);
    var s = plain_surface(vec3f(0.440, 0.052, 0.030) * (0.86 + 0.26 * worn.x));
    s.color *= 0.80 + 0.26 * tufts.x + 0.14 * threads.y;
    s.pores = 0.9 + 0.1 * tufts.x;
    s.roughness = 0.95;
    return s;
}

/// A row of lamps in the ceiling, one every 4 m, which draw scallops of light on the walls.
fn downlights(p: Place) -> f32 {
    if p.run + p.hang < 0.03 {
        return 0.0; // no such row here
    }
    let to_lamp = vec3f(p.run, max(p.hang, 0.02), (fract(p.world.z / 4.0) - 0.5) * 4.0);
    let away2 = dot(to_lamp, to_lamp);
    let away = sqrt(away2);
    let steep = to_lamp.y / away;
    var facing = 0.25 + 0.75 * to_lamp.x / away;
    if abs(p.normal.y) > 0.6 {
        facing = select(0.0, steep, p.normal.y > 0.0);
    }
    return ease(0.50, 0.93, steep) * facing * 2.1 / (away2 + 0.25);
}
