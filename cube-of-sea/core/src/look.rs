//! Colours and light of each cube. Values are linear, before the tone curve.

type Colour = [f32; 3];

#[derive(Clone, Copy)]
pub struct Look {
    pub sun_dir: [f64; 3],
    /// Direct sunlight.
    pub sun: Colour,
    /// Soft light from above, around and below.
    pub up: Colour,
    pub side: Colour,
    pub down: Colour,
    /// What mirrors show.
    pub horizon: Colour,
    pub zenith: Colour,
    pub floor: Colour,
    pub glow: Colour,
    /// The water, per unit of length.
    pub absorb: Colour,
    pub scatter: Colour,
    /// Soft light that comes in through the cut faces.
    pub sides: f32,
    /// The sun through the cut face fades out between these heights.
    pub bed: [f32; 2],
    /// Caustics are worked out for the seabed, but no deeper than this.
    pub focus: f32,
    /// What the water sends back to things above it.
    pub bounce: Colour,
    pub pool: [Colour; 2],
    /// The studio wall: light, middle and dark part, and the tint of the shadow on its floor.
    pub back: [Colour; 3],
    pub shadow: Colour,
}

pub const SAND: Look = Look {
    sun_dir: [0.45, 0.95, -0.62],
    sun: [2.05, 1.95, 1.78],
    up: [0.56, 0.68, 0.72],
    side: [0.42, 0.55, 0.58],
    down: [0.12, 0.26, 0.29],
    horizon: [0.42, 0.66, 0.69],
    zenith: [0.22, 0.44, 0.50],
    floor: [0.06, 0.20, 0.24],
    glow: [1.0, 0.95, 0.85],
    absorb: [0.34, 0.135, 0.138],
    scatter: [0.010, 0.050, 0.050],
    sides: 0.17,
    bed: [-5.0, -4.6],
    focus: -99.0,
    bounce: [0.05, 0.20, 0.19],
    pool: [[0.03, 0.17, 0.17], [0.10, 0.34, 0.34]],
    back: [[0.36, 0.60, 0.62], [0.19, 0.42, 0.45], [0.012, 0.075, 0.097]],
    shadow: [0.22, 0.40, 0.45],
};

pub const REEF: Look = Look {
    sun_dir: [0.62, 0.95, -0.02], // from the right, so that it lights the reef from the open side
    absorb: [0.20, 0.062, 0.060],
    scatter: [0.006, 0.040, 0.046],
    bounce: [0.06, 0.24, 0.24],
    pool: [[0.02, 0.20, 0.23], [0.10, 0.40, 0.42]],
    back: [[0.40, 0.68, 0.70], [0.17, 0.47, 0.53], [0.012, 0.095, 0.135]],
    shadow: [0.22, 0.42, 0.48],
    ..SAND
};

pub const DEEP: Look = Look {
    absorb: [0.40, 0.115, 0.062],
    scatter: [0.005, 0.026, 0.044],
    sides: 0.10,
    bed: [-10.0, -8.0],
    focus: -3.2,
    bounce: [0.01, 0.10, 0.16],
    pool: [[0.01, 0.06, 0.13], [0.05, 0.20, 0.30]],
    horizon: [0.40, 0.58, 0.68],
    zenith: [0.16, 0.34, 0.48],
    floor: [0.02, 0.10, 0.16],
    back: [[0.27, 0.46, 0.56], [0.10, 0.24, 0.34], [0.004, 0.030, 0.060]],
    shadow: [0.18, 0.32, 0.42],
    ..SAND
};

pub const ICE: Look = Look {
    sun_dir: [0.66, 0.80, -0.52],
    sun: [2.15, 1.92, 1.62],
    up: [0.58, 0.70, 0.82],
    side: [0.50, 0.60, 0.70],
    down: [0.20, 0.30, 0.38],
    absorb: [0.34, 0.105, 0.085],
    scatter: [0.010, 0.044, 0.056],
    bounce: [0.05, 0.20, 0.25],
    pool: [[0.02, 0.13, 0.18], [0.10, 0.31, 0.38]],
    horizon: [0.62, 0.74, 0.80],
    zenith: [0.34, 0.50, 0.62],
    floor: [0.10, 0.20, 0.27],
    back: [[0.58, 0.70, 0.76], [0.30, 0.44, 0.54], [0.040, 0.110, 0.165]],
    shadow: [0.30, 0.44, 0.54],
    ..SAND
};
