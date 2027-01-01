// Everything one sees: tiles, lights and water. The same surfaces are drawn up to three times: what is under water into a picture of
// its own, what stands above it upside down into another one, for the reflections, and then all of it as it is.
// `TAPS`, from `shaders.rs`: how many times the edge of a shadow is looked at.

// of each ring on the water: where it is (x, z), how many seconds old, and how strong. How many there are comes first in `count`.
struct Rings { all: array<vec4f, RINGS>, count: vec4f }

@group(0) @binding(2) var<uniform> places: Places;
@group(0) @binding(3) var net_a: texture_2d<f32>;
@group(0) @binding(4) var net_b: texture_2d<f32>;
@group(0) @binding(5) var coarse_: texture_2d<f32>;
@group(0) @binding(6) var fine_: texture_2d<f32>;
@group(0) @binding(7) var shade_: texture_depth_2d_array;
@group(0) @binding(8) var lowest_: texture_depth_2d;
@group(0) @binding(9) var smooth_: sampler;
@group(0) @binding(10) var again: sampler;
@group(0) @binding(11) var compare_: sampler_comparison;
@group(0) @binding(13) var highest_: texture_depth_2d;
@group(0) @binding(12) var<uniform> rings: Rings;

// what is known about the part of the maze that is shown
@group(1) @binding(0) var light_: texture_2d_array<f32>;
@group(1) @binding(1) var path_: texture_2d_array<f32>;
@group(1) @binding(2) var<storage, read> world: array<vec4u>;
@group(1) @binding(3) var<storage, read> probes: array<u32>;

@group(2) @binding(0) var mirror: texture_2d<f32>;
@group(2) @binding(1) var mirror_depth: texture_depth_2d;
@group(2) @binding(2) var under: texture_2d<f32>;
@group(2) @binding(3) var under_depth: texture_depth_2d;

// ---- water ----

// Where light passes the surface on its way from high above it, `flat_` away, to something deep under it. See `bake.wgsl`.
fn bend(high: f32, deep: f32, flat_: f32) -> f32 {
    var x = flat_ * high / (high + deep * 0.75);
    for (var k = 0; k < 4; k++) {
        let t = x / high;
        let sin2 = t * t / (1.0 + t * t);
        let less = 1.0 / sqrt(DENSE * DENSE - sin2);
        let miss = x + deep * sqrt(sin2) * less - flat_;
        let c = 1.0 - sin2;
        let slope = 1.0 + deep / high * DENSE * DENSE * less * less * less * c * sqrt(c);
        x = clamp(x - miss / slope, 0.0, flat_);
    }
    return x;
}
// Where the eye looks through the surface to see something under it.
fn seen_through(p: vec3f) -> vec3f {
    let way = p.xz - view.eye.xz;
    let long = max(length(way), 1e-4);
    let x = bend(max(view.eye.y, 0.01), -p.y, long);
    return vec3f(view.eye.x + way.x * x / long, 0.0, view.eye.z + way.y * x / long);
}
// Where the eye sees something that is under water, if the water is still. As far behind the surface as it is.
fn seems(p: vec3f) -> vec3f {
    if (p.y >= 0.0 || view.eye.y <= 0.01) { return p; }
    let q = seen_through(p);
    return q + normalize(q - view.eye.xyz) * distance(p, q);
}
// A ring on the water `r` tiles from its middle: how steep it is there, outwards, and how much steeper it gets with every tile.
// Its crests run through it from the back to the front, twice as fast as the ring itself grows, as they do on real water.
// `blur`: what is smaller than that does not count.
fn ring(r: f32, age: f32, much: f32, blur: f32) -> vec2f {
    let long = 0.55 + 1.5 * much;
    let k = 6.2832 / long;
    let pace = sqrt(65.4 / k);
    let wide = long * (0.7 + 0.5 * age);
    let off = (r - 0.5 * pace * age) / wide;
    if (abs(off) > 2.6) { return vec2f(0.0); }
    let high = (0.10 + 0.25 * much) * exp(-off * off - age * RINGS_FADE) / sqrt(1.0 + r * 0.6) * smoothstep(0.0, long * 0.4, r)
        * saturate(1.5 - 2.0 * blur / long);
    let course = k * (r - pace * age);
    return high * vec2f(cos(course), -k * sin(course));
}
fn ring_slope(p: vec2f, pixel: f32) -> vec2f {
    var sum = vec2f(0.0);
    for (var i = 0; i < i32(rings.count.x); i++) {
        let one = rings.all[i];
        let way = p - one.xy;
        let r = length(way);
        sum += way / max(r, 1e-3) * ring(r, one.z, one.w, pixel).x;
    }
    return sum;
}
// How much light comes together under them: they are lenses, too.
fn ring_light(q: vec2f, lens: f32, blur: f32) -> f32 {
    var bulge = 0.0;
    for (var i = 0; i < i32(rings.count.x); i++) {
        let one = rings.all[i];
        bulge += ring(distance(q, one.xy), one.z, one.w, blur).y;
    }
    return 1.0 / clamp(1.0 + min(lens, 3.0) * bulge, 0.3, 2.5);
}

