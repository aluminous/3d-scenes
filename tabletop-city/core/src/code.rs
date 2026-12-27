//! Shader code that several modules begin with.

/// How something changes smoothly.
pub const RISE: &str = include_str!("shaders/rise.wgsl");
/// What there is to know of a frame.
pub const FRAME: &str = concat!(include_str!("shaders/frame.wgsl"), include_str!("shaders/rise.wgsl"));
/// The sky, and what surfaces know of all that is around them.
pub const AROUND: &str = concat!(include_str!("shaders/sky.wgsl"), include_str!("shaders/around.wgsl"));
/// What is known of materials.
pub const COATS: &str = include_str!("shaders/coats.wgsl");
/// What rays meet, and what comes back from there. The first of these has to come before everything else.
pub const ENABLE_RAYS: &str = include_str!("shaders/rays/enable.wgsl");
pub const RAYS: &str = concat!(include_str!("shaders/rays/scene.wgsl"), include_str!("shaders/rays/met.wgsl"));
/// What is noted of every pixel before rays go out from there.
pub const PIXEL: &str = include_str!("shaders/rays/pixel.wgsl");
/// What rays have found out, for the shaders that paint the city.
pub const FOUND: &str = concat!(include_str!("shaders/rays/pixel.wgsl"), include_str!("shaders/found.wgsl"));
/// For passes that cover a whole picture.
pub const FLAT: &str = include_str!("shaders/flat.wgsl");
