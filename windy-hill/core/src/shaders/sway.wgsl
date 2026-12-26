// swings a second, times 2 pi. own: the chance of this plant, 0 to 1
fn pace_of(own: f32) -> f32 {
  return 6.283*mix(0.50, 0.80, fract(own*5.3));
}

// `wind_at` as a plant with some weight feels it. It stands like a weight on a spring: it leans when a gust comes and swings back
// when that is gone. So what counts is the wind of the last seconds. Nothing is kept from frame to frame: the wind that was here a
// moment ago is found upwind
fn wind_felt(p: vec2f, own: f32) -> vec3f {
  let pace = pace_of(own);
  // how fast its swings die down, seconds from one look back to the next
  const FADE = 0.5;
  const STEP = 0.14;
  let s = F.wind.z;
  // metres the wind goes in that time (`scene.rs` has the same). The noise is taken smoother than the steps are wide, or it
  // would shake the flowers
  let far = (1.5 + 15.0*s)*STEP;
  let la = max(log2(far*4.0/120.0*256.0), 2.0);
  let lb = max(log2(far*4.0*1.4/37.0*256.0), 3.0);
  let turn = exp(-FADE*pace*STEP)*vec2f(cos(0.866*pace*STEP), sin(0.866*pace*STEP));
  var z = vec2f(1.0, 0.0);
  var sum = 0.0;
  var gust = 0.0;
  var sent = 0.0;
  for (var i = 1; i <= 16; i++) {
    z = vec2f(z.x*turn.x - z.y*turn.y, z.x*turn.y + z.y*turn.x);
    let way = F.wind.w - far*f32(i);
    // the same wind as in `wind_at`
    let a = textureSampleLevel(t_noise, s_noise, (p - F.wind.xy*way)/120.0, la).x;
    let b = textureSampleLevel(t_noise, s_noise, (p - F.wind.xy*way*1.4)/37.0 + 0.37, lb).z;
    sum += z.y;
    gust += z.y*sstep(0.40, 0.74, a*0.62 + b*0.38);
    // a front that was sent off, 16 m/s fast (`scene.rs`)
    let k = F.gust.w - 16.0*STEP*f32(i) - dot(p, F.gust.xy) - b*9.0;
    sent += z.y*sstep(0.0, 4.0, k)*exp(-max(k, 0.0)*0.11);
  }
  gust /= sum;
  sent *= F.gust.z/sum;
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