// The net of light that waves throw. `q`: where the light passes the water. `lens`: how strong a lens they are, see `waves.rs`.
// `blur`: how far the light of one source is spread there. 1 on average.
fn water_light(q: vec2f, lens: f32, blur: f32) -> f32 {
    let k = log2(max(lens, 1e-3) / WEAKEST_LENS) / log2(NEXT_LENS);
    let at = vec4f(clamp(k, 0.0, 7.0));
    let a = max(1.0 - abs(at - vec4f(0.0, 1.0, 2.0, 3.0)), vec4f(0.0));
    let b = max(1.0 - abs(at - vec4f(4.0, 5.0, 6.0, 7.0)), vec4f(0.0));
    let pixels = f32(textureDimensions(net_a).x) / NET;
    let level = log2(max(blur * pixels, 1.0));
    let uv = q / NET;
    let net = dot(textureSampleLevel(net_a, again, uv, level), a) + dot(textureSampleLevel(net_b, again, uv, level), b);
    // a little more than there is: on a screen the brightest lines cannot be as bright as they are
    return max(mix(1.0, net, smoothstep(-2.5, 0.0, k) * view.air.y * 1.35), 0.0) * ring_light(q, lens, blur);
}

// ---- sun ----

// Whether the sun gets to a place `to` texels of the map to the right and down. `slant`: how much nearer to the sun the surface is
// there, for every texel.
fn shines_at(at: vec4f, uv: vec2f, slant: vec2f, to: vec2f, map: i32) -> f32 {
    let texel = 1.0 / f32(textureDimensions(shade_).x);
    return textureSampleCompareLevel(shade_, compare_, uv + to * texel, map, at.z + dot(slant, to));
}
fn around(turn: f32) -> vec2f { return vec2f(cos(turn), sin(turn)); }
// How much of the sun comes through the panes of one map. Its edges are as soft as a few texels are wide.
fn below_pane(at: vec4f, uv: vec2f, slant: vec2f, map: i32) -> f32 {
    let wide = 2.5;
    // nearly everywhere a ring around the place tells that no edge of a shadow is near
    let ring = wide / cos(3.1416 / f32(TAPS));
    var sum = shines_at(at, uv, slant, vec2f(0.0), map);
    for (var k = 0; k < TAPS; k++) { sum += shines_at(at, uv, slant, around(f32(k) * 6.2832 / f32(TAPS)) * ring, map); }
    if (sum == 0.0 || sum == f32(TAPS + 1)) { return sum / f32(TAPS + 1); }
    let many = 4 * TAPS;
    sum = 0.0;
    for (var k = 0; k < many; k++) {
        // a spiral of places, the same for every pixel: noise would flicker
        sum += shines_at(at, uv, slant, around(f32(k) * 2.39996) * wide * sqrt((f32(k) + 0.5) / f32(many)), map);
    }
    return sum / f32(many);
}
// The same farther away than the maps reach: a ray towards the sun, as when light is worked out.
fn sunny_there(p: vec3f) -> f32 {
    let hit = trace(p, view.sun.xyz, within(p, view.sun.xyz, 220.0));
    if (hit.y == MISSED) { return 0.0; }
    let q = p + view.sun.xyz * hit.x - normal_of(hit.y) * 0.5;
    let g = glow_at(vec2i(floor(q.xz)), hit.z);
    return select(0.0, 1.0, g >= 0 && tables.glows[max(g, 0)].w == SKY);
}
// How far a ray may go, `far` at most, without leaving what is known.
fn within(o: vec3f, d: vec3f, far: f32) -> f32 {
    let safe = select(d.xz, vec2f(1e-6), abs(d.xz) < vec2f(1e-6));
    let ends = (select(view.known.xy, view.known.zw, safe > vec2f(0.0)) - o.xz) / safe;
    return max(min(far, min(ends.x, ends.y) - 0.01), 0.0);
}
// How much of the sun gets to `p` on a surface that looks towards `n`. Of two panes in the same line of light, one map knows the
// higher one and the other the lower one.
fn sunny(p: vec3f, n: vec3f) -> f32 {
    let at = view.shade * vec4f(p, 1.0);
    let uv = at.xy * vec2f(0.5, -0.5) + 0.5;
    if (any(abs(at.xy) > vec2f(0.99))) { return sunny_there(p); }
    // how that surface runs through the map
    let m = transpose(view.shade);
    let size = vec3f(dot(m[0].xyz, m[0].xyz), dot(m[1].xyz, m[1].xyz), dot(m[2].xyz, m[2].xyz));
    let leans = vec3f(dot(n, m[0].xyz), dot(n, m[1].xyz), dot(n, m[2].xyz)) / size;
    let slant = vec2f(-leans.x, leans.y) / max(leans.z, 1e-4) * 2.0 / f32(textureDimensions(shade_).x);
    // the highest and the lowest pane around there, on the way to the sun
    let here = vec2i(uv * vec2f(textureDimensions(lowest_)));
    var top = textureLoad(highest_, here, 0);
    var low = textureLoad(lowest_, here, 0);
    for (var k = 0; k < 4; k++) {
        let beside = here + vec2i(k & 1, k >> 1u) * 4 - 2;
        top = max(top, textureLoad(highest_, beside, 0));
        low = min(low, textureLoad(lowest_, beside, 0));
    }
    if (at.z > top) { return 0.0; }
    let high = below_pane(at, uv, slant, 0);
    if (high == 1.0 || at.z > low) { return high; }
    return max(high, below_pane(at, uv, slant, 1));
}

