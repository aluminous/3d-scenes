// What all shaders for solid things share. They are drawn into four pictures first and lit afterwards, in light.wgsl.

/// What a pixel of a solid thing leaves behind.
struct Paint {
    @location(0) color: vec4f,  // square root of the color, then how much of the sky reaches it
    @location(1) shape: vec4f,  // direction it faces, see fold(), then roughness, then what it is
    @location(2) glow: vec4f,   // light it gives off, then how open its pores are
}

/// The same for things that move: how far across the screen since the frame before.
struct MovingPaint {
    @location(0) color: vec4f,
    @location(1) shape: vec4f,
    @location(2) glow: vec4f,
    @location(3) motion: vec2f,
}

// Baked textures, see bake.wgsl. Three samplers, as they come round in different ways; all of them look along slanted surfaces.
@group(1) @binding(0) var grain: sampler;       // comes round in both directions
@group(1) @binding(1) var along_plank: sampler; // comes round along the plank only
@group(1) @binding(2) var cut_out: sampler;     // stops at the edge: leaves and lettering
@group(1) @binding(3) var cast_face: texture_2d<f32>;   // 3 m of smooth concrete. Slope in red and green, brightness, pores
@group(1) @binding(4) var grunge: texture_2d<f32>;      // 3 m of dirt: ragged cloud, broken vertical dashes, spots, distance to a crack
@group(1) @binding(5) var stone: texture_2d<f32>;       // 1.5 m of stones: slope, brightness, stone or gap
@group(1) @binding(6) var turf: texture_2d<f32>;        // 1.5 m of rough grass: slope, brightness, dead blades
@group(1) @binding(7) var tar: texture_2d<f32>;         // 1.2 m of road: slope, brightness, size of the stone
@group(1) @binding(8) var digits: texture_2d<f32>;      // stencil figures 0 to 9
@group(1) @binding(9) var words: texture_2d<f32>;       // 32 shop names, two to a row
@group(1) @binding(10) var glyphs: texture_2d<f32>;     // A to Z, 0 to 9 and a blank in one row
@group(1) @binding(11) var planks: texture_2d_array<f32>; // sixteen boards of .14 by 3 m: slope, brightness, pores
@group(1) @binding(12) var leaves: texture_2d_array<f32>; // nine sheets of foliage: light and dark, what it is, lean, cut-out
@group(1) @binding(13) var poses: texture_2d<f32>;      // every bone in every part of every movement, see gait.rs
@group(1) @binding(14) var fallen: texture_2d<f32>;     // from above: how many petals and leaves lie where, see fallen_map.wgsl

/// The view that a pass draws: the camera, a shadow map, or the city from above.
@group(2) @binding(0) var<uniform> view: mat4x4f;
