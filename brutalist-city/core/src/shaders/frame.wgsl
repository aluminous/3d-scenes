// What stays the same for a whole frame. `Frame` in render/frame.rs is its twin, member by member; a test compares the two.
// The camera stands at the origin: every position in the shaders is relative to it unless something else is said.

struct Frame {
    view: mat4x4f,              // to clip space, shifted by a part of a pixel that changes from frame to frame
    steady_view: mat4x4f,       // to the screen without that shift: x and y run from -1 to 1, the lowest row first
    last_view: mat4x4f,         // `steady_view` of the frame before
    unview: mat4x4f,            // from a place on the screen, 0 to 1, and a depth back to a position
    shadow_views: array<mat4x4f, SHADOW_MAPS>, // to a place in the shadow maps, 0 to 1, and a depth; the nearest and finest map first
    shadow_texel: vec4f,        // how many meters a texel of each covers
    camera: vec3f,              // where it is in the city; z comes round every 3072 m, as every pattern on the ground does
    time: f32,                  // seconds; starts again after 28800, which is 8 hours
    camera_step: vec3f,         // how far it has moved since the frame before
    dt: f32,                    // seconds since the frame before
    size: vec2f,                // pixels drawn across and up; the finished picture may have more
    near: f32,
    far: f32,
    jitter: vec2f,              // the shift in `view`, in pixels
    number: f32,                // counts the frames
    restart: f32,               // 1 when nothing from earlier frames can be used
    map: vec4f,                 // the height map: x and z of its middle, meters across, height of the camera above the street
    cloud_drift: vec2f,         // how far the wind has carried the clouds, in kilometers
    wind: f32,
    cloud_steps: f32,
    fog: vec4f,                 // how dense at the ground, the height it falls off over, haze, how much it catches the sun
    fog_tint: vec3f,
    flash: f32,                 // lightning
    flash_dir: vec3f,
    night: f32,                 // 0 by day, 1 at night
    sun: vec3f,                 // direction towards it
    disc: f32,                  // how much of its disc shows
    sun_color: vec3f,
    stars: f32,
    moon: vec3f,
    cool: f32,                  // how blue the light from the evening sky is, for surfaces
    light: vec3f,               // direction towards whatever casts the shadows, sun or moon
    cloud_shadow: f32,          // how much the clouds darken the ground
    light_color: vec3f,
    cover: f32,                 // clouds, 0 to 1
    cloud_light: vec3f,         // direction towards whatever lights the clouds
    cloud_dark: f32,
    cloud_sun: vec3f,           // color of the clouds in the sun
    wet: f32,
    cloud_shade: vec3f,         // and in the shade
    rain: f32,
    ground: vec3f,              // color of the ground seen from far above
    snow: f32,                  // how much of it lies
    ambient: vec3f,             // strength of the light from the sky
    lamp: f32,                  // street lamps, 0 to 1
    lamp_indoors: vec3f,        // color of the lamps inside the halls
    lit: f32,                   // share of windows with somebody at home
    window_glow: f32,           // how bright these are
    glow: f32,                  // back-lit panels
    shop: f32,                  // light in the shops
    adapt: f32,                 // how far the exposure moves in this frame
    night_color: vec3f,         // from here on what only the sky itself needs
    mie: f32,                   // dust in the air
    sun_tint: vec3f,
    sun_power: f32,
    overcast: vec3f,            // color of a closed cover of clouds
    over: f32,                  // how closed it is
    wash: f32,
    evening: f32,
    pale: f32,
    snowing: f32,               // from here on rain and snow in the air: 1 for flakes, 0 for drops
    velocity: vec3f,            // of the camera, meters a second, which makes them come at a slant
    bias: f32,                  // from here on what the finished picture looks like: exposure
    rain_color: vec3f,
    bloom: f32,
    rain_wind: vec2f,
    saturation: f32,
    contrast: f32,
    shadow_tint: vec3f,
    zoom: f32,                  // height of the picture in units of half its distance: 1 / tan(half the angle of view)
    light_tint: vec3f,
    fine: f32,                  // pixels drawn to each one of the finished picture, along an edge: 1 or less
    birds: vec3f,               // middle of their flock, relative to the camera
    lamps: f32,                 // how many are lit
    rain_shift: vec2f,          // how far the wind has carried the drops, in meters
    bounced: vec2f,             // from where to where light is known that the street throws back, along the avenue
    waves: vec2f,               // how far through its two waves the avenue is at the camera, in radians
    calm: f32,                  // for how many frames the camera has stood still
    spare: f32,
    lawns: vec4f,               // the map of lawns: x and z of its middle, meters across; then the share of the grass to draw
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var repeating: sampler;   // blends between texels, comes round in both directions
@group(0) @binding(2) var clamped: sampler;     // blends, and stops at the edge
@group(0) @binding(3) var around: sampler;      // blends, comes round sideways only: for tables of the whole sky
@group(0) @binding(4) var nearest: sampler;     // takes the nearest texel
@group(0) @binding(5) var white_noise: texture_2d<f32>; // 512 x 512 times four random values
@group(0) @binding(6) var blue_noise: texture_2d<f32>;  // 64 x 64 thresholds that lie as far apart as they can
@group(0) @binding(7) var cloud_noise: texture_2d<f32>;