// ---- tiles ----

struct Corner {
    @location(0) at: vec4i,
    @location(1) up: vec4f,
    @location(2) along: vec4f,
    @location(3) tile: vec2i,
    @location(4) light: vec2u,
    @location(5) marks: vec4u,
}
struct Surface {
    @builtin(position) clip: vec4f,
    @location(0) at: vec3f,
    // every tile on a bend is flat and has one direction, plastic is as round as it looks
    @location(1) up: vec3f,
    @location(2) along: vec3f,
    @location(3) tile: vec2f,
    // Where its light is, and how high it lies. In a pixel that a surface covers only in part this must not lie beside it: that is the
    // light of another one, or a band of another colour.
    @location(4) @interpolate(perspective, centroid) light: vec3f,
    @location(5) @interpolate(flat) marks: vec4u,
    // the layer of its light, a number for the chunk, and for lights how wide and high they are
    @location(6) @interpolate(flat) more: vec4f,
}
@vertex
fn surface(in: Corner, @builtin(instance_index) which: u32) -> Surface {
    let place = places.all[which];
    var out: Surface;
    out.at = vec3f(in.at.xyz) / 256.0 + vec3f(place.x, 0.0, place.y);
    out.up = in.up.xyz;
    out.along = in.along.xyz;
    out.tile = vec2f(in.tile) / 128.0;
    out.light = vec3f(vec2f(in.light) / 128.0, out.at.y);
    out.marks = in.marks;
    out.more = vec4f(place.z, place.w, in.up.w * 127.0, in.along.w * 127.0);
    var seen = out.at;
    if (view.ahead.w == 1.0) { seen.y = -seen.y; }
    if (view.ahead.w == 2.0) { seen = seems(seen); }
    out.clip = view.clip * vec4f(seen, 1.0);
    return out;
}

// How much of a pixel `w` wide joints cover that lie at every whole number and are `g` wide.
fn joints(x: vec2f, w: vec2f, g: vec2f) -> vec2f {
    let a = x + g * 0.5 - w * 0.5;
    let b = a + w;
    return (floor(b) * g + min(fract(b), g) - floor(a) * g - min(fract(a), g)) / w;
}

// What `coat` finds out about the tile that a pixel shows.
var<private> joint: f32;
// how far it leans, because it lies a little askew, and because of its rounded edge and its glaze
var<private> lean: vec2f;
// a number between 0 and 1 of its own for each of three things
var<private> own: vec3f;
// how clearly single tiles can be seen
var<private> clear_: f32;
// how much it shines, the light that lies on it, and its colour
var<private> shine: f32;
var<private> lies: vec3f;
var<private> glows: bool;

