// Windows: the frame, the pane and its dirt, curtains, and what the lamp and the daylight show of the room behind.

fn window(p: Place) -> Surface {
    let sashes = sashes_at(p);
    var s = plain_surface(vec3f(0.0));
    if sashes.covered < 1.0 {
        look_inside(&s, p, sashes);
    }
    s.color = s.color * (1.0 - sashes.covered) + vec3f(0.022, 0.021, 0.02) * sashes.covered;
    s.glow *= 1.0 - sashes.covered;
    s.roughness = 0.45;
    if sashes.covered <= 0.5 {
        dirty_pane(&s, p, sashes);
    }
    return s;
}

/// The pane is a little out of true, and dirty at the bottom and where water runs down.
fn dirty_pane(s: ptr<function, Surface>, p: Place, sashes: Sashes) {
    let tilt = random(vec2f(sashes.pane * 3.0 + p.seed, p.seed * 2.0 + sashes.level)).xy - 0.5;
    let wave = noise(p.uv / 0.9 + p.seed).xy - 0.5;
    (*s).slope = -(tilt * 0.022 + wave * 0.020);

    let dirt = textureSampleGrad(grunge, grain, p.at / 3.0, p.at_dx / 3.0, p.at_dy / 3.0);
    let runs = ease(0.55, 0.8, noise(vec2f(p.at.x / 0.07, p.at.y / 3.0)).x) * exp(-(p.size.y - p.uv.y) * 1.2);
    let film = ease(0.35, 0.95, dirt.r * 0.7 + dirt.g * 0.45) * 0.35 + exp(-p.uv.y * 5.0) * (0.3 + 0.5 * dirt.r) + 0.35 * runs;
    (*s).color += vec3f(0.050, 0.046, 0.040) * film;
    (*s).roughness = 0.04 + 0.05 * film;
    (*s).kind = GLASS;
}

// ---- the frame

/// How the frame divides a window.
struct Sashes {
    covered: f32,       // how much of a pixel it covers
    pane: f32,          // which pane this is, counted from the left
    transom: f32,       // height of the bar across, 99 for none
    tall: bool,         // the window goes up several floors
    level: f32,         // and this is the floor
}

fn sashes_at(p: Place) -> Sashes {
    let at = p.uv;
    let seed = p.seed / 256.0;
    let has_shop = p.pane >= PANE_SHOP;
    let tall = p.size.y > 4.5;

    var count = max(1.0, floor(p.size.x / select(1.45, 2.3, has_shop) + 0.5));
    var width = p.size.x / count;
    if !has_shop && count == 2.0 && rand1(seed * 23.0) < 0.45 {
        width = p.size.x * select(0.64, 0.36, rand1(seed * 29.0) < 0.5); // a narrow one and a wide one
    }
    var from_bar = 9.0;
    var pane = step(width, at.x);
    if count > 2.5 {
        pane = floor(at.x / width);
        if at.x >= width * 0.5 && at.x <= p.size.x - width * 0.5 {
            from_bar = abs(at.x - floor(at.x / width + 0.5) * width);
        }
    } else if count > 1.5 {
        from_bar = abs(at.x - width);
    }
    var transom = 99.0;
    if !tall && has_shop {
        transom = p.size.y * 0.80;
    } else if !tall && (p.pane == PANE_RED || rand1(seed * 13.7) < 0.5) {
        transom = p.size.y * 0.72;
    }

    let edge = min(at, p.size - at);
    var clear = min(min(edge.x, edge.y) - 0.035, min(from_bar - 0.012, abs(at.y - transom) + 0.008));
    if tall {
        clear = min(clear, abs(wrap(at.y + 1.6, 3.2) - 1.6) - 0.06); // the floors behind it
    }
    let covered = (1.0 - ease(0.036, 0.036 + p.pixel, clear)) * min(1.0, 0.07 / p.pixel + 0.1);
    return Sashes(covered, pane, transom, tall, select(0.0, floor(at.y / 3.2), tall));
}

// ---- the room

/// A room and how the window sits in it.
struct Behind {
    room: Room,
    number: f32,        // which one, along the window and up
    start: vec3f,       // this point of the glass, in the room
    margin: f32,        // meters that the room is wider than its window on either side
    sill: f32,          // height of the sill above the floor
}

