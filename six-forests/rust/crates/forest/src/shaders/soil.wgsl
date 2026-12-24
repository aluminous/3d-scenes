// Six scanned soils: 0 leaf litter, 1 grass, 2 moss, 3 rock, 4 trodden earth, 5 needle duff
@group(1) @binding(0) var s_soil: sampler;                  // repeating, sharp at a slant
@group(1) @binding(1) var t_soil: texture_2d_array<f32>;    // colour, height
@group(1) @binding(2) var t_soil_n: texture_2d_array<f32>;  // slope, roughness, occlusion