fn tile_at(p: vec2f, wide: vec2f, plan: vec4f, seed: f32) {
    let size = plan.xy;
    var q = p / size;
    let row = floor(q.y);
    q.x += plan.z / size.x * (row - 2.0 * floor(row * 0.5));
    let w = max(wide / size, vec2f(1e-4));
    let g = plan.w / size;
    // Where they are finer than a few pixels only as much grey is left as they have on average, or they would swim. That is so sooner
    // in the pictures that the water shows: waves bend those once more.
    let fine = w * select(1.0, 1.7, view.ahead.w > 0.0);
    let j = mix(joints(q, w, g), g, smoothstep(vec2f(0.22), vec2f(0.5), fine));
    joint = 1.0 - (1.0 - j.x) * (1.0 - j.y);
    own = hash3(floor(q) + seed * vec2f(157.0, 311.0));
    clear_ = saturate(1.6 - max(w.x, w.y) * 2.2);
    if (plan.w == 0.0) {
        // plaster and plastic have no tiles
        clear_ = 0.0;
        lean = vec2f(0.0);
        return;
    }
    // the glaze runs down towards the edges
    let to = (fract(q) - 0.5) * size;
    let edge = size * 0.5 - plan.w * 0.5 - abs(to);
    let near = saturate(1.0 - edge / 0.06);
    // narrower than two pixels they would twinkle wherever something bright is mirrored
    let fades = saturate(1.7 - max(wide.x, wide.y) / 0.014);
    // No glaze is flat: a tile is a little higher in the middle, and has a slow wave. That bends what is mirrored in it.
    let wave = vec2f(sin(to.y * 5.0 + own.y * 40.0), sin(to.x * 5.0 + own.z * 40.0));
    lean = sign(to) * near * near * 0.55 * fades + ((own.yz - 0.5) * 0.024 + to / size * 0.016 + wave * 0.004) * clear_;
}

// The light in the air in front of a surface: rougher than what is measured on it, but known farther away.
fn light_near(p: vec3f, up: vec3f) -> vec3f {
    let faces = select(vec3f(0.0, 2.0, 4.0), vec3f(1.0, 3.0, 5.0), up < vec3f(0.0));
    var sum = vec3f(0.0);
    for (var i = 0; i < 3; i++) {
        let share = up[i] * up[i];
        if (share > 0.02) { sum += light_at(p + up * 2.0, faces[i]) * share; }
    }
    return sum;
}

// Light that lies on a surface: what has been measured, with nets of light in what came by way of the water, and the sun.
fn light_on(in: Surface, up: vec3f, pixel: f32) -> vec3f {
    let uv = in.light.xy / f32(textureDimensions(light_).x);
    let layer = i32(in.more.x);
    let awake = fract(in.more.y) * 1.002;
    var l = vec4f(0.0);
    if (awake > 0.0) { l = textureSampleLevel(light_, smooth_, uv, layer, 0.0); }
    var light = l.xyz;
    if (awake < 0.995) {
        light = mix(light_near(in.at, up), light, awake);
        l.w *= awake;
    }
    if (l.w > 0.004) {
        let one = textureSampleLevel(path_, smooth_, uv, layer * 2, 0.0);
        let two = textureSampleLevel(path_, smooth_, uv, layer * 2 + 1, 0.0);
        let blur = max(one.w * 0.12, pixel);
        var net = 0.0;
        if (two.w < 0.98) { net += (1.0 - two.w) * water_light(in.at.xz + one.xy, one.z, blur); }
        if (two.w > 0.02) { net += two.w * water_light(in.at.xz + two.xy, two.z, blur); }
        light *= 1.0 + l.w * (net - (1.0 - select(0.0, two.w, two.w <= 0.02) - select(0.0, 1.0 - two.w, two.w >= 0.98)));
    }
    light *= under_things(in.at);
    if (view.sunlight.w > 0.0) {
        if (in.at.y >= 0.0) {
            let c = dot(up, view.sun.xyz);
            if (c > 0.0) { light += view.sunlight.xyz * (c * sunny(in.at + up * 0.05, up) * past_things(in.at)); }
        } else {
            let c = dot(up, view.sun_under.xyz);
            if (c > 0.0) {
                let long = -in.at.y / view.sun_under.y;
                let q = in.at + view.sun_under.xyz * long;
                let s = sunny(vec3f(q.x, 0.03, q.z), vec3f(0.0, 1.0, 0.0)) * past_things(q);
                if (s > 0.0) {
                    // even shallow water has small waves that are strong enough for it
                    let net = water_light(q.xz, 0.7 + 0.3 * long, max(0.02 + long * 0.008, pixel));
                    light += view.sunlight.xyz * exp(-ABSORB * long) * (0.97 * c * view.sun.y / view.sun_under.y * s * net);
                }
            }
        }
    }
    return light;
}

