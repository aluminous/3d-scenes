/// A face as rays meet it, all in one color.
struct Side {
    facing: u32,    // which way it faces, and how open to the sky it is: four signed bytes
    color: u32,     // square root of its color, then its material
    about: u32,     // seed, kind of window with FLAG_INSIDE and FLAG_SPILL, square roots of the light indoors from the sky and from lamps
    size: u32,      // meters across and up, times 64
    uv: vec4f,      // where on the face its first and its third corner are
}

/// Light from lamps is up to so many times brighter than 1.
const SIDE_LAMPS = 1.55;
