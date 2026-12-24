// Trees that lose petals or leaves.

/// Where one stands: see `Instance` in render/things.rs.
struct Tree {
    @location(5) place: vec4f,  // its foot, relative to the camera
    @location(6) shape: vec4f,  // size, seed, height factor, then 1 for a cherry and 0 for a plane tree
    @location(7) light: vec4f,  // the third is how much of it has appeared
}

/// Half the width of the crown, how high up its middle is, and half its height. See props/trees.rs.
fn crown_of(tree: Tree) -> vec3f {
    let crown = select(vec3f(4.3, 8.2, 4.2), vec3f(2.5, 3.7, 1.9), tree.shape.w > 0.5);
    return crown * tree.shape.x * vec3f(1.0, tree.shape.zz);
}

/// All cherries lose their petals, but only the plane trees that have turned yellow lose leaves: see foliage() in leaves.wgsl.
fn loses_any(tree: Tree) -> bool {
    return tree.shape.w > 0.5 || rand1(tree.shape.y * 17.3 + 3.0) > 0.90;
}

/// The corners of two triangles that make up a square, -1 to 1.
fn corner_of(vertex: u32) -> vec2f {
    let k = vertex % 6u;
    return vec2f(f32(k == 1u || k == 2u || k == 4u), f32(k == 2u || k == 4u || k == 5u)) * 2.0 - 1.0;
}