fn room_seed(seed: f32, number: f32) -> f32 {
    return rand2(vec2f(number * 7.13 + seed * 311.0 + 3.0));
}

fn room_habit(seed: f32, number: f32) -> f32 {
    return rand2(vec2f(number * 3.1 + seed * 97.0 + 9.0));
}

fn room_behind(p: Place, sashes: Sashes) -> Behind {
    let seed = p.seed / 256.0;
    let has_shop = p.pane >= PANE_SHOP;
    let width = p.size.x / max(1.0, floor(p.size.x / select(4.4, 7.0, has_shop) + 0.5));
    let id = vec2f(floor(p.uv.x / width), sashes.level);
    let number = id.x + id.y * 5.0;

    var room: Room;
    room.pane = p.pane;
    room.goods = BOOKS;
    room.seed = room_seed(seed, number);
    room.a = room_habit(seed, number);
    room.b = rand2(id + seed * 517.0);
    room.c = rand2(id * 5.7 + seed * 211.0 + 1.0);
    room.mirrored = room.c > 0.5;

    // it is larger than its window
    let margin = select(0.0, 0.7, p.size.x < 5.0);
    let sill = select(0.85, 0.12, sashes.tall || p.size.y > 2.7);
    room.size = vec3f(width + margin * 2.0, select(p.size.y + sill + 0.22, 3.15, sashes.tall), 3.6 + room.b * 1.8);
    var start = vec3f(p.uv.x - id.x * width + margin, p.uv.y - id.y * 3.2 + sill, 0.0);
    switch p.pane {
        case PANE_RED: {
            room.kind = select(LIVING_ROOM, BARE_ROOM, room.a < 0.75);
            room.seed = fract(room.seed * 1.7);
        }
        case PANE_OFFICE: {
            room.kind = OFFICE;
        }
        case PANE_SHOP, PANE_CAFE: {
            let serves = p.pane == PANE_CAFE;
            room.kind = select(SHOP, CAFE, serves);
            room.goods = select(u32(wrap(p.seed, 4.0)), BOTTLES, serves);
            room.size = vec3f(room.size.x, p.size.y + 0.45, 4.2 + room.b * 1.4);
            start.y = p.uv.y + 0.12;
        }
        default: {
            room.kind = select(select(BARE_ROOM, KITCHEN, room.seed < 0.76), LIVING_ROOM, room.seed < 0.5);
        }
    }
    return Behind(room, number, start, margin, sill);
}