// The colour of a surface in its light. How it shines is a matter for `glazed`.
fn coat(in: Surface) -> vec3f {
    let to_eye = view.eye.xyz - in.at;
    let far = length(to_eye);
    let wide = fwidth(in.tile);
    let up = normalize(in.up);
    glows = (in.marks.w & GLOW) != 0u;
    if (glows) {
        lies = vec3f(0.0);
        return glowing(in, wide);
    }
    let plan = tables.layouts[in.marks.y];
    var colour = tables.colours[in.marks.x];
    // bands of another colour
    let row = in.light.z - up.y * 0.01;
    if ((in.marks.w & WATERLINE) != 0u && abs(up.y) < 0.5 && row > -1.0 && row < 1.0) { colour = tables.colours[in.marks.z]; }
    if ((in.marks.w & LEAD) != 0u && abs(up.y) < 0.5) {
        let storey = row - select(0.0, 24.0, row > 24.0);
        if (storey > 8.0 && storey < 9.0) { colour = tables.colours[in.marks.z]; }
    }
    tile_at(in.tile, wide, plan, floor(in.more.y) + dot(up, vec3f(3.0, 5.0, 7.0)));
    var base = colour.xyz * (1.0 + (own.x - 0.5) * 0.08 * clear_);
    if (plan.w != 0.0) { base = mix(base, mix(vec3f(0.40, 0.39, 0.36), colour.xyz, 0.15), joint); }
    shine = colour.w;
    // an opening that is too deep to be looked into
    if ((in.marks.w & UNLIT) != 0u) {
        base = vec3f(0.0);
        shine = 0.0;
    }

    let pixel = far * view.eye.w / max(abs(dot(up, to_eye / far)), 0.15);
    lies = light_on(in, up, pixel);
    var c = base * lies;
    if (in.at.y < 0.0) {
        // the way through the water to the eye
        let long = distance(in.at, seen_through(in.at));
        let away = exp(-ABSORB * long);
        c = c * away + lies * (1.0 - away) * vec3f(0.02, 0.10, 0.11);
    }
    return c;
}

// Damp air: far things grow pale in the light that is there, and where nothing has been built yet it is dark.
fn haze(c: vec3f, light: vec3f, far: f32) -> vec3f {
    let veil = 1.0 - exp(-far * view.air.x);
    return mix(c, light * vec3f(0.27, 0.31, 0.32), veil) * known_yet(far);
}
fn known_yet(far: f32) -> f32 { return 1.0 - smoothstep(FARTHEST - 36.0, FARTHEST, far); }
@fragment
fn tiles(in: Surface) -> @location(0) vec4f {
    let c = coat(in);
    let far = distance(in.at, view.eye.xyz);
    return finish(haze(c, select(lies, c * 3.2, glows), far), 1.0, in.clip.xy);
}

// Lights: panels of frosted glass, windows with bars, the sky, and round lamps behind thick glass.
fn glowing(in: Surface, wide: vec2f) -> vec3f {
    let glow = tables.glows[in.marks.x];
    let size = in.more.zw;
    let kind = i32(glow.w);
    if (kind == 3) {
        let r = length(in.light.xy - 1.0);
        let lens = glow.xyz * (0.16 + 0.55 * smoothstep(0.75, 0.0, r)) * (1.0 - smoothstep(0.74, 0.80, r));
        return lens + glow.xyz * 0.012 * smoothstep(0.76, 0.84, r) + 0.05;
    }
    // bars at every eighth tile, and a frame around all of it
    let bars = joints(in.tile / 8.0, max(wide / 8.0, vec2f(1e-4)), vec2f(0.045));
    let rim = min(min(in.light.x, size.x - in.light.x), min(in.light.y, size.y - in.light.y));
    let frame = 1.0 - smoothstep(0.30, 0.30 + max(wide.x, wide.y), rim);
    let dark = max(1.0 - (1.0 - bars.x) * (1.0 - bars.y), frame);
    var c = glow.xyz;
    if (kind == 0) {
        // a tube or the day behind frosted glass: a little brighter in the middle of every pane
        let p = abs(fract(in.tile / 8.0) - 0.5) * 2.0;
        c *= 1.08 - 0.16 * dot(p * p, vec2f(0.5));
    }
    return mix(c, c * 0.10 + 0.06, dark);
}

// ---- what shines ----

fn on_screen(p: vec3f) -> vec2f {
    let c = view.clip * vec4f(p, 1.0);
    return c.xy / c.w * vec2f(0.5, -0.5) + 0.5;
}
// How far away something is along the line of sight `v`, from its depth.
fn far_away(depth: f32, v: vec3f) -> f32 { return view.sun.w / max(depth, 1e-6) / dot(v, view.ahead.xyz); }

