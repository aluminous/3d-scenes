//! Shader code that several modules begin with.

/// How something changes smoothly.
pub const RISE: &str = include_str!("shaders/rise.wgsl");
/// What there is to know of a frame.
pub const FRAME: &str = concat!(include_str!("shaders/frame.wgsl"), include_str!("shaders/rise.wgsl"));
/// For passes that cover a whole picture.
pub const FLAT: &str = include_str!("shaders/flat.wgsl");