/// Everything behind the glass, from back to front.
fn look_inside(s: ptr<function, Surface>, p: Place, sashes: Sashes) {
    let behind = room_behind(p, sashes);
    let room = behind.room;
    let has_shop = room.pane >= PANE_SHOP;
    let looking = normalize(p.ray);
    let ray = ray_along(behind.start, vec3f(dot(looking, p.right), dot(looking, p.up), max(0.02, -dot(looking, p.normal))));

    var hit = hit_shell(room, ray);
    let near = p.pixel < 0.11;
    if near {
        furniture(room, ray, &hit);
    }
    let at = ray.start + ray.dir * hit.away;
    let skin = skin_at(room, at, hit.normal, hit.thing, p.pixel);
    let edge = min(at, room.size - at) + abs(hit.normal) * 9.0;
    let corners = 0.5 + 0.5 * sqrt(saturate(min(edge.x, min(edge.y, edge.z + 0.3)) / 0.55)); // it is darker there

    // what the lamp lights
    let on = lamp_on(p.seed / 256.0, behind.number, room.pane);
    let lamp = lamp_at(room);
    let tint = lamp_color(room.pane, rand1(room.seed * 91.0));
    (*s).color = skin.color;
    if on > 0.0 {
        (*s).glow = tint * skin.color * lamplight(room, at, hit.normal, lamp, p.pixel) * corners * on;
    }
    if hit.thing == THING_SCREEN {
        // a few are left on overnight
        (*s).glow += vec3f(0.35, 0.7, 1.0) * 0.8 * step(0.3, on + step(0.93, room.seed)) * skin.glow;
    } else {
        (*s).glow += tint * 5.0 * on * skin.glow;
    }
    if near && room.pane != PANE_RED && (room.kind == LIVING_ROOM || room.kind == KITCHEN) {
        globe_lamp(s, ray, hit.away, lamp, tint * on, p.pixel);
    }
    // what the daylight reaches
    (*s).color *= (exp(-at.z * 0.5) * 0.75 + 0.03) * corners;

    // silhouettes near the glass: a plant on the sill, now and then somebody standing
    if near {
        if room.c > 0.45 && room.pane != PANE_OFFICE && !has_shop {
            plant(s, room, ray, hit.away, behind.sill, p.pixel);
        }
        if room.b > select(0.72, 0.35, has_shop) {
            somebody(s, room, ray, hit.away, select(1.0, 1.9, has_shop), p.pixel);
        }
    }
    // the height at which things close to the glass are seen, above the foot of the window on this floor
    let up = p.uv.y - sashes.level * 3.2 + ray.dir.y * ray.inverse.z * 0.08;
    if room.pane == PANE_OFFICE {
        if room.a > 0.3 {
            blinds(s, p, sashes, room, up, tint * on);
        }
    } else if room.pane != PANE_RED && !has_shop && room.a > 0.2 {
        curtains(s, behind, ray, up, tint * on, p.pixel);
    }
    if room.pane == PANE_RED && !sashes.tall {
        mist(s, p, sashes, on);
    }

    // no two rooms are equally bright, and none is glaring
    (*s).glow *= 0.7 + 0.6 * rand1(room.seed * 37.0);
    var strength = 1.35;
    if room.pane == PANE_RED {
        strength = mix(1.5, 1.0, frame.lamp);
    } else if has_shop {
        strength = 1.45;
    }
    if has(p, FLAG_INSIDE) {
        strength *= 0.66;
    }
    (*s).glow = (*s).glow / (1.0 + luminance((*s).glow) * 0.85) * frame.window_glow * strength;
}

// ---- lamps

/// Is anybody in? 1 if the lamp in a room is on, and between 0 and 1 in a shop. Whatever a window sheds its light on can ask too.
fn lamp_on(seed: f32, number: f32, pane: u32) -> f32 {
    var s = room_seed(seed, number);
    var share = frame.lit;
    switch pane {
        case PANE_FLAT: {}
        case PANE_RED: {
            s = fract(s * 1.7);
            share = frame.lit * 1.25 + 0.5;
        }
        case PANE_OFFICE: {
            share = frame.lit * 1.1;
        }
        case PANE_DARK: {
            return 0.0;
        }
        default: {
            return frame.shop;
        }
    }
    return step(rand1(s * 57.3 + room_habit(seed, number)), share);
}

/// The color of the lamps, by the kind of window: amber at home, burnt red, a few cold tubes in the offices.
fn lamp_color(pane: u32, pick: f32) -> vec3f {
    switch pane {
        case PANE_FLAT: { return mix(vec3f(1.0, 0.265, 0.045), vec3f(1.0, 0.42, 0.125), pick); }
        case PANE_RED: { return vec3f(1.0, 0.105, 0.024); }
        case PANE_OFFICE: { return mix(vec3f(1.0, 0.42, 0.135), vec3f(1.0, 0.80, 0.60), step(0.90, pick)); }
        default: { return mix(vec3f(1.0, 0.44, 0.14), vec3f(1.0, 0.58, 0.26), pick); }
    }
}

/// Where the lamp hangs.
fn lamp_at(room: Room) -> vec3f {
    var below_ceiling = 0.62 + 0.3 * room.a;
    if room.pane == PANE_OFFICE {
        below_ceiling = 0.12;
    } else if room.pane == PANE_RED {
        below_ceiling = 0.5;
    }
    let z = select(room.size.z * 0.46, 1.1, room.kind == BARE_ROOM);
    return vec3f(room.size.x * (0.36 + 0.3 * room.c), room.size.y - below_ceiling, z);
}

