// Rises smoothly from 0 at a to 1 at b; b may be the smaller one.
fn rise(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3. - 2. * t);
}
