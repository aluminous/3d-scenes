// Two layers of fog: one that lies on the ground, and a thin haze that reaches higher.

const HAZE_HEIGHT = 130.0;

fn fog_density(y: f32) -> f32 {
    return frame.fog.x * exp(-max(y, 0.0) / frame.fog.y) + frame.fog.z * exp(-max(y, 0.0) / HAZE_HEIGHT);
}

fn layer_depth(density: f32, height: f32, y: f32, rise: f32, t: f32) -> f32 {
    let k = rise / height;
    let along = select((1.0 - exp(-min(k * t, 60.0))) / k, t, abs(k * t) < 1e-3);
    return density * exp(-max(y, 0.0) / height) * along;
}

/// How much fog lies on a way of t meters that begins at height y and rises by `rise` with each meter.
fn fog_depth(y: f32, rise: f32, t: f32) -> f32 {
    return max(layer_depth(frame.fog.x, frame.fog.y, y, rise, t) + layer_depth(frame.fog.z, HAZE_HEIGHT, y, rise, t), 0.0);
}