// Walls begin at the water in that picture. Whether the line of sight to `q` passes above that, where one sees what is behind them.
// Floors are missing in it: what lies behind the low edge of a pool can well be seen. `at`: some place on the water, or on the floor.
fn past_the_wall(at: vec3f, q: vec3f) -> bool {
    let meets = mix(view.eye.xyz, q, saturate((view.eye.y - at.y) / max(view.eye.y - q.y, 1e-3)));
    return is_solid(vec3f(meets.x, 1.5 - at.y, meets.z));
}
// Whether the side of the floor or the bench that `p` lies on hides `q` in that picture, as it does near its edge.
fn by_its_side(p: vec3f, q: vec3f) -> bool {
    for (var k = 0.0; k < p.y - 0.5; k += 1.0) {
        // where the line of sight gets to this height, and a few pixels before that, as the picture is a coarse one
        let m = mix(view.eye.xz, q.xz, (view.eye.y + k) / (view.eye.y - q.y) * (1.0 - 8.0 * view.eye.w));
        if (distance(m, view.eye.xz) < distance(p.xz, view.eye.xz) && !is_solid(vec3f(m.x, k + 0.5, m.y))) { return true; }
    }
    return false;
}
// The thing in that picture which hides `q`, or lies behind it.
fn shown_at(q: vec3f) -> vec3f {
    let v = normalize(q - view.eye.xyz);
    let pixel = clamp(on_screen(q), vec2f(0.0), vec2f(0.9999)) * vec2f(textureDimensions(mirror_depth));
    return view.eye.xyz + v * far_away(textureLoad(mirror_depth, vec2i(pixel), 0), v);
}
// What one sees from `p` in the direction `r`, in the picture of the room upside down. That is as the water mirrors it; for something
// a little higher, like the floor beside it, it is nearly the same.
fn mirrored(p: vec3f, r: vec3f) -> vec3f {
    let there = vec2f(textureDimensions(mirror_depth));
    // where `p` itself is in that picture; what is mirrored lies behind it. A little lower, and more so for a floor: walls only begin
    // there, and that picture is only half as fine.
    let at = vec3f(p.x, -p.y - max(select(0.0, 0.2, p.y > 0.0), 3.0 * view.eye.w * distance(p, view.eye.xyz)), p.z);
    let down = vec3f(r.x, -r.y, r.z);
    // as far away as it is where the water is still: to look again where the wave sends the eye makes edges ragged
    let far = distance(shown_at(at), view.eye.xyz) - distance(at, view.eye.xyz);
    var long = clamp(far, 0.0, 210.0);
    if (by_its_side(p, at)) {
        // One can see past it what is farther away. If that is too near, too, then the nearest that is in sight has to do.
        long = 100.0;
        var short = clamp(distance(shown_at(at + down * long), at), 0.5, long);
        if (!by_its_side(p, at + down * short)) { long = short; }
        for (var k = 0; k < 6 && short < long; k++) {
            let mid = 2.0 / (1.0 / short + 1.0 / long);
            if (by_its_side(p, at + down * mid)) { short = mid; } else { long = mid; }
        }
    }
    if (past_the_wall(at, at + down * long)) { long = 0.0; }
    // that picture is a coarse one: four looks at it let its edges run straight
    let uv = on_screen(at + down * long);
    var c = vec4f(0.0);
    for (var k = 0; k < 4; k++) {
        let side = vec2f(f32(k & 1), f32(k >> 1u)) - 0.5;
        // each a little farther along one of the axes, so that no two are in the same row
        c += textureSampleLevel(mirror, smooth_, uv + (side * 1.1 + vec2f(-side.y, side.x) * 0.55) / there, 0.0);
    }
    if (c.w > 2.0) { return unsqueeze(c.xyz / c.w); }
    return unsqueeze(textureSampleLevel(mirror, smooth_, on_screen(at), 0.0).xyz);
}

// What one sees from `o` in the direction `r` if there is no picture of it: a ray through the room, as when its light was worked out.
// `spread`: how far apart the rays of two pixels get with every tile.
fn met(o: vec3f, r: vec3f, spread: f32) -> vec3f {
    if (is_solid(o)) { return lies * 0.5; }
    let hit = trace(o, r, within(o, r, 90.0));
    if (hit.y == MISSED) { return vec3f(0.0); }
    let q = o + r * hit.x;
    let up = normal_of(hit.y);
    let g = glow_at(vec2i(floor((q - up * 0.5).xz)), hit.z);
    if (g >= 0) {
        // with the bars that windows have
        let tile = select(vec2f(q.x + q.z, q.y), q.xz, abs(up.y) > 0.5) / 8.0;
        let bars = joints(tile, vec2f(clamp(hit.x * spread / 8.0, 0.02, 1.0)), vec2f(0.045));
        return tables.glows[g].xyz * mix(1.0, 0.1, max(bars.x, bars.y));
    }
    let front = q + up * 0.5;
    var part = 1u;
    if (hit.y == 2.0) { part = 0u; }
    if (hit.y == 3.0) { part = 2u; }
    if (q.y < 0.0) { part = 3u; }
    return tables.bounce[paint_at(vec2i(floor(front.xz)), front.y) * 4u + part].xyz * light_at(q + up * 2.0, hit.y);
}

