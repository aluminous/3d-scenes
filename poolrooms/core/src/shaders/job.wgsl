// One piece of the work of `bake.wgsl` and `smooth.wgsl`.
struct Job {
    // of the chunk; w: the layer its light goes to, or how much a round of `spread` counts against those before it
    corner: vec4f,
    // from where to where the maze is known: x, z, x, z
    known: vec4f,
    // where the sun stands, seen from the air and from under water, and its light. w of the light: whether there is one
    sun: vec4f,
    sun_under: vec4f,
    sunlight: vec4f,
    // the first one to work out, the one after the last, rays for each, which round this is
    counts: vec4u,
    // how many flat lights there are, the lamps after them, and w: where the chunk's part of the probes begins
    lights: vec4u,
    // how the rays of this round are turned
    turn: array<vec4f, 3>,
}
