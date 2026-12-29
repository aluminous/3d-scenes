// swings a second, times 2 pi. own: the chance of this plant, 0 to 1
fn pace_of(own: f32) -> f32 {
  return 6.283*mix(0.50, 0.80, fract(own*5.3));
}

// The wind that was here some seconds ago, when it was so many metres back: how much of a gust, and of a front that was sent off
fn past(p: vec2f, metres: f32, seconds: f32, blur: vec2f) -> vec2f {
  let way = F.wind.w - metres;
  // the same wind as in `wind_at`
  let a = textureSampleLevel(t_noise, s_noise, (p - F.wind.xy*way)/120.0, blur.x).x;
  let b = textureSampleLevel(t_noise, s_noise, (p - F.wind.xy*way*1.4)/37.0 + 0.37, blur.y).z;
  // 16 m/s fast (`scene.rs`)
  let k = F.gust.w - 16.0*seconds - dot(p, F.gust.xy) - b*9.0;
  return vec2f(sstep(0.40, 0.74, a*0.62 + b*0.38), sstep(0.0, 4.0, k)*exp(-max(k, 0.0)*0.11));
}

fn spin(z: vec2f, turn: vec2f) -> vec2f {
  return vec2f(z.x*turn.x - z.y*turn.y, z.x*turn.y + z.y*turn.x);
}

// `wind_at` as a plant with some weight feels it. It stands like a weight on a spring: it leans when a gust comes and swings back
// when that is gone. So what counts is the wind of the last seconds. Nothing is kept from frame to frame: the wind that was here a
// moment ago is found upwind. The steps back are written out: with a loop here, an Adreno 830
// drew nothing that comes from a shader with this in it
fn wind_felt(p: vec2f, own: f32) -> vec3f {
  let pace = pace_of(own);
  // how fast its swings die down, seconds from one look back to the next
  const FADE = 0.5;
  const STEP = 0.28;
  let s = F.wind.z;
  // metres the wind goes in that time (`scene.rs` has the same). The noise is taken smoother than the steps are wide, or it
  // would shake the flowers
  let far = (1.5 + 15.0*s)*STEP;
  let blur = vec2f(max(log2(far*2.0/120.0*256.0), 2.0), max(log2(far*2.0*1.4/37.0*256.0), 3.0));
  let z1 = exp(-FADE*pace*STEP)*vec2f(cos(0.866*pace*STEP), sin(0.866*pace*STEP));
  let z2 = spin(z1, z1);
  let z3 = spin(z2, z1);
  let z4 = spin(z3, z1);
  let z5 = spin(z4, z1);
  let z6 = spin(z5, z1);
  let z7 = spin(z6, z1);
  let z8 = spin(z7, z1);
  let sum = z1.y + z2.y + z3.y + z4.y + z5.y + z6.y + z7.y + z8.y;
  var felt = z1.y*past(p, far, STEP, blur);
  felt += z2.y*past(p, far*2.0, STEP*2.0, blur);
  felt += z3.y*past(p, far*3.0, STEP*3.0, blur);
  felt += z4.y*past(p, far*4.0, STEP*4.0, blur);
  felt += z5.y*past(p, far*5.0, STEP*5.0, blur);
  felt += z6.y*past(p, far*6.0, STEP*6.0, blur);
  felt += z7.y*past(p, far*7.0, STEP*7.0, blur);
  felt += z8.y*past(p, far*8.0, STEP*8.0, blur);
  let gust = felt.x/sum;
  let sent = felt.y*F.gust.z/sum;
  let w = vec3f(F.wind.xy*(0.12 + 0.25*s + gust*(0.25 + 1.1*s)), gust*(0.35 + 0.9*s));
  return w + vec3f(F.gust.xy*2.2, 0.7)*sent;
}

// How far a flower is bent over, for each metre of its height
fn sway(p: vec2f, own: f32) -> vec2f {
  var w = wind_felt(p, own).xy + stirred(p).xy;
  // it never stands quite still, and its head draws a flat ring
  let t = F.cam.w*pace_of(own)*0.7 + own*50.0;
  w += (F.wind.xy*sin(t) + vec2f(-F.wind.y, F.wind.x)*cos(t*0.83)*0.6)*(0.03 + 0.05*F.wind.z);
  // the farther over, the harder it is to bend
  w *= 0.55;
  return w/sqrt(1.0 + dot(w, w));
}
