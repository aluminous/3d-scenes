// Carving a rock out of a ball of points (`quarry.rs`)
struct Job {
  // the sides of the rocks that lean on this one, and a sphere round each of those
  sides: array<vec4f, LEANING_SIDES>,
  rocks: array<vec4f, LEANING>,
  // where the sides of each begin
  edges: array<vec4i, 2>,
  // where it stands; 1 if on the hill, -1 for a loose stone that lies about in many places
  place: vec4f,
  // angle between points
  step: f32,
  // how many points, where they begin in the ball and in the finished mesh
  points: u32,
  ball: u32,
  first: u32,
  // radius of a ball that holds it all
  reach: f32,
  // how it is cut
  stone: u32,
  // how often its strips are cut in four to make patches (`strip.wgsl`), and which patch of all is its first
  fold: u32,
  first_patch: u32,
}
@group(2) @binding(1) var<uniform> job: Job;
@group(2) @binding(2) var<storage, read> ball: array<f32>;
// place and how open the sky is; normal and how far the stone was cut back along it. See `boulder.wgsl`
@group(2) @binding(3) var<storage, read_write> points: array<vec4u>;
// where each patch is, see `bound.wgsl`
@group(2) @binding(4) var<storage, read_write> bounds: array<vec4u>;

// the sides of rock j begin here
fn edge_of(j: i32) -> i32 {
  return job.edges[j >> 2u][j & 3];
}
