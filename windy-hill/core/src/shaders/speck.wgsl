// Draws the starlings: a body, two wings. From afar they are specks of ink
struct Sight {
  // seconds since the step before
  since: f32,
}
@group(2) @binding(0) var<uniform> S: Sight;
@group(2) @binding(1) var<storage, read> birds: array<Starling>;

struct V {
  @builtin(position) pos: vec4f,
  @location(0) c: vec3f,
}

// to the right, ahead: the body, half a wing
const BODY = array<vec2f, 6>(vec2f(0.0, 0.13), vec2f(0.028, 0.02), vec2f(-0.028, 0.02), vec2f(-0.028, 0.02), vec2f(0.028, 0.02), vec2f(0.0, -0.11));
const WING = array<vec2f, 6>(vec2f(0.0, 0.055), vec2f(0.10, 0.075), vec2f(0.0, -0.045), vec2f(0.0, -0.045), vec2f(0.10, 0.075), vec2f(0.215, -0.035));

@vertex
fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
  let bird = birds[n];
  let at = bird.at + bird.way*S.since;
  let d = distance(at, F.cam.xyz);
  // never thinner than the page can show
  let size = max(1.15, d*F.right.w/F.mist.z*5.0);
  let c = i % 6u;
  var p = vec3f(BODY[c], 0.0);
  if i >= 6u {
    let w = WING[c];
    let lift = sin(bird.beat)*0.75 + 0.15;
    // the hand of the wing folds a little on its way up
    let fold = lift - 0.35*cos(bird.beat)*step(0.15, w.x);
    p = vec3f(w.x*cos(fold), w.y, w.x*sin(fold));
    if i >= 12u {
      p.x = -p.x;
    }
  }
  let ahead = normalize(bird.way);
  let level = normalize(cross(ahead, vec3f(0.0, 1.0, 0.0)));
  let over = cross(level, ahead);
  let right = level*cos(bird.bank) - over*sin(bird.bank);
  let up = cross(right, ahead);
  let W = at + (right*p.x + ahead*p.y + up*p.z)*size;
  return V(clip(F.vp*vec4f(W, 1.0)), fog_it(F.c_ink.xyz*0.8 + light(vec3f(0.10, 0.10, 0.13), 0.3), W));
}

@fragment
fn fs(frag: V) -> GBuf {
  // the last pass takes them for sky, so the light shafts do not make them glow in front of the sun
  return put(frag.c, vec3f(0.0), 0.0);
}