/// How brightly it lights a point.
fn lamplight(room: Room, at: vec3f, normal: vec3f, lamp: vec3f, pixel: f32) -> f32 {
    let to_lamp = lamp - at;
    let away2 = dot(to_lamp, to_lamp);
    let away = sqrt(away2);
    let dir = to_lamp / away;
    let on_ceiling = normal.y < -0.5;
    let facing = saturate(dot(normal, dir));
    switch room.pane {
        case PANE_OFFICE: {
            return 0.62 + 0.5 / (1.0 + away2 * 0.2);
        }
        case PANE_RED: {
            if on_ceiling {
                return 0.10 + 2.6 / (0.7 + away2 * 0.5);
            }
            return 0.10 + 0.55 * lamp_shadow(room, at, normal, dir, away, pixel) / (0.6 + away2);
        }
        case PANE_SHOP, PANE_CAFE: {
            return 0.40 + 1.75 * (0.35 + 0.65 * facing) * lamp_shadow(room, at, normal, dir, away, pixel) / (0.7 + away2);
        }
        default: {
            if on_ceiling {
                return 0.3 + 0.7 / (0.4 + away2);
            }
            return 0.16 + 2.5 * (0.25 + 0.75 * facing) * lamp_shadow(room, at, normal, dir, away, pixel) / (0.5 + away2);
        }
    }
}

/// The furniture casts shadows. They are only traced close up.
fn lamp_shadow(room: Room, at: vec3f, normal: vec3f, dir: vec3f, away: f32, pixel: f32) -> f32 {
    if pixel >= 0.045 {
        return 1.0;
    }
    var hit = Hit(away - 0.1, vec3f(0.0), THING_SHELL);
    furniture(room, ray_along(at + normal * 0.02, dir), &hit);
    return select(1.0, 0.12, hit.thing != THING_SHELL && hit.away < away - 0.12);
}

/// A globe of milky glass on a cord. `light` is its color, black when it is off.
fn globe_lamp(s: ptr<function, Surface>, ray: Ray, away: f32, lamp: vec3f, light: vec3f, pixel: f32) {
    let from_lamp = ray.start - lamp;
    let b = dot(from_lamp, ray.dir);
    let c = dot(from_lamp, from_lamp) - 0.026;
    let h = b * b - c;
    if h > 0.0 && -b - sqrt(h) < away {
        (*s).glow = light * (3.4 + 2.0 * h / 0.026);
        (*s).color = vec3f(0.6);
        return;
    }
    let to_cord = (lamp.z - ray.start.z) * ray.inverse.z;
    let at = ray.start + ray.dir * to_cord;
    if to_cord < away && abs(at.x - lamp.x) < 0.008 + pixel * 0.4 && at.y > lamp.y {
        (*s).glow *= 0.45;
    }
}

// ---- what stands and hangs close to the glass

/// Leaves around a pot on the sill.
fn plant(s: ptr<function, Surface>, room: Room, ray: Ray, away: f32, sill: f32, pixel: f32) {
    let to_plant = 0.32 * ray.inverse.z;
    if to_plant >= away {
        return;
    }
    let q = (ray.start + ray.dir * to_plant).xy - vec2f(room.size.x * (0.25 + 0.5 * room.a), sill);
    let turn = atan2(q.x, q.y - 0.16);
    let reach = 0.2 + 0.24 * abs(sin(turn * 3.5 + room.seed * 9.0)) * (0.6 + 0.6 * rand1(floor(turn * 2.3) + room.seed * 77.0));
    let leaf = max(length(q - vec2f(0.0, 0.16)) - reach, -q.y + 0.08);
    let pot = max(abs(q.x) - 0.1 - 0.05 * q.y, abs(q.y - 0.08) - 0.09);
    let covered = 1.0 - ease(-pixel * 0.6, pixel * 0.6, min(leaf, pot));
    (*s).color = mix((*s).color, vec3f(0.02, 0.035, 0.015), covered);
    (*s).glow *= 1.0 - 0.93 * covered;
}

