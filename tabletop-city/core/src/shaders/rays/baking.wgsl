// Fills tiles of baked light, see baked.rs: from every texel rays go out to all sides and look at what is there. All of it is
// found relative to the light of the sky, the sun and the lamps, so that it holds while that changes.

struct Job {
    // texels of a page
    page: vec2f,
    // how often rays have gone out from there before
    round: f32,
    // and how many go out this time
    rays: f32,
}
// Texels lie in rows and columns, the outermost of them on the edges. `Tile` in baked.rs.
struct Tile {
    // the first texel in the page; how many there are across and up, which for a tile of open country is COUNTRY_BIT more: each
    // is two numbers of 16 bits
    at: u32,
    size: u32,
    // where the first texel lies, and how far it is from there to the next one across and up
    place: array<f32, 3>,
    across: array<f32, 3>,
    up: array<f32, 3>,
}
@group(3) @binding(0) var<uniform> job: Job;
@group(3) @binding(1) var<storage, read> tiles: array<Tile>;

// Rays look no further than that, in metres.
const FARTHEST = 1500.;
// How much of what comes back from white card counts, as in around.wgsl.
const CARD_SHARE = .72;

struct Texel {
    @builtin(position) clip: vec4f,
    // across and up the tile, in texels
    @location(0) at: vec2f,
    @location(1) @interpolate(flat) last: vec2f,
    @location(2) @interpolate(flat) place: vec3f,
    @location(3) @interpolate(flat) across: vec3f,
    @location(4) @interpolate(flat) up: vec3f,
    @location(5) @interpolate(flat) country: f32,
}

@vertex
fn vs_tile(@builtin(vertex_index) i: u32, @builtin(instance_index) number: u32) -> Texel {
    let tile = tiles[number];
    let at = vec2f(f32(tile.at & 0xffffu), f32(tile.at >> 16u));
    let size = vec2f(f32(tile.size & 0x7fffu), f32(tile.size >> 16u));
    let k = vec2f(f32(i == 1u || i == 2u || i == 4u), f32(i == 2u || i == 4u || i == 5u));
    let p = (at + k * size) / job.page;
    return Texel(vec4f(p.x * 2. - 1., 1. - p.y * 2., .5, 1.), k * size, size - 1.,
        vec3f(tile.place[0], tile.place[1], tile.place[2]), vec3f(tile.across[0], tile.across[1], tile.across[2]),
        vec3f(tile.up[0], tile.up[1], tile.up[2]), f32((tile.size & COUNTRY_BIT) != 0u));
}

fn greyed(c: vec3f) -> f32 {
    return dot(c, vec3f(.3, .5, .2));
}

// Whether a place lies inside of something, where shapes run into one another: much of what one sees from there is the back of
// walls.
fn is_buried(p: vec3f, n: vec3f, stands: u32) -> bool {
    var backs = 0;
    for (var i = 0; i < 5; i++) {
        let way = direction_around(n, vec2f(f32(i) * .4 + .1, .3 + f32(i & 1) * .4));
        let met = first_met(p, way, 200., stands, 0., 0u);
        backs += i32(met.away >= 0. && met.behind);
    }
    return backs >= 2;
}

// The light of the sky, of what the sun shines on, twice as bright, and of lamps and windows. See settle.wgsl for what comes next.
@fragment
fn fs(t: Texel) -> @location(0) vec4f {
    let look = frame.look_in;
    let solid = CITY | ground_of(look);
    let k = clamp(t.at - .5, vec2f(0.), t.last);
    let turn = picks(t.clip.xy, job.round * 13.);
    var n: vec3f;
    var p: vec3f;
    if t.country > .5 {
        // the tile lies flat, and the ground is wherever one meets it from above
        let above = t.place + t.across * k.x + t.up * k.y + vec3f(0., 3000., 0.);
        let met = first_met(above, vec3f(0., -1., 0.), 6000., ground_of(look), 0., 0u);
        if met.away < 0. {
            return vec4f(0.);
        }
        n = met.normal;
        p = above - vec3f(0., met.away, 0.) + n * .08;
        if is_buried(p, n, CITY) {
            return vec4f(0.);
        }
    } else {
        n = normalize(cross(t.across, t.up));
        // a little away from the edges, and farther if something else stands there
        let long = vec2f(length(t.across), length(t.up));
        var clear = false;
        for (var i = 0; i < 4 && !clear; i++) {
            let inside = min((.06 + .4 * f32(i * i)) / long, t.last * .5);
            let q = clamp(k, inside, t.last - inside);
            p = t.place + t.across * q.x + t.up * q.y + n * .04;
            clear = !is_buried(p, n, solid);
        }
        if !clear {
            return vec4f(0.);
        }
    }

    var sky = 0.;
    var thrown = 0.;
    var lamps = 0.;
    var count = 0.;
    for (var i = 0; i < i32(job.rays); i++) {
        let way = direction_around(n, fract(vec2f(f32(i) * .7548777 + turn.x, (f32(i) + turn.y) / job.rays)));
        let met = first_met(p, way, FARTHEST, solid | WATER, 0., 0u);
        if met.away < 0. {
            // below the horizon there is only haze and ground
            sky += mix(.5, 1., rise(-.08, .02, way.y));
            count += 1.;
            continue;
        }
        if met.behind {
            // the back of a wall, seen from where nobody can be, says nothing
            continue;
        }
        count += 1.;
        let there = p + way * met.away;
        let coat = coat_of(met, there, look, 1e3, false);
        let share = greyed(coat.colour) * mix(CARD_SHARE, 1., look);
        let above = met.normal.y * .5 + .5;
        let open = openness(there, met.normal);
        sky += share * mix(.5, 1., above) * open;
        var sunny = .08 * (1. - .6 * above) * open;
        let slant = dot(met.normal, frame.sun);
        if slant > 0. && !is_blocked(there + met.normal * .05, frame.sun, 0., FURTHEST, solid) {
            sunny += slant;
        }
        thrown += share * sunny;
        lamps += greyed(coat.glow) + share * greyed(street_lamps(there, met.normal, look));
    }
    if count < job.rays * .4 {
        return vec4f(0.);
    }
    return vec4f(vec3f(sky, thrown * 2., lamps) / count, 1.);
}
