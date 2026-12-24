// Depth of field: gathers colours on a spiral, from every pixel whose own blur reaches this far.
@group(0) @binding(2) var colour: texture_2d<f32>;

// From one arm of the spiral to the next: cosine and sine of 2.39996.
const TURN = vec2f(-.7373667, .6754927);

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let e = pixel(colour);
    let c = read(colour, p.uv);
    let own = abs(c.a) * .5;
    var sum = c.rgb;
    var weight = 1.;
    var r = lens.step;
    let a = dither(p.at.xy) * 2.4;
    var way = vec2f(cos(a), sin(a));
    for (var i = 0; i < 160; i++) {
        if r >= lens.max_blur {
            break;
        }
        way = vec2f(way.x * TURN.x - way.y * TURN.y, way.x * TURN.y + way.y * TURN.x);
        let s = read(colour, p.uv + way * e * r);
        var size = abs(s.a) * .5;
        if s.a > c.a {
            // what lies behind does not spill over what is sharp
            size = clamp(size, 0., own * 2.);
        }
        let reaches = rise(r - .7, r + .7, size);
        // bright spots grow into discs
        let w = mix(1., 1. + min(dot(s.rgb, vec3f(.33)), 3.) * .5, reaches);
        sum += mix(sum / weight, s.rgb, reaches) * w;
        weight += w;
        r += lens.step / r;
    }
    return vec4f(sum / weight, own);
}
