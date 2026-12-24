// The slope of the water at a place: two sizes of waves that drift over each other. `size` is how many metres one
// pixel covers there; waves smaller than that flatten out.
fn waves(p: vec2f, t: f32, height: f32, size: f32) -> vec3f {
    let e = 1.2;
    let large = 1.4 * exp(-size * size * .05);
    let small = .5 * exp(-size * size * .6);
    let a = vec3f(p / 46. + vec2f(t * .021, t * .013), t * .03);
    let b = vec3f(p / 17. - vec2f(t * .013, t * .021) * 2., t * .03 * 1.7);
    let here = noise(a).r * large + noise(b).g * small;
    let x = noise(a + vec3f(e / 46., 0., 0.)).r * large + noise(b + vec3f(e / 17., 0., 0.)).g * small;
    let z = noise(a + vec3f(0., e / 46., 0.)).r * large + noise(b + vec3f(0., e / 17., 0.)).g * small;
    return normalize(vec3f((here - x) * height, 1., (here - z) * height));
}
