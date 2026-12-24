// The city once more, for its depth alone: before it is painted, so that city.wgsl works only on what is seen in the end, and for
// the maps of shadows and of heights.

@vertex
fn city_depth(@location(0) position: vec3f, @location(5) offset_fade: vec4f) -> @invariant @builtin(position) vec4f {
    // the same as in city.wgsl, to the last bit
    return view * vec4f(position + offset_fade.xyz, 1.0);
}
