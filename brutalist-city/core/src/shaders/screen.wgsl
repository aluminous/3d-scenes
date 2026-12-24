// What the passes over the whole picture share: everything one of them may read, each under the same number everywhere,
// and the way from a pixel back to a place in the city.

@group(1) @binding(0) var depth_map: texture_depth_2d;
@group(1) @binding(1) var paint_color: texture_2d<f32>;     // the four pictures of solid things, see surface.wgsl
@group(1) @binding(2) var paint_shape: texture_2d<f32>;
@group(1) @binding(3) var paint_glow: texture_2d<f32>;
@group(1) @binding(4) var paint_motion: texture_2d<f32>;
@group(1) @binding(5) var occlusion: texture_2d<f32>;       // half size: how open a corner is, and how far away
@group(1) @binding(6) var cloud_layer: texture_2d<f32>;     // half size: light of the clouds, and what they let through
@group(1) @binding(7) var sky_table: texture_2d<f32>;       // the clear sky, by direction and height
@group(1) @binding(8) var panorama: texture_2d<f32>;        // everything around: sky, clouds, ground
@group(1) @binding(9) var irradiance: texture_2d<f32>;      // the light that a surface facing this way gets from it
@group(1) @binding(10) var shadow_maps: texture_depth_2d_array;
@group(1) @binding(11) var in_light: sampler_comparison;
@group(1) @binding(12) var height_map: texture_depth_2d;    // the city from above
@group(1) @binding(13) var picture: texture_2d<f32>;        // whatever the pass before has made
@group(1) @binding(14) var history: texture_2d<f32>;        // the finished picture of the frame before
@group(1) @binding(15) var fog_layer: texture_2d<f32>;      // half size: light of the fog, and what it lets through
@group(1) @binding(16) var bloom: texture_2d<f32>;
@group(1) @binding(17) var exposure: texture_2d<f32>;       // one pixel: how bright the picture of the frame before was on the whole
@group(1) @binding(18) var rain_layer: texture_2d<f32>;     // whatever falls close by, and how much it covers
@group(1) @binding(19) var measured: texture_2d<f32>;       // the same for this frame, then how much light to let in
@group(1) @binding(23) var bounced: texture_3d<f32>;        // light that the street throws back, see bounce_grid.wgsl

/// Where along its range a pixel takes its samples. Neighbors always differ, with no order that the eye could follow.
fn spread(pixel: vec2f, step: f32) -> f32 {
    let threshold = textureLoad(blue_noise, vec2i(pixel) & vec2i(63), 0).r;
    return fract(threshold + wrap(frame.number, 128.0) * step);
}

/// What lies at this place on the screen, at this depth.
fn position_at(uv: vec2f, depth: f32) -> vec3f {
    let p = frame.unview * vec4f(uv, depth, 1.0);
    return p.xyz / p.w;
}

/// Meters in front of the camera.
fn meters(depth: f32) -> f32 {
    return frame.near * frame.far / (frame.far - depth * (frame.far - frame.near));
}

/// Where on the screen a point is that has been through `frame.view`.
fn on_screen(clip: vec4f) -> vec2f {
    return clip.xy / clip.w * vec2f(0.5, -0.5) + 0.5;
}

/// How far away the surface is that one sees there.
fn seen_at(uv: vec2f) -> f32 {
    return meters(textureSampleLevel(depth_map, nearest, uv, 0));
}
