// No two trees alike. `look` of a tree: its turn; a random number of its own; lying snow (0 to 0.99) plus how far it
// leans, in hundredths; its kind.
fn stretch(own: f32) -> f32 { return 1.0 + 0.22 * (fract(own * 7.31) - 0.5); }  // a little taller or shorter
fn lean(look: vec4f) -> f32 { return floor(look.z) * 0.01; }                    // metres sideways per metre of height
fn lying_snow(look: vec4f) -> f32 { return fract(look.z); }
