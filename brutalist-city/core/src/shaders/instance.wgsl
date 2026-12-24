// Things and people are drawn many times over from a few meshes, each time in another place, size and light.

/// A corner of a mesh, and the one of its many copies that it is drawn for.
struct Corner {
    @location(0) position: vec3f,   // meters on the model: x to its left, y up, z ahead
    @location(1) normal: vec4f,     // and how open to the sky the place is, 0 to 1
    @location(2) uv_size: vec4f,    // for things uv and two numbers for the whole face, for people uv and a tag
    @location(3) what: vec4u,       // for things material, part and how much the wind moves it. For people see folk.wgsl
    @location(4) more: vec4u,       // for things how it moves by itself, for people the bones that it hangs on
    @location(5) place: vec4f,      // relative to the camera, and the direction it faces
    @location(6) shape: vec4f,      // size, seed, height factor, then meters rolled, or for people how far through the stride
    @location(7) light: vec4f,      // light indoors from the sky (-1 outdoors) and from lamps, share of pixels to show, slope
    @location(8) moved: vec4f,      // meters since the last frame, and the part of a stride since then
    @location(9) extra: vec4f,      // for things steering, dip of the nose, lean and lights. For people see folk_pose.wgsl
}

/// A corner on its way from the model into the city.
struct Placed {
    position: vec3f,
    normal: vec3f,
}

/// Turns about the upright axis.
fn yaw(angle: f32) -> mat3x3f {
    let c = cos(angle);
    let s = sin(angle);
    return mat3x3f(c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c);
}

/// Turns about the axis that runs from side to side. What lies ahead goes up.
fn pitch(angle: f32) -> mat3x3f {
    let c = cos(angle);
    let s = sin(angle);
    return mat3x3f(1.0, 0.0, 0.0, 0.0, c, -s, 0.0, s, c);
}

/// Gives a corner the size of its copy and turns it to where that faces, `slope` upward. All that is left is to add `place`.
fn sized_and_turned(at: Placed, c: Corner, slope: f32) -> Placed {
    var p = at.position * (vec3f(1.0, c.shape.z, 1.0) * c.shape.x);
    var n = at.normal;
    if slope != 0.0 {
        let tilt = pitch(slope);
        p = tilt * p;
        n = tilt * n;
    }
    let turn = yaw(c.place.w);
    return Placed(turn * p, turn * n);
}