// Smooth chance: a new value every `32 / many` tiles. It repeats as everything does that the graphics card knows, every 512.
fn patches(p: vec2f, many: f32) -> f32 {
    let q = p * many / 32.0;
    let i = floor(q);
    let f = q - i;
    let s = f * f * (3.0 - 2.0 * f);
    let all_ = many * 16.0;
    let a = i - floor(i / all_) * all_;
    let b = i + 1.0 - floor((i + 1.0) / all_) * all_;
    return mix(mix(hash(a), hash(vec2f(b.x, a.y)), s.x), mix(hash(vec2f(a.x, b.y)), hash(b), s.x), s.y);
}
fn grows(c: f32) -> f32 {
    let a = saturate(1.0 - c);
    let b = a * a;
    return b * b * a;
}

// The same tiles as the eye sees them: glazed, and here and there with a film of water on the floor. `rays`: whether walls mirror the
// room, by following a ray through it.
fn glaze(in: Surface, rays: bool) -> vec4f {
    // browsers let nobody ask for these once pixels have gone different ways
    let right = dpdx(in.at);
    let down = dpdy(in.at);
    let across = vec2f(dpdx(in.tile.y), dpdy(in.tile.y));
    let bend = length(fwidth(in.up));
    var c = coat(in);
    let v = normalize(in.at - view.eye.xyz);
    let far = distance(in.at, view.eye.xyz);
    if (glows) { return finish(haze(c, c * 3.2, far), 1.0, in.clip.xy); }
    let plastic_ = tables.layouts[in.marks.y].w == 0.0;
    let up = normalize(in.up);
    let along = normalize(in.along);
    var side = cross(up, along);
    // which way the tiles are counted across
    side *= select(-1.0, 1.0, dot(side, right) * across.x + dot(side, down) * across.y >= 0.0);
    var n = normalize(up + along * lean.x + side * lean.y);
    if (up.y > 0.9 && in.at.y < 4.5 && !plastic_) {
        // puddles fill the joints, and what is wet is darker
        let damp = patches(in.at.xz, 3.0) * 0.65 + patches(in.at.xz, 10.0) * 0.35;
        let film = smoothstep(0.50, 0.60, damp) * step(in.at.y, 1.5);
        n = normalize(mix(n, up, film));
        let gloss = mix(shine * 0.5 * (1.0 - 0.8 * joint), 1.0, film);
        let share = gloss * (0.03 + 0.97 * grows(dot(n, -v)));
        c *= 1.0 - 0.08 * film;
        let r = reflect(v, n);
        c = mix(c, mirrored(in.at, vec3f(r.x, max(r.y, 0.01), r.z)), share);
    } else {
        let share = shine * (1.0 - 0.85 * joint) * (0.042 + 0.958 * grows(dot(n, -v)));
        if (rays && share > 0.004) {
            let r = reflect(v, n);
            var seen = vec3f(0.0);
            if ((in.marks.w & INSIDE) != 0u) {
                // inside a tube rays would meet the rough pile of tiles that they take it for
                seen = light_near(in.at, r) * 0.5;
            } else {
                let spread = view.eye.w * 2.0 + select(0.0, bend * 2.0, plastic_);
                // rays know what is bent only roughly, as a pile of tiles
                let o = in.at + up * select(0.03, 0.8, (in.marks.w & BENT) != 0u);
                seen = min(met(o, r, spread), vec3f(0.7 / max(spread, 0.01)));
            }
            c = mix(c, seen, min(share, 0.9));
        } else {
            c = mix(c, lies * 0.35, min(share, 0.6));
        }
    }
    return finish(haze(c, lies, far), 1.0, in.clip.xy);
}
@fragment
fn glazed(in: Surface) -> @location(0) vec4f { return glaze(in, false); }
@fragment
fn mirrors(in: Surface) -> @location(0) vec4f { return glaze(in, true); }

// ---- the surface of the water ----

struct Water {
    @builtin(position) clip: vec4f,
    @location(0) at: vec3f,
}
@vertex
fn pool(@location(0) at: vec2f, @builtin(instance_index) which: u32) -> Water {
    let p = vec3f(at.x, 0.0, at.y) + vec3f(places.all[which].x, 0.0, places.all[which].y);
    return Water(view.clip * vec4f(p, 1.0), p);
}