/// Somebody who stands `z` meters behind the glass and shifts their weight now and then.
fn somebody(s: ptr<function, Surface>, room: Room, ray: Ray, away: f32, z: f32, pixel: f32) {
    let to_them = z * ray.inverse.z;
    if to_them >= away {
        return;
    }
    let sway = sin(frame.time * 0.35 + room.seed * 60.0) * 0.05;
    let q = (ray.start + ray.dir * to_them).xy - vec2f(room.size.x * (0.3 + 0.45 * room.c) + sway, 0.0);
    let head = length((q - vec2f(sway * 0.3, 1.62)) * vec2f(1.15, 0.9)) - 0.115;
    let half_width = mix(0.13, 0.235, ease(0.75, 1.38, q.y)) * (1.0 - ease(1.36, 1.56, q.y) * 0.75);
    let body = max(abs(q.x) - half_width, max(q.y - 1.54, -q.y));
    let covered = 1.0 - ease(-pixel * 0.5, pixel * 0.5, min(head, body));
    (*s).color = mix((*s).color, vec3f(0.03), covered);
    (*s).glow *= 1.0 - 0.9 * covered;
}

/// Cloth in front of the room, lit by its lamp from behind.
fn hang_cloth(s: ptr<function, Surface>, color: vec3f, much: f32, up: f32, light: vec3f) {
    let lit = light * (0.42 + 0.35 * exp(-abs(up - 1.4) * 0.8));
    (*s).color = mix((*s).color, color * 0.7, much);
    (*s).glow = mix((*s).glow, color * lit, much);
}

/// Sheers and curtains, drawn to both sides, to one, or closed.
fn curtains(s: ptr<function, Surface>, behind: Behind, ray: Ray, up: f32, light: vec3f, pixel: f32) {
    let room = behind.room;
    let x = ray.start.x + ray.dir.x * ray.inverse.z * 0.12;
    let window_width = room.size.x - 2.0 * behind.margin;
    var reach = behind.margin + window_width * (0.08 + 0.26 * room.b) * (1.0 + 0.12 * sin(up * 2.0 + room.seed * 9.0));
    if room.a > 0.9 {
        reach = room.size.x;
    }
    let from_side = select(min(x, room.size.x - x), x, room.c > 0.75);
    let thick = select(0.93, 0.62, room.a > 0.55);
    let much = (1.0 - ease(reach - 0.03 - pixel, reach + 0.03 + pixel, from_side)) * thick;
    if much <= 0.0 {
        return;
    }

    let folds = 0.5 + 0.5 * sin(x * 31.0 + sin(x * 7.0 + room.seed * 9.0) * 2.0 + up * 0.3);
    let creases = noise(vec2f(x / 0.09 + room.seed * 500.0, up / 4.0)).x;
    var color = mix(vec3f(0.72, 0.66, 0.55), vec3f(0.5, 0.17, 0.08), step(0.72, room.c));
    color *= (0.38 + 0.62 * folds) * (0.55 + 0.9 * creases);
    hang_cloth(s, color, much, up, light);
}

/// Slats across an office window, let down to a different height in each room.
fn blinds(s: ptr<function, Surface>, p: Place, sashes: Sashes, room: Room, up: f32, light: vec3f) {
    let end = select(p.size.y * (0.3 + 0.65 * room.b), 1.0, sashes.tall);
    let slats = ease(0.22, 0.34, abs(fract(up * 17.0) - 0.5) * 1.2 + 0.08);
    let shown = saturate(1.0 - p.pixel * 11.0);
    let much = ease(end - p.pixel, end + p.pixel, up) * mix(0.62, slats, shown);
    hang_cloth(s, vec3f(0.62, 0.58, 0.5), much, up, light);
}

/// Panes below the transom are misted over where the ceilings are red.
fn mist(s: ptr<function, Surface>, p: Place, sashes: Sashes, on: f32) {
    let thick = 0.16 + 0.42 * rand1(sashes.pane * 3.0 + p.seed / 256.0 * 71.0);
    let much = (1.0 - ease(sashes.transom - 0.03, sashes.transom, p.uv.y)) * thick;
    let stains = mottle(p.uv + p.seed / 256.0 * 17.0, 0.0);
    let patchy = 0.05 + 1.5 * ease(0.25, 0.85, stains.broad * 0.6 + stains.cloud * 0.4);
    let glow = vec3f(0.55, 0.06, 0.028) * (0.04 + 0.17 * on) * patchy * (0.6 + 0.5 * p.uv.y / p.size.y);
    (*s).color = mix((*s).color, vec3f(0.40, 0.36, 0.37) * (0.55 + 0.7 * stains.cloud), much);
    (*s).glow = mix((*s).glow, glow, much);
}
