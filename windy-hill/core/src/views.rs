//! The nine places.

/// A place to look from.
pub struct View {
    pub name: &'static str,
    pub x: f64,
    pub z: f64,
    /// 0 looks north, positive turns right.
    pub yaw: f64,
    pub pitch: f64,
    /// Height of the eye above the ground.
    pub eye: f64,
    /// Its hour, 0 noon to 1 night, until the visitor picks one.
    pub tod: f64,
    /// Where a lens sees sharp, in metres.
    pub focus: Option<f64>,
    /// Seen from the air, along the gulls' way round.
    pub fly: bool,
}

const fn view(name: &'static str, [x, z]: [f64; 2], yaw: f64, pitch: f64, eye: f64, tod: f64) -> View {
    View { name, x, z, yaw, pitch, eye, tod, focus: None, fly: false }
}

pub const CLIFF: usize = 3;
pub const POPPIES: usize = 4;

pub const VIEWS: [View; 9] = [
    view("Stone path", [-138., -14.], 0.05, 0.105, 2.1, 0.),
    view("Sea slope", [150.5, 46.], 0.10, 0.10, 2.6, 0.),
    view("Old oak", [-150., 96.], -0.02, 0.10, 2.5, 0.),
    view("Gull cliff", [344., 112.], 0.03, -0.17, 3.1, 0.),
    View { focus: Some(0.72), ..view("Poppies", [190., 168.], 1.75, 0.17, 0.42, 0.03) },
    view("The swing", [-146., 210.], -1.38, 0.04, 1.8, 0.06),
    View { fly: true, ..view("With the gulls", [372., 150.], 0., -0.13, 44., 0.12) },
    view("Standing stones", [47., 23.6], -0.12, 0.15, 1.5, 0.56),
    view("Mirror tarn", [-306., 238.4], 0.06, -0.035, 1.6, 0.70),
];
