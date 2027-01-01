// Draws what lies around in the maze (`things.rs`). This comes after `scene.wgsl`: it is lit as all else is. It has a module of its own,
// because nothing in a module that throws pixels away may be hidden before it is drawn.

struct Skin {
    @builtin(position) clip: vec4f,
    @location(0) at: vec3f,
    @location(1) up: vec3f,
    @location(2) @interpolate(flat) skin: vec4f,
}
// `up.w`: which of its colours, divided by 127
@vertex
fn thing(@location(0) at: vec3f, @location(1) up: vec4f, @builtin(instance_index) which: u32) -> Skin {
    let mid = things.all[which].at;
    let turn = things.all[which].turn;
    var out: Skin;
    out.at = mid.xyz + turned(at * mid.w, turn);
    out.up = turned(up.xyz, turn);
    out.skin = things.all[which].skins[u32(up.w * 127.0 + 0.5)];
    var seen = out.at;
    if (view.ahead.w == 1.0) { seen.y = -seen.y; }
    if (view.ahead.w == 2.0) { seen = seems(seen); }
    out.clip = view.clip * vec4f(seen, 1.0);
    return out;
}

// `rays`: whether it mirrors the room.
fn plastic(in: Skin, rays: bool) -> vec4f {
    let way = in.at - view.eye.xyz;
    let far = length(way);
    let v = way / far;
    let n = normalize(in.up);
    let r = reflect(v, n);
    // what is bent makes all that it mirrors smaller
    let right = dpdx(r);
    let down = dpdy(r);
    let bends = length(abs(right) + abs(down));
    var light = light_near(in.at, n);
    // some light comes through thin plastic
    var behind = light_near(in.at, -n);
    var sun = 0.0;
    if (view.sunlight.w > 0.0 && in.at.y >= 0.0) {
        sun = sunny(in.at + n * 0.05, view.sun.xyz);
        let c = dot(n, view.sun.xyz);
        light += view.sunlight.xyz * (sun * max(c, 0.0));
        behind += view.sunlight.xyz * (sun * max(-c, 0.0));
    }
    lies = light;
    let steel = in.skin.w;
    var c = in.skin.xyz * (light + behind * 0.2) * (1.0 - steel);
    let edge = grows(max(dot(n, -v), 0.0));
    let share = mix(0.045 + 0.7 * edge, 0.75 + 0.2 * edge, steel);
    var seen = light_near(in.at, r) * 0.5;
    // What is bent a lot, like the edges of a tube, shows no more than that light: single looks would hit a lamp in one pixel and miss
    // it in the next.
    let rough = smoothstep(0.1, 0.45, bends);
    if (rays && in.at.y >= 0.0 && rough < 1.0) {
        // A steel tube mirrors half the room, only a few pixels wide: one look for each of them would find thin things here and there,
        // and make rows of specks out of them.
        let looks = select(1, 4, steel > 0.5);
        let most = vec3f(min(0.7, 0.1 / max(bends, 0.01)) / max(bends, 0.01));
        var sum = vec3f(0.0);
        for (var k = 0; k < looks; k++) {
            let side = (vec2f(f32(k & 1), f32(k >> 1u)) - 0.5) * select(0.0, 1.0, looks > 1);
            // no two of them in the same row or column
            let off = side * 0.5 + vec2f(-side.y, side.x) * 0.25;
            sum += min(met(in.at + n * 0.1, normalize(r + right * off.x + down * off.y), bends / sqrt(f32(looks))), most);
        }
        seen = mix(sum / f32(looks), seen, rough);
    }
    c = mix(c, seen * mix(vec3f(1.0), in.skin.xyz, steel), share);
    c += view.sunlight.xyz * (sun * share * 14.0 * smoothstep(0.985, 0.9995, dot(r, view.sun.xyz)));
    if (in.at.y < 0.0) {
        // the way through the water to the eye
        let away = exp(-ABSORB * distance(in.at, seen_through(in.at)));
        c = c * away + light * (1.0 - away) * vec3f(0.02, 0.10, 0.11);
    }
    return finish(haze(c, light, far), 1.0, in.clip.xy);
}
@fragment
fn toy(in: Skin) -> @location(0) vec4f { return plastic(in, true); }
@fragment
fn toy_for_water(in: Skin) -> @location(0) vec4f {
    let c = plastic(in, false);
    // both pictures for the water end where the water is
    if (select(in.at.y, -in.at.y, view.ahead.w == 1.0) > 0.0) { discard; }
    return c;
}
