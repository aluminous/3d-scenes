// What glass and water mirror in every pixel, whether the picture shows it or not.

// Mirrors reach that far, in metres: beyond, the haze hides nearly everything. What moves is too small to be seen from further
// away than this.
const FARTHEST = 9000.;
const NEARBY = 500.;

// What is mirrored, and how far away the pane or the water is: less than 0 if it mirrors nothing but sky.
@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let at = vec2i(p.at.xy);
    let shape = textureLoad(shape_map, at, 0);
    if shape.z > 2. && shape.z != WET {
        return vec4f(0., 0., 0., 6e4);
    }
    let z = distance_at(at);
    let here = place_at(at, z);
    let look = look_at(here);
    var way = here - frame.eye;
    let dist = length(way);
    way /= dist;
    let n = unfold(shape.xy);
    if shape.z == WET {
        // ponds and canals lie calmer than the sea and the river
        let calm = frame.has_shore == 0u || here.y > frame.sea + .2;
        way = reflect(way, waves(here.xz, frame.time, select(.22, .09, calm), .8 + dist * .0025));
        way = normalize(vec3f(way.x, max(way.y, .01), way.z));
    } else {
        way = reflect(way, unfold(shape.zw));
        // panes sit crooked, but nothing is mirrored from behind them
        way = normalize(way + n * max(.03 - dot(way, n), 0.));
    }
    let start = off_surface(here, n, z);
    // water does not mirror itself
    let stands = CITY | ground_of(look) | select(WATER, 0u, shape.z == WET);
    let nothing = vec4f(0., 0., 0., -z);
    let met = first_met(start, way, FARTHEST, stands, NEARBY, THINGS | FOLK | LEAVES);
    if met.away < 0. {
        return nothing;
    }
    let far = dist + met.away;
    let veil = thickness_over(far);
    // Water shows things more strongly than the sky. So what fades into the haze is seen from fewer and fewer pixels there.
    if shape.z == WET && fract(52.9829189 * fract(dot(p.at.xy, vec2f(.06711056, .00583715)))) < veil {
        return nothing;
    }
    let light = light_from(met, start + way * met.away, look, far * frame.grain * 1.5, true);
    return vec4f(select(mix(light, sky_gradient(way, look), veil), light, shape.z == WET), z);
}
