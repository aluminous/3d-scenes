// A grid of points in the air over the avenue, 6 m apart: 64 along it, 12 up, 24 across. It bends with the avenue, and comes
// round every 384 m, so a point keeps its place while the camera moves on. Each knows how much light the sunny parts of the
// street throw to it, relative to that of the sun: w is the average over all directions, xyz twice the average of light times
// direction. That way dot(xyz, n) + w is what a surface gets that faces n.

const POINTS = vec3f(vec3u(POINTS_ALONG, POINTS_UP, POINTS_ACROSS));
/// The lowest and leftmost corner of the grid, in meters from the middle of the street.
const GRID_FROM = vec2f(-4.0, -72.0);

/// How far to the side of the camera the middle of the street is, `z` meters farther along: `path_x` in path.rs.
fn street_at(z: f32) -> f32 {
    return 92.0 * sin(frame.waves.x + z / 318.0) + 30.0 * sin(frame.waves.y + z / 151.0) - frame.camera.x;
}

/// Where in the grid something is, 0 to 1. `p` is relative to the camera.
fn place_in_grid(p: vec3f) -> vec3f {
    let along = p.z + frame.camera.z;
    let rest = vec2f(p.y + frame.camera.y, p.x - street_at(p.z)) - GRID_FROM;
    return vec3f(along, rest) / (POINTS * POINTS_APART);
}

/// Without a grid: the more of the sky one sees from there, and the farther a surface turns away from the sun, the more it gets.
fn usual_bounce(n: vec3f, sky: f32) -> f32 {
    let across = saturate(0.5 - 0.5 * dot(normalize(n.xz + 1e-4), normalize(frame.light.xz + 1e-4)));
    return max(frame.light.y, 0.06) * 0.06 * mix(0.35, 1.0, sky) * (0.35 + across);
}

/// Light that the sunny parts of the street throw back to a surface at p that faces n, relative to that of the sun. `sky`: how
/// much of the sky one sees from there.
fn thrown_back(p: vec3f, n: vec3f, sky: f32) -> f32 {
    let usual = usual_bounce(n, sky);
    let known = saturate(min(p.z - frame.bounced.x, frame.bounced.y - p.z) / 24.0 - 0.25);
    if known <= 0.0 {
        return usual;
    }
    let found = textureSampleLevel(bounced, around, place_in_grid(p + n * 3.0), 0.0);
    // the rest has gone to and fro many times, so it comes from everywhere
    return mix(usual, max(dot(found.xyz, n) + found.w, 0.0) * 0.9 + usual * 0.55, known);
}
