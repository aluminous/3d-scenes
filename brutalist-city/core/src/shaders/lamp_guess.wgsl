// Lamps that shine through everything. There is no telling what stands in their light without tracing rays: see lamp_traced.wgsl.

fn begin_pick(pixel: vec2i) -> vec3f {
    return vec3f(0.0);
}

fn pick(one: vec3f, number: u32, light: vec3f) -> vec3f {
    return one;
}

fn light_gets_there(one: vec3f, pixel: vec2i, p: vec3f, n: vec3f) -> f32 {
    return 1.0;
}
