// Turns the depth of the first sample of each pixel into metres. DEPTH is put in for one sample or several.
@group(0) @binding(2) var depth: DEPTH;

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let d = textureLoad(depth, vec2i(p.at.xy), 0);
    return vec4f(lens.near * lens.far / (lens.far - d * (lens.far - lens.near)), 0., 0., 1.);
}