fn slope_at(p: vec2f, pixel: f32) -> vec2f {
    let uv = p / NET;
    // waves smaller than a pixel do not count
    let seen = saturate(1.3 - pixel * vec4f(0.10, 0.28, 0.6, 1.2));
    let a = textureSampleLevel(coarse_, again, uv, 0.0);
    let b = textureSampleLevel(fine_, again, uv, 0.0);
    return a.xy * seen.x + a.zw * seen.y + b.xy * seen.z + b.zw * seen.w + ring_slope(p, pixel);
}

// How far under the surface that lies which the picture of what is under water shows at a pixel. `v`: the line of sight, `far`: how far
// away the surface is.
fn deep_at(pixel: vec2i, v: vec3f, far: f32) -> f32 {
    return far_away(textureLoad(under_depth, clamp(pixel, vec2i(0), vec2i(textureDimensions(under_depth)) - 1), 0), v) - far;
}

// Where one sees what lies `deep` tiles away from `p` in the direction `w`, under water.
fn led(p: vec3f, w: vec3f, deep: f32) -> vec3f {
    let q = p + w * clamp(deep, 0.0, 100.0);
    return seems(vec3f(q.x, min(q.y, -0.01), q.z));
}

// How far under the surface that lies which the picture shows where `q` is: the nearest of the four pixels that go into its colour.
fn found_at(q: vec3f) -> f32 {
    let size = vec2i(textureDimensions(under_depth));
    let at = vec2i(floor(on_screen(q) * vec2f(size) - 0.5));
    var depth = 0.0;
    for (var k = 0; k < 4; k++) {
        depth = max(depth, textureLoad(under_depth, clamp(at + vec2i(k & 1, k >> 1u), vec2i(0), size - 1), 0));
    }
    let v = normalize(q - view.eye.xyz);
    return far_away(depth, v) - view.eye.y / max(-v.y, 1e-3);
}

@fragment
fn water(in: Water) -> @location(0) vec4f {
    let right = dpdx(in.at);
    let down = dpdy(in.at);
    let p = in.at;
    let v = normalize(p - view.eye.xyz);
    let far = distance(p, view.eye.xyz);
    let pixel = far * view.eye.w / max(-v.y, 0.04);
    let slope = slope_at(p.xz, pixel);
    let n = normalize(vec3f(-slope.x, 1.0, -slope.y));
    let uv = in.clip.xy * view.size.zw;

    var r = reflect(v, n);
    // what would go down meets the next wave, and is mirrored once more
    r.y = max(abs(r.y), 0.015);
    r = normalize(r);
    var above = mirrored(p, r);
    // the sun itself, broken up by the waves
    if (view.sunlight.w > 0.0) {
        let glint = smoothstep(0.9994, 0.99985, dot(r, view.sun.xyz) + pixel * 0.0002);
        if (glint > 0.0) { above += view.sunlight.xyz * (glint * 60.0 * sunny(p + vec3f(0.0, 0.05, 0.0), vec3f(0.0, 1.0, 0.0))); }
    }

    // and what lies under it
    let here = vec2i(uv * vec2f(textureDimensions(under_depth)));
    var deep = deep_at(here, v, far);
    // Where the water ends at a wall, the middle of a pixel can lie beyond it. That picture has nothing there, or a pool in the next
    // room. Then a pixel beside it shows the wall, right under the surface.
    var beside = vec2f(0.0);
    let close = 0.5 + 2.0 * pixel;
    if (deep > close + 3.0) {
        let around = vec4f(deep_at(here - vec2i(1, 0), v, far), deep_at(here + vec2i(1, 0), v, far),
            deep_at(here - vec2i(0, 1), v, far), deep_at(here + vec2i(0, 1), v, far));
        let least = min(min(around.x, around.y), min(around.z, around.w));
        if (least < close) {
            deep = least;
            beside = select(select(vec2f(0.0, select(1.0, -1.0, least == around.z)), vec2f(1.0, 0.0), least == around.y),
                vec2f(-1.0, 0.0), least == around.x);
        }
    }
    let w = refract(v, n, 1.0 / DENSE);
    let from_ = p + right * beside.x + down * beside.y;
    var q = led(from_, w, deep);
    // Something nearer may hide that, like a pillar that the wave only leads the eye past: what is near is hardly shifted.
    let found = found_at(q);
    if (found < deep - 0.5) { q = led(from_, w, found); }
    var below_ = textureSampleLevel(under, smooth_, on_screen(q), 0.0);
    if (below_.w < 0.9) { below_ = textureLoad(under, here + vec2i(beside), 0); }

    let share = fresnel(max(dot(-v, n), 0.0));
    let c = mix(unsqueeze(below_.xyz), above, share) * known_yet(far);
    return finish(c, 1.0, in.clip.xy);
}
